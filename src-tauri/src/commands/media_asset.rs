use tauri::State;

use crate::commands::db_lock::lock_db;
use crate::db::Db;
use crate::error::CommandError;
use crate::services::media_asset_service::{
    export_media_asset_to_path, get_media_asset, get_media_asset_summary, import_media_asset,
    import_media_asset_from_path, MediaAssetPayload, MediaAssetSummary,
};

#[tauri::command]
pub fn import_media_asset_cmd(
    db: State<'_, Db>,
    project_id: String,
    data_base64: String,
    mime: String,
) -> Result<MediaAssetSummary, CommandError> {
    let connection = lock_db(&db)?;
    Ok(import_media_asset(
        &connection,
        &project_id,
        &data_base64,
        &mime,
    )?)
}

#[tauri::command]
pub fn import_media_asset_from_path_cmd(
    db: State<'_, Db>,
    project_id: String,
    path: String,
) -> Result<MediaAssetSummary, CommandError> {
    let connection = lock_db(&db)?;
    Ok(import_media_asset_from_path(
        &connection,
        &project_id,
        &path,
    )?)
}

#[tauri::command]
pub fn get_media_asset_cmd(
    db: State<'_, Db>,
    project_id: String,
    id: String,
) -> Result<MediaAssetPayload, CommandError> {
    let connection = lock_db(&db)?;
    Ok(get_media_asset(&connection, &project_id, &id)?)
}

#[tauri::command]
pub fn get_media_asset_summary_cmd(
    db: State<'_, Db>,
    project_id: String,
    id: String,
) -> Result<MediaAssetSummary, CommandError> {
    let connection = lock_db(&db)?;
    Ok(get_media_asset_summary(&connection, &project_id, &id)?)
}

#[tauri::command]
pub fn export_media_asset_to_path_cmd(
    db: State<'_, Db>,
    project_id: String,
    id: String,
    destination_path: String,
) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(export_media_asset_to_path(
        &connection,
        &project_id,
        &id,
        &destination_path,
    )?)
}
