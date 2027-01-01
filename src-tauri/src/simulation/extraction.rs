//! Session Memory AI extraction (Phase 2.2.2; Roleplay + Scene).
//!
//! Runs after a successful assistant finalize on memory-capable modes.
//! Never holds the DB lock during HTTP. Auto saves confirmed memories;
//! Hybrid writes candidates only.

use std::collections::HashSet;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::thread;

use rusqlite::Connection;
use serde::Deserialize;
use uuid::Uuid;

use crate::ai::openai_compatible::{
    ChatCompletionRequest, ChatCompletionsAdapter, ChatCompletionsClient, ChatMessage, ChatRole,
};
use crate::db;
use crate::error::AppError;
use crate::models::AiProviderConfig;
use crate::services::ai_provider_config_service;
use crate::services::credential_store::{map_credential_error, CredentialPort};
use crate::services::project_guard;
use crate::simulation::memory::{
    self, normalize_memory_content_pub, normalize_memory_subject_pub, resolve_effective_memory_mode,
    MAX_SCENE_MEMORY_CONTENT_CHARS,
};
use crate::simulation::models::{
    ConfirmSceneMemoryCandidateInput, ListSceneMemoryCandidatesInput, SceneConfig, SceneMemory,
    SceneMemoryCandidate, SceneMemoryCandidateStatus, SceneMemoryCandidateView,
    SceneMemoryExtraction, SceneMemoryExtractionStatus, SceneMemoryKind, SceneMemoryOrigin,
    SimulationEffectiveMemoryMode, SimulationGlobalMemoryMode, SimulationMemoryMode,
    SimulationMessage, SimulationMessageStatus, SimulationMode, SimulationSpeaker,
    SimulationStoryLength,
};
use crate::simulation::{repository, service};
use crate::time_util::utc_now_iso;

const EXTRACTION_TEMPERATURE: f64 = 0.2;
const EXTRACTION_MAX_TOKENS: u32 = 900;
const MAX_RECENT_HISTORY_CHARS: usize = 1_500;
const MAX_SCENE_CONFIG_SUMMARY_CHARS: usize = 1_200;

/// Locked Medium baseline — must stay byte-identical to pre–2.3.3 behavior.
const MEDIUM_SYSTEM_PROMPT: &str = "You extract durable Scene Simulation memories for a writing app.\n\
Output ONLY a JSON object: {\"memories\":[{\"kind\":\"event|fact|object|decision\",\"content\":\"...\",\"subject\":null|\"Name\"}]}.\n\
Rules:\n\
- Extract lasting events, facts, object ownership changes, and explicit decisions.\n\
- Do NOT extract chatter, temporary actions, speculation, unknown facts, or stable character-card background.\n\
- Do NOT invent facts the reply did not establish. Do NOT keep states the reply clearly revoked.\n\
- Max 8 items. Each content <= 500 characters. subject is a known character name or null.\n\
- No extra fields. memories may be [].";

const SHORT_SYSTEM_PROMPT: &str = "You extract durable Scene Simulation memories for a writing app.\n\
Output ONLY a JSON object: {\"memories\":[{\"kind\":\"event|fact|object|decision\",\"content\":\"...\",\"subject\":null|\"Name\"}]}.\n\
Rules:\n\
- Extract lasting events, facts, object ownership changes, and explicit decisions.\n\
- Do NOT extract chatter, temporary actions, speculation, unknown facts, or stable character-card background.\n\
- Do NOT invent facts the reply did not establish. Do NOT keep states the reply clearly revoked.\n\
- Short-story mode: keep only a few critical plot facts that change later scenes.\n\
- Prefer: injuries/status changes; important items gained/lost/transferred; key secrets revealed; relationship shifts, promises, or betrayals; unresolved conflicts that still matter.\n\
- Exclude: small talk; one-off gestures/expressions; pure atmosphere; temporary details with no later impact; simple repeats of known memories; unsupported speculation.\n\
- Max 4 items. Each content <= 500 characters. subject is a known character name or null.\n\
- No extra fields. memories may be [].";

const LONG_SYSTEM_PROMPT: &str = "You extract durable Scene Simulation memories for a writing app.\n\
Output ONLY a JSON object: {\"memories\":[{\"kind\":\"event|fact|object|decision\",\"content\":\"...\",\"subject\":null|\"Name\"}]}.\n\
Rules:\n\
- Extract lasting events, facts, object ownership changes, and explicit decisions.\n\
- Do NOT extract chatter, temporary actions, speculation, unknown facts, or stable character-card background.\n\
- Do NOT invent facts the reply did not establish. Do NOT keep states the reply clearly revoked.\n\
- Long-story mode: prioritize ongoing plot state and continuity across stages.\n\
- Prefer: lasting character states; important events and their lingering effects; clear relationship/stance shifts; key secrets and who knows them; unresolved conflicts; decisions/facts that remain valid later.\n\
- Do not keep states the reply clearly made obsolete. Do not invent causal links. Do not split one event into multiple memories to pad the list.\n\
- Max 8 items. Each content <= 500 characters. subject is a known character name or null.\n\
- No extra fields. memories may be [].";

/// Per–Story Length extraction policy (single pipeline; Medium == legacy).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtractionStrategy {
    pub story_length: SimulationStoryLength,
    pub max_items: usize,
    pub system_prompt: &'static str,
}

/// Resolve extraction strategy for a Scene `story_length` tier.
/// `Unlimited` uses the Long prompt/budget knobs.
pub fn strategy_for(story_length: SimulationStoryLength) -> ExtractionStrategy {
    let tier = story_length.strategy_tier();
    match tier {
        SimulationStoryLength::Short => ExtractionStrategy {
            story_length,
            max_items: 4,
            system_prompt: SHORT_SYSTEM_PROMPT,
        },
        SimulationStoryLength::Medium => ExtractionStrategy {
            story_length,
            max_items: 8,
            system_prompt: MEDIUM_SYSTEM_PROMPT,
        },
        SimulationStoryLength::Long | SimulationStoryLength::Unlimited => ExtractionStrategy {
            story_length,
            max_items: 8,
            system_prompt: LONG_SYSTEM_PROMPT,
        },
    }
}

/// In-process guard so the same source is not extracted concurrently.
fn inflight_sources() -> &'static Mutex<HashSet<String>> {
    static SET: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();
    SET.get_or_init(|| Mutex::new(HashSet::new()))
}

#[derive(Debug, Clone)]
pub struct ExtractionJobRequest {
    pub db_path: PathBuf,
    pub session_id: String,
    pub source_assistant_message_id: String,
    pub source_response_group_id: String,
    pub effective_mode: SimulationEffectiveMemoryMode,
    /// Snapshotted at schedule time; mid-flight UI changes do not affect this job.
    pub story_length: SimulationStoryLength,
    pub provider: AiProviderConfig,
    pub model: String,
    pub api_key: String,
    /// When true, allow retry of a prior `failed` run (not `completed`).
    pub force_retry: bool,
}

#[derive(Debug, Deserialize)]
struct ModelCandidate {
    kind: String,
    content: String,
    #[serde(default)]
    subject: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ModelExtractionPayload {
    memories: Vec<ModelCandidate>,
}

/// Hook after a memory-capable turn succeeds. Spawns a background thread; never blocks the turn IPC.
pub fn maybe_schedule_after_success(
    db_path: &Path,
    credentials: &impl CredentialPort,
    session_mode: SimulationMode,
    session_id: &str,
    memory_mode: SimulationMemoryMode,
    global_default: SimulationGlobalMemoryMode,
    story_length: SimulationStoryLength,
    assistant: &SimulationMessage,
    provider: &AiProviderConfig,
    model: &str,
) {
    if !session_mode.supports_memory() {
        return;
    }
    if assistant.status != SimulationMessageStatus::Complete {
        return;
    }
    let effective = resolve_effective_memory_mode(memory_mode, global_default);
    if !effective.allows_extraction() {
        return;
    }

    let api_key = match credentials.get(&provider.id) {
        Ok(Some(key)) if !key.trim().is_empty() => key,
        _ => return,
    };

    let job = ExtractionJobRequest {
        db_path: db_path.to_path_buf(),
        session_id: session_id.to_string(),
        source_assistant_message_id: assistant.id.clone(),
        source_response_group_id: assistant.response_group_id.clone(),
        effective_mode: effective,
        story_length,
        provider: provider.clone(),
        model: model.to_string(),
        api_key,
        force_retry: false,
    };
    spawn_extraction_job(job);
}

fn is_source_inflight(source_assistant_message_id: &str) -> bool {
    inflight_sources()
        .lock()
        .map(|guard| guard.contains(source_assistant_message_id))
        .unwrap_or(false)
}

fn clear_source_inflight(source_assistant_message_id: &str) {
    if let Ok(mut guard) = inflight_sources().lock() {
        guard.remove(source_assistant_message_id);
    }
}

fn try_mark_source_inflight(source_assistant_message_id: &str) -> bool {
    let Ok(mut guard) = inflight_sources().lock() else {
        return false;
    };
    guard.insert(source_assistant_message_id.to_string())
}

/// Best-effort: mark a still-running ledger row failed after worker panic.
fn mark_worker_panic_if_running(job: &ExtractionJobRequest) {
    let Ok(connection) = db::open_side_connection(&job.db_path) else {
        return;
    };
    let _ = repository::fail_running_extraction_for_source(
        &connection,
        &job.session_id,
        &job.source_assistant_message_id,
        "WORKER_PANIC",
        &utc_now_iso(),
    );
}

pub fn spawn_extraction_job(job: ExtractionJobRequest) {
    let key = job.source_assistant_message_id.clone();
    if !try_mark_source_inflight(&key) {
        return;
    }
    thread::spawn(move || {
        let panicked = catch_unwind(AssertUnwindSafe(|| {
            let chat = ChatCompletionsAdapter::new();
            let _ = run_extraction_job(&job, &chat);
        }))
        .is_err();
        // Always clear inflight so the same source can retry in this process.
        clear_source_inflight(&job.source_assistant_message_id);
        if panicked {
            mark_worker_panic_if_running(&job);
        }
    });
}

/// Synchronous entry used by tests and manual retry (after credentials resolved).
pub fn run_extraction_job(
    job: &ExtractionJobRequest,
    chat: &impl ChatCompletionsClient,
) -> Result<SceneMemoryExtraction, AppError> {
    let connection = db::open_side_connection(&job.db_path)?;
    run_extraction_on_connection(&connection, job, chat)
}

pub fn run_extraction_on_connection(
    connection: &Connection,
    job: &ExtractionJobRequest,
    chat: &impl ChatCompletionsClient,
) -> Result<SceneMemoryExtraction, AppError> {
    let session = service::require_session(connection, &job.session_id)?;
    if !session.mode.supports_memory() {
        return Err(AppError::Validation(
            "session memory extraction requires a Roleplay or Scene session".to_string(),
        ));
    }
    if !job.effective_mode.allows_extraction() {
        return Err(AppError::Validation(
            "memory extraction is disabled for this mode".to_string(),
        ));
    }

    let source = repository::get_message_by_id(connection, &job.source_assistant_message_id)?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "simulation message not found: {}",
                job.source_assistant_message_id
            ))
        })?;
    if source.session_id != job.session_id
        || source.speaker != SimulationSpeaker::Assistant
        || source.status != SimulationMessageStatus::Complete
        || source.response_group_id != job.source_response_group_id
    {
        return Err(AppError::Validation(
            "extraction source must be a complete assistant message in this session".to_string(),
        ));
    }

    let existing = repository::get_extraction_by_source(
        connection,
        &job.session_id,
        &job.source_assistant_message_id,
    )?;
    if let Some(row) = existing.as_ref() {
        match row.status {
            SceneMemoryExtractionStatus::Completed => {
                return Ok(row.clone());
            }
            SceneMemoryExtractionStatus::Pending | SceneMemoryExtractionStatus::Running
                if !job.force_retry =>
            {
                return Ok(row.clone());
            }
            SceneMemoryExtractionStatus::Failed if !job.force_retry => {
                return Ok(row.clone());
            }
            _ => {}
        }
    }

    let now = utc_now_iso();
    let mut extraction = if let Some(mut row) = existing {
        row.status = SceneMemoryExtractionStatus::Running;
        row.effective_mode = job.effective_mode;
        row.error_code = None;
        row.created_count = 0;
        row.updated_at = now.clone();
        repository::update_extraction(connection, &row)?;
        row
    } else {
        let row = SceneMemoryExtraction {
            id: Uuid::new_v4().to_string(),
            session_id: job.session_id.clone(),
            source_assistant_message_id: job.source_assistant_message_id.clone(),
            source_response_group_id: job.source_response_group_id.clone(),
            status: SceneMemoryExtractionStatus::Running,
            effective_mode: job.effective_mode,
            error_code: None,
            created_count: 0,
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        repository::insert_extraction(connection, &row)?;
        row
    };

    let user_text = source
        .parent_message_id
        .as_deref()
        .and_then(|pid| repository::get_message_by_id(connection, pid).ok().flatten())
        .filter(|m| m.speaker == SimulationSpeaker::User)
        .map(|m| m.content)
        .unwrap_or_default();

    let history_snip = recent_active_history_snip(connection, &session.id, source.seq)?;
    let strategy = strategy_for(job.story_length);
    let prompt_messages = build_extraction_messages(
        &strategy,
        &session.scene_config,
        &user_text,
        &source.content,
        &history_snip,
    );

    // HTTP without holding a long-lived app mutex (side connection is local to this job).
    let completion = chat.complete(&ChatCompletionRequest {
        base_url: job.provider.base_url.clone(),
        model: job.model.clone(),
        api_key: job.api_key.clone(),
        messages: prompt_messages,
        temperature: Some(EXTRACTION_TEMPERATURE),
        max_tokens: Some(EXTRACTION_MAX_TOKENS),
    });

    let parsed = match completion {
        Ok(result) => parse_extraction_json(&result.content, strategy.max_items),
        Err(_) => Err(AppError::AiProtocol),
    };

    match parsed {
        Ok(candidates) => {
            match commit_extraction_success(
                connection,
                &session.id,
                &source,
                job.effective_mode,
                &candidates,
                extraction.clone(),
            ) {
                Ok(done) => Ok(done),
                Err(error) => {
                    mark_extraction_failed(connection, &mut extraction, &error);
                    Err(error)
                }
            }
        }
        Err(error) => {
            mark_extraction_failed(connection, &mut extraction, &error);
            Err(error)
        }
    }
}

fn mark_extraction_failed(
    connection: &Connection,
    extraction: &mut SceneMemoryExtraction,
    error: &AppError,
) {
    extraction.status = SceneMemoryExtractionStatus::Failed;
    extraction.error_code = Some(classify_extract_error(error).to_string());
    extraction.created_count = 0;
    extraction.updated_at = utc_now_iso();
    let _ = repository::update_extraction(connection, extraction);
}

fn classify_extract_error(error: &AppError) -> &'static str {
    match error {
        AppError::Validation(_) => "VALIDATION",
        AppError::AiProtocol => "AI_PROTOCOL",
        AppError::AiTimeout => "AI_TIMEOUT",
        AppError::AiHttp => "AI_HTTP",
        _ => "EXTRACT_FAILED",
    }
}

fn build_extraction_messages(
    strategy: &ExtractionStrategy,
    scene_config: &SceneConfig,
    user_text: &str,
    assistant_text: &str,
    history_snip: &str,
) -> Vec<ChatMessage> {
    let mut user = String::new();
    let config_summary = summarize_scene_config(scene_config);
    if !config_summary.is_empty() {
        user.push_str("## SceneConfig summary\n");
        user.push_str(&config_summary);
        user.push_str("\n\n");
    }
    if !history_snip.trim().is_empty() {
        user.push_str("## Recent active history (optional)\n");
        user.push_str(history_snip.trim());
        user.push_str("\n\n");
    }
    user.push_str("## Writer intervention\n");
    user.push_str(user_text.trim());
    user.push_str("\n\n## Assistant reply (full)\n");
    user.push_str(assistant_text.trim());

    vec![
        ChatMessage {
            role: ChatRole::System,
            content: strategy.system_prompt.to_string(),
        },
        ChatMessage {
            role: ChatRole::User,
            content: user,
        },
    ]
}

fn summarize_scene_config(config: &SceneConfig) -> String {
    let mut parts = Vec::new();
    for (label, value) in [
        ("Location", config.location.as_str()),
        ("Time", config.time.as_str()),
        ("Atmosphere", config.atmosphere.as_str()),
        ("Objective", config.objective.as_str()),
        ("Conflict", config.conflict.as_str()),
        ("Constraints", config.constraints.as_str()),
    ] {
        let trimmed = value.trim();
        if !trimmed.is_empty() {
            parts.push(format!("{label}: {trimmed}"));
        }
    }
    let joined = parts.join("\n");
    if joined.chars().count() <= MAX_SCENE_CONFIG_SUMMARY_CHARS {
        joined
    } else {
        truncate_chars(&joined, MAX_SCENE_CONFIG_SUMMARY_CHARS)
    }
}

fn recent_active_history_snip(
    connection: &Connection,
    session_id: &str,
    before_seq: i64,
) -> Result<String, AppError> {
    let messages = repository::list_messages_by_session(connection, session_id)?;
    let mut chunks: Vec<String> = Vec::new();
    let mut used = 0usize;
    for message in messages
        .into_iter()
        .filter(|m| m.seq < before_seq)
        .filter(|m| m.is_active_version)
        .filter(|m| m.status == SimulationMessageStatus::Complete)
        .filter(|m| {
            matches!(
                m.speaker,
                SimulationSpeaker::User | SimulationSpeaker::Assistant
            )
        })
        .rev()
    {
        let label = match message.speaker {
            SimulationSpeaker::User => "Writer",
            SimulationSpeaker::Assistant => "Scene",
            _ => continue,
        };
        let line = format!("[{label}] {}", message.content.trim());
        let len = line.chars().count() + 1;
        if used + len > MAX_RECENT_HISTORY_CHARS {
            break;
        }
        chunks.push(line);
        used += len;
    }
    chunks.reverse();
    Ok(chunks.join("\n"))
}

pub fn parse_extraction_json(
    raw: &str,
    max_items: usize,
) -> Result<Vec<ValidatedCandidate>, AppError> {
    let trimmed = raw.trim();
    let json_slice = extract_json_object(trimmed).ok_or(AppError::AiProtocol)?;
    let payload: ModelExtractionPayload =
        serde_json::from_str(json_slice).map_err(|_| AppError::AiProtocol)?;
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for item in payload.memories.into_iter().take(max_items) {
        let Some(kind) = SceneMemoryKind::parse(item.kind.trim()) else {
            continue;
        };
        let Ok(content) = normalize_memory_content_pub(&item.content) else {
            continue;
        };
        let Ok(subject) = normalize_memory_subject_pub(item.subject) else {
            continue;
        };
        let dedupe_key = format!(
            "{}|{}",
            kind.as_str(),
            content.to_lowercase()
        );
        if !seen.insert(dedupe_key) {
            continue;
        }
        if content.chars().count() > MAX_SCENE_MEMORY_CONTENT_CHARS {
            continue;
        }
        out.push(ValidatedCandidate {
            kind,
            content,
            subject,
        });
    }
    Ok(out)
}

fn extract_json_object(raw: &str) -> Option<&str> {
    let start = raw.find('{')?;
    let end = raw.rfind('}')?;
    if end < start {
        return None;
    }
    Some(&raw[start..=end])
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedCandidate {
    pub kind: SceneMemoryKind,
    pub content: String,
    pub subject: Option<String>,
}

/// Persist memories/candidates and mark the extraction `completed` in one transaction.
fn commit_extraction_success(
    connection: &Connection,
    session_id: &str,
    source: &SimulationMessage,
    mode: SimulationEffectiveMemoryMode,
    candidates: &[ValidatedCandidate],
    mut extraction: SceneMemoryExtraction,
) -> Result<SceneMemoryExtraction, AppError> {
    // Re-validate source binding after HTTP (timeline may have switched).
    let source_again = repository::get_message_by_id(connection, &source.id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {}", source.id))
    })?;
    if source_again.session_id != session_id
        || source_again.response_group_id != source.response_group_id
        || source_again.status != SimulationMessageStatus::Complete
    {
        return Err(AppError::Validation(
            "extraction source changed or is no longer complete".to_string(),
        ));
    }

    let source_user_message_id = source_again
        .parent_message_id
        .as_deref()
        .and_then(|pid| repository::get_message_by_id(connection, pid).ok().flatten())
        .filter(|m| m.speaker == SimulationSpeaker::User)
        .map(|m| m.id);

    let mut created = 0usize;
    let now = utc_now_iso();
    let tx = connection.unchecked_transaction()?;

    for candidate in candidates {
        if should_skip_candidate(
            &tx,
            session_id,
            &source_again.id,
            &candidate.content,
            None,
        )? {
            continue;
        }
        match mode {
            SimulationEffectiveMemoryMode::Auto => {
                let memory = SceneMemory {
                    id: Uuid::new_v4().to_string(),
                    session_id: session_id.to_string(),
                    kind: candidate.kind,
                    content: candidate.content.clone(),
                    subject: candidate.subject.clone(),
                    source_assistant_message_id: source_again.id.clone(),
                    source_response_group_id: source_again.response_group_id.clone(),
                    source_user_message_id: source_user_message_id.clone(),
                    origin: SceneMemoryOrigin::AiAuto,
                    user_deleted: false,
                    created_at: now.clone(),
                    updated_at: now.clone(),
                };
                repository::insert_scene_memory(&tx, &memory)?;
                created += 1;
            }
            SimulationEffectiveMemoryMode::Hybrid => {
                let row = SceneMemoryCandidate {
                    id: Uuid::new_v4().to_string(),
                    session_id: session_id.to_string(),
                    extraction_id: Some(extraction.id.clone()),
                    kind: candidate.kind,
                    draft_content: candidate.content.clone(),
                    subject: candidate.subject.clone(),
                    source_assistant_message_id: source_again.id.clone(),
                    source_response_group_id: source_again.response_group_id.clone(),
                    source_user_message_id: source_user_message_id.clone(),
                    status: SceneMemoryCandidateStatus::Pending,
                    created_at: now.clone(),
                    updated_at: now.clone(),
                };
                repository::insert_candidate(&tx, &row)?;
                created += 1;
            }
            SimulationEffectiveMemoryMode::Off => {}
        }
    }

    extraction.status = SceneMemoryExtractionStatus::Completed;
    extraction.error_code = None;
    extraction.created_count = created as i64;
    extraction.updated_at = now;
    repository::update_extraction(&tx, &extraction)?;
    tx.commit()?;
    Ok(extraction)
}

fn should_skip_candidate(
    connection: &Connection,
    session_id: &str,
    source_assistant_message_id: &str,
    content: &str,
    exclude_candidate_id: Option<&str>,
) -> Result<bool, AppError> {
    let existing = repository::find_scene_memories_by_source_content(
        connection,
        session_id,
        source_assistant_message_id,
        content,
    )?;
    if !existing.is_empty() {
        // Includes tombstones and user-edited rows — never revive/overwrite.
        return Ok(true);
    }
    let pending = repository::find_pending_candidates_by_source_content(
        connection,
        session_id,
        source_assistant_message_id,
        content,
    )?;
    Ok(pending.iter().any(|row| {
        exclude_candidate_id
            .map(|id| row.id != id)
            .unwrap_or(true)
    }))
}

fn truncate_chars(raw: &str, max: usize) -> String {
    let mut out = String::new();
    for (i, ch) in raw.chars().enumerate() {
        if i >= max {
            break;
        }
        out.push(ch);
    }
    out
}

// --- Candidate review APIs ---

pub fn list_candidates(
    connection: &Connection,
    input: ListSceneMemoryCandidatesInput,
) -> Result<Vec<SceneMemoryCandidateView>, AppError> {
    let session = service::require_session(connection, &input.session_id)?;
    project_guard::require_existing_project(connection, &session.project_id)?;
    if !session.mode.supports_memory() {
        return Err(AppError::Validation(
            "session memory candidates require a Roleplay or Scene session".to_string(),
        ));
    }
    let rows = repository::list_candidates_by_session(connection, &session.id)?;
    let mut views = Vec::new();
    for candidate in rows {
        if candidate.status != SceneMemoryCandidateStatus::Pending {
            continue;
        }
        let (on_active, version) = candidate_timeline_flags(connection, &candidate)?;
        if !input.include_inactive_timeline && !on_active {
            continue;
        }
        views.push(SceneMemoryCandidateView {
            candidate,
            on_active_timeline: on_active,
            source_version_index: version,
        });
    }
    Ok(views)
}

pub fn confirm_candidate(
    connection: &Connection,
    input: ConfirmSceneMemoryCandidateInput,
) -> Result<SceneMemory, AppError> {
    let existing = repository::get_candidate_by_id(connection, &input.id)?.ok_or_else(|| {
        AppError::NotFound(format!("scene memory candidate not found: {}", input.id))
    })?;
    if existing.status != SceneMemoryCandidateStatus::Pending {
        return Err(AppError::Validation(
            "only pending candidates can be confirmed".to_string(),
        ));
    }
    let session = service::require_session(connection, &existing.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    service::require_active_session(&session)?;
    if !session.mode.supports_memory() {
        return Err(AppError::Validation(
            "session memory candidates require a Roleplay or Scene session".to_string(),
        ));
    }

    let kind = input.kind.unwrap_or(existing.kind);
    let content = match input.content {
        Some(value) => normalize_memory_content_pub(&value)?,
        None => existing.draft_content.clone(),
    };
    let subject = match input.subject {
        Some(value) => normalize_memory_subject_pub(Some(value))?,
        None => existing.subject.clone(),
    };
    let edited = content != existing.draft_content
        || kind != existing.kind
        || subject != existing.subject;
    let origin = if edited {
        SceneMemoryOrigin::UserConfirmed
    } else {
        SceneMemoryOrigin::AiConfirmed
    };

    if should_skip_candidate(
        connection,
        &existing.session_id,
        &existing.source_assistant_message_id,
        &content,
        Some(&existing.id),
    )? {
        return Err(AppError::Validation(
            "a matching memory already exists for this source (including deleted)".to_string(),
        ));
    }

    let now = utc_now_iso();
    let memory = SceneMemory {
        id: Uuid::new_v4().to_string(),
        session_id: existing.session_id.clone(),
        kind,
        content,
        subject,
        source_assistant_message_id: existing.source_assistant_message_id.clone(),
        source_response_group_id: existing.source_response_group_id.clone(),
        source_user_message_id: existing.source_user_message_id.clone(),
        origin,
        user_deleted: false,
        created_at: now.clone(),
        updated_at: now.clone(),
    };

    let tx = connection.unchecked_transaction()?;
    let still = repository::get_candidate_by_id(&tx, &existing.id)?.ok_or_else(|| {
        AppError::NotFound(format!("scene memory candidate not found: {}", existing.id))
    })?;
    if still.status != SceneMemoryCandidateStatus::Pending {
        return Err(AppError::Validation(
            "candidate is no longer pending".to_string(),
        ));
    }
    repository::insert_scene_memory(&tx, &memory)?;
    repository::update_candidate_status(
        &tx,
        &existing.id,
        SceneMemoryCandidateStatus::Confirmed,
        &now,
    )?;
    tx.commit()?;
    Ok(memory)
}

pub fn dismiss_candidate(connection: &Connection, id: &str) -> Result<(), AppError> {
    let existing = repository::get_candidate_by_id(connection, id)?.ok_or_else(|| {
        AppError::NotFound(format!("scene memory candidate not found: {id}"))
    })?;
    if existing.status != SceneMemoryCandidateStatus::Pending {
        return Err(AppError::Validation(
            "only pending candidates can be dismissed".to_string(),
        ));
    }
    let session = service::require_session(connection, &existing.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    service::require_active_session(&session)?;
    repository::update_candidate_status(
        connection,
        id,
        SceneMemoryCandidateStatus::Dismissed,
        &utc_now_iso(),
    )?;
    Ok(())
}

pub fn list_extractions_for_session(
    connection: &Connection,
    session_id: &str,
) -> Result<Vec<SceneMemoryExtraction>, AppError> {
    let session = service::require_session(connection, session_id)?;
    project_guard::require_existing_project(connection, &session.project_id)?;
    if !session.mode.supports_memory() {
        return Err(AppError::Validation(
            "session memory extractions require a Roleplay or Scene session".to_string(),
        ));
    }
    repository::list_extractions_by_session(connection, session_id)
}

fn candidate_timeline_flags(
    connection: &Connection,
    candidate: &SceneMemoryCandidate,
) -> Result<(bool, Option<i64>), AppError> {
    let Some(source) =
        repository::get_message_by_id(connection, &candidate.source_assistant_message_id)?
    else {
        return Ok((false, None));
    };
    let on_active = source.session_id == candidate.session_id
        && source.speaker == SimulationSpeaker::Assistant
        && source.status == SimulationMessageStatus::Complete
        && source.is_active_version
        && source.response_group_id == candidate.source_response_group_id;
    Ok((on_active, Some(source.version_index)))
}

/// Prepare + spawn a manual retry for a failed (or missing) extraction.
pub fn retry_extraction(
    db_path: &Path,
    connection: &Connection,
    credentials: &impl CredentialPort,
    session_id: &str,
    source_assistant_message_id: &str,
    global_default: SimulationGlobalMemoryMode,
) -> Result<SceneMemoryExtraction, AppError> {
    let session = service::require_session(connection, session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    service::require_active_session(&session)?;
    if !session.mode.supports_memory() {
        return Err(AppError::Validation(
            "session memory extraction requires a Roleplay or Scene session".to_string(),
        ));
    }
    let effective = resolve_effective_memory_mode(session.memory_mode, global_default);
    if !effective.allows_extraction() {
        return Err(AppError::Validation(
            "memory extraction is disabled for this session mode".to_string(),
        ));
    }
    let source = repository::get_message_by_id(connection, source_assistant_message_id)?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "simulation message not found: {source_assistant_message_id}"
            ))
        })?;
    if source.session_id != session.id
        || source.speaker != SimulationSpeaker::Assistant
        || source.status != SimulationMessageStatus::Complete
    {
        return Err(AppError::Validation(
            "retry requires a complete assistant message in this session".to_string(),
        ));
    }
    if let Some(row) = repository::get_extraction_by_source(
        connection,
        &session.id,
        source_assistant_message_id,
    )? {
        if row.status == SceneMemoryExtractionStatus::Completed {
            return Ok(row);
        }
        if matches!(
            row.status,
            SceneMemoryExtractionStatus::Pending | SceneMemoryExtractionStatus::Running
        ) {
            if is_source_inflight(source_assistant_message_id) {
                return Err(AppError::Validation(
                    "scene memory extraction is already running for this source".to_string(),
                ));
            }
            // Stale DB status without a live worker — allow force retry below.
        }
    }

    let provider = ai_provider_config_service::get_enabled_provider_config(connection)?
        .ok_or_else(|| AppError::Validation("no AI provider is enabled".to_string()))?;
    let api_key = credentials
        .get(&provider.id)
        .map_err(map_credential_error)?
        .filter(|k| !k.trim().is_empty())
        .ok_or_else(|| {
            AppError::Validation("API key is not configured for the enabled provider".to_string())
        })?;
    let model = session
        .provider_model
        .clone()
        .filter(|m| !m.trim().is_empty())
        .unwrap_or_else(|| provider.model.clone());

    let job = ExtractionJobRequest {
        db_path: db_path.to_path_buf(),
        session_id: session.id,
        source_assistant_message_id: source.id.clone(),
        source_response_group_id: source.response_group_id.clone(),
        effective_mode: effective,
        story_length: session.story_length,
        provider,
        model,
        api_key,
        force_retry: true,
    };
    if is_source_inflight(&job.source_assistant_message_id) {
        return Err(AppError::Validation(
            "scene memory extraction is already running for this source".to_string(),
        ));
    }
    spawn_extraction_job(job);
    // Return a pending-looking snapshot if present, else synthesize running status for UI.
    if let Some(row) = repository::get_extraction_by_source(
        connection,
        session_id,
        source_assistant_message_id,
    )? {
        return Ok(row);
    }
    Ok(SceneMemoryExtraction {
        id: String::new(),
        session_id: session_id.to_string(),
        source_assistant_message_id: source_assistant_message_id.to_string(),
        source_response_group_id: source.response_group_id,
        status: SceneMemoryExtractionStatus::Pending,
        effective_mode: effective,
        error_code: None,
        created_count: 0,
        created_at: utc_now_iso(),
        updated_at: utc_now_iso(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::models::{CreateKnowledgeEntryInput, CreateProjectInput, ProjectStatus};
    use crate::services::{knowledge_entry_service, knowledge_type_service, project_service};
    use crate::simulation::models::{
        CreateSimulationSessionInput, SceneConfig,
        UpdateSceneMemoryInput, UpdateSimulationSessionInput,
    };
    use std::path::PathBuf;
    use std::sync::Mutex;

    struct FixedChat {
        body: String,
        fail: bool,
        last: Mutex<Option<ChatCompletionRequest>>,
    }

    impl FixedChat {
        fn ok(body: impl Into<String>) -> Self {
            Self {
                body: body.into(),
                fail: false,
                last: Mutex::new(None),
            }
        }

        fn fail_chat() -> Self {
            Self {
                body: String::new(),
                fail: true,
                last: Mutex::new(None),
            }
        }

        fn last_system(&self) -> String {
            self.last
                .lock()
                .expect("lock")
                .as_ref()
                .expect("request")
                .messages
                .first()
                .expect("system")
                .content
                .clone()
        }
    }

    impl ChatCompletionsClient for FixedChat {
        fn complete(
            &self,
            request: &ChatCompletionRequest,
        ) -> Result<crate::ai::openai_compatible::ChatCompletionResult, AppError> {
            *self.last.lock().expect("lock") = Some(ChatCompletionRequest {
                base_url: request.base_url.clone(),
                model: request.model.clone(),
                api_key: request.api_key.clone(),
                messages: request.messages.clone(),
                temperature: request.temperature,
                max_tokens: request.max_tokens,
            });
            if self.fail {
                return Err(AppError::AiProtocol);
            }
            Ok(crate::ai::openai_compatible::ChatCompletionResult {
                content: self.body.clone(),
                finish_reason: Some("stop".to_string()),
            })
        }
    }

    fn setup() -> rusqlite::Connection {
        db::open_memory_migrated().expect("migrated")
    }

    fn seed_scene(connection: &rusqlite::Connection) -> String {
        let project_id = project_service::create_project(
            connection,
            CreateProjectInput {
                name: "Extract".to_string(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .expect("project")
        .id;
        let type_id = knowledge_type_service::require_type_id_by_name(
            connection,
            &project_id,
            "Character",
        )
        .expect("type");
        let entry = knowledge_entry_service::create_knowledge_entry(
            connection,
            CreateKnowledgeEntryInput {
                project_id: project_id.clone(),
                type_id,
                name: "Hero".to_string(),
                summary: Some(String::new()),
                content: Some(String::new()),
                custom_fields: Some("{}".to_string()),
            },
        )
        .expect("entry");
        service::create_session(
            connection,
            CreateSimulationSessionInput {
                project_id,
                mode: SimulationMode::Scene,
                title: "S".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: Some(SceneConfig::default()),
                memory_mode: Some(SimulationMemoryMode::Hybrid),
                story_length: None,
                participant_entry_ids: Some(vec![entry.id]),
                provider_model: None,
            },
        )
        .expect("session")
        .id
    }

    fn seed_roleplay(connection: &rusqlite::Connection) -> String {
        let project_id = project_service::create_project(
            connection,
            CreateProjectInput {
                name: "RP".to_string(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .expect("project")
        .id;
        let type_id = knowledge_type_service::require_type_id_by_name(
            connection,
            &project_id,
            "Character",
        )
        .expect("type");
        let entry = knowledge_entry_service::create_knowledge_entry(
            connection,
            CreateKnowledgeEntryInput {
                project_id: project_id.clone(),
                type_id,
                name: "Ada".to_string(),
                summary: Some(String::new()),
                content: Some(String::new()),
                custom_fields: Some("{}".to_string()),
            },
        )
        .expect("entry");
        service::create_session(
            connection,
            CreateSimulationSessionInput {
                project_id,
                mode: SimulationMode::Roleplay,
                title: "RP".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                story_length: None,
                participant_entry_ids: Some(vec![entry.id]),
                provider_model: None,
            },
        )
        .expect("session")
        .id
    }

    fn insert_assistant(
        connection: &rusqlite::Connection,
        session_id: &str,
        content: &str,
    ) -> SimulationMessage {
        let now = utc_now_iso();
        let user_id = Uuid::new_v4().to_string();
        let assistant_id = Uuid::new_v4().to_string();
        let seq: i64 = connection
            .query_row(
                "SELECT COALESCE(MAX(seq), -1) + 1 FROM simulation_messages WHERE session_id = ?1",
                [session_id],
                |row| row.get(0),
            )
            .expect("seq");
        connection
            .execute(
                "INSERT INTO simulation_messages (
                    id, session_id, parent_message_id, seq, speaker, participant_id, content, status,
                    response_group_id, version_index, is_active_version, created_at, updated_at
                 ) VALUES (?1, ?2, NULL, ?3, 'user', NULL, 'go', 'complete', ?1, 1, 1, ?4, ?4)",
                rusqlite::params![user_id, session_id, seq, now],
            )
            .expect("user");
        connection
            .execute(
                "INSERT INTO simulation_messages (
                    id, session_id, parent_message_id, seq, speaker, participant_id, content, status,
                    response_group_id, version_index, is_active_version, created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, 'assistant', NULL, ?5, 'complete', ?1, 1, 1, ?6, ?6)",
                rusqlite::params![assistant_id, session_id, user_id, seq + 1, content, now],
            )
            .expect("assistant");
        repository::get_message_by_id(connection, &assistant_id)
            .expect("get")
            .expect("row")
    }

    fn provider() -> AiProviderConfig {
        AiProviderConfig {
            id: "p1".to_string(),
            display_name: "test".to_string(),
            base_url: "https://example.test".to_string(),
            model: "m".to_string(),
            enabled: true,
            supports_tools: false,
            supports_transcription: false,
            transcription_model: String::new(),
            created_at: "t".to_string(),
            updated_at: "t".to_string(),
        }
    }

    fn test_job(
        session_id: &str,
        assistant: &SimulationMessage,
        mode: SimulationEffectiveMemoryMode,
        length: SimulationStoryLength,
    ) -> ExtractionJobRequest {
        ExtractionJobRequest {
            db_path: PathBuf::from(":memory:"),
            session_id: session_id.to_string(),
            source_assistant_message_id: assistant.id.clone(),
            source_response_group_id: assistant.response_group_id.clone(),
            effective_mode: mode,
            story_length: length,
            provider: provider(),
            model: "m".to_string(),
            api_key: "k".to_string(),
            force_retry: false,
        }
    }

    #[test]
    fn parse_rejects_invalid_json() {
        assert!(parse_extraction_json("not json", 8).is_err());
        assert!(parse_extraction_json(
            "{\"memories\":[{\"kind\":\"nope\",\"content\":\"x\"}]}",
            8
        )
        .unwrap()
        .is_empty());
    }

    #[test]
    fn hybrid_writes_candidates_not_memories() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant = insert_assistant(&connection, &session_id, "Hero finds a bronze key.");
        let chat = FixedChat::ok(
            r#"{"memories":[{"kind":"object","content":"Hero obtained the bronze key","subject":"Hero"}]}"#,
        );
        let job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Hybrid,
            SimulationStoryLength::Medium,
        );
        let result = run_extraction_on_connection(&connection, &job, &chat).expect("extract");
        assert_eq!(result.status, SceneMemoryExtractionStatus::Completed);
        assert_eq!(result.created_count, 1);
        assert!(memory::load_injectable_memories(
            &connection,
            SimulationMode::Scene,
            &session_id,
            SimulationMemoryMode::Hybrid,
            SimulationGlobalMemoryMode::Hybrid,
        )
        .expect("inj")
        .is_empty());
        let candidates = list_candidates(
            &connection,
            ListSceneMemoryCandidatesInput {
                session_id: session_id.clone(),
                include_inactive_timeline: false,
            },
        )
        .expect("list");
        assert_eq!(candidates.len(), 1);
        let confirmed = confirm_candidate(
            &connection,
            ConfirmSceneMemoryCandidateInput {
                id: candidates[0].candidate.id.clone(),
                kind: None,
                content: None,
                subject: None,
            },
        )
        .expect("confirm");
        assert_eq!(confirmed.origin, SceneMemoryOrigin::AiConfirmed);
    }

    #[test]
    fn auto_writes_formal_memories() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant =
            insert_assistant(&connection, &session_id, "They decide to wait until dawn.");
        let chat = FixedChat::ok(
            r#"{"memories":[{"kind":"decision","content":"The party will wait until dawn","subject":null}]}"#,
        );
        let job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Medium,
        );
        run_extraction_on_connection(&connection, &job, &chat).expect("extract");
        assert_eq!(
            repository::list_scene_memories_by_session(&connection, &session_id)
                .expect("mem")
                .len(),
            1
        );
    }

    #[test]
    fn empty_result_marks_completed_and_second_run_skips() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant = insert_assistant(&connection, &session_id, "Nothing lasting.");
        let chat = FixedChat::ok(r#"{"memories":[]}"#);
        let job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Medium,
        );
        let first = run_extraction_on_connection(&connection, &job, &chat).expect("first");
        assert_eq!(first.status, SceneMemoryExtractionStatus::Completed);
        assert_eq!(first.created_count, 0);
        let second =
            run_extraction_on_connection(&connection, &job, &FixedChat::fail_chat()).expect("skip");
        assert_eq!(second.id, first.id);
        assert_eq!(second.status, SceneMemoryExtractionStatus::Completed);
    }

    #[test]
    fn tombstone_blocks_reextract() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant = insert_assistant(&connection, &session_id, "Hero gets the key.");
        let chat = FixedChat::ok(
            r#"{"memories":[{"kind":"object","content":"Hero has the key","subject":"Hero"}]}"#,
        );
        let job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Medium,
        );
        run_extraction_on_connection(&connection, &job, &chat).expect("first");
        let memories = memory::load_injectable_memories(
            &connection,
            SimulationMode::Scene,
            &session_id,
            SimulationMemoryMode::Auto,
            SimulationGlobalMemoryMode::Auto,
        )
        .expect("list");
        memory::soft_delete_memory(&connection, &memories[0].id).expect("delete");
        let mut row = repository::get_extraction_by_source(&connection, &session_id, &assistant.id)
            .expect("get")
            .expect("row");
        row.status = SceneMemoryExtractionStatus::Failed;
        row.updated_at = utc_now_iso();
        repository::update_extraction(&connection, &row).expect("mark failed");
        let mut retry = job.clone();
        retry.force_retry = true;
        run_extraction_on_connection(&connection, &retry, &chat).expect("retry");
        assert!(memory::load_injectable_memories(
            &connection,
            SimulationMode::Scene,
            &session_id,
            SimulationMemoryMode::Auto,
            SimulationGlobalMemoryMode::Auto,
        )
        .expect("inj")
        .is_empty());
        let tombstones =
            repository::list_scene_memories_for_source(&connection, &session_id, &assistant.id)
                .expect("all");
        assert_eq!(tombstones.len(), 1);
        assert!(tombstones[0].user_deleted);
    }

    #[test]
    fn invalid_provider_response_fails_without_writes() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant = insert_assistant(&connection, &session_id, "Broken.");
        let chat = FixedChat::ok("sorry I cannot");
        let job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Medium,
        );
        assert!(run_extraction_on_connection(&connection, &job, &chat).is_err());
        assert!(
            repository::list_scene_memories_by_session(&connection, &session_id)
                .expect("mem")
                .is_empty()
        );
    }

    #[test]
    fn off_mode_rejects_extraction() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant = insert_assistant(&connection, &session_id, "Off.");
        let chat = FixedChat::ok(
            r#"{"memories":[{"kind":"decision","content":"They will leave at midnight","subject":null}]}"#,
        );
        let job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Off,
            SimulationStoryLength::Medium,
        );
        let err = run_extraction_on_connection(&connection, &job, &chat).expect_err("off");
        assert!(err.to_string().contains("disabled"));
    }

    #[test]
    fn roleplay_allows_extraction() {
        let connection = setup();
        let session_id = seed_roleplay(&connection);
        let assistant = insert_assistant(&connection, &session_id, "Hi.");
        let chat = FixedChat::ok(
            r#"{"memories":[{"kind":"event","content":"Hero arrived at the tavern","subject":"Hero"}]}"#,
        );
        let job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Short,
        );
        let extraction =
            run_extraction_on_connection(&connection, &job, &chat).expect("rp extract");
        assert_eq!(extraction.status, SceneMemoryExtractionStatus::Completed);
        let memories = repository::list_scene_memories_by_session(&connection, &session_id)
            .expect("mem");
        assert_eq!(memories.len(), 1);
        assert_eq!(memories[0].content, "Hero arrived at the tavern");
    }

    #[test]
    fn user_edited_memory_not_overwritten_on_retry() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant = insert_assistant(&connection, &session_id, "Key scene.");
        let original = "Hero obtained the bronze key";
        let chat = FixedChat::ok(format!(
            r#"{{"memories":[{{"kind":"object","content":"{original}","subject":"Hero"}}]}}"#
        ));
        let job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Medium,
        );
        run_extraction_on_connection(&connection, &job, &chat).expect("first");
        let memories = repository::list_scene_memories_by_session(&connection, &session_id)
            .expect("mem");
        memory::update_memory(
            &connection,
            UpdateSceneMemoryInput {
                id: memories[0].id.clone(),
                kind: SceneMemoryKind::Object,
                content: "Hero carefully hid the bronze key".to_string(),
                subject: Some("Hero".to_string()),
            },
        )
        .expect("edit");
        let mut row = repository::get_extraction_by_source(&connection, &session_id, &assistant.id)
            .expect("get")
            .expect("row");
        row.status = SceneMemoryExtractionStatus::Failed;
        row.updated_at = utc_now_iso();
        repository::update_extraction(&connection, &row).expect("mark failed");
        let mut retry = job.clone();
        retry.force_retry = true;
        run_extraction_on_connection(&connection, &retry, &chat).expect("retry");
        let after = repository::list_scene_memories_by_session(&connection, &session_id)
            .expect("mem2");
        let edited = after
            .iter()
            .find(|m| m.id == memories[0].id)
            .expect("edited row kept");
        assert_eq!(edited.content, "Hero carefully hid the bronze key");
        assert_eq!(edited.origin, SceneMemoryOrigin::UserEdited);
    }

    #[test]
    fn inactive_source_memories_not_injected() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant = insert_assistant(&connection, &session_id, "Door opens.");
        let chat = FixedChat::ok(
            r#"{"memories":[{"kind":"event","content":"The iron door opened","subject":null}]}"#,
        );
        let job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Medium,
        );
        run_extraction_on_connection(&connection, &job, &chat).expect("extract");
        connection
            .execute(
                "UPDATE simulation_messages SET is_active_version = 0 WHERE id = ?1",
                [&assistant.id],
            )
            .expect("inactive");
        let injectable = memory::load_injectable_memories(
            &connection,
            SimulationMode::Scene,
            &session_id,
            SimulationMemoryMode::Auto,
            SimulationGlobalMemoryMode::Auto,
        )
        .expect("inj");
        assert!(injectable.is_empty());
    }

    #[test]
    fn startup_recovery_marks_running_interrupted_and_preserves_completed() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant = insert_assistant(&connection, &session_id, "Hero finds a coin.");
        let now = utc_now_iso();
        let running = SceneMemoryExtraction {
            id: Uuid::new_v4().to_string(),
            session_id: session_id.clone(),
            source_assistant_message_id: assistant.id.clone(),
            source_response_group_id: assistant.response_group_id.clone(),
            status: SceneMemoryExtractionStatus::Running,
            effective_mode: SimulationEffectiveMemoryMode::Auto,
            error_code: None,
            created_count: 0,
            created_at: now.clone(),
            updated_at: now.clone(),
        };
        repository::insert_extraction(&connection, &running).expect("insert running");
        let other_assistant = insert_assistant(&connection, &session_id, "Done turn.");
        let completed = SceneMemoryExtraction {
            id: Uuid::new_v4().to_string(),
            session_id: session_id.clone(),
            source_assistant_message_id: other_assistant.id.clone(),
            source_response_group_id: other_assistant.response_group_id.clone(),
            status: SceneMemoryExtractionStatus::Completed,
            effective_mode: SimulationEffectiveMemoryMode::Hybrid,
            error_code: None,
            created_count: 2,
            created_at: now.clone(),
            updated_at: now,
        };
        repository::insert_extraction(&connection, &completed).expect("insert completed");
        let changed =
            repository::fail_stale_extractions(&connection, &utc_now_iso()).expect("recover");
        assert_eq!(changed, 1);
        let recovered =
            repository::get_extraction_by_source(&connection, &session_id, &assistant.id)
                .expect("get")
                .expect("row");
        assert_eq!(recovered.status, SceneMemoryExtractionStatus::Failed);
        assert_eq!(recovered.error_code.as_deref(), Some("INTERRUPTED"));
        let kept = repository::get_extraction_by_source(
            &connection,
            &session_id,
            &other_assistant.id,
        )
        .expect("get2")
        .expect("row2");
        assert_eq!(kept.status, SceneMemoryExtractionStatus::Completed);
        assert_eq!(kept.created_count, 2);
    }

    #[test]
    fn recovery_then_retry_completes_without_duplicate_memories() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant =
            insert_assistant(&connection, &session_id, "Hero obtains the bronze key.");
        let chat = FixedChat::ok(
            r#"{"memories":[{"kind":"object","content":"Hero obtained the bronze key","subject":"Hero"}]}"#,
        );
        let job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Medium,
        );
        run_extraction_on_connection(&connection, &job, &chat).expect("first");
        let mut row = repository::get_extraction_by_source(&connection, &session_id, &assistant.id)
            .expect("get")
            .expect("row");
        row.status = SceneMemoryExtractionStatus::Running;
        row.error_code = None;
        row.updated_at = utc_now_iso();
        repository::update_extraction(&connection, &row).expect("stale running");
        repository::fail_stale_extractions(&connection, &utc_now_iso()).expect("recover");
        let mut retry = job.clone();
        retry.force_retry = true;
        let finished = run_extraction_on_connection(&connection, &retry, &chat).expect("retry");
        assert_eq!(finished.status, SceneMemoryExtractionStatus::Completed);
        assert_eq!(
            repository::list_scene_memories_by_session(&connection, &session_id)
                .expect("mem2")
                .len(),
            1
        );
    }

    #[test]
    fn real_inflight_blocks_duplicate_schedule() {
        let source = "assistant-inflight-1";
        assert!(try_mark_source_inflight(source));
        assert!(is_source_inflight(source));
        assert!(!try_mark_source_inflight(source));
        clear_source_inflight(source);
        assert!(!is_source_inflight(source));
        assert!(try_mark_source_inflight(source));
        clear_source_inflight(source);
    }

    #[test]
    fn worker_panic_cleanup_allows_retry() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant = insert_assistant(&connection, &session_id, "Panic path.");
        let now = utc_now_iso();
        let running = SceneMemoryExtraction {
            id: Uuid::new_v4().to_string(),
            session_id: session_id.clone(),
            source_assistant_message_id: assistant.id.clone(),
            source_response_group_id: assistant.response_group_id.clone(),
            status: SceneMemoryExtractionStatus::Running,
            effective_mode: SimulationEffectiveMemoryMode::Auto,
            error_code: None,
            created_count: 0,
            created_at: now.clone(),
            updated_at: now,
        };
        repository::insert_extraction(&connection, &running).expect("insert");
        assert!(try_mark_source_inflight(&assistant.id));
        clear_source_inflight(&assistant.id);
        let changed = repository::fail_running_extraction_for_source(
            &connection,
            &session_id,
            &assistant.id,
            "WORKER_PANIC",
            &utc_now_iso(),
        )
        .expect("mark panic");
        assert_eq!(changed, 1);
        let chat = FixedChat::ok(
            r#"{"memories":[{"kind":"fact","content":"The hall is sealed","subject":null}]}"#,
        );
        let mut job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Medium,
        );
        job.force_retry = true;
        let finished = run_extraction_on_connection(&connection, &job, &chat).expect("retry");
        assert_eq!(finished.status, SceneMemoryExtractionStatus::Completed);
        assert_eq!(
            repository::list_scene_memories_by_session(&connection, &session_id)
                .expect("mem")
                .len(),
            1
        );
    }

    #[test]
    fn strategy_for_tiers_match_spec_and_medium_prompt_locked() {
        let short = strategy_for(SimulationStoryLength::Short);
        assert_eq!(short.max_items, 4);
        assert!(short.system_prompt.contains("Short-story mode"));
        assert!(short.system_prompt.contains("Max 4 items"));

        let medium = strategy_for(SimulationStoryLength::Medium);
        assert_eq!(medium.max_items, 8);
        assert_eq!(medium.system_prompt, MEDIUM_SYSTEM_PROMPT);
        assert!(!medium.system_prompt.contains("Short-story mode"));
        assert!(!medium.system_prompt.contains("Long-story mode"));

        let long = strategy_for(SimulationStoryLength::Long);
        assert_eq!(long.max_items, 8);
        assert!(long.system_prompt.contains("Long-story mode"));
        assert!(long.system_prompt.contains("ongoing plot state"));

        let unlimited = strategy_for(SimulationStoryLength::Unlimited);
        assert_eq!(unlimited.max_items, long.max_items);
        assert_eq!(unlimited.system_prompt, long.system_prompt);
    }

    #[test]
    fn short_rust_enforces_max_four_items_auto_and_hybrid() {
        let payload = r#"{"memories":[
            {"kind":"fact","content":"Ada is wounded in the left arm","subject":"Ada"},
            {"kind":"object","content":"Ada took the bronze key","subject":"Ada"},
            {"kind":"event","content":"The vault door sealed behind them","subject":null},
            {"kind":"decision","content":"They will wait until dawn","subject":null},
            {"kind":"fact","content":"Bob knows about the tunnel","subject":"Bob"},
            {"kind":"event","content":"Rain began over the harbor","subject":null}
        ]}"#;
        let parsed = parse_extraction_json(
            payload,
            strategy_for(SimulationStoryLength::Short).max_items,
        )
        .expect("parse");
        assert_eq!(parsed.len(), 4);

        for mode in [
            SimulationEffectiveMemoryMode::Auto,
            SimulationEffectiveMemoryMode::Hybrid,
        ] {
            let connection = setup();
            let session_id = seed_scene(&connection);
            let assistant = insert_assistant(&connection, &session_id, "Busy beat.");
            let chat = FixedChat::ok(payload);
            let job = test_job(&session_id, &assistant, mode, SimulationStoryLength::Short);
            let result = run_extraction_on_connection(&connection, &job, &chat).expect("run");
            assert_eq!(result.created_count, 4);
            assert_eq!(
                chat.last_system(),
                strategy_for(SimulationStoryLength::Short).system_prompt
            );
        }
    }

    #[test]
    fn long_prompt_uses_continuity_guidance() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant = insert_assistant(&connection, &session_id, "Long beat.");
        let chat = FixedChat::ok(
            r#"{"memories":[{"kind":"fact","content":"The siege continues into the third night","subject":null}]}"#,
        );
        let job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Long,
        );
        run_extraction_on_connection(&connection, &job, &chat).expect("run");
        assert_eq!(
            chat.last_system(),
            strategy_for(SimulationStoryLength::Long).system_prompt
        );
        assert!(chat.last_system().contains("ongoing plot state"));
    }

    #[test]
    fn medium_job_uses_locked_legacy_prompt() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant = insert_assistant(&connection, &session_id, "Medium beat.");
        let chat = FixedChat::ok(r#"{"memories":[]}"#);
        let job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Medium,
        );
        run_extraction_on_connection(&connection, &job, &chat).expect("run");
        assert_eq!(chat.last_system(), MEDIUM_SYSTEM_PROMPT);
    }

    #[test]
    fn job_snapshot_ignores_later_story_length_change() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let assistant = insert_assistant(&connection, &session_id, "Snapshot beat.");
        service::update_session(
            &connection,
            UpdateSimulationSessionInput {
                id: session_id.clone(),
                title: "S".to_string(),
                scene_brief: Some(String::new()),
                session_instructions: Some(String::new()),
                scene_config: Some(SceneConfig::default()),
                memory_mode: None,
                story_length: Some(SimulationStoryLength::Long),
                provider_model: None,
            },
        )
        .expect("upgrade");
        let chat = FixedChat::ok(
            r#"{"memories":[{"kind":"fact","content":"Kept under short policy","subject":null}]}"#,
        );
        let job = test_job(
            &session_id,
            &assistant,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Short,
        );
        run_extraction_on_connection(&connection, &job, &chat).expect("run");
        assert!(chat.last_system().contains("Short-story mode"));
        assert!(!chat.last_system().contains("Long-story mode"));
    }

    #[test]
    fn next_job_uses_updated_story_length() {
        let connection = setup();
        let session_id = seed_scene(&connection);
        let a1 = insert_assistant(&connection, &session_id, "First.");
        let chat1 = FixedChat::ok(r#"{"memories":[]}"#);
        let job1 = test_job(
            &session_id,
            &a1,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Medium,
        );
        run_extraction_on_connection(&connection, &job1, &chat1).expect("medium");
        assert_eq!(chat1.last_system(), MEDIUM_SYSTEM_PROMPT);

        let a2 = insert_assistant(&connection, &session_id, "Second.");
        let chat2 = FixedChat::ok(r#"{"memories":[]}"#);
        let job2 = test_job(
            &session_id,
            &a2,
            SimulationEffectiveMemoryMode::Auto,
            SimulationStoryLength::Long,
        );
        run_extraction_on_connection(&connection, &job2, &chat2).expect("long");
        assert!(chat2.last_system().contains("Long-story mode"));
    }
}
