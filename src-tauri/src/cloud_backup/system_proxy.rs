//! Resolve HTTP(S) proxy for Google API calls.
//!
//! Desktop browsers honor Windows "Internet Settings" proxy; ureq/reqwest do not
//! unless configured. Without this, token exchange fails with a transport error
//! whenever Google is only reachable via a local proxy (Clash / V2Ray / etc.).

use ureq::Proxy;

/// Build a ureq proxy from env vars or Windows system proxy settings.
pub fn ureq_proxy() -> Option<Proxy> {
    proxy_url().and_then(|url| Proxy::new(&url).ok())
}

/// Proxy URL suitable for ureq / reqwest (`http://host:port`), if any.
pub fn proxy_url() -> Option<String> {
    if let Some(url) = proxy_url_from_env() {
        return Some(url);
    }
    #[cfg(windows)]
    {
        if let Some(url) = proxy_url_from_windows() {
            return Some(url);
        }
    }
    None
}

fn proxy_url_from_env() -> Option<String> {
    for key in [
        "HTTPS_PROXY",
        "https_proxy",
        "ALL_PROXY",
        "all_proxy",
        "HTTP_PROXY",
        "http_proxy",
    ] {
        if let Ok(raw) = std::env::var(key) {
            if let Some(url) = normalize_proxy_url(&raw) {
                return Some(url);
            }
        }
    }
    None
}

#[cfg(windows)]
fn proxy_url_from_windows() -> Option<String> {
    use winreg::enums::HKEY_CURRENT_USER;
    use winreg::RegKey;

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let settings = hkcu
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Internet Settings")
        .ok()?;
    let enabled: u32 = settings.get_value("ProxyEnable").ok()?;
    if enabled == 0 {
        return None;
    }
    let server: String = settings.get_value("ProxyServer").ok()?;
    parse_windows_proxy_server(&server)
}

/// `ProxyServer` may be `host:port` or `http=host:port;https=host:port`.
#[cfg(windows)]
fn parse_windows_proxy_server(server: &str) -> Option<String> {
    let trimmed = server.trim();
    if trimmed.is_empty() {
        return None;
    }
    if !trimmed.contains('=') {
        return normalize_proxy_url(trimmed);
    }
    let mut http = None;
    let mut https = None;
    for part in trimmed.split(';') {
        let part = part.trim();
        if let Some((scheme, endpoint)) = part.split_once('=') {
            match scheme.trim().to_ascii_lowercase().as_str() {
                "https" => https = Some(endpoint.trim().to_string()),
                "http" => http = Some(endpoint.trim().to_string()),
                _ => {}
            }
        }
    }
    https
        .or(http)
        .as_deref()
        .and_then(normalize_proxy_url)
}

fn normalize_proxy_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let with_scheme = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("http://{trimmed}")
    };
    // Reject obviously unsafe / nonsensical values without echoing secrets.
    let lower = with_scheme.to_ascii_lowercase();
    if !(lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("socks5://")
        || lower.starts_with("socks://"))
    {
        return None;
    }
    if with_scheme.len() > 256 || with_scheme.contains(['\n', '\r', ' ']) {
        return None;
    }
    Some(with_scheme)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_adds_http_scheme() {
        assert_eq!(
            normalize_proxy_url("127.0.0.1:7897").as_deref(),
            Some("http://127.0.0.1:7897")
        );
    }

    #[cfg(windows)]
    #[test]
    fn parse_windows_semicolon_list_prefers_https() {
        assert_eq!(
            parse_windows_proxy_server("http=127.0.0.1:7890;https=127.0.0.1:7897").as_deref(),
            Some("http://127.0.0.1:7897")
        );
    }
}
