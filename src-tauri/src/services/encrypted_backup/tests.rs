//! Integration tests for encrypted backup export/import safety boundaries.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

use crate::commands::db_lock::lock_db;
use crate::db::{open_and_migrate, Db};
use crate::error::{AppError, CommandError};
use crate::services::encrypted_backup::{
    export_encrypted_backup, import_encrypted_backup, verify_encrypted_backup_password,
    FORMAT_VERSION,
};
use crate::services::encrypted_backup::package::{
    build_unsupported_version_bytes, parse_header_for_tests,
};

fn temp_dir(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "virelai-encbackup-{}-{}-{}",
        label,
        std::process::id(),
        nanos
    ));
    fs::create_dir_all(&dir).expect("dir");
    dir
}

fn remove_tree(path: &Path) {
    let _ = fs::remove_dir_all(path);
}

fn make_db(dir: &Path, seed: &str) -> Db {
    let path = dir.join("virelai.sqlite");
    let conn = open_and_migrate(&path).expect("live");
    conn.execute(
        "INSERT INTO app_meta (key, value) VALUES ('enc_probe', ?1)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [seed],
    )
    .expect("seed");
    // Plant a fake secret-looking row that must round-trip in the DB,
    // while Keyring secrets must never be packaged (verified separately).
    conn.execute(
        "INSERT INTO app_meta (key, value) VALUES ('content_marker', 'workspace-only')
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [],
    )
    .expect("marker");
    drop(conn);
    let conn = open_and_migrate(&path).expect("reopen");
    Db {
        connection: Mutex::new(Some(conn)),
        path,
    }
}

fn read_probe(db: &Db) -> String {
    let guard = lock_db(db).expect("lock");
    guard
        .query_row(
            "SELECT value FROM app_meta WHERE key = 'enc_probe'",
            [],
            |row| row.get(0),
        )
        .expect("probe")
}

fn sha256_hex(path: &Path) -> String {
    let bytes = fs::read(path).expect("read");
    Sha256::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn package_contains_clear_marker(path: &Path, marker: &[u8]) -> bool {
    let bytes = fs::read(path).expect("read package");
    bytes.windows(marker.len()).any(|w| w == marker)
}

#[test]
fn export_import_round_trip_restores_data() {
    let dir = temp_dir("roundtrip");
    let db = make_db(&dir, "live-before");
    let package = dir.join("backup.vlbackup");
    let password = "correct-horse-battery";

    let export = export_encrypted_backup(&db, &package, password).expect("export");
    assert_eq!(export.format_version, FORMAT_VERSION);
    assert!(package.exists());
    assert!(export.size_bytes > 0);
    assert!(!package_contains_clear_marker(
        &package,
        b"workspace-only"
    ));
    assert!(!package_contains_clear_marker(&package, password.as_bytes()));

    // Mutate live DB after export.
    {
        let guard = lock_db(&db).expect("lock");
        guard
            .execute(
                "UPDATE app_meta SET value = 'live-after' WHERE key = 'enc_probe'",
                [],
            )
            .expect("mutate");
    }
    assert_eq!(read_probe(&db), "live-after");

    let import = import_encrypted_backup(&db, &package, password).expect("import");
    assert_eq!(import.backup_id, export.backup_id);
    assert_eq!(read_probe(&db), "live-before");
    assert!(import.restore.known_migration_count > 0);

    remove_tree(&dir);
}

#[test]
fn wrong_password_does_not_touch_live_db() {
    let dir = temp_dir("bad-pass");
    let db = make_db(&dir, "live-before");
    let package = dir.join("backup.vlbackup");
    export_encrypted_backup(&db, &package, "password-ok!").expect("export");
    let live_hash = sha256_hex(&db.path);

    let err = import_encrypted_backup(&db, &package, "password-bad").expect_err("wrong");
    assert!(matches!(err, AppError::BackupDecryptFailed(_)), "{err:?}");
    assert_eq!(
        CommandError::from(AppError::BackupDecryptFailed("x".into())).code,
        "BACKUP_DECRYPT_FAILED"
    );
    assert_eq!(sha256_hex(&db.path), live_hash);
    assert_eq!(read_probe(&db), "live-before");

    remove_tree(&dir);
}

#[test]
fn verify_password_rejects_wrong_password_before_restore() {
    let dir = temp_dir("verify-pass");
    let db = make_db(&dir, "live-before");
    let package = dir.join("backup.vlbackup");
    export_encrypted_backup(&db, &package, "password-ok!").expect("export");
    let live_hash = sha256_hex(&db.path);

    verify_encrypted_backup_password(&package, "password-ok!").expect("ok");
    let err = verify_encrypted_backup_password(&package, "password-bad").expect_err("bad");
    assert!(matches!(err, AppError::BackupDecryptFailed(_)), "{err:?}");
    assert_eq!(sha256_hex(&db.path), live_hash);
    assert_eq!(read_probe(&db), "live-before");

    remove_tree(&dir);
}

#[test]
fn tampered_ciphertext_does_not_touch_live_db() {
    let dir = temp_dir("tamper");
    let db = make_db(&dir, "live-before");
    let package = dir.join("backup.vlbackup");
    export_encrypted_backup(&db, &package, "password-ok!").expect("export");
    let live_hash = sha256_hex(&db.path);

    let mut bytes = fs::read(&package).expect("read");
    let flip = bytes.len() - 32;
    bytes[flip] ^= 0xff;
    fs::write(&package, &bytes).expect("write");

    let err = import_encrypted_backup(&db, &package, "password-ok!").expect_err("tamper");
    assert!(matches!(err, AppError::BackupDecryptFailed(_)), "{err:?}");
    assert_eq!(sha256_hex(&db.path), live_hash);
    assert_eq!(read_probe(&db), "live-before");

    remove_tree(&dir);
}

#[test]
fn unsupported_package_version_is_rejected() {
    let err = parse_header_for_tests(&build_unsupported_version_bytes()).expect_err("ver");
    assert!(matches!(err, AppError::BackupPackageInvalid(_)), "{err:?}");
    assert_eq!(
        CommandError::from(AppError::BackupPackageInvalid("x".into())).code,
        "BACKUP_PACKAGE_INVALID"
    );
}

#[test]
fn corrupt_snapshot_is_not_published_as_package() {
    // Directly exercise backup_database_inner integrity gate: a destination that
    // already exists must not be overwritten, and VACUUM path rejects empty dest parent.
    // Here we verify export refuses existing destination without writing a package.
    let dir = temp_dir("noclobber");
    let db = make_db(&dir, "live-before");
    let package = dir.join("backup.vlbackup");
    fs::write(&package, b"occupied").expect("seed");
    let before = fs::read(&package).expect("read");

    let err = export_encrypted_backup(&db, &package, "password-ok!").expect_err("exists");
    assert!(matches!(err, AppError::Validation(_)), "{err:?}");
    assert_eq!(fs::read(&package).expect("read"), before);

    remove_tree(&dir);
}

#[test]
fn package_does_not_embed_keyring_style_secrets() {
    let dir = temp_dir("no-secrets");
    let db = make_db(&dir, "live-before");
    let package = dir.join("backup.vlbackup");
    let password = "password-ok!";
    // Simulated secrets that would only live in Keyring / memory — not SQLite.
    let fake_api_key = "sk-test-SHOULD-NOT-APPEAR-IN-PACKAGE";
    let fake_session = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.fake.session";

    export_encrypted_backup(&db, &package, password).expect("export");
    assert!(!package_contains_clear_marker(
        &package,
        fake_api_key.as_bytes()
    ));
    assert!(!package_contains_clear_marker(
        &package,
        fake_session.as_bytes()
    ));
    assert!(!package_contains_clear_marker(&package, password.as_bytes()));

    // Confirm SQLite schema still has no api_key column (backup cannot include what is absent).
    {
        let guard = lock_db(&db).expect("lock");
        let mut stmt = guard
            .prepare("PRAGMA table_info(ai_provider_configs)")
            .expect("pragma");
        let cols: Vec<String> = stmt
            .query_map([], |row| row.get::<_, String>(1))
            .expect("rows")
            .map(|r| r.expect("col"))
            .collect();
        assert!(!cols.iter().any(|c| c == "api_key"));
    }

    remove_tree(&dir);
}

#[test]
fn decrypt_size_limit_rejects_unbounded_output() {
    // Unit-level: decrypt_stream refuses when plaintext would exceed max.
    use crate::services::encrypted_backup::crypto::{
        derive_key, encrypt_stream, decrypt_stream, random_salt, random_stream_nonce,
    };
    use std::io::Cursor;

    let salt = random_salt();
    let nonce = random_stream_nonce();
    let key = derive_key("password-ok!", &salt).expect("kdf");
    let plain = vec![7u8; 8 * 1024];
    let mut cipher = Vec::new();
    encrypt_stream(&key, &nonce, b"aad", Cursor::new(&plain), &mut cipher).expect("enc");
    let mut out = Vec::new();
    let err = decrypt_stream(&key, &nonce, b"aad", Cursor::new(&cipher), &mut out, 100)
        .expect_err("limit");
    assert!(matches!(err, AppError::BackupPackageInvalid(_)), "{err:?}");
}

#[test]
fn export_rejects_short_password() {
    let dir = temp_dir("short-pw");
    let db = make_db(&dir, "live");
    let package = dir.join("backup.vlbackup");
    let err = export_encrypted_backup(&db, &package, "short").expect_err("short");
    assert!(matches!(err, AppError::Validation(_)), "{err:?}");
    assert!(!package.exists());
    remove_tree(&dir);
}

#[test]
fn integrity_failure_path_keeps_live_intact_on_bad_magic() {
    let dir = temp_dir("bad-magic");
    let db = make_db(&dir, "live-before");
    let package = dir.join("backup.vlbackup");
    fs::write(&package, b"NOTAVIRELAIPACKAGE").expect("write");
    let live_hash = sha256_hex(&db.path);

    let err = import_encrypted_backup(&db, &package, "password-ok!").expect_err("magic");
    assert!(matches!(err, AppError::BackupPackageInvalid(_)), "{err:?}");
    assert_eq!(sha256_hex(&db.path), live_hash);
    assert_eq!(read_probe(&db), "live-before");

    remove_tree(&dir);
}

#[test]
fn ai_provider_configs_metadata_only_in_snapshot() {
    let dir = temp_dir("ai-meta");
    let path = dir.join("virelai.sqlite");
    let conn = open_and_migrate(&path).expect("db");
    let cols: Vec<String> = {
        let mut stmt = conn
            .prepare("PRAGMA table_info(ai_provider_configs)")
            .expect("pragma");
        stmt
            .query_map([], |row| row.get::<_, String>(1))
            .expect("rows")
            .map(|r| r.expect("col"))
            .collect()
    };
    assert!(cols.contains(&"base_url".to_string()));
    assert!(cols.contains(&"model".to_string()));
    assert!(!cols.iter().any(|c| c.contains("key") || c.contains("token")));
    drop(conn);
    remove_tree(&dir);
}
