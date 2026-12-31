//! Google OAuth token persistence (Keyring), isolated from account/AI stores.

use std::sync::{Mutex, MutexGuard};

use keyring::Entry;
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize, ZeroizeOnDrop};

use crate::services::credential_store::CredentialError;

use super::error::CloudBackupError;

/// Windows Credential Manager service for Google Drive OAuth.
pub const GOOGLE_CREDENTIAL_SERVICE: &str = "com.virelai.app.cloud.google";

#[derive(Debug, Clone, Serialize, Deserialize, Zeroize, ZeroizeOnDrop)]
pub struct GoogleTokenSet {
    pub refresh_token: String,
    pub access_token: String,
    /// Unix seconds; 0 means unknown.
    pub access_expires_at_unix: i64,
    /// Optional Google account email for UI (non-secret).
    #[zeroize(skip)]
    pub account_email: Option<String>,
}

impl GoogleTokenSet {
    pub fn access_valid(&self, now_unix: i64) -> bool {
        !self.access_token.is_empty()
            && self.access_expires_at_unix > 0
            && self.access_expires_at_unix > now_unix + 60
    }
}

pub struct GoogleCredentialStore {
    lock: Mutex<()>,
}

impl GoogleCredentialStore {
    pub fn new() -> Self {
        Self {
            lock: Mutex::new(()),
        }
    }

    pub fn credential_id_for_user(user_id: &str) -> Result<String, CloudBackupError> {
        let trimmed = user_id.trim();
        if trimmed.is_empty() || trimmed.len() > 200 {
            return Err(CloudBackupError::Validation(
                "invalid Virelai user id for cloud credentials".into(),
            ));
        }
        if trimmed.contains(['/', '\\', '\0', '\n', '\r']) {
            return Err(CloudBackupError::Validation(
                "invalid Virelai user id for cloud credentials".into(),
            ));
        }
        Ok(format!("drive:{trimmed}"))
    }

    pub fn load(&self, user_id: &str) -> Result<Option<GoogleTokenSet>, CloudBackupError> {
        let id = Self::credential_id_for_user(user_id)?;
        let _guard = lock_mutex(&self.lock)?;
        let entry = Entry::new(GOOGLE_CREDENTIAL_SERVICE, &id).map_err(map_keyring)?;
        match entry.get_password() {
            Ok(raw) => {
                let tokens: GoogleTokenSet = serde_json::from_str(&raw).map_err(|_| {
                    CloudBackupError::GoogleAuthExpired
                })?;
                if tokens.refresh_token.trim().is_empty() {
                    return Err(CloudBackupError::GoogleAuthRequired);
                }
                // Access tokens are optional at rest (refresh-on-demand).
                Ok(Some(tokens))
            }
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(map_keyring(error).into()),
        }
    }

    pub fn save(&self, user_id: &str, tokens: &GoogleTokenSet) -> Result<(), CloudBackupError> {
        if tokens.refresh_token.trim().is_empty() {
            return Err(CloudBackupError::Validation(
                "Google refresh token missing".into(),
            ));
        }
        let id = Self::credential_id_for_user(user_id)?;
        let raw = serde_json::to_string(tokens).map_err(|_| {
            CloudBackupError::Internal("failed to serialize Google tokens".into())
        })?;
        let _guard = lock_mutex(&self.lock)?;
        let entry = Entry::new(GOOGLE_CREDENTIAL_SERVICE, &id).map_err(map_keyring)?;
        entry.set_password(&raw).map_err(map_keyring)?;
        Ok(())
    }

    pub fn delete(&self, user_id: &str) -> Result<(), CloudBackupError> {
        let id = Self::credential_id_for_user(user_id)?;
        let _guard = lock_mutex(&self.lock)?;
        let entry = Entry::new(GOOGLE_CREDENTIAL_SERVICE, &id).map_err(map_keyring)?;
        match entry.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(map_keyring(error).into()),
        }
    }

    pub fn has_tokens(&self, user_id: &str) -> Result<bool, CloudBackupError> {
        Ok(self.load(user_id)?.is_some())
    }

    pub fn probe_available(&self) -> bool {
        match Entry::new(GOOGLE_CREDENTIAL_SERVICE, "virelai-probe") {
            Ok(entry) => match entry.get_password() {
                Ok(_) | Err(keyring::Error::NoEntry) => true,
                Err(_) => false,
            },
            Err(_) => false,
        }
    }
}

impl Default for GoogleCredentialStore {
    fn default() -> Self {
        Self::new()
    }
}

/// In-memory store for unit tests (never uses OS keyring).
#[derive(Default)]
pub struct MemoryGoogleCredentialStore {
    inner: Mutex<std::collections::HashMap<String, String>>,
}

impl MemoryGoogleCredentialStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load(&self, user_id: &str) -> Result<Option<GoogleTokenSet>, CloudBackupError> {
        let id = GoogleCredentialStore::credential_id_for_user(user_id)?;
        let map = self.inner.lock().map_err(|_| {
            CloudBackupError::Internal("credential mutex poisoned".into())
        })?;
        match map.get(&id) {
            Some(raw) => {
                let tokens = serde_json::from_str(raw).map_err(|_| {
                    CloudBackupError::GoogleAuthExpired
                })?;
                Ok(Some(tokens))
            }
            None => Ok(None),
        }
    }

    pub fn save(&self, user_id: &str, tokens: &GoogleTokenSet) -> Result<(), CloudBackupError> {
        let id = GoogleCredentialStore::credential_id_for_user(user_id)?;
        let raw = serde_json::to_string(tokens).map_err(|_| {
            CloudBackupError::Internal("failed to serialize Google tokens".into())
        })?;
        let mut map = self.inner.lock().map_err(|_| {
            CloudBackupError::Internal("credential mutex poisoned".into())
        })?;
        map.insert(id, raw);
        Ok(())
    }

    pub fn delete(&self, user_id: &str) -> Result<(), CloudBackupError> {
        let id = GoogleCredentialStore::credential_id_for_user(user_id)?;
        let mut map = self.inner.lock().map_err(|_| {
            CloudBackupError::Internal("credential mutex poisoned".into())
        })?;
        map.remove(&id);
        Ok(())
    }
}

fn lock_mutex(lock: &Mutex<()>) -> Result<MutexGuard<'_, ()>, CloudBackupError> {
    lock.lock()
        .map_err(|_| CloudBackupError::Internal("credential mutex poisoned".into()))
}

fn map_keyring(error: keyring::Error) -> CredentialError {
    match error {
        keyring::Error::NoEntry => CredentialError::NotFound,
        keyring::Error::Ambiguous(_) => CredentialError::Ambiguous,
        keyring::Error::PlatformFailure(_) => CredentialError::Unavailable,
        keyring::Error::TooLong(_, _) | keyring::Error::Invalid(_, _) => {
            CredentialError::InvalidInput
        }
        _ => CredentialError::Internal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credential_id_binds_user() {
        assert_eq!(
            GoogleCredentialStore::credential_id_for_user("user-a").unwrap(),
            "drive:user-a"
        );
        assert_ne!(
            GoogleCredentialStore::credential_id_for_user("user-a").unwrap(),
            GoogleCredentialStore::credential_id_for_user("user-b").unwrap()
        );
    }

    #[test]
    fn memory_store_isolates_users() {
        let store = MemoryGoogleCredentialStore::new();
        let tokens = GoogleTokenSet {
            refresh_token: "rt-a".into(),
            access_token: "at-a".into(),
            access_expires_at_unix: 9_999_999_999,
            account_email: Some("a@example.com".into()),
        };
        store.save("user-a", &tokens).unwrap();
        assert!(store.load("user-b").unwrap().is_none());
        assert_eq!(
            store.load("user-a").unwrap().unwrap().refresh_token,
            "rt-a"
        );
        store.delete("user-a").unwrap();
        assert!(store.load("user-a").unwrap().is_none());
    }
}
