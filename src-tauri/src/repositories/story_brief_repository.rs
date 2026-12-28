use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;
use crate::models::StoryBrief;

pub fn list_all(connection: &Connection) -> Result<Vec<StoryBrief>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, title,
                core_desire, core_event, core_midpoint, core_ending,
                sort_order, created_at, updated_at
         FROM story_briefs
         ORDER BY sort_order ASC, updated_at DESC",
    )?;
    let rows = statement.query_map([], map_brief)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn get_by_id(connection: &Connection, id: &str) -> Result<Option<StoryBrief>, AppError> {
    connection
        .query_row(
            "SELECT id, title,
                    core_desire, core_event, core_midpoint, core_ending,
                    sort_order, created_at, updated_at
             FROM story_briefs
             WHERE id = ?1",
            [id],
            map_brief,
        )
        .optional()
        .map_err(AppError::from)
}

pub fn next_sort_order(connection: &Connection) -> Result<i64, AppError> {
    let max: i64 = connection.query_row(
        "SELECT COALESCE(MAX(sort_order), -1) FROM story_briefs",
        [],
        |row| row.get(0),
    )?;
    Ok(max + 1)
}

pub fn insert(connection: &Connection, brief: &StoryBrief) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO story_briefs (
            id, title,
            core_desire, core_event, core_midpoint, core_ending,
            sort_order, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            brief.id,
            brief.title,
            brief.core_desire,
            brief.core_event,
            brief.core_midpoint,
            brief.core_ending,
            brief.sort_order,
            brief.created_at,
            brief.updated_at,
        ],
    )?;
    Ok(())
}

pub fn update(connection: &Connection, brief: &StoryBrief) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE story_briefs SET
            title = ?2,
            core_desire = ?3,
            core_event = ?4,
            core_midpoint = ?5,
            core_ending = ?6,
            updated_at = ?7
         WHERE id = ?1",
        params![
            brief.id,
            brief.title,
            brief.core_desire,
            brief.core_event,
            brief.core_midpoint,
            brief.core_ending,
            brief.updated_at,
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "story brief not found: {}",
            brief.id
        )));
    }
    Ok(())
}

pub fn delete(connection: &Connection, id: &str) -> Result<(), AppError> {
    let changed = connection.execute("DELETE FROM story_briefs WHERE id = ?1", [id])?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("story brief not found: {id}")));
    }
    Ok(())
}

fn map_brief(row: &rusqlite::Row<'_>) -> Result<StoryBrief, rusqlite::Error> {
    Ok(StoryBrief {
        id: row.get(0)?,
        title: row.get(1)?,
        core_desire: row.get(2)?,
        core_event: row.get(3)?,
        core_midpoint: row.get(4)?,
        core_ending: row.get(5)?,
        sort_order: row.get(6)?,
        created_at: row.get(7)?,
        updated_at: row.get(8)?,
    })
}
