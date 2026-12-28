use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;
use crate::models::ScratchNote;

pub fn list_all(connection: &Connection) -> Result<Vec<ScratchNote>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, title, body, sort_order, created_at, updated_at
         FROM scratch_notes
         ORDER BY sort_order ASC, updated_at DESC",
    )?;
    let rows = statement.query_map([], map_note)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn get_by_id(connection: &Connection, id: &str) -> Result<Option<ScratchNote>, AppError> {
    connection
        .query_row(
            "SELECT id, title, body, sort_order, created_at, updated_at
             FROM scratch_notes
             WHERE id = ?1",
            [id],
            map_note,
        )
        .optional()
        .map_err(AppError::from)
}

pub fn next_sort_order(connection: &Connection) -> Result<i64, AppError> {
    let max: i64 = connection.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) FROM scratch_notes",
        [],
        |row| row.get(0),
    )?;
    Ok(max + 1)
}

pub fn insert(connection: &Connection, note: &ScratchNote) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO scratch_notes (id, title, body, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            note.id,
            note.title,
            note.body,
            note.sort_order,
            note.created_at,
            note.updated_at
        ],
    )?;
    Ok(())
}

pub fn update(
    connection: &Connection,
    id: &str,
    title: &str,
    body: &str,
    updated_at: &str,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE scratch_notes
         SET title = ?2, body = ?3, updated_at = ?4
         WHERE id = ?1",
        params![id, title, body, updated_at],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("scratch note not found: {id}")));
    }
    Ok(())
}

pub fn delete(connection: &Connection, id: &str) -> Result<(), AppError> {
    let changed = connection.execute("DELETE FROM scratch_notes WHERE id = ?1", [id])?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("scratch note not found: {id}")));
    }
    Ok(())
}

fn map_note(row: &rusqlite::Row<'_>) -> Result<ScratchNote, rusqlite::Error> {
    Ok(ScratchNote {
        id: row.get(0)?,
        title: row.get(1)?,
        body: row.get(2)?,
        sort_order: row.get(3)?,
        created_at: row.get(4)?,
        updated_at: row.get(5)?,
    })
}
