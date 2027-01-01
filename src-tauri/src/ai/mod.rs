//! AI adapters and project-grounded ask orchestration.

/// Read-only Agent Runtime (Phase 7-E).
pub mod agent;
pub mod ai_service;
pub mod inline_completion;
pub mod local_whisper;
pub mod openai_compatible;
pub mod transcription;
/// Provider-neutral tool protocol (Phase 7-D).
pub mod tool;
