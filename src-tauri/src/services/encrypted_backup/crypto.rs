//! Argon2id + XChaCha20-Poly1305 STREAM (BE32) helpers.
//!
//! Passwords and derived keys are zeroized on drop. Never log secrets.

use std::io::{Read, Write};

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::generic_array::GenericArray;
use chacha20poly1305::aead::stream::{
    DecryptorBE32, EncryptorBE32, Nonce as StreamNonce, StreamBE32,
};
use chacha20poly1305::aead::{KeyInit, OsRng, Payload};
use chacha20poly1305::XChaCha20Poly1305;
use rand::RngCore;
use zeroize::{Zeroize, Zeroizing};

use crate::error::AppError;

/// Plaintext chunk size for STREAM segments (bounded memory).
pub const CHUNK_SIZE: usize = 64 * 1024;
/// AEAD tag overhead per STREAM segment.
pub const TAG_SIZE: usize = 16;
pub const SALT_LEN: usize = 16;
/// STREAM BE32 consumes 5 bytes of the 24-byte XChaCha nonce for counter+last flag.
pub const STREAM_NONCE_LEN: usize = 19;

/// Argon2id memory cost (KiB). 64 MiB — desktop-friendly; format-locked for v1.
pub const ARGON2_M_KIB: u32 = 64 * 1024;
pub const ARGON2_T_COST: u32 = 3;
pub const ARGON2_P_COST: u32 = 1;

pub const MIN_PASSWORD_LEN: usize = 8;
pub const MAX_PASSWORD_LEN: usize = 1024;

type StreamAeadNonce = StreamNonce<XChaCha20Poly1305, StreamBE32<XChaCha20Poly1305>>;

#[derive(Zeroize)]
#[zeroize(drop)]
pub struct BackupKey([u8; 32]);

impl BackupKey {
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

pub fn validate_password(password: &str) -> Result<(), AppError> {
    let len = password.chars().count();
    if len < MIN_PASSWORD_LEN {
        return Err(AppError::Validation(format!(
            "backup password must be at least {MIN_PASSWORD_LEN} characters"
        )));
    }
    if password.len() > MAX_PASSWORD_LEN {
        return Err(AppError::Validation(format!(
            "backup password must be at most {MAX_PASSWORD_LEN} bytes"
        )));
    }
    Ok(())
}

pub fn random_salt() -> [u8; SALT_LEN] {
    let mut salt = [0u8; SALT_LEN];
    OsRng.fill_bytes(&mut salt);
    salt
}

pub fn random_stream_nonce() -> [u8; STREAM_NONCE_LEN] {
    let mut nonce = [0u8; STREAM_NONCE_LEN];
    OsRng.fill_bytes(&mut nonce);
    nonce
}

pub fn derive_key(password: &str, salt: &[u8]) -> Result<BackupKey, AppError> {
    if salt.len() != SALT_LEN {
        return Err(AppError::BackupPackageInvalid(
            "invalid Argon2 salt length".to_string(),
        ));
    }
    let params = Params::new(ARGON2_M_KIB, ARGON2_T_COST, ARGON2_P_COST, Some(32)).map_err(
        |_| AppError::Internal("failed to build Argon2 params".to_string()),
    )?;
    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut key = BackupKey([0u8; 32]);
    argon2
        .hash_password_into(password.as_bytes(), salt, &mut key.0)
        .map_err(|_| AppError::Internal("Argon2id key derivation failed".to_string()))?;
    Ok(key)
}

fn stream_nonce_from_bytes(bytes: &[u8; STREAM_NONCE_LEN]) -> StreamAeadNonce {
    *GenericArray::from_slice(bytes)
}

/// Encrypt `plaintext` reader into STREAM ciphertext on `output`.
///
/// `aad` (typically the package header JSON) is authenticated on every segment.
pub fn encrypt_stream<R: Read, W: Write>(
    key: &BackupKey,
    stream_nonce: &[u8; STREAM_NONCE_LEN],
    aad: &[u8],
    mut plaintext: R,
    mut output: W,
) -> Result<(), AppError> {
    let aead = XChaCha20Poly1305::new(key.as_bytes().into());
    let nonce = stream_nonce_from_bytes(stream_nonce);
    let mut encryptor = EncryptorBE32::from_aead(aead, &nonce);

    let mut buf = Zeroizing::new(vec![0u8; CHUNK_SIZE]);
    loop {
        let n = read_exact_or_short(&mut plaintext, &mut buf)?;
        if n == 0 {
            let ciphertext = encryptor
                .encrypt_last(Payload {
                    msg: &[],
                    aad,
                })
                .map_err(|_| AppError::Internal("STREAM encrypt_last failed".to_string()))?;
            output.write_all(&ciphertext).map_err(|e| {
                AppError::Io(format!("failed to write encrypted backup segment: {e}"))
            })?;
            break;
        }
        if n == CHUNK_SIZE {
            let ciphertext = encryptor
                .encrypt_next(Payload {
                    msg: &buf[..n],
                    aad,
                })
                .map_err(|_| AppError::Internal("STREAM encrypt_next failed".to_string()))?;
            output.write_all(&ciphertext).map_err(|e| {
                AppError::Io(format!("failed to write encrypted backup segment: {e}"))
            })?;
        } else {
            let ciphertext = encryptor
                .encrypt_last(Payload {
                    msg: &buf[..n],
                    aad,
                })
                .map_err(|_| AppError::Internal("STREAM encrypt_last failed".to_string()))?;
            output.write_all(&ciphertext).map_err(|e| {
                AppError::Io(format!("failed to write encrypted backup segment: {e}"))
            })?;
            break;
        }
    }
    output
        .flush()
        .map_err(|e| AppError::Io(format!("failed to flush encrypted backup: {e}")))?;
    Ok(())
}

/// Decrypt STREAM ciphertext from `input` into `output`.
///
/// Authentication failure (wrong password or tampering) maps to [`AppError::BackupDecryptFailed`]
/// without distinguishing the cause.
pub fn decrypt_stream<R: Read, W: Write>(
    key: &BackupKey,
    stream_nonce: &[u8; STREAM_NONCE_LEN],
    aad: &[u8],
    mut input: R,
    mut output: W,
    max_plaintext_bytes: u64,
) -> Result<u64, AppError> {
    let aead = XChaCha20Poly1305::new(key.as_bytes().into());
    let nonce = stream_nonce_from_bytes(stream_nonce);
    let mut decryptor = DecryptorBE32::from_aead(aead, &nonce);

    let cipher_chunk = CHUNK_SIZE + TAG_SIZE;
    let mut buf = vec![0u8; cipher_chunk];
    let mut written: u64 = 0;

    loop {
        let n = read_exact_or_short(&mut input, &mut buf)?;
        if n == 0 {
            return Err(AppError::BackupDecryptFailed(
                "encrypted backup payload is empty or truncated".to_string(),
            ));
        }
        let is_last = n < cipher_chunk;
        if is_last {
            let plaintext = decryptor
                .decrypt_last(Payload {
                    msg: &buf[..n],
                    aad,
                })
                .map_err(|_| decrypt_failed())?;
            written = written
                .checked_add(plaintext.len() as u64)
                .ok_or_else(|| {
                    AppError::BackupPackageInvalid("decrypted payload size overflow".to_string())
                })?;
            if written > max_plaintext_bytes {
                return Err(AppError::BackupPackageInvalid(
                    "decrypted payload exceeds size limit".to_string(),
                ));
            }
            output
                .write_all(&plaintext)
                .map_err(|e| AppError::Io(format!("failed to write decrypted payload: {e}")))?;

            let mut extra = [0u8; 1];
            match input.read(&mut extra) {
                Ok(0) => {}
                Ok(_) => {
                    return Err(AppError::BackupDecryptFailed(
                        "encrypted backup has trailing data after final segment".to_string(),
                    ));
                }
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {
                    // One more try after interrupt.
                    match input.read(&mut extra) {
                        Ok(0) => {}
                        Ok(_) => {
                            return Err(AppError::BackupDecryptFailed(
                                "encrypted backup has trailing data after final segment"
                                    .to_string(),
                            ));
                        }
                        Err(e2) => {
                            return Err(AppError::Io(format!(
                                "failed to read encrypted backup payload: {e2}"
                            )));
                        }
                    }
                }
                Err(e) => {
                    return Err(AppError::Io(format!(
                        "failed to read encrypted backup payload: {e}"
                    )));
                }
            }
            break;
        }

        let plaintext = decryptor
            .decrypt_next(Payload {
                msg: &buf[..n],
                aad,
            })
            .map_err(|_| decrypt_failed())?;
        written = written
            .checked_add(plaintext.len() as u64)
            .ok_or_else(|| {
                AppError::BackupPackageInvalid("decrypted payload size overflow".to_string())
            })?;
        if written > max_plaintext_bytes {
            return Err(AppError::BackupPackageInvalid(
                "decrypted payload exceeds size limit".to_string(),
            ));
        }
        output
            .write_all(&plaintext)
            .map_err(|e| AppError::Io(format!("failed to write decrypted payload: {e}")))?;
    }

    output
        .flush()
        .map_err(|e| AppError::Io(format!("failed to flush decrypted payload: {e}")))?;
    Ok(written)
}

fn decrypt_failed() -> AppError {
    AppError::BackupDecryptFailed(
        "backup password is incorrect or the backup file is damaged".to_string(),
    )
}

/// Authenticate the first STREAM segment only (password probe; discards plaintext).
///
/// Wrong password or tampering returns [`AppError::BackupDecryptFailed`].
pub fn verify_stream_password<R: Read>(
    key: &BackupKey,
    stream_nonce: &[u8; STREAM_NONCE_LEN],
    aad: &[u8],
    mut input: R,
) -> Result<(), AppError> {
    let aead = XChaCha20Poly1305::new(key.as_bytes().into());
    let nonce = stream_nonce_from_bytes(stream_nonce);
    let mut decryptor = DecryptorBE32::from_aead(aead, &nonce);

    let cipher_chunk = CHUNK_SIZE + TAG_SIZE;
    let mut buf = vec![0u8; cipher_chunk];
    let n = read_exact_or_short(&mut input, &mut buf)?;
    if n == 0 {
        return Err(AppError::BackupDecryptFailed(
            "encrypted backup payload is empty or truncated".to_string(),
        ));
    }

    // Discard plaintext on success; only auth matters for the probe.
    let _plaintext = if n < cipher_chunk {
        decryptor
            .decrypt_last(Payload {
                msg: &buf[..n],
                aad,
            })
            .map_err(|_| decrypt_failed())?
    } else {
        decryptor
            .decrypt_next(Payload {
                msg: &buf[..n],
                aad,
            })
            .map_err(|_| decrypt_failed())?
    };
    Ok(())
}

fn read_exact_or_short<R: Read>(reader: &mut R, buf: &mut [u8]) -> Result<usize, AppError> {
    let mut filled = 0;
    while filled < buf.len() {
        match reader.read(&mut buf[filled..]) {
            Ok(0) => return Ok(filled),
            Ok(n) => filled += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => {
                return Err(AppError::Io(format!(
                    "failed to read backup stream: {e}"
                )));
            }
        }
    }
    Ok(filled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn round_trip_stream_with_aad() {
        let password = "correct-horse";
        let salt = random_salt();
        let nonce = random_stream_nonce();
        let key = derive_key(password, &salt).expect("kdf");
        let aad = b"header-json-bytes";
        let plain = b"hello encrypted backup payload ".repeat(3000);

        let mut cipher = Vec::new();
        encrypt_stream(&key, &nonce, aad, Cursor::new(&plain), &mut cipher).expect("enc");

        let key2 = derive_key(password, &salt).expect("kdf2");
        let mut out = Vec::new();
        let n = decrypt_stream(
            &key2,
            &nonce,
            aad,
            Cursor::new(&cipher),
            &mut out,
            plain.len() as u64,
        )
        .expect("dec");
        assert_eq!(n, plain.len() as u64);
        assert_eq!(out, plain);
    }

    #[test]
    fn wrong_password_fails_auth() {
        let salt = random_salt();
        let nonce = random_stream_nonce();
        let key = derive_key("password-one", &salt).expect("kdf");
        let aad = b"aad";
        let plain = b"secret-bytes";
        let mut cipher = Vec::new();
        encrypt_stream(&key, &nonce, aad, Cursor::new(plain), &mut cipher).expect("enc");

        let bad = derive_key("password-two", &salt).expect("kdf");
        let mut out = Vec::new();
        let err = decrypt_stream(&bad, &nonce, aad, Cursor::new(&cipher), &mut out, 1024)
            .expect_err("must fail");
        assert!(matches!(err, AppError::BackupDecryptFailed(_)), "{err:?}");
        assert!(out.is_empty());
    }

    #[test]
    fn tampered_ciphertext_fails() {
        let salt = random_salt();
        let nonce = random_stream_nonce();
        let key = derive_key("password-ok!", &salt).expect("kdf");
        let aad = b"aad";
        let mut cipher = Vec::new();
        encrypt_stream(&key, &nonce, aad, Cursor::new(b"payload"), &mut cipher).expect("enc");
        let flip = cipher.len() / 2;
        cipher[flip] ^= 0x5a;

        let mut out = Vec::new();
        let err = decrypt_stream(&key, &nonce, aad, Cursor::new(&cipher), &mut out, 1024)
            .expect_err("tamper");
        assert!(matches!(err, AppError::BackupDecryptFailed(_)), "{err:?}");
    }

    #[test]
    fn tampered_aad_fails() {
        let salt = random_salt();
        let nonce = random_stream_nonce();
        let key = derive_key("password-ok!", &salt).expect("kdf");
        let mut cipher = Vec::new();
        encrypt_stream(&key, &nonce, b"aad-a", Cursor::new(b"payload"), &mut cipher).expect("enc");
        let mut out = Vec::new();
        let err = decrypt_stream(&key, &nonce, b"aad-b", Cursor::new(&cipher), &mut out, 1024)
            .expect_err("aad");
        assert!(matches!(err, AppError::BackupDecryptFailed(_)), "{err:?}");
    }
}
