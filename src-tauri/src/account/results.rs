//! Safe DTOs returned by auth commands (no tokens).

use serde::Serialize;

use super::view::AccountView;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SignUpResult {
    /// True when Supabase accepted registration but issued no session (confirm email).
    pub pending_email_verification: bool,
    pub email: Option<String>,
    pub account: AccountView,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ResendVerificationResult {
    pub sent: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct SignOutResult {
    /// Memory cleared and keyring session deleted (or already absent).
    pub local_cleared: bool,
    /// Remote logout succeeded when attempted; `None` if no access token / not configured.
    pub remote_ok: Option<bool>,
    pub account: AccountView,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DeleteAccountResult {
    /// Memory cleared and keyring session deleted (or already absent).
    pub local_cleared: bool,
    /// Remote user deletion succeeded (required before local clear).
    pub remote_deleted: bool,
    /// Former user id for best-effort cleanup of Drive credentials.
    pub deleted_user_id: Option<String>,
    pub account: AccountView,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct PasswordResetRequestResult {
    /// True when the Auth API accepted the recover request (does not confirm mailbox delivery).
    pub sent: bool,
}
