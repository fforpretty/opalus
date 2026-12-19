//! Google Drive cloud backup (Phase 2).
//!
//! - Requires a signed-in OPALUS (Supabase) account.
//! - Google OAuth is independent; tokens never reach the frontend.
//! - Only uploads Phase 1 encrypted `.opbackup` packages.

mod config;
mod credentials;
mod error;
mod gate;
mod google_drive;
mod oauth;
mod progress;
mod service;
mod system_proxy;

pub use error::CloudBackupError;
pub use progress::CloudBackupProgress;
pub use service::{
    CloudBackupService, CloudBackupStatus, CloudRemoteBackup, CreateCloudBackupReport,
    RestoreCloudBackupReport,
};
