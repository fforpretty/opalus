use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct MediaAssetRow {
    pub id: String,
    pub project_id: String,
    pub mime: String,
    pub byte_size: i64,
    pub sha256: String,
    pub bytes: Vec<u8>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone)]
pub struct MediaAssetMetaRow {
    pub id: String,
    pub project_id: String,
    pub mime: String,
    pub byte_size: i64,
    pub sha256: String,
    pub created_at: String,
    pub updated_at: String,
}

pub fn insert(connection: &Connection, row: &MediaAssetRow) -> Result<(), AppError> {
    connection
        .execute(
            "INSERT INTO media_assets (
                id, project_id, mime, byte_size, sha256, bytes, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                row.id,
                row.project_id,
                row.mime,
                row.byte_size,
                row.sha256,
                row.bytes,
                row.created_at,
                row.updated_at,
            ],
        )
        .map_err(|e| AppError::Database(format!("insert media_assets failed: {e}")))?;
    Ok(())
}

pub fn get_by_id(
    connection: &Connection,
    id: &str,
) -> Result<Option<MediaAssetRow>, AppError> {
    let mut statement = connection
        .prepare(
            "SELECT id, project_id, mime, byte_size, sha256, bytes, created_at, updated_at
             FROM media_assets WHERE id = ?1",
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
    statement
        .query_row(params![id], map_full)
        .optional()
        .map_err(|e| AppError::Database(e.to_string()))
}

pub fn get_meta_by_id(
    connection: &Connection,
    id: &str,
) -> Result<Option<MediaAssetMetaRow>, AppError> {
    let mut statement = connection
        .prepare(
            "SELECT id, project_id, mime, byte_size, sha256, created_at, updated_at
             FROM media_assets WHERE id = ?1",
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
    statement
        .query_row(params![id], map_meta)
        .optional()
        .map_err(|e| AppError::Database(e.to_string()))
}

pub fn find_by_project_sha(
    connection: &Connection,
    project_id: &str,
    sha256: &str,
) -> Result<Option<MediaAssetMetaRow>, AppError> {
    let mut statement = connection
        .prepare(
            "SELECT id, project_id, mime, byte_size, sha256, created_at, updated_at
             FROM media_assets WHERE project_id = ?1 AND sha256 = ?2",
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
    statement
        .query_row(params![project_id, sha256], map_meta)
        .optional()
        .map_err(|e| AppError::Database(e.to_string()))
}

fn map_full(row: &rusqlite::Row<'_>) -> Result<MediaAssetRow, rusqlite::Error> {
    Ok(MediaAssetRow {
        id: row.get(0)?,
        project_id: row.get(1)?,
        mime: row.get(2)?,
        byte_size: row.get(3)?,
        sha256: row.get(4)?,
        bytes: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}

fn map_meta(row: &rusqlite::Row<'_>) -> Result<MediaAssetMetaRow, rusqlite::Error> {
    Ok(MediaAssetMetaRow {
        id: row.get(0)?,
        project_id: row.get(1)?,
        mime: row.get(2)?,
        byte_size: row.get(3)?,
        sha256: row.get(4)?,
        created_at: row.get(5)?,
        updated_at: row.get(6)?,
    })
}
