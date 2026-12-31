//! Agent ↔ Simulation structure bridge (SAFE + WRITE/DANGER).
//! No turn driving — send/regenerate/continue stay UI-only.

use rusqlite::Connection;
use serde_json::{json, Value};

use crate::ai::tool::types::{error_codes, ToolCall, ToolError};
use crate::error::AppError;
use crate::simulation::{
    self, ConfirmSceneMemoryCandidateInput, CreateSceneMemoryInput,
    CreateSimulationParticipantInput, CreateSimulationSessionInput, ListSceneMemoriesInput,
    ListSimulationCharacterCandidatesInput, SceneConfig, SceneMemoryKind, SimulationMemoryMode,
    SimulationMode, SimulationSession, SimulationStoryLength, UpdateSceneMemoryInput,
    UpdateSimulationParticipantInput, UpdateSimulationSessionInput,
    UpsertSimulationUserAvatarInput,
};
use super::proposal::{Preconditions, Proposal};
use super::write_execute::MutationExecution;

const MESSAGE_CONTENT_PREVIEW_CHARS: usize = 240;

fn map_app_err(call_id: &str, err: AppError) -> ToolError {
    let (code, message) = match &err {
        AppError::NotFound(msg) => ("NOT_FOUND", msg.clone()),
        AppError::Validation(msg) => (error_codes::INVALID_ARGUMENTS, msg.clone()),
        other => ("TOOL_EXECUTION_FAILED", other.to_string()),
    };
    ToolError::new(call_id, code, message)
}

fn map_mut_err(err: AppError) -> MutationExecution {
    let (code, message) = match &err {
        AppError::NotFound(msg) => ("NOT_FOUND", msg.clone()),
        AppError::Validation(msg) => (error_codes::INVALID_ARGUMENTS, msg.clone()),
        AppError::Unavailable(_) => ("DATABASE_UNAVAILABLE", err.to_string()),
        other => ("MUTATION_FAILED", other.to_string()),
    };
    MutationExecution::failed(code, message)
}

fn req_str<'a>(call: &'a ToolCall, key: &str) -> Result<&'a str, ToolError> {
    call.arguments
        .get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            ToolError::new(
                &call.call_id,
                error_codes::INVALID_ARGUMENTS,
                format!("{key} is required"),
            )
        })
}

fn opt_str<'a>(call: &'a ToolCall, key: &str) -> Option<&'a str> {
    call.arguments
        .get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn opt_str_allow_empty<'a>(call: &'a ToolCall, key: &str) -> Option<&'a str> {
    call.arguments.get(key).and_then(|v| v.as_str())
}

fn project_id_arg(call: &ToolCall) -> Result<String, ToolError> {
    Ok(req_str(call, "project_id")?.to_string())
}

fn truncate_preview(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_string();
    }
    let truncated: String = text.chars().take(max_chars).collect();
    format!("{truncated}…")
}

fn session_summary(session: &SimulationSession) -> Value {
    json!({
        "id": session.id,
        "project_id": session.project_id,
        "mode": session.mode.as_str(),
        "title": session.title,
        "status": session.status.as_str(),
        "scene_brief": session.scene_brief,
        "session_instructions": session.session_instructions,
        "memory_mode": session.memory_mode.as_str(),
        "story_length": session.story_length.as_str(),
        "provider_model": session.provider_model,
        "scene_config": {
            "location": session.scene_config.location,
            "time": session.scene_config.time,
            "atmosphere": session.scene_config.atmosphere,
            "background": session.scene_config.background,
            "objective": session.scene_config.objective,
            "conflict": session.scene_config.conflict,
            "constraints": session.scene_config.constraints,
        },
        "created_at": session.created_at,
        "updated_at": session.updated_at,
    })
}

fn require_session_in_project(
    connection: &Connection,
    project_id: &str,
    session_id: &str,
    call_id: &str,
) -> Result<SimulationSession, ToolError> {
    let session = simulation::require_session(connection, session_id)
        .map_err(|e| map_app_err(call_id, e))?;
    if session.project_id != project_id {
        return Err(ToolError::new(
            call_id,
            error_codes::INVALID_ARGUMENTS,
            "session_id does not belong to project_id",
        ));
    }
    Ok(session)
}

fn parse_mode(raw: &str, call_id: &str) -> Result<SimulationMode, ToolError> {
    match raw {
        "roleplay" => Ok(SimulationMode::Roleplay),
        "scene" => Ok(SimulationMode::Scene),
        other => Err(ToolError::new(
            call_id,
            error_codes::INVALID_ARGUMENTS,
            format!("mode must be roleplay or scene, got '{other}'"),
        )),
    }
}

fn parse_memory_mode(raw: &str, call_id: &str) -> Result<SimulationMemoryMode, ToolError> {
    SimulationMemoryMode::parse(raw).ok_or_else(|| {
        ToolError::new(
            call_id,
            error_codes::INVALID_ARGUMENTS,
            format!("invalid memory_mode '{raw}'"),
        )
    })
}

fn parse_story_length(raw: &str, call_id: &str) -> Result<SimulationStoryLength, ToolError> {
    SimulationStoryLength::parse(raw).ok_or_else(|| {
        ToolError::new(
            call_id,
            error_codes::INVALID_ARGUMENTS,
            format!("invalid story_length '{raw}'"),
        )
    })
}

fn parse_memory_kind(raw: &str, call_id: &str) -> Result<SceneMemoryKind, ToolError> {
    SceneMemoryKind::parse(raw).ok_or_else(|| {
        ToolError::new(
            call_id,
            error_codes::INVALID_ARGUMENTS,
            format!("invalid memory kind '{raw}'"),
        )
    })
}

fn scene_config_from_args(call: &ToolCall, base: SceneConfig) -> SceneConfig {
    let mut cfg = base;
    if let Some(v) = opt_str_allow_empty(call, "scene_location") {
        cfg.location = v.to_string();
    }
    if let Some(v) = opt_str_allow_empty(call, "scene_time") {
        cfg.time = v.to_string();
    }
    if let Some(v) = opt_str_allow_empty(call, "scene_atmosphere") {
        cfg.atmosphere = v.to_string();
    }
    if let Some(v) = opt_str_allow_empty(call, "scene_background") {
        cfg.background = v.to_string();
    }
    if let Some(v) = opt_str_allow_empty(call, "scene_objective") {
        cfg.objective = v.to_string();
    }
    if let Some(v) = opt_str_allow_empty(call, "scene_conflict") {
        cfg.conflict = v.to_string();
    }
    if let Some(v) = opt_str_allow_empty(call, "scene_constraints") {
        cfg.constraints = v.to_string();
    }
    cfg
}

fn has_scene_config_args(call: &ToolCall) -> bool {
    [
        "scene_location",
        "scene_time",
        "scene_atmosphere",
        "scene_background",
        "scene_objective",
        "scene_conflict",
        "scene_constraints",
    ]
    .iter()
    .any(|key| call.arguments.get(*key).is_some())
}

fn participant_owned_by_project(
    connection: &Connection,
    project_id: &str,
    participant_id: &str,
    call_id: &str,
) -> Result<(SimulationSession, simulation::SimulationParticipant), ToolError> {
    let participant = simulation::repository::get_participant_by_id(connection, participant_id)
        .map_err(|e| map_app_err(call_id, e))?
        .ok_or_else(|| {
            ToolError::new(
                call_id,
                "NOT_FOUND",
                format!("simulation participant not found: {participant_id}"),
            )
        })?;
    let session = require_session_in_project(connection, project_id, &participant.session_id, call_id)?;
    Ok((session, participant))
}

fn memory_owned_by_project(
    connection: &Connection,
    project_id: &str,
    memory_id: &str,
    call_id: &str,
) -> Result<(SimulationSession, simulation::SceneMemory), ToolError> {
    let memory = simulation::repository::get_scene_memory_by_id(connection, memory_id)
        .map_err(|e| map_app_err(call_id, e))?
        .ok_or_else(|| {
            ToolError::new(
                call_id,
                "NOT_FOUND",
                format!("scene memory not found: {memory_id}"),
            )
        })?;
    let session = require_session_in_project(connection, project_id, &memory.session_id, call_id)?;
    Ok((session, memory))
}

/// Execute one Simulation SAFE tool. Returns `None` if tool_id is not a Simulation SAFE tool.
pub fn try_execute_safe(
    connection: &Connection,
    tool_id: &str,
    call: &ToolCall,
) -> Option<Result<Value, ToolError>> {
    let result = match tool_id {
        "list_simulation_sessions" => exec_list_sessions(connection, call),
        "get_simulation_session" => exec_get_session(connection, call),
        "list_simulation_participants" => exec_list_participants(connection, call),
        "list_simulation_messages" => exec_list_messages(connection, call),
        "list_scene_memories" => exec_list_memories(connection, call),
        "list_simulation_character_types" => exec_list_character_types(connection, call),
        "list_simulation_character_candidates" => exec_list_character_candidates(connection, call),
        "open_simulation_session" => exec_open_session(connection, call),
        _ => return None,
    };
    Some(result)
}

fn exec_list_sessions(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = project_id_arg(call)?;
    let include_archived = call
        .arguments
        .get("include_archived")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let sessions = simulation::list_sessions(connection, &project_id, include_archived)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = sessions
        .into_iter()
        .map(|s| {
            json!({
                "id": s.id,
                "project_id": s.project_id,
                "mode": s.mode.as_str(),
                "title": s.title,
                "status": s.status.as_str(),
                "updated_at": s.updated_at,
                "created_at": s.created_at,
            })
        })
        .collect();
    Ok(json!({ "sessions": items }))
}

fn exec_get_session(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = project_id_arg(call)?;
    let session_id = req_str(call, "session_id")?;
    let session = require_session_in_project(connection, &project_id, session_id, &call.call_id)?;
    Ok(session_summary(&session))
}

fn exec_list_participants(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = project_id_arg(call)?;
    let session_id = req_str(call, "session_id")?;
    let _ = require_session_in_project(connection, &project_id, session_id, &call.call_id)?;
    let participants = simulation::list_participants(connection, session_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = participants
        .into_iter()
        .map(|p| {
            json!({
                "id": p.id,
                "session_id": p.session_id,
                "knowledge_entry_id": p.knowledge_entry_id,
                "display_name": p.display_name,
                "role": p.role.as_str(),
                "sort_order": p.sort_order,
            })
        })
        .collect();
    Ok(json!({ "participants": items }))
}

fn exec_list_messages(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = project_id_arg(call)?;
    let session_id = req_str(call, "session_id")?;
    let _ = require_session_in_project(connection, &project_id, session_id, &call.call_id)?;
    let messages = simulation::list_messages(connection, session_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = messages
        .into_iter()
        .map(|m| {
            json!({
                "id": m.id,
                "session_id": m.session_id,
                "speaker": m.speaker.as_str(),
                "status": m.status.as_str(),
                "participant_id": m.participant_id,
                "is_active_version": m.is_active_version,
                "content_preview": truncate_preview(&m.content, MESSAGE_CONTENT_PREVIEW_CHARS),
                "content_chars": m.content.chars().count(),
                "created_at": m.created_at,
            })
        })
        .collect();
    Ok(json!({ "messages": items }))
}

fn exec_list_memories(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = project_id_arg(call)?;
    let session_id = req_str(call, "session_id")?;
    let _ = require_session_in_project(connection, &project_id, session_id, &call.call_id)?;
    let include_inactive_timeline = call
        .arguments
        .get("include_inactive_timeline")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let memories = simulation::list_memories(
        connection,
        ListSceneMemoriesInput {
            session_id: session_id.to_string(),
            include_inactive_timeline,
        },
    )
    .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = memories
        .into_iter()
        .map(|view| {
            json!({
                "id": view.memory.id,
                "session_id": view.memory.session_id,
                "kind": view.memory.kind.as_str(),
                "content": view.memory.content,
                "subject": view.memory.subject,
                "on_active_timeline": view.on_active_timeline,
                "origin": view.memory.origin.as_str(),
            })
        })
        .collect();
    Ok(json!({ "memories": items }))
}

fn exec_list_character_types(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = project_id_arg(call)?;
    let types = simulation::list_character_types(connection, &project_id)
        .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = types
        .into_iter()
        .map(|t| {
            json!({
                "id": t.id,
                "name": t.name,
                "description": t.description,
                "is_preferred": t.is_preferred,
            })
        })
        .collect();
    Ok(json!({ "types": items }))
}

fn exec_list_character_candidates(
    connection: &Connection,
    call: &ToolCall,
) -> Result<Value, ToolError> {
    let library = call
        .arguments
        .get("library")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    let project_id = opt_str(call, "project_id").map(str::to_string);
    if !library && project_id.is_none() {
        return Err(ToolError::new(
            &call.call_id,
            error_codes::INVALID_ARGUMENTS,
            "project_id is required when library is false",
        ));
    }
    let candidates = simulation::list_character_candidates(
        connection,
        ListSimulationCharacterCandidatesInput {
            project_id,
            library,
            type_id: opt_str(call, "type_id").map(str::to_string),
            type_name: opt_str(call, "type_name").map(str::to_string),
            query: opt_str(call, "query").map(str::to_string),
        },
    )
    .map_err(|e| map_app_err(&call.call_id, e))?;
    let items: Vec<Value> = candidates
        .into_iter()
        .map(|c| {
            json!({
                "entry_id": c.entry_id,
                "project_id": c.project_id,
                "project_name": c.project_name,
                "name": c.name,
                "summary": c.summary,
                "type_id": c.type_id,
                "type_name": c.type_name,
                "updated_at": c.updated_at,
            })
        })
        .collect();
    Ok(json!({ "candidates": items }))
}

fn exec_open_session(connection: &Connection, call: &ToolCall) -> Result<Value, ToolError> {
    let project_id = project_id_arg(call)?;
    let session_id = req_str(call, "session_id")?;
    let session = require_session_in_project(connection, &project_id, session_id, &call.call_id)?;
    Ok(json!({
        "ok": true,
        "action": "open_simulation_session",
        "project_id": session.project_id,
        "session_id": session.id,
        "title": session.title,
        "mode": session.mode.as_str(),
        "status": session.status.as_str(),
    }))
}

/// Prepare a Simulation WRITE/DANGER proposal. Returns `None` if not a Simulation mutating tool.
pub fn try_prepare_proposal(
    connection: &Connection,
    tool_id: &str,
    call: &ToolCall,
    project_id: &str,
) -> Option<Result<(String, Option<Value>, Preconditions), ToolError>> {
    let result = match tool_id {
        "create_simulation_session" => prepare_create_session(call, project_id),
        "update_simulation_session" => prepare_update_session(connection, call, project_id),
        "archive_simulation_session" => prepare_archive_session(connection, call, project_id, true),
        "unarchive_simulation_session" => {
            prepare_archive_session(connection, call, project_id, false)
        }
        "create_simulation_participant" => {
            prepare_create_participant(connection, call, project_id)
        }
        "update_simulation_participant" => {
            prepare_update_participant(connection, call, project_id)
        }
        "refresh_simulation_participant" => {
            prepare_refresh_participant(connection, call, project_id)
        }
        "upsert_simulation_user_avatar" => prepare_upsert_avatar(connection, call, project_id),
        "create_scene_memory" => prepare_create_memory(connection, call, project_id),
        "update_scene_memory" => prepare_update_memory(connection, call, project_id),
        "confirm_scene_memory_candidate" => {
            prepare_confirm_candidate(connection, call, project_id)
        }
        "dismiss_scene_memory_candidate" => {
            prepare_dismiss_candidate(connection, call, project_id)
        }
        "delete_simulation_session" => prepare_delete_session(connection, call, project_id),
        "delete_simulation_participant" => {
            prepare_delete_participant(connection, call, project_id)
        }
        "delete_scene_memory" => prepare_delete_memory(connection, call, project_id),
        _ => return None,
    };
    Some(result)
}

fn prepare_create_session(
    call: &ToolCall,
    project_id: &str,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let mode = parse_mode(req_str(call, "mode")?, &call.call_id)?;
    let title = req_str(call, "title")?;
    Ok((
        format!("Create Simulation session \"{title}\" ({})", mode.as_str()),
        Some(json!({
            "action": "create_simulation_session",
            "project_id": project_id,
            "mode": mode.as_str(),
            "title": title,
        })),
        Preconditions {
            entity_kind: Some("simulation_session".into()),
            project_id: Some(project_id.to_string()),
            ..Default::default()
        },
    ))
}

fn prepare_update_session(
    connection: &Connection,
    call: &ToolCall,
    project_id: &str,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let session_id = req_str(call, "session_id")?;
    let session = require_session_in_project(connection, project_id, session_id, &call.call_id)?;
    let title = opt_str(call, "title").unwrap_or(session.title.as_str());
    Ok((
        format!("Update Simulation session \"{}\"", session.title),
        Some(json!({
            "action": "update_simulation_session",
            "session_id": session_id,
            "before": session_summary(&session),
            "title": title,
        })),
        Preconditions {
            entity_kind: Some("simulation_session".into()),
            entity_id: Some(session_id.to_string()),
            project_id: Some(project_id.to_string()),
            expected_updated_at: Some(session.updated_at),
            ..Default::default()
        },
    ))
}

fn prepare_archive_session(
    connection: &Connection,
    call: &ToolCall,
    project_id: &str,
    archive: bool,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let session_id = req_str(call, "session_id")?;
    let session = require_session_in_project(connection, project_id, session_id, &call.call_id)?;
    let action = if archive {
        "archive_simulation_session"
    } else {
        "unarchive_simulation_session"
    };
    let summary = if archive {
        format!("Archive Simulation session \"{}\"", session.title)
    } else {
        format!("Unarchive Simulation session \"{}\"", session.title)
    };
    Ok((
        summary,
        Some(json!({
            "action": action,
            "session_id": session_id,
            "title": session.title,
            "from_status": session.status.as_str(),
        })),
        Preconditions {
            entity_kind: Some("simulation_session".into()),
            entity_id: Some(session_id.to_string()),
            project_id: Some(project_id.to_string()),
            expected_updated_at: Some(session.updated_at),
            ..Default::default()
        },
    ))
}

fn prepare_create_participant(
    connection: &Connection,
    call: &ToolCall,
    project_id: &str,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let session_id = req_str(call, "session_id")?;
    let entry_id = req_str(call, "knowledge_entry_id")?;
    let session = require_session_in_project(connection, project_id, session_id, &call.call_id)?;
    Ok((
        format!(
            "Add participant to Simulation \"{}\" from knowledge entry",
            session.title
        ),
        Some(json!({
            "action": "create_simulation_participant",
            "session_id": session_id,
            "knowledge_entry_id": entry_id,
            "display_name": opt_str(call, "display_name"),
        })),
        Preconditions {
            entity_kind: Some("simulation_participant".into()),
            project_id: Some(project_id.to_string()),
            ..Default::default()
        },
    ))
}

fn prepare_update_participant(
    connection: &Connection,
    call: &ToolCall,
    project_id: &str,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let participant_id = req_str(call, "participant_id")?;
    let display_name = req_str(call, "display_name")?;
    let (_session, participant) =
        participant_owned_by_project(connection, project_id, participant_id, &call.call_id)?;
    Ok((
        format!(
            "Update Simulation participant \"{}\" → \"{display_name}\"",
            participant.display_name
        ),
        Some(json!({
            "action": "update_simulation_participant",
            "participant_id": participant_id,
            "before": {
                "display_name": participant.display_name,
                "snapshot_json": participant.snapshot_json,
            },
            "display_name": display_name,
        })),
        Preconditions {
            entity_kind: Some("simulation_participant".into()),
            entity_id: Some(participant_id.to_string()),
            project_id: Some(project_id.to_string()),
            ..Default::default()
        },
    ))
}

fn prepare_refresh_participant(
    connection: &Connection,
    call: &ToolCall,
    project_id: &str,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let participant_id = req_str(call, "participant_id")?;
    let (_session, participant) =
        participant_owned_by_project(connection, project_id, participant_id, &call.call_id)?;
    Ok((
        format!(
            "Refresh Simulation participant \"{}\" from Knowledge",
            participant.display_name
        ),
        Some(json!({
            "action": "refresh_simulation_participant",
            "participant_id": participant_id,
            "display_name": participant.display_name,
        })),
        Preconditions {
            entity_kind: Some("simulation_participant".into()),
            entity_id: Some(participant_id.to_string()),
            project_id: Some(project_id.to_string()),
            ..Default::default()
        },
    ))
}

fn prepare_upsert_avatar(
    connection: &Connection,
    call: &ToolCall,
    project_id: &str,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let session_id = req_str(call, "session_id")?;
    let session = require_session_in_project(connection, project_id, session_id, &call.call_id)?;
    Ok((
        format!("Set Roleplay player identity for \"{}\"", session.title),
        Some(json!({
            "action": "upsert_simulation_user_avatar",
            "session_id": session_id,
            "knowledge_entry_id": opt_str(call, "knowledge_entry_id"),
            "display_name": opt_str(call, "display_name"),
        })),
        Preconditions {
            entity_kind: Some("simulation_participant".into()),
            project_id: Some(project_id.to_string()),
            ..Default::default()
        },
    ))
}

fn prepare_create_memory(
    connection: &Connection,
    call: &ToolCall,
    project_id: &str,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let session_id = req_str(call, "session_id")?;
    let kind = parse_memory_kind(req_str(call, "kind")?, &call.call_id)?;
    let content = req_str(call, "content")?;
    let _ = require_session_in_project(connection, project_id, session_id, &call.call_id)?;
    Ok((
        format!("Create session memory ({})", kind.as_str()),
        Some(json!({
            "action": "create_scene_memory",
            "session_id": session_id,
            "kind": kind.as_str(),
            "content": content,
            "subject": opt_str(call, "subject"),
            "source_assistant_message_id": req_str(call, "source_assistant_message_id")?,
        })),
        Preconditions {
            entity_kind: Some("scene_memory".into()),
            project_id: Some(project_id.to_string()),
            ..Default::default()
        },
    ))
}

fn prepare_update_memory(
    connection: &Connection,
    call: &ToolCall,
    project_id: &str,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let memory_id = req_str(call, "memory_id")?;
    let kind = parse_memory_kind(req_str(call, "kind")?, &call.call_id)?;
    let content = req_str(call, "content")?;
    let (_session, memory) = memory_owned_by_project(connection, project_id, memory_id, &call.call_id)?;
    Ok((
        format!("Update session memory ({})", kind.as_str()),
        Some(json!({
            "action": "update_scene_memory",
            "memory_id": memory_id,
            "before": {
                "kind": memory.kind.as_str(),
                "content": memory.content,
                "subject": memory.subject,
            },
            "kind": kind.as_str(),
            "content": content,
            "subject": opt_str(call, "subject"),
        })),
        Preconditions {
            entity_kind: Some("scene_memory".into()),
            entity_id: Some(memory_id.to_string()),
            project_id: Some(project_id.to_string()),
            expected_updated_at: Some(memory.updated_at),
            ..Default::default()
        },
    ))
}

fn prepare_confirm_candidate(
    connection: &Connection,
    call: &ToolCall,
    project_id: &str,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let candidate_id = req_str(call, "candidate_id")?;
    let candidate = simulation::repository::get_candidate_by_id(connection, candidate_id)
        .map_err(|e| map_app_err(&call.call_id, e))?
        .ok_or_else(|| {
            ToolError::new(
                &call.call_id,
                "NOT_FOUND",
                format!("scene memory candidate not found: {candidate_id}"),
            )
        })?;
    let _ = require_session_in_project(connection, project_id, &candidate.session_id, &call.call_id)?;
    Ok((
        "Confirm session memory candidate".to_string(),
        Some(json!({
            "action": "confirm_scene_memory_candidate",
            "candidate_id": candidate_id,
            "session_id": candidate.session_id,
        })),
        Preconditions {
            entity_kind: Some("scene_memory".into()),
            project_id: Some(project_id.to_string()),
            ..Default::default()
        },
    ))
}

fn prepare_dismiss_candidate(
    connection: &Connection,
    call: &ToolCall,
    project_id: &str,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let candidate_id = req_str(call, "candidate_id")?;
    let candidate = simulation::repository::get_candidate_by_id(connection, candidate_id)
        .map_err(|e| map_app_err(&call.call_id, e))?
        .ok_or_else(|| {
            ToolError::new(
                &call.call_id,
                "NOT_FOUND",
                format!("scene memory candidate not found: {candidate_id}"),
            )
        })?;
    let _ = require_session_in_project(connection, project_id, &candidate.session_id, &call.call_id)?;
    Ok((
        "Dismiss session memory candidate".to_string(),
        Some(json!({
            "action": "dismiss_scene_memory_candidate",
            "candidate_id": candidate_id,
            "session_id": candidate.session_id,
        })),
        Preconditions {
            entity_kind: Some("scene_memory_candidate".into()),
            entity_id: Some(candidate_id.to_string()),
            project_id: Some(project_id.to_string()),
            ..Default::default()
        },
    ))
}

fn prepare_delete_session(
    connection: &Connection,
    call: &ToolCall,
    project_id: &str,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let session_id = req_str(call, "session_id")?;
    let session = require_session_in_project(connection, project_id, session_id, &call.call_id)?;
    Ok((
        format!(
            "Permanently delete Simulation session \"{}\" and all its messages/cast/memories",
            session.title
        ),
        Some(json!({
            "action": "delete_simulation_session",
            "session_id": session_id,
            "title": session.title,
            "mode": session.mode.as_str(),
        })),
        Preconditions {
            entity_kind: Some("simulation_session".into()),
            entity_id: Some(session_id.to_string()),
            project_id: Some(project_id.to_string()),
            expected_updated_at: Some(session.updated_at),
            ..Default::default()
        },
    ))
}

fn prepare_delete_participant(
    connection: &Connection,
    call: &ToolCall,
    project_id: &str,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let participant_id = req_str(call, "participant_id")?;
    let (_session, participant) =
        participant_owned_by_project(connection, project_id, participant_id, &call.call_id)?;
    Ok((
        format!(
            "Remove Simulation participant \"{}\"",
            participant.display_name
        ),
        Some(json!({
            "action": "delete_simulation_participant",
            "participant_id": participant_id,
            "display_name": participant.display_name,
            "session_id": participant.session_id,
        })),
        Preconditions {
            entity_kind: Some("simulation_participant".into()),
            entity_id: Some(participant_id.to_string()),
            project_id: Some(project_id.to_string()),
            ..Default::default()
        },
    ))
}

fn prepare_delete_memory(
    connection: &Connection,
    call: &ToolCall,
    project_id: &str,
) -> Result<(String, Option<Value>, Preconditions), ToolError> {
    let memory_id = req_str(call, "memory_id")?;
    let (_session, memory) = memory_owned_by_project(connection, project_id, memory_id, &call.call_id)?;
    Ok((
        format!("Delete session memory ({})", memory.kind.as_str()),
        Some(json!({
            "action": "delete_scene_memory",
            "memory_id": memory_id,
            "kind": memory.kind.as_str(),
            "content": memory.content,
            "session_id": memory.session_id,
        })),
        Preconditions {
            entity_kind: Some("scene_memory".into()),
            entity_id: Some(memory_id.to_string()),
            project_id: Some(project_id.to_string()),
            expected_updated_at: Some(memory.updated_at),
            ..Default::default()
        },
    ))
}

/// Execute a Simulation WRITE/DANGER proposal. Returns `None` if not a Simulation tool.
pub fn try_execute_mutating(connection: &Connection, proposal: &Proposal) -> Option<MutationExecution> {
    let result = match proposal.tool_id.as_str() {
        "create_simulation_session" => execute_create_session(connection, proposal),
        "update_simulation_session" => execute_update_session(connection, proposal),
        "archive_simulation_session" => execute_archive_session(connection, proposal, true),
        "unarchive_simulation_session" => execute_archive_session(connection, proposal, false),
        "create_simulation_participant" => execute_create_participant(connection, proposal),
        "update_simulation_participant" => execute_update_participant(connection, proposal),
        "refresh_simulation_participant" => execute_refresh_participant(connection, proposal),
        "upsert_simulation_user_avatar" => execute_upsert_avatar(connection, proposal),
        "create_scene_memory" => execute_create_memory(connection, proposal),
        "update_scene_memory" => execute_update_memory(connection, proposal),
        "confirm_scene_memory_candidate" => execute_confirm_candidate(connection, proposal),
        "dismiss_scene_memory_candidate" => execute_dismiss_candidate(connection, proposal),
        "delete_simulation_session" => execute_delete_session(connection, proposal),
        "delete_simulation_participant" => execute_delete_participant(connection, proposal),
        "delete_scene_memory" => execute_delete_memory(connection, proposal),
        _ => return None,
    };
    Some(result)
}

fn arg_str(args: &Value, key: &str) -> String {
    args.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string()
}

fn arg_opt_str(args: &Value, key: &str) -> Option<String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn execute_create_session(connection: &Connection, proposal: &Proposal) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let mode = match parse_mode(&arg_str(&proposal.arguments, "mode"), &proposal.call_id) {
        Ok(m) => m,
        Err(err) => return MutationExecution::failed(&err.code, err.message),
    };
    let title = arg_str(&proposal.arguments, "title");
    let participant_entry_ids = proposal
        .arguments
        .get("participant_entry_ids")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect::<Vec<_>>()
        });
    let scene_config = if has_scene_config_args_value(&proposal.arguments) {
        Some(scene_config_from_value(&proposal.arguments, SceneConfig::default()))
    } else {
        None
    };
    let memory_mode = match arg_opt_str(&proposal.arguments, "memory_mode") {
        Some(raw) => match SimulationMemoryMode::parse(&raw) {
            Some(m) => Some(m),
            None => {
                return MutationExecution::failed(
                    error_codes::INVALID_ARGUMENTS,
                    format!("invalid memory_mode '{raw}'"),
                )
            }
        },
        None => None,
    };
    let story_length = match arg_opt_str(&proposal.arguments, "story_length") {
        Some(raw) => match SimulationStoryLength::parse(&raw) {
            Some(m) => Some(m),
            None => {
                return MutationExecution::failed(
                    error_codes::INVALID_ARGUMENTS,
                    format!("invalid story_length '{raw}'"),
                )
            }
        },
        None => None,
    };
    match simulation::create_session(
        connection,
        CreateSimulationSessionInput {
            project_id,
            mode,
            title,
            scene_brief: arg_opt_str(&proposal.arguments, "scene_brief"),
            session_instructions: arg_opt_str(&proposal.arguments, "session_instructions"),
            scene_config,
            memory_mode,
            story_length,
            participant_entry_ids,
            provider_model: arg_opt_str(&proposal.arguments, "provider_model"),
        },
    ) {
        Ok(session) => MutationExecution::executed(
            json!({
                "ok": true,
                "action": "create_simulation_session",
                "session_id": session.id,
                "project_id": session.project_id,
                "title": session.title,
                "mode": session.mode.as_str(),
            }),
            format!("Created Simulation session \"{}\"", session.title),
        ),
        Err(err) => map_mut_err(err),
    }
}

fn has_scene_config_args_value(args: &Value) -> bool {
    [
        "scene_location",
        "scene_time",
        "scene_atmosphere",
        "scene_background",
        "scene_objective",
        "scene_conflict",
        "scene_constraints",
    ]
    .iter()
    .any(|key| args.get(*key).is_some())
}

fn scene_config_from_value(args: &Value, base: SceneConfig) -> SceneConfig {
    let mut cfg = base;
    if let Some(v) = args.get("scene_location").and_then(|v| v.as_str()) {
        cfg.location = v.to_string();
    }
    if let Some(v) = args.get("scene_time").and_then(|v| v.as_str()) {
        cfg.time = v.to_string();
    }
    if let Some(v) = args.get("scene_atmosphere").and_then(|v| v.as_str()) {
        cfg.atmosphere = v.to_string();
    }
    if let Some(v) = args.get("scene_background").and_then(|v| v.as_str()) {
        cfg.background = v.to_string();
    }
    if let Some(v) = args.get("scene_objective").and_then(|v| v.as_str()) {
        cfg.objective = v.to_string();
    }
    if let Some(v) = args.get("scene_conflict").and_then(|v| v.as_str()) {
        cfg.conflict = v.to_string();
    }
    if let Some(v) = args.get("scene_constraints").and_then(|v| v.as_str()) {
        cfg.constraints = v.to_string();
    }
    cfg
}

fn execute_update_session(connection: &Connection, proposal: &Proposal) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let session_id = arg_str(&proposal.arguments, "session_id");
    let existing = match simulation::require_session(connection, &session_id) {
        Ok(s) => s,
        Err(err) => return map_mut_err(err),
    };
    if existing.project_id != project_id {
        return MutationExecution::failed(
            error_codes::INVALID_ARGUMENTS,
            "session_id does not belong to project_id",
        );
    }
    if let Some(expected) = &proposal.preconditions.expected_updated_at {
        if &existing.updated_at != expected {
            return MutationExecution::conflict(
                "simulation session changed since the proposal was created",
            );
        }
    }
    let title = arg_opt_str(&proposal.arguments, "title").unwrap_or_else(|| existing.title.clone());
    let scene_config = if has_scene_config_args_value(&proposal.arguments) {
        Some(scene_config_from_value(
            &proposal.arguments,
            existing.scene_config.clone(),
        ))
    } else {
        None
    };
    let memory_mode = match arg_opt_str(&proposal.arguments, "memory_mode") {
        Some(raw) => match SimulationMemoryMode::parse(&raw) {
            Some(m) => Some(m),
            None => {
                return MutationExecution::failed(
                    error_codes::INVALID_ARGUMENTS,
                    format!("invalid memory_mode '{raw}'"),
                )
            }
        },
        None => None,
    };
    let story_length = match arg_opt_str(&proposal.arguments, "story_length") {
        Some(raw) => match SimulationStoryLength::parse(&raw) {
            Some(m) => Some(m),
            None => {
                return MutationExecution::failed(
                    error_codes::INVALID_ARGUMENTS,
                    format!("invalid story_length '{raw}'"),
                )
            }
        },
        None => None,
    };
    // UpdateSimulationSessionInput always takes title; optional fields replace when Some.
    // For scene_brief / session_instructions: only pass when present in args.
    let scene_brief = if proposal.arguments.get("scene_brief").is_some() {
        Some(
            proposal
                .arguments
                .get("scene_brief")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
        )
    } else {
        None
    };
    let session_instructions = if proposal.arguments.get("session_instructions").is_some() {
        Some(
            proposal
                .arguments
                .get("session_instructions")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
        )
    } else {
        None
    };
    match simulation::update_session(
        connection,
        UpdateSimulationSessionInput {
            id: session_id,
            title,
            scene_brief,
            session_instructions,
            scene_config,
            memory_mode,
            story_length,
            provider_model: if proposal.arguments.get("provider_model").is_some() {
                Some(
                    proposal
                        .arguments
                        .get("provider_model")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                )
            } else {
                None
            },
        },
    ) {
        Ok(session) => MutationExecution::executed(
            json!({
                "ok": true,
                "action": "update_simulation_session",
                "session_id": session.id,
                "project_id": session.project_id,
                "title": session.title,
            }),
            format!("Updated Simulation session \"{}\"", session.title),
        ),
        Err(err) => map_mut_err(err),
    }
}

fn execute_archive_session(
    connection: &Connection,
    proposal: &Proposal,
    archive: bool,
) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let session_id = arg_str(&proposal.arguments, "session_id");
    let existing = match simulation::require_session(connection, &session_id) {
        Ok(s) => s,
        Err(err) => return map_mut_err(err),
    };
    if existing.project_id != project_id {
        return MutationExecution::failed(
            error_codes::INVALID_ARGUMENTS,
            "session_id does not belong to project_id",
        );
    }
    let result = if archive {
        simulation::archive_session(connection, &session_id)
    } else {
        simulation::unarchive_session(connection, &session_id)
    };
    match result {
        Ok(session) => {
            let action = if archive {
                "archive_simulation_session"
            } else {
                "unarchive_simulation_session"
            };
            MutationExecution::executed(
                json!({
                    "ok": true,
                    "action": action,
                    "session_id": session.id,
                    "project_id": session.project_id,
                    "title": session.title,
                    "status": session.status.as_str(),
                }),
                if archive {
                    format!("Archived Simulation session \"{}\"", session.title)
                } else {
                    format!("Unarchived Simulation session \"{}\"", session.title)
                },
            )
        }
        Err(err) => map_mut_err(err),
    }
}

fn execute_create_participant(connection: &Connection, proposal: &Proposal) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let session_id = arg_str(&proposal.arguments, "session_id");
    match simulation::require_session(connection, &session_id) {
        Ok(s) if s.project_id == project_id => {}
        Ok(_) => {
            return MutationExecution::failed(
                error_codes::INVALID_ARGUMENTS,
                "session_id does not belong to project_id",
            )
        }
        Err(err) => return map_mut_err(err),
    }
    match simulation::create_participant(
        connection,
        CreateSimulationParticipantInput {
            session_id,
            knowledge_entry_id: arg_str(&proposal.arguments, "knowledge_entry_id"),
            display_name: arg_opt_str(&proposal.arguments, "display_name"),
            role: None,
            sort_order: None,
        },
    ) {
        Ok(p) => MutationExecution::executed(
            json!({
                "ok": true,
                "action": "create_simulation_participant",
                "participant_id": p.id,
                "session_id": p.session_id,
                "project_id": project_id,
                "display_name": p.display_name,
            }),
            format!("Added Simulation participant \"{}\"", p.display_name),
        ),
        Err(err) => map_mut_err(err),
    }
}

fn execute_update_participant(connection: &Connection, proposal: &Proposal) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let participant_id = arg_str(&proposal.arguments, "participant_id");
    match participant_owned_by_project(connection, &project_id, &participant_id, &proposal.call_id)
    {
        Ok(_) => {}
        Err(err) => return MutationExecution::failed(&err.code, err.message),
    }
    match simulation::update_participant(
        connection,
        UpdateSimulationParticipantInput {
            id: participant_id.clone(),
            display_name: arg_str(&proposal.arguments, "display_name"),
            summary: arg_opt_str(&proposal.arguments, "summary"),
            content: arg_opt_str(&proposal.arguments, "content"),
            custom_fields: arg_opt_str(&proposal.arguments, "custom_fields"),
        },
    ) {
        Ok(p) => MutationExecution::executed(
            json!({
                "ok": true,
                "action": "update_simulation_participant",
                "participant_id": p.id,
                "session_id": p.session_id,
                "project_id": project_id,
                "display_name": p.display_name,
            }),
            format!("Updated Simulation participant \"{}\"", p.display_name),
        ),
        Err(err) => map_mut_err(err),
    }
}

fn execute_refresh_participant(connection: &Connection, proposal: &Proposal) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let participant_id = arg_str(&proposal.arguments, "participant_id");
    match participant_owned_by_project(connection, &project_id, &participant_id, &proposal.call_id)
    {
        Ok(_) => {}
        Err(err) => return MutationExecution::failed(&err.code, err.message),
    }
    match simulation::refresh_participant(connection, &participant_id) {
        Ok(p) => MutationExecution::executed(
            json!({
                "ok": true,
                "action": "refresh_simulation_participant",
                "participant_id": p.id,
                "session_id": p.session_id,
                "project_id": project_id,
                "display_name": p.display_name,
            }),
            format!("Refreshed Simulation participant \"{}\"", p.display_name),
        ),
        Err(err) => map_mut_err(err),
    }
}

fn execute_upsert_avatar(connection: &Connection, proposal: &Proposal) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let session_id = arg_str(&proposal.arguments, "session_id");
    match simulation::require_session(connection, &session_id) {
        Ok(s) if s.project_id == project_id => {}
        Ok(_) => {
            return MutationExecution::failed(
                error_codes::INVALID_ARGUMENTS,
                "session_id does not belong to project_id",
            )
        }
        Err(err) => return map_mut_err(err),
    }
    match simulation::upsert_user_avatar(
        connection,
        UpsertSimulationUserAvatarInput {
            session_id,
            knowledge_entry_id: arg_opt_str(&proposal.arguments, "knowledge_entry_id"),
            display_name: arg_opt_str(&proposal.arguments, "display_name"),
            summary: arg_opt_str(&proposal.arguments, "summary"),
            content: arg_opt_str(&proposal.arguments, "content"),
            custom_fields: arg_opt_str(&proposal.arguments, "custom_fields"),
        },
    ) {
        Ok(p) => MutationExecution::executed(
            json!({
                "ok": true,
                "action": "upsert_simulation_user_avatar",
                "participant_id": p.id,
                "session_id": p.session_id,
                "project_id": project_id,
                "display_name": p.display_name,
            }),
            format!("Set player identity \"{}\"", p.display_name),
        ),
        Err(err) => map_mut_err(err),
    }
}

fn execute_create_memory(connection: &Connection, proposal: &Proposal) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let session_id = arg_str(&proposal.arguments, "session_id");
    match simulation::require_session(connection, &session_id) {
        Ok(s) if s.project_id == project_id => {}
        Ok(_) => {
            return MutationExecution::failed(
                error_codes::INVALID_ARGUMENTS,
                "session_id does not belong to project_id",
            )
        }
        Err(err) => return map_mut_err(err),
    }
    let kind = match SceneMemoryKind::parse(&arg_str(&proposal.arguments, "kind")) {
        Some(k) => k,
        None => {
            return MutationExecution::failed(error_codes::INVALID_ARGUMENTS, "invalid memory kind")
        }
    };
    match simulation::create_memory(
        connection,
        CreateSceneMemoryInput {
            session_id,
            kind,
            content: arg_str(&proposal.arguments, "content"),
            subject: arg_opt_str(&proposal.arguments, "subject"),
            source_assistant_message_id: arg_str(
                &proposal.arguments,
                "source_assistant_message_id",
            ),
        },
    ) {
        Ok(memory) => MutationExecution::executed(
            json!({
                "ok": true,
                "action": "create_scene_memory",
                "memory_id": memory.id,
                "session_id": memory.session_id,
                "project_id": project_id,
                "kind": memory.kind.as_str(),
            }),
            format!("Created session memory ({})", memory.kind.as_str()),
        ),
        Err(err) => map_mut_err(err),
    }
}

fn execute_update_memory(connection: &Connection, proposal: &Proposal) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let memory_id = arg_str(&proposal.arguments, "memory_id");
    match memory_owned_by_project(connection, &project_id, &memory_id, &proposal.call_id) {
        Ok((session, memory)) => {
            if let Some(expected) = &proposal.preconditions.expected_updated_at {
                if &memory.updated_at != expected {
                    return MutationExecution::conflict(
                        "scene memory changed since the proposal was created",
                    );
                }
            }
            let _ = session;
        }
        Err(err) => return MutationExecution::failed(&err.code, err.message),
    }
    let kind = match SceneMemoryKind::parse(&arg_str(&proposal.arguments, "kind")) {
        Some(k) => k,
        None => {
            return MutationExecution::failed(error_codes::INVALID_ARGUMENTS, "invalid memory kind")
        }
    };
    match simulation::update_memory(
        connection,
        UpdateSceneMemoryInput {
            id: memory_id.clone(),
            kind,
            content: arg_str(&proposal.arguments, "content"),
            subject: arg_opt_str(&proposal.arguments, "subject"),
        },
    ) {
        Ok(memory) => MutationExecution::executed(
            json!({
                "ok": true,
                "action": "update_scene_memory",
                "memory_id": memory.id,
                "session_id": memory.session_id,
                "project_id": project_id,
                "kind": memory.kind.as_str(),
            }),
            format!("Updated session memory ({})", memory.kind.as_str()),
        ),
        Err(err) => map_mut_err(err),
    }
}

fn execute_confirm_candidate(connection: &Connection, proposal: &Proposal) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let candidate_id = arg_str(&proposal.arguments, "candidate_id");
    let candidate = match simulation::repository::get_candidate_by_id(connection, &candidate_id) {
        Ok(Some(c)) => c,
        Ok(None) => {
            return MutationExecution::failed(
                "NOT_FOUND",
                format!("scene memory candidate not found: {candidate_id}"),
            )
        }
        Err(err) => return map_mut_err(err),
    };
    match simulation::require_session(connection, &candidate.session_id) {
        Ok(s) if s.project_id == project_id => {}
        Ok(_) => {
            return MutationExecution::failed(
                error_codes::INVALID_ARGUMENTS,
                "candidate does not belong to project_id",
            )
        }
        Err(err) => return map_mut_err(err),
    }
    let kind = match arg_opt_str(&proposal.arguments, "kind") {
        Some(raw) => match SceneMemoryKind::parse(&raw) {
            Some(k) => Some(k),
            None => {
                return MutationExecution::failed(
                    error_codes::INVALID_ARGUMENTS,
                    "invalid memory kind",
                )
            }
        },
        None => None,
    };
    match simulation::confirm_candidate(
        connection,
        ConfirmSceneMemoryCandidateInput {
            id: candidate_id,
            kind,
            content: arg_opt_str(&proposal.arguments, "content"),
            subject: arg_opt_str(&proposal.arguments, "subject"),
        },
    ) {
        Ok(memory) => MutationExecution::executed(
            json!({
                "ok": true,
                "action": "confirm_scene_memory_candidate",
                "memory_id": memory.id,
                "session_id": memory.session_id,
                "project_id": project_id,
            }),
            "Confirmed session memory candidate",
        ),
        Err(err) => map_mut_err(err),
    }
}

fn execute_dismiss_candidate(connection: &Connection, proposal: &Proposal) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let candidate_id = arg_str(&proposal.arguments, "candidate_id");
    let candidate = match simulation::repository::get_candidate_by_id(connection, &candidate_id) {
        Ok(Some(c)) => c,
        Ok(None) => {
            return MutationExecution::failed(
                "NOT_FOUND",
                format!("scene memory candidate not found: {candidate_id}"),
            )
        }
        Err(err) => return map_mut_err(err),
    };
    match simulation::require_session(connection, &candidate.session_id) {
        Ok(s) if s.project_id == project_id => {}
        Ok(_) => {
            return MutationExecution::failed(
                error_codes::INVALID_ARGUMENTS,
                "candidate does not belong to project_id",
            )
        }
        Err(err) => return map_mut_err(err),
    }
    match simulation::dismiss_candidate(connection, &candidate_id) {
        Ok(()) => MutationExecution::executed(
            json!({
                "ok": true,
                "action": "dismiss_scene_memory_candidate",
                "candidate_id": candidate_id,
                "project_id": project_id,
            }),
            "Dismissed session memory candidate",
        ),
        Err(err) => map_mut_err(err),
    }
}

fn execute_delete_session(connection: &Connection, proposal: &Proposal) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let session_id = arg_str(&proposal.arguments, "session_id");
    let existing = match simulation::require_session(connection, &session_id) {
        Ok(s) => s,
        Err(err) => return map_mut_err(err),
    };
    if existing.project_id != project_id {
        return MutationExecution::failed(
            error_codes::INVALID_ARGUMENTS,
            "session_id does not belong to project_id",
        );
    }
    match simulation::delete_session(connection, &session_id) {
        Ok(()) => MutationExecution::executed(
            json!({
                "ok": true,
                "action": "delete_simulation_session",
                "session_id": session_id,
                "project_id": project_id,
                "title": existing.title,
            }),
            format!("Deleted Simulation session \"{}\"", existing.title),
        ),
        Err(err) => map_mut_err(err),
    }
}

fn execute_delete_participant(connection: &Connection, proposal: &Proposal) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let participant_id = arg_str(&proposal.arguments, "participant_id");
    let display_name =
        match participant_owned_by_project(connection, &project_id, &participant_id, &proposal.call_id)
        {
            Ok((_s, p)) => p.display_name,
            Err(err) => return MutationExecution::failed(&err.code, err.message),
        };
    match simulation::delete_participant(connection, &participant_id) {
        Ok(()) => MutationExecution::executed(
            json!({
                "ok": true,
                "action": "delete_simulation_participant",
                "participant_id": participant_id,
                "project_id": project_id,
                "display_name": display_name,
            }),
            format!("Removed Simulation participant \"{display_name}\""),
        ),
        Err(err) => map_mut_err(err),
    }
}

fn execute_delete_memory(connection: &Connection, proposal: &Proposal) -> MutationExecution {
    let project_id = arg_str(&proposal.arguments, "project_id");
    let memory_id = arg_str(&proposal.arguments, "memory_id");
    match memory_owned_by_project(connection, &project_id, &memory_id, &proposal.call_id) {
        Ok(_) => {}
        Err(err) => return MutationExecution::failed(&err.code, err.message),
    }
    match simulation::soft_delete_memory(connection, &memory_id) {
        Ok(()) => MutationExecution::executed(
            json!({
                "ok": true,
                "action": "delete_scene_memory",
                "memory_id": memory_id,
                "project_id": project_id,
            }),
            "Deleted session memory",
        ),
        Err(err) => map_mut_err(err),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::tool::types::{RiskTier, ScopeClass, ToolDeclaration, ToolId};
    use crate::db::open_memory_migrated;
    use crate::models::CreateProjectInput;
    use crate::services::project_service;

    fn safe_decl(id: &str) -> ToolDeclaration {
        ToolDeclaration {
            id: ToolId::new(id),
            name: id.into(),
            description: "t".into(),
            parameters: json!({}),
            risk_tier: RiskTier::Safe,
            scope_class: ScopeClass::ProjectContent,
            requires_project: true,
        }
    }

    fn call(id: &str, args: Value) -> ToolCall {
        ToolCall {
            call_id: "c1".into(),
            tool_id: ToolId::new(id),
            arguments: args,
        }
    }

    #[test]
    fn open_session_rejects_cross_project() {
        let conn = open_memory_migrated().unwrap();
        let p1 = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "A".into(),
                description: None,
                status: None,
                writing_format: None,
            },
        )
        .unwrap();
        let p2 = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "B".into(),
                description: None,
                status: None,
                writing_format: None,
            },
        )
        .unwrap();
        let session = simulation::create_session(
            &conn,
            CreateSimulationSessionInput {
                project_id: p1.id.clone(),
                mode: SimulationMode::Roleplay,
                title: "Rain".into(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                story_length: None,
                participant_entry_ids: None,
                provider_model: None,
            },
        )
        .unwrap();
        let tool_call = call(
            "open_simulation_session",
            json!({
                "project_id": p2.id,
                "session_id": session.id,
            }),
        );
        let err = try_execute_safe(&conn, "open_simulation_session", &tool_call)
            .unwrap()
            .unwrap_err();
        assert_eq!(err.code, error_codes::INVALID_ARGUMENTS);
        let _ = safe_decl("open_simulation_session");
    }

    #[test]
    fn create_session_write_round_trip() {
        let conn = open_memory_migrated().unwrap();
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Sim".into(),
                description: None,
                status: None,
                writing_format: None,
            },
        )
        .unwrap();
        let tool_call = call(
            "create_simulation_session",
            json!({
                "project_id": project.id,
                "mode": "roleplay",
                "title": "Night watch",
            }),
        );
        let prepared = try_prepare_proposal(
            &conn,
            "create_simulation_session",
            &tool_call,
            &project.id,
        )
        .unwrap()
        .unwrap();
        let proposal = Proposal {
            proposal_id: "p1".into(),
            task_id: "t1".into(),
            call_id: tool_call.call_id.clone(),
            tool_id: "create_simulation_session".into(),
            risk_tier: RiskTier::Write,
            args_hash: "h".into(),
            arguments: tool_call.arguments.clone(),
            project_id: Some(project.id.clone()),
            human_summary: prepared.0,
            preview: prepared.1,
            preconditions: prepared.2,
            status: super::super::proposal::ProposalStatus::Pending,
            created_at_ms: 0,
            ticket: None,
        };
        let exec = try_execute_mutating(&conn, &proposal).unwrap();
        assert_eq!(
            exec.status,
            super::super::proposal::ProposalStatus::Executed
        );
        let session_id = exec
            .payload
            .get("session_id")
            .and_then(|v| v.as_str())
            .unwrap();
        let listed = simulation::list_sessions(&conn, &project.id, false).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].id, session_id);
        assert_eq!(listed[0].title, "Night watch");
    }
}
