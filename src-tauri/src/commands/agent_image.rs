use std::path::PathBuf;
use std::sync::Arc;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use tauri::State;

use crate::error::{AppError, CommandError};
use crate::services::agent_image_staging::{
    AgentImageStagingStore, StagedAgentImagePayload, StagedAgentImageView,
};

#[tauri::command]
pub fn agent_stage_image(
    staging: State<'_, Arc<AgentImageStagingStore>>,
    data_base64: String,
    mime: String,
    label: Option<String>,
) -> Result<StagedAgentImageView, CommandError> {
    Ok(staging.stage_base64(
        &data_base64,
        &mime,
        label.unwrap_or_else(|| "image".into()),
    )?)
}

#[tauri::command]
pub fn agent_stage_image_from_path(
    staging: State<'_, Arc<AgentImageStagingStore>>,
    path: String,
) -> Result<StagedAgentImageView, CommandError> {
    Ok(staging.stage_from_path(&path)?)
}

#[tauri::command]
pub fn agent_get_staged_image(
    staging: State<'_, Arc<AgentImageStagingStore>>,
    id: String,
) -> Result<StagedAgentImagePayload, CommandError> {
    Ok(staging.get(&id)?.to_payload())
}

#[tauri::command]
pub fn agent_discard_staged_image(
    staging: State<'_, Arc<AgentImageStagingStore>>,
    id: String,
) -> Result<(), CommandError> {
    staging.remove(&id)?;
    Ok(())
}

/// Write a user-chosen export path from base64 image bytes (chat / staging export).
#[tauri::command]
pub fn export_base64_image_to_path(
    destination_path: String,
    data_base64: String,
) -> Result<(), CommandError> {
    let bytes = BASE64.decode(data_base64.trim()).map_err(|_| {
        AppError::Validation("image payload is not valid base64".to_string())
    })?;
    if bytes.is_empty() {
        return Err(AppError::Validation("image payload is empty".to_string()).into());
    }
    let path = PathBuf::from(&destination_path);
    if path.as_os_str().is_empty() {
        return Err(AppError::Validation("export destination path is empty".to_string()).into());
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() && !parent.is_dir() {
            return Err(AppError::Validation(
                "export destination folder does not exist".to_string(),
            )
            .into());
        }
    }
    std::fs::write(&path, &bytes)
        .map_err(|e| AppError::Io(format!("could not write image file: {e}")))?;
    Ok(())
}
