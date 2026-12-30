//! Ephemeral Agent vision images (paste / file pick). Not written to media_assets.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::AppError;

pub const AGENT_IMAGE_STAGING_TTL_SECS: u64 = 3600;
pub const MAX_AGENT_STAGED_IMAGE_BYTES: usize = 5 * 1024 * 1024;
pub const MAX_AGENT_STAGED_IMAGES_PER_TURN: usize = 3;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StagedAgentImageView {
    pub id: String,
    pub mime: String,
    pub byte_size: i64,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StagedAgentImagePayload {
    pub id: String,
    pub mime: String,
    pub label: String,
    pub data_base64: String,
}

#[derive(Debug, Clone)]
pub struct StagedAgentImage {
    pub id: String,
    pub mime: String,
    pub label: String,
    pub bytes: Vec<u8>,
    pub created_at: Instant,
}

impl StagedAgentImage {
    pub fn to_view(&self) -> StagedAgentImageView {
        StagedAgentImageView {
            id: self.id.clone(),
            mime: self.mime.clone(),
            byte_size: self.bytes.len() as i64,
            label: self.label.clone(),
        }
    }

    pub fn data_url(&self) -> String {
        format!("data:{};base64,{}", self.mime, BASE64.encode(&self.bytes))
    }

    pub fn to_payload(&self) -> StagedAgentImagePayload {
        StagedAgentImagePayload {
            id: self.id.clone(),
            mime: self.mime.clone(),
            label: self.label.clone(),
            data_base64: BASE64.encode(&self.bytes),
        }
    }
}

pub struct AgentImageStagingStore {
    inner: Mutex<HashMap<String, StagedAgentImage>>,
}

impl Default for AgentImageStagingStore {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentImageStagingStore {
    pub fn new() -> Self {
        Self {
            inner: Mutex::new(HashMap::new()),
        }
    }

    pub fn stage_bytes(
        &self,
        bytes: Vec<u8>,
        claimed_mime: &str,
        label: String,
    ) -> Result<StagedAgentImageView, AppError> {
        self.purge_expired();
        if bytes.is_empty() {
            return Err(AppError::Validation("image payload is empty".to_string()));
        }
        if bytes.len() > MAX_AGENT_STAGED_IMAGE_BYTES {
            return Err(AppError::Validation(format!(
                "image is too large (max {} MB)",
                MAX_AGENT_STAGED_IMAGE_BYTES / (1024 * 1024)
            )));
        }
        let _ = normalize_mime(claimed_mime)?;
        let mime = sniff_mime(&bytes).ok_or_else(|| {
            AppError::Validation("could not detect a supported image format".to_string())
        })?;
        let id = Uuid::new_v4().to_string();
        let label = {
            let trimmed: String = label.trim().chars().take(200).collect();
            if trimmed.is_empty() {
                "image".to_string()
            } else {
                trimmed
            }
        };
        let staged = StagedAgentImage {
            id: id.clone(),
            mime: mime.to_string(),
            label,
            bytes,
            created_at: Instant::now(),
        };
        let view = staged.to_view();
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| AppError::Internal("agent image staging lock poisoned".into()))?;
        guard.insert(id, staged);
        Ok(view)
    }

    pub fn stage_base64(
        &self,
        data_base64: &str,
        claimed_mime: &str,
        label: String,
    ) -> Result<StagedAgentImageView, AppError> {
        let bytes = BASE64.decode(data_base64.trim()).map_err(|_| {
            AppError::Validation("image payload is not valid base64".to_string())
        })?;
        self.stage_bytes(bytes, claimed_mime, label)
    }

    pub fn stage_from_path(&self, path: &str) -> Result<StagedAgentImageView, AppError> {
        let path = Path::new(path);
        if !path.is_file() {
            return Err(AppError::Validation(
                "image path is not a readable file".to_string(),
            ));
        }
        let bytes = std::fs::read(path).map_err(|e| {
            AppError::Io(format!("could not read image file: {e}"))
        })?;
        let label = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("image")
            .to_string();
        self.stage_bytes(bytes, mime_from_path(path), label)
    }

    pub fn get(&self, id: &str) -> Result<StagedAgentImage, AppError> {
        self.purge_expired();
        let guard = self
            .inner
            .lock()
            .map_err(|_| AppError::Internal("agent image staging lock poisoned".into()))?;
        guard
            .get(id)
            .cloned()
            .ok_or_else(|| AppError::NotFound(format!("staged agent image not found: {id}")))
    }

    pub fn take_many(&self, ids: &[String]) -> Result<Vec<StagedAgentImage>, AppError> {
        self.purge_expired();
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| AppError::Internal("agent image staging lock poisoned".into()))?;
        let mut out = Vec::with_capacity(ids.len());
        for id in ids {
            let Some(img) = guard.remove(id) else {
                return Err(AppError::NotFound(format!(
                    "staged agent image not found: {id}"
                )));
            };
            out.push(img);
        }
        Ok(out)
    }

    pub fn remove(&self, id: &str) -> Result<(), AppError> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| AppError::Internal("agent image staging lock poisoned".into()))?;
        guard.remove(id);
        Ok(())
    }

    fn purge_expired(&self) {
        let ttl = Duration::from_secs(AGENT_IMAGE_STAGING_TTL_SECS);
        if let Ok(mut guard) = self.inner.lock() {
            guard.retain(|_, v| v.created_at.elapsed() <= ttl);
        }
    }
}

fn normalize_mime(raw: &str) -> Result<&'static str, AppError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "image/png" | "png" => Ok("image/png"),
        "image/jpeg" | "image/jpg" | "jpeg" | "jpg" => Ok("image/jpeg"),
        "image/webp" | "webp" => Ok("image/webp"),
        "image/gif" | "gif" => Ok("image/gif"),
        other => Err(AppError::Validation(format!(
            "unsupported image type: {other}; use png, jpeg, webp, or gif"
        ))),
    }
}

fn sniff_mime(bytes: &[u8]) -> Option<&'static str> {
    if bytes.len() >= 8 && bytes.starts_with(&[0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n']) {
        return Some("image/png");
    }
    if bytes.len() >= 3 && bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some("image/jpeg");
    }
    if bytes.len() >= 12
        && bytes.starts_with(b"RIFF")
        && bytes.get(8..12) == Some(b"WEBP")
    {
        return Some("image/webp");
    }
    if bytes.len() >= 6 && (bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a")) {
        return Some("image/gif");
    }
    None
}

fn mime_from_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        _ => "image/png",
    }
}

static GLOBAL: OnceLock<Arc<AgentImageStagingStore>> = OnceLock::new();

pub fn init_global(store: Arc<AgentImageStagingStore>) {
    let _ = GLOBAL.set(store);
}

pub fn global() -> Arc<AgentImageStagingStore> {
    GLOBAL
        .get_or_init(|| Arc::new(AgentImageStagingStore::new()))
        .clone()
}

/// Wall-clock helper kept for symmetry / future expiry metadata.
#[allow(dead_code)]
fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_png() -> Vec<u8> {
        vec![
            0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00,
            0x00, 0x90, 0x77, 0x53, 0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x08,
            0xd7, 0x63, 0xf8, 0xff, 0xff, 0x3f, 0x00, 0x05, 0xfe, 0x02, 0xfe, 0xa7, 0x35, 0x81,
            0x84, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
        ]
    }

    #[test]
    fn stage_and_take() {
        let store = AgentImageStagingStore::new();
        let view = store
            .stage_bytes(tiny_png(), "image/png", "dot.png".into())
            .unwrap();
        assert_eq!(view.mime, "image/png");
        let taken = store.take_many(&[view.id.clone()]).unwrap();
        assert_eq!(taken.len(), 1);
        assert!(store.get(&view.id).is_err());
        assert!(taken[0].data_url().starts_with("data:image/png;base64,"));
    }

    #[test]
    fn rejects_oversized() {
        let store = AgentImageStagingStore::new();
        let mut big = tiny_png();
        big.extend(std::iter::repeat_n(0u8, MAX_AGENT_STAGED_IMAGE_BYTES));
        let err = store
            .stage_bytes(big, "image/png", "big.png".into())
            .unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }
}
