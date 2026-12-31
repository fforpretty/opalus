//! Stable cloud-backup error codes. Messages never include tokens or passwords.

use crate::error::{AppError, CommandError};
use crate::services::credential_store::CredentialError;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CloudBackupError {
    #[error("sign in to your Virelai account to use cloud backup")]
    AccountRequired,
    #[error("Google Drive cloud backup is not configured in this build")]
    GoogleNotConfigured,
    #[error("connect Google Drive before using cloud backup")]
    GoogleAuthRequired,
    #[error("Google Drive authorization expired; reconnect Google Drive")]
    GoogleAuthExpired,
    #[error("Google Drive authorization was revoked; reconnect Google Drive")]
    GoogleAuthRevoked,
    #[error("Google Drive authorization was cancelled")]
    GoogleOauthCancelled,
    #[error("Google Drive permission was denied")]
    GoogleDrivePermissionDenied,
    #[error("Google Drive storage quota was exceeded")]
    GoogleDriveQuotaExceeded,
    #[error("cloud backup was not found")]
    GoogleDriveNotFound,
    #[error("could not reach Google Drive")]
    GoogleDriveNetworkError,
    #[error("cloud backup upload failed")]
    GoogleDriveUploadFailed,
    #[error("cloud backup download failed")]
    GoogleDriveDownloadFailed,
    #[error("cloud backup file is invalid")]
    CloudBackupInvalid,
    #[error("system credential store is unavailable for cloud backup")]
    KeyringUnavailable,
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    Io(String),
    #[error("{0}")]
    Internal(String),
}

impl CloudBackupError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::AccountRequired => "ACCOUNT_REQUIRED",
            Self::GoogleNotConfigured => "GOOGLE_NOT_CONFIGURED",
            Self::GoogleAuthRequired => "GOOGLE_AUTH_REQUIRED",
            Self::GoogleAuthExpired => "GOOGLE_AUTH_EXPIRED",
            Self::GoogleAuthRevoked => "GOOGLE_AUTH_REVOKED",
            Self::GoogleOauthCancelled => "GOOGLE_OAUTH_CANCELLED",
            Self::GoogleDrivePermissionDenied => "GOOGLE_DRIVE_PERMISSION_DENIED",
            Self::GoogleDriveQuotaExceeded => "GOOGLE_DRIVE_QUOTA_EXCEEDED",
            Self::GoogleDriveNotFound => "GOOGLE_DRIVE_NOT_FOUND",
            Self::GoogleDriveNetworkError => "GOOGLE_DRIVE_NETWORK_ERROR",
            Self::GoogleDriveUploadFailed => "GOOGLE_DRIVE_UPLOAD_FAILED",
            Self::GoogleDriveDownloadFailed => "GOOGLE_DRIVE_DOWNLOAD_FAILED",
            Self::CloudBackupInvalid => "CLOUD_BACKUP_INVALID",
            Self::KeyringUnavailable => "CREDENTIAL_UNAVAILABLE",
            Self::Validation(_) => "VALIDATION",
            Self::Io(_) => "IO",
            Self::Internal(_) => "INTERNAL",
        }
    }
}

impl From<CloudBackupError> for CommandError {
    fn from(error: CloudBackupError) -> Self {
        Self {
            code: error.code().to_string(),
            message: error.to_string(),
        }
    }
}

impl From<CredentialError> for CloudBackupError {
    fn from(error: CredentialError) -> Self {
        match error {
            CredentialError::Unavailable => Self::KeyringUnavailable,
            CredentialError::InvalidInput => Self::Validation("invalid credential input".into()),
            CredentialError::NotFound => Self::GoogleAuthRequired,
            _ => Self::KeyringUnavailable,
        }
    }
}

impl From<AppError> for CloudBackupError {
    fn from(error: AppError) -> Self {
        match error {
            AppError::BackupPackageInvalid(_) | AppError::BackupDecryptFailed(_) => {
                Self::CloudBackupInvalid
            }
            AppError::Validation(message) => Self::Validation(message),
            AppError::Io(message) => Self::Io(message),
            AppError::CredentialUnavailable => Self::KeyringUnavailable,
            other => Self::Internal(other.to_string()),
        }
    }
}

/// Map Google HTTP status without forwarding response bodies.
pub fn map_google_http_status(status: u16, context: &str) -> CloudBackupError {
    match status {
        401 => CloudBackupError::GoogleAuthExpired,
        403 => {
            // Quota vs permission — callers may refine via error reason.
            if context.contains("quota") || context.contains("storageQuota") {
                CloudBackupError::GoogleDriveQuotaExceeded
            } else {
                CloudBackupError::GoogleDrivePermissionDenied
            }
        }
        404 => CloudBackupError::GoogleDriveNotFound,
        429 => CloudBackupError::GoogleDriveNetworkError,
        _ if status >= 500 => CloudBackupError::GoogleDriveNetworkError,
        _ if context == "upload" => CloudBackupError::GoogleDriveUploadFailed,
        _ if context == "download" => CloudBackupError::GoogleDriveDownloadFailed,
        _ => CloudBackupError::GoogleDriveNetworkError,
    }
}
