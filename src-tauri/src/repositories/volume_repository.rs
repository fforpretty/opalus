use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;
use crate::models::{Volume, VolumeMatter};

pub fn list_by_project(connection: &Connection, project_id: &str) -> Result<Vec<Volume>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, project_id, title, description, matter, sort_order, created_at, updated_at
         FROM volumes
         WHERE project_id = ?1
         ORDER BY CASE matter
             WHEN 'front' THEN 0
             WHEN 'body' THEN 1
             ELSE 2
         END ASC, sort_order ASC, title ASC",
    )?;
    let rows = statement.query_map([project_id], map_volume)?;
    let mut volumes = Vec::new();
    for row in rows {
        volumes.push(row?);
    }
    Ok(volumes)
}

pub fn list_by_project_matter(
    connection: &Connection,
    project_id: &str,
    matter: VolumeMatter,
) -> Result<Vec<Volume>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, project_id, title, description, matter, sort_order, created_at, updated_at
         FROM volumes
         WHERE project_id = ?1 AND matter = ?2
         ORDER BY sort_order ASC, title ASC",
    )?;
    let rows = statement.query_map(params![project_id, matter.as_str()], map_volume)?;
    let mut volumes = Vec::new();
    for row in rows {
        volumes.push(row?);
    }
    Ok(volumes)
}

pub fn get_by_id(connection: &Connection, id: &str) -> Result<Option<Volume>, AppError> {
    connection
        .query_row(
            "SELECT id, project_id, title, description, matter, sort_order, created_at, updated_at
             FROM volumes
             WHERE id = ?1",
            [id],
            map_volume,
        )
        .optional()
        .map_err(AppError::from)
}

pub fn get_section_volume(
    connection: &Connection,
    project_id: &str,
    matter: VolumeMatter,
) -> Result<Option<Volume>, AppError> {
    if matter == VolumeMatter::Body {
        return Err(AppError::Validation(
            "section volumes must be front or back".to_string(),
        ));
    }
    connection
        .query_row(
            "SELECT id, project_id, title, description, matter, sort_order, created_at, updated_at
             FROM volumes
             WHERE project_id = ?1 AND matter = ?2
             ORDER BY sort_order ASC, title ASC
             LIMIT 1",
            params![project_id, matter.as_str()],
            map_volume,
        )
        .optional()
        .map_err(AppError::from)
}

pub fn next_sort_order(connection: &Connection, project_id: &str) -> Result<i64, AppError> {
    next_sort_order_for_matter(connection, project_id, VolumeMatter::Body)
}

pub fn next_sort_order_for_matter(
    connection: &Connection,
    project_id: &str,
    matter: VolumeMatter,
) -> Result<i64, AppError> {
    let max: Option<i64> = connection.query_row(
        "SELECT MAX(sort_order) FROM volumes WHERE project_id = ?1 AND matter = ?2",
        params![project_id, matter.as_str()],
        |row| row.get(0),
    )?;
    Ok(max.unwrap_or(-1) + 1)
}

pub fn insert(connection: &Connection, volume: &Volume) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO volumes (
            id, project_id, title, description, matter, sort_order, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            volume.id,
            volume.project_id,
            volume.title,
            volume.description,
            volume.matter.as_str(),
            volume.sort_order,
            volume.created_at,
            volume.updated_at
        ],
    )?;
    Ok(())
}

pub fn update(connection: &Connection, volume: &Volume) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE volumes
         SET title = ?2, description = ?3, updated_at = ?4
         WHERE id = ?1",
        params![
            volume.id,
            volume.title,
            volume.description,
            volume.updated_at
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "volume not found: {}",
            volume.id
        )));
    }
    Ok(())
}

pub fn set_sort_order(
    connection: &Connection,
    id: &str,
    sort_order: i64,
    updated_at: &str,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE volumes SET sort_order = ?2, updated_at = ?3 WHERE id = ?1",
        params![id, sort_order, updated_at],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("volume not found: {id}")));
    }
    Ok(())
}

pub fn delete(connection: &Connection, id: &str) -> Result<(), AppError> {
    let changed = connection.execute("DELETE FROM volumes WHERE id = ?1", [id])?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("volume not found: {id}")));
    }
    Ok(())
}

pub fn count_chapters(connection: &Connection, volume_id: &str) -> Result<i64, AppError> {
    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM chapters WHERE volume_id = ?1",
        [volume_id],
        |row| row.get(0),
    )?;
    Ok(count)
}

fn map_volume(row: &rusqlite::Row<'_>) -> rusqlite::Result<Volume> {
    let matter_raw: String = row.get(4)?;
    let matter = VolumeMatter::parse(&matter_raw).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            4,
            rusqlite::types::Type::Text,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("invalid volume matter: {matter_raw}"),
            )),
        )
    })?;
    Ok(Volume {
        id: row.get(0)?,
        project_id: row.get(1)?,
        title: row.get(2)?,
        description: row.get(3)?,
        matter,
        sort_order: row.get(5)?,
        created_at: row.get(6)?,
        updated_at: row.get(7)?,
    })
}
