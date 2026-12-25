use std::path::PathBuf;

use tauri::{AppHandle, Manager};

use crate::error::{AppError, CommandError};
use crate::services::editor_font_service::{
    clear_custom_editor_font, import_custom_editor_font, load_custom_editor_font,
    read_custom_editor_font_meta, CustomEditorFontMeta, CustomEditorFontPayload,
};

fn app_data_dir(app: &AppHandle) -> Result<PathBuf, AppError> {
    app.path()
        .app_data_dir()
        .map_err(|error| AppError::Internal(error.to_string()))
}

#[tauri::command]
pub fn import_editor_font(
    app: AppHandle,
    path: String,
) -> Result<CustomEditorFontMeta, CommandError> {
    let app_data = app_data_dir(&app)?;
    let source = PathBuf::from(path);
    Ok(import_custom_editor_font(&app_data, &source)?)
}

#[tauri::command]
pub fn get_editor_custom_font_meta(
    app: AppHandle,
) -> Result<Option<CustomEditorFontMeta>, CommandError> {
    let app_data = app_data_dir(&app)?;
    Ok(read_custom_editor_font_meta(&app_data)?)
}

#[tauri::command]
pub fn load_editor_custom_font(
    app: AppHandle,
) -> Result<Option<CustomEditorFontPayload>, CommandError> {
    let app_data = app_data_dir(&app)?;
    Ok(load_custom_editor_font(&app_data)?)
}

#[tauri::command]
pub fn clear_editor_custom_font(app: AppHandle) -> Result<(), CommandError> {
    let app_data = app_data_dir(&app)?;
    clear_custom_editor_font(&app_data)?;
    Ok(())
}
