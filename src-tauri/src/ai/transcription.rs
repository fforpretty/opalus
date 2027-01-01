//! OpenAI-compatible audio transcription (`POST /v1/audio/transcriptions`).

use std::time::Duration;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::Deserialize;
use serde_json::Value;

use rusqlite::Connection;

use crate::commands::db_lock;
use crate::db::Db;
use crate::error::AppError;
use crate::services::ai_provider_config_service;
use crate::services::credential_store::{map_credential_error, CredentialPort};

const DEFAULT_TRANSCRIPTION_MODEL: &str = "whisper-1";
const MAX_AUDIO_BYTES: usize = 5 * 1024 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(90);
const MAX_RESPONSE_BODY_BYTES: usize = 1024 * 1024;

#[derive(Debug, Clone)]
pub struct TranscribeAudioInput {
    pub audio_base64: String,
    pub mime_type: String,
    pub language: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TranscribeAudioResult {
    pub text: String,
}

#[derive(Debug, Deserialize)]
struct TranscriptionResponse {
    text: Option<String>,
}

pub fn transcriptions_url(base_url: &str) -> String {
    let trimmed = base_url.trim_end_matches('/');
    format!("{trimmed}/v1/audio/transcriptions")
}

pub fn resolve_transcription_model(configured: &str) -> String {
    let trimmed = configured.trim();
    if trimmed.is_empty() {
        DEFAULT_TRANSCRIPTION_MODEL.to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn transcribe_audio(
    db: &Db,
    credentials: &impl CredentialPort,
    input: TranscribeAudioInput,
) -> Result<TranscribeAudioResult, AppError> {
    let (base_url, api_key, model) = {
        let connection = db_lock::lock_db(db)?;
        prepare_transcription(&connection, credentials)?
    };

    let audio_bytes = decode_audio_base64(&input.audio_base64)?;
    let mime = normalize_mime(&input.mime_type)?;
    let language = normalize_language(input.language.as_deref())?;

    let text = post_transcription(
        &base_url,
        &api_key,
        &model,
        &audio_bytes,
        mime,
        language.as_deref(),
    )?;
    Ok(TranscribeAudioResult { text })
}

fn prepare_transcription(
    connection: &Connection,
    credentials: &impl CredentialPort,
) -> Result<(String, String, String), AppError> {
    let provider = ai_provider_config_service::get_enabled_provider_config(connection)?
        .ok_or_else(|| AppError::Validation("no enabled AI provider".to_string()))?;
    if !provider.supports_transcription {
        return Err(AppError::TranscriptionUnsupported);
    }
    let api_key = match credentials.get(&provider.id) {
        Ok(Some(key)) if !key.trim().is_empty() => key,
        Ok(Some(_)) | Ok(None) => {
            return Err(AppError::Validation(
                "API key is not configured for the enabled provider".to_string(),
            ));
        }
        Err(error) => return Err(map_credential_error(error)),
    };
    let model = resolve_transcription_model(&provider.transcription_model);
    Ok((provider.base_url, api_key, model))
}

fn decode_audio_base64(raw: &str) -> Result<Vec<u8>, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("audio is required".to_string()));
    }
    // Allow data-URL prefix from some capture paths.
    let payload = trimmed
        .split_once(',')
        .map(|(_, data)| data)
        .unwrap_or(trimmed);
    let bytes = BASE64
        .decode(payload.trim())
        .map_err(|_| AppError::Validation("audio must be valid base64".to_string()))?;
    if bytes.is_empty() {
        return Err(AppError::Validation("audio is empty".to_string()));
    }
    if bytes.len() > MAX_AUDIO_BYTES {
        return Err(AppError::Validation(format!(
            "audio must be at most {} bytes",
            MAX_AUDIO_BYTES
        )));
    }
    Ok(bytes)
}

fn normalize_mime(raw: &str) -> Result<&'static str, AppError> {
    let base = raw
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    match base.as_str() {
        "audio/webm" => Ok("audio/webm"),
        "audio/wav" | "audio/wave" | "audio/x-wav" => Ok("audio/wav"),
        "audio/mpeg" | "audio/mp3" => Ok("audio/mpeg"),
        "audio/mp4" | "audio/m4a" | "audio/x-m4a" => Ok("audio/mp4"),
        "audio/ogg" => Ok("audio/ogg"),
        _ => Err(AppError::Validation(
            "unsupported audio mime type".to_string(),
        )),
    }
}

fn normalize_language(raw: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(value) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if value.len() > 16 {
        return Err(AppError::Validation(
            "language must be at most 16 characters".to_string(),
        ));
    }
    Ok(Some(value.to_ascii_lowercase()))
}

fn extension_for_mime(mime: &str) -> &'static str {
    match mime {
        "audio/wav" => "wav",
        "audio/mpeg" => "mp3",
        "audio/mp4" => "m4a",
        "audio/ogg" => "ogg",
        _ => "webm",
    }
}

fn post_transcription(
    base_url: &str,
    api_key: &str,
    model: &str,
    audio_bytes: &[u8],
    mime: &str,
    language: Option<&str>,
) -> Result<String, AppError> {
    let url = transcriptions_url(base_url);
    if url.contains('@') {
        return Err(AppError::Validation(
            "transcription URL must not include userinfo".to_string(),
        ));
    }

    let filename = format!("dictation.{}", extension_for_mime(mime));
    let part = reqwest::blocking::multipart::Part::bytes(audio_bytes.to_vec())
        .file_name(filename)
        .mime_str(mime)
        .map_err(|_| AppError::Internal("invalid audio mime for multipart".to_string()))?;

    let mut form = reqwest::blocking::multipart::Form::new()
        .text("model", model.to_string())
        .part("file", part);
    if let Some(lang) = language {
        form = form.text("language", lang.to_string());
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .no_proxy()
        .build()
        .map_err(|_| AppError::Internal("failed to build HTTP client".to_string()))?;

    let response = client
        .post(&url)
        .bearer_auth(api_key)
        .multipart(form)
        .send()
        .map_err(map_reqwest_error)?;

    let status = response.status();
    let bytes = response
        .bytes()
        .map_err(|_| AppError::AiHttp)?
        .to_vec();
    if bytes.len() > MAX_RESPONSE_BODY_BYTES {
        return Err(AppError::AiResponseTooLarge);
    }
    if !status.is_success() {
        return Err(AppError::AiHttp);
    }

    parse_transcription_body(&bytes)
}

fn parse_transcription_body(bytes: &[u8]) -> Result<String, AppError> {
    let parsed: TranscriptionResponse =
        serde_json::from_slice(bytes).map_err(|_| AppError::AiProtocol)?;
    let text = parsed
        .text
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    if let Some(text) = text {
        return Ok(text);
    }
    // Some gateways return plain text.
    if let Ok(as_str) = std::str::from_utf8(bytes) {
        let trimmed = as_str.trim();
        if !trimmed.is_empty() && !trimmed.starts_with('{') {
            return Ok(trimmed.to_string());
        }
        if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
            if let Some(text) = value.get("text").and_then(Value::as_str) {
                let cleaned = text.trim();
                if !cleaned.is_empty() {
                    return Ok(cleaned.to_string());
                }
            }
        }
    }
    Err(AppError::AiProtocol)
}

fn map_reqwest_error(error: reqwest::Error) -> AppError {
    if error.is_timeout() {
        AppError::AiTimeout
    } else {
        AppError::AiHttp
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transcriptions_url_appends_v1_path() {
        assert_eq!(
            transcriptions_url("https://api.example.com"),
            "https://api.example.com/v1/audio/transcriptions"
        );
        assert_eq!(
            transcriptions_url("https://api.example.com/"),
            "https://api.example.com/v1/audio/transcriptions"
        );
    }

    #[test]
    fn resolve_model_falls_back_to_whisper() {
        assert_eq!(resolve_transcription_model(""), "whisper-1");
        assert_eq!(resolve_transcription_model("  "), "whisper-1");
        assert_eq!(resolve_transcription_model("gpt-4o-mini-transcribe"), "gpt-4o-mini-transcribe");
    }

    #[test]
    fn parse_json_text_field() {
        let body = br#"{"text":"  hello world  "}"#;
        assert_eq!(parse_transcription_body(body).unwrap(), "hello world");
    }
}
