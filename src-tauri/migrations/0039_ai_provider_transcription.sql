-- Explicit provider speech-to-text capability.
-- Default 0 = unsupported. Never infer from model name.
-- transcription_model is the STT model id (e.g. whisper-1); empty uses app default.

ALTER TABLE ai_provider_configs
ADD COLUMN supports_transcription INTEGER NOT NULL DEFAULT 0;

ALTER TABLE ai_provider_configs
ADD COLUMN transcription_model TEXT NOT NULL DEFAULT '';
