//! Google OAuth Desktop client config.
//!
//! Google still requires the Desktop "client secret" on the token endpoint even
//! with PKCE (`invalid_request` / "client_secret is missing" otherwise). Desktop
//! secrets are public-client material (embedded in the app); PKCE is the real
//! protection. Never log the secret.

use std::fmt;

use zeroize::Zeroizing;

#[derive(Clone, PartialEq, Eq)]
pub struct GoogleOAuthConfig {
    client_id: String,
    client_secret: Zeroizing<String>,
    configured: bool,
}

impl fmt::Debug for GoogleOAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GoogleOAuthConfig")
            .field("client_id", &"[redacted]")
            .field("client_secret", &"[redacted]")
            .field("configured", &self.configured)
            .finish()
    }
}

impl GoogleOAuthConfig {
    pub fn client_id(&self) -> &str {
        &self.client_id
    }

    pub fn client_secret(&self) -> &str {
        self.client_secret.as_str()
    }

    pub fn is_configured(&self) -> bool {
        self.configured
    }

    pub fn from_parts(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
    ) -> Self {
        let client_id = client_id.into().trim().to_string();
        let client_secret = Zeroizing::new(client_secret.into().trim().to_string());
        let configured = is_plausible_google_client_id(&client_id)
            && is_plausible_google_client_secret(client_secret.as_str());
        Self {
            client_id,
            client_secret,
            configured,
        }
    }

    pub fn unconfigured() -> Self {
        Self {
            client_id: String::new(),
            client_secret: Zeroizing::new(String::new()),
            configured: false,
        }
    }
}

pub fn load_google_oauth_config() -> GoogleOAuthConfig {
    let client_id = read_config_value("VIRELAI_GOOGLE_OAUTH_CLIENT_ID").unwrap_or_default();
    let client_secret =
        read_config_value("VIRELAI_GOOGLE_OAUTH_CLIENT_SECRET").unwrap_or_default();
    GoogleOAuthConfig::from_parts(client_id, client_secret)
}

fn read_config_value(name: &str) -> Option<String> {
    if let Ok(value) = std::env::var(name) {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    match name {
        "VIRELAI_GOOGLE_OAUTH_CLIENT_ID" => option_env!("VIRELAI_GOOGLE_OAUTH_CLIENT_ID")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        "VIRELAI_GOOGLE_OAUTH_CLIENT_SECRET" => option_env!("VIRELAI_GOOGLE_OAUTH_CLIENT_SECRET")
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        _ => None,
    }
}

fn is_plausible_google_client_id(value: &str) -> bool {
    // Desktop OAuth client IDs end with .apps.googleusercontent.com
    value.len() >= 20
        && value.contains('.')
        && value.ends_with(".apps.googleusercontent.com")
        && !value.contains(' ')
}

fn is_plausible_google_client_secret(value: &str) -> bool {
    // Desktop secrets are typically GOCSPX-… ; accept any non-trivial token.
    let trimmed = value.trim();
    trimmed.len() >= 8 && !trimmed.contains([' ', '\n', '\r', '\t'])
}
