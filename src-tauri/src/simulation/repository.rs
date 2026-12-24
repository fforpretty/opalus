use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;
use crate::simulation::models::{
    SceneConfig, SceneMemory, SceneMemoryCandidate, SceneMemoryCandidateStatus, SceneMemoryExtraction,
    SceneMemoryExtractionStatus, SceneMemoryKind, SceneMemoryOrigin, SimulationEffectiveMemoryMode,
    SimulationMemoryMode, SimulationMessage, SimulationMessageStatus, SimulationMode,
    SimulationParticipant, SimulationParticipantRole, SimulationSession, SimulationSessionStatus,
    SimulationSpeaker, SimulationStoryLength,
};

pub fn insert_session(connection: &Connection, session: &SimulationSession) -> Result<(), AppError> {
    let scene_config_json = serialize_scene_config(&session.scene_config)?;
    connection.execute(
        "INSERT INTO simulation_sessions (
            id, project_id, mode, title, status, scene_brief, session_instructions,
            provider_model, created_at, updated_at, scene_config_json, memory_mode, story_length
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            session.id,
            session.project_id,
            session.mode.as_str(),
            session.title,
            session.status.as_str(),
            session.scene_brief,
            session.session_instructions,
            session.provider_model,
            session.created_at,
            session.updated_at,
            scene_config_json,
            session.memory_mode.as_str(),
            session.story_length.as_str(),
        ],
    )?;
    Ok(())
}

pub fn list_sessions_by_project(
    connection: &Connection,
    project_id: &str,
    include_archived: bool,
) -> Result<Vec<SimulationSession>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, project_id, mode, title, status, scene_brief, session_instructions,
                provider_model, created_at, updated_at, scene_config_json, memory_mode, story_length
         FROM simulation_sessions
         WHERE project_id = ?1
           AND (?2 OR status = 'active')
         ORDER BY updated_at DESC, created_at DESC",
    )?;
    let rows = statement.query_map(params![project_id, include_archived], map_session)?;
    let mut sessions = Vec::new();
    for row in rows {
        sessions.push(row?);
    }
    Ok(sessions)
}

pub fn get_session_by_id(
    connection: &Connection,
    id: &str,
) -> Result<Option<SimulationSession>, AppError> {
    connection
        .query_row(
            "SELECT id, project_id, mode, title, status, scene_brief, session_instructions,
                    provider_model, created_at, updated_at, scene_config_json, memory_mode, story_length
             FROM simulation_sessions
             WHERE id = ?1",
            [id],
            map_session,
        )
        .optional()
        .map_err(AppError::from)
}

pub fn update_session(
    connection: &Connection,
    session: &SimulationSession,
) -> Result<(), AppError> {
    let scene_config_json = serialize_scene_config(&session.scene_config)?;
    let changed = connection.execute(
        "UPDATE simulation_sessions
         SET title = ?2, status = ?3, scene_brief = ?4, session_instructions = ?5,
             provider_model = ?6, updated_at = ?7, scene_config_json = ?8, memory_mode = ?9,
             story_length = ?10
         WHERE id = ?1",
        params![
            session.id,
            session.title,
            session.status.as_str(),
            session.scene_brief,
            session.session_instructions,
            session.provider_model,
            session.updated_at,
            scene_config_json,
            session.memory_mode.as_str(),
            session.story_length.as_str(),
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "simulation session not found: {}",
            session.id
        )));
    }
    Ok(())
}

pub fn touch_session_updated_at(
    connection: &Connection,
    session_id: &str,
    updated_at: &str,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE simulation_sessions SET updated_at = ?2 WHERE id = ?1",
        params![session_id, updated_at],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "simulation session not found: {session_id}"
        )));
    }
    Ok(())
}

pub fn delete_session(connection: &Connection, id: &str) -> Result<(), AppError> {
    let changed = connection.execute("DELETE FROM simulation_sessions WHERE id = ?1", [id])?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "simulation session not found: {id}"
        )));
    }
    Ok(())
}

pub fn insert_participant(
    connection: &Connection,
    participant: &SimulationParticipant,
) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO simulation_participants (
            id, session_id, knowledge_entry_id, display_name, snapshot_json,
            snapshot_entry_updated_at, role, sort_order, created_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            participant.id,
            participant.session_id,
            participant.knowledge_entry_id,
            participant.display_name,
            participant.snapshot_json,
            participant.snapshot_entry_updated_at,
            participant.role.as_str(),
            participant.sort_order,
            participant.created_at,
        ],
    )?;
    Ok(())
}

pub fn list_participants_by_session(
    connection: &Connection,
    session_id: &str,
) -> Result<Vec<SimulationParticipant>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, session_id, knowledge_entry_id, display_name, snapshot_json,
                snapshot_entry_updated_at, role, sort_order, created_at
         FROM simulation_participants
         WHERE session_id = ?1
         ORDER BY sort_order ASC, created_at ASC",
    )?;
    let rows = statement.query_map([session_id], map_participant)?;
    let mut participants = Vec::new();
    for row in rows {
        participants.push(row?);
    }
    Ok(participants)
}

pub fn get_participant_by_id(
    connection: &Connection,
    id: &str,
) -> Result<Option<SimulationParticipant>, AppError> {
    connection
        .query_row(
            "SELECT id, session_id, knowledge_entry_id, display_name, snapshot_json,
                    snapshot_entry_updated_at, role, sort_order, created_at
             FROM simulation_participants
             WHERE id = ?1",
            [id],
            map_participant,
        )
        .optional()
        .map_err(AppError::from)
}

pub fn update_participant_snapshot(
    connection: &Connection,
    participant: &SimulationParticipant,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE simulation_participants
         SET knowledge_entry_id = ?2,
             display_name = ?3,
             snapshot_json = ?4,
             snapshot_entry_updated_at = ?5
         WHERE id = ?1",
        params![
            participant.id,
            participant.knowledge_entry_id,
            participant.display_name,
            participant.snapshot_json,
            participant.snapshot_entry_updated_at,
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "simulation participant not found: {}",
            participant.id
        )));
    }
    Ok(())
}

pub fn delete_participant(connection: &Connection, id: &str) -> Result<(), AppError> {
    let changed =
        connection.execute("DELETE FROM simulation_participants WHERE id = ?1", [id])?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "simulation participant not found: {id}"
        )));
    }
    Ok(())
}

pub fn get_user_avatar_for_session(
    connection: &Connection,
    session_id: &str,
) -> Result<Option<SimulationParticipant>, AppError> {
    connection
        .query_row(
            "SELECT id, session_id, knowledge_entry_id, display_name, snapshot_json,
                    snapshot_entry_updated_at, role, sort_order, created_at
             FROM simulation_participants
             WHERE session_id = ?1 AND role = 'user_avatar'
             LIMIT 1",
            [session_id],
            map_participant,
        )
        .optional()
        .map_err(AppError::from)
}

pub fn delete_user_avatar_for_session(
    connection: &Connection,
    session_id: &str,
) -> Result<usize, AppError> {
    let changed = connection.execute(
        "DELETE FROM simulation_participants
         WHERE session_id = ?1 AND role = 'user_avatar'",
        [session_id],
    )?;
    Ok(changed)
}

/// True when the knowledge entry is already cast as any role in this session.
pub fn session_has_entry(
    connection: &Connection,
    session_id: &str,
    knowledge_entry_id: &str,
) -> Result<bool, AppError> {
    let count: i64 = connection.query_row(
        "SELECT COUNT(*) FROM simulation_participants
         WHERE session_id = ?1 AND knowledge_entry_id = ?2",
        params![session_id, knowledge_entry_id],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

pub fn insert_message(connection: &Connection, message: &SimulationMessage) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO simulation_messages (
            id, session_id, parent_message_id, seq, speaker, participant_id,
            content, status, response_group_id, version_index, is_active_version,
            created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            message.id,
            message.session_id,
            message.parent_message_id,
            message.seq,
            message.speaker.as_str(),
            message.participant_id,
            message.content,
            message.status.as_str(),
            message.response_group_id,
            message.version_index,
            if message.is_active_version { 1 } else { 0 },
            message.created_at,
            message.updated_at,
        ],
    )?;
    Ok(())
}

pub fn list_messages_by_session(
    connection: &Connection,
    session_id: &str,
) -> Result<Vec<SimulationMessage>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, session_id, parent_message_id, seq, speaker, participant_id,
                content, status, response_group_id, version_index, is_active_version,
                created_at, updated_at
         FROM simulation_messages
         WHERE session_id = ?1
         ORDER BY seq ASC",
    )?;
    let rows = statement.query_map([session_id], map_message)?;
    let mut messages = Vec::new();
    for row in rows {
        messages.push(row?);
    }
    Ok(messages)
}

/// Unicode scalar count of active complete assistant bodies (Scene generated text).
pub fn count_active_complete_assistant_chars(
    connection: &Connection,
    session_id: &str,
) -> Result<usize, AppError> {
    let messages = list_messages_by_session(connection, session_id)?;
    Ok(messages
        .iter()
        .filter(|m| {
            m.speaker == SimulationSpeaker::Assistant
                && m.status == SimulationMessageStatus::Complete
                && m.is_active_version
        })
        .map(|m| m.content.chars().count())
        .sum())
}

pub fn list_messages_by_response_group(
    connection: &Connection,
    session_id: &str,
    response_group_id: &str,
) -> Result<Vec<SimulationMessage>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, session_id, parent_message_id, seq, speaker, participant_id,
                content, status, response_group_id, version_index, is_active_version,
                created_at, updated_at
         FROM simulation_messages
         WHERE session_id = ?1 AND response_group_id = ?2
         ORDER BY version_index ASC, seq ASC",
    )?;
    let rows = statement.query_map(params![session_id, response_group_id], map_message)?;
    let mut messages = Vec::new();
    for row in rows {
        messages.push(row?);
    }
    Ok(messages)
}

pub fn get_message_by_id(
    connection: &Connection,
    id: &str,
) -> Result<Option<SimulationMessage>, AppError> {
    connection
        .query_row(
            "SELECT id, session_id, parent_message_id, seq, speaker, participant_id,
                    content, status, response_group_id, version_index, is_active_version,
                    created_at, updated_at
             FROM simulation_messages
             WHERE id = ?1",
            [id],
            map_message,
        )
        .optional()
        .map_err(AppError::from)
}

pub fn next_version_index(
    connection: &Connection,
    response_group_id: &str,
) -> Result<i64, AppError> {
    let next: i64 = connection.query_row(
        "SELECT COALESCE(MAX(version_index), 0) + 1
         FROM simulation_messages
         WHERE response_group_id = ?1",
        [response_group_id],
        |row| row.get(0),
    )?;
    Ok(next)
}

/// Clear active flag for every row of `speaker` in the group (no new active row).
pub fn deactivate_speaker_versions(
    connection: &Connection,
    session_id: &str,
    response_group_id: &str,
    speaker: SimulationSpeaker,
    updated_at: &str,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE simulation_messages
         SET is_active_version = 0, updated_at = ?4
         WHERE session_id = ?1
           AND response_group_id = ?2
           AND speaker = ?3
           AND is_active_version = 1",
        params![session_id, response_group_id, speaker.as_str(), updated_at],
    )?;
    Ok(())
}

/// Clear active flag for every row of `speaker` in the group, then mark `message_id` active.
pub fn set_active_speaker_version(
    connection: &Connection,
    session_id: &str,
    response_group_id: &str,
    message_id: &str,
    speaker: SimulationSpeaker,
    updated_at: &str,
) -> Result<(), AppError> {
    deactivate_speaker_versions(
        connection,
        session_id,
        response_group_id,
        speaker,
        updated_at,
    )?;
    let changed = connection.execute(
        "UPDATE simulation_messages
         SET is_active_version = 1, updated_at = ?5
         WHERE id = ?1
           AND session_id = ?2
           AND response_group_id = ?3
           AND speaker = ?4
           AND status = 'complete'",
        params![
            message_id,
            session_id,
            response_group_id,
            speaker.as_str(),
            updated_at
        ],
    )?;
    if changed == 0 {
        return Err(AppError::Validation(format!(
            "cannot activate message: not a complete {} version in this group",
            speaker.as_str()
        )));
    }
    Ok(())
}

/// Clear active flag for every assistant in the group, then mark `message_id` active.
pub fn set_active_assistant_version(
    connection: &Connection,
    session_id: &str,
    response_group_id: &str,
    message_id: &str,
    updated_at: &str,
) -> Result<(), AppError> {
    set_active_speaker_version(
        connection,
        session_id,
        response_group_id,
        message_id,
        SimulationSpeaker::Assistant,
        updated_at,
    )
}

/// Director response_group shared by any user revision in `user_response_group_id`.
pub fn director_group_for_user_group(
    connection: &Connection,
    session_id: &str,
    user_response_group_id: &str,
) -> Result<Option<String>, AppError> {
    let users = list_messages_by_response_group(connection, session_id, user_response_group_id)?;
    for user in users
        .iter()
        .filter(|m| m.speaker == SimulationSpeaker::User)
    {
        if let Some(director_id) = user.parent_message_id.as_deref() {
            if let Some(director) = get_message_by_id(connection, director_id)? {
                if director.session_id == session_id
                    && director.speaker == SimulationSpeaker::Director
                {
                    return Ok(Some(director.response_group_id));
                }
            }
        }
    }
    Ok(None)
}

/// Activate an assistant version and the User / Director revision it was generated from.
/// Association is `assistant.parent → user` and `user.parent → director` (optional).
pub fn activate_assistant_timeline(
    connection: &Connection,
    session_id: &str,
    assistant: &SimulationMessage,
    updated_at: &str,
) -> Result<(), AppError> {
    if assistant.session_id != session_id {
        return Err(AppError::Validation(
            "assistant message does not belong to this simulation session".to_string(),
        ));
    }
    if assistant.speaker != SimulationSpeaker::Assistant {
        return Err(AppError::Validation(
            "only assistant message versions can be activated".to_string(),
        ));
    }
    set_active_assistant_version(
        connection,
        session_id,
        &assistant.response_group_id,
        &assistant.id,
        updated_at,
    )?;

    let user_id = assistant.parent_message_id.as_deref().ok_or_else(|| {
        AppError::Validation(
            "assistant version is missing parent user message".to_string(),
        )
    })?;
    let user = get_message_by_id(connection, user_id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation message not found: {user_id}"))
    })?;
    if user.session_id != session_id
        || user.speaker != SimulationSpeaker::User
        || user.status != SimulationMessageStatus::Complete
    {
        return Err(AppError::Validation(
            "assistant version parent user message is invalid".to_string(),
        ));
    }
    set_active_speaker_version(
        connection,
        session_id,
        &user.response_group_id,
        &user.id,
        SimulationSpeaker::User,
        updated_at,
    )?;

    let director_group =
        director_group_for_user_group(connection, session_id, &user.response_group_id)?;
    if let Some(director_id) = user.parent_message_id.as_deref() {
        let director = get_message_by_id(connection, director_id)?.ok_or_else(|| {
            AppError::NotFound(format!("simulation message not found: {director_id}"))
        })?;
        if director.session_id != session_id
            || director.speaker != SimulationSpeaker::Director
            || director.status != SimulationMessageStatus::Complete
        {
            return Err(AppError::Validation(
                "user revision parent director message is invalid".to_string(),
            ));
        }
        set_active_speaker_version(
            connection,
            session_id,
            &director.response_group_id,
            &director.id,
            SimulationSpeaker::Director,
            updated_at,
        )?;
    } else if let Some(group) = director_group.as_deref() {
        deactivate_speaker_versions(
            connection,
            session_id,
            group,
            SimulationSpeaker::Director,
            updated_at,
        )?;
    }
    Ok(())
}

pub fn next_message_seq(connection: &Connection, session_id: &str) -> Result<i64, AppError> {
    let next: i64 = connection.query_row(
        "SELECT COALESCE(MAX(seq), -1) + 1 FROM simulation_messages WHERE session_id = ?1",
        [session_id],
        |row| row.get(0),
    )?;
    Ok(next)
}

pub fn update_message(
    connection: &Connection,
    message: &SimulationMessage,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE simulation_messages
         SET content = ?2, status = ?3, updated_at = ?4
         WHERE id = ?1",
        params![
            message.id,
            message.content,
            message.status.as_str(),
            message.updated_at,
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "simulation message not found: {}",
            message.id
        )));
    }
    Ok(())
}

/// Atomically transition `pending → status` for a session-scoped message.
/// Returns whether a row was updated (`false` if already terminal / missing / wrong session).
pub fn finalize_pending_message(
    connection: &Connection,
    id: &str,
    session_id: &str,
    content: &str,
    status: SimulationMessageStatus,
    updated_at: &str,
) -> Result<bool, AppError> {
    if status == SimulationMessageStatus::Pending {
        return Err(AppError::Internal(
            "finalize_pending_message cannot write pending status".to_string(),
        ));
    }
    let changed = connection.execute(
        "UPDATE simulation_messages
         SET content = ?3, status = ?4, updated_at = ?5
         WHERE id = ?1
           AND session_id = ?2
           AND status = 'pending'",
        params![id, session_id, content, status.as_str(), updated_at],
    )?;
    Ok(changed > 0)
}

pub fn delete_message(connection: &Connection, id: &str) -> Result<(), AppError> {
    let changed = connection.execute("DELETE FROM simulation_messages WHERE id = ?1", [id])?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "simulation message not found: {id}"
        )));
    }
    Ok(())
}

pub fn insert_scene_memory(
    connection: &Connection,
    memory: &SceneMemory,
) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO simulation_scene_memories (
            id, session_id, kind, content, subject,
            source_assistant_message_id, source_response_group_id, source_user_message_id,
            origin, user_deleted, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            memory.id,
            memory.session_id,
            memory.kind.as_str(),
            memory.content,
            memory.subject,
            memory.source_assistant_message_id,
            memory.source_response_group_id,
            memory.source_user_message_id,
            memory.origin.as_str(),
            if memory.user_deleted { 1 } else { 0 },
            memory.created_at,
            memory.updated_at,
        ],
    )?;
    Ok(())
}

pub fn get_scene_memory_by_id(
    connection: &Connection,
    id: &str,
) -> Result<Option<SceneMemory>, AppError> {
    connection
        .query_row(
            "SELECT id, session_id, kind, content, subject,
                    source_assistant_message_id, source_response_group_id, source_user_message_id,
                    origin, user_deleted, created_at, updated_at
             FROM simulation_scene_memories
             WHERE id = ?1",
            [id],
            map_scene_memory,
        )
        .optional()
        .map_err(AppError::from)
}

/// Non-deleted memories for a session, newest source seq first.
pub fn list_scene_memories_by_session(
    connection: &Connection,
    session_id: &str,
) -> Result<Vec<SceneMemory>, AppError> {
    let mut statement = connection.prepare(
        "SELECT m.id, m.session_id, m.kind, m.content, m.subject,
                m.source_assistant_message_id, m.source_response_group_id, m.source_user_message_id,
                m.origin, m.user_deleted, m.created_at, m.updated_at
         FROM simulation_scene_memories m
         LEFT JOIN simulation_messages a ON a.id = m.source_assistant_message_id
         WHERE m.session_id = ?1
           AND m.user_deleted = 0
         ORDER BY COALESCE(a.seq, -1) DESC, m.created_at DESC, m.id DESC",
    )?;
    let rows = statement.query_map([session_id], map_scene_memory)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Memories eligible for Scene context injection (active timeline only).
pub fn list_injectable_scene_memories(
    connection: &Connection,
    session_id: &str,
) -> Result<Vec<SceneMemory>, AppError> {
    let mut statement = connection.prepare(
        "SELECT m.id, m.session_id, m.kind, m.content, m.subject,
                m.source_assistant_message_id, m.source_response_group_id, m.source_user_message_id,
                m.origin, m.user_deleted, m.created_at, m.updated_at
         FROM simulation_scene_memories m
         INNER JOIN simulation_messages a
            ON a.id = m.source_assistant_message_id
         WHERE m.session_id = ?1
           AND m.user_deleted = 0
           AND a.session_id = m.session_id
           AND a.speaker = 'assistant'
           AND a.status = 'complete'
           AND a.is_active_version = 1
           AND a.response_group_id = m.source_response_group_id
         ORDER BY a.seq DESC, m.created_at DESC, m.id DESC",
    )?;
    let rows = statement.query_map([session_id], map_scene_memory)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn update_scene_memory_content(
    connection: &Connection,
    memory: &SceneMemory,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE simulation_scene_memories
         SET kind = ?2, content = ?3, subject = ?4, origin = ?5, updated_at = ?6
         WHERE id = ?1
           AND user_deleted = 0",
        params![
            memory.id,
            memory.kind.as_str(),
            memory.content,
            memory.subject,
            memory.origin.as_str(),
            memory.updated_at,
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "simulation scene memory not found: {}",
            memory.id
        )));
    }
    Ok(())
}

pub fn soft_delete_scene_memory(
    connection: &Connection,
    id: &str,
    updated_at: &str,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE simulation_scene_memories
         SET user_deleted = 1, updated_at = ?2
         WHERE id = ?1
           AND user_deleted = 0",
        params![id, updated_at],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "simulation scene memory not found: {id}"
        )));
    }
    Ok(())
}

/// Exact content match for a source (includes soft-deleted tombstones).
pub fn find_scene_memories_by_source_content(
    connection: &Connection,
    session_id: &str,
    source_assistant_message_id: &str,
    content: &str,
) -> Result<Vec<SceneMemory>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, session_id, kind, content, subject,
                source_assistant_message_id, source_response_group_id, source_user_message_id,
                origin, user_deleted, created_at, updated_at
         FROM simulation_scene_memories
         WHERE session_id = ?1
           AND source_assistant_message_id = ?2
           AND content = ?3",
    )?;
    let rows = statement.query_map(
        params![session_id, source_assistant_message_id, content],
        map_scene_memory,
    )?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn list_scene_memories_for_source(
    connection: &Connection,
    session_id: &str,
    source_assistant_message_id: &str,
) -> Result<Vec<SceneMemory>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, session_id, kind, content, subject,
                source_assistant_message_id, source_response_group_id, source_user_message_id,
                origin, user_deleted, created_at, updated_at
         FROM simulation_scene_memories
         WHERE session_id = ?1
           AND source_assistant_message_id = ?2",
    )?;
    let rows = statement.query_map(
        params![session_id, source_assistant_message_id],
        map_scene_memory,
    )?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn get_extraction_by_source(
    connection: &Connection,
    session_id: &str,
    source_assistant_message_id: &str,
) -> Result<Option<SceneMemoryExtraction>, AppError> {
    connection
        .query_row(
            "SELECT id, session_id, source_assistant_message_id, source_response_group_id,
                    status, effective_mode, error_code, created_count, created_at, updated_at
             FROM simulation_scene_memory_extractions
             WHERE session_id = ?1
               AND source_assistant_message_id = ?2",
            params![session_id, source_assistant_message_id],
            map_extraction,
        )
        .optional()
        .map_err(AppError::from)
}

#[allow(dead_code)]
pub fn get_extraction_by_id(
    connection: &Connection,
    id: &str,
) -> Result<Option<SceneMemoryExtraction>, AppError> {
    connection
        .query_row(
            "SELECT id, session_id, source_assistant_message_id, source_response_group_id,
                    status, effective_mode, error_code, created_count, created_at, updated_at
             FROM simulation_scene_memory_extractions
             WHERE id = ?1",
            [id],
            map_extraction,
        )
        .optional()
        .map_err(AppError::from)
}

pub fn list_extractions_by_session(
    connection: &Connection,
    session_id: &str,
) -> Result<Vec<SceneMemoryExtraction>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, session_id, source_assistant_message_id, source_response_group_id,
                status, effective_mode, error_code, created_count, created_at, updated_at
         FROM simulation_scene_memory_extractions
         WHERE session_id = ?1
         ORDER BY updated_at DESC, created_at DESC",
    )?;
    let rows = statement.query_map([session_id], map_extraction)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn insert_extraction(
    connection: &Connection,
    row: &SceneMemoryExtraction,
) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO simulation_scene_memory_extractions (
            id, session_id, source_assistant_message_id, source_response_group_id,
            status, effective_mode, error_code, created_count, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            row.id,
            row.session_id,
            row.source_assistant_message_id,
            row.source_response_group_id,
            row.status.as_str(),
            row.effective_mode.as_str(),
            row.error_code,
            row.created_count,
            row.created_at,
            row.updated_at,
        ],
    )?;
    Ok(())
}

pub fn update_extraction(
    connection: &Connection,
    row: &SceneMemoryExtraction,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE simulation_scene_memory_extractions
         SET status = ?2, effective_mode = ?3, error_code = ?4, created_count = ?5, updated_at = ?6
         WHERE id = ?1",
        params![
            row.id,
            row.status.as_str(),
            row.effective_mode.as_str(),
            row.error_code,
            row.created_count,
            row.updated_at,
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "scene memory extraction not found: {}",
            row.id
        )));
    }
    Ok(())
}

/// Mark leftover pending/running extraction rows as failed after an unclean shutdown.
/// Idempotent: completed/failed rows are untouched. Does not touch memories or candidates.
pub fn fail_stale_extractions(
    connection: &Connection,
    updated_at: &str,
) -> Result<usize, AppError> {
    let changed = connection.execute(
        "UPDATE simulation_scene_memory_extractions
         SET status = 'failed', error_code = 'INTERRUPTED', updated_at = ?1
         WHERE status IN ('pending', 'running')",
        params![updated_at],
    )?;
    Ok(changed)
}

/// If a source row is still `running`, mark it failed after a worker panic.
pub fn fail_running_extraction_for_source(
    connection: &Connection,
    session_id: &str,
    source_assistant_message_id: &str,
    error_code: &str,
    updated_at: &str,
) -> Result<usize, AppError> {
    let changed = connection.execute(
        "UPDATE simulation_scene_memory_extractions
         SET status = 'failed', error_code = ?3, created_count = 0, updated_at = ?4
         WHERE session_id = ?1
           AND source_assistant_message_id = ?2
           AND status = 'running'",
        params![
            session_id,
            source_assistant_message_id,
            error_code,
            updated_at
        ],
    )?;
    Ok(changed)
}

pub fn insert_candidate(
    connection: &Connection,
    row: &SceneMemoryCandidate,
) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO simulation_scene_memory_candidates (
            id, session_id, extraction_id, kind, draft_content, subject,
            source_assistant_message_id, source_response_group_id, source_user_message_id,
            status, created_at, updated_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            row.id,
            row.session_id,
            row.extraction_id,
            row.kind.as_str(),
            row.draft_content,
            row.subject,
            row.source_assistant_message_id,
            row.source_response_group_id,
            row.source_user_message_id,
            row.status.as_str(),
            row.created_at,
            row.updated_at,
        ],
    )?;
    Ok(())
}

pub fn get_candidate_by_id(
    connection: &Connection,
    id: &str,
) -> Result<Option<SceneMemoryCandidate>, AppError> {
    connection
        .query_row(
            "SELECT id, session_id, extraction_id, kind, draft_content, subject,
                    source_assistant_message_id, source_response_group_id, source_user_message_id,
                    status, created_at, updated_at
             FROM simulation_scene_memory_candidates
             WHERE id = ?1",
            [id],
            map_candidate,
        )
        .optional()
        .map_err(AppError::from)
}

pub fn list_candidates_by_session(
    connection: &Connection,
    session_id: &str,
) -> Result<Vec<SceneMemoryCandidate>, AppError> {
    let mut statement = connection.prepare(
        "SELECT c.id, c.session_id, c.extraction_id, c.kind, c.draft_content, c.subject,
                c.source_assistant_message_id, c.source_response_group_id, c.source_user_message_id,
                c.status, c.created_at, c.updated_at
         FROM simulation_scene_memory_candidates c
         LEFT JOIN simulation_messages a ON a.id = c.source_assistant_message_id
         WHERE c.session_id = ?1
         ORDER BY COALESCE(a.seq, -1) DESC, c.created_at DESC, c.id DESC",
    )?;
    let rows = statement.query_map([session_id], map_candidate)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn find_pending_candidates_by_source_content(
    connection: &Connection,
    session_id: &str,
    source_assistant_message_id: &str,
    draft_content: &str,
) -> Result<Vec<SceneMemoryCandidate>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, session_id, extraction_id, kind, draft_content, subject,
                source_assistant_message_id, source_response_group_id, source_user_message_id,
                status, created_at, updated_at
         FROM simulation_scene_memory_candidates
         WHERE session_id = ?1
           AND source_assistant_message_id = ?2
           AND draft_content = ?3
           AND status = 'pending'",
    )?;
    let rows = statement.query_map(
        params![session_id, source_assistant_message_id, draft_content],
        map_candidate,
    )?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub fn update_candidate_status(
    connection: &Connection,
    id: &str,
    status: SceneMemoryCandidateStatus,
    updated_at: &str,
) -> Result<(), AppError> {
    let changed = connection.execute(
        "UPDATE simulation_scene_memory_candidates
         SET status = ?2, updated_at = ?3
         WHERE id = ?1",
        params![id, status.as_str(), updated_at],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!(
            "scene memory candidate not found: {id}"
        )));
    }
    Ok(())
}

fn map_extraction(row: &rusqlite::Row<'_>) -> Result<SceneMemoryExtraction, rusqlite::Error> {
    let status_raw: String = row.get(4)?;
    let mode_raw: String = row.get(5)?;
    Ok(SceneMemoryExtraction {
        id: row.get(0)?,
        session_id: row.get(1)?,
        source_assistant_message_id: row.get(2)?,
        source_response_group_id: row.get(3)?,
        status: SceneMemoryExtractionStatus::parse(&status_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                4,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid extraction status: {status_raw}"),
                )),
            )
        })?,
        effective_mode: SimulationEffectiveMemoryMode::parse_extract_mode(&mode_raw).ok_or_else(
            || {
                rusqlite::Error::FromSqlConversionFailure(
                    5,
                    rusqlite::types::Type::Text,
                    Box::new(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("invalid extraction mode: {mode_raw}"),
                    )),
                )
            },
        )?,
        error_code: row.get(6)?,
        created_count: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

fn map_candidate(row: &rusqlite::Row<'_>) -> Result<SceneMemoryCandidate, rusqlite::Error> {
    let kind_raw: String = row.get(3)?;
    let status_raw: String = row.get(9)?;
    Ok(SceneMemoryCandidate {
        id: row.get(0)?,
        session_id: row.get(1)?,
        extraction_id: row.get(2)?,
        kind: SceneMemoryKind::parse(&kind_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                3,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid candidate kind: {kind_raw}"),
                )),
            )
        })?,
        draft_content: row.get(4)?,
        subject: row.get(5)?,
        source_assistant_message_id: row.get(6)?,
        source_response_group_id: row.get(7)?,
        source_user_message_id: row.get(8)?,
        status: SceneMemoryCandidateStatus::parse(&status_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                9,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid candidate status: {status_raw}"),
                )),
            )
        })?,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

fn map_session(row: &rusqlite::Row<'_>) -> Result<SimulationSession, rusqlite::Error> {
    let mode_raw: String = row.get(2)?;
    let status_raw: String = row.get(4)?;
    let memory_mode_raw: String = row.get(11)?;
    let story_length_raw: String = row.get(12)?;
    Ok(SimulationSession {
        id: row.get(0)?,
        project_id: row.get(1)?,
        mode: SimulationMode::parse(&mode_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                2,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid simulation mode: {mode_raw}"),
                )),
            )
        })?,
        title: row.get(3)?,
        status: SimulationSessionStatus::parse(&status_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                4,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid simulation status: {status_raw}"),
                )),
            )
        })?,
        scene_brief: row.get(5)?,
        session_instructions: row.get(6)?,
        provider_model: row.get(7)?,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
        scene_config: parse_scene_config_json(&row.get::<_, String>(10)?)?,
        memory_mode: SimulationMemoryMode::parse(&memory_mode_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                11,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid memory_mode: {memory_mode_raw}"),
                )),
            )
        })?,
        story_length: SimulationStoryLength::parse(&story_length_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                12,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid story_length: {story_length_raw}"),
                )),
            )
        })?,
    })
}

fn serialize_scene_config(config: &SceneConfig) -> Result<String, AppError> {
    serde_json::to_string(config).map_err(|error| {
        AppError::Internal(format!("failed to serialize scene_config: {error}"))
    })
}

fn parse_scene_config_json(raw: &str) -> Result<SceneConfig, rusqlite::Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(SceneConfig::default());
    }
    serde_json::from_str(trimmed).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(
            10,
            rusqlite::types::Type::Text,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("invalid scene_config_json: {error}"),
            )),
        )
    })
}

fn map_participant(row: &rusqlite::Row<'_>) -> Result<SimulationParticipant, rusqlite::Error> {
    let role_raw: String = row.get(6)?;
    Ok(SimulationParticipant {
        id: row.get(0)?,
        session_id: row.get(1)?,
        knowledge_entry_id: row.get(2)?,
        display_name: row.get(3)?,
        snapshot_json: row.get(4)?,
        snapshot_entry_updated_at: row.get(5)?,
        role: SimulationParticipantRole::parse(&role_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                6,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid participant role: {role_raw}"),
                )),
            )
        })?,
        sort_order: row.get(7)?,
        created_at: row.get(8)?,
    })
}

fn map_scene_memory(row: &rusqlite::Row<'_>) -> Result<SceneMemory, rusqlite::Error> {
    let kind_raw: String = row.get(2)?;
    let origin_raw: String = row.get(8)?;
    let deleted_raw: i64 = row.get(9)?;
    Ok(SceneMemory {
        id: row.get(0)?,
        session_id: row.get(1)?,
        kind: SceneMemoryKind::parse(&kind_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                2,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid scene memory kind: {kind_raw}"),
                )),
            )
        })?,
        content: row.get(3)?,
        subject: row.get(4)?,
        source_assistant_message_id: row.get(5)?,
        source_response_group_id: row.get(6)?,
        source_user_message_id: row.get(7)?,
        origin: SceneMemoryOrigin::parse(&origin_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                8,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid scene memory origin: {origin_raw}"),
                )),
            )
        })?,
        user_deleted: deleted_raw != 0,
        created_at: row.get(10)?,
        updated_at: row.get(11)?,
    })
}

fn map_message(row: &rusqlite::Row<'_>) -> Result<SimulationMessage, rusqlite::Error> {
    let speaker_raw: String = row.get(4)?;
    let status_raw: String = row.get(7)?;
    let is_active_raw: i64 = row.get(10)?;
    Ok(SimulationMessage {
        id: row.get(0)?,
        session_id: row.get(1)?,
        parent_message_id: row.get(2)?,
        seq: row.get(3)?,
        speaker: SimulationSpeaker::parse(&speaker_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                4,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid speaker: {speaker_raw}"),
                )),
            )
        })?,
        participant_id: row.get(5)?,
        content: row.get(6)?,
        status: SimulationMessageStatus::parse(&status_raw).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                7,
                rusqlite::types::Type::Text,
                Box::new(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("invalid message status: {status_raw}"),
                )),
            )
        })?,
        response_group_id: row.get(8)?,
        version_index: row.get(9)?,
        is_active_version: is_active_raw != 0,
        created_at: row.get(11)?,
        updated_at: row.get(12)?,
    })
}
