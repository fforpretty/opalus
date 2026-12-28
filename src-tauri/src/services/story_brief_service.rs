use rusqlite::Connection;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::{CreateStoryBriefInput, StoryBrief, UpdateStoryBriefInput};
use crate::repositories::story_brief_repository;
use crate::time_util::utc_now_iso;

const TITLE_MAX: usize = 200;
const FIELD_MAX: usize = 20_000;

pub fn list_briefs(connection: &Connection) -> Result<Vec<StoryBrief>, AppError> {
    story_brief_repository::list_all(connection)
}

pub fn get_brief(connection: &Connection, id: &str) -> Result<StoryBrief, AppError> {
    story_brief_repository::get_by_id(connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("story brief not found: {id}")))
}

pub fn create_brief(
    connection: &Connection,
    input: CreateStoryBriefInput,
) -> Result<StoryBrief, AppError> {
    let title = normalize_title(input.title.as_deref().unwrap_or(""))?;
    let now = utc_now_iso();
    let brief = StoryBrief {
        id: Uuid::new_v4().to_string(),
        title,
        core_desire: String::new(),
        core_event: String::new(),
        core_midpoint: String::new(),
        core_ending: String::new(),
        sort_order: story_brief_repository::next_sort_order(connection)?,
        created_at: now.clone(),
        updated_at: now,
    };
    story_brief_repository::insert(connection, &brief)?;
    Ok(brief)
}

pub fn update_brief(
    connection: &Connection,
    input: UpdateStoryBriefInput,
) -> Result<StoryBrief, AppError> {
    let title = normalize_title(&input.title)?;
    let existing = get_brief(connection, &input.id)?;
    let brief = StoryBrief {
        id: input.id.clone(),
        title,
        core_desire: normalize_field(&input.core_desire, "core_desire")?,
        core_event: normalize_field(&input.core_event, "core_event")?,
        core_midpoint: normalize_field(&input.core_midpoint, "core_midpoint")?,
        core_ending: normalize_field(&input.core_ending, "core_ending")?,
        sort_order: existing.sort_order,
        created_at: existing.created_at,
        updated_at: utc_now_iso(),
    };
    story_brief_repository::update(connection, &brief)?;
    get_brief(connection, &input.id)
}

pub fn delete_brief(connection: &Connection, id: &str) -> Result<(), AppError> {
    story_brief_repository::delete(connection, id)
}

fn normalize_title(raw: &str) -> Result<String, AppError> {
    let title = raw.trim();
    if title.is_empty() {
        return Ok("Untitled brief".to_string());
    }
    if title.chars().count() > TITLE_MAX {
        return Err(AppError::Validation(format!(
            "title exceeds {TITLE_MAX} characters"
        )));
    }
    Ok(title.to_string())
}

fn normalize_field(raw: &str, name: &str) -> Result<String, AppError> {
    if raw.chars().count() > FIELD_MAX {
        return Err(AppError::Validation(format!(
            "{name} exceeds {FIELD_MAX} characters"
        )));
    }
    Ok(raw.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn create_update_list_delete_core_fields() {
        let conn = db::open_memory_migrated().expect("db");
        let created = create_brief(
            &conn,
            CreateStoryBriefInput {
                title: Some("My story".into()),
            },
        )
        .unwrap();
        assert!(created.core_desire.is_empty());

        let updated = update_brief(
            &conn,
            UpdateStoryBriefInput {
                id: created.id.clone(),
                title: "My story".into(),
                core_desire: "Wants home, must leave tonight.".into(),
                core_event: "The letter arrives.".into(),
                core_midpoint: "Learns the ally was the enemy.".into(),
                core_ending: "Saves the town, loses the old self.".into(),
            },
        )
        .unwrap();
        assert_eq!(updated.core_desire, "Wants home, must leave tonight.");
        assert_eq!(updated.core_event, "The letter arrives.");
        assert_eq!(updated.core_midpoint, "Learns the ally was the enemy.");
        assert_eq!(updated.core_ending, "Saves the town, loses the old self.");
        assert_eq!(list_briefs(&conn).unwrap().len(), 1);
        delete_brief(&conn, &created.id).unwrap();
        assert!(list_briefs(&conn).unwrap().is_empty());
    }
}
