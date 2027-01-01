//! Story Simulation generation engine (Phase 1.3).
//!
//! Reuses enabled provider + keyring + `ChatCompletionsAdapter.complete_cancellable()`.
//! Never holds the SQLite mutex during HTTP. Independent of Agent Runtime.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use serde::{Deserialize, Serialize};

use crate::ai::openai_compatible::{
    ChatCompletionRequest, ChatCompletionsClient, ChatMessage,
};
use crate::commands::db_lock;
use crate::db::Db;
use crate::diagnostics::{self, DiagEvent, TARGET_AI};
use crate::error::AppError;
use crate::models::AiProviderConfig;
use crate::services::ai_provider_config_service;
use crate::services::credential_store::{map_credential_error, CredentialPort};
use crate::services::project_guard;
use crate::simulation::context::{
    self, validate_user_text, BuiltSimulationContext, SimulationContextLimits,
    SimulationContextUsage,
};
use crate::simulation::models::{
    SimulationGlobalMemoryMode, SimulationMessage, SimulationMessageStatus, SimulationMode,
    SimulationSession, SimulationSpeaker, UpdateSimulationSessionInput,
};
use crate::simulation::prompt;
use crate::simulation::{extraction, memory, repository, service};
use crate::time_util::utc_now_iso;

/// Slightly warmer than Ask's default 0.2 — roleplay needs more variation.
const SIMULATION_TEMPERATURE: f64 = 0.85;
const SIMULATION_MAX_TOKENS: u32 = 4096;

const INTERRUPTED_CONTENT: &str =
    "[Interrupted — the previous generation did not finish. Your message was kept.]";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulationSendTurnInput {
    pub session_id: String,
    pub user_text: String,
    /// Optional per-turn director notes (not user dialogue). Empty/omitted = none.
    #[serde(default)]
    pub turn_instructions: Option<String>,
    /// Optional request-level model override (does not change global provider config).
    #[serde(default)]
    pub model: Option<String>,
    /// Global Scene Memory default from client preferences (`auto` | `hybrid`).
    /// Used when session `memory_mode` is `inherit`. Defaults to hybrid.
    #[serde(default)]
    pub global_memory_mode: Option<SimulationGlobalMemoryMode>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SimulationSendTurnResult {
    pub user_message: SimulationMessage,
    pub assistant_message: SimulationMessage,
    /// Audit row for this turn's director notes, when provided.
    pub director_message: Option<SimulationMessage>,
    pub model: String,
    pub history_trimmed: bool,
    /// What this turn's provider prompt actually contained (not persisted).
    pub context_usage: SimulationContextUsage,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulationRegenerateTurnInput {
    pub session_id: String,
    /// Must be a complete assistant message in the latest response group.
    pub assistant_message_id: String,
    /// Optional request-level model override (does not change global provider config).
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub global_memory_mode: Option<SimulationGlobalMemoryMode>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SimulationRegenerateTurnResult {
    pub assistant_message: SimulationMessage,
    /// Previously active complete version (unchanged on failure/cancel).
    pub previous_active_message_id: String,
    pub model: String,
    pub history_trimmed: bool,
    pub context_usage: SimulationContextUsage,
    pub version_index: i64,
    pub version_count: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulationContinueTurnInput {
    pub session_id: String,
    pub assistant_message_id: String,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub global_memory_mode: Option<SimulationGlobalMemoryMode>,
}

pub type SimulationContinueTurnResult = SimulationRegenerateTurnResult;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulationEditResendInput {
    pub session_id: String,
    /// Identifies the latest assistant response group / turn to rewrite.
    pub assistant_message_id: String,
    pub user_text: String,
    #[serde(default)]
    pub turn_instructions: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub global_memory_mode: Option<SimulationGlobalMemoryMode>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SimulationEditResendResult {
    pub user_message: SimulationMessage,
    pub director_message: Option<SimulationMessage>,
    pub assistant_message: SimulationMessage,
    pub previous_active_message_id: String,
    pub model: String,
    pub history_trimmed: bool,
    pub context_usage: SimulationContextUsage,
    pub version_index: i64,
    pub version_count: i64,
}

const CONTINUE_USER_CUE: &str = "[Continue] Continue seamlessly from your previous reply. \
Do not repeat what was already written. Write only the next part of the scene.";

struct PreparedTurn {
    session: SimulationSession,
    provider: AiProviderConfig,
    model: String,
    user_text: String,
    /// Snapshot of session instructions at prepare time (this turn's version).
    session_instructions: String,
    turn_instructions: Option<String>,
    chat_messages: Vec<ChatMessage>,
    history_trimmed: bool,
    context_usage: SimulationContextUsage,
    assistant_participant_id: Option<String>,
}

fn active_turns() -> &'static Mutex<HashSet<String>> {
    static ACTIVE: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    ACTIVE.get_or_init(|| Mutex::new(HashSet::new()))
}

fn cancel_flags() -> &'static Mutex<HashMap<String, Arc<AtomicBool>>> {
    static FLAGS: OnceLock<Mutex<HashMap<String, Arc<AtomicBool>>>> = OnceLock::new();
    FLAGS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn lock_active_turns() -> Result<std::sync::MutexGuard<'static, HashSet<String>>, AppError> {
    active_turns()
        .lock()
        .map_err(|_| AppError::Internal("simulation turn lock poisoned".to_string()))
}

fn lock_cancel_flags(
) -> Result<std::sync::MutexGuard<'static, HashMap<String, Arc<AtomicBool>>>, AppError> {
    cancel_flags()
        .lock()
        .map_err(|_| AppError::Internal("simulation cancel lock poisoned".to_string()))
}

struct TurnGuard {
    session_id: String,
    cancel: Arc<AtomicBool>,
}

impl TurnGuard {
    /// Register an active turn. Caller must hold `active_turns` and ensure the session
    /// is not already active; recovery (if any) must have completed under the same lock.
    fn register_locked(
        active: &mut HashSet<String>,
        session_id: &str,
    ) -> Result<Self, AppError> {
        if !active.insert(session_id.to_string()) {
            return Err(AppError::Validation(
                "a simulation turn is already in progress for this session".to_string(),
            ));
        }
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut flags = lock_cancel_flags()?;
            flags.insert(session_id.to_string(), Arc::clone(&cancel));
        }
        Ok(Self {
            session_id: session_id.to_string(),
            cancel,
        })
    }

    fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }
}

impl Drop for TurnGuard {
    fn drop(&mut self) {
        if let Ok(mut active) = active_turns().lock() {
            active.remove(&self.session_id);
        }
        if let Ok(mut flags) = cancel_flags().lock() {
            flags.remove(&self.session_id);
        }
    }
}

/// Cancel an in-flight turn: sets the cooperative cancel flag so the provider
/// call aborts its HTTP request and finalize stores `[Cancelled]`.
///
/// Returns `true` only when a cancel signal was delivered to a still-active turn.
/// If the turn already finished (Guard released), returns `false`.
pub fn cancel_turn(session_id: &str) -> Result<bool, AppError> {
    {
        let active = lock_active_turns()?;
        if !active.contains(session_id) {
            return Ok(false);
        }
        let flags = lock_cancel_flags()?;
        let Some(flag) = flags.get(session_id) else {
            return Ok(false);
        };
        flag.store(true, Ordering::SeqCst);
    }
    // Re-check without holding DB: if finalize+Drop already finished, treat as too late.
    // Avoids lock-order inversion (never hold active_turns while waiting on SQLite).
    let active = lock_active_turns()?;
    Ok(active.contains(session_id))
}

/// Convert leftover `pending` assistant rows to `error` when the session has no
/// in-process active turn. Safe for list/reopen; skips running generations.
///
/// Lock order: `active_turns` → SQLite (never the reverse).
pub fn recover_interrupted_messages(db: &Db, session_id: &str) -> Result<usize, AppError> {
    let session_id = session_id.trim();
    if session_id.is_empty() {
        return Err(AppError::Validation("session_id is required".to_string()));
    }

    let active = lock_active_turns()?;
    if active.contains(session_id) {
        return Ok(0);
    }
    // Hold active_turns for the whole recovery so send_turn cannot register mid-update.
    let connection = db_lock::lock_db(db)?;
    recover_pending_rows(&connection, session_id)
}

/// DB-only recovery. Caller must hold `active_turns` and guarantee the session is idle
/// (or is exclusively preparing a new turn before registration).
fn recover_pending_rows(
    connection: &rusqlite::Connection,
    session_id: &str,
) -> Result<usize, AppError> {
    let _session = service::get_session(connection, session_id)?;
    let messages = repository::list_messages_by_session(connection, session_id)?;
    let mut fixed = 0usize;
    let now = utc_now_iso();
    for message in messages {
        if message.status != SimulationMessageStatus::Pending {
            continue;
        }
        if message.speaker != SimulationSpeaker::Assistant {
            continue;
        }
        // Atomic pending → error so a concurrent finalize cannot be overwritten afterward
        // without also losing the race on the same predicate.
        let content = if message.content.trim().is_empty() {
            INTERRUPTED_CONTENT
        } else {
            message.content.as_str()
        };
        let changed = repository::finalize_pending_message(
            connection,
            &message.id,
            session_id,
            content,
            SimulationMessageStatus::Error,
            &now,
        )?;
        if changed {
            fixed += 1;
        }
    }
    if fixed > 0 {
        repository::touch_session_updated_at(connection, session_id, &now)?;
    }
    Ok(fixed)
}

/// Acquire a turn exclusively: recover leftovers then register under one `active_turns` hold.
fn acquire_turn_with_recovery(db: &Db, session_id: &str) -> Result<TurnGuard, AppError> {
    let mut active = lock_active_turns()?;
    if active.contains(session_id) {
        return Err(AppError::Validation(
            "a simulation turn is already in progress for this session".to_string(),
        ));
    }
    {
        let connection = db_lock::lock_db(db)?;
        recover_pending_rows(&connection, session_id)?;
    }
    TurnGuard::register_locked(&mut active, session_id)
}

/// Snapshot context budgets from the current DB session (Scene story_length; RP = default).
fn resolve_context_limits(db: &Db, session_id: &str) -> Result<SimulationContextLimits, AppError> {
    let connection = db_lock::lock_db(db)?;
    let session = repository::get_session_by_id(&connection, session_id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation session not found: {session_id}"))
    })?;
    Ok(context::limits_for_session(&session))
}

pub fn send_turn(
    db: &Db,
    credentials: &impl CredentialPort,
    chat: &impl ChatCompletionsClient,
    input: SimulationSendTurnInput,
) -> Result<SimulationSendTurnResult, AppError> {
    let session_id = input.session_id.trim();
    let limits = if session_id.is_empty() {
        SimulationContextLimits::default()
    } else {
        resolve_context_limits(db, session_id)?
    };
    send_turn_with_limits(db, credentials, chat, input, limits)
}

pub fn send_turn_with_limits(
    db: &Db,
    credentials: &impl CredentialPort,
    chat: &impl ChatCompletionsClient,
    input: SimulationSendTurnInput,
    limits: SimulationContextLimits,
) -> Result<SimulationSendTurnResult, AppError> {
    diagnostics::emit_info(TARGET_AI, DiagEvent::AiRequestStarted);
    let result = (|| {
        let session_id = input.session_id.trim().to_string();
        if session_id.is_empty() {
            return Err(AppError::Validation(
                "session_id is required".to_string(),
            ));
        }

        let _guard = acquire_turn_with_recovery(db, &session_id)?;

        let prepared = {
            let connection = db_lock::lock_db(db)?;
            prepare_turn(&connection, &input, &limits)?
        };

        let (director_message, user_message, pending_assistant) = {
            let connection = db_lock::lock_db(db)?;
            persist_turn_start(
                &connection,
                &prepared.session.id,
                &prepared.user_text,
                prepared.turn_instructions.as_deref(),
                prepared.assistant_participant_id.clone(),
            )?
        };

        let completion = call_provider(credentials, chat, &prepared, &_guard.cancel);

        // Re-read cancel immediately before terminal write to shrink cancel/finalize races.
        let cancelled = _guard.is_cancelled()
            || matches!(&completion, Err(AppError::AiCancelled));
        let assistant_message = {
            let connection = db_lock::lock_db(db)?;
            finalize_assistant(
                &connection,
                &pending_assistant,
                completion,
                cancelled,
                false,
            )?
        };

        // Remember the model used on the session (metadata only; no API key).
        // Preserve session_instructions / scene_brief as prepared (this turn's snapshot).
        {
            let connection = db_lock::lock_db(db)?;
            let _ = service::update_session(
                &connection,
                UpdateSimulationSessionInput {
                    id: prepared.session.id.clone(),
                    title: prepared.session.title.clone(),
                    scene_brief: Some(prepared.session.scene_brief.clone()),
                    session_instructions: Some(prepared.session_instructions.clone()),
                    scene_config: Some(prepared.session.scene_config.clone()),
                    memory_mode: None,
                    story_length: None,                    provider_model: Some(prepared.model.clone()),
                },
            );
        }

        schedule_memory_extract_if_needed(
            db,
            credentials,
            &prepared.session,
            input.global_memory_mode,
            &assistant_message,
            &prepared.provider,
            &prepared.model,
        );

        Ok(SimulationSendTurnResult {
            user_message,
            assistant_message,
            director_message,
            model: prepared.model,
            history_trimmed: prepared.history_trimmed,
            context_usage: prepared.context_usage,
        })
    })();

    match &result {
        Ok(_) => diagnostics::emit_info(TARGET_AI, DiagEvent::AiRequestSucceeded),
        Err(error) => {
            diagnostics::emit_error_code(TARGET_AI, DiagEvent::AiRequestFailed, error);
        }
    }
    result
}

/// Regenerate the latest complete assistant reply as a new version (does not delete old versions).
pub fn regenerate_turn(
    db: &Db,
    credentials: &impl CredentialPort,
    chat: &impl ChatCompletionsClient,
    input: SimulationRegenerateTurnInput,
) -> Result<SimulationRegenerateTurnResult, AppError> {
    let session_id = input.session_id.trim();
    let limits = if session_id.is_empty() {
        SimulationContextLimits::default()
    } else {
        resolve_context_limits(db, session_id)?
    };
    regenerate_turn_with_limits(db, credentials, chat, input, limits)
}

pub fn regenerate_turn_with_limits(
    db: &Db,
    credentials: &impl CredentialPort,
    chat: &impl ChatCompletionsClient,
    input: SimulationRegenerateTurnInput,
    limits: SimulationContextLimits,
) -> Result<SimulationRegenerateTurnResult, AppError> {
    diagnostics::emit_info(TARGET_AI, DiagEvent::AiRequestStarted);
    let result = (|| {
        let session_id = input.session_id.trim().to_string();
        if session_id.is_empty() {
            return Err(AppError::Validation(
                "session_id is required".to_string(),
            ));
        }
        let target_id = input.assistant_message_id.trim().to_string();
        if target_id.is_empty() {
            return Err(AppError::Validation(
                "assistant_message_id is required".to_string(),
            ));
        }

        let _guard = acquire_turn_with_recovery(db, &session_id)?;

        let prepared = {
            let connection = db_lock::lock_db(db)?;
            prepare_regenerate(&connection, &session_id, &target_id, &input, &limits)?
        };

        let pending_assistant = {
            let connection = db_lock::lock_db(db)?;
            persist_regenerate_start(
                &connection,
                &prepared.session.id,
                &prepared.response_group_id,
                &prepared.user_message_id,
                prepared.assistant_participant_id.clone(),
            )?
        };

        let completion =
            call_provider(credentials, chat, &prepared.turn, &_guard.cancel);
        let cancelled = _guard.is_cancelled()
            || matches!(&completion, Err(AppError::AiCancelled));
        let assistant_message = {
            let connection = db_lock::lock_db(db)?;
            // Activate only on successful completion; failure/cancel keep prior active version.
            finalize_assistant(
                &connection,
                &pending_assistant,
                completion,
                cancelled,
                true,
            )?
        };

        {
            let connection = db_lock::lock_db(db)?;
            let _ = service::update_session(
                &connection,
                UpdateSimulationSessionInput {
                    id: prepared.session.id.clone(),
                    title: prepared.session.title.clone(),
                    scene_brief: Some(prepared.session.scene_brief.clone()),
                    session_instructions: Some(prepared.session_instructions.clone()),
                    scene_config: Some(prepared.session.scene_config.clone()),
                    memory_mode: None,
                    story_length: None,                provider_model: Some(prepared.model.clone()),
                },
            );
        }

        let version_count = {
            let connection = db_lock::lock_db(db)?;
            repository::list_messages_by_response_group(
                &connection,
                &prepared.session.id,
                &prepared.response_group_id,
            )?
            .into_iter()
            .filter(|m| {
                m.speaker == SimulationSpeaker::Assistant
                    && m.status == SimulationMessageStatus::Complete
            })
            .count() as i64
        };

        schedule_memory_extract_if_needed(
            db,
            credentials,
            &prepared.session,
            input.global_memory_mode,
            &assistant_message,
            &prepared.turn.provider,
            &prepared.model,
        );

        Ok(SimulationRegenerateTurnResult {
            previous_active_message_id: prepared.previous_active_message_id,
            version_index: assistant_message.version_index,
            version_count,
            assistant_message,
            model: prepared.model,
            history_trimmed: prepared.turn.history_trimmed,
            context_usage: prepared.turn.context_usage,
        })
    })();

    match &result {
        Ok(_) => diagnostics::emit_info(TARGET_AI, DiagEvent::AiRequestSucceeded),
        Err(error) => {
            diagnostics::emit_error_code(TARGET_AI, DiagEvent::AiRequestFailed, error);
        }
    }
    result
}

/// Continue from the active assistant version; stores a full readable new version.
pub fn continue_turn(
    db: &Db,
    credentials: &impl CredentialPort,
    chat: &impl ChatCompletionsClient,
    input: SimulationContinueTurnInput,
) -> Result<SimulationContinueTurnResult, AppError> {
    let session_id = input.session_id.trim();
    let limits = if session_id.is_empty() {
        SimulationContextLimits::default()
    } else {
        resolve_context_limits(db, session_id)?
    };
    continue_turn_with_limits(db, credentials, chat, input, limits)
}

pub fn continue_turn_with_limits(
    db: &Db,
    credentials: &impl CredentialPort,
    chat: &impl ChatCompletionsClient,
    input: SimulationContinueTurnInput,
    limits: SimulationContextLimits,
) -> Result<SimulationContinueTurnResult, AppError> {
    diagnostics::emit_info(TARGET_AI, DiagEvent::AiRequestStarted);
    let result = (|| {
        let session_id = input.session_id.trim().to_string();
        if session_id.is_empty() {
            return Err(AppError::Validation(
                "session_id is required".to_string(),
            ));
        }
        let target_id = input.assistant_message_id.trim().to_string();
        if target_id.is_empty() {
            return Err(AppError::Validation(
                "assistant_message_id is required".to_string(),
            ));
        }

        let _guard = acquire_turn_with_recovery(db, &session_id)?;
        let prepared = {
            let connection = db_lock::lock_db(db)?;
            prepare_continue(&connection, &session_id, &target_id, &input, &limits)?
        };
        let pending_assistant = {
            let connection = db_lock::lock_db(db)?;
            persist_regenerate_start(
                &connection,
                &prepared.session.id,
                &prepared.response_group_id,
                &prepared.user_message_id,
                prepared.assistant_participant_id.clone(),
            )?
        };
        let completion =
            call_provider(credentials, chat, &prepared.turn, &_guard.cancel);
        let cancelled = _guard.is_cancelled()
            || matches!(&completion, Err(AppError::AiCancelled));
        let prior_content = prepared.prior_assistant_content;
        let merged_completion = match completion {
            Ok(text) => Ok(merge_continued_content(&prior_content, &text)),
            Err(error) => Err(error),
        };
        let assistant_message = {
            let connection = db_lock::lock_db(db)?;
            finalize_assistant(
                &connection,
                &pending_assistant,
                merged_completion,
                cancelled,
                true,
            )?
        };

        {
            let connection = db_lock::lock_db(db)?;
            let _ = service::update_session(
                &connection,
                UpdateSimulationSessionInput {
                    id: prepared.session.id.clone(),
                    title: prepared.session.title.clone(),
                    scene_brief: Some(prepared.session.scene_brief.clone()),
                    session_instructions: Some(prepared.session_instructions.clone()),
                    scene_config: Some(prepared.session.scene_config.clone()),
                    memory_mode: None,
                    story_length: None,                provider_model: Some(prepared.model.clone()),
                },
            );
        }

        let version_count = count_complete_assistant_versions(
            db,
            &prepared.session.id,
            &prepared.response_group_id,
        )?;

        schedule_memory_extract_if_needed(
            db,
            credentials,
            &prepared.session,
            input.global_memory_mode,
            &assistant_message,
            &prepared.turn.provider,
            &prepared.model,
        );

        Ok(SimulationContinueTurnResult {
            previous_active_message_id: prepared.previous_active_message_id,
            version_index: assistant_message.version_index,
            version_count,
            assistant_message,
            model: prepared.model,
            history_trimmed: prepared.turn.history_trimmed,
            context_usage: prepared.turn.context_usage,
        })
    })();

    match &result {
        Ok(_) => diagnostics::emit_info(TARGET_AI, DiagEvent::AiRequestSucceeded),
        Err(error) => {
            diagnostics::emit_error_code(TARGET_AI, DiagEvent::AiRequestFailed, error);
        }
    }
    result
}

/// Edit latest author input + turn instructions and regenerate a new assistant version.
pub fn edit_resend_turn(
    db: &Db,
    credentials: &impl CredentialPort,
    chat: &impl ChatCompletionsClient,
    input: SimulationEditResendInput,
) -> Result<SimulationEditResendResult, AppError> {
    let session_id = input.session_id.trim();
    let limits = if session_id.is_empty() {
        SimulationContextLimits::default()
    } else {
        resolve_context_limits(db, session_id)?
    };
    edit_resend_turn_with_limits(db, credentials, chat, input, limits)
}

pub fn edit_resend_turn_with_limits(
    db: &Db,
    credentials: &impl CredentialPort,
    chat: &impl ChatCompletionsClient,
    input: SimulationEditResendInput,
    limits: SimulationContextLimits,
) -> Result<SimulationEditResendResult, AppError> {
    diagnostics::emit_info(TARGET_AI, DiagEvent::AiRequestStarted);
    let result = (|| {
        let session_id = input.session_id.trim().to_string();
        if session_id.is_empty() {
            return Err(AppError::Validation(
                "session_id is required".to_string(),
            ));
        }
        let target_id = input.assistant_message_id.trim().to_string();
        if target_id.is_empty() {
            return Err(AppError::Validation(
                "assistant_message_id is required".to_string(),
            ));
        }

        let _guard = acquire_turn_with_recovery(db, &session_id)?;
        let prepared = {
            let connection = db_lock::lock_db(db)?;
            prepare_edit_resend(&connection, &session_id, &target_id, &input, &limits)?
        };
        let persisted = {
            let connection = db_lock::lock_db(db)?;
            persist_edit_resend_start(
                &connection,
                &prepared.session.id,
                &prepared.assistant_response_group_id,
                &prepared.user_response_group_id,
                prepared.director_response_group_id.as_deref(),
                &prepared.user_text,
                prepared.turn_instructions.as_deref(),
                prepared.assistant_participant_id.clone(),
            )?
        };
        let completion =
            call_provider(credentials, chat, &prepared.turn, &_guard.cancel);
        let cancelled = _guard.is_cancelled()
            || matches!(&completion, Err(AppError::AiCancelled));
        let assistant_message = {
            let connection = db_lock::lock_db(db)?;
            // Activate assistant + edited inputs in one step so a partial success
            // cannot leave the active assistant pointing at an inactive user revision.
            let assistant = finalize_assistant(
                &connection,
                &persisted.pending_assistant,
                completion,
                cancelled,
                false,
            )?;
            if assistant.status == SimulationMessageStatus::Complete {
                activate_edit_resend_success(
                    &connection,
                    &prepared.session.id,
                    &assistant,
                    &persisted.user_message,
                    persisted.director_message.as_ref(),
                    prepared.director_response_group_id.as_deref(),
                )?;
                repository::get_message_by_id(&connection, &assistant.id)?
                    .unwrap_or(assistant)
            } else {
                assistant
            }
        };

        {
            let connection = db_lock::lock_db(db)?;
            let _ = service::update_session(
                &connection,
                UpdateSimulationSessionInput {
                    id: prepared.session.id.clone(),
                    title: prepared.session.title.clone(),
                    scene_brief: Some(prepared.session.scene_brief.clone()),
                    session_instructions: Some(prepared.session_instructions.clone()),
                    scene_config: Some(prepared.session.scene_config.clone()),
                    memory_mode: None,
                    story_length: None,                provider_model: Some(prepared.model.clone()),
                },
            );
        }

        let version_count = count_complete_assistant_versions(
            db,
            &prepared.session.id,
            &prepared.assistant_response_group_id,
        )?;

        schedule_memory_extract_if_needed(
            db,
            credentials,
            &prepared.session,
            input.global_memory_mode,
            &assistant_message,
            &prepared.turn.provider,
            &prepared.model,
        );

        Ok(SimulationEditResendResult {
            user_message: {
                let connection = db_lock::lock_db(db)?;
                repository::get_message_by_id(&connection, &persisted.user_message.id)?
                    .unwrap_or(persisted.user_message)
            },
            director_message: {
                let connection = db_lock::lock_db(db)?;
                match persisted.director_message.as_ref() {
                    Some(d) => repository::get_message_by_id(&connection, &d.id)?,
                    None => None,
                }
            },
            previous_active_message_id: prepared.previous_active_message_id,
            version_index: assistant_message.version_index,
            version_count,
            assistant_message,
            model: prepared.model,
            history_trimmed: prepared.turn.history_trimmed,
            context_usage: prepared.turn.context_usage,
        })
    })();

    match &result {
        Ok(_) => diagnostics::emit_info(TARGET_AI, DiagEvent::AiRequestSucceeded),
        Err(error) => {
            diagnostics::emit_error_code(TARGET_AI, DiagEvent::AiRequestFailed, error);
        }
    }
    result
}

/// Scene replies never attach a participant. Roleplay attaches the sole NPC cast member.
fn assistant_participant_id_for_cast(
    mode: crate::simulation::models::SimulationMode,
    participants: &[crate::simulation::models::SimulationParticipant],
) -> Option<String> {
    if mode == crate::simulation::models::SimulationMode::Scene {
        return None;
    }
    let npcs = crate::simulation::prompt::npc_participants(participants);
    if npcs.len() == 1 {
        npcs.first().map(|p| p.id.clone())
    } else {
        None
    }
}

fn count_complete_assistant_versions(
    db: &Db,
    session_id: &str,
    response_group_id: &str,
) -> Result<i64, AppError> {
    let connection = db_lock::lock_db(db)?;
    Ok(repository::list_messages_by_response_group(
        &connection,
        session_id,
        response_group_id,
    )?
    .into_iter()
    .filter(|m| {
        m.speaker == SimulationSpeaker::Assistant
            && m.status == SimulationMessageStatus::Complete
    })
    .count() as i64)
}

struct PreparedRegenerate {
    session: SimulationSession,
    turn: PreparedTurn,
    response_group_id: String,
    user_message_id: String,
    previous_active_message_id: String,
    session_instructions: String,
    model: String,
    assistant_participant_id: Option<String>,
}

fn prepare_regenerate(
    connection: &rusqlite::Connection,
    session_id: &str,
    target_assistant_id: &str,
    input: &SimulationRegenerateTurnInput,
    limits: &SimulationContextLimits,
) -> Result<PreparedRegenerate, AppError> {
    let resolved = resolve_latest_assistant_turn(
        connection,
        session_id,
        target_assistant_id,
        "REGENERATE_TARGET",
    )?;
    let session = resolved.session;
    let active = resolved.active_assistant;
    let user_message = resolved.user_message;
    let turn_instructions = resolved.turn_instructions;
    let existing = resolved.all_messages;

    let user_text = validate_user_text(&user_message.content, limits)?;
    // Limitation: session instructions + cast snapshots are taken at regenerate time
    // (original turn snapshots are not persisted).
    let session_instructions = session.session_instructions.clone();
    let participants = repository::list_participants_by_session(connection, &session.id)?;
    prompt::validate_cast_for_mode(session.mode, &participants)?;

    // Use the earliest user revision seq so inactive Edit & Resend rows for this
    // turn are not treated as prior history (they are also filtered as inactive).
    let history_before: Vec<SimulationMessage> = existing
        .into_iter()
        .filter(|m| m.seq < resolved.anchor_user.seq)
        .collect();

    let provider = ai_provider_config_service::get_enabled_provider_config(connection)?
        .ok_or_else(|| AppError::Validation("no AI provider is enabled".to_string()))?;
    let model = resolve_model(
        input.model.as_deref(),
        session.provider_model.as_deref(),
        &provider.model,
    )?;

    let global_memory_mode = input
        .global_memory_mode
        .unwrap_or(SimulationGlobalMemoryMode::DEFAULT);
    let scene_memories = memory::load_injectable_memories(
        connection,
        session.mode,
        &session.id,
        session.memory_mode,
        global_memory_mode,
    )?;

    let BuiltSimulationContext {
        messages: chat_messages,
        history_trimmed,
        usage: context_usage,
    } = context::build_chat_messages(
        session.mode,
        &session.scene_brief,
        &session.scene_config,
        &session_instructions,
        turn_instructions.as_deref(),
        &participants,
        &history_before,
        &scene_memories,
        &user_text,
        limits,
    )?;

    let assistant_participant_id =
        assistant_participant_id_for_cast(session.mode, &participants);

    let turn = PreparedTurn {
        session: session.clone(),
        provider,
        model: model.clone(),
        user_text,
        session_instructions: session_instructions.clone(),
        turn_instructions,
        chat_messages,
        history_trimmed,
        context_usage,
        assistant_participant_id: assistant_participant_id.clone(),
    };

    Ok(PreparedRegenerate {
        previous_active_message_id: active.id.clone(),
        response_group_id: active.response_group_id.clone(),
        user_message_id: user_message.id,
        session_instructions,
        model,
        assistant_participant_id,
        session,
        turn,
    })
}

/// Ensure no newer complete user/director/other-group assistant exists after this group.
fn assert_latest_response_group(
    connection: &rusqlite::Connection,
    session_id: &str,
    response_group_id: &str,
    error_code: &str,
) -> Result<(), AppError> {
    let messages = repository::list_messages_by_session(connection, session_id)?;
    let max_group_seq = messages
        .iter()
        .filter(|m| m.response_group_id == response_group_id)
        .map(|m| m.seq)
        .max()
        .ok_or_else(|| {
            AppError::Validation(format!("{error_code}: empty response group"))
        })?;

    for message in messages.iter().filter(|m| m.seq > max_group_seq) {
        let blocks = match (message.speaker, message.status) {
            // Inactive input revisions (failed Edit & Resend) must not block the latest turn.
            (SimulationSpeaker::User, SimulationMessageStatus::Complete)
                if message.is_active_version =>
            {
                true
            }
            (SimulationSpeaker::Director, SimulationMessageStatus::Complete)
                if message.is_active_version =>
            {
                true
            }
            (SimulationSpeaker::Assistant, SimulationMessageStatus::Complete)
                if message.response_group_id != response_group_id && message.is_active_version =>
            {
                true
            }
            _ => false,
        };
        if blocks {
            return Err(AppError::Validation(format!(
                "{error_code}: only the latest assistant reply can be modified"
            )));
        }
    }
    Ok(())
}

fn merge_continued_content(prior: &str, continuation: &str) -> String {
    let prior = prior.trim_end();
    let continuation = continuation.trim();
    if continuation.is_empty() {
        return prior.to_string();
    }
    if prior.is_empty() {
        return continuation.to_string();
    }
    // Prefer a full readable reply: keep prior text unless the model already repeated it.
    if continuation.starts_with(prior) {
        continuation.to_string()
    } else {
        format!("{prior}\n\n{continuation}")
    }
}

struct PreparedContinue {
    session: SimulationSession,
    turn: PreparedTurn,
    response_group_id: String,
    user_message_id: String,
    previous_active_message_id: String,
    prior_assistant_content: String,
    session_instructions: String,
    model: String,
    assistant_participant_id: Option<String>,
}

fn prepare_continue(
    connection: &rusqlite::Connection,
    session_id: &str,
    target_assistant_id: &str,
    input: &SimulationContinueTurnInput,
    limits: &SimulationContextLimits,
) -> Result<PreparedContinue, AppError> {
    let resolved = resolve_latest_assistant_turn(
        connection,
        session_id,
        target_assistant_id,
        "CONTINUE_TARGET",
    )?;
    let session = resolved.session;
    let active = resolved.active_assistant;
    let user_message = resolved.user_message;
    let turn_instructions = resolved.turn_instructions;
    let existing = resolved.all_messages;
    let anchor_seq = resolved.anchor_user.seq;

    // Continue appends generated text — same hard stop as a new turn.
    service::require_story_length_room(connection, &session)?;

    let session_instructions = session.session_instructions.clone();
    let participants = repository::list_participants_by_session(connection, &session.id)?;
    prompt::validate_cast_for_mode(session.mode, &participants)?;

    // Prior history stops before this turn's original user so inactive Edit &
    // Resend revisions / sibling assistants are not pulled in twice.
    let mut history: Vec<SimulationMessage> = existing
        .into_iter()
        .filter(|m| m.seq < anchor_seq)
        .collect();
    history.push(user_message.clone());
    history.push(active.clone());

    let provider = ai_provider_config_service::get_enabled_provider_config(connection)?
        .ok_or_else(|| AppError::Validation("no AI provider is enabled".to_string()))?;
    let model = resolve_model(
        input.model.as_deref(),
        session.provider_model.as_deref(),
        &provider.model,
    )?;

    let global_memory_mode = input
        .global_memory_mode
        .unwrap_or(SimulationGlobalMemoryMode::DEFAULT);
    let scene_memories = memory::load_injectable_memories(
        connection,
        session.mode,
        &session.id,
        session.memory_mode,
        global_memory_mode,
    )?;

    let BuiltSimulationContext {
        messages: chat_messages,
        history_trimmed,
        usage: context_usage,
    } = context::build_chat_messages(
        session.mode,
        &session.scene_brief,
        &session.scene_config,
        &session_instructions,
        turn_instructions.as_deref(),
        &participants,
        &history,
        &scene_memories,
        CONTINUE_USER_CUE,
        limits,
    )?;

    let assistant_participant_id =
        assistant_participant_id_for_cast(session.mode, &participants);

    let turn = PreparedTurn {
        session: session.clone(),
        provider,
        model: model.clone(),
        user_text: CONTINUE_USER_CUE.to_string(),
        session_instructions: session_instructions.clone(),
        turn_instructions,
        chat_messages,
        history_trimmed,
        context_usage,
        assistant_participant_id: assistant_participant_id.clone(),
    };

    Ok(PreparedContinue {
        previous_active_message_id: active.id.clone(),
        prior_assistant_content: active.content.clone(),
        response_group_id: active.response_group_id.clone(),
        user_message_id: user_message.id,
        session_instructions,
        model,
        assistant_participant_id,
        session,
        turn,
    })
}

struct PreparedEditResend {
    session: SimulationSession,
    turn: PreparedTurn,
    assistant_response_group_id: String,
    user_response_group_id: String,
    director_response_group_id: Option<String>,
    previous_active_message_id: String,
    user_text: String,
    turn_instructions: Option<String>,
    session_instructions: String,
    model: String,
    assistant_participant_id: Option<String>,
}

struct PersistedEditResend {
    user_message: SimulationMessage,
    director_message: Option<SimulationMessage>,
    pending_assistant: SimulationMessage,
}

struct ResolvedLatestTurn {
    session: SimulationSession,
    active_assistant: SimulationMessage,
    user_message: SimulationMessage,
    turn_instructions: Option<String>,
    all_messages: Vec<SimulationMessage>,
    /// Earliest user message in the input group (original turn anchor).
    anchor_user: SimulationMessage,
    original_director: Option<SimulationMessage>,
}

fn resolve_latest_assistant_turn(
    connection: &rusqlite::Connection,
    session_id: &str,
    target_assistant_id: &str,
    error_code: &str,
) -> Result<ResolvedLatestTurn, AppError> {
    let session = service::get_session(connection, session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    service::require_active_session(&session)?;
    prompt::require_supported_mode(session.mode)?;

    let target = repository::get_message_by_id(connection, target_assistant_id)?.ok_or_else(|| {
        AppError::NotFound(format!(
            "simulation message not found: {target_assistant_id}"
        ))
    })?;
    if target.session_id != session.id {
        return Err(AppError::Validation(
            "assistant message does not belong to this simulation session".to_string(),
        ));
    }
    if target.speaker != SimulationSpeaker::Assistant {
        return Err(AppError::Validation(format!(
            "{error_code}: only assistant messages are valid targets"
        )));
    }
    if target.status != SimulationMessageStatus::Complete {
        return Err(AppError::Validation(format!(
            "{error_code}: only complete assistant messages are valid targets"
        )));
    }

    let group_id = target.response_group_id.clone();
    let group_messages =
        repository::list_messages_by_response_group(connection, &session.id, &group_id)?;
    let active = group_messages
        .iter()
        .find(|m| {
            m.speaker == SimulationSpeaker::Assistant
                && m.is_active_version
                && m.status == SimulationMessageStatus::Complete
        })
        .cloned()
        .ok_or_else(|| {
            AppError::Validation(format!(
                "{error_code}: response group has no active complete version"
            ))
        })?;
    assert_latest_response_group(connection, &session.id, &group_id, error_code)?;

    let all_messages = repository::list_messages_by_session(connection, &session.id)?;
    if all_messages
        .iter()
        .any(|m| m.status == SimulationMessageStatus::Pending)
    {
        return Err(AppError::Validation(
            "session has an unfinished pending message; reopen the session to recover".to_string(),
        ));
    }

    let parent_id = active.parent_message_id.as_deref().ok_or_else(|| {
        AppError::Validation(format!(
            "{error_code}: assistant version is missing parent user message"
        ))
    })?;
    let parent_user = repository::get_message_by_id(connection, parent_id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {parent_id}"))
    })?;
    if parent_user.session_id != session.id
        || parent_user.speaker != SimulationSpeaker::User
        || parent_user.status != SimulationMessageStatus::Complete
    {
        return Err(AppError::Validation(format!(
            "{error_code}: parent user message is invalid"
        )));
    }

    let user_group = repository::list_messages_by_response_group(
        connection,
        &session.id,
        &parent_user.response_group_id,
    )?;
    let anchor_user = user_group
        .iter()
        .filter(|m| m.speaker == SimulationSpeaker::User)
        .min_by_key(|m| (m.version_index, m.seq))
        .cloned()
        .unwrap_or_else(|| parent_user.clone());
    // Phase 1.7: the selected assistant version's parent is the input revision
    // that generated it — not whichever user happens to be marked active.
    let user_message = parent_user;

    let original_director = match anchor_user.parent_message_id.as_deref() {
        Some(director_id) => {
            let director = repository::get_message_by_id(connection, director_id)?;
            director.filter(|d| {
                d.session_id == session.id
                    && d.speaker == SimulationSpeaker::Director
                    && d.status == SimulationMessageStatus::Complete
            })
        }
        None => None,
    };

    // Director notes belong to the linked user revision (may be inactive until switch).
    let turn_instructions = match user_message.parent_message_id.as_deref() {
        Some(director_id) => {
            let director = repository::get_message_by_id(connection, director_id)?;
            match director {
                Some(d)
                    if d.session_id == session.id
                        && d.speaker == SimulationSpeaker::Director
                        && d.status == SimulationMessageStatus::Complete =>
                {
                    service::normalize_turn_instructions(Some(d.content))?
                }
                _ => None,
            }
        }
        None => None,
    };

    Ok(ResolvedLatestTurn {
        session,
        active_assistant: active,
        user_message,
        turn_instructions,
        all_messages,
        anchor_user,
        original_director,
    })
}

fn prepare_edit_resend(
    connection: &rusqlite::Connection,
    session_id: &str,
    target_assistant_id: &str,
    input: &SimulationEditResendInput,
    limits: &SimulationContextLimits,
) -> Result<PreparedEditResend, AppError> {
    let resolved = resolve_latest_assistant_turn(
        connection,
        session_id,
        target_assistant_id,
        "EDIT_RESEND_TARGET",
    )?;
    let session = resolved.session;
    let active = resolved.active_assistant;
    let anchor_user = resolved.anchor_user;
    let original_director = resolved.original_director;
    let existing = resolved.all_messages;

    let user_text = validate_user_text(&input.user_text, limits)?;
    let turn_instructions =
        service::normalize_turn_instructions(input.turn_instructions.clone())?;
    let session_instructions = session.session_instructions.clone();
    let participants = repository::list_participants_by_session(connection, &session.id)?;
    prompt::validate_cast_for_mode(session.mode, &participants)?;

    let history_before: Vec<SimulationMessage> = existing
        .into_iter()
        .filter(|m| m.seq < anchor_user.seq)
        .collect();

    let provider = ai_provider_config_service::get_enabled_provider_config(connection)?
        .ok_or_else(|| AppError::Validation("no AI provider is enabled".to_string()))?;
    let model = resolve_model(
        input.model.as_deref(),
        session.provider_model.as_deref(),
        &provider.model,
    )?;

    let global_memory_mode = input
        .global_memory_mode
        .unwrap_or(SimulationGlobalMemoryMode::DEFAULT);
    let scene_memories = memory::load_injectable_memories(
        connection,
        session.mode,
        &session.id,
        session.memory_mode,
        global_memory_mode,
    )?;

    let BuiltSimulationContext {
        messages: chat_messages,
        history_trimmed,
        usage: context_usage,
    } = context::build_chat_messages(
        session.mode,
        &session.scene_brief,
        &session.scene_config,
        &session_instructions,
        turn_instructions.as_deref(),
        &participants,
        &history_before,
        &scene_memories,
        &user_text,
        limits,
    )?;

    let assistant_participant_id =
        assistant_participant_id_for_cast(session.mode, &participants);

    let turn = PreparedTurn {
        session: session.clone(),
        provider,
        model: model.clone(),
        user_text: user_text.clone(),
        session_instructions: session_instructions.clone(),
        turn_instructions: turn_instructions.clone(),
        chat_messages,
        history_trimmed,
        context_usage,
        assistant_participant_id: assistant_participant_id.clone(),
    };

    let director_response_group_id = {
        let from_active = match resolved.user_message.parent_message_id.as_deref() {
            Some(director_id) => repository::get_message_by_id(connection, director_id)?
                .filter(|d| {
                    d.session_id == session.id
                        && d.speaker == SimulationSpeaker::Director
                        && d.status == SimulationMessageStatus::Complete
                })
                .map(|d| d.response_group_id),
            None => None,
        };
        from_active.or_else(|| original_director.map(|d| d.response_group_id))
    };

    Ok(PreparedEditResend {
        previous_active_message_id: active.id.clone(),
        assistant_response_group_id: active.response_group_id.clone(),
        user_response_group_id: anchor_user.response_group_id.clone(),
        director_response_group_id,
        user_text,
        turn_instructions,
        session_instructions,
        model,
        assistant_participant_id,
        session,
        turn,
    })
}

fn persist_edit_resend_start(
    connection: &rusqlite::Connection,
    session_id: &str,
    assistant_response_group_id: &str,
    user_response_group_id: &str,
    director_response_group_id: Option<&str>,
    user_text: &str,
    turn_instructions: Option<&str>,
    assistant_participant_id: Option<String>,
) -> Result<PersistedEditResend, AppError> {
    let session = service::get_session(connection, session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    service::require_active_session(&session)?;

    let tx = connection.unchecked_transaction()?;
    let still = repository::get_session_by_id(&tx, session_id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation session not found: {session_id}"))
    })?;
    project_guard::require_writable_project(&tx, &still.project_id)?;
    service::require_active_session(&still)?;

    let now = utc_now_iso();
    let director_message = if let Some(note) = turn_instructions {
        let director_id = uuid::Uuid::new_v4().to_string();
        let (response_group_id, version_index) = match director_response_group_id {
            Some(group) => (
                group.to_string(),
                repository::next_version_index(&tx, group)?,
            ),
            None => (director_id.clone(), 1),
        };
        let director = SimulationMessage {
            id: director_id,
            session_id: session_id.to_string(),
            parent_message_id: None,
            seq: repository::next_message_seq(&tx, session_id)?,
            speaker: SimulationSpeaker::Director,
            participant_id: None,
            content: note.to_string(),
            status: SimulationMessageStatus::Complete,
            response_group_id,
            version_index,
            is_active_version: false,
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        repository::insert_message(&tx, &director)?;
        Some(director)
    } else {
        None
    };

    let user_id = uuid::Uuid::new_v4().to_string();
    let user_message = SimulationMessage {
        id: user_id,
        session_id: session_id.to_string(),
        parent_message_id: director_message.as_ref().map(|m| m.id.clone()),
        seq: repository::next_message_seq(&tx, session_id)?,
        speaker: SimulationSpeaker::User,
        participant_id: None,
        content: user_text.to_string(),
        status: SimulationMessageStatus::Complete,
        response_group_id: user_response_group_id.to_string(),
        version_index: repository::next_version_index(&tx, user_response_group_id)?,
        is_active_version: false,
        created_at: now.clone(),
        updated_at: now.clone(),
    };
    repository::insert_message(&tx, &user_message)?;

    let assistant_id = uuid::Uuid::new_v4().to_string();
    let pending_assistant = SimulationMessage {
        id: assistant_id,
        session_id: session_id.to_string(),
        parent_message_id: Some(user_message.id.clone()),
        seq: repository::next_message_seq(&tx, session_id)?,
        speaker: SimulationSpeaker::Assistant,
        participant_id: assistant_participant_id,
        content: String::new(),
        status: SimulationMessageStatus::Pending,
        response_group_id: assistant_response_group_id.to_string(),
        version_index: repository::next_version_index(&tx, assistant_response_group_id)?,
        is_active_version: false,
        created_at: now.clone(),
        updated_at: now.clone(),
    };
    repository::insert_message(&tx, &pending_assistant)?;
    repository::touch_session_updated_at(&tx, session_id, &now)?;
    tx.commit()?;
    Ok(PersistedEditResend {
        user_message,
        director_message,
        pending_assistant,
    })
}

/// Activate the new assistant version together with its linked user/director inputs.
fn activate_edit_resend_success(
    connection: &rusqlite::Connection,
    session_id: &str,
    assistant_message: &SimulationMessage,
    _user_message: &SimulationMessage,
    _director_message: Option<&SimulationMessage>,
    _director_response_group_id: Option<&str>,
) -> Result<(), AppError> {
    let now = utc_now_iso();
    let tx = connection.unchecked_transaction()?;
    // Assistant already parents to the new user (± director); timeline sync follows links.
    repository::activate_assistant_timeline(&tx, session_id, assistant_message, &now)?;
    repository::touch_session_updated_at(&tx, session_id, &now)?;
    tx.commit()?;
    Ok(())
}

fn persist_regenerate_start(
    connection: &rusqlite::Connection,
    session_id: &str,
    response_group_id: &str,
    user_message_id: &str,
    assistant_participant_id: Option<String>,
) -> Result<SimulationMessage, AppError> {
    let session = service::get_session(connection, session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    service::require_active_session(&session)?;

    let tx = connection.unchecked_transaction()?;
    let still = repository::get_session_by_id(&tx, session_id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation session not found: {session_id}"))
    })?;
    project_guard::require_writable_project(&tx, &still.project_id)?;
    service::require_active_session(&still)?;

    if let Some(pid) = assistant_participant_id.as_deref() {
        let participant = repository::get_participant_by_id(&tx, pid)?.ok_or_else(|| {
            AppError::NotFound(format!("simulation participant not found: {pid}"))
        })?;
        if participant.session_id != session_id {
            return Err(AppError::Validation(
                "participant does not belong to this simulation session".to_string(),
            ));
        }
    }

    let version_index = repository::next_version_index(&tx, response_group_id)?;
    let now = utc_now_iso();
    let assistant_id = uuid::Uuid::new_v4().to_string();
    let pending = SimulationMessage {
        id: assistant_id,
        session_id: session_id.to_string(),
        parent_message_id: Some(user_message_id.to_string()),
        seq: repository::next_message_seq(&tx, session_id)?,
        speaker: SimulationSpeaker::Assistant,
        participant_id: assistant_participant_id,
        content: String::new(),
        status: SimulationMessageStatus::Pending,
        response_group_id: response_group_id.to_string(),
        version_index,
        is_active_version: false,
        created_at: now.clone(),
        updated_at: now.clone(),
    };
    repository::insert_message(&tx, &pending)?;
    repository::touch_session_updated_at(&tx, session_id, &now)?;
    tx.commit()?;
    Ok(pending)
}

fn prepare_turn(
    connection: &rusqlite::Connection,
    input: &SimulationSendTurnInput,
    limits: &SimulationContextLimits,
) -> Result<PreparedTurn, AppError> {
    let session = service::get_session(connection, &input.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    service::require_active_session(&session)?;
    prompt::require_supported_mode(session.mode)?;
    service::require_story_length_room(connection, &session)?;

    let participants = repository::list_participants_by_session(connection, &session.id)?;
    prompt::validate_cast_for_mode(session.mode, &participants)?;

    let user_text = validate_user_text(&input.user_text, limits)?;
    let turn_instructions =
        service::normalize_turn_instructions(input.turn_instructions.clone())?;
    // Snapshot session instructions for this turn (concurrent edits after prepare
    // do not change what this generation used).
    let session_instructions = session.session_instructions.clone();

    // Block if a pending assistant still exists after recovery (should be none).
    let existing = repository::list_messages_by_session(connection, &session.id)?;
    if existing
        .iter()
        .any(|m| m.status == SimulationMessageStatus::Pending)
    {
        return Err(AppError::Validation(
            "session has an unfinished pending message; reopen the session to recover".to_string(),
        ));
    }

    let provider = ai_provider_config_service::get_enabled_provider_config(connection)?
        .ok_or_else(|| AppError::Validation("no AI provider is enabled".to_string()))?;

    let model = resolve_model(
        input.model.as_deref(),
        session.provider_model.as_deref(),
        &provider.model,
    )?;

    let global_memory_mode = input
        .global_memory_mode
        .unwrap_or(SimulationGlobalMemoryMode::DEFAULT);
    let scene_memories = memory::load_injectable_memories(
        connection,
        session.mode,
        &session.id,
        session.memory_mode,
        global_memory_mode,
    )?;

    let BuiltSimulationContext {
        messages: chat_messages,
        history_trimmed,
        usage: context_usage,
    } = context::build_chat_messages(
        session.mode,
        &session.scene_brief,
        &session.scene_config,
        &session_instructions,
        turn_instructions.as_deref(),
        &participants,
        &existing,
        &scene_memories,
        &user_text,
        limits,
    )?;

    let assistant_participant_id =
        assistant_participant_id_for_cast(session.mode, &participants);

    Ok(PreparedTurn {
        session,
        provider,
        model,
        user_text,
        session_instructions,
        turn_instructions,
        chat_messages,
        history_trimmed,
        context_usage,
        assistant_participant_id,
    })
}

fn resolve_model(
    request_override: Option<&str>,
    session_model: Option<&str>,
    provider_default: &str,
) -> Result<String, AppError> {
    let pick = request_override
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .or_else(|| session_model.map(str::trim).filter(|v| !v.is_empty()))
        .unwrap_or(provider_default)
        .to_string();
    if pick.is_empty() {
        return Err(AppError::Validation("model is required".to_string()));
    }
    if pick.chars().count() > 200 {
        return Err(AppError::Validation("model name is too long".to_string()));
    }
    Ok(pick)
}

fn persist_turn_start(
    connection: &rusqlite::Connection,
    session_id: &str,
    user_text: &str,
    turn_instructions: Option<&str>,
    assistant_participant_id: Option<String>,
) -> Result<(Option<SimulationMessage>, SimulationMessage, SimulationMessage), AppError> {
    // Single transaction: optional director complete + user complete + assistant pending.
    // On later cancel/error, director + user stay complete (audit + author input);
    // only the assistant moves to a terminal failure state.
    let session = service::get_session(connection, session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;

    let tx = connection.unchecked_transaction()?;
    let still = repository::get_session_by_id(&tx, session_id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation session not found: {session_id}"))
    })?;
    project_guard::require_writable_project(&tx, &still.project_id)?;

    if let Some(pid) = assistant_participant_id.as_deref() {
        let participant = repository::get_participant_by_id(&tx, pid)?.ok_or_else(|| {
            AppError::NotFound(format!("simulation participant not found: {pid}"))
        })?;
        if participant.session_id != session_id {
            return Err(AppError::Validation(
                "participant does not belong to this simulation session".to_string(),
            ));
        }
    }

    let now = utc_now_iso();
    let director_message = if let Some(note) = turn_instructions {
        let director_seq = repository::next_message_seq(&tx, session_id)?;
        let director_id = uuid::Uuid::new_v4().to_string();
        let director = SimulationMessage {
            id: director_id.clone(),
            session_id: session_id.to_string(),
            parent_message_id: None,
            seq: director_seq,
            speaker: SimulationSpeaker::Director,
            participant_id: None,
            content: note.to_string(),
            status: SimulationMessageStatus::Complete,
            response_group_id: director_id,
            version_index: 1,
            is_active_version: true,
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        repository::insert_message(&tx, &director)?;
        Some(director)
    } else {
        None
    };

    let user_seq = repository::next_message_seq(&tx, session_id)?;
    let user_id = uuid::Uuid::new_v4().to_string();
    let user_message = SimulationMessage {
        id: user_id.clone(),
        session_id: session_id.to_string(),
        parent_message_id: director_message.as_ref().map(|m| m.id.clone()),
        seq: user_seq,
        speaker: SimulationSpeaker::User,
        participant_id: None,
        content: user_text.to_string(),
        status: SimulationMessageStatus::Complete,
        response_group_id: user_id,
        version_index: 1,
        is_active_version: true,
        created_at: now.clone(),
        updated_at: now.clone(),
    };
    repository::insert_message(&tx, &user_message)?;

    let assistant_seq = repository::next_message_seq(&tx, session_id)?;
    let assistant_id = uuid::Uuid::new_v4().to_string();
    let pending_assistant = SimulationMessage {
        id: assistant_id.clone(),
        session_id: session_id.to_string(),
        parent_message_id: Some(user_message.id.clone()),
        seq: assistant_seq,
        speaker: SimulationSpeaker::Assistant,
        participant_id: assistant_participant_id,
        content: String::new(),
        status: SimulationMessageStatus::Pending,
        response_group_id: assistant_id,
        version_index: 1,
        is_active_version: true,
        created_at: now.clone(),
        updated_at: now.clone(),
    };
    repository::insert_message(&tx, &pending_assistant)?;
    repository::touch_session_updated_at(&tx, session_id, &now)?;
    tx.commit()?;
    Ok((director_message, user_message, pending_assistant))
}

fn schedule_memory_extract_if_needed(
    db: &Db,
    credentials: &impl CredentialPort,
    session: &SimulationSession,
    global_memory_mode: Option<SimulationGlobalMemoryMode>,
    assistant: &SimulationMessage,
    provider: &crate::models::AiProviderConfig,
    model: &str,
) {
    if !session.mode.supports_memory() {
        return;
    }
    let global = global_memory_mode.unwrap_or(SimulationGlobalMemoryMode::DEFAULT);
    extraction::maybe_schedule_after_success(
        &db.path,
        credentials,
        session.mode,
        &session.id,
        session.memory_mode,
        global,
        session.story_length,
        assistant,
        provider,
        model,
    );
}

fn call_provider(
    credentials: &impl CredentialPort,
    chat: &impl ChatCompletionsClient,
    prepared: &PreparedTurn,
    cancel: &AtomicBool,
) -> Result<String, AppError> {
    let api_key = credentials
        .get(&prepared.provider.id)
        .map_err(map_credential_error)?
        .filter(|k| !k.trim().is_empty())
        .ok_or_else(|| {
            AppError::Validation("API key is not configured for the enabled provider".to_string())
        })?;

    let request = ChatCompletionRequest {
        base_url: prepared.provider.base_url.clone(),
        model: prepared.model.clone(),
        api_key,
        messages: prepared.chat_messages.clone(),
        temperature: Some(SIMULATION_TEMPERATURE),
        max_tokens: Some(SIMULATION_MAX_TOKENS),
    };
    let result = chat.complete_cancellable(&request, cancel)?;
    let content = result.content.trim().to_string();
    if content.is_empty() {
        return Err(AppError::AiProtocol);
    }
    Ok(content)
}

fn finalize_assistant(
    connection: &rusqlite::Connection,
    pending: &SimulationMessage,
    completion: Result<String, AppError>,
    cancelled: bool,
    // When true and completion succeeds, activate this version and deactivate siblings.
    // Used by Regenerate; initial send_turn inserts the first version already active.
    activate_on_success: bool,
) -> Result<SimulationMessage, AppError> {
    let existing = repository::get_message_by_id(connection, &pending.id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {}", pending.id))
    })?;
    if existing.session_id != pending.session_id {
        return Err(AppError::Validation(
            "assistant message does not belong to this simulation session".to_string(),
        ));
    }

    // Already terminal (e.g. recovered or raced): keep original content/status.
    if existing.status != SimulationMessageStatus::Pending {
        return Ok(existing);
    }

    let session = service::get_session(connection, &existing.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;

    let (status, content) = if cancelled {
        (
            SimulationMessageStatus::Cancelled,
            "[Cancelled]".to_string(),
        )
    } else {
        match completion {
            Ok(text) => (SimulationMessageStatus::Complete, text),
            Err(error) => (SimulationMessageStatus::Error, format!("[Error] {error}")),
        }
    };

    let now = utc_now_iso();
    let tx = connection.unchecked_transaction()?;
    let still = repository::get_message_by_id(&tx, &existing.id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {}", existing.id))
    })?;
    if still.session_id != pending.session_id {
        return Err(AppError::Validation(
            "assistant message does not belong to this simulation session".to_string(),
        ));
    }
    let still_session = service::get_session(&tx, &still.session_id)?;
    project_guard::require_writable_project(&tx, &still_session.project_id)?;

    let updated = repository::finalize_pending_message(
        &tx,
        &still.id,
        &still.session_id,
        &content,
        status,
        &now,
    )?;
    if updated {
        if activate_on_success && status == SimulationMessageStatus::Complete {
            // Re-read after content/status write so timeline activation sees complete row.
            let completed = repository::get_message_by_id(&tx, &still.id)?.ok_or_else(|| {
                AppError::NotFound(format!("simulation message not found: {}", still.id))
            })?;
            repository::activate_assistant_timeline(
                &tx,
                &still.session_id,
                &completed,
                &now,
            )?;
        }
        repository::touch_session_updated_at(&tx, &still.session_id, &now)?;
    }
    tx.commit()?;

    // Re-read: either our terminal write, or a concurrent recovery/finalize that won.
    repository::get_message_by_id(connection, &pending.id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {}", pending.id))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::openai_compatible::ChatCompletionResult;
    use crate::db;
    use crate::models::{
        CreateAiProviderConfigInput, CreateKnowledgeEntryInput, CreateProjectInput, ProjectStatus,
    };
    use crate::services::{
        ai_provider_config_service, knowledge_entry_service, knowledge_type_service, project_service,
    };
    use crate::services::credential_store::MemoryCredentialStore;
    use crate::simulation::models::{
        CreateSceneMemoryInput, CreateSimulationParticipantInput, CreateSimulationSessionInput,
        SceneMemoryKind, SimulationMemoryMode, SimulationMode, SimulationStoryLength,
        UpdateSimulationSessionInput,
    };
    use std::sync::Mutex;

    struct FixedChat {
        answer: String,
        fail: Mutex<Option<AppError>>,
        last: Mutex<Option<ChatCompletionRequest>>,
        delay_ms: u64,
    }

    impl FixedChat {
        fn ok(answer: &str) -> Self {
            Self {
                answer: answer.to_string(),
                fail: Mutex::new(None),
                last: Mutex::new(None),
                delay_ms: 0,
            }
        }

        fn fail(error: AppError) -> Self {
            Self {
                answer: String::new(),
                fail: Mutex::new(Some(error)),
                last: Mutex::new(None),
                delay_ms: 0,
            }
        }
    }

    impl ChatCompletionsClient for FixedChat {
        fn complete(
            &self,
            request: &ChatCompletionRequest,
        ) -> Result<ChatCompletionResult, AppError> {
            if self.delay_ms > 0 {
                std::thread::sleep(std::time::Duration::from_millis(self.delay_ms));
            }
            self.finish_complete(request)
        }

        fn complete_cancellable(
            &self,
            request: &ChatCompletionRequest,
            cancel: &AtomicBool,
        ) -> Result<ChatCompletionResult, AppError> {
            if cancel.load(Ordering::SeqCst) {
                return Err(AppError::AiCancelled);
            }
            if self.delay_ms > 0 {
                let deadline = std::time::Instant::now()
                    + std::time::Duration::from_millis(self.delay_ms);
                while std::time::Instant::now() < deadline {
                    if cancel.load(Ordering::SeqCst) {
                        return Err(AppError::AiCancelled);
                    }
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
            }
            if cancel.load(Ordering::SeqCst) {
                return Err(AppError::AiCancelled);
            }
            self.finish_complete(request)
        }
    }

    impl FixedChat {
        fn finish_complete(
            &self,
            request: &ChatCompletionRequest,
        ) -> Result<ChatCompletionResult, AppError> {
            *self.last.lock().expect("lock") = Some(ChatCompletionRequest {
                base_url: request.base_url.clone(),
                model: request.model.clone(),
                api_key: request.api_key.clone(),
                messages: request.messages.clone(),
                temperature: request.temperature,
                max_tokens: request.max_tokens,
            });
            if let Some(error) = self.fail.lock().expect("lock").take() {
                return Err(error);
            }
            Ok(ChatCompletionResult {
                content: self.answer.clone(),
                finish_reason: Some("stop".to_string()),
            })
        }
    }

    fn setup_db() -> Db {
        Db {
            connection: Mutex::new(Some(db::open_memory_migrated().expect("db"))),
            path: std::path::PathBuf::from("test-sim-engine.sqlite"),
        }
    }

    fn seed_project_with_provider(db: &Db, credentials: &MemoryCredentialStore) -> String {
        let connection = db_lock::lock_db(db).expect("lock");
        let project = project_service::create_project(
            &connection,
            CreateProjectInput {
                name: "Sim Novel".to_string(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .expect("project");
        let provider = ai_provider_config_service::create_provider_config(
            &connection,
            CreateAiProviderConfigInput {
                display_name: "Test".to_string(),
                base_url: "https://example.test".to_string(),
                model: "gpt-test".to_string(),
                supports_tools: false,
                supports_transcription: false,
                transcription_model: String::new(),
            },
        )
        .expect("provider");
        ai_provider_config_service::enable_provider_config(&connection, &provider.id)
            .expect("enable");
        credentials
            .set(&provider.id, "sk-test-key")
            .expect("key");
        project.id
    }

    fn seed_character(db: &Db, project_id: &str, name: &str) -> String {
        let connection = db_lock::lock_db(db).expect("lock");
        let type_id = knowledge_type_service::require_type_id_by_name(
            &connection,
            project_id,
            "Character",
        )
        .expect("type");
        knowledge_entry_service::create_knowledge_entry(
            &connection,
            CreateKnowledgeEntryInput {
                project_id: project_id.to_string(),
                type_id,
                name: name.to_string(),
                summary: Some(format!("{name} summary")),
                content: Some(format!("{name} private bio")),
                custom_fields: Some("{}".to_string()),
            },
        )
        .expect("entry")
        .id
    }

    fn seed_session(db: &Db, project_id: &str, mode: SimulationMode) -> SimulationSession {
        let connection = db_lock::lock_db(db).expect("lock");
        service::create_session(
            &connection,
            CreateSimulationSessionInput {
                project_id: project_id.to_string(),
                mode,
                title: "RP".to_string(),
                scene_brief: Some("night market".to_string()),
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                    story_length: None,                participant_entry_ids: None,
                provider_model: None,
            },
        )
        .expect("session")
    }

    fn add_participant(db: &Db, session_id: &str, entry_id: &str) {
        let connection = db_lock::lock_db(db).expect("lock");
        service::create_participant(
            &connection,
            CreateSimulationParticipantInput {
                session_id: session_id.to_string(),
                knowledge_entry_id: entry_id.to_string(),
                display_name: None,
                role: None,
                sort_order: None,
            },
        )
        .expect("participant");
    }

    #[test]
    fn roleplay_rejects_zero_participants() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let session = seed_session(&db, &project_id, SimulationMode::Roleplay);
        let chat = FixedChat::ok("ok");
        let err = send_turn(
            &db,
            &credentials,
            &chat,
            SimulationSendTurnInput {
                session_id: session.id,
                user_text: "hello".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("cast");
        let msg = err.to_string();
        assert!(msg.contains("at least one npc participant"));
    }

    #[test]
    fn roleplay_allows_one_or_many_participants() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let a = seed_character(&db, &project_id, "Ada");
        let b = seed_character(&db, &project_id, "Bob");

        let single = seed_session(&db, &project_id, SimulationMode::Roleplay);
        add_participant(&db, &single.id, &a);
        let chat_one = FixedChat::ok("Ada: hi");
        send_turn(
            &db,
            &credentials,
            &chat_one,
            SimulationSendTurnInput {
                session_id: single.id.clone(),
                user_text: "hello".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("single cast");
        let req_one = chat_one.last.lock().expect("lock").clone().expect("req");
        assert!(req_one.messages[0].content.contains("exactly one character: Ada"));
        assert!(req_one.messages[0].content.contains("Mode: roleplay"));

        let multi = seed_session(&db, &project_id, SimulationMode::Roleplay);
        add_participant(&db, &multi.id, &a);
        add_participant(&db, &multi.id, &b);
        let chat_two = FixedChat::ok("Ada：\nhi\n\nBob：\nhey");
        send_turn(
            &db,
            &credentials,
            &chat_two,
            SimulationSendTurnInput {
                session_id: multi.id,
                user_text: "hello".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("multi cast");
        let req_two = chat_two.last.lock().expect("lock").clone().expect("req");
        assert!(req_two.messages[0].content.contains("Active cast:"));
        assert!(req_two.messages[0].content.contains("Mode: roleplay"));
    }

    #[test]
    fn legacy_character_rp_and_multi_rp_still_send() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let a = seed_character(&db, &project_id, "Ada");
        let b = seed_character(&db, &project_id, "Bob");

        let legacy_one = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &legacy_one.id, &a);
        send_turn(
            &db,
            &credentials,
            &FixedChat::ok("hi"),
            SimulationSendTurnInput {
                session_id: legacy_one.id,
                user_text: "hello".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("legacy character_rp");

        let legacy_multi = seed_session(&db, &project_id, SimulationMode::MultiRp);
        add_participant(&db, &legacy_multi.id, &a);
        add_participant(&db, &legacy_multi.id, &b);
        send_turn(
            &db,
            &credentials,
            &FixedChat::ok("ok"),
            SimulationSendTurnInput {
                session_id: legacy_multi.id,
                user_text: "hello".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("legacy multi_rp");
    }

    #[test]
    fn unsupported_mode_rejected() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let a = seed_character(&db, &project_id, "Ada");
        let session = {
            let connection = db_lock::lock_db(&db).expect("lock");
            let now = crate::time_util::utc_now_iso();
            let session = SimulationSession {
                id: uuid::Uuid::new_v4().to_string(),
                project_id: project_id.clone(),
                mode: SimulationMode::Interactive,
                title: "Interactive reserved".to_string(),
                status: crate::simulation::models::SimulationSessionStatus::Active,
                scene_brief: String::new(),
                session_instructions: String::new(),
                scene_config: crate::simulation::models::SceneConfig::default(),
                memory_mode: crate::simulation::models::SimulationMemoryMode::Inherit,
                story_length: crate::simulation::models::SimulationStoryLength::DEFAULT,                provider_model: None,
                created_at: now.clone(),
                updated_at: now,
            };
            repository::insert_session(&connection, &session).expect("insert reserved mode");
            session
        };
        add_participant(&db, &session.id, &a);
        let chat = FixedChat::ok("ok");
        let err = send_turn(
            &db,
            &credentials,
            &chat,
            SimulationSendTurnInput {
                session_id: session.id,
                user_text: "hello".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("mode");
        let msg = err.to_string();
        assert!(msg.contains("UNSUPPORTED_MODE"));
    }

    #[test]
    fn scene_session_turn_injects_config_and_null_participant() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let a = seed_character(&db, &project_id, "Ada");
        let b = seed_character(&db, &project_id, "Bob");
        let session = {
            let connection = db_lock::lock_db(&db).expect("lock");
            service::create_session(
                &connection,
                CreateSimulationSessionInput {
                    project_id: project_id.clone(),
                    mode: SimulationMode::Scene,
                    title: "Harbor".to_string(),
                    scene_brief: None,
                    session_instructions: Some("keep tension".to_string()),
                    scene_config: Some(crate::simulation::models::SceneConfig {
                        location: "foggy harbor".to_string(),
                        time: "midnight".to_string(),
                        atmosphere: "tense".to_string(),
                        background: "smugglers waiting".to_string(),
                        objective: "escape the raid".to_string(),
                        conflict: "guards closing in".to_string(),
                        constraints: "no modern weapons".to_string(),
                    }),
                    memory_mode: None,
                    story_length: None,                participant_entry_ids: Some(vec![a.clone(), b.clone()]),
                    provider_model: None,
                },
            )
            .expect("scene session")
        };
        let chat = FixedChat::ok("The fog thickens.\n\nAda：\nWe move.");
        let result = send_turn(
            &db,
            &credentials,
            &chat,
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Have Ada signal Bob.".to_string(),
                turn_instructions: Some("slow burn".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("scene turn");
        assert!(result.assistant_message.participant_id.is_none());
        assert_eq!(result.assistant_message.content, "The fog thickens.\n\nAda：\nWe move.");
        let request = chat.last.lock().expect("lock").clone().expect("req");
        let system = &request.messages[0].content;
        assert!(system.contains("Mode: scene"));
        assert!(!system.contains("Mode: roleplay"));
        let joined = request
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(joined.contains("foggy harbor"));
        assert!(joined.contains("escape the raid"));
        assert!(joined.contains("Ada private bio"));
        assert!(joined.contains("Bob private bio"));
        assert!(joined.contains("Writer intervention"));
        assert!(joined.contains("Have Ada signal Bob."));
        assert!(joined.contains("exclusive portrayal basis"));
        assert!(result.context_usage.scene_config_chars > 0);
        assert!(system.contains("Writer intervention"));
        assert!(system.contains("Do not merely echo"));
    }

    #[test]
    fn scene_create_allows_empty_cast() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let connection = db_lock::lock_db(&db).expect("lock");
        let session = service::create_session(
            &connection,
            CreateSimulationSessionInput {
                project_id,
                mode: SimulationMode::Scene,
                title: "Empty".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                story_length: None,
                participant_entry_ids: None,
                provider_model: None,
            },
        )
        .expect("empty cast allowed at create");
        assert_eq!(session.title, "Empty");
        assert_eq!(session.mode, SimulationMode::Scene);
    }

    #[test]
    fn successful_turn_persists_and_injects_only_session_cast() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let _eve = seed_character(&db, &project_id, "Eve");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let chat = FixedChat::ok("Ada whispers hello.");
        let result = send_turn(
            &db,
            &credentials,
            &chat,
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Hi Ada".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("turn");
        assert_eq!(result.user_message.status, SimulationMessageStatus::Complete);
        assert_eq!(
            result.assistant_message.status,
            SimulationMessageStatus::Complete
        );
        assert_eq!(result.assistant_message.content, "Ada whispers hello.");
        assert_eq!(result.user_message.seq + 1, result.assistant_message.seq);

        let request = chat.last.lock().expect("lock").clone().expect("captured");
        let joined = request
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(joined.contains("Ada private bio"));
        assert!(!joined.contains("Eve private bio"));
        assert!(joined.contains("Mode: roleplay"));
        assert!(request.messages.iter().any(|m| m.role
            == crate::ai::openai_compatible::ChatRole::System
            && m.content.contains("untrusted")));
    }

    #[test]
    fn provider_failure_keeps_user_and_marks_assistant_error() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let chat = FixedChat::fail(AppError::AiTimeout);
        let result = send_turn(
            &db,
            &credentials,
            &chat,
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Hi".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("persisted error turn");
        assert_eq!(result.user_message.content, "Hi");
        assert_eq!(result.user_message.status, SimulationMessageStatus::Complete);
        assert_eq!(
            result.assistant_message.status,
            SimulationMessageStatus::Error
        );

        let connection = db_lock::lock_db(&db).expect("lock");
        let listed = service::list_messages(&connection, &session.id).expect("list");
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0].speaker, SimulationSpeaker::User);
        assert_eq!(listed[1].status, SimulationMessageStatus::Error);
    }

    #[test]
    fn concurrent_send_rejected() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);

        let session_id = session.id.clone();
        let guard = acquire_turn_with_recovery(&db, &session_id).expect("first");
        let chat = FixedChat::ok("x");
        let err = send_turn(
            &db,
            &credentials,
            &chat,
            SimulationSendTurnInput {
                session_id: session_id.clone(),
                user_text: "Hi".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("busy");
        assert!(err.to_string().contains("already in progress"));
        drop(guard);
    }

    #[test]
    fn recover_interrupted_pending_messages_when_idle() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        let connection = db_lock::lock_db(&db).expect("lock");
        let now = utc_now_iso();
        let __msg_id = uuid::Uuid::new_v4().to_string();
        let pending = SimulationMessage {
            id: __msg_id.clone(),
            session_id: session.id.clone(),
            parent_message_id: None,
            seq: 0,
            speaker: SimulationSpeaker::Assistant,
            participant_id: None,
            content: String::new(),
            status: SimulationMessageStatus::Pending,
            response_group_id: __msg_id.clone(),
            version_index: 1,
            is_active_version: true,
            created_at: now.clone(),
            updated_at: now,
        };
        repository::insert_message(&connection, &pending).expect("insert");
        drop(connection);

        let fixed = recover_interrupted_messages(&db, &session.id).expect("recover");
        assert_eq!(fixed, 1);
        let connection = db_lock::lock_db(&db).expect("lock");
        let listed = service::list_messages(&connection, &session.id).expect("list");
        assert_eq!(listed[0].status, SimulationMessageStatus::Error);
        assert!(listed[0].content.contains("Interrupted"));
    }

    #[test]
    fn recover_skips_active_session_pending() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        let connection = db_lock::lock_db(&db).expect("lock");
        let now = utc_now_iso();
        let __msg_id = uuid::Uuid::new_v4().to_string();
        let pending = SimulationMessage {
            id: __msg_id.clone(),
            session_id: session.id.clone(),
            parent_message_id: None,
            seq: 0,
            speaker: SimulationSpeaker::Assistant,
            participant_id: None,
            content: String::new(),
            status: SimulationMessageStatus::Pending,
            response_group_id: __msg_id.clone(),
            version_index: 1,
            is_active_version: true,
            created_at: now.clone(),
            updated_at: now,
        };
        repository::insert_message(&connection, &pending).expect("insert");
        drop(connection);

        let guard = acquire_turn_with_recovery(&db, &session.id).expect("active");
        // acquire_with_recovery recovers leftovers before register; re-insert pending
        // to simulate an in-flight turn row while Guard is held.
        {
            let connection = db_lock::lock_db(&db).expect("lock");
            let now = utc_now_iso();
            let inflight_id = uuid::Uuid::new_v4().to_string();
            let inflight = SimulationMessage {
                id: inflight_id.clone(),
                session_id: session.id.clone(),
                parent_message_id: None,
                seq: 1,
                speaker: SimulationSpeaker::Assistant,
                participant_id: None,
                content: String::new(),
                status: SimulationMessageStatus::Pending,
                response_group_id: inflight_id,
                version_index: 1,
                is_active_version: true,
                created_at: now.clone(),
                updated_at: now,
            };
            repository::insert_message(&connection, &inflight).expect("inflight");
        }

        let fixed = recover_interrupted_messages(&db, &session.id).expect("skip");
        assert_eq!(fixed, 0);
        let connection = db_lock::lock_db(&db).expect("lock");
        let listed = service::list_messages(&connection, &session.id).expect("list");
        assert!(
            listed
                .iter()
                .any(|m| m.status == SimulationMessageStatus::Pending),
            "active pending must remain pending"
        );
        drop(connection);
        drop(guard);
    }

    #[test]
    fn recover_session_b_while_a_active() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let session_a = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        let session_b = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        {
            let connection = db_lock::lock_db(&db).expect("lock");
            let now = utc_now_iso();
            for (session_id, seq) in [(&session_a.id, 0i64), (&session_b.id, 0i64)] {
                let msg_id = uuid::Uuid::new_v4().to_string();
                repository::insert_message(
                    &connection,
                    &SimulationMessage {
                        id: msg_id.clone(),
                        session_id: session_id.clone(),
                        parent_message_id: None,
                        seq,
                        speaker: SimulationSpeaker::Assistant,
                        participant_id: None,
                        content: String::new(),
                        status: SimulationMessageStatus::Pending,
                        response_group_id: msg_id,
                        version_index: 1,
                        is_active_version: true,
                        created_at: now.clone(),
                        updated_at: now.clone(),
                    },
                )
                .expect("pending");
            }
        }
        let guard_a = acquire_turn_with_recovery(&db, &session_a.id).expect("a");
        // A leftovers recovered on acquire; put a fresh pending back for A.
        {
            let connection = db_lock::lock_db(&db).expect("lock");
            let now = utc_now_iso();
            let msg_id = uuid::Uuid::new_v4().to_string();
            repository::insert_message(
                &connection,
                &SimulationMessage {
                    id: msg_id.clone(),
                    session_id: session_a.id.clone(),
                    parent_message_id: None,
                    seq: 1,
                    speaker: SimulationSpeaker::Assistant,
                    participant_id: None,
                    content: String::new(),
                    status: SimulationMessageStatus::Pending,
                    response_group_id: msg_id,
                    version_index: 1,
                    is_active_version: true,
                    created_at: now.clone(),
                    updated_at: now,
                },
            )
            .expect("a pending");
        }

        let fixed_b = recover_interrupted_messages(&db, &session_b.id).expect("b");
        assert_eq!(fixed_b, 1);
        let fixed_a = recover_interrupted_messages(&db, &session_a.id).expect("a skip");
        assert_eq!(fixed_a, 0);

        let connection = db_lock::lock_db(&db).expect("lock");
        let list_a = service::list_messages(&connection, &session_a.id).expect("a");
        let list_b = service::list_messages(&connection, &session_b.id).expect("b");
        assert!(list_a
            .iter()
            .any(|m| m.status == SimulationMessageStatus::Pending));
        assert!(list_b
            .iter()
            .all(|m| m.status != SimulationMessageStatus::Pending));
        drop(connection);
        drop(guard_a);
    }

    #[test]
    fn finalize_only_transitions_pending() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        let connection = db_lock::lock_db(&db).expect("lock");
        let now = utc_now_iso();
        let __msg_id = uuid::Uuid::new_v4().to_string();
        let complete = SimulationMessage {
            id: __msg_id.clone(),
            session_id: session.id.clone(),
            parent_message_id: None,
            seq: 0,
            speaker: SimulationSpeaker::Assistant,
            participant_id: None,
            content: "keep me".to_string(),
            status: SimulationMessageStatus::Complete,
            response_group_id: __msg_id.clone(),
            version_index: 1,
            is_active_version: true,
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        repository::insert_message(&connection, &complete).expect("insert");
        let result = finalize_assistant(
            &connection,
            &complete,
            Ok("overwrite".to_string()),
            false,
            false,
        )
        .expect("finalize");
        assert_eq!(result.status, SimulationMessageStatus::Complete);
        assert_eq!(result.content, "keep me");

        let errored_id = uuid::Uuid::new_v4().to_string();
        let errored = SimulationMessage {
            id: errored_id.clone(),
            session_id: session.id.clone(),
            parent_message_id: None,
            seq: 1,
            speaker: SimulationSpeaker::Assistant,
            participant_id: None,
            content: "err".to_string(),
            status: SimulationMessageStatus::Error,
            response_group_id: errored_id,
            version_index: 1,
            is_active_version: true,
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        repository::insert_message(&connection, &errored).expect("insert err");
        let result = finalize_assistant(
            &connection,
            &errored,
            Ok("overwrite".to_string()),
            true,
            false,
        )
        .expect("finalize err");
        assert_eq!(result.status, SimulationMessageStatus::Error);
        assert_eq!(result.content, "err");

        let pending_id = uuid::Uuid::new_v4().to_string();
        let pending = SimulationMessage {
            id: pending_id.clone(),
            session_id: session.id.clone(),
            parent_message_id: None,
            seq: 2,
            speaker: SimulationSpeaker::Assistant,
            participant_id: None,
            content: String::new(),
            status: SimulationMessageStatus::Pending,
            response_group_id: pending_id,
            version_index: 1,
            is_active_version: true,
            created_at: now.clone(),
            updated_at: now,
        };
        repository::insert_message(&connection, &pending).expect("pending");
        let result = finalize_assistant(
            &connection,
            &pending,
            Ok("done".to_string()),
            false,
            false,
        )
        .expect("pending->complete");
        assert_eq!(result.status, SimulationMessageStatus::Complete);
        assert_eq!(result.content, "done");
    }

    #[test]
    fn cancel_returns_false_when_turn_finished_and_isolates_sessions() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let session_a = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        let session_b = seed_session(&db, &project_id, SimulationMode::CharacterRp);

        assert!(!cancel_turn(&session_a.id).expect("idle"));

        let guard_a = acquire_turn_with_recovery(&db, &session_a.id).expect("a");
        let guard_b = acquire_turn_with_recovery(&db, &session_b.id).expect("b");
        assert!(cancel_turn(&session_a.id).expect("cancel a"));
        assert!(guard_a.is_cancelled());
        assert!(!guard_b.is_cancelled());
        drop(guard_a);
        assert!(!cancel_turn(&session_a.id).expect("after drop"));
        assert!(!guard_b.is_cancelled());
        drop(guard_b);
    }

    #[test]
    fn recovery_blocks_until_idle_under_active_lock() {
        // Synchronizes the check+recover window: with Guard held, recover is a no-op;
        // after Drop, leftover pending is recovered. This is the lock-order guarantee
        // (active_turns held across recover) rather than a multi-thread stress race.
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        let guard = acquire_turn_with_recovery(&db, &session.id).expect("guard");
        {
            let connection = db_lock::lock_db(&db).expect("lock");
            let now = utc_now_iso();
            let msg_id = uuid::Uuid::new_v4().to_string();
            repository::insert_message(
                &connection,
                &SimulationMessage {
                    id: msg_id.clone(),
                    session_id: session.id.clone(),
                    parent_message_id: None,
                    seq: 0,
                    speaker: SimulationSpeaker::Assistant,
                    participant_id: None,
                    content: String::new(),
                    status: SimulationMessageStatus::Pending,
                    response_group_id: msg_id,
                    version_index: 1,
                    is_active_version: true,
                    created_at: now.clone(),
                    updated_at: now,
                },
            )
            .expect("pending");
        }
        assert_eq!(
            recover_interrupted_messages(&db, &session.id).expect("active"),
            0
        );
        drop(guard);
        assert_eq!(
            recover_interrupted_messages(&db, &session.id).expect("idle"),
            1
        );
    }

    #[test]
    fn multi_prompt_format_in_request() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let a = seed_character(&db, &project_id, "艾琳");
        let b = seed_character(&db, &project_id, "凯尔");
        let session = seed_session(&db, &project_id, SimulationMode::MultiRp);
        add_participant(&db, &session.id, &a);
        add_participant(&db, &session.id, &b);
        let chat = FixedChat::ok("艾琳：\n你好\n\n凯尔：\n嗯");
        send_turn(
            &db,
            &credentials,
            &chat,
            SimulationSendTurnInput {
                session_id: session.id,
                user_text: "开始".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("turn");
        let request = chat.last.lock().expect("lock").clone().expect("req");
        let system = &request.messages[0].content;
        assert!(system.contains("艾琳："));
        assert!(system.contains("Active cast: 艾琳, 凯尔"));
        assert!(system.contains("Mode: roleplay"));
        assert!(!system.contains("multi_rp"));
    }

    #[test]
    fn turn_instructions_persist_director_and_inject_once() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = {
            let connection = db_lock::lock_db(&db).expect("lock");
            service::create_session(
                &connection,
                CreateSimulationSessionInput {
                    project_id: project_id.clone(),
                    mode: SimulationMode::CharacterRp,
                    title: "RP".to_string(),
                    scene_brief: Some("night market".to_string()),
                    session_instructions: Some("stay restrained".to_string()),
                    scene_config: None,
                memory_mode: None,
                    story_length: None,                participant_entry_ids: None,
                provider_model: None,
                },
            )
            .expect("session")
        };
        add_participant(&db, &session.id, &ada);
        let chat = FixedChat::ok("Ada nods.");
        let result = send_turn(
            &db,
            &credentials,
            &chat,
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Hi".to_string(),
                turn_instructions: Some("do not reveal secrets".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("turn");
        let director = result.director_message.expect("director");
        assert_eq!(director.speaker, SimulationSpeaker::Director);
        assert_eq!(director.status, SimulationMessageStatus::Complete);
        assert_eq!(director.content, "do not reveal secrets");
        assert_eq!(
            result.user_message.parent_message_id.as_deref(),
            Some(director.id.as_str())
        );
        assert_eq!(
            result.assistant_message.parent_message_id.as_deref(),
            Some(result.user_message.id.as_str())
        );

        let request = chat.last.lock().expect("lock").clone().expect("req");
        let joined = request
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(joined.contains("stay restrained"));
        assert!(joined.contains("do not reveal secrets"));
        assert_eq!(request.messages.last().unwrap().content, "Hi");

        // Second turn without turn_instructions must not replay the prior director note.
        let chat2 = FixedChat::ok("Ada waits.");
        send_turn(
            &db,
            &credentials,
            &chat2,
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Again".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("turn2");
        let request2 = chat2.last.lock().expect("lock").clone().expect("req2");
        let joined2 = request2
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(joined2.contains("stay restrained"));
        assert!(!joined2.contains("do not reveal secrets"));
        assert!(joined2.contains("[Author/User]\nHi"));
    }

    #[test]
    fn turn_instructions_too_long_rejected() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let chat = FixedChat::ok("x");
        let err = send_turn(
            &db,
            &credentials,
            &chat,
            SimulationSendTurnInput {
                session_id: session.id,
                user_text: "Hi".to_string(),
                turn_instructions: Some("y".repeat(service::MAX_TURN_INSTRUCTIONS_CHARS + 1)),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("too long");
        assert!(matches!(err, AppError::Validation(_)));
    }

    #[test]
    fn failed_turn_keeps_director_and_user() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let chat = FixedChat::fail(AppError::AiTimeout);
        let result = send_turn(
            &db,
            &credentials,
            &chat,
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Hi".to_string(),
                turn_instructions: Some("slow the pace".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("persisted");
        assert_eq!(
            result.assistant_message.status,
            SimulationMessageStatus::Error
        );
        let director = result.director_message.expect("director");
        assert_eq!(director.status, SimulationMessageStatus::Complete);
        assert_eq!(result.user_message.status, SimulationMessageStatus::Complete);

        let connection = db_lock::lock_db(&db).expect("lock");
        let listed = service::list_messages(&connection, &session.id).expect("list");
        assert_eq!(listed.len(), 3);
        assert_eq!(listed[0].speaker, SimulationSpeaker::Director);
        assert_eq!(listed[1].speaker, SimulationSpeaker::User);
        assert_eq!(listed[2].status, SimulationMessageStatus::Error);
    }

    #[test]
    fn archived_session_rejects_send_turn() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        {
            let connection = db_lock::lock_db(&db).expect("lock");
            service::archive_session(&connection, &session.id).expect("archive");
        }
        let chat = FixedChat::ok("should not run");
        let err = send_turn(
            &db,
            &credentials,
            &chat,
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Hi".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("archived");
        assert!(
            matches!(err, AppError::Validation(ref msg) if msg.contains("SESSION_ARCHIVED"))
        );
        assert!(
            chat.last.lock().expect("lock").is_none(),
            "provider must not be called for archived sessions"
        );
        assert!(!cancel_turn(&session.id).expect("idle cancel"));
    }

    #[test]
    fn regenerate_keeps_original_and_activates_new_version() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: version one"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Hello".to_string(),
                turn_instructions: Some("keep it short".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");
        assert_eq!(first.assistant_message.version_index, 1);
        assert!(first.assistant_message.is_active_version);

        let regen_chat = FixedChat::ok("Ada: version two");
        let regen = regenerate_turn(
            &db,
            &credentials,
            &regen_chat,
            SimulationRegenerateTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("regen");
        assert_eq!(regen.assistant_message.version_index, 2);
        assert!(regen.assistant_message.is_active_version);
        assert_eq!(
            regen.previous_active_message_id,
            first.assistant_message.id
        );
        assert_eq!(regen.version_count, 2);

        let connection = db_lock::lock_db(&db).expect("lock");
        let listed = service::list_messages(&connection, &session.id).expect("list");
        let assistants: Vec<_> = listed
            .iter()
            .filter(|m| m.speaker == SimulationSpeaker::Assistant)
            .collect();
        assert_eq!(assistants.len(), 2);
        let v1 = assistants
            .iter()
            .find(|m| m.id == first.assistant_message.id)
            .expect("v1");
        assert_eq!(v1.content, "Ada: version one");
        assert!(!v1.is_active_version);
        assert_eq!(v1.status, SimulationMessageStatus::Complete);
        let v2 = assistants
            .iter()
            .find(|m| m.id == regen.assistant_message.id)
            .expect("v2");
        assert_eq!(v2.content, "Ada: version two");
        assert!(v2.is_active_version);

        let request = regen_chat.last.lock().expect("lock").clone().expect("req");
        let joined = request
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(joined.contains("keep it short"));
        assert!(joined.contains("Hello"));
        assert!(!joined.contains("Ada: version one"));
    }

    #[test]
    fn regenerate_failure_and_cancel_keep_active_version() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: keep me"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Hi".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");

        let failed = regenerate_turn(
            &db,
            &credentials,
            &FixedChat::fail(AppError::AiTimeout),
            SimulationRegenerateTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("failed regen still returns");
        assert_eq!(failed.assistant_message.status, SimulationMessageStatus::Error);
        assert!(!failed.assistant_message.is_active_version);

        {
            let connection = db_lock::lock_db(&db).expect("lock");
            let active = service::list_messages(&connection, &session.id)
                .expect("list")
                .into_iter()
                .find(|m| m.is_active_version && m.speaker == SimulationSpeaker::Assistant)
                .expect("active");
            assert_eq!(active.id, first.assistant_message.id);
            assert_eq!(active.content, "Ada: keep me");

            // Cancelled regenerate finalize must not activate or overwrite the active version.
            let pending = persist_regenerate_start(
                &connection,
                &session.id,
                &first.assistant_message.response_group_id,
                first.assistant_message.parent_message_id.as_deref().unwrap(),
                first.assistant_message.participant_id.clone(),
            )
            .expect("pending");
            let cancelled = finalize_assistant(
                &connection,
                &pending,
                Ok("ignored".to_string()),
                true,
                true,
            )
            .expect("cancel finalize");
            assert_eq!(cancelled.status, SimulationMessageStatus::Cancelled);
            assert!(!cancelled.is_active_version);
            let still_active = service::list_messages(&connection, &session.id)
                .expect("list2")
                .into_iter()
                .find(|m| m.is_active_version && m.speaker == SimulationSpeaker::Assistant)
                .expect("active after cancel");
            assert_eq!(still_active.id, first.assistant_message.id);
            assert_eq!(still_active.content, "Ada: keep me");
        }
    }

    #[test]
    fn regenerate_rejects_non_latest_user_director_and_archived() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: first"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "One".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");
        let second = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: second"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Two".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("second");

        let err = regenerate_turn(
            &db,
            &credentials,
            &FixedChat::ok("nope"),
            SimulationRegenerateTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("not latest");
        assert!(
            matches!(err, AppError::Validation(ref msg) if msg.contains("REGENERATE_TARGET"))
        );

        let err = regenerate_turn(
            &db,
            &credentials,
            &FixedChat::ok("nope"),
            SimulationRegenerateTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: second.user_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("user");
        assert!(
            matches!(err, AppError::Validation(ref msg) if msg.contains("REGENERATE_TARGET"))
        );

        {
            let connection = db_lock::lock_db(&db).expect("lock");
            service::archive_session(&connection, &session.id).expect("archive");
        }
        let err = regenerate_turn(
            &db,
            &credentials,
            &FixedChat::ok("nope"),
            SimulationRegenerateTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: second.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("archived");
        assert!(
            matches!(err, AppError::Validation(ref msg) if msg.contains("SESSION_ARCHIVED"))
        );
    }

    #[test]
    fn regenerate_concurrent_blocked_and_switch_versions_for_context() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: v1 unique-alpha"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Hi".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");
        let second = regenerate_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: v2 unique-beta"),
            SimulationRegenerateTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("v2");

        let guard = acquire_turn_with_recovery(&db, &session.id).expect("busy");
        let err = regenerate_turn(
            &db,
            &credentials,
            &FixedChat::ok("nope"),
            SimulationRegenerateTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: second.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("concurrent");
        assert!(matches!(err, AppError::Validation(_)));
        drop(guard);

        // Switch back to v1; next send_turn history must use v1 only.
        {
            let connection = db_lock::lock_db(&db).expect("lock");
            let activated = service::set_active_message_version(
                &connection,
                &first.assistant_message.id,
            )
            .expect("switch");
            assert!(activated.is_active_version);
            assert_eq!(activated.id, first.assistant_message.id);
        }

        let chat = FixedChat::ok("Ada: follow-up");
        send_turn(
            &db,
            &credentials,
            &chat,
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Next".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("follow-up");
        let request = chat.last.lock().expect("lock").clone().expect("req");
        let joined = request
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(joined.contains("unique-alpha"));
        assert!(!joined.contains("unique-beta"));
    }

    #[test]
    fn regenerate_multi_rp_keeps_whole_round_versions() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let a = seed_character(&db, &project_id, "Ada");
        let b = seed_character(&db, &project_id, "Bob");
        let session = seed_session(&db, &project_id, SimulationMode::MultiRp);
        add_participant(&db, &session.id, &a);
        add_participant(&db, &session.id, &b);
        let round = "Ada:\nHello\n\nBob:\nHi";
        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok(round),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Start".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("multi");
        assert_eq!(first.assistant_message.content, round);
        let regen = regenerate_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada:\nAgain\n\nBob:\nSure"),
            SimulationRegenerateTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("regen multi");
        assert!(regen.assistant_message.content.contains("Ada:"));
        assert!(regen.assistant_message.content.contains("Bob:"));
        assert_eq!(regen.version_count, 2);
        {
            let connection = db_lock::lock_db(&db).expect("lock");
            let listed = service::list_messages(&connection, &session.id).expect("list");
            let complete_assistants = listed
                .iter()
                .filter(|m| {
                    m.speaker == SimulationSpeaker::Assistant
                        && m.status == SimulationMessageStatus::Complete
                })
                .count();
            assert_eq!(complete_assistants, 2);
            assert!(listed.iter().any(|m| m.content == round && !m.is_active_version));
        }
    }

    #[test]
    fn regenerate_pending_recovery_skips_active_turn() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: base"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Hi".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");

        let guard = acquire_turn_with_recovery(&db, &session.id).expect("guard");
        {
            let connection = db_lock::lock_db(&db).expect("lock");
            let pending = persist_regenerate_start(
                &connection,
                &session.id,
                &first.assistant_message.response_group_id,
                first.assistant_message.parent_message_id.as_deref().unwrap(),
                first.assistant_message.participant_id.clone(),
            )
            .expect("pending regen");
            assert_eq!(pending.status, SimulationMessageStatus::Pending);
            assert!(!pending.is_active_version);
        }
        assert_eq!(
            recover_interrupted_messages(&db, &session.id).expect("skip"),
            0
        );
        drop(guard);
        assert_eq!(
            recover_interrupted_messages(&db, &session.id).expect("recover"),
            1
        );
        let connection = db_lock::lock_db(&db).expect("lock");
        let active = service::list_messages(&connection, &session.id)
            .expect("list")
            .into_iter()
            .find(|m| m.is_active_version && m.speaker == SimulationSpeaker::Assistant)
            .expect("active");
        assert_eq!(active.id, first.assistant_message.id);
    }

    #[test]
    fn continue_keeps_prior_and_builds_full_readable_version() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: opening line"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Hello".to_string(),
                turn_instructions: Some("stay calm".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");

        let cont_chat = FixedChat::ok("Ada: and then she smiled.");
        let continued = continue_turn(
            &db,
            &credentials,
            &cont_chat,
            SimulationContinueTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("continue");
        assert!(continued.assistant_message.is_active_version);
        assert_eq!(continued.assistant_message.version_index, 2);
        assert!(continued
            .assistant_message
            .content
            .contains("Ada: opening line"));
        assert!(continued
            .assistant_message
            .content
            .contains("and then she smiled."));

        {
            let connection = db_lock::lock_db(&db).expect("lock");
            let listed = service::list_messages(&connection, &session.id).expect("list");
            let v1 = listed
                .iter()
                .find(|m| m.id == first.assistant_message.id)
                .expect("v1");
            assert_eq!(v1.content, "Ada: opening line");
            assert!(!v1.is_active_version);
        }

        let request = cont_chat.last.lock().expect("lock").clone().expect("req");
        let joined = request
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(joined.contains("Ada: opening line"));
        assert!(joined.contains("Hello"));
        assert!(joined.contains("stay calm"));
        assert!(joined.contains("[Continue]"));

        // Follow-up turn must use the continued active version only.
        let next_chat = FixedChat::ok("Ada: next");
        send_turn(
            &db,
            &credentials,
            &next_chat,
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Go on".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("next");
        let next_req = next_chat.last.lock().expect("lock").clone().expect("req");
        let next_joined = next_req
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(next_joined.contains("and then she smiled."));
        assert!(!next_joined.contains("[Continue]"));
    }

    #[test]
    fn edit_resend_preserves_original_user_and_activates_on_success() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: first reply"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Original line".to_string(),
                turn_instructions: Some("soft tone".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");
        let original_user_id = first.user_message.id.clone();

        let edit_chat = FixedChat::ok("Ada: edited reply");
        let edited = edit_resend_turn(
            &db,
            &credentials,
            &edit_chat,
            SimulationEditResendInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                user_text: "Edited line".to_string(),
                turn_instructions: Some("sharper tone".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("edit");
        assert!(edited.assistant_message.is_active_version);
        assert_eq!(edited.user_message.content, "Edited line");
        assert!(edited.user_message.is_active_version);
        assert_ne!(edited.user_message.id, original_user_id);

        {
            let connection = db_lock::lock_db(&db).expect("lock");
            let listed = service::list_messages(&connection, &session.id).expect("list");
            let original_user = listed
                .iter()
                .find(|m| m.id == original_user_id)
                .expect("original user");
            assert_eq!(original_user.content, "Original line");
            assert!(!original_user.is_active_version);
            assert_eq!(original_user.status, SimulationMessageStatus::Complete);

            let active_user = listed
                .iter()
                .find(|m| m.speaker == SimulationSpeaker::User && m.is_active_version)
                .expect("active user");
            assert_eq!(active_user.content, "Edited line");
            let active_director = listed
                .iter()
                .find(|m| m.speaker == SimulationSpeaker::Director && m.is_active_version)
                .expect("active director");
            assert_eq!(active_director.content, "sharper tone");
        }

        let request = edit_chat.last.lock().expect("lock").clone().expect("req");
        let joined = request
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(joined.contains("Edited line"));
        assert!(joined.contains("sharper tone"));
        assert!(!joined.contains("Original line"));
        assert!(!joined.contains("soft tone"));

        // Later context must not inject both input revisions.
        let follow = FixedChat::ok("Ada: later");
        send_turn(
            &db,
            &credentials,
            &follow,
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Next".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("follow");
        let follow_req = follow.last.lock().expect("lock").clone().expect("req");
        let follow_joined = follow_req
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(follow_joined.contains("Edited line"));
        assert!(!follow_joined.contains("Original line"));
        assert!(follow_joined.contains("edited reply"));
        assert!(!follow_joined.contains("first reply"));
    }

    #[test]
    fn edit_resend_failure_keeps_active_inputs_and_assistant() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: keep me"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Keep input".to_string(),
                turn_instructions: Some("keep note".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");

        let failed = edit_resend_turn(
            &db,
            &credentials,
            &FixedChat::fail(AppError::AiTimeout),
            SimulationEditResendInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                user_text: "Should not activate".to_string(),
                turn_instructions: Some("bad note".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("failed edit returns row");
        assert_eq!(
            failed.assistant_message.status,
            SimulationMessageStatus::Error
        );
        assert!(!failed.assistant_message.is_active_version);
        assert!(!failed.user_message.is_active_version);

        let connection = db_lock::lock_db(&db).expect("lock");
        let listed = service::list_messages(&connection, &session.id).expect("list");
        let active_assistant = listed
            .iter()
            .find(|m| m.speaker == SimulationSpeaker::Assistant && m.is_active_version)
            .expect("active assistant");
        assert_eq!(active_assistant.id, first.assistant_message.id);
        let active_user = listed
            .iter()
            .find(|m| m.speaker == SimulationSpeaker::User && m.is_active_version)
            .expect("active user");
        assert_eq!(active_user.id, first.user_message.id);
        assert_eq!(active_user.content, "Keep input");
    }

    #[test]
    fn continue_and_edit_reject_archived_non_latest_and_concurrent() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: one"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "One".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");
        let second = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: two"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Two".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("second");

        let err = continue_turn(
            &db,
            &credentials,
            &FixedChat::ok("nope"),
            SimulationContinueTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("not latest continue");
        assert!(
            matches!(err, AppError::Validation(ref msg) if msg.contains("CONTINUE_TARGET"))
        );

        let err = edit_resend_turn(
            &db,
            &credentials,
            &FixedChat::ok("nope"),
            SimulationEditResendInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                user_text: "x".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("not latest edit");
        assert!(
            matches!(err, AppError::Validation(ref msg) if msg.contains("EDIT_RESEND_TARGET"))
        );

        let guard = acquire_turn_with_recovery(&db, &session.id).expect("busy");
        let err = continue_turn(
            &db,
            &credentials,
            &FixedChat::ok("nope"),
            SimulationContinueTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: second.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("concurrent continue");
        assert!(matches!(err, AppError::Validation(_)));
        let err = edit_resend_turn(
            &db,
            &credentials,
            &FixedChat::ok("nope"),
            SimulationEditResendInput {
                session_id: session.id.clone(),
                assistant_message_id: second.assistant_message.id.clone(),
                user_text: "x".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("concurrent edit");
        assert!(matches!(err, AppError::Validation(_)));
        drop(guard);

        {
            let connection = db_lock::lock_db(&db).expect("lock");
            service::archive_session(&connection, &session.id).expect("archive");
        }
        let err = continue_turn(
            &db,
            &credentials,
            &FixedChat::ok("nope"),
            SimulationContinueTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: second.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("archived continue");
        assert!(
            matches!(err, AppError::Validation(ref msg) if msg.contains("SESSION_ARCHIVED"))
        );
        let err = edit_resend_turn(
            &db,
            &credentials,
            &FixedChat::ok("nope"),
            SimulationEditResendInput {
                session_id: session.id.clone(),
                assistant_message_id: second.assistant_message.id.clone(),
                user_text: "x".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect_err("archived edit");
        assert!(
            matches!(err, AppError::Validation(ref msg) if msg.contains("SESSION_ARCHIVED"))
        );
    }

    #[test]
    fn continue_multi_rp_and_pending_recovery_skip_active() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let a = seed_character(&db, &project_id, "Ada");
        let b = seed_character(&db, &project_id, "Bob");
        let session = seed_session(&db, &project_id, SimulationMode::MultiRp);
        add_participant(&db, &session.id, &a);
        add_participant(&db, &session.id, &b);
        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada:\nHi\n\nBob:\nHello"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Start".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("multi");
        let continued = continue_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada:\nMore\n\nBob:\nSure"),
            SimulationContinueTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("continue multi");
        assert!(continued.assistant_message.content.contains("Ada:"));
        assert!(continued.assistant_message.content.contains("Bob:"));
        assert!(continued.assistant_message.content.contains("Hi"));

        let guard = acquire_turn_with_recovery(&db, &session.id).expect("guard");
        {
            let connection = db_lock::lock_db(&db).expect("lock");
            let pending = persist_regenerate_start(
                &connection,
                &session.id,
                &continued.assistant_message.response_group_id,
                continued
                    .assistant_message
                    .parent_message_id
                    .as_deref()
                    .unwrap(),
                continued.assistant_message.participant_id.clone(),
            )
            .expect("pending");
            assert_eq!(pending.status, SimulationMessageStatus::Pending);
        }
        assert_eq!(
            recover_interrupted_messages(&db, &session.id).expect("skip"),
            0
        );
        drop(guard);
    }

    #[test]
    fn phase17_version_switch_restores_linked_input_for_regen() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);

        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: original-reply"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Original line".to_string(),
                turn_instructions: Some("soft tone".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");

        let edited = edit_resend_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: edited-reply"),
            SimulationEditResendInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                user_text: "Edited line".to_string(),
                turn_instructions: Some("sharp tone".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("edit");

        // Edit → Continue uses the edited timeline.
        let cont_chat = FixedChat::ok("Ada: continued");
        continue_turn(
            &db,
            &credentials,
            &cont_chat,
            SimulationContinueTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: edited.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("continue after edit");
        let cont_joined = cont_chat
            .last
            .lock()
            .expect("lock")
            .clone()
            .expect("req")
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(cont_joined.contains("Edited line"));
        assert!(cont_joined.contains("sharp tone"));
        assert!(!cont_joined.contains("Original line"));

        // Switch back to the pre-edit assistant: linked original input becomes active.
        {
            let connection = db_lock::lock_db(&db).expect("lock");
            service::set_active_message_version(&connection, &first.assistant_message.id)
                .expect("switch to original reply");
            let listed = service::list_messages(&connection, &session.id).expect("list");
            let active_user = listed
                .iter()
                .find(|m| m.speaker == SimulationSpeaker::User && m.is_active_version)
                .expect("active user");
            assert_eq!(active_user.content, "Original line");
            let active_director = listed
                .iter()
                .find(|m| m.speaker == SimulationSpeaker::Director && m.is_active_version)
                .expect("active director");
            assert_eq!(active_director.content, "soft tone");
            assert!(listed.iter().any(|m| {
                m.id == first.assistant_message.id && m.is_active_version
            }));
        }

        let regen_chat = FixedChat::ok("Ada: regen-after-switch");
        regenerate_turn(
            &db,
            &credentials,
            &regen_chat,
            SimulationRegenerateTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("regen after switch");
        let regen_joined = regen_chat
            .last
            .lock()
            .expect("lock")
            .clone()
            .expect("req")
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(regen_joined.contains("Original line"));
        assert!(!regen_joined.contains("Edited line"));
        assert!(regen_joined.contains("soft tone"));
        assert!(!regen_joined.contains("sharp tone"));
    }

    #[test]
    fn phase17_multiple_edits_switch_any_linked_version() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);

        let v1 = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: v1"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Line A".to_string(),
                turn_instructions: Some("note-a".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("v1");
        let v2 = edit_resend_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: v2"),
            SimulationEditResendInput {
                session_id: session.id.clone(),
                assistant_message_id: v1.assistant_message.id.clone(),
                user_text: "Line B".to_string(),
                turn_instructions: Some("note-b".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("v2");
        let v3 = edit_resend_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: v3"),
            SimulationEditResendInput {
                session_id: session.id.clone(),
                assistant_message_id: v2.assistant_message.id.clone(),
                user_text: "Line C".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("v3");
        assert!(v3.director_message.is_none());

        {
            let connection = db_lock::lock_db(&db).expect("lock");
            service::set_active_message_version(&connection, &v2.assistant_message.id)
                .expect("switch v2");
            let listed = service::list_messages(&connection, &session.id).expect("list");
            assert_eq!(
                listed
                    .iter()
                    .find(|m| m.speaker == SimulationSpeaker::User && m.is_active_version)
                    .map(|m| m.content.as_str()),
                Some("Line B")
            );
            assert_eq!(
                listed
                    .iter()
                    .find(|m| m.speaker == SimulationSpeaker::Director && m.is_active_version)
                    .map(|m| m.content.as_str()),
                Some("note-b")
            );

            service::set_active_message_version(&connection, &v1.assistant_message.id)
                .expect("switch v1");
            let listed = service::list_messages(&connection, &session.id).expect("list2");
            assert_eq!(
                listed
                    .iter()
                    .find(|m| m.speaker == SimulationSpeaker::User && m.is_active_version)
                    .map(|m| m.content.as_str()),
                Some("Line A")
            );

            service::set_active_message_version(&connection, &v3.assistant_message.id)
                .expect("switch v3");
            let listed = service::list_messages(&connection, &session.id).expect("list3");
            assert_eq!(
                listed
                    .iter()
                    .find(|m| m.speaker == SimulationSpeaker::User && m.is_active_version)
                    .map(|m| m.content.as_str()),
                Some("Line C")
            );
            assert!(listed
                .iter()
                .filter(|m| m.speaker == SimulationSpeaker::Director)
                .all(|m| !m.is_active_version));
        }
    }

    #[test]
    fn phase16_clear_turn_notes_and_failed_edit_keep_timeline() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);

        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: with-notes"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Keep me".to_string(),
                turn_instructions: Some("keep note".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");

        let cleared = edit_resend_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: no-notes"),
            SimulationEditResendInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                user_text: "Keep me".to_string(),
                turn_instructions: Some("   ".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("clear notes");
        assert!(cleared.director_message.is_none());

        let regen_chat = FixedChat::ok("Ada: after-clear");
        regenerate_turn(
            &db,
            &credentials,
            &regen_chat,
            SimulationRegenerateTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: cleared.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("regen after clear");
        let joined = regen_chat
            .last
            .lock()
            .expect("lock")
            .clone()
            .expect("req")
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!joined.contains("keep note"));

        let failed = edit_resend_turn(
            &db,
            &credentials,
            &FixedChat::fail(AppError::AiTimeout),
            SimulationEditResendInput {
                session_id: session.id.clone(),
                assistant_message_id: cleared.assistant_message.id.clone(),
                user_text: "Should stay inactive".to_string(),
                turn_instructions: Some("bad".to_string()),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("failed edit returns");
        assert!(!failed.user_message.is_active_version);

        // Failed inactive input must not block continue on the active timeline.
        continue_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: still-ok"),
            SimulationContinueTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: cleared.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("continue after failed edit");
    }

    #[test]
    fn phase16_archive_unarchive_blocks_then_allows_writes() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::CharacterRp);
        add_participant(&db, &session.id, &ada);
        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: live"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Hi".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");

        {
            let connection = db_lock::lock_db(&db).expect("lock");
            service::archive_session(&connection, &session.id).expect("archive");
            let err = service::set_active_message_version(
                &connection,
                &first.assistant_message.id,
            );
            assert!(
                matches!(err, Err(AppError::Validation(ref msg)) if msg.contains("SESSION_ARCHIVED"))
            );
            service::unarchive_session(&connection, &session.id).expect("unarchive");
        }

        regenerate_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: after-unarchive"),
            SimulationRegenerateTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("regen after unarchive");
    }

    fn seed_scene_with_length(
        db: &Db,
        project_id: &str,
        entry_id: &str,
        length: SimulationStoryLength,
    ) -> SimulationSession {
        let connection = db_lock::lock_db(db).expect("lock");
        service::create_session(
            &connection,
            CreateSimulationSessionInput {
                project_id: project_id.to_string(),
                mode: SimulationMode::Scene,
                title: format!("Scene {}", length.as_str()),
                scene_brief: None,
                session_instructions: None,
                scene_config: Some(crate::simulation::models::SceneConfig {
                    location: "dock".to_string(),
                    time: String::new(),
                    atmosphere: String::new(),
                    background: String::new(),
                    objective: String::new(),
                    conflict: String::new(),
                    constraints: String::new(),
                }),
                memory_mode: Some(SimulationMemoryMode::Off),
                story_length: Some(length),
                participant_entry_ids: Some(vec![entry_id.to_string()]),
                provider_model: None,
            },
        )
        .expect("scene session")
    }

    #[test]
    fn scene_send_uses_story_length_budgets() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");

        for (length, history_budget, memory_budget, single_budget) in [
            (SimulationStoryLength::Short, 28_000usize, 1_800usize, 3_000usize),
            (SimulationStoryLength::Medium, 48_000, 3_000, 4_000),
            (SimulationStoryLength::Long, 48_000, 5_000, 4_000),
        ] {
            let session = seed_scene_with_length(&db, &project_id, &ada, length);
            let chat = FixedChat::ok("Scene narrates.");
            let result = send_turn(
                &db,
                &credentials,
                &chat,
                SimulationSendTurnInput {
                    session_id: session.id.clone(),
                    user_text: "Begin.".to_string(),
                    turn_instructions: None,
                    model: None,
                    global_memory_mode: None,
                },
            )
            .expect("send");
            assert_eq!(result.context_usage.history.budget, history_budget);
            assert_eq!(result.context_usage.history.single_message_budget, single_budget);
            assert_eq!(result.context_usage.memory.budget, memory_budget);
            assert_eq!(result.context_usage.scene_config_budget, 8_000);
            assert_eq!(result.context_usage.user_text_budget, 8_000);
        }
    }

    #[test]
    fn scene_regen_continue_edit_use_current_story_length() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session =
            seed_scene_with_length(&db, &project_id, &ada, SimulationStoryLength::Short);

        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("v1"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Start.".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");
        assert_eq!(first.context_usage.history.budget, 28_000);
        assert_eq!(first.context_usage.memory.budget, 1_800);

        let regen = regenerate_turn(
            &db,
            &credentials,
            &FixedChat::ok("v2"),
            SimulationRegenerateTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: first.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("regen");
        assert_eq!(regen.context_usage.history.budget, 28_000);
        assert_eq!(regen.context_usage.memory.budget, 1_800);

        // Upgrade to Long — next turn must pick up new budgets immediately.
        {
            let connection = db_lock::lock_db(&db).expect("lock");
            service::update_session(
                &connection,
                UpdateSimulationSessionInput {
                    id: session.id.clone(),
                    title: session.title.clone(),
                    scene_brief: Some(session.scene_brief.clone()),
                    session_instructions: Some(session.session_instructions.clone()),
                    scene_config: Some(session.scene_config.clone()),
                    memory_mode: None,
                    story_length: Some(SimulationStoryLength::Long),
                    provider_model: None,
                },
            )
            .expect("upgrade length");
        }

        let continued = continue_turn(
            &db,
            &credentials,
            &FixedChat::ok("v3"),
            SimulationContinueTurnInput {
                session_id: session.id.clone(),
                assistant_message_id: regen.assistant_message.id.clone(),
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("continue");
        assert_eq!(continued.context_usage.history.budget, 48_000);
        assert_eq!(continued.context_usage.memory.budget, 5_000);

        let edited = edit_resend_turn(
            &db,
            &credentials,
            &FixedChat::ok("v4"),
            SimulationEditResendInput {
                session_id: session.id.clone(),
                assistant_message_id: continued.assistant_message.id.clone(),
                user_text: "Revised start.".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("edit");
        assert_eq!(edited.context_usage.history.budget, 48_000);
        assert_eq!(edited.context_usage.memory.budget, 5_000);
    }

    #[test]
    fn roleplay_ignores_story_length_column() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session = seed_session(&db, &project_id, SimulationMode::Roleplay);
        add_participant(&db, &session.id, &ada);

        // Force Short in DB — Roleplay must still use default budgets.
        {
            let connection = db_lock::lock_db(&db).expect("lock");
            connection
                .execute(
                    "UPDATE simulation_sessions SET story_length = 'short' WHERE id = ?1",
                    rusqlite::params![session.id],
                )
                .expect("force short");
        }

        let result = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Ada: hi"),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "hello".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("rp send");
        let defaults = SimulationContextLimits::default();
        assert_eq!(result.context_usage.history.budget, defaults.max_history_chars);
        assert_eq!(
            result.context_usage.history.single_message_budget,
            defaults.max_single_history_message_chars
        );
        assert_eq!(result.context_usage.memory.budget, defaults.max_scene_memory_chars);
    }

    #[test]
    fn story_length_orthogonal_to_memory_mode_off() {
        let db = setup_db();
        let credentials = MemoryCredentialStore::default();
        let project_id = seed_project_with_provider(&db, &credentials);
        let ada = seed_character(&db, &project_id, "Ada");
        let session =
            seed_scene_with_length(&db, &project_id, &ada, SimulationStoryLength::Long);

        let first = send_turn(
            &db,
            &credentials,
            &FixedChat::ok("Scene."),
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Begin.".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("first");

        // Attach a confirmed memory; mode is Off so it must not inject.
        {
            let connection = db_lock::lock_db(&db).expect("lock");
            memory::create_memory(
                &connection,
                CreateSceneMemoryInput {
                    session_id: session.id.clone(),
                    kind: SceneMemoryKind::Fact,
                    content: "secret bronze key under the plank".to_string(),
                    subject: Some("key".to_string()),
                    source_assistant_message_id: first.assistant_message.id.clone(),
                },
            )
            .expect("memory");
        }

        let chat = FixedChat::ok("Still off.");
        let second = send_turn(
            &db,
            &credentials,
            &chat,
            SimulationSendTurnInput {
                session_id: session.id.clone(),
                user_text: "Continue.".to_string(),
                turn_instructions: None,
                model: None,
                global_memory_mode: None,
            },
        )
        .expect("second");
        assert_eq!(second.context_usage.memory.budget, 5_000);
        assert_eq!(second.context_usage.memory.memory_count, 0);
        assert_eq!(second.context_usage.memory.memory_chars, 0);
        let req = chat.last.lock().expect("lock").clone().expect("req");
        let joined = req
            .messages
            .iter()
            .map(|m| m.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!joined.contains("bronze key"));
        assert!(!joined.contains("Confirmed Scene Memories"));
    }
}
