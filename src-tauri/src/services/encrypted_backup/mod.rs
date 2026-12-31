//! Encrypted Virelai backup package (Phase 1 — local only).
//!
//! Crypto selection (single scheme; do not add alternate ciphers without a format bump):
//! - KDF: Argon2id
//! - AEAD stream: XChaCha20-Poly1305 STREAM (BE32)
//! - Compression: Zstandard
//!
//! Snapshot uses [`crate::services::backup_service`]; restore uses
//! [`crate::services::restore_service`] after decrypting to a candidate SQLite file.

mod crypto;
mod package;

pub use package::{
    export_encrypted_backup, import_encrypted_backup, verify_encrypted_backup_password,
    EncryptedBackupExportReport, EncryptedBackupImportReport, FORMAT_VERSION, PACKAGE_EXTENSION,
};

#[cfg(test)]
mod tests;
