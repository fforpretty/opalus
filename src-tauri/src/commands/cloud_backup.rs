//! Tauri commands for Google Drive cloud backup (Phase 2).

use tauri::{AppHandle, Manager};

use crate::account::AccountAuthService;
use crate::cloud_backup::{
    CloudBackupError, CloudBackupProgress, CloudBackupService, CloudBackupStatus,
    CloudRemoteBackup, CreateCloudBackupReport, RestoreCloudBackupReport,
};
use crate::db::Db;
use crate::error::{AppError, CommandError};

fn map_err(error: CloudBackupError) -> CommandError {
    CommandError::from(error)
}

fn join_err(error: impl std::fmt::Display) -> CommandError {
    CommandError::from(AppError::Internal(format!(
        "cloud backup task join failed: {error}"
    )))
}

#[tauri::command]
pub fn cloud_backup_status(
    app: AppHandle,
) -> Result<CloudBackupStatus, CommandError> {
    let auth = app.state::<AccountAuthService>();
    let cloud = app.state::<CloudBackupService>();
    Ok(cloud.status(auth.inner()))
}

/// Interactive Google OAuth: async + spawn_blocking so the UI stays responsive.
#[tauri::command]
pub async fn cloud_backup_connect_google(
    app: AppHandle,
) -> Result<CloudBackupStatus, CommandError> {
    let joined = tauri::async_runtime::spawn_blocking(move || {
        let auth = app.state::<AccountAuthService>();
        let cloud = app.state::<CloudBackupService>();
        cloud.connect_google(auth.inner()).map_err(map_err)
    })
    .await
    .map_err(join_err)?;
    joined
}

#[tauri::command]
pub async fn cloud_backup_disconnect_google(
    app: AppHandle,
) -> Result<CloudBackupStatus, CommandError> {
    let joined = tauri::async_runtime::spawn_blocking(move || {
        let auth = app.state::<AccountAuthService>();
        let cloud = app.state::<CloudBackupService>();
        cloud.disconnect_google(auth.inner()).map_err(map_err)
    })
    .await
    .map_err(join_err)?;
    joined
}

#[tauri::command]
pub async fn cloud_backup_list(
    app: AppHandle,
) -> Result<Vec<CloudRemoteBackup>, CommandError> {
    let joined = tauri::async_runtime::spawn_blocking(move || {
        let auth = app.state::<AccountAuthService>();
        let cloud = app.state::<CloudBackupService>();
        cloud.list_backups(auth.inner()).map_err(map_err)
    })
    .await
    .map_err(join_err)?;
    joined
}

#[tauri::command]
pub async fn cloud_backup_create(
    app: AppHandle,
    password: String,
) -> Result<CreateCloudBackupReport, CommandError> {
    let joined = tauri::async_runtime::spawn_blocking(move || {
        let auth = app.state::<AccountAuthService>();
        let cloud = app.state::<CloudBackupService>();
        let db = app.state::<Db>();
        let work_parent = db
            .path
            .parent()
            .ok_or_else(|| {
                map_err(CloudBackupError::Validation(
                    "live database path has no parent directory".into(),
                ))
            })?
            .to_path_buf();
        cloud
            .create_backup(auth.inner(), db.inner(), &password, &work_parent)
            .map_err(map_err)
    })
    .await
    .map_err(join_err)?;
    joined
}

#[tauri::command]
pub async fn cloud_backup_delete(
    app: AppHandle,
    remote_id: String,
) -> Result<(), CommandError> {
    let joined = tauri::async_runtime::spawn_blocking(move || {
        let auth = app.state::<AccountAuthService>();
        let cloud = app.state::<CloudBackupService>();
        cloud
            .delete_backup(auth.inner(), &remote_id)
            .map_err(map_err)
    })
    .await
    .map_err(join_err)?;
    joined
}

#[tauri::command]
pub async fn cloud_backup_restore(
    app: AppHandle,
    remote_id: String,
    password: String,
) -> Result<RestoreCloudBackupReport, CommandError> {
    let joined = tauri::async_runtime::spawn_blocking(move || {
        let auth = app.state::<AccountAuthService>();
        let cloud = app.state::<CloudBackupService>();
        let db = app.state::<Db>();
        let work_parent = db
            .path
            .parent()
            .ok_or_else(|| {
                map_err(CloudBackupError::Validation(
                    "live database path has no parent directory".into(),
                ))
            })?
            .to_path_buf();
        cloud
            .restore_backup(
                auth.inner(),
                db.inner(),
                &remote_id,
                &password,
                &work_parent,
            )
            .map_err(map_err)
    })
    .await
    .map_err(join_err)?;
    joined
}

#[tauri::command]
pub fn cloud_backup_progress(
    app: AppHandle,
) -> Result<CloudBackupProgress, CommandError> {
    let cloud = app.state::<CloudBackupService>();
    Ok(cloud.progress_snapshot())
}

#[tauri::command]
pub fn cloud_backup_cancel(app: AppHandle) -> Result<(), CommandError> {
    let cloud = app.state::<CloudBackupService>();
    cloud.cancel_transfer();
    Ok(())
}
