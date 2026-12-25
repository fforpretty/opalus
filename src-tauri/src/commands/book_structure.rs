use tauri::State;

use crate::commands::db_lock::lock_db;
use crate::db::Db;
use crate::error::CommandError;
use crate::models::{ChapterRole, ChapterSummary, CreateMatterChapterInput};
use crate::services::book_structure_service::{self, BookSections};

#[tauri::command]
pub fn ensure_book_sections(
    db: State<'_, Db>,
    project_id: String,
) -> Result<BookSections, CommandError> {
    let connection = lock_db(&db)?;
    Ok(book_structure_service::ensure_book_sections(
        &connection,
        &project_id,
    )?)
}

#[tauri::command]
pub fn create_matter_chapter(
    db: State<'_, Db>,
    project_id: String,
    role: ChapterRole,
    title: Option<String>,
) -> Result<ChapterSummary, CommandError> {
    let connection = lock_db(&db)?;
    Ok(book_structure_service::create_matter_chapter(
        &connection,
        CreateMatterChapterInput {
            project_id,
            role,
            title,
        },
    )?)
}

#[tauri::command]
pub fn regenerate_toc(
    db: State<'_, Db>,
    project_id: String,
) -> Result<ChapterSummary, CommandError> {
    let connection = lock_db(&db)?;
    Ok(book_structure_service::regenerate_toc(
        &connection,
        &project_id,
    )?)
}
