use rusqlite::Connection;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{CreateScratchNoteInput, ScratchNote, UpdateScratchNoteInput};
use crate::repositories::scratch_repository;
use crate::time_util::utc_now_iso;

const TITLE_MAX: usize = 200;
const BODY_MAX: usize = 200_000;

pub fn list_notes(connection: &Connection) -> Result<Vec<ScratchNote>, AppError> {
    scratch_repository::list_all(connection)
}

pub fn get_note(connection: &Connection, id: &str) -> Result<ScratchNote, AppError> {
    scratch_repository::get_by_id(connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("scratch note not found: {id}")))
}

pub fn create_note(
    connection: &Connection,
    input: CreateScratchNoteInput,
) -> Result<ScratchNote, AppError> {
    let title = normalize_title(input.title.as_deref().unwrap_or(""))?;
    let body = normalize_body(input.body.as_deref().unwrap_or(""))?;
    let now = utc_now_iso();
    let note = ScratchNote {
        id: Uuid::new_v4().to_string(),
        title,
        body,
        sort_order: scratch_repository::next_sort_order(connection)?,
        created_at: now.clone(),
        updated_at: now,
    };
    scratch_repository::insert(connection, &note)?;
    Ok(note)
}

pub fn update_note(
    connection: &Connection,
    input: UpdateScratchNoteInput,
) -> Result<ScratchNote, AppError> {
    let title = normalize_title(&input.title)?;
    let body = normalize_body(&input.body)?;
    let updated_at = utc_now_iso();
    scratch_repository::update(connection, &input.id, &title, &body, &updated_at)?;
    get_note(connection, &input.id)
}

pub fn delete_note(connection: &Connection, id: &str) -> Result<(), AppError> {
    scratch_repository::delete(connection, id)
}

fn normalize_title(raw: &str) -> Result<String, AppError> {
    let title = raw.trim();
    if title.is_empty() {
        return Ok("Untitled note".to_string());
    }
    if title.chars().count() > TITLE_MAX {
        return Err(AppError::Validation(format!(
            "title exceeds {TITLE_MAX} characters"
        )));
    }
    Ok(title.to_string())
}

fn normalize_body(raw: &str) -> Result<String, AppError> {
    if raw.chars().count() > BODY_MAX {
        return Err(AppError::Validation(format!(
            "body exceeds {BODY_MAX} characters"
        )));
    }
    Ok(raw.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn create_update_list_delete_note() {
        let conn = db::open_memory_migrated().expect("db");
        let created = create_note(
            &conn,
            CreateScratchNoteInput {
                title: Some("Idea".into()),
                body: Some("hello".into()),
            },
        )
        .unwrap();
        assert_eq!(created.title, "Idea");
        assert_eq!(list_notes(&conn).unwrap().len(), 1);

        let updated = update_note(
            &conn,
            UpdateScratchNoteInput {
                id: created.id.clone(),
                title: "Idea 2".into(),
                body: "world".into(),
            },
        )
        .unwrap();
        assert_eq!(updated.title, "Idea 2");
        assert_eq!(updated.body, "world");

        delete_note(&conn, &created.id).unwrap();
        assert!(list_notes(&conn).unwrap().is_empty());
    }
}
