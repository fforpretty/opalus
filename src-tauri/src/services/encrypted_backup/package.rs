//! Versioned `.vlbackup` package format and export/import orchestration.

use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::STANDARD as B64;
use base64::Engine;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::db::{self, Db};
use crate::diagnostics::{self, DiagEvent, TARGET_BACKUP, TARGET_RESTORE};
use crate::error::AppError;
use crate::services::backup_service::{self, publish_no_clobber};
use crate::services::migration_history::read_applied_migration_versions;
use crate::services::restore_service::{self, RestoreReport};
use crate::time_util;

use super::crypto::{
    derive_key, decrypt_stream, encrypt_stream, random_salt, random_stream_nonce, validate_password,
    verify_stream_password, ARGON2_M_KIB, ARGON2_P_COST, ARGON2_T_COST, CHUNK_SIZE, SALT_LEN,
    STREAM_NONCE_LEN,
};

/// On-disk extension for encrypted backup packages.
pub const PACKAGE_EXTENSION: &str = "vlbackup";
/// Current package format version. Unsupported versions are rejected.
pub const FORMAT_VERSION: u16 = 1;

const MAGIC: &[u8; 4] = b"VLBK";
const MAX_HEADER_BYTES: usize = 64 * 1024;
/// Hard cap on compressed ciphertext payload size (16 GiB).
const MAX_PACKAGE_PAYLOAD_BYTES: u64 = 16 * 1024 * 1024 * 1024;
/// Hard cap on decompressed SQLite size (16 GiB).
const MAX_UNCOMPRESSED_BYTES: u64 = 16 * 1024 * 1024 * 1024;
/// Zstd compression level (fast + decent ratio for desktop backup).
const ZSTD_LEVEL: i32 = 3;

const CIPHER_ALG: &str = "xchacha20poly1305-stream-be32";
const KDF_ALG: &str = "argon2id";
const COMPRESSION: &str = "zstd";
const CONTENT_TYPE: &str = "application/x-sqlite3";

#[derive(Debug, Clone, Serialize)]
pub struct EncryptedBackupExportReport {
    pub backup_id: String,
    pub created_at_utc: String,
    pub size_bytes: u64,
    pub schema_migration_head: String,
    pub format_version: u16,
}

#[derive(Debug, Clone, Serialize)]
pub struct EncryptedBackupImportReport {
    pub backup_id: String,
    pub created_at_utc: String,
    pub schema_migration_head: String,
    pub format_version: u16,
    pub restore: RestoreReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PackageHeader {
    format_version: u16,
    app_version: String,
    schema_migration_head: String,
    created_at_utc: String,
    backup_id: String,
    kdf: KdfParams,
    cipher: CipherParams,
    payload: PayloadParams,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct KdfParams {
    alg: String,
    /// Argon2 version byte (0x13).
    version: u32,
    m_kib: u32,
    t: u32,
    p: u32,
    salt_b64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CipherParams {
    alg: String,
    chunk_size: u32,
    nonce_b64: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PayloadParams {
    compression: String,
    content_type: String,
    uncompressed_max_bytes: u64,
}

/// Export an encrypted `.vlbackup` to `destination`.
///
/// Holds the live Db mutex only for the VACUUM INTO snapshot + integrity check,
/// then releases it before compression/encryption.
pub fn export_encrypted_backup(
    db: &Db,
    destination: &Path,
    password: &str,
) -> Result<EncryptedBackupExportReport, AppError> {
    diagnostics::emit_info(TARGET_BACKUP, DiagEvent::BackupStarted);
    match export_encrypted_backup_inner(db, destination, password) {
        Ok(report) => {
            diagnostics::emit_info(TARGET_BACKUP, DiagEvent::BackupSucceeded);
            Ok(report)
        }
        Err(error) => {
            diagnostics::emit_error_code(TARGET_BACKUP, DiagEvent::BackupFailed, &error);
            Err(error)
        }
    }
}

fn export_encrypted_backup_inner(
    db: &Db,
    destination: &Path,
    password: &str,
) -> Result<EncryptedBackupExportReport, AppError> {
    validate_password(password)?;
    let destination = validate_destination(destination)?;
    let parent = destination.parent().ok_or_else(|| {
        AppError::Validation("backup destination must have a parent directory".to_string())
    })?;
    if !parent.exists() {
        return Err(AppError::Io(format!(
            "backup destination directory does not exist: {}",
            parent.display()
        )));
    }
    if destination.exists() {
        return Err(AppError::Validation(format!(
            "backup destination already exists: {}",
            destination.display()
        )));
    }

    let work_dir = allocate_work_dir(parent, ".virelai-encbackup-work")?;
    let mut work_guard = TempDirGuard::new(work_dir.clone());

    let snapshot_path = work_dir.join("snapshot.sqlite");
    let schema_migration_head = {
        let connection = crate::commands::db_lock::lock_db(db)?;
        backup_service::backup_database_inner(&connection, &snapshot_path)?;
        schema_head_from_connection(&connection)?
    };
    // Live Db lock released here — compression/encryption must not hold it.

    let compressed_path = work_dir.join("payload.zst");
    compress_file_zstd(&snapshot_path, &compressed_path)?;
    // Drop cleartext snapshot ASAP.
    let _ = fs::remove_file(&snapshot_path);

    let salt = random_salt();
    let stream_nonce = random_stream_nonce();
    let backup_id = Uuid::new_v4().to_string();
    let created_at_utc = time_util::utc_now_iso();
    let header = PackageHeader {
        format_version: FORMAT_VERSION,
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        schema_migration_head: schema_migration_head.clone(),
        created_at_utc: created_at_utc.clone(),
        backup_id: backup_id.clone(),
        kdf: KdfParams {
            alg: KDF_ALG.to_string(),
            version: 0x13,
            m_kib: ARGON2_M_KIB,
            t: ARGON2_T_COST,
            p: ARGON2_P_COST,
            salt_b64: B64.encode(salt),
        },
        cipher: CipherParams {
            alg: CIPHER_ALG.to_string(),
            chunk_size: CHUNK_SIZE as u32,
            nonce_b64: B64.encode(stream_nonce),
        },
        payload: PayloadParams {
            compression: COMPRESSION.to_string(),
            content_type: CONTENT_TYPE.to_string(),
            uncompressed_max_bytes: MAX_UNCOMPRESSED_BYTES,
        },
    };
    let header_json = serde_json::to_vec(&header).map_err(|e| {
        AppError::Internal(format!("failed to serialize backup package header: {e}"))
    })?;
    if header_json.len() > MAX_HEADER_BYTES {
        return Err(AppError::Internal(
            "backup package header exceeds size limit".to_string(),
        ));
    }

    let key = derive_key(password, &salt)?;
    let package_tmp = allocate_unique_file(parent, ".virelai-encbackup", "tmp")?;
    let mut package_guard = TempPathGuard::new(package_tmp.clone());

    {
        let file = File::create(&package_tmp).map_err(|e| {
            AppError::Io(format!("failed to create temporary backup package: {e}"))
        })?;
        let mut writer = BufWriter::new(file);
        write_package_prefix(&mut writer, &header_json)?;

        let compressed = File::open(&compressed_path).map_err(|e| {
            AppError::Io(format!("failed to open compressed snapshot: {e}"))
        })?;
        let compressed_meta = compressed.metadata().map_err(|e| {
            AppError::Io(format!("failed to stat compressed snapshot: {e}"))
        })?;
        if compressed_meta.len() > MAX_PACKAGE_PAYLOAD_BYTES {
            return Err(AppError::Validation(
                "compressed backup exceeds size limit".to_string(),
            ));
        }
        let reader = BufReader::new(compressed);
        encrypt_stream(&key, &stream_nonce, &header_json, reader, &mut writer)?;
        writer
            .flush()
            .map_err(|e| AppError::Io(format!("failed to flush backup package: {e}")))?;
    }

    publish_no_clobber(&package_tmp, &destination).map_err(|e| {
        AppError::Io(format!(
            "failed to publish encrypted backup to {}: {e}",
            destination.display()
        ))
    })?;
    package_guard.defuse();
    work_guard.cleanup();

    let size_bytes = fs::metadata(&destination)
        .map(|m| m.len())
        .map_err(|e| AppError::Io(format!("failed to stat published backup: {e}")))?;

    Ok(EncryptedBackupExportReport {
        backup_id,
        created_at_utc,
        size_bytes,
        schema_migration_head,
        format_version: FORMAT_VERSION,
    })
}

/// Verify that `password` can authenticate an encrypted package.
///
/// Does **not** restore or modify the live database. Used before the restore
/// confirmation dialog so wrong passwords fail on the password step.
pub fn verify_encrypted_backup_password(
    package_path: &Path,
    password: &str,
) -> Result<(), AppError> {
    validate_password(password)?;
    let package_path = validate_existing_file(package_path)?;
    let (header, header_json, ciphertext_offset) = read_package_header(&package_path)?;
    validate_header_algorithms(&header)?;

    let salt = decode_fixed_b64::<SALT_LEN>(&header.kdf.salt_b64, "salt")?;
    let nonce = decode_fixed_b64::<STREAM_NONCE_LEN>(&header.cipher.nonce_b64, "nonce")?;
    if header.cipher.chunk_size as usize != CHUNK_SIZE {
        return Err(AppError::BackupPackageInvalid(
            "unsupported cipher chunk_size".to_string(),
        ));
    }

    let key = derive_key(password, &salt)?;
    use std::io::Seek;
    let mut package = File::open(&package_path).map_err(|e| {
        AppError::Io(format!("failed to open encrypted backup package: {e}"))
    })?;
    package
        .seek(io::SeekFrom::Start(ciphertext_offset))
        .map_err(|e| AppError::Io(format!("failed to seek backup payload: {e}")))?;
    let reader = BufReader::new(package);
    verify_stream_password(&key, &nonce, &header_json, reader)
}

/// Decrypt an encrypted package and restore via the existing restore service.
///
/// Wrong password / tampering / unsupported versions never touch the live DB.
pub fn import_encrypted_backup(
    db: &Db,
    package_path: &Path,
    password: &str,
) -> Result<EncryptedBackupImportReport, AppError> {
    diagnostics::emit_info(TARGET_RESTORE, DiagEvent::RestoreStarted);
    match import_encrypted_backup_inner(db, package_path, password) {
        Ok(report) => {
            diagnostics::emit_info(TARGET_RESTORE, DiagEvent::RestoreSucceeded);
            Ok(report)
        }
        Err(error) => {
            diagnostics::emit_error_code(
                TARGET_RESTORE,
                restore_outcome_for_encrypted(&error),
                &error,
            );
            Err(error)
        }
    }
}

fn restore_outcome_for_encrypted(error: &AppError) -> DiagEvent {
    match error {
        AppError::BackupPackageInvalid(_) | AppError::BackupDecryptFailed(_) => {
            DiagEvent::RestoreValidationFailed
        }
        other => diagnostics::restore_outcome_event(other),
    }
}

fn import_encrypted_backup_inner(
    db: &Db,
    package_path: &Path,
    password: &str,
) -> Result<EncryptedBackupImportReport, AppError> {
    validate_password(password)?;
    let package_path = validate_existing_file(package_path)?;

    let live_dir = db.path.parent().ok_or_else(|| {
        AppError::Validation("live database path has no parent directory".to_string())
    })?;
    if !live_dir.exists() {
        fs::create_dir_all(live_dir).map_err(|e| {
            AppError::Io(format!(
                "failed to create live database directory {}: {e}",
                live_dir.display()
            ))
        })?;
    }

    let work_dir = allocate_work_dir(live_dir, ".virelai-encrestore-work")?;
    let mut work_guard = TempDirGuard::new(work_dir.clone());

    let (header, header_json, ciphertext_offset) = read_package_header(&package_path)?;
    validate_header_algorithms(&header)?;

    let salt = decode_fixed_b64::<SALT_LEN>(&header.kdf.salt_b64, "salt")?;
    let nonce = decode_fixed_b64::<STREAM_NONCE_LEN>(&header.cipher.nonce_b64, "nonce")?;
    if header.cipher.chunk_size as usize != CHUNK_SIZE {
        return Err(AppError::BackupPackageInvalid(
            "unsupported cipher chunk_size".to_string(),
        ));
    }

    let key = derive_key(password, &salt)?;
    let compressed_path = work_dir.join("payload.zst");
    {
        use std::io::Seek;
        let mut package = File::open(&package_path).map_err(|e| {
            AppError::Io(format!("failed to open encrypted backup package: {e}"))
        })?;
        package
            .seek(io::SeekFrom::Start(ciphertext_offset))
            .map_err(|e| AppError::Io(format!("failed to seek backup payload: {e}")))?;
        let reader = BufReader::new(package);

        let compressed = File::create(&compressed_path).map_err(|e| {
            AppError::Io(format!("failed to create temporary compressed payload: {e}"))
        })?;
        let mut writer = BufWriter::new(compressed);
        let max_compressed = header
            .payload
            .uncompressed_max_bytes
            .min(MAX_PACKAGE_PAYLOAD_BYTES);
        decrypt_stream(
            &key,
            &nonce,
            &header_json,
            reader,
            &mut writer,
            max_compressed,
        )?;
        writer
            .flush()
            .map_err(|e| AppError::Io(format!("failed to flush decrypted payload: {e}")))?;
    }

    let candidate_path = work_dir.join("candidate.sqlite");
    decompress_file_zstd(
        &compressed_path,
        &candidate_path,
        header
            .payload
            .uncompressed_max_bytes
            .min(MAX_UNCOMPRESSED_BYTES),
    )?;
    let _ = fs::remove_file(&compressed_path);

    // Hand verified cleartext SQLite to existing restore (candidate validation + switch).
    let restore = restore_service::restore_database(db, &candidate_path)?;
    work_guard.cleanup();

    Ok(EncryptedBackupImportReport {
        backup_id: header.backup_id,
        created_at_utc: header.created_at_utc,
        schema_migration_head: header.schema_migration_head,
        format_version: header.format_version,
        restore,
    })
}

fn schema_head_from_connection(connection: &Connection) -> Result<String, AppError> {
    let applied = read_applied_migration_versions(connection)?;
    applied
        .last()
        .cloned()
        .or_else(|| {
            db::known_migration_versions()
                .last()
                .map(|v| (*v).to_string())
        })
        .ok_or_else(|| AppError::Internal("no schema migration head available".to_string()))
}

fn validate_header_algorithms(header: &PackageHeader) -> Result<(), AppError> {
    if header.format_version != FORMAT_VERSION {
        return Err(AppError::BackupPackageInvalid(format!(
            "unsupported backup package format_version {}",
            header.format_version
        )));
    }
    if header.kdf.alg != KDF_ALG
        || header.kdf.version != 0x13
        || header.kdf.m_kib != ARGON2_M_KIB
        || header.kdf.t != ARGON2_T_COST
        || header.kdf.p != ARGON2_P_COST
    {
        return Err(AppError::BackupPackageInvalid(
            "unsupported or unexpected KDF parameters".to_string(),
        ));
    }
    if header.cipher.alg != CIPHER_ALG {
        return Err(AppError::BackupPackageInvalid(
            "unsupported cipher algorithm".to_string(),
        ));
    }
    if header.payload.compression != COMPRESSION {
        return Err(AppError::BackupPackageInvalid(
            "unsupported payload compression".to_string(),
        ));
    }
    if header.payload.content_type != CONTENT_TYPE {
        return Err(AppError::BackupPackageInvalid(
            "unsupported payload content type".to_string(),
        ));
    }
    if header.payload.uncompressed_max_bytes == 0
        || header.payload.uncompressed_max_bytes > MAX_UNCOMPRESSED_BYTES
    {
        return Err(AppError::BackupPackageInvalid(
            "invalid uncompressed_max_bytes".to_string(),
        ));
    }
    Ok(())
}

fn write_package_prefix<W: Write>(writer: &mut W, header_json: &[u8]) -> Result<(), AppError> {
    writer
        .write_all(MAGIC)
        .map_err(|e| AppError::Io(format!("failed to write package magic: {e}")))?;
    writer
        .write_all(&FORMAT_VERSION.to_le_bytes())
        .map_err(|e| AppError::Io(format!("failed to write package version: {e}")))?;
    let len = u32::try_from(header_json.len()).map_err(|_| {
        AppError::Internal("backup package header length exceeds u32".to_string())
    })?;
    writer
        .write_all(&len.to_le_bytes())
        .map_err(|e| AppError::Io(format!("failed to write package header length: {e}")))?;
    writer
        .write_all(header_json)
        .map_err(|e| AppError::Io(format!("failed to write package header: {e}")))?;
    Ok(())
}

fn read_package_header(path: &Path) -> Result<(PackageHeader, Vec<u8>, u64), AppError> {
    let mut file = File::open(path).map_err(|e| {
        AppError::Io(format!("failed to open encrypted backup package: {e}"))
    })?;
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic).map_err(|_| {
        AppError::BackupPackageInvalid("backup package is truncated or invalid".to_string())
    })?;
    if &magic != MAGIC {
        return Err(AppError::BackupPackageInvalid(
            "not an Virelai encrypted backup package".to_string(),
        ));
    }
    let mut ver_buf = [0u8; 2];
    file.read_exact(&mut ver_buf).map_err(|_| {
        AppError::BackupPackageInvalid("backup package is truncated or invalid".to_string())
    })?;
    let version = u16::from_le_bytes(ver_buf);
    if version != FORMAT_VERSION {
        return Err(AppError::BackupPackageInvalid(format!(
            "unsupported backup package format_version {version}"
        )));
    }
    let mut len_buf = [0u8; 4];
    file.read_exact(&mut len_buf).map_err(|_| {
        AppError::BackupPackageInvalid("backup package is truncated or invalid".to_string())
    })?;
    let header_len = u32::from_le_bytes(len_buf) as usize;
    if header_len == 0 || header_len > MAX_HEADER_BYTES {
        return Err(AppError::BackupPackageInvalid(
            "invalid backup package header length".to_string(),
        ));
    }
    let mut header_json = vec![0u8; header_len];
    file.read_exact(&mut header_json).map_err(|_| {
        AppError::BackupPackageInvalid("backup package header is truncated".to_string())
    })?;
    let header: PackageHeader = serde_json::from_slice(&header_json).map_err(|_| {
        AppError::BackupPackageInvalid("backup package header is not valid JSON".to_string())
    })?;
    let offset = 4u64 + 2 + 4 + header_len as u64;
    Ok((header, header_json, offset))
}

fn compress_file_zstd(input: &Path, output: &Path) -> Result<(), AppError> {
    let src = File::open(input).map_err(|e| {
        AppError::Io(format!("failed to open snapshot for compression: {e}"))
    })?;
    let dst = File::create(output).map_err(|e| {
        AppError::Io(format!("failed to create compressed snapshot: {e}"))
    })?;
    let mut encoder = zstd::stream::write::Encoder::new(BufWriter::new(dst), ZSTD_LEVEL)
        .map_err(|e| AppError::Io(format!("failed to start zstd encoder: {e}")))?;
    let mut reader = BufReader::new(src);
    let mut buf = Zeroizing::new(vec![0u8; CHUNK_SIZE]);
    let mut total = 0u64;
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| AppError::Io(format!("failed to read snapshot for compression: {e}")))?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        if total > MAX_UNCOMPRESSED_BYTES {
            return Err(AppError::Validation(
                "database snapshot exceeds backup size limit".to_string(),
            ));
        }
        encoder
            .write_all(&buf[..n])
            .map_err(|e| AppError::Io(format!("failed to compress snapshot: {e}")))?;
    }
    encoder
        .finish()
        .map_err(|e| AppError::Io(format!("failed to finish zstd compression: {e}")))?;
    Ok(())
}

fn decompress_file_zstd(input: &Path, output: &Path, max_bytes: u64) -> Result<(), AppError> {
    let src = File::open(input).map_err(|e| {
        AppError::Io(format!("failed to open compressed payload: {e}"))
    })?;
    let dst = File::create(output).map_err(|e| {
        AppError::Io(format!("failed to create candidate database file: {e}"))
    })?;
    let mut decoder = zstd::stream::read::Decoder::new(BufReader::new(src))
        .map_err(|e| AppError::BackupPackageInvalid(format!("invalid zstd payload: {e}")))?;
    let mut writer = BufWriter::new(dst);
    let mut buf = Zeroizing::new(vec![0u8; CHUNK_SIZE]);
    let mut written = 0u64;
    loop {
        let n = decoder.read(&mut buf).map_err(|e| {
            AppError::BackupPackageInvalid(format!("failed to decompress backup payload: {e}"))
        })?;
        if n == 0 {
            break;
        }
        written = written
            .checked_add(n as u64)
            .ok_or_else(|| AppError::BackupPackageInvalid("decompressed size overflow".into()))?;
        if written > max_bytes {
            return Err(AppError::BackupPackageInvalid(
                "decompressed backup exceeds size limit".to_string(),
            ));
        }
        writer
            .write_all(&buf[..n])
            .map_err(|e| AppError::Io(format!("failed to write candidate database: {e}")))?;
    }
    writer
        .flush()
        .map_err(|e| AppError::Io(format!("failed to flush candidate database: {e}")))?;
    Ok(())
}

fn decode_fixed_b64<const N: usize>(value: &str, label: &str) -> Result<[u8; N], AppError> {
    let bytes = B64.decode(value).map_err(|_| {
        AppError::BackupPackageInvalid(format!("invalid base64 {label} in backup header"))
    })?;
    if bytes.len() != N {
        return Err(AppError::BackupPackageInvalid(format!(
            "invalid {label} length in backup header"
        )));
    }
    let mut out = [0u8; N];
    out.copy_from_slice(&bytes);
    Ok(out)
}

fn validate_destination(destination: &Path) -> Result<PathBuf, AppError> {
    let raw = destination.to_str().ok_or_else(|| {
        AppError::Validation("backup destination path is not valid UTF-8".to_string())
    })?;
    if raw.trim().is_empty() {
        return Err(AppError::Validation(
            "backup destination path must not be empty".to_string(),
        ));
    }
    Ok(destination.to_path_buf())
}

fn validate_existing_file(path: &Path) -> Result<PathBuf, AppError> {
    let raw = path
        .to_str()
        .ok_or_else(|| AppError::Validation("package path is not valid UTF-8".to_string()))?;
    if raw.trim().is_empty() {
        return Err(AppError::Validation(
            "package path must not be empty".to_string(),
        ));
    }
    if !path.exists() {
        return Err(AppError::Io(format!(
            "encrypted backup package does not exist: {}",
            path.display()
        )));
    }
    let meta = fs::metadata(path).map_err(|e| {
        AppError::Io(format!(
            "failed to stat encrypted backup {}: {e}",
            path.display()
        ))
    })?;
    if !meta.is_file() {
        return Err(AppError::Validation(
            "encrypted backup path is not a regular file".to_string(),
        ));
    }
    Ok(path.to_path_buf())
}

fn allocate_work_dir(parent: &Path, prefix: &str) -> Result<PathBuf, AppError> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for attempt in 0..32 {
        let name = format!("{prefix}-{}-{}-{attempt}", std::process::id(), nanos);
        let candidate = parent.join(name);
        if !candidate.exists() {
            fs::create_dir_all(&candidate).map_err(|e| {
                AppError::Io(format!("failed to create backup work directory: {e}"))
            })?;
            return Ok(candidate);
        }
    }
    Err(AppError::Io(
        "failed to allocate a unique backup work directory".to_string(),
    ))
}

fn allocate_unique_file(parent: &Path, prefix: &str, extension: &str) -> Result<PathBuf, AppError> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    for attempt in 0..32 {
        let name = format!(
            "{prefix}-{}-{}-{attempt}.{extension}",
            std::process::id(),
            nanos
        );
        let candidate = parent.join(name);
        if !candidate.exists() {
            return Ok(candidate);
        }
    }
    Err(AppError::Io(
        "failed to allocate a unique temporary package path".to_string(),
    ))
}

struct TempPathGuard {
    path: Option<PathBuf>,
}

impl TempPathGuard {
    fn new(path: PathBuf) -> Self {
        Self { path: Some(path) }
    }

    fn defuse(&mut self) {
        self.path = None;
    }
}

impl Drop for TempPathGuard {
    fn drop(&mut self) {
        if let Some(path) = self.path.take() {
            let _ = fs::remove_file(path);
        }
    }
}

struct TempDirGuard {
    path: Option<PathBuf>,
}

impl TempDirGuard {
    fn new(path: PathBuf) -> Self {
        Self { path: Some(path) }
    }

    fn cleanup(&mut self) {
        if let Some(path) = self.path.take() {
            let _ = fs::remove_dir_all(path);
        }
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        self.cleanup();
    }
}

/// Test helper: expose unsupported-version rejection without full export.
#[cfg(test)]
pub(super) fn parse_header_for_tests(bytes: &[u8]) -> Result<(), AppError> {
    let dir = std::env::temp_dir().join(format!(
        "virelai-pkg-parse-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("t.vlbackup");
    fs::write(&path, bytes).expect("write");
    let result = read_package_header(&path).map(|_| ());
    let _ = fs::remove_dir_all(dir);
    result
}

#[cfg(test)]
pub(super) fn build_unsupported_version_bytes() -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&99u16.to_le_bytes());
    let header = br#"{"format_version":99}"#;
    out.extend_from_slice(&(header.len() as u32).to_le_bytes());
    out.extend_from_slice(header);
    out
}
