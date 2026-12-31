//! Virelai account gate for cloud backup commands.

use crate::account::AccountAuthService;

use super::error::CloudBackupError;

/// Require a signed-in Virelai user and return their `user_id`.
///
/// Frontend cannot supply a user_id to impersonate another account.
pub fn require_virelai_user_id(auth: &AccountAuthService) -> Result<String, CloudBackupError> {
    let view = auth.account_view();
    if !view.signed_in {
        return Err(CloudBackupError::AccountRequired);
    }
    match view.user_id {
        Some(id) if !id.trim().is_empty() => Ok(id),
        _ => Err(CloudBackupError::AccountRequired),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::account::AccountAuthService;

    #[test]
    fn unsigned_in_is_rejected() {
        let auth = AccountAuthService::bootstrap_signed_out_for_tests();
        let err = require_virelai_user_id(&auth).expect_err("unsigned");
        assert_eq!(err, CloudBackupError::AccountRequired);
        assert_eq!(err.code(), "ACCOUNT_REQUIRED");
    }
}
