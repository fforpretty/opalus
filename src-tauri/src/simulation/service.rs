use std::collections::HashMap;

use rusqlite::Connection;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::KnowledgeEntry;
use crate::services::{
    knowledge_entry_service, knowledge_type_service, project_guard, project_service,
};
use crate::simulation::models::{
    CreateSimulationMessageInput, CreateSimulationParticipantInput, CreateSimulationSessionInput,
    ListSimulationCharacterCandidatesInput, ParticipantSnapshot, SceneConfig,
    SimulationCharacterCandidate, SimulationCharacterTypeOption, SimulationMemoryMode,
    SimulationMessage, SimulationMessageStatus, SimulationMode, SimulationParticipant,
    SimulationParticipantRole, SimulationSession, SimulationSessionStatus, SimulationSpeaker,
    SimulationStoryLength, UpdateSimulationMessageInput, UpdateSimulationParticipantInput,
    UpdateSimulationSessionInput, UpsertSimulationUserAvatarInput,
};
use crate::simulation::repository;
use crate::time_util::utc_now_iso;

/// Default recommended type display name for the character picker (not a stable system id).
const PREFERRED_CHARACTER_TYPE_NAME: &str = "Character";

/// Session-level director instructions (Unicode scalar count).
pub const MAX_SESSION_INSTRUCTIONS_CHARS: usize = 4_000;
/// Per-turn director instructions (Unicode scalar count).
pub const MAX_TURN_INSTRUCTIONS_CHARS: usize = 2_000;

/// Player identity / freeform cast card fields (Unicode scalar count).
pub const MAX_PARTICIPANT_DISPLAY_NAME_CHARS: usize = 200;
pub const MAX_PARTICIPANT_SUMMARY_CHARS: usize = 2_000;
pub const MAX_PARTICIPANT_CONTENT_CHARS: usize = 20_000;
pub const MAX_PARTICIPANT_CUSTOM_FIELDS_CHARS: usize = 20_000;

pub const MAX_SCENE_LOCATION_CHARS: usize = 200;
pub const MAX_SCENE_TIME_CHARS: usize = 200;
pub const MAX_SCENE_ATMOSPHERE_CHARS: usize = 500;
pub const MAX_SCENE_BACKGROUND_CHARS: usize = 4_000;
pub const MAX_SCENE_OBJECTIVE_CHARS: usize = 2_000;
pub const MAX_SCENE_CONFLICT_CHARS: usize = 2_000;
pub const MAX_SCENE_CONSTRAINTS_CHARS: usize = 2_000;

pub fn create_session(
    connection: &Connection,
    input: CreateSimulationSessionInput,
) -> Result<SimulationSession, AppError> {
    project_guard::require_writable_project(connection, &input.project_id)?;
    if input.mode == SimulationMode::Interactive {
        return Err(AppError::Validation(
            "UNSUPPORTED_MODE: interactive simulation is not available yet".to_string(),
        ));
    }
    let title = normalize_required_text(&input.title, "session title")?;
    let scene_brief = input.scene_brief.unwrap_or_default();
    let session_instructions =
        normalize_session_instructions(input.session_instructions.unwrap_or_default())?;
    let scene_config = normalize_scene_config(input.scene_config.unwrap_or_default())?;
    let memory_mode = if input.mode.supports_memory() {
        input.memory_mode.unwrap_or(SimulationMemoryMode::Inherit)
    } else {
        SimulationMemoryMode::Inherit
    };
    let story_length = if input.mode == SimulationMode::Scene {
        input
            .story_length
            .unwrap_or(SimulationStoryLength::DEFAULT)
    } else {
        // Roleplay ignores story_length; store medium for schema consistency.
        SimulationStoryLength::DEFAULT
    };
    let provider_model = normalize_optional_model(input.provider_model)?;
    // Scene may be created with an empty cast; turns still require ≥1 participant.
    let entry_ids = normalize_participant_entry_ids(input.participant_entry_ids)?;
    let now = utc_now_iso();

    let session = SimulationSession {
        id: Uuid::new_v4().to_string(),
        project_id: input.project_id,
        mode: input.mode,
        title,
        status: SimulationSessionStatus::Active,
        scene_brief,
        session_instructions,
        scene_config,
        memory_mode,
        story_length,
        provider_model,
        created_at: now.clone(),
        updated_at: now.clone(),
    };

    let tx = connection.unchecked_transaction()?;
    project_guard::require_writable_project(&tx, &session.project_id)?;
    repository::insert_session(&tx, &session)?;
    for (index, entry_id) in entry_ids.iter().enumerate() {
        let snapshot = build_participant_snapshot(&tx, entry_id)?;
        let participant = SimulationParticipant {
            id: Uuid::new_v4().to_string(),
            session_id: session.id.clone(),
            knowledge_entry_id: Some(entry_id.clone()),
            display_name: snapshot.name.clone(),
            snapshot_json: serialize_snapshot(&snapshot)?,
            snapshot_entry_updated_at: Some(snapshot.updated_at),
            role: SimulationParticipantRole::Npc,
            sort_order: index as i64,
            created_at: now.clone(),
        };
        repository::insert_participant(&tx, &participant).map_err(map_participant_unique_error)?;
    }
    tx.commit()?;
    Ok(session)
}

pub fn list_sessions(
    connection: &Connection,
    project_id: &str,
    include_archived: bool,
) -> Result<Vec<SimulationSession>, AppError> {
    project_guard::require_existing_project(connection, project_id)?;
    repository::list_sessions_by_project(connection, project_id, include_archived)
}

pub fn get_session(
    connection: &Connection,
    id: &str,
) -> Result<SimulationSession, AppError> {
    let session = require_session(connection, id)?;
    project_guard::require_existing_project(connection, &session.project_id)?;
    Ok(session)
}

pub fn update_session(
    connection: &Connection,
    input: UpdateSimulationSessionInput,
) -> Result<SimulationSession, AppError> {
    let existing = require_session(connection, &input.id)?;
    project_guard::require_writable_project(connection, &existing.project_id)?;
    require_active_session(&existing)?;
    let title = normalize_required_text(&input.title, "session title")?;
    let scene_brief = input.scene_brief.unwrap_or(existing.scene_brief);
    let session_instructions = match input.session_instructions {
        Some(value) => normalize_session_instructions(value)?,
        None => existing.session_instructions,
    };
    let scene_config = match input.scene_config {
        Some(value) => normalize_scene_config(value)?,
        None => existing.scene_config.clone(),
    };
    let memory_mode = match input.memory_mode {
        Some(value) if existing.mode.supports_memory() => value,
        Some(_) => {
            return Err(AppError::Validation(
                "memory_mode requires a Roleplay or Scene session".to_string(),
            ));
        }
        None => existing.memory_mode,
    };
    let story_length = match input.story_length {
        Some(value) if existing.mode == SimulationMode::Scene => value,
        Some(_) => {
            return Err(AppError::Validation(
                "story_length can only be set on Scene sessions".to_string(),
            ));
        }
        None => existing.story_length,
    };
    let provider_model = match input.provider_model {
        Some(value) => normalize_optional_model(Some(value))?,
        None => existing.provider_model,
    };

    let session = SimulationSession {
        title,
        scene_brief,
        session_instructions,
        scene_config,
        memory_mode,
        story_length,
        provider_model,
        updated_at: utc_now_iso(),
        ..existing
    };

    let tx = connection.unchecked_transaction()?;
    let still = require_session(&tx, &session.id)?;
    project_guard::require_writable_project(&tx, &still.project_id)?;
    repository::update_session(&tx, &session)?;
    tx.commit()?;
    Ok(session)
}

pub fn archive_session(
    connection: &Connection,
    id: &str,
) -> Result<SimulationSession, AppError> {
    let existing = require_session(connection, id)?;
    project_guard::require_writable_project(connection, &existing.project_id)?;

    let session = SimulationSession {
        status: SimulationSessionStatus::Archived,
        updated_at: utc_now_iso(),
        ..existing
    };

    let tx = connection.unchecked_transaction()?;
    let still = require_session(&tx, id)?;
    project_guard::require_writable_project(&tx, &still.project_id)?;
    repository::update_session(&tx, &session)?;
    tx.commit()?;
    Ok(session)
}

pub fn unarchive_session(
    connection: &Connection,
    id: &str,
) -> Result<SimulationSession, AppError> {
    let existing = require_session(connection, id)?;
    project_guard::require_writable_project(connection, &existing.project_id)?;

    let session = SimulationSession {
        status: SimulationSessionStatus::Active,
        updated_at: utc_now_iso(),
        ..existing
    };

    let tx = connection.unchecked_transaction()?;
    let still = require_session(&tx, id)?;
    project_guard::require_writable_project(&tx, &still.project_id)?;
    repository::update_session(&tx, &session)?;
    tx.commit()?;
    Ok(session)
}

/// Content mutations (turns, cast, message edits) require an active session.
pub fn require_active_session(session: &SimulationSession) -> Result<(), AppError> {
    if session.status == SimulationSessionStatus::Archived {
        return Err(AppError::Validation(
            "SESSION_ARCHIVED: archived simulation sessions are read-only".to_string(),
        ));
    }
    Ok(())
}

/// Scene hard stop: block new generation when active assistant text is at/over the tier cap.
/// Roleplay and `unlimited` are never blocked here.
pub fn require_story_length_room(
    connection: &Connection,
    session: &SimulationSession,
) -> Result<(), AppError> {
    if session.mode != SimulationMode::Scene {
        return Ok(());
    }
    let Some(cap) = session.story_length.generated_char_cap() else {
        return Ok(());
    };
    let used = repository::count_active_complete_assistant_chars(connection, &session.id)?;
    if used >= cap {
        return Err(AppError::Validation(format!(
            "STORY_LENGTH_CAP: generated text reached the {cap} character limit for this story length"
        )));
    }
    Ok(())
}

/// Switch the active assistant version and its linked User / Director input revision.
pub fn set_active_message_version(
    connection: &Connection,
    message_id: &str,
) -> Result<SimulationMessage, AppError> {
    let target = repository::get_message_by_id(connection, message_id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {message_id}"))
    })?;
    let session = require_session(connection, &target.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    require_active_session(&session)?;

    if target.speaker != SimulationSpeaker::Assistant {
        return Err(AppError::Validation(
            "only assistant message versions can be activated".to_string(),
        ));
    }
    if target.status != SimulationMessageStatus::Complete {
        return Err(AppError::Validation(
            "only complete assistant versions can be activated".to_string(),
        ));
    }
    if target.is_active_version {
        // Still sync linked inputs in case flags drifted (pre-1.7 data).
        let now = utc_now_iso();
        let tx = connection.unchecked_transaction()?;
        repository::activate_assistant_timeline(&tx, &target.session_id, &target, &now)?;
        repository::touch_session_updated_at(&tx, &target.session_id, &now)?;
        tx.commit()?;
        return repository::get_message_by_id(connection, message_id)?.ok_or_else(|| {
            AppError::NotFound(format!("simulation message not found: {message_id}"))
        });
    }

    let now = utc_now_iso();
    let tx = connection.unchecked_transaction()?;
    let still = repository::get_message_by_id(&tx, message_id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {message_id}"))
    })?;
    let still_session = require_session(&tx, &still.session_id)?;
    project_guard::require_writable_project(&tx, &still_session.project_id)?;
    require_active_session(&still_session)?;
    if still.speaker != SimulationSpeaker::Assistant
        || still.status != SimulationMessageStatus::Complete
    {
        return Err(AppError::Validation(
            "only complete assistant versions can be activated".to_string(),
        ));
    }
    repository::activate_assistant_timeline(&tx, &still.session_id, &still, &now)?;
    repository::touch_session_updated_at(&tx, &still.session_id, &now)?;
    tx.commit()?;

    repository::get_message_by_id(connection, message_id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {message_id}"))
    })
}

pub fn delete_session(connection: &Connection, id: &str) -> Result<(), AppError> {
    let existing = require_session(connection, id)?;
    project_guard::require_writable_project(connection, &existing.project_id)?;

    let tx = connection.unchecked_transaction()?;
    let still = require_session(&tx, id)?;
    project_guard::require_writable_project(&tx, &still.project_id)?;
    repository::delete_session(&tx, id)?;
    tx.commit()?;
    Ok(())
}

pub fn list_character_types(
    connection: &Connection,
    project_id: &str,
) -> Result<Vec<SimulationCharacterTypeOption>, AppError> {
    let types = knowledge_type_service::list_knowledge_types(connection, project_id)?;
    Ok(types
        .into_iter()
        .map(|knowledge_type| SimulationCharacterTypeOption {
            is_preferred: knowledge_type.name == PREFERRED_CHARACTER_TYPE_NAME,
            id: knowledge_type.id,
            name: knowledge_type.name,
            description: knowledge_type.description,
        })
        .collect())
}

pub fn list_character_candidates(
    connection: &Connection,
    input: ListSimulationCharacterCandidatesInput,
) -> Result<Vec<SimulationCharacterCandidate>, AppError> {
    let query = input
        .query
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(|v| v.to_lowercase());

    if input.library {
        let project_filter = input
            .project_id
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty());
        if let Some(project_id) = project_filter {
            project_guard::require_existing_project(connection, project_id)?;
        }
        let type_name = input
            .type_name
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .unwrap_or(PREFERRED_CHARACTER_TYPE_NAME);
        let rows = knowledge_entry_service::list_library_knowledge_entries(
            connection,
            crate::models::ListLibraryKnowledgeEntriesInput {
                project_id: project_filter.map(|value| value.to_string()),
                type_name: Some(type_name.to_string()),
                query: None,
            },
        )?;
        let mut candidates = Vec::new();
        for row in rows {
            if let Some(ref needle) = query {
                if !row.name.to_lowercase().contains(needle) {
                    continue;
                }
            }
            candidates.push(SimulationCharacterCandidate {
                entry_id: row.id,
                project_id: row.project_id,
                project_name: row.project_name,
                name: row.name,
                summary: row.summary,
                type_id: row.type_id,
                type_name: row.type_name,
                updated_at: row.updated_at,
            });
        }
        return Ok(candidates);
    }

    let project_id = input
        .project_id
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| {
            AppError::Validation(
                "project_id is required when listing project character candidates".to_string(),
            )
        })?;
    project_guard::require_existing_project(connection, project_id)?;

    let types = knowledge_type_service::list_knowledge_types(connection, project_id)?;
    let type_names: HashMap<String, String> = types
        .iter()
        .map(|t| (t.id.clone(), t.name.clone()))
        .collect();

    let preferred_type_id = types
        .iter()
        .find(|t| t.name == PREFERRED_CHARACTER_TYPE_NAME)
        .map(|t| t.id.clone());

    let filter_type_id = match input.type_id.as_deref().map(str::trim).filter(|v| !v.is_empty()) {
        Some(type_id) => {
            knowledge_entry_service::resolve_usable_type(connection, project_id, type_id)?;
            Some(type_id.to_string())
        }
        None => preferred_type_id,
    };

    let entries = knowledge_entry_service::list_knowledge_entries(
        connection,
        project_id,
        filter_type_id.as_deref(),
        None,
    )?;

    let project = project_service::get_project(connection, project_id)?;
    let mut candidates = Vec::new();
    for entry in entries {
        if let Some(ref needle) = query {
            if !entry.name.to_lowercase().contains(needle) {
                continue;
            }
        }
        let type_name = type_names
            .get(&entry.type_id)
            .cloned()
            .unwrap_or_else(|| "Unknown".to_string());
        candidates.push(SimulationCharacterCandidate {
            entry_id: entry.id,
            project_id: project_id.to_string(),
            project_name: project.name.clone(),
            name: entry.name,
            summary: entry.summary,
            type_id: entry.type_id,
            type_name,
            updated_at: entry.updated_at,
        });
    }
    Ok(candidates)
}

pub fn list_participants(
    connection: &Connection,
    session_id: &str,
) -> Result<Vec<SimulationParticipant>, AppError> {
    let session = require_session(connection, session_id)?;
    project_guard::require_existing_project(connection, &session.project_id)?;
    repository::list_participants_by_session(connection, session_id)
}

pub fn create_participant(
    connection: &Connection,
    input: CreateSimulationParticipantInput,
) -> Result<SimulationParticipant, AppError> {
    let session = require_session(connection, &input.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    require_active_session(&session)?;

    let entry_id = normalize_required_text(&input.knowledge_entry_id, "knowledge_entry_id")?;
    let role = input.role.unwrap_or(SimulationParticipantRole::Npc);
    validate_participant_role_for_session(&session, role)?;
    let sort_order = input.sort_order.unwrap_or(0);
    if sort_order < 0 {
        return Err(AppError::Validation(
            "participant sort_order must be >= 0".to_string(),
        ));
    }
    let display_name_override = match input.display_name {
        Some(raw) => Some(normalize_bounded_text(
            &raw,
            "participant display name",
            MAX_PARTICIPANT_DISPLAY_NAME_CHARS,
            true,
        )?),
        None => None,
    };

    let tx = connection.unchecked_transaction()?;
    let still = require_session(&tx, &session.id)?;
    project_guard::require_writable_project(&tx, &still.project_id)?;

    if role == SimulationParticipantRole::UserAvatar {
        // Replace any existing player identity; forbid reusing an NPC's entry.
        if let Some(existing) =
            repository::get_user_avatar_for_session(&tx, &still.id)?
        {
            if existing.knowledge_entry_id.as_deref() != Some(entry_id.as_str())
                && repository::session_has_entry(&tx, &still.id, &entry_id)?
            {
                return Err(AppError::Validation(
                    "this knowledge entry is already a participant in the session".to_string(),
                ));
            }
            repository::delete_user_avatar_for_session(&tx, &still.id)?;
        } else if repository::session_has_entry(&tx, &still.id, &entry_id)? {
            return Err(AppError::Validation(
                "this knowledge entry is already a participant in the session".to_string(),
            ));
        }
    }

    let snapshot = build_participant_snapshot(&tx, &entry_id)?;
    let display_name = display_name_override.unwrap_or_else(|| snapshot.name.clone());
    let participant = SimulationParticipant {
        id: Uuid::new_v4().to_string(),
        session_id: still.id.clone(),
        knowledge_entry_id: Some(entry_id),
        display_name,
        snapshot_json: serialize_snapshot(&snapshot)?,
        snapshot_entry_updated_at: Some(snapshot.updated_at),
        role,
        sort_order,
        created_at: utc_now_iso(),
    };
    repository::insert_participant(&tx, &participant).map_err(map_participant_unique_error)?;
    repository::touch_session_updated_at(&tx, &still.id, &utc_now_iso())?;
    tx.commit()?;
    Ok(participant)
}

/// Create or replace the Roleplay player identity (`user_avatar`).
pub fn upsert_user_avatar(
    connection: &Connection,
    input: UpsertSimulationUserAvatarInput,
) -> Result<SimulationParticipant, AppError> {
    let session = require_session(connection, &input.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    require_active_session(&session)?;
    if !session.mode.is_roleplay_family() {
        return Err(AppError::Validation(
            "USER_AVATAR_ROLEPLAY_ONLY: player identity is only available in roleplay".to_string(),
        ));
    }

    let entry_id = match input.knowledge_entry_id.as_deref() {
        Some(raw) if !raw.trim().is_empty() => {
            Some(normalize_required_text(raw, "knowledge_entry_id")?)
        }
        _ => None,
    };

    let tx = connection.unchecked_transaction()?;
    let still = require_session(&tx, &session.id)?;
    project_guard::require_writable_project(&tx, &still.project_id)?;

    let (snapshot, knowledge_entry_id, snapshot_entry_updated_at, display_name) =
        if let Some(entry_id) = entry_id {
            if let Some(existing) = repository::get_user_avatar_for_session(&tx, &still.id)? {
                if existing.knowledge_entry_id.as_deref() != Some(entry_id.as_str())
                    && repository::session_has_entry(&tx, &still.id, &entry_id)?
                {
                    return Err(AppError::Validation(
                        "this knowledge entry is already a participant in the session"
                            .to_string(),
                    ));
                }
            } else if repository::session_has_entry(&tx, &still.id, &entry_id)? {
                return Err(AppError::Validation(
                    "this knowledge entry is already a participant in the session".to_string(),
                ));
            }
            let snapshot = build_participant_snapshot(&tx, &entry_id)?;
            let display_name = match input.display_name {
                Some(raw) => normalize_bounded_text(
                    &raw,
                    "participant display name",
                    MAX_PARTICIPANT_DISPLAY_NAME_CHARS,
                    true,
                )?,
                None => snapshot.name.clone(),
            };
            let updated_at = snapshot.updated_at.clone();
            (
                snapshot,
                Some(entry_id),
                Some(updated_at),
                display_name,
            )
        } else {
            let display_name = normalize_bounded_text(
                input.display_name.as_deref().unwrap_or(""),
                "participant display name",
                MAX_PARTICIPANT_DISPLAY_NAME_CHARS,
                true,
            )?;
            let summary = normalize_bounded_text(
                input.summary.as_deref().unwrap_or(""),
                "participant summary",
                MAX_PARTICIPANT_SUMMARY_CHARS,
                false,
            )?;
            let content = normalize_bounded_text(
                input.content.as_deref().unwrap_or(""),
                "participant content",
                MAX_PARTICIPANT_CONTENT_CHARS,
                false,
            )?;
            let custom_fields = normalize_custom_fields_json(
                input.custom_fields.as_deref().unwrap_or(""),
            )?;
            let snapshot =
                freeform_avatar_snapshot(&display_name, &summary, &content, &custom_fields);
            (snapshot, None, None, display_name)
        };

    let existing = repository::get_user_avatar_for_session(&tx, &still.id)?;
    let participant = if let Some(existing) = existing {
        let updated = SimulationParticipant {
            knowledge_entry_id,
            display_name,
            snapshot_json: serialize_snapshot(&snapshot)?,
            snapshot_entry_updated_at,
            ..existing
        };
        repository::update_participant_snapshot(&tx, &updated)?;
        updated
    } else {
        let participant = SimulationParticipant {
            id: Uuid::new_v4().to_string(),
            session_id: still.id.clone(),
            knowledge_entry_id,
            display_name,
            snapshot_json: serialize_snapshot(&snapshot)?,
            snapshot_entry_updated_at,
            role: SimulationParticipantRole::UserAvatar,
            sort_order: 0,
            created_at: utc_now_iso(),
        };
        repository::insert_participant(&tx, &participant).map_err(map_participant_unique_error)?;
        participant
    };

    repository::touch_session_updated_at(&tx, &still.id, &utc_now_iso())?;
    tx.commit()?;
    Ok(participant)
}

/// Edit session-local identity fields. Roleplay `user_avatar` only; does not write Knowledge.
pub fn update_participant(
    connection: &Connection,
    input: UpdateSimulationParticipantInput,
) -> Result<SimulationParticipant, AppError> {
    let existing = repository::get_participant_by_id(connection, &input.id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation participant not found: {}", input.id))
    })?;
    let session = require_session(connection, &existing.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    require_active_session(&session)?;
    if !session.mode.is_roleplay_family() {
        return Err(AppError::Validation(
            "USER_AVATAR_ROLEPLAY_ONLY: player identity is only available in roleplay".to_string(),
        ));
    }
    if existing.role != SimulationParticipantRole::UserAvatar {
        return Err(AppError::Validation(
            "only the player identity (user_avatar) can be edited in-session".to_string(),
        ));
    }

    let display_name = normalize_bounded_text(
        &input.display_name,
        "participant display name",
        MAX_PARTICIPANT_DISPLAY_NAME_CHARS,
        true,
    )?;
    let summary = normalize_bounded_text(
        input.summary.as_deref().unwrap_or(""),
        "participant summary",
        MAX_PARTICIPANT_SUMMARY_CHARS,
        false,
    )?;
    let content = normalize_bounded_text(
        input.content.as_deref().unwrap_or(""),
        "participant content",
        MAX_PARTICIPANT_CONTENT_CHARS,
        false,
    )?;
    let custom_fields = match &input.custom_fields {
        Some(raw) => Some(normalize_custom_fields_json(raw)?),
        None => None,
    };

    let mut snapshot = parse_participant_snapshot(&existing.snapshot_json)?;
    snapshot.name = display_name.clone();
    snapshot.summary = summary;
    snapshot.content = content;
    if let Some(fields) = custom_fields {
        snapshot.custom_fields = fields;
    }

    let tx = connection.unchecked_transaction()?;
    let still_participant = repository::get_participant_by_id(&tx, &input.id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation participant not found: {}", input.id))
    })?;
    let still_session = require_session(&tx, &still_participant.session_id)?;
    project_guard::require_writable_project(&tx, &still_session.project_id)?;
    let updated = SimulationParticipant {
        display_name,
        snapshot_json: serialize_snapshot(&snapshot)?,
        ..still_participant
    };
    repository::update_participant_snapshot(&tx, &updated)?;
    repository::touch_session_updated_at(&tx, &still_session.id, &utc_now_iso())?;
    tx.commit()?;
    Ok(updated)
}

/// Re-read the linked knowledge entry and replace the frozen snapshot.
/// Fails if the entry was deleted; the previous snapshot is left unchanged.
pub fn refresh_participant(
    connection: &Connection,
    id: &str,
) -> Result<SimulationParticipant, AppError> {
    let existing = repository::get_participant_by_id(connection, id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation participant not found: {id}"))
    })?;
    let session = require_session(connection, &existing.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    require_active_session(&session)?;
    if existing.knowledge_entry_id.is_none() {
        return Err(AppError::Validation(
            "participant has no linked knowledge entry to refresh".to_string(),
        ));
    }

    let tx = connection.unchecked_transaction()?;
    let still_participant = repository::get_participant_by_id(&tx, id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation participant not found: {id}"))
    })?;
    let still_session = require_session(&tx, &still_participant.session_id)?;
    project_guard::require_writable_project(&tx, &still_session.project_id)?;
    let entry_id = still_participant.knowledge_entry_id.as_deref().ok_or_else(|| {
        AppError::Validation(
            "participant has no linked knowledge entry to refresh".to_string(),
        )
    })?;
    let snapshot = build_participant_snapshot(&tx, entry_id)?;
    let updated = SimulationParticipant {
        display_name: snapshot.name.clone(),
        snapshot_json: serialize_snapshot(&snapshot)?,
        snapshot_entry_updated_at: Some(snapshot.updated_at),
        ..still_participant
    };
    repository::update_participant_snapshot(&tx, &updated)?;
    repository::touch_session_updated_at(&tx, &still_session.id, &utc_now_iso())?;
    tx.commit()?;
    Ok(updated)
}

pub fn delete_participant(connection: &Connection, id: &str) -> Result<(), AppError> {
    let participant = repository::get_participant_by_id(connection, id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation participant not found: {id}"))
    })?;
    let session = require_session(connection, &participant.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    require_active_session(&session)?;

    let tx = connection.unchecked_transaction()?;
    let still_participant = repository::get_participant_by_id(&tx, id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation participant not found: {id}"))
    })?;
    let still_session = require_session(&tx, &still_participant.session_id)?;
    project_guard::require_writable_project(&tx, &still_session.project_id)?;
    repository::delete_participant(&tx, id)?;
    repository::touch_session_updated_at(&tx, &still_session.id, &utc_now_iso())?;
    tx.commit()?;
    Ok(())
}

pub fn list_messages(
    connection: &Connection,
    session_id: &str,
) -> Result<Vec<SimulationMessage>, AppError> {
    let session = require_session(connection, session_id)?;
    project_guard::require_existing_project(connection, &session.project_id)?;
    repository::list_messages_by_session(connection, session_id)
}

pub fn create_message(
    connection: &Connection,
    input: CreateSimulationMessageInput,
) -> Result<SimulationMessage, AppError> {
    let session = require_session(connection, &input.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    require_active_session(&session)?;

    // Director / system rows are owned by the turn engine — not the public message API.
    match input.speaker {
        SimulationSpeaker::User | SimulationSpeaker::Assistant => {}
        SimulationSpeaker::Director | SimulationSpeaker::System => {
            return Err(AppError::Validation(
                "director and system messages cannot be created through the message API"
                    .to_string(),
            ));
        }
    }

    if let Some(participant_id) = input.participant_id.as_deref() {
        require_participant_in_session(connection, participant_id, &session.id)?;
    }
    if let Some(parent_id) = input.parent_message_id.as_deref() {
        require_message_in_session(connection, parent_id, &session.id)?;
    }

    let content = input.content; // allow empty pending placeholders
    let status = input.status.unwrap_or(SimulationMessageStatus::Complete);
    let now = utc_now_iso();

    let tx = connection.unchecked_transaction()?;
    let still = require_session(&tx, &session.id)?;
    project_guard::require_writable_project(&tx, &still.project_id)?;
    if let Some(participant_id) = input.participant_id.as_deref() {
        require_participant_in_session(&tx, participant_id, &still.id)?;
    }
    if let Some(parent_id) = input.parent_message_id.as_deref() {
        require_message_in_session(&tx, parent_id, &still.id)?;
    }

    let seq = repository::next_message_seq(&tx, &still.id)?;
    let id = Uuid::new_v4().to_string();
    let message = SimulationMessage {
        id: id.clone(),
        session_id: still.id.clone(),
        parent_message_id: input.parent_message_id,
        seq,
        speaker: input.speaker,
        participant_id: input.participant_id,
        content,
        status,
        response_group_id: id,
        version_index: 1,
        is_active_version: true,
        created_at: now.clone(),
        updated_at: now.clone(),
    };
    repository::insert_message(&tx, &message)?;
    repository::touch_session_updated_at(&tx, &still.id, &now)?;
    tx.commit()?;
    Ok(message)
}

pub fn update_message(
    connection: &Connection,
    input: UpdateSimulationMessageInput,
) -> Result<SimulationMessage, AppError> {
    let existing = repository::get_message_by_id(connection, &input.id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {}", input.id))
    })?;
    let session = require_session(connection, &existing.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    require_active_session(&session)?;

    let message = SimulationMessage {
        content: input.content,
        status: input.status,
        updated_at: utc_now_iso(),
        ..existing
    };

    let tx = connection.unchecked_transaction()?;
    let still_message = repository::get_message_by_id(&tx, &message.id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {}", message.id))
    })?;
    let still_session = require_session(&tx, &still_message.session_id)?;
    project_guard::require_writable_project(&tx, &still_session.project_id)?;
    repository::update_message(&tx, &message)?;
    repository::touch_session_updated_at(&tx, &still_session.id, &utc_now_iso())?;
    tx.commit()?;
    Ok(message)
}

pub fn delete_message(connection: &Connection, id: &str) -> Result<(), AppError> {
    let existing = repository::get_message_by_id(connection, id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {id}"))
    })?;
    let session = require_session(connection, &existing.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    require_active_session(&session)?;

    let tx = connection.unchecked_transaction()?;
    let still_message = repository::get_message_by_id(&tx, id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {id}"))
    })?;
    let still_session = require_session(&tx, &still_message.session_id)?;
    project_guard::require_writable_project(&tx, &still_session.project_id)?;
    repository::delete_message(&tx, id)?;
    repository::touch_session_updated_at(&tx, &still_session.id, &utc_now_iso())?;
    tx.commit()?;
    Ok(())
}

pub(crate) fn require_session(
    connection: &Connection,
    id: &str,
) -> Result<SimulationSession, AppError> {
    repository::get_session_by_id(connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("simulation session not found: {id}")))
}

fn require_participant_in_session(
    connection: &Connection,
    participant_id: &str,
    session_id: &str,
) -> Result<(), AppError> {
    let participant = repository::get_participant_by_id(connection, participant_id)?.ok_or_else(
        || AppError::NotFound(format!("simulation participant not found: {participant_id}")),
    )?;
    if participant.session_id != session_id {
        return Err(AppError::Validation(
            "participant does not belong to this simulation session".to_string(),
        ));
    }
    Ok(())
}

fn require_message_in_session(
    connection: &Connection,
    message_id: &str,
    session_id: &str,
) -> Result<(), AppError> {
    let message = repository::get_message_by_id(connection, message_id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {message_id}"))
    })?;
    if message.session_id != session_id {
        return Err(AppError::Validation(
            "parent message does not belong to this simulation session".to_string(),
        ));
    }
    Ok(())
}

fn normalize_required_text(value: &str, label: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{label} is required")));
    }
    Ok(trimmed.to_string())
}

fn normalize_bounded_text(
    value: &str,
    label: &str,
    max_chars: usize,
    required: bool,
) -> Result<String, AppError> {
    let trimmed = value.trim().to_string();
    if required && trimmed.is_empty() {
        return Err(AppError::Validation(format!("{label} is required")));
    }
    if trimmed.chars().count() > max_chars {
        return Err(AppError::Validation(format!(
            "{label} exceeds {max_chars} characters"
        )));
    }
    Ok(trimmed)
}

fn validate_participant_role_for_session(
    session: &SimulationSession,
    role: SimulationParticipantRole,
) -> Result<(), AppError> {
    match role {
        SimulationParticipantRole::Npc => Ok(()),
        SimulationParticipantRole::UserAvatar => {
            if session.mode.is_roleplay_family() {
                Ok(())
            } else {
                Err(AppError::Validation(
                    "USER_AVATAR_ROLEPLAY_ONLY: player identity is only available in roleplay"
                        .to_string(),
                ))
            }
        }
        SimulationParticipantRole::Narrator => Err(AppError::Validation(
            "narrator participants are not supported yet".to_string(),
        )),
    }
}

fn freeform_avatar_snapshot(
    name: &str,
    summary: &str,
    content: &str,
    custom_fields: &str,
) -> ParticipantSnapshot {
    ParticipantSnapshot {
        knowledge_entry_id: String::new(),
        name: name.to_string(),
        summary: summary.to_string(),
        content: content.to_string(),
        custom_fields: custom_fields.to_string(),
        type_id: String::new(),
        type_name: String::new(),
        project_id: String::new(),
        project_name: String::new(),
        updated_at: utc_now_iso(),
    }
}

fn parse_participant_snapshot(raw: &str) -> Result<ParticipantSnapshot, AppError> {
    serde_json::from_str(raw).map_err(|_| {
        AppError::Validation("participant snapshot_json is invalid".to_string())
    })
}

/// Empty / whitespace → `{}`. Non-empty must be a JSON object within the char budget.
fn normalize_custom_fields_json(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok("{}".to_string());
    }
    if trimmed.chars().count() > MAX_PARTICIPANT_CUSTOM_FIELDS_CHARS {
        return Err(AppError::Validation(format!(
            "participant custom_fields exceeds {MAX_PARTICIPANT_CUSTOM_FIELDS_CHARS} characters"
        )));
    }
    let parsed: serde_json::Value = serde_json::from_str(trimmed).map_err(|_| {
        AppError::Validation("participant custom_fields must be a JSON object".to_string())
    })?;
    if !parsed.is_object() {
        return Err(AppError::Validation(
            "participant custom_fields must be a JSON object".to_string(),
        ));
    }
    serde_json::to_string(&parsed).map_err(|error| {
        AppError::Internal(format!("failed to serialize custom_fields: {error}"))
    })
}

pub fn normalize_session_instructions(value: String) -> Result<String, AppError> {
    let trimmed = value.trim().to_string();
    if trimmed.chars().count() > MAX_SESSION_INSTRUCTIONS_CHARS {
        return Err(AppError::Validation(format!(
            "session instructions exceed {MAX_SESSION_INSTRUCTIONS_CHARS} characters"
        )));
    }
    Ok(trimmed)
}

pub fn normalize_scene_config(raw: SceneConfig) -> Result<SceneConfig, AppError> {
    Ok(SceneConfig {
        location: normalize_scene_field(raw.location, "location", MAX_SCENE_LOCATION_CHARS)?,
        time: normalize_scene_field(raw.time, "time", MAX_SCENE_TIME_CHARS)?,
        atmosphere: normalize_scene_field(
            raw.atmosphere,
            "atmosphere",
            MAX_SCENE_ATMOSPHERE_CHARS,
        )?,
        background: normalize_scene_field(
            raw.background,
            "background",
            MAX_SCENE_BACKGROUND_CHARS,
        )?,
        objective: normalize_scene_field(raw.objective, "objective", MAX_SCENE_OBJECTIVE_CHARS)?,
        conflict: normalize_scene_field(raw.conflict, "conflict", MAX_SCENE_CONFLICT_CHARS)?,
        constraints: normalize_scene_field(
            raw.constraints,
            "constraints",
            MAX_SCENE_CONSTRAINTS_CHARS,
        )?,
    })
}

fn normalize_scene_field(
    value: String,
    label: &str,
    max_chars: usize,
) -> Result<String, AppError> {
    let trimmed = value.trim().to_string();
    if trimmed.chars().count() > max_chars {
        return Err(AppError::Validation(format!(
            "scene {label} exceeds {max_chars} characters"
        )));
    }
    Ok(trimmed)
}

fn normalize_participant_entry_ids(
    raw: Option<Vec<String>>,
) -> Result<Vec<String>, AppError> {
    let Some(values) = raw else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for value in values {
        let id = normalize_required_text(&value, "knowledge_entry_id")?;
        if !seen.insert(id.clone()) {
            return Err(AppError::Validation(
                "duplicate participant knowledge_entry_id".to_string(),
            ));
        }
        out.push(id);
    }
    Ok(out)
}

/// Empty / whitespace → `None`. Non-empty must be within the turn budget.
pub fn normalize_turn_instructions(value: Option<String>) -> Result<Option<String>, AppError> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > MAX_TURN_INSTRUCTIONS_CHARS {
        return Err(AppError::Validation(format!(
            "turn instructions exceed {MAX_TURN_INSTRUCTIONS_CHARS} characters"
        )));
    }
    Ok(Some(trimmed.to_string()))
}

fn normalize_optional_model(value: Option<String>) -> Result<Option<String>, AppError> {
    match value {
        None => Ok(None),
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else if trimmed.len() > 200 {
                Err(AppError::Validation(
                    "provider_model is too long".to_string(),
                ))
            } else {
                Ok(Some(trimmed.to_string()))
            }
        }
    }
}

/// Build snapshot from any existing knowledge entry (may be outside the session project).
fn build_participant_snapshot(
    connection: &Connection,
    knowledge_entry_id: &str,
) -> Result<ParticipantSnapshot, AppError> {
    let entry = knowledge_entry_service::get_knowledge_entry(connection, knowledge_entry_id)?;
    let knowledge_type = knowledge_entry_service::resolve_usable_type(
        connection,
        &entry.project_id,
        &entry.type_id,
    )?;
    let project = crate::services::project_service::get_project(connection, &entry.project_id)?;
    Ok(snapshot_from_entry(
        &entry,
        &knowledge_type.name,
        &project.name,
    ))
}

fn snapshot_from_entry(
    entry: &KnowledgeEntry,
    type_name: &str,
    project_name: &str,
) -> ParticipantSnapshot {
    ParticipantSnapshot {
        knowledge_entry_id: entry.id.clone(),
        name: entry.name.clone(),
        summary: entry.summary.clone(),
        content: entry.content.clone(),
        custom_fields: entry.custom_fields.clone(),
        type_id: entry.type_id.clone(),
        type_name: type_name.to_string(),
        project_id: entry.project_id.clone(),
        project_name: project_name.to_string(),
        updated_at: entry.updated_at.clone(),
    }
}

fn serialize_snapshot(snapshot: &ParticipantSnapshot) -> Result<String, AppError> {
    serde_json::to_string(snapshot).map_err(|error| {
        AppError::Internal(format!("failed to serialize participant snapshot: {error}"))
    })
}

fn map_participant_unique_error(error: AppError) -> AppError {
    match error {
        AppError::Database(message)
            if message.contains("UNIQUE")
                || message.contains("unique")
                || message.contains("constraint") =>
        {
            AppError::Validation(
                "this knowledge entry is already a participant in the session".to_string(),
            )
        }
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::models::{
        CreateKnowledgeEntryInput, CreateProjectInput, ProjectStatus, UpdateKnowledgeEntryInput,
    };
    use crate::services::{knowledge_entry_service, knowledge_type_service, project_service};
    use crate::simulation::models::{
        CreateSimulationMessageInput, CreateSimulationParticipantInput,
        CreateSimulationSessionInput, ListSimulationCharacterCandidatesInput, SimulationMemoryMode,
        SimulationMode, SimulationParticipantRole, SimulationSpeaker, SimulationStoryLength,
        UpdateSimulationMessageInput, UpdateSimulationParticipantInput,
        UpdateSimulationSessionInput, UpsertSimulationUserAvatarInput,
    };

    fn setup() -> rusqlite::Connection {
        db::open_memory_migrated().expect("migrated db")
    }

    fn seed_project(connection: &rusqlite::Connection, name: &str) -> String {
        project_service::create_project(
            connection,
            CreateProjectInput {
                name: name.to_string(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .expect("project")
        .id
    }

    fn seed_character(
        connection: &rusqlite::Connection,
        project_id: &str,
        name: &str,
        summary: &str,
        content: &str,
    ) -> crate::models::KnowledgeEntry {
        let type_id = knowledge_type_service::require_type_id_by_name(
            connection,
            project_id,
            "Character",
        )
        .expect("character type");
        knowledge_entry_service::create_knowledge_entry(
            connection,
            CreateKnowledgeEntryInput {
                project_id: project_id.to_string(),
                type_id,
                name: name.to_string(),
                summary: Some(summary.to_string()),
                content: Some(content.to_string()),
                custom_fields: Some(r#"{"age":"17"}"#.to_string()),
            },
        )
        .expect("entry")
    }

    fn seed_session(
        connection: &rusqlite::Connection,
        project_id: &str,
        title: &str,
    ) -> SimulationSession {
        create_session(
            connection,
            CreateSimulationSessionInput {
                project_id: project_id.to_string(),
                mode: SimulationMode::MultiRp,
                title: title.to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                story_length: None,                participant_entry_ids: None,
                provider_model: None,
            },
        )
        .expect("session")
    }

    fn parse_snapshot(raw: &str) -> ParticipantSnapshot {
        serde_json::from_str(raw).expect("snapshot json")
    }

    #[test]
    fn session_crud_and_project_isolation() {
        let connection = setup();
        let project_a = seed_project(&connection, "A");
        let project_b = seed_project(&connection, "B");

        let session = create_session(
            &connection,
            CreateSimulationSessionInput {
                project_id: project_a.clone(),
                mode: SimulationMode::CharacterRp,
                title: "Cast test".to_string(),
                scene_brief: Some("tavern".to_string()),
                session_instructions: Some("stay restrained".to_string()),
                scene_config: None,
                memory_mode: None,
                story_length: None,                participant_entry_ids: None,
                provider_model: None,
            },
        )
        .expect("create");
        assert_eq!(session.session_instructions, "stay restrained");
        assert_eq!(session.scene_brief, "tavern");
        assert!(session.scene_config.is_empty());

        let listed_a = list_sessions(&connection, &project_a, false).expect("list a");
        assert_eq!(listed_a.len(), 1);
        assert_eq!(listed_a[0].id, session.id);
        assert_eq!(listed_a[0].session_instructions, "stay restrained");
        assert!(listed_a[0].scene_config.is_empty());

        let listed_b = list_sessions(&connection, &project_b, false).expect("list b");
        assert!(listed_b.is_empty());

        let updated = update_session(
            &connection,
            UpdateSimulationSessionInput {
                id: session.id.clone(),
                title: "Renamed".to_string(),
                scene_brief: Some("updated brief".to_string()),
                session_instructions: Some("keep voices distinct".to_string()),
                scene_config: None,
                memory_mode: None,
                story_length: None,                provider_model: Some("gpt-test".to_string()),
            },
        )
        .expect("update");
        assert_eq!(updated.title, "Renamed");
        assert_eq!(updated.session_instructions, "keep voices distinct");
        assert_eq!(updated.provider_model.as_deref(), Some("gpt-test"));

        let reloaded = get_session(&connection, &session.id).expect("reload");
        assert_eq!(reloaded.session_instructions, "keep voices distinct");

        let too_long = "x".repeat(MAX_SESSION_INSTRUCTIONS_CHARS + 1);
        let over = update_session(
            &connection,
            UpdateSimulationSessionInput {
                id: session.id.clone(),
                title: "Renamed".to_string(),
                scene_brief: None,
                session_instructions: Some(too_long),
                scene_config: None,
                memory_mode: None,
                story_length: None,                provider_model: None,
            },
        );
        assert!(over.is_err());

        let archived = archive_session(&connection, &session.id).expect("archive");
        assert_eq!(archived.status, SimulationSessionStatus::Archived);

        delete_session(&connection, &session.id).expect("delete");
        assert!(get_session(&connection, &session.id).is_err());
    }

    #[test]
    fn scene_config_normalize_and_update() {
        let connection = setup();
        let project_id = seed_project(&connection, "Scene");
        let ada = seed_character(&connection, &project_id, "Ada", "pilot", "bio");
        let session = create_session(
            &connection,
            CreateSimulationSessionInput {
                project_id: project_id.clone(),
                mode: SimulationMode::Scene,
                title: "Night Raid".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: Some(SceneConfig {
                    location: "docks".to_string(),
                    time: "dusk".to_string(),
                    atmosphere: String::new(),
                    background: "war begins".to_string(),
                    objective: "steal the map".to_string(),
                    conflict: String::new(),
                    constraints: String::new(),
                }),
                memory_mode: None,
                story_length: None,                participant_entry_ids: Some(vec![ada.id.clone()]),
                provider_model: None,
            },
        )
        .expect("create scene");
        assert_eq!(session.mode, SimulationMode::Scene);
        assert_eq!(session.scene_config.location, "docks");
        let cast = list_participants(&connection, &session.id).expect("cast");
        assert_eq!(cast.len(), 1);

        let updated = update_session(
            &connection,
            UpdateSimulationSessionInput {
                id: session.id.clone(),
                title: session.title.clone(),
                scene_brief: None,
                session_instructions: None,
                scene_config: Some(SceneConfig {
                    location: "warehouse".to_string(),
                    time: "midnight".to_string(),
                    atmosphere: "cold".to_string(),
                    background: "war begins".to_string(),
                    objective: "steal the map".to_string(),
                    conflict: "patrols".to_string(),
                    constraints: "no magic".to_string(),
                }),
                memory_mode: None,
                story_length: None,                provider_model: None,
            },
        )
        .expect("update scene config");
        assert_eq!(updated.scene_config.location, "warehouse");
        assert_eq!(updated.scene_config.conflict, "patrols");

        let too_long = update_session(
            &connection,
            UpdateSimulationSessionInput {
                id: session.id.clone(),
                title: session.title.clone(),
                scene_brief: None,
                session_instructions: None,
                scene_config: Some(SceneConfig {
                    location: "x".repeat(MAX_SCENE_LOCATION_CHARS + 1),
                    ..SceneConfig::default()
                }),
                memory_mode: None,
                story_length: None,                provider_model: None,
            },
        );
        assert!(too_long.is_err());

        let empty = create_session(
            &connection,
            CreateSimulationSessionInput {
                project_id,
                mode: SimulationMode::Scene,
                title: "No cast".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                story_length: None,
                participant_entry_ids: Some(vec![]),
                provider_model: None,
            },
        )
        .expect("scene may be created without cast");
        assert!(
            list_participants(&connection, &empty.id)
                .expect("participants")
                .is_empty()
        );
    }

    #[test]
    fn archive_hides_from_default_list_and_blocks_writes() {
        let connection = setup();
        let project_id = seed_project(&connection, "Archive");
        let active = seed_session(&connection, &project_id, "Live");
        let to_archive = seed_session(&connection, &project_id, "Archive me");
        let ada = seed_character(&connection, &project_id, "Ada", "pilot", "bio a");
        let bob = seed_character(&connection, &project_id, "Bob", "villain", "bio b");

        create_participant(
            &connection,
            CreateSimulationParticipantInput {
                session_id: to_archive.id.clone(),
                knowledge_entry_id: ada.id.clone(),
                display_name: None,
                role: None,
                sort_order: None,
            },
        )
        .expect("cast");

        let history = create_message(
            &connection,
            CreateSimulationMessageInput {
                session_id: to_archive.id.clone(),
                speaker: SimulationSpeaker::User,
                content: "keep me".to_string(),
                participant_id: None,
                parent_message_id: None,
                status: None,
            },
        )
        .expect("history");

        let archived = archive_session(&connection, &to_archive.id).expect("archive");
        assert_eq!(archived.status, SimulationSessionStatus::Archived);

        let default_list = list_sessions(&connection, &project_id, false).expect("default list");
        assert_eq!(default_list.len(), 1);
        assert_eq!(default_list[0].id, active.id);

        let with_archived = list_sessions(&connection, &project_id, true).expect("all");
        assert_eq!(with_archived.len(), 2);
        assert!(with_archived.iter().any(|s| s.id == archived.id));

        let messages = list_messages(&connection, &archived.id).expect("read history");
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].id, history.id);
        assert_eq!(messages[0].content, "keep me");

        let write_err = create_message(
            &connection,
            CreateSimulationMessageInput {
                session_id: archived.id.clone(),
                speaker: SimulationSpeaker::User,
                content: "blocked".to_string(),
                participant_id: None,
                parent_message_id: None,
                status: None,
            },
        )
        .expect_err("archived create_message");
        assert!(
            matches!(write_err, AppError::Validation(ref msg) if msg.contains("SESSION_ARCHIVED"))
        );

        let update_err = update_session(
            &connection,
            UpdateSimulationSessionInput {
                id: archived.id.clone(),
                title: "Nope".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                story_length: None,                provider_model: None,
            },
        )
        .expect_err("archived update_session");
        assert!(
            matches!(update_err, AppError::Validation(ref msg) if msg.contains("SESSION_ARCHIVED"))
        );

        let cast_err = create_participant(
            &connection,
            CreateSimulationParticipantInput {
                session_id: archived.id.clone(),
                knowledge_entry_id: bob.id,
                display_name: None,
                role: None,
                sort_order: None,
            },
        )
        .expect_err("archived cast");
        assert!(
            matches!(cast_err, AppError::Validation(ref msg) if msg.contains("SESSION_ARCHIVED"))
        );

        let restored = unarchive_session(&connection, &archived.id).expect("unarchive");
        assert_eq!(restored.status, SimulationSessionStatus::Active);
        let after = list_sessions(&connection, &project_id, false).expect("after unarchive");
        assert_eq!(after.len(), 2);

        create_message(
            &connection,
            CreateSimulationMessageInput {
                session_id: active.id.clone(),
                speaker: SimulationSpeaker::User,
                content: "active still works".to_string(),
                participant_id: None,
                parent_message_id: None,
                status: None,
            },
        )
        .expect("active session unaffected");
    }

    #[test]
    fn candidates_are_project_scoped_and_prefer_character_type() {
        let connection = setup();
        let project_a = seed_project(&connection, "A");
        let project_b = seed_project(&connection, "B");
        let ada = seed_character(&connection, &project_a, "Ada", "pilot", "bio a");
        let _bob = seed_character(&connection, &project_b, "Bob", "villain", "bio b");

        let types = list_character_types(&connection, &project_a).expect("types");
        assert!(types.iter().any(|t| t.is_preferred && t.name == "Character"));

        let candidates = list_character_candidates(
            &connection,
            ListSimulationCharacterCandidatesInput {
                project_id: Some(project_a.clone()),
                library: false,
                type_id: None,
                type_name: None,
                query: Some("ad".to_string()),
            },
        )
        .expect("candidates");
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].entry_id, ada.id);
        assert_eq!(candidates[0].type_name, "Character");
        assert_eq!(candidates[0].project_id, project_a);

        let foreign = list_character_candidates(
            &connection,
            ListSimulationCharacterCandidatesInput {
                project_id: Some(project_a.clone()),
                library: false,
                type_id: None,
                type_name: None,
                query: Some("Bob".to_string()),
            },
        )
        .expect("foreign filter");
        assert!(foreign.is_empty());

        let library = list_character_candidates(
            &connection,
            ListSimulationCharacterCandidatesInput {
                project_id: None,
                library: true,
                type_id: None,
                type_name: None,
                query: Some("bo".to_string()),
            },
        )
        .expect("library candidates");
        assert_eq!(library.len(), 1);
        assert_eq!(library[0].name, "Bob");
        assert_eq!(library[0].project_id, project_b);
        assert_eq!(library[0].project_name, "B");
    }

    #[test]
    fn create_participant_builds_backend_snapshot_allows_cross_project_entry() {
        let connection = setup();
        let project_a = seed_project(&connection, "A");
        let project_b = seed_project(&connection, "B");
        let entry = seed_character(&connection, &project_a, "Ada", "pilot", "long bio");
        let foreign = seed_character(&connection, &project_b, "Eve", "spy", "other");
        let session = seed_session(&connection, &project_a, "Scene");

        let participant = create_participant(
            &connection,
            CreateSimulationParticipantInput {
                session_id: session.id.clone(),
                knowledge_entry_id: entry.id.clone(),
                display_name: None,
                role: Some(SimulationParticipantRole::Npc),
                sort_order: Some(0),
            },
        )
        .expect("participant");

        let snapshot = parse_snapshot(&participant.snapshot_json);
        assert_eq!(snapshot.knowledge_entry_id, entry.id);
        assert_eq!(snapshot.name, "Ada");
        assert_eq!(snapshot.summary, "pilot");
        assert_eq!(snapshot.content, "long bio");
        assert_eq!(snapshot.custom_fields, r#"{"age":"17"}"#);
        assert_eq!(snapshot.type_id, entry.type_id);
        assert_eq!(snapshot.type_name, "Character");
        assert_eq!(snapshot.project_id, project_a);
        assert_eq!(snapshot.project_name, "A");
        assert_eq!(participant.display_name, "Ada");

        let missing = create_participant(
            &connection,
            CreateSimulationParticipantInput {
                session_id: session.id.clone(),
                knowledge_entry_id: "missing-entry".to_string(),
                display_name: None,
                role: None,
                sort_order: None,
            },
        );
        assert!(matches!(missing, Err(AppError::NotFound(_))));

        let cross = create_participant(
            &connection,
            CreateSimulationParticipantInput {
                session_id: session.id.clone(),
                knowledge_entry_id: foreign.id.clone(),
                display_name: None,
                role: None,
                sort_order: None,
            },
        )
        .expect("cross-project cast");
        assert_eq!(cross.display_name, "Eve");
        let cross_snap = parse_snapshot(&cross.snapshot_json);
        assert_eq!(cross_snap.knowledge_entry_id, foreign.id);
        assert_eq!(cross_snap.project_id, project_b);
        assert_eq!(cross_snap.project_name, "B");

        let dup = create_participant(
            &connection,
            CreateSimulationParticipantInput {
                session_id: session.id.clone(),
                knowledge_entry_id: entry.id,
                display_name: Some("Ada again".to_string()),
                role: None,
                sort_order: None,
            },
        );
        assert!(matches!(dup, Err(AppError::Validation(_))));
    }

    #[test]
    fn snapshot_stays_frozen_after_entry_edit_and_delete() {
        let connection = setup();
        let project_id = seed_project(&connection, "Novel");
        let entry = seed_character(&connection, &project_id, "Ada", "pilot", "original bio");
        let session = seed_session(&connection, &project_id, "Scene");
        let participant = create_participant(
            &connection,
            CreateSimulationParticipantInput {
                session_id: session.id.clone(),
                knowledge_entry_id: entry.id.clone(),
                display_name: None,
                role: None,
                sort_order: None,
            },
        )
        .expect("participant");
        let frozen = participant.snapshot_json.clone();

        knowledge_entry_service::update_knowledge_entry(
            &connection,
            UpdateKnowledgeEntryInput {
                id: entry.id.clone(),
                name: "Ada Renamed".to_string(),
                summary: "changed".to_string(),
                content: "new bio".to_string(),
                custom_fields: r#"{"age":"18"}"#.to_string(),
            },
        )
        .expect("update entry");

        let listed = list_participants(&connection, &session.id).expect("list");
        assert_eq!(listed[0].snapshot_json, frozen);
        assert_eq!(parse_snapshot(&listed[0].snapshot_json).name, "Ada");

        knowledge_entry_service::delete_knowledge_entry(&connection, &entry.id)
            .expect("delete entry");
        let after_delete = list_participants(&connection, &session.id).expect("list after delete");
        assert_eq!(after_delete.len(), 1);
        assert_eq!(after_delete[0].snapshot_json, frozen);
        assert_eq!(
            after_delete[0].knowledge_entry_id.as_deref(),
            Some(entry.id.as_str())
        );

        let refresh_err = refresh_participant(&connection, &participant.id);
        assert!(matches!(refresh_err, Err(AppError::NotFound(_))));
        let still = list_participants(&connection, &session.id).expect("still frozen");
        assert_eq!(still[0].snapshot_json, frozen);
    }

    #[test]
    fn refresh_participant_reloads_live_knowledge_entry() {
        let connection = setup();
        let project_id = seed_project(&connection, "Novel");
        let entry = seed_character(&connection, &project_id, "Ada", "pilot", "original");
        let session = seed_session(&connection, &project_id, "Scene");
        let participant = create_participant(
            &connection,
            CreateSimulationParticipantInput {
                session_id: session.id.clone(),
                knowledge_entry_id: entry.id.clone(),
                display_name: Some("Cast Ada".to_string()),
                role: None,
                sort_order: None,
            },
        )
        .expect("participant");
        assert_eq!(participant.display_name, "Cast Ada");

        knowledge_entry_service::update_knowledge_entry(
            &connection,
            UpdateKnowledgeEntryInput {
                id: entry.id,
                name: "Ada II".to_string(),
                summary: "grown".to_string(),
                content: "updated bio".to_string(),
                custom_fields: "{}".to_string(),
            },
        )
        .expect("update");

        let refreshed = refresh_participant(&connection, &participant.id).expect("refresh");
        let snapshot = parse_snapshot(&refreshed.snapshot_json);
        assert_eq!(snapshot.name, "Ada II");
        assert_eq!(snapshot.content, "updated bio");
        assert_eq!(refreshed.display_name, "Ada II");
    }

    #[test]
    fn user_avatar_manual_upsert_edit_and_replace_from_knowledge() {
        let connection = setup();
        let project_id = seed_project(&connection, "Novel");
        let entry = seed_character(&connection, &project_id, "Hero KB", "from kb", "kb bio");
        let session = seed_session(&connection, &project_id, "RP");

        let manual = upsert_user_avatar(
            &connection,
            UpsertSimulationUserAvatarInput {
                session_id: session.id.clone(),
                knowledge_entry_id: None,
                display_name: Some("Hero".to_string()),
                summary: Some("traveler".to_string()),
                content: Some("likes tea".to_string()),
                custom_fields: None,
            },
        )
        .expect("manual avatar");
        assert_eq!(manual.role, SimulationParticipantRole::UserAvatar);
        assert!(manual.knowledge_entry_id.is_none());
        let snap = parse_snapshot(&manual.snapshot_json);
        assert_eq!(snap.name, "Hero");
        assert_eq!(snap.summary, "traveler");
        assert_eq!(snap.content, "likes tea");

        let edited = update_participant(
            &connection,
            UpdateSimulationParticipantInput {
                id: manual.id.clone(),
                display_name: "Hero II".to_string(),
                summary: Some("changed".to_string()),
                content: Some("new bio".to_string()),
                custom_fields: Some(r#"{"age":"22","title":"captain"}"#.to_string()),
            },
        )
        .expect("edit avatar");
        assert_eq!(edited.id, manual.id);
        assert_eq!(edited.display_name, "Hero II");
        let edited_snap = parse_snapshot(&edited.snapshot_json);
        assert_eq!(edited_snap.content, "new bio");
        assert_eq!(edited_snap.custom_fields, r#"{"age":"22","title":"captain"}"#);

        let from_kb = upsert_user_avatar(
            &connection,
            UpsertSimulationUserAvatarInput {
                session_id: session.id.clone(),
                knowledge_entry_id: Some(entry.id.clone()),
                display_name: None,
                summary: None,
                content: None,
                custom_fields: None,
            },
        )
        .expect("kb avatar");
        assert_eq!(from_kb.id, manual.id);
        assert_eq!(from_kb.knowledge_entry_id.as_deref(), Some(entry.id.as_str()));
        assert_eq!(from_kb.display_name, "Hero KB");

        let cast = list_participants(&connection, &session.id).expect("cast");
        assert_eq!(
            cast
                .iter()
                .filter(|p| p.role == SimulationParticipantRole::UserAvatar)
                .count(),
            1
        );
    }

    #[test]
    fn user_avatar_rejects_scene_and_npc_entry_conflict() {
        let connection = setup();
        let project_id = seed_project(&connection, "Novel");
        let ada = seed_character(&connection, &project_id, "Ada", "npc", "bio");
        let scene = create_session(
            &connection,
            CreateSimulationSessionInput {
                project_id: project_id.clone(),
                mode: SimulationMode::Scene,
                title: "Scene".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                story_length: None,
                participant_entry_ids: Some(vec![ada.id.clone()]),
                provider_model: None,
            },
        )
        .expect("scene");
        let scene_err = upsert_user_avatar(
            &connection,
            UpsertSimulationUserAvatarInput {
                session_id: scene.id,
                knowledge_entry_id: None,
                display_name: Some("Me".to_string()),
                summary: None,
                content: None,
                custom_fields: None,
            },
        )
        .expect_err("scene avatar");
        assert!(matches!(
            scene_err,
            AppError::Validation(ref msg) if msg.contains("USER_AVATAR_ROLEPLAY_ONLY")
        ));

        let roleplay = seed_session(&connection, &project_id, "RP");
        create_participant(
            &connection,
            CreateSimulationParticipantInput {
                session_id: roleplay.id.clone(),
                knowledge_entry_id: ada.id.clone(),
                display_name: None,
                role: None,
                sort_order: None,
            },
        )
        .expect("npc");
        let conflict = upsert_user_avatar(
            &connection,
            UpsertSimulationUserAvatarInput {
                session_id: roleplay.id,
                knowledge_entry_id: Some(ada.id),
                display_name: None,
                summary: None,
                content: None,
                custom_fields: None,
            },
        )
        .expect_err("npc conflict");
        assert!(matches!(
            conflict,
            AppError::Validation(ref msg) if msg.contains("already a participant")
        ));
    }

    #[test]
    fn message_rejects_cross_session_participant_and_touches_session_updated_at() {
        let connection = setup();
        let project_id = seed_project(&connection, "Novel");
        let entry = seed_character(&connection, &project_id, "Ada", "pilot", "bio");
        let session = seed_session(&connection, &project_id, "Chat");
        let other = seed_session(&connection, &project_id, "Other");
        let participant = create_participant(
            &connection,
            CreateSimulationParticipantInput {
                session_id: other.id.clone(),
                knowledge_entry_id: entry.id,
                display_name: None,
                role: None,
                sort_order: None,
            },
        )
        .expect("participant on other");

        create_message(
            &connection,
            CreateSimulationMessageInput {
                session_id: other.id.clone(),
                speaker: SimulationSpeaker::User,
                content: "keep me".to_string(),
                participant_id: None,
                parent_message_id: None,
                status: None,
            },
        )
        .expect("other message");

        connection
            .execute(
                "UPDATE simulation_sessions SET updated_at = ?1 WHERE id = ?2",
                ["2000-01-01T00:00:00Z", session.id.as_str()],
            )
            .expect("age session");
        let before = get_session(&connection, &session.id).expect("before");
        assert_eq!(before.updated_at, "2000-01-01T00:00:00Z");

        let cross = create_message(
            &connection,
            CreateSimulationMessageInput {
                session_id: session.id.clone(),
                speaker: SimulationSpeaker::Assistant,
                content: "hi".to_string(),
                participant_id: Some(participant.id.clone()),
                parent_message_id: None,
                status: None,
            },
        );
        assert!(matches!(cross, Err(AppError::Validation(_))));

        let ok = create_message(
            &connection,
            CreateSimulationMessageInput {
                session_id: session.id.clone(),
                speaker: SimulationSpeaker::User,
                content: "hello".to_string(),
                participant_id: None,
                parent_message_id: None,
                status: None,
            },
        )
        .expect("message");
        assert_eq!(ok.seq, 0);

        let after = get_session(&connection, &session.id).expect("after");
        assert_ne!(after.updated_at, before.updated_at);
        assert_eq!(after.updated_at, ok.created_at);

        delete_participant(&connection, &participant.id).expect("delete cast");
        assert_eq!(
            list_messages(&connection, &other.id).expect("msgs").len(),
            1,
            "deleting last participant must not wipe messages"
        );
        assert!(list_participants(&connection, &other.id)
            .expect("participants")
            .is_empty());
    }

    #[test]
    fn message_seq_unique_and_session_scoped() {
        let connection = setup();
        let project_id = seed_project(&connection, "Novel");
        let session = seed_session(&connection, &project_id, "Chat");
        let other = seed_session(&connection, &project_id, "Other");

        let m0 = create_message(
            &connection,
            CreateSimulationMessageInput {
                session_id: session.id.clone(),
                speaker: SimulationSpeaker::User,
                content: "hello".to_string(),
                participant_id: None,
                parent_message_id: None,
                status: None,
            },
        )
        .expect("m0");
        let m1 = create_message(
            &connection,
            CreateSimulationMessageInput {
                session_id: session.id.clone(),
                speaker: SimulationSpeaker::Assistant,
                content: "hi".to_string(),
                participant_id: None,
                parent_message_id: None,
                status: None,
            },
        )
        .expect("m1");
        assert_eq!(m0.seq, 0);
        assert_eq!(m1.seq, 1);

        let o0 = create_message(
            &connection,
            CreateSimulationMessageInput {
                session_id: other.id.clone(),
                speaker: SimulationSpeaker::User,
                content: "note".to_string(),
                participant_id: None,
                parent_message_id: None,
                status: Some(SimulationMessageStatus::Complete),
            },
        )
        .expect("o0");
        assert_eq!(o0.seq, 0);

        let director_blocked = create_message(
            &connection,
            CreateSimulationMessageInput {
                session_id: session.id.clone(),
                speaker: SimulationSpeaker::Director,
                content: "should fail".to_string(),
                participant_id: None,
                parent_message_id: None,
                status: None,
            },
        );
        assert!(director_blocked.is_err());

        let updated = update_message(
            &connection,
            UpdateSimulationMessageInput {
                id: m1.id.clone(),
                content: "hi again".to_string(),
                status: SimulationMessageStatus::Complete,
            },
        )
        .expect("update");
        assert_eq!(updated.content, "hi again");

        assert_eq!(list_messages(&connection, &session.id).expect("list").len(), 2);
        assert_eq!(list_messages(&connection, &other.id).expect("other").len(), 1);

        delete_message(&connection, &m0.id).expect("delete");
        assert_eq!(list_messages(&connection, &session.id).expect("list").len(), 1);
    }

    #[test]
    fn delete_project_cascades_simulation_data() {
        let connection = setup();
        let project_id = seed_project(&connection, "Doomed");
        let entry = seed_character(&connection, &project_id, "Ghost", "npc", "bio");
        let session = seed_session(&connection, &project_id, "Ephemeral");
        create_participant(
            &connection,
            CreateSimulationParticipantInput {
                session_id: session.id.clone(),
                knowledge_entry_id: entry.id,
                display_name: None,
                role: None,
                sort_order: None,
            },
        )
        .expect("participant");
        create_message(
            &connection,
            CreateSimulationMessageInput {
                session_id: session.id.clone(),
                speaker: SimulationSpeaker::User,
                content: "begin".to_string(),
                participant_id: None,
                parent_message_id: None,
                status: None,
            },
        )
        .expect("message");

        let session_count = |conn: &rusqlite::Connection, pid: &str| -> i64 {
            conn.query_row(
                "SELECT COUNT(*) FROM simulation_sessions WHERE project_id = ?1",
                [pid],
                |row| row.get(0),
            )
            .expect("count sessions")
        };
        let message_count = |conn: &rusqlite::Connection, sid: &str| -> i64 {
            conn.query_row(
                "SELECT COUNT(*) FROM simulation_messages WHERE session_id = ?1",
                [sid],
                |row| row.get(0),
            )
            .expect("count messages")
        };
        assert_eq!(session_count(&connection, &project_id), 1);
        project_service::delete_project(&connection, &project_id).expect("delete project");
        assert_eq!(session_count(&connection, &project_id), 0);
        assert_eq!(message_count(&connection, &session.id), 0);
    }

    #[test]
    fn foreign_keys_reject_orphan_session_row() {
        let connection = setup();
        let result = connection.execute(
            "INSERT INTO simulation_sessions (
                id, project_id, mode, title, status, scene_brief, provider_model, created_at, updated_at
             ) VALUES (
                's1', 'missing-project', 'character_rp', 'x', 'active', '', NULL, 't', 't'
             )",
            [],
        );
        assert!(result.is_err(), "FK must reject missing project_id");
    }

    #[test]
    fn story_length_defaults_and_scene_update() {
        let connection = setup();
        let project_id = seed_project(&connection, "Length");
        let hero = seed_character(&connection, &project_id, "Hero", "s", "b");

        let scene_default = create_session(
            &connection,
            CreateSimulationSessionInput {
                project_id: project_id.clone(),
                mode: SimulationMode::Scene,
                title: "Default length".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                story_length: None,
                participant_entry_ids: Some(vec![hero.id.clone()]),
                provider_model: None,
            },
        )
        .expect("create scene");
        assert_eq!(scene_default.story_length, SimulationStoryLength::Medium);
        assert_eq!(scene_default.memory_mode, SimulationMemoryMode::Inherit);

        for length in [
            SimulationStoryLength::Short,
            SimulationStoryLength::Medium,
            SimulationStoryLength::Long,
        ] {
            let created = create_session(
                &connection,
                CreateSimulationSessionInput {
                    project_id: project_id.clone(),
                    mode: SimulationMode::Scene,
                    title: format!("Scene {length:?}"),
                    scene_brief: None,
                    session_instructions: None,
                    scene_config: None,
                    memory_mode: Some(SimulationMemoryMode::Hybrid),
                    story_length: Some(length),
                    participant_entry_ids: Some(vec![hero.id.clone()]),
                    provider_model: None,
                },
            )
            .expect("create with length");
            assert_eq!(created.story_length, length);
            assert_eq!(created.memory_mode, SimulationMemoryMode::Hybrid);
            let loaded = get_session(&connection, &created.id).expect("reload");
            assert_eq!(loaded.story_length, length);
        }

        let updated = update_session(
            &connection,
            UpdateSimulationSessionInput {
                id: scene_default.id.clone(),
                title: scene_default.title.clone(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: Some(SimulationMemoryMode::Auto),
                story_length: Some(SimulationStoryLength::Long),
                provider_model: None,
            },
        )
        .expect("update length+mode");
        assert_eq!(updated.story_length, SimulationStoryLength::Long);
        assert_eq!(updated.memory_mode, SimulationMemoryMode::Auto);

        let roleplay = create_session(
            &connection,
            CreateSimulationSessionInput {
                project_id: project_id.clone(),
                mode: SimulationMode::Roleplay,
                title: "RP".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: Some(SimulationMemoryMode::Auto),
                story_length: Some(SimulationStoryLength::Long),
                participant_entry_ids: None,
                provider_model: None,
            },
        )
        .expect("create rp");
        assert_eq!(roleplay.story_length, SimulationStoryLength::Medium);
        assert_eq!(roleplay.memory_mode, SimulationMemoryMode::Auto);

        let rp_mode = update_session(
            &connection,
            UpdateSimulationSessionInput {
                id: roleplay.id.clone(),
                title: roleplay.title.clone(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: Some(SimulationMemoryMode::Hybrid),
                story_length: None,
                provider_model: None,
            },
        )
        .expect("rp memory mode");
        assert_eq!(rp_mode.memory_mode, SimulationMemoryMode::Hybrid);

        let reject = update_session(
            &connection,
            UpdateSimulationSessionInput {
                id: roleplay.id.clone(),
                title: roleplay.title.clone(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                story_length: Some(SimulationStoryLength::Short),
                provider_model: None,
            },
        );
        assert!(reject.is_err());

        let unlimited = create_session(
            &connection,
            CreateSimulationSessionInput {
                project_id: project_id.clone(),
                mode: SimulationMode::Scene,
                title: "Open".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                story_length: Some(SimulationStoryLength::Unlimited),
                participant_entry_ids: None,
                provider_model: None,
            },
        )
        .expect("unlimited");
        assert_eq!(unlimited.story_length, SimulationStoryLength::Unlimited);
        assert!(unlimited.story_length.generated_char_cap().is_none());
        require_story_length_room(&connection, &unlimited).expect("unlimited never capped");

        let bad = connection.execute(
            "UPDATE simulation_sessions SET story_length = 'huge' WHERE id = ?1",
            [&scene_default.id],
        );
        assert!(bad.is_err(), "CHECK must reject invalid story_length");
    }

    #[test]
    fn story_length_cap_blocks_when_assistant_text_reaches_limit() {
        let connection = setup();
        let project_id = seed_project(&connection, "Cap");
        let entry = seed_character(&connection, &project_id, "Ada", "s", "c");
        let session = create_session(
            &connection,
            CreateSimulationSessionInput {
                project_id,
                mode: SimulationMode::Scene,
                title: "Short cap".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                story_length: Some(SimulationStoryLength::Short),
                participant_entry_ids: Some(vec![entry.id]),
                provider_model: None,
            },
        )
        .expect("session");
        let cap = session.story_length.generated_char_cap().expect("short cap");
        require_story_length_room(&connection, &session).expect("empty room");

        let now = utc_now_iso();
        let assistant_id = uuid::Uuid::new_v4().to_string();
        let content: String = std::iter::repeat('字').take(cap).collect();
        connection
            .execute(
                "INSERT INTO simulation_messages (
                    id, session_id, parent_message_id, seq, speaker, participant_id, content, status,
                    response_group_id, version_index, is_active_version, created_at, updated_at
                 ) VALUES (?1, ?2, NULL, 0, 'assistant', NULL, ?3, 'complete', ?1, 1, 1, ?4, ?4)",
                rusqlite::params![assistant_id, session.id, content, now],
            )
            .expect("assistant");
        let err = require_story_length_room(&connection, &session).expect_err("at cap");
        assert!(err.to_string().contains("STORY_LENGTH_CAP"));
    }

    #[test]
    fn story_length_migration_default_medium_on_existing_rows() {
        // open_memory_migrated applies 0029; DEFAULT medium is already on all rows.
        let connection = setup();
        let project_id = seed_project(&connection, "MigLength");
        let hero = seed_character(&connection, &project_id, "Mira", "s", "b");
        let session = create_session(
            &connection,
            CreateSimulationSessionInput {
                project_id,
                mode: SimulationMode::Scene,
                title: "Pre".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                story_length: None,
                participant_entry_ids: Some(vec![hero.id]),
                provider_model: None,
            },
        )
        .expect("create");
        let raw: String = connection
            .query_row(
                "SELECT story_length FROM simulation_sessions WHERE id = ?1",
                [&session.id],
                |row| row.get(0),
            )
            .expect("raw");
        assert_eq!(raw, "medium");
        assert_eq!(
            connection
                .query_row(
                    "SELECT COUNT(*) FROM simulation_messages WHERE session_id = ?1",
                    [&session.id],
                    |row| row.get::<_, i64>(0),
                )
                .expect("msg"),
            0
        );
        assert_eq!(
            connection
                .query_row(
                    "SELECT COUNT(*) FROM simulation_scene_memories WHERE session_id = ?1",
                    [&session.id],
                    |row| row.get::<_, i64>(0),
                )
                .expect("mem"),
            0
        );
    }
}
