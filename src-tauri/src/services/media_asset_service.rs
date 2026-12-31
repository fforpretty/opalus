//! Chapter body illustrations stored as SQLite BLOBs (ADR-046).

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::error::AppError;
use crate::repositories::media_asset_repository::{self, MediaAssetRow};
use crate::services::project_guard;
use crate::time_util::utc_now_iso;

pub const MAX_MEDIA_ASSET_BYTES: usize = 5 * 1024 * 1024;
pub const MEDIA_URI_SCHEME: &str = "virelai-media://";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaAssetSummary {
    pub id: String,
    pub project_id: String,
    pub mime: String,
    pub byte_size: i64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaAssetPayload {
    pub id: String,
    pub project_id: String,
    pub mime: String,
    pub byte_size: i64,
    pub data_base64: String,
}

pub fn media_uri(id: &str) -> String {
    format!("{MEDIA_URI_SCHEME}{id}")
}

pub fn parse_media_uri(src: &str) -> Option<&str> {
    let trimmed = src.trim();
    trimmed
        .strip_prefix(MEDIA_URI_SCHEME)
        .filter(|id| !id.is_empty() && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-'))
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

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn mime_from_path(path: &std::path::Path) -> &'static str {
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

fn import_media_bytes(
    connection: &Connection,
    project_id: &str,
    bytes: Vec<u8>,
    claimed_mime: &str,
) -> Result<MediaAssetSummary, AppError> {
    project_guard::require_writable_project(connection, project_id)?;

    if bytes.is_empty() {
        return Err(AppError::Validation("image payload is empty".to_string()));
    }
    if bytes.len() > MAX_MEDIA_ASSET_BYTES {
        return Err(AppError::Validation(format!(
            "image is too large (max {} MB)",
            MAX_MEDIA_ASSET_BYTES / (1024 * 1024)
        )));
    }

    // Validate client claim is one of the allowed types; bytes decide the stored mime.
    let _ = normalize_mime(claimed_mime)?;
    let mime = sniff_mime(&bytes).ok_or_else(|| {
        AppError::Validation("could not detect a supported image format".to_string())
    })?;

    let digest = sha256_hex(&bytes);
    if let Some(existing) =
        media_asset_repository::find_by_project_sha(connection, project_id, &digest)?
    {
        return Ok(MediaAssetSummary {
            id: existing.id,
            project_id: existing.project_id,
            mime: existing.mime,
            byte_size: existing.byte_size,
            sha256: existing.sha256,
        });
    }

    let now = utc_now_iso();
    let id = Uuid::new_v4().to_string();
    let byte_size = bytes.len() as i64;
    let row = MediaAssetRow {
        id: id.clone(),
        project_id: project_id.to_string(),
        mime: mime.to_string(),
        byte_size,
        sha256: digest.clone(),
        bytes,
        created_at: now.clone(),
        updated_at: now,
    };
    media_asset_repository::insert(connection, &row)?;

    Ok(MediaAssetSummary {
        id,
        project_id: project_id.to_string(),
        mime: mime.to_string(),
        byte_size,
        sha256: digest,
    })
}

pub fn import_media_asset(
    connection: &Connection,
    project_id: &str,
    data_base64: &str,
    claimed_mime: &str,
) -> Result<MediaAssetSummary, AppError> {
    let bytes = BASE64.decode(data_base64.trim()).map_err(|_| {
        AppError::Validation("image payload is not valid base64".to_string())
    })?;
    import_media_bytes(connection, project_id, bytes, claimed_mime)
}

/// Import from a user-picked filesystem path (toolbar file dialog).
pub fn import_media_asset_from_path(
    connection: &Connection,
    project_id: &str,
    path: &str,
) -> Result<MediaAssetSummary, AppError> {
    let path = std::path::Path::new(path);
    if !path.is_file() {
        return Err(AppError::Validation(
            "image path is not a readable file".to_string(),
        ));
    }
    let bytes = std::fs::read(path).map_err(|e| {
        AppError::Io(format!("could not read image file: {e}"))
    })?;
    import_media_bytes(connection, project_id, bytes, mime_from_path(path))
}

pub fn get_media_asset(
    connection: &Connection,
    project_id: &str,
    id: &str,
) -> Result<MediaAssetPayload, AppError> {
    project_guard::require_existing_project(connection, project_id)?;
    let row = media_asset_repository::get_by_id(connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("media asset not found: {id}")))?;
    if row.project_id != project_id {
        return Err(AppError::NotFound(format!("media asset not found: {id}")));
    }
    Ok(MediaAssetPayload {
        id: row.id,
        project_id: row.project_id,
        mime: row.mime,
        byte_size: row.byte_size,
        data_base64: BASE64.encode(&row.bytes),
    })
}

pub fn get_media_bytes_for_project(
    connection: &Connection,
    project_id: &str,
    id: &str,
) -> Result<Option<(String, Vec<u8>)>, AppError> {
    let Some(row) = media_asset_repository::get_by_id(connection, id)? else {
        return Ok(None);
    };
    if row.project_id != project_id {
        return Ok(None);
    }
    Ok(Some((row.mime, row.bytes)))
}

/// Write a project-scoped media asset to a user-chosen path (right-click export).
pub fn export_media_asset_to_path(
    connection: &Connection,
    project_id: &str,
    id: &str,
    destination: &str,
) -> Result<(), AppError> {
    project_guard::require_existing_project(connection, project_id)?;
    let (_mime, bytes) = get_media_bytes_for_project(connection, project_id, id)?.ok_or_else(
        || AppError::NotFound(format!("media asset not found: {id}")),
    )?;
    let path = std::path::PathBuf::from(destination);
    if path.as_os_str().is_empty() {
        return Err(AppError::Validation(
            "export destination path is empty".to_string(),
        ));
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            return Err(AppError::Validation(
                "export destination folder does not exist".to_string(),
            ));
        }
    }
    std::fs::write(&path, &bytes).map_err(|e| {
        AppError::Io(format!("could not write image file: {e}"))
    })?;
    Ok(())
}

pub fn get_media_asset_summary(
    connection: &Connection,
    project_id: &str,
    id: &str,
) -> Result<MediaAssetSummary, AppError> {
    project_guard::require_existing_project(connection, project_id)?;
    let row = media_asset_repository::get_meta_by_id(connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("media asset not found: {id}")))?;
    if row.project_id != project_id {
        return Err(AppError::NotFound(format!("media asset not found: {id}")));
    }
    Ok(MediaAssetSummary {
        id: row.id,
        project_id: row.project_id,
        mime: row.mime,
        byte_size: row.byte_size,
        sha256: row.sha256,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_memory_migrated;
    use crate::models::{CreateProjectInput, ProjectStatus};
    use crate::services::project_service;

    fn tiny_png() -> Vec<u8> {
        // 1x1 PNG
        vec![
            0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48,
            0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00,
            0x00, 0x90, 0x77, 0x53, 0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x08,
            0xd7, 0x63, 0xf8, 0xff, 0xff, 0x3f, 0x00, 0x05, 0xfe, 0x02, 0xfe, 0xa7, 0x35, 0x81,
            0x84, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
        ]
    }

    #[test]
    fn import_and_get_roundtrip() {
        let conn = open_memory_migrated().unwrap();
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Media".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        let b64 = BASE64.encode(tiny_png());
        let summary =
            import_media_asset(&conn, &project.id, &b64, "image/png").unwrap();
        assert_eq!(summary.mime, "image/png");
        let again = import_media_asset(&conn, &project.id, &b64, "image/png").unwrap();
        assert_eq!(again.id, summary.id, "same sha should dedupe");
        let payload = get_media_asset(&conn, &project.id, &summary.id).unwrap();
        assert_eq!(payload.mime, "image/png");
        assert!(!payload.data_base64.is_empty());
        assert_eq!(parse_media_uri(&media_uri(&summary.id)), Some(summary.id.as_str()));
    }

    #[test]
    fn rejects_oversized() {
        let conn = open_memory_migrated().unwrap();
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Media".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        let mut bytes = tiny_png();
        bytes.resize(MAX_MEDIA_ASSET_BYTES + 1, 0);
        // Corrupt sniff — should fail format or size; force size path with valid header prefix
        let mut big = tiny_png();
        big.extend(std::iter::repeat_n(0u8, MAX_MEDIA_ASSET_BYTES));
        let err = import_media_asset(&conn, &project.id, &BASE64.encode(&big), "image/png")
            .unwrap_err();
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn import_from_path_roundtrip() {
        let conn = open_memory_migrated().unwrap();
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Media".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        let dir = std::env::temp_dir().join(format!("virelai-media-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("dot.png");
        std::fs::write(&path, tiny_png()).unwrap();
        let summary =
            import_media_asset_from_path(&conn, &project.id, path.to_str().unwrap()).unwrap();
        assert_eq!(summary.mime, "image/png");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn project_isolation() {
        let conn = open_memory_migrated().unwrap();
        let a = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "A".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        let b = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "B".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        let summary =
            import_media_asset(&conn, &a.id, &BASE64.encode(tiny_png()), "image/png").unwrap();
        let err = get_media_asset(&conn, &b.id, &summary.id).unwrap_err();
        assert!(matches!(err, AppError::NotFound(_)));
    }

    #[test]
    fn export_to_path_writes_bytes() {
        let conn = open_memory_migrated().unwrap();
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Media".into(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .unwrap();
        let summary =
            import_media_asset(&conn, &project.id, &BASE64.encode(tiny_png()), "image/png")
                .unwrap();
        let dir = std::env::temp_dir().join(format!("virelai-media-export-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("out.png");
        export_media_asset_to_path(&conn, &project.id, &summary.id, path.to_str().unwrap())
            .unwrap();
        let written = std::fs::read(&path).unwrap();
        assert_eq!(written, tiny_png());
        let meta = get_media_asset_summary(&conn, &project.id, &summary.id).unwrap();
        assert_eq!(meta.mime, "image/png");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
