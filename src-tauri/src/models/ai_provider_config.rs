use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AiProviderConfig {
    pub id: String,
    pub display_name: String,
    pub base_url: String,
    pub model: String,
    pub enabled: bool,
    /// Trusted tool-calling capability (persisted). Default false.
    pub supports_tools: bool,
    /// Trusted speech-to-text capability (persisted). Default false.
    pub supports_transcription: bool,
    /// STT model id (e.g. whisper-1). Empty → app default at call time.
    pub transcription_model: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Frontend-facing provider config. Never includes API key material.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AiProviderConfigDto {
    pub id: String,
    pub display_name: String,
    pub base_url: String,
    pub model: String,
    pub enabled: bool,
    pub supports_tools: bool,
    pub supports_transcription: bool,
    pub transcription_model: String,
    pub created_at: String,
    pub updated_at: String,
    pub has_credential: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateAiProviderConfigInput {
    pub display_name: String,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub supports_tools: bool,
    #[serde(default)]
    pub supports_transcription: bool,
    #[serde(default)]
    pub transcription_model: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAiProviderConfigInput {
    pub id: String,
    pub display_name: String,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub supports_tools: bool,
    #[serde(default)]
    pub supports_transcription: bool,
    #[serde(default)]
    pub transcription_model: String,
}
