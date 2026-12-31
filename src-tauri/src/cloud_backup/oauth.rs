//! Google OAuth Authorization Code + PKCE with Windows loopback redirect.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use rand::RngCore;
use sha2::{Digest, Sha256};
use url::Url;
use zeroize::Zeroizing;

use super::config::GoogleOAuthConfig;
use super::credentials::GoogleTokenSet;
use super::error::CloudBackupError;

pub const DRIVE_FILE_SCOPE: &str = "https://www.googleapis.com/auth/drive.file";
const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const REVOKE_URL: &str = "https://oauth2.googleapis.com/revoke";
const OAUTH_TIMEOUT: Duration = Duration::from_secs(300);
const HTTP_TIMEOUT: Duration = Duration::from_secs(60);

pub struct GoogleOauthClient {
    config: GoogleOAuthConfig,
}

impl GoogleOauthClient {
    pub fn new(config: GoogleOAuthConfig) -> Result<Self, CloudBackupError> {
        if !config.is_configured() {
            return Err(CloudBackupError::GoogleNotConfigured);
        }
        Ok(Self { config })
    }

    /// Run full browser PKCE authorize and return tokens (never logged).
    ///
    /// `should_cancel` is polled while waiting for the loopback redirect so the
    /// UI can abort without freezing (caller should run this off the UI thread).
    pub fn authorize_interactive<F>(
        &self,
        should_cancel: F,
    ) -> Result<GoogleTokenSet, CloudBackupError>
    where
        F: Fn() -> bool,
    {
        let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| {
            CloudBackupError::Io(format!("failed to bind OAuth loopback listener: {e}"))
        })?;
        listener
            .set_nonblocking(false)
            .map_err(|e| CloudBackupError::Io(format!("failed to configure OAuth listener: {e}")))?;
        let port = listener
            .local_addr()
            .map_err(|e| CloudBackupError::Io(format!("failed to read OAuth listener port: {e}")))?
            .port();
        let redirect_uri = format!("http://127.0.0.1:{port}");

        let state = random_urlsafe(32);
        let verifier = Zeroizing::new(random_urlsafe(64));
        let challenge = pkce_challenge(verifier.as_str());

        let mut auth = Url::parse(AUTH_URL)
            .map_err(|_| CloudBackupError::Internal("invalid Google auth URL".into()))?;
        {
            let mut q = auth.query_pairs_mut();
            q.append_pair("client_id", self.config.client_id());
            q.append_pair("redirect_uri", &redirect_uri);
            q.append_pair("response_type", "code");
            q.append_pair("scope", DRIVE_FILE_SCOPE);
            q.append_pair("state", &state);
            q.append_pair("code_challenge", &challenge);
            q.append_pair("code_challenge_method", "S256");
            q.append_pair("access_type", "offline");
            q.append_pair("prompt", "consent");
        }

        open::that(auth.as_str()).map_err(|_| {
            CloudBackupError::Io("failed to open the system browser for Google sign-in".into())
        })?;

        let mut pending = wait_for_callback(&listener, OAUTH_TIMEOUT, &should_cancel)?;
        if pending.oauth_error.is_some() || pending.code.as_deref().unwrap_or("").trim().is_empty()
        {
            write_browser_message(
                &mut pending.stream,
                "Virelai Google authorization was cancelled. You can close this window.",
            );
            return Err(CloudBackupError::GoogleOauthCancelled);
        }
        if pending.state.as_deref() != Some(state.as_str()) {
            write_browser_message(
                &mut pending.stream,
                "Virelai Google authorization failed (state mismatch). You can close this window.",
            );
            return Err(CloudBackupError::GoogleOauthCancelled);
        }

        let code = pending.code.take().unwrap_or_default();
        // Finish the browser response before calling Google. Holding the loopback
        // socket open during token exchange produced misleading UX earlier.
        write_browser_message(
            &mut pending.stream,
            "Authorization received. Return to Virelai while it finishes Google sign-in.",
        );
        drop(pending.stream);
        self.exchange_code(&code, &redirect_uri, verifier.as_str())
    }

    pub fn refresh_access_token(
        &self,
        refresh_token: &str,
    ) -> Result<(String, i64), CloudBackupError> {
        let form = [
            ("client_id", self.config.client_id()),
            ("client_secret", self.config.client_secret()),
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
        ];
        let (status, body) = post_form(TOKEN_URL, &form)?;
        if status == 400 || status == 401 {
            return Err(CloudBackupError::GoogleAuthRevoked);
        }
        if !(200..300).contains(&status) {
            return Err(CloudBackupError::GoogleAuthExpired);
        }
        let value: serde_json::Value =
            serde_json::from_slice(&body).map_err(|_| CloudBackupError::GoogleAuthExpired)?;
        let access = value
            .get("access_token")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .ok_or(CloudBackupError::GoogleAuthExpired)?
            .to_string();
        let expires_in = value
            .get("expires_in")
            .and_then(|v| v.as_i64())
            .unwrap_or(3600);
        Ok((access, now_unix().saturating_add(expires_in)))
    }

    pub fn revoke_token(&self, token: &str) -> Result<(), CloudBackupError> {
        // Best-effort revoke; ignore network failures after local delete.
        let form = [("token", token)];
        let _ = post_form(REVOKE_URL, &form);
        Ok(())
    }

    fn exchange_code(
        &self,
        code: &str,
        redirect_uri: &str,
        verifier: &str,
    ) -> Result<GoogleTokenSet, CloudBackupError> {
        // Use ureq (same TLS stack as Virelai account auth). reqwest+rustls was
        // misreported as a generic Drive "network" failure on some Windows setups.
        // Google Desktop token endpoint still requires client_secret even with PKCE
        // (otherwise: invalid_request / "client_secret is missing").
        let form = [
            ("client_id", self.config.client_id()),
            ("client_secret", self.config.client_secret()),
            ("code", code),
            ("code_verifier", verifier),
            ("grant_type", "authorization_code"),
            ("redirect_uri", redirect_uri),
        ];
        let (status, body) = post_form(TOKEN_URL, &form)?;
        let value: serde_json::Value =
            serde_json::from_slice(&body).unwrap_or(serde_json::json!({}));
        if !(200..300).contains(&status) {
            return Err(map_token_endpoint_error(status, &value));
        }
        let access = value
            .get("access_token")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                CloudBackupError::Validation(
                    "Google token response was incomplete (missing access token). Try connecting again."
                        .into(),
                )
            })?
            .to_string();
        let refresh = value
            .get("refresh_token")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                CloudBackupError::Validation(
                    "Google did not return a refresh token. Open https://myaccount.google.com/permissions , remove Virelai access, then connect again.".into(),
                )
            })?
            .to_string();
        let expires_in = value
            .get("expires_in")
            .and_then(|v| v.as_i64())
            .unwrap_or(3600);
        Ok(GoogleTokenSet {
            refresh_token: refresh,
            access_token: access,
            access_expires_at_unix: now_unix().saturating_add(expires_in),
            account_email: None,
        })
    }
}

fn post_form(url: &str, form: &[(&str, &str)]) -> Result<(u16, Vec<u8>), CloudBackupError> {
    let mut builder = ureq::AgentBuilder::new()
        .timeout(HTTP_TIMEOUT)
        .timeout_connect(HTTP_TIMEOUT)
        .redirects(5);
    if let Some(proxy) = super::system_proxy::ureq_proxy() {
        builder = builder.proxy(proxy);
    }
    let agent = builder.build();
    let request = agent
        .post(url)
        .set("Accept", "application/json")
        .set("Content-Type", "application/x-www-form-urlencoded");
    match request.send_form(form) {
        Ok(response) => {
            let status = response.status();
            let body = read_body_capped(response)?;
            Ok((status, body))
        }
        Err(ureq::Error::Status(status, response)) => {
            let body = read_body_capped(response)?;
            Ok((status, body))
        }
        Err(ureq::Error::Transport(_)) => Err(CloudBackupError::Validation(
            "Could not complete Google token exchange (connection failed). If you use Clash/V2Ray, enable system proxy or TUN so Virelai can reach oauth2.googleapis.com.".into(),
        )),
    }
}

fn read_body_capped(response: ureq::Response) -> Result<Vec<u8>, CloudBackupError> {
    let mut body = Vec::new();
    response
        .into_reader()
        .take(256 * 1024)
        .read_to_end(&mut body)
        .map_err(|_| {
            CloudBackupError::Validation(
                "Google token endpoint returned an unreadable response. Try connecting again."
                    .into(),
            )
        })?;
    Ok(body)
}

struct PendingCallback {
    stream: TcpStream,
    code: Option<String>,
    state: Option<String>,
    oauth_error: Option<String>,
}

fn wait_for_callback<F>(
    listener: &TcpListener,
    timeout: Duration,
    should_cancel: &F,
) -> Result<PendingCallback, CloudBackupError>
where
    F: Fn() -> bool,
{
    listener
        .set_nonblocking(true)
        .map_err(|e| CloudBackupError::Io(format!("failed to configure OAuth listener: {e}")))?;

    let started = Instant::now();
    let (mut stream, _) = loop {
        if should_cancel() {
            return Err(CloudBackupError::GoogleOauthCancelled);
        }
        if started.elapsed() > timeout {
            return Err(CloudBackupError::GoogleOauthCancelled);
        }
        match listener.accept() {
            Ok(accepted) => break accepted,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(100));
            }
            Err(e) => {
                return Err(CloudBackupError::Io(format!(
                    "OAuth callback accept failed: {e}"
                )));
            }
        }
    };
    stream
        .set_nonblocking(false)
        .map_err(|e| CloudBackupError::Io(format!("failed to configure OAuth stream: {e}")))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));

    let request = read_http_headers(&mut stream)?;
    let first_line = request.lines().next().unwrap_or("");
    // GET /?code=...&state=... HTTP/1.1
    let path = first_line.split_whitespace().nth(1).unwrap_or("/");
    let url = Url::parse(&format!("http://127.0.0.1{path}"))
        .map_err(|_| CloudBackupError::GoogleOauthCancelled)?;

    let mut code = None;
    let mut state = None;
    let mut oauth_error = None;
    for (k, v) in url.query_pairs() {
        match k.as_ref() {
            "code" => code = Some(v.into_owned()),
            "state" => state = Some(v.into_owned()),
            "error" => oauth_error = Some(v.into_owned()),
            _ => {}
        }
    }

    Ok(PendingCallback {
        stream,
        code,
        state,
        oauth_error,
    })
}

fn read_http_headers(stream: &mut TcpStream) -> Result<String, CloudBackupError> {
    let mut buf = Vec::with_capacity(2048);
    let mut chunk = [0u8; 1024];
    loop {
        if buf.len() > 16 * 1024 {
            return Err(CloudBackupError::GoogleOauthCancelled);
        }
        let n = stream
            .read(&mut chunk)
            .map_err(|_| CloudBackupError::GoogleOauthCancelled)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") {
            break;
        }
    }
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

fn write_browser_message(stream: &mut TcpStream, message: &str) {
    let body = format!(
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>Virelai</title></head><body><p>{}</p></body></html>",
        html_escape(message)
    );
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.flush();
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn map_token_endpoint_error(status: u16, value: &serde_json::Value) -> CloudBackupError {
    let error = value
        .get("error")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match error.as_str() {
        "access_denied" => CloudBackupError::GoogleOauthCancelled,
        "invalid_grant" => CloudBackupError::Validation(
            "Google rejected the authorization code. Try connecting again.".into(),
        ),
        "redirect_uri_mismatch" => CloudBackupError::Validation(
            "Google OAuth redirect URI mismatch. Use a Desktop OAuth client ID and rebuild.".into(),
        ),
        "invalid_client" => CloudBackupError::Validation(
            "Google rejected the OAuth client ID. Check VIRELAI_GOOGLE_OAUTH_CLIENT_ID and rebuild."
                .into(),
        ),
        "unauthorized_client" => CloudBackupError::Validation(
            "This Google OAuth client is not allowed for desktop loopback. Create a Desktop app client."
                .into(),
        ),
        "invalid_request" => {
            let description = value
                .get("error_description")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if description.contains("client_secret") {
                CloudBackupError::Validation(
                    "Google requires the Desktop OAuth client secret. Set VIRELAI_GOOGLE_OAUTH_CLIENT_SECRET in .env and rebuild.".into(),
                )
            } else {
                CloudBackupError::Validation(
                    "Google rejected the token request. Confirm Desktop Client ID + Client Secret in .env, then rebuild.".into(),
                )
            }
        }
        other => {
            let detail = if other.is_empty() {
                format!("HTTP {status}")
            } else {
                // Google error codes are stable snake_case tokens — safe to show.
                let safe: String = other
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                    .take(64)
                    .collect();
                format!("HTTP {status}, {safe}")
            };
            CloudBackupError::Validation(format!(
                "Google token exchange failed ({detail}). Confirm Desktop OAuth Client ID + Drive API, then try again."
            ))
        }
    }
}

fn pkce_challenge(verifier: &str) -> String {
    let digest = Sha256::digest(verifier.as_bytes());
    base64_url_encode(&digest)
}

fn random_urlsafe(len: usize) -> String {
    let mut bytes = vec![0u8; len];
    rand::thread_rng().fill_bytes(&mut bytes);
    base64_url_encode(&bytes)
}

fn base64_url_encode(bytes: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(bytes)
}

pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge_is_stable_s256() {
        // RFC 7636 appendix B example (truncated verifier).
        let challenge = pkce_challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk");
        assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn map_token_errors_are_actionable() {
        let value = serde_json::json!({"error": "redirect_uri_mismatch"});
        let err = map_token_endpoint_error(400, &value);
        assert!(matches!(err, CloudBackupError::Validation(_)));
        assert!(err.to_string().contains("Desktop"));
    }
}
