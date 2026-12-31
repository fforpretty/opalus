//! Cloud backup orchestration: Virelai account gate + Google Drive + Phase 1 packages.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use uuid::Uuid;

use crate::account::AccountAuthService;
use crate::db::Db;
use crate::services::encrypted_backup::{
    self, EncryptedBackupImportReport, PACKAGE_EXTENSION,
};
use crate::services::restore_service::RestoreReport;
use crate::time_util;

use super::config::{load_google_oauth_config, GoogleOAuthConfig};
use super::credentials::GoogleCredentialStore;
use super::error::CloudBackupError;
use super::gate::require_virelai_user_id;
use super::google_drive::{DriveBackupItem, GoogleDriveClient};
use super::oauth::{now_unix, GoogleOauthClient};
use super::progress::{CloudBackupProgress, ProgressSink};

#[derive(Debug, Clone, Serialize)]
pub struct CloudBackupStatus {
    pub account_signed_in: bool,
    pub google_configured: bool,
    pub google_connected: bool,
    pub google_account_email: Option<String>,
    pub keyring_available: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CloudRemoteBackup {
    pub id: String,
    pub name: String,
    pub size_bytes: u64,
    pub created_at_utc: String,
    pub backup_id: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CreateCloudBackupReport {
    pub remote: CloudRemoteBackup,
    pub local_backup_id: String,
    pub created_at_utc: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RestoreCloudBackupReport {
    pub remote: CloudRemoteBackup,
    pub restore: RestoreReport,
    pub format_version: u16,
    pub schema_migration_head: String,
}

pub struct CloudBackupService {
    google_config: GoogleOAuthConfig,
    credentials: GoogleCredentialStore,
    progress: ProgressSink,
    /// Serialize interactive OAuth / transfers.
    op_lock: Mutex<()>,
}

impl CloudBackupService {
    pub fn bootstrap() -> Self {
        Self {
            google_config: load_google_oauth_config(),
            credentials: GoogleCredentialStore::new(),
            progress: ProgressSink::default(),
            op_lock: Mutex::new(()),
        }
    }

    pub fn progress_snapshot(&self) -> CloudBackupProgress {
        self.progress.snapshot()
    }

    pub fn cancel_transfer(&self) {
        self.progress.cancel();
    }

    pub fn status(&self, auth: &AccountAuthService) -> CloudBackupStatus {
        let view = auth.account_view();
        let keyring_available = self.credentials.probe_available();
        let (google_connected, email) = if view.signed_in {
            if let Some(user_id) = view.user_id.as_deref() {
                match self.credentials.load(user_id) {
                    Ok(Some(tokens)) => (true, tokens.account_email.clone()),
                    _ => (false, None),
                }
            } else {
                (false, None)
            }
        } else {
            (false, None)
        };
        CloudBackupStatus {
            account_signed_in: view.signed_in,
            google_configured: self.google_config.is_configured(),
            google_connected,
            google_account_email: email,
            keyring_available,
        }
    }

    pub fn connect_google(&self, auth: &AccountAuthService) -> Result<CloudBackupStatus, CloudBackupError> {
        let user_id = require_virelai_user_id(auth)?;
        let _guard = self
            .op_lock
            .lock()
            .map_err(|_| CloudBackupError::Internal("cloud backup lock poisoned".into()))?;
        if !self.google_config.is_configured() {
            return Err(CloudBackupError::GoogleNotConfigured);
        }
        if !self.credentials.probe_available() {
            return Err(CloudBackupError::KeyringUnavailable);
        }

        self.progress.begin(
            "oauth",
            "Waiting for Google authorization in the browser",
        );
        let result = (|| {
            let oauth = GoogleOauthClient::new(self.google_config.clone())?;
            let mut tokens =
                oauth.authorize_interactive(|| self.progress.is_cancelled())?;
            let drive = GoogleDriveClient::new()?;
            if let Ok(Some(email)) = drive.fetch_user_email(&tokens.access_token) {
                tokens.account_email = Some(email);
            }

            // Persist refresh token only — keeps Windows Credential Manager under
            // size limits and avoids storing a short-lived access token at rest.
            let access_for_setup = tokens.access_token.clone();
            let mut stored = tokens.clone();
            stored.access_token.clear();
            stored.access_expires_at_unix = 0;
            self.credentials.save(&user_id, &stored)?;

            // Folder bootstrap is best-effort; connection succeeds once tokens are saved.
            let _ = drive.ensure_backup_folder(&access_for_setup);
            Ok(self.status(auth))
        })();
        self.progress.finish();
        result
    }

    pub fn disconnect_google(
        &self,
        auth: &AccountAuthService,
    ) -> Result<CloudBackupStatus, CloudBackupError> {
        let user_id = require_virelai_user_id(auth)?;
        let _guard = self
            .op_lock
            .lock()
            .map_err(|_| CloudBackupError::Internal("cloud backup lock poisoned".into()))?;

        if let Ok(Some(tokens)) = self.credentials.load(&user_id) {
            if self.google_config.is_configured() {
                if let Ok(oauth) = GoogleOauthClient::new(self.google_config.clone()) {
                    let _ = oauth.revoke_token(&tokens.refresh_token);
                }
            }
        }
        self.credentials.delete(&user_id)?;
        Ok(self.status(auth))
    }

    /// Best-effort cleanup after Virelai account deletion (no signed-in session required).
    pub fn forget_google_for_user(&self, user_id: &str) {
        let Ok(_guard) = self.op_lock.lock() else {
            return;
        };
        let _ = self.credentials.delete(user_id);
    }

    pub fn list_backups(
        &self,
        auth: &AccountAuthService,
    ) -> Result<Vec<CloudRemoteBackup>, CloudBackupError> {
        let user_id = require_virelai_user_id(auth)?;
        let access = self.access_token_for_user(&user_id)?;
        let drive = GoogleDriveClient::new()?;
        let items = drive.list_backups(&access)?;
        Ok(items.into_iter().map(into_remote).collect())
    }

    pub fn create_backup(
        &self,
        auth: &AccountAuthService,
        db: &Db,
        password: &str,
        work_parent: &Path,
    ) -> Result<CreateCloudBackupReport, CloudBackupError> {
        let user_id = require_virelai_user_id(auth)?;
        let _guard = self
            .op_lock
            .lock()
            .map_err(|_| CloudBackupError::Internal("cloud backup lock poisoned".into()))?;

        self.progress.begin("export", "Creating encrypted backup");
        let work_dir = allocate_work_dir(work_parent, ".virelai-cloud-upload")?;
        let mut work_guard = TempDirGuard::new(work_dir.clone());
        let local_path = work_dir.join(format!("upload.{PACKAGE_EXTENSION}"));

        let export = encrypted_backup::export_encrypted_backup(db, &local_path, password)
            .map_err(CloudBackupError::from)?;
        self.progress.begin("upload", "Uploading to Google Drive");

        let access = self.access_token_for_user(&user_id)?;
        let drive = GoogleDriveClient::new()?;
        let folder_id = drive.ensure_backup_folder(&access)?;
        let file_name = format!(
            "virelai-{}-{}.{}",
            sanitize_id(&export.backup_id),
            sanitize_timestamp(&export.created_at_utc),
            PACKAGE_EXTENSION
        );
        let remote = drive.upload_backup(
            &access,
            &folder_id,
            &local_path,
            &file_name,
            &export.backup_id,
            &self.progress,
        )?;
        work_guard.cleanup();
        self.progress.finish();

        Ok(CreateCloudBackupReport {
            remote: into_remote(remote),
            local_backup_id: export.backup_id,
            created_at_utc: export.created_at_utc,
            size_bytes: export.size_bytes,
        })
    }

    pub fn delete_backup(
        &self,
        auth: &AccountAuthService,
        remote_id: &str,
    ) -> Result<(), CloudBackupError> {
        let user_id = require_virelai_user_id(auth)?;
        let _guard = self
            .op_lock
            .lock()
            .map_err(|_| CloudBackupError::Internal("cloud backup lock poisoned".into()))?;
        let access = self.access_token_for_user(&user_id)?;
        let drive = GoogleDriveClient::new()?;
        drive.delete_backup(&access, remote_id)
    }

    pub fn restore_backup(
        &self,
        auth: &AccountAuthService,
        db: &Db,
        remote_id: &str,
        password: &str,
        work_parent: &Path,
    ) -> Result<RestoreCloudBackupReport, CloudBackupError> {
        let user_id = require_virelai_user_id(auth)?;
        let _guard = self
            .op_lock
            .lock()
            .map_err(|_| CloudBackupError::Internal("cloud backup lock poisoned".into()))?;

        self.progress.begin("download", "Downloading cloud backup");
        let work_dir = allocate_work_dir(work_parent, ".virelai-cloud-download")?;
        let mut work_guard = TempDirGuard::new(work_dir.clone());
        let local_path = work_dir.join(format!("download.{PACKAGE_EXTENSION}"));

        let access = self.access_token_for_user(&user_id)?;
        let drive = GoogleDriveClient::new()?;
        let remote = drive.download_backup(&access, remote_id, &local_path, &self.progress)?;

        // Verify package before touching live DB (password check).
        encrypted_backup::verify_encrypted_backup_password(&local_path, password)
            .map_err(CloudBackupError::from)?;

        self.progress.begin("restore", "Restoring encrypted backup");
        let imported: EncryptedBackupImportReport =
            encrypted_backup::import_encrypted_backup(db, &local_path, password)
                .map_err(CloudBackupError::from)?;

        work_guard.cleanup();
        self.progress.finish();

        Ok(RestoreCloudBackupReport {
            remote: into_remote(remote),
            restore: imported.restore,
            format_version: imported.format_version,
            schema_migration_head: imported.schema_migration_head,
        })
    }

    fn access_token_for_user(&self, user_id: &str) -> Result<String, CloudBackupError> {
        let mut tokens = self
            .credentials
            .load(user_id)?
            .ok_or(CloudBackupError::GoogleAuthRequired)?;
        if tokens.access_valid(now_unix()) {
            return Ok(tokens.access_token.clone());
        }
        if !self.google_config.is_configured() {
            return Err(CloudBackupError::GoogleNotConfigured);
        }
        let oauth = GoogleOauthClient::new(self.google_config.clone())?;
        let (access, expires) = oauth.refresh_access_token(&tokens.refresh_token)?;
        tokens.access_token = access.clone();
        tokens.access_expires_at_unix = expires;
        self.credentials.save(user_id, &tokens)?;
        Ok(access)
    }
}

fn into_remote(item: DriveBackupItem) -> CloudRemoteBackup {
    CloudRemoteBackup {
        id: item.id,
        name: item.name,
        size_bytes: item.size_bytes,
        created_at_utc: item.created_at_utc,
        backup_id: item.backup_id,
    }
}

fn sanitize_id(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(36)
        .collect()
}

fn sanitize_timestamp(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .take(20)
        .collect::<String>()
        .pipe(|s| {
            if s.is_empty() {
                time_util::utc_now_iso()
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric())
                    .take(20)
                    .collect()
            } else {
                s
            }
        })
}

trait Pipe: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}
impl<T> Pipe for T {}

fn allocate_work_dir(parent: &Path, prefix: &str) -> Result<PathBuf, CloudBackupError> {
    if !parent.exists() {
        fs::create_dir_all(parent).map_err(|e| {
            CloudBackupError::Io(format!("failed to create cloud backup work parent: {e}"))
        })?;
    }
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for attempt in 0..32 {
        let name = format!(
            "{prefix}-{}-{}-{}-{attempt}",
            std::process::id(),
            nanos,
            &Uuid::new_v4().to_string()[..8]
        );
        let candidate = parent.join(name);
        if !candidate.exists() {
            fs::create_dir_all(&candidate).map_err(|e| {
                CloudBackupError::Io(format!("failed to create cloud backup work dir: {e}"))
            })?;
            return Ok(candidate);
        }
    }
    Err(CloudBackupError::Io(
        "failed to allocate cloud backup work directory".into(),
    ))
}

struct TempDirGuard {
    path: Option<PathBuf>,
}

impl TempDirGuard {
    fn new(path: PathBuf) -> Self {
        Self { path: Some(path) }
    }

    fn cleanup(&mut self) {
        if let Some(path) = self.path.take() {
            let _ = fs::remove_dir_all(path);
        }
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        self.cleanup();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::account::AccountAuthService;

    #[test]
    fn status_unsigned_is_not_connected() {
        let service = CloudBackupService::bootstrap();
        let auth = AccountAuthService::bootstrap_signed_out_for_tests();
        let status = service.status(&auth);
        assert!(!status.account_signed_in);
        assert!(!status.google_connected);
    }

    #[test]
    fn create_requires_account() {
        let service = CloudBackupService::bootstrap();
        let auth = AccountAuthService::bootstrap_signed_out_for_tests();
        // Db path unused because gate fails first — still need a placeholder Db.
        let dir = std::env::temp_dir().join(format!(
            "virelai-cloud-gate-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::create_dir_all(&dir);
        let db = Db {
            connection: Mutex::new(None),
            path: dir.join("virelai.sqlite"),
        };
        let err = service
            .create_backup(&auth, &db, "password-ok!", &dir)
            .expect_err("unsigned");
        assert_eq!(err, CloudBackupError::AccountRequired);
        let _ = fs::remove_dir_all(dir);
    }
}
