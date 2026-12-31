//! Tauri commands for encrypted local backup packages (Phase 1).

use std::path::PathBuf;

use tauri::State;

use crate::db::Db;
use crate::error::{AppError, CommandError};
use crate::services::encrypted_backup::{
    self, EncryptedBackupExportReport, EncryptedBackupImportReport,
};

/// Export an encrypted `.vlbackup` package to `destination_path`.
///
/// `password` is used only for KDF and must not be logged.
#[tauri::command]
pub fn export_encrypted_backup(
    db: State<'_, Db>,
    destination_path: String,
    password: String,
) -> Result<EncryptedBackupExportReport, CommandError> {
    Ok(export_encrypted_backup_inner(
        &db,
        &destination_path,
        &password,
    )?)
}

pub(crate) fn export_encrypted_backup_inner(
    db: &Db,
    destination_path: &str,
    password: &str,
) -> Result<EncryptedBackupExportReport, AppError> {
    let destination = parse_path(destination_path, "destination")?;
    encrypted_backup::export_encrypted_backup(db, &destination, password)
}

/// Probe that `password` authenticates `package_path` without restoring.
#[tauri::command]
pub fn verify_encrypted_backup_password(
    package_path: String,
    password: String,
) -> Result<(), CommandError> {
    Ok(verify_encrypted_backup_password_inner(
        &package_path,
        &password,
    )?)
}

pub(crate) fn verify_encrypted_backup_password_inner(
    package_path: &str,
    password: &str,
) -> Result<(), AppError> {
    let path = parse_path(package_path, "package")?;
    encrypted_backup::verify_encrypted_backup_password(&path, password)
}

/// Import an encrypted `.vlbackup` and restore via the existing restore service.
#[tauri::command]
pub fn import_encrypted_backup(
    db: State<'_, Db>,
    package_path: String,
    password: String,
) -> Result<EncryptedBackupImportReport, CommandError> {
    Ok(import_encrypted_backup_inner(
        &db,
        &package_path,
        &password,
    )?)
}

pub(crate) fn import_encrypted_backup_inner(
    db: &Db,
    package_path: &str,
    password: &str,
) -> Result<EncryptedBackupImportReport, AppError> {
    let path = parse_path(package_path, "package")?;
    encrypted_backup::import_encrypted_backup(db, &path, password)
}

fn parse_path(raw: &str, label: &str) -> Result<PathBuf, AppError> {
    if raw.trim().is_empty() {
        return Err(AppError::Validation(format!(
            "{label} path must not be empty"
        )));
    }
    Ok(PathBuf::from(raw))
}
