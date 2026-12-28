use tauri::State;

use crate::commands::db_lock::lock_db;
use crate::db::Db;
use crate::error::CommandError;
use crate::models::{
    CreateScratchNoteInput, CreateStoryBriefInput, ScratchNote, StoryBrief, UpdateScratchNoteInput,
    UpdateStoryBriefInput,
};
use crate::services::{scratch_service, story_brief_service};

#[tauri::command]
pub fn list_scratch_notes(db: State<'_, Db>) -> Result<Vec<ScratchNote>, CommandError> {
    let connection = lock_db(&db)?;
    Ok(scratch_service::list_notes(&connection)?)
}

#[tauri::command]
pub fn get_scratch_note(db: State<'_, Db>, id: String) -> Result<ScratchNote, CommandError> {
    let connection = lock_db(&db)?;
    Ok(scratch_service::get_note(&connection, &id)?)
}

#[tauri::command]
pub fn create_scratch_note(
    db: State<'_, Db>,
    title: Option<String>,
    body: Option<String>,
) -> Result<ScratchNote, CommandError> {
    let connection = lock_db(&db)?;
    Ok(scratch_service::create_note(
        &connection,
        CreateScratchNoteInput { title, body },
    )?)
}

#[tauri::command]
pub fn update_scratch_note(
    db: State<'_, Db>,
    id: String,
    title: String,
    body: String,
) -> Result<ScratchNote, CommandError> {
    let connection = lock_db(&db)?;
    Ok(scratch_service::update_note(
        &connection,
        UpdateScratchNoteInput { id, title, body },
    )?)
}

#[tauri::command]
pub fn delete_scratch_note(db: State<'_, Db>, id: String) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(scratch_service::delete_note(&connection, &id)?)
}

#[tauri::command]
pub fn list_story_briefs(db: State<'_, Db>) -> Result<Vec<StoryBrief>, CommandError> {
    let connection = lock_db(&db)?;
    Ok(story_brief_service::list_briefs(&connection)?)
}

#[tauri::command]
pub fn get_story_brief(db: State<'_, Db>, id: String) -> Result<StoryBrief, CommandError> {
    let connection = lock_db(&db)?;
    Ok(story_brief_service::get_brief(&connection, &id)?)
}

#[tauri::command]
pub fn create_story_brief(
    db: State<'_, Db>,
    title: Option<String>,
) -> Result<StoryBrief, CommandError> {
    let connection = lock_db(&db)?;
    Ok(story_brief_service::create_brief(
        &connection,
        CreateStoryBriefInput { title },
    )?)
}

#[tauri::command]
pub fn update_story_brief(
    db: State<'_, Db>,
    id: String,
    title: String,
    core_desire: String,
    core_event: String,
    core_midpoint: String,
    core_ending: String,
) -> Result<StoryBrief, CommandError> {
    let connection = lock_db(&db)?;
    Ok(story_brief_service::update_brief(
        &connection,
        UpdateStoryBriefInput {
            id,
            title,
            core_desire,
            core_event,
            core_midpoint,
            core_ending,
        },
    )?)
}

#[tauri::command]
pub fn delete_story_brief(db: State<'_, Db>, id: String) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(story_brief_service::delete_brief(&connection, &id)?)
}
