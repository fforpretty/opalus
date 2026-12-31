//! Google Drive API v3 provider (`drive.file` scope only).
//!
//! JSON metadata calls use `ureq` (same TLS/proxy path as Google OAuth token
//! exchange). Binary upload/download keep `reqwest` for resumable streaming.

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use serde::Deserialize;
use serde_json::json;

use super::error::{map_google_http_status, CloudBackupError};
use super::progress::ProgressSink;

const DRIVE_API: &str = "https://www.googleapis.com/drive/v3";
const UPLOAD_API: &str = "https://www.googleapis.com/upload/drive/v3";
const FOLDER_NAME: &str = "Virelai Backups";
const APP_PROP_MARKER: &str = "virelai_backup";
const MIME_FOLDER: &str = "application/vnd.google-apps.folder";
const MIME_BACKUP: &str = "application/octet-stream";
const UPLOAD_CHUNK: usize = 256 * 1024;
const META_TIMEOUT: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, serde::Serialize, Deserialize)]
pub struct DriveBackupItem {
    pub id: String,
    pub name: String,
    pub size_bytes: u64,
    pub created_at_utc: String,
    pub backup_id: String,
}

pub struct GoogleDriveClient {
    /// Used only for resumable upload / media download.
    http: reqwest::blocking::Client,
    agent: ureq::Agent,
}

impl GoogleDriveClient {
    pub fn new() -> Result<Self, CloudBackupError> {
        let mut builder = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(300))
            .redirect(reqwest::redirect::Policy::none());
        if let Some(proxy_url) = super::system_proxy::proxy_url() {
            let proxy = reqwest::Proxy::all(&proxy_url).map_err(|_| {
                CloudBackupError::Internal("failed to configure HTTP proxy for Drive".into())
            })?;
            builder = builder.proxy(proxy);
        }
        let http = builder
            .build()
            .map_err(|_| CloudBackupError::Internal("failed to build Drive HTTP client".into()))?;

        let mut agent_builder = ureq::AgentBuilder::new()
            .timeout(META_TIMEOUT)
            .timeout_connect(META_TIMEOUT)
            .redirects(5);
        if let Some(proxy) = super::system_proxy::ureq_proxy() {
            agent_builder = agent_builder.proxy(proxy);
        }
        Ok(Self {
            http,
            agent: agent_builder.build(),
        })
    }

    pub fn fetch_user_email(&self, access_token: &str) -> Result<Option<String>, CloudBackupError> {
        let (status, value) = self.meta_json(
            "GET",
            "https://www.googleapis.com/oauth2/v3/userinfo",
            access_token,
            None,
            None,
        )?;
        if !(200..300).contains(&status) {
            return Ok(None);
        }
        Ok(value
            .get("email")
            .and_then(|v| v.as_str())
            .map(str::to_string))
    }

    pub fn ensure_backup_folder(&self, access_token: &str) -> Result<String, CloudBackupError> {
        if let Some(existing) = self.find_backup_folder(access_token)? {
            return Ok(existing);
        }
        let body = json!({
            "name": FOLDER_NAME,
            "mimeType": MIME_FOLDER,
            "appProperties": { APP_PROP_MARKER: "1" }
        });
        let (status, value) = self.meta_json(
            "POST",
            &format!("{DRIVE_API}/files?fields=id"),
            access_token,
            Some(&body),
            None,
        )?;
        if !(200..300).contains(&status) {
            return Err(map_drive_error(status, &value, "upload"));
        }
        value
            .get("id")
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .ok_or(CloudBackupError::GoogleDriveUploadFailed)
    }

    fn find_backup_folder(&self, access_token: &str) -> Result<Option<String>, CloudBackupError> {
        let q = format!(
            "mimeType = '{MIME_FOLDER}' and name = '{FOLDER_NAME}' and trashed = false and appProperties has {{ key='{APP_PROP_MARKER}' and value='1' }}"
        );
        let url = format!(
            "{DRIVE_API}/files?q={}&spaces=drive&fields=files(id,name)&pageSize=10",
            encode_query_component(&q)
        );
        let (status, value) = self.meta_json("GET", &url, access_token, None, None)?;
        if !(200..300).contains(&status) {
            return Err(map_drive_error(status, &value, "list"));
        }
        let id = value
            .get("files")
            .and_then(|v| v.as_array())
            .and_then(|arr| arr.first())
            .and_then(|f| f.get("id"))
            .and_then(|v| v.as_str())
            .map(str::to_string);
        Ok(id)
    }

    pub fn list_backups(&self, access_token: &str) -> Result<Vec<DriveBackupItem>, CloudBackupError> {
        let q = format!(
            "trashed = false and appProperties has {{ key='{APP_PROP_MARKER}' and value='1' }} and mimeType != '{MIME_FOLDER}'"
        );
        let url = format!(
            "{DRIVE_API}/files?q={}&spaces=drive&fields=files(id,name,size,createdTime,appProperties)&orderBy=createdTime%20desc&pageSize=100",
            encode_query_component(&q)
        );
        let (status, value) = self.meta_json("GET", &url, access_token, None, None)?;
        if !(200..300).contains(&status) {
            return Err(map_drive_error(status, &value, "list"));
        }
        let mut items = Vec::new();
        if let Some(files) = value.get("files").and_then(|v| v.as_array()) {
            for file in files {
                let name = file
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if !name.ends_with(".vlbackup") {
                    continue;
                }
                let id = file
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if id.is_empty() {
                    continue;
                }
                let size_bytes = file
                    .get("size")
                    .and_then(|v| v.as_str())
                    .and_then(|s| s.parse::<u64>().ok())
                    .unwrap_or(0);
                let created_at_utc = file
                    .get("createdTime")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let backup_id = file
                    .get("appProperties")
                    .and_then(|v| v.get("backup_id"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                items.push(DriveBackupItem {
                    id,
                    name,
                    size_bytes,
                    created_at_utc,
                    backup_id,
                });
            }
        }
        Ok(items)
    }

    /// Confirm file is an Virelai-managed backup before delete/download.
    pub fn get_managed_backup(
        &self,
        access_token: &str,
        file_id: &str,
    ) -> Result<DriveBackupItem, CloudBackupError> {
        validate_file_id(file_id)?;
        let url = format!(
            "{DRIVE_API}/files/{file_id}?fields=id,name,size,createdTime,appProperties,trashed"
        );
        let (status, value) = self.meta_json("GET", &url, access_token, None, None)?;
        if status == 404 {
            return Err(CloudBackupError::GoogleDriveNotFound);
        }
        if !(200..300).contains(&status) {
            return Err(map_drive_error(status, &value, "list"));
        }
        let marker_ok = value
            .get("appProperties")
            .and_then(|v| v.get(APP_PROP_MARKER))
            .and_then(|v| v.as_str())
            == Some("1");
        let name = value
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let trashed = value
            .get("trashed")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if !marker_ok || trashed || !name.ends_with(".vlbackup") {
            return Err(CloudBackupError::GoogleDriveNotFound);
        }
        Ok(DriveBackupItem {
            id: value
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or(file_id)
                .to_string(),
            name,
            size_bytes: value
                .get("size")
                .and_then(|v| v.as_str())
                .and_then(|s| s.parse().ok())
                .unwrap_or(0),
            created_at_utc: value
                .get("createdTime")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            backup_id: value
                .get("appProperties")
                .and_then(|v| v.get("backup_id"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
        })
    }

    pub fn upload_backup(
        &self,
        access_token: &str,
        folder_id: &str,
        local_path: &Path,
        file_name: &str,
        backup_id: &str,
        progress: &ProgressSink,
    ) -> Result<DriveBackupItem, CloudBackupError> {
        if !file_name.ends_with(".vlbackup") {
            return Err(CloudBackupError::Validation(
                "cloud backup file must use .vlbackup extension".into(),
            ));
        }
        let meta = std::fs::metadata(local_path).map_err(|e| {
            CloudBackupError::Io(format!("failed to stat local backup: {e}"))
        })?;
        let size = meta.len();
        progress.set_total(size);

        let metadata = json!({
            "name": file_name,
            "parents": [folder_id],
            "mimeType": MIME_BACKUP,
            "appProperties": {
                APP_PROP_MARKER: "1",
                "backup_id": backup_id
            }
        });

        // Initiate resumable upload session.
        let init = self
            .http
            .post(format!("{UPLOAD_API}/files"))
            .bearer_auth(access_token)
            .query(&[
                ("uploadType", "resumable"),
                ("fields", "id,name,size,createdTime,appProperties"),
            ])
            .header("X-Upload-Content-Type", MIME_BACKUP)
            .header("X-Upload-Content-Length", size.to_string())
            .header(reqwest::header::CONTENT_TYPE, "application/json; charset=UTF-8")
            .json(&metadata)
            .send()
            .map_err(|_| CloudBackupError::GoogleDriveUploadFailed)?;
        let status = init.status().as_u16();
        if status == 403 {
            let body: serde_json::Value = init.json().unwrap_or(json!({}));
            return Err(map_drive_error(403, &body, "upload"));
        }
        if !(200..300).contains(&status) {
            return Err(CloudBackupError::GoogleDriveUploadFailed);
        }
        let upload_url = init
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok())
            .ok_or(CloudBackupError::GoogleDriveUploadFailed)?
            .to_string();

        let mut file = File::open(local_path).map_err(|e| {
            CloudBackupError::Io(format!("failed to open local backup: {e}"))
        })?;
        let mut buffer = vec![0u8; UPLOAD_CHUNK];
        let mut offset: u64 = 0;
        let mut final_value: Option<serde_json::Value> = None;

        loop {
            if progress.is_cancelled() {
                return Err(CloudBackupError::Validation(
                    "cloud backup upload was cancelled".into(),
                ));
            }
            let n = file
                .read(&mut buffer)
                .map_err(|e| CloudBackupError::Io(format!("failed to read local backup: {e}")))?;
            if n == 0 {
                break;
            }
            let end = offset + n as u64 - 1;
            let response = self
                .http
                .put(&upload_url)
                .header(
                    reqwest::header::CONTENT_LENGTH,
                    n.to_string(),
                )
                .header(
                    reqwest::header::CONTENT_RANGE,
                    format!("bytes {offset}-{end}/{size}"),
                )
                .header(reqwest::header::CONTENT_TYPE, MIME_BACKUP)
                .body(buffer[..n].to_vec())
                .send()
                .map_err(|_| CloudBackupError::GoogleDriveUploadFailed)?;
            let status = response.status().as_u16();
            offset += n as u64;
            progress.set_done(offset);

            if status == 308 {
                // Incomplete — continue.
                continue;
            }
            if (200..300).contains(&status) {
                final_value = Some(
                    response
                        .json()
                        .map_err(|_| CloudBackupError::GoogleDriveUploadFailed)?,
                );
                break;
            }
            let body: serde_json::Value = response.json().unwrap_or(json!({}));
            return Err(map_drive_error(status, &body, "upload"));
        }

        let value = final_value.ok_or(CloudBackupError::GoogleDriveUploadFailed)?;
        let id = value
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or(CloudBackupError::GoogleDriveUploadFailed)?
            .to_string();
        // Re-fetch to confirm managed metadata (incomplete sessions never reach here).
        self.get_managed_backup(access_token, &id)
    }

    pub fn download_backup(
        &self,
        access_token: &str,
        file_id: &str,
        destination: &Path,
        progress: &ProgressSink,
    ) -> Result<DriveBackupItem, CloudBackupError> {
        let item = self.get_managed_backup(access_token, file_id)?;
        progress.set_total(item.size_bytes.max(1));

        let response = self
            .http
            .get(format!("{DRIVE_API}/files/{file_id}"))
            .bearer_auth(access_token)
            .query(&[("alt", "media")])
            .send()
            .map_err(|_| CloudBackupError::GoogleDriveDownloadFailed)?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(map_google_http_status(status, "download"));
        }

        let mut file = File::create(destination).map_err(|e| {
            CloudBackupError::Io(format!("failed to create download temp file: {e}"))
        })?;
        let mut reader = response;
        let mut buffer = vec![0u8; UPLOAD_CHUNK];
        let mut written: u64 = 0;
        loop {
            if progress.is_cancelled() {
                let _ = std::fs::remove_file(destination);
                return Err(CloudBackupError::Validation(
                    "cloud backup download was cancelled".into(),
                ));
            }
            let n = reader
                .read(&mut buffer)
                .map_err(|_| CloudBackupError::GoogleDriveDownloadFailed)?;
            if n == 0 {
                break;
            }
            file.write_all(&buffer[..n]).map_err(|e| {
                CloudBackupError::Io(format!("failed to write download temp file: {e}"))
            })?;
            written = written.saturating_add(n as u64);
            progress.set_done(written);
        }
        file.flush()
            .map_err(|e| CloudBackupError::Io(format!("failed to flush download: {e}")))?;

        if item.size_bytes > 0 && written != item.size_bytes {
            let _ = std::fs::remove_file(destination);
            return Err(CloudBackupError::GoogleDriveDownloadFailed);
        }
        Ok(item)
    }

    pub fn delete_backup(&self, access_token: &str, file_id: &str) -> Result<(), CloudBackupError> {
        // Enforce managed-only delete.
        let _ = self.get_managed_backup(access_token, file_id)?;
        let (status, value) = self.meta_json(
            "DELETE",
            &format!("{DRIVE_API}/files/{file_id}"),
            access_token,
            None,
            None,
        )?;
        if status == 404 {
            return Err(CloudBackupError::GoogleDriveNotFound);
        }
        if !(200..300).contains(&status) {
            if value.is_null() {
                return Err(map_google_http_status(status, "delete"));
            }
            return Err(map_drive_error(status, &value, "delete"));
        }
        Ok(())
    }

    /// JSON metadata request via ureq (matches OAuth TLS/proxy behavior).
    fn meta_json(
        &self,
        method: &str,
        url: &str,
        access_token: &str,
        json_body: Option<&serde_json::Value>,
        extra_headers: Option<&[(&str, &str)]>,
    ) -> Result<(u16, serde_json::Value), CloudBackupError> {
        let mut request = match method {
            "GET" => self.agent.get(url),
            "POST" => self.agent.post(url),
            "DELETE" => self.agent.request("DELETE", url),
            other => {
                return Err(CloudBackupError::Internal(format!(
                    "unsupported Drive metadata method: {other}"
                )));
            }
        };
        request = request
            .set("Authorization", &format!("Bearer {access_token}"))
            .set("Accept", "application/json");
        if let Some(headers) = extra_headers {
            for (k, v) in headers {
                request = request.set(k, v);
            }
        }
        let result = if let Some(body) = json_body {
            let bytes = serde_json::to_vec(body).map_err(|_| {
                CloudBackupError::Internal("failed to encode Drive JSON body".into())
            })?;
            request
                .set("Content-Type", "application/json; charset=UTF-8")
                .send_bytes(&bytes)
        } else {
            request.call()
        };
        match result {
            Ok(response) => {
                let status = response.status();
                let value = read_json_body(response)?;
                Ok((status, value))
            }
            Err(ureq::Error::Status(status, response)) => {
                let value = read_json_body(response).unwrap_or(json!({}));
                Ok((status, value))
            }
            Err(ureq::Error::Transport(_)) => Err(CloudBackupError::GoogleDriveNetworkError),
        }
    }
}

fn read_json_body(response: ureq::Response) -> Result<serde_json::Value, CloudBackupError> {
    let mut body = Vec::new();
    response
        .into_reader()
        .take(1024 * 1024)
        .read_to_end(&mut body)
        .map_err(|_| CloudBackupError::GoogleDriveNetworkError)?;
    if body.is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_slice(&body).map_err(|_| CloudBackupError::GoogleDriveNetworkError)
}

fn encode_query_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for b in value.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn validate_file_id(file_id: &str) -> Result<(), CloudBackupError> {
    let trimmed = file_id.trim();
    if trimmed.is_empty() || trimmed.len() > 256 {
        return Err(CloudBackupError::Validation("invalid cloud backup id".into()));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(CloudBackupError::Validation("invalid cloud backup id".into()));
    }
    Ok(())
}

fn map_drive_error(status: u16, body: &serde_json::Value, context: &str) -> CloudBackupError {
    let reason = body
        .pointer("/error/errors/0/reason")
        .or_else(|| body.pointer("/error/status"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if reason.contains("quota") || reason.contains("storagequotaexceeded") {
        return CloudBackupError::GoogleDriveQuotaExceeded;
    }
    if reason.contains("auth") || reason.contains("autherror") {
        return CloudBackupError::GoogleAuthExpired;
    }
    map_google_http_status(status, if reason.is_empty() { context } else { &reason })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_file_ids() {
        assert!(validate_file_id("../etc/passwd").is_err());
        assert!(validate_file_id("abc/def").is_err());
        assert!(validate_file_id("1AbC_-xyz").is_ok());
    }
}
