use tauri::State;

use crate::commands::db_lock::lock_db;
use crate::db::Db;
use crate::error::CommandError;
use crate::services::{export_docx, export_pdf};

#[tauri::command]
pub fn export_project_pdf(
    db: State<'_, Db>,
    project_id: String,
    destination_path: String,
) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(export_pdf::export_project_to_path(
        &connection,
        &project_id,
        &destination_path,
    )?)
}

#[tauri::command]
pub fn export_chapter_pdf(
    db: State<'_, Db>,
    chapter_id: String,
    destination_path: String,
) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(export_pdf::export_chapter_to_path(
        &connection,
        &chapter_id,
        &destination_path,
    )?)
}

#[tauri::command]
pub fn export_body_pdf(
    db: State<'_, Db>,
    project_id: String,
    destination_path: String,
) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(export_pdf::export_body_to_path(
        &connection,
        &project_id,
        &destination_path,
    )?)
}

#[tauri::command]
pub fn export_volume_pdf(
    db: State<'_, Db>,
    volume_id: String,
    destination_path: String,
) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(export_pdf::export_volume_to_path(
        &connection,
        &volume_id,
        &destination_path,
    )?)
}

#[tauri::command]
pub fn export_project_docx(
    db: State<'_, Db>,
    project_id: String,
    destination_path: String,
) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(export_docx::export_project_to_path(
        &connection,
        &project_id,
        &destination_path,
    )?)
}

#[tauri::command]
pub fn export_chapter_docx(
    db: State<'_, Db>,
    chapter_id: String,
    destination_path: String,
) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(export_docx::export_chapter_to_path(
        &connection,
        &chapter_id,
        &destination_path,
    )?)
}

#[tauri::command]
pub fn export_body_docx(
    db: State<'_, Db>,
    project_id: String,
    destination_path: String,
) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(export_docx::export_body_to_path(
        &connection,
        &project_id,
        &destination_path,
    )?)
}

#[tauri::command]
pub fn export_volume_docx(
    db: State<'_, Db>,
    volume_id: String,
    destination_path: String,
) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(export_docx::export_volume_to_path(
        &connection,
        &volume_id,
        &destination_path,
    )?)
}
