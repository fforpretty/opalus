use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;
use crate::simulation::models::{
    SceneConfig, SimulationMessage, SimulationMessageStatus, SimulationMode,
    SimulationParticipant, SimulationParticipantRole, SimulationSession, SimulationSessionStatus,
    SimulationSpeaker,
};

pub fn insert_session(connection: &Connection, session: &SimulationSession) -> Result<(), AppError> {
    let scene_config_json = serialize_scene_config(&session.scene_config)?;
    connection.execute(
        "INSERT INTO simulation_sessions (
            id, project_id, mode, title, status, scene_brief, session_instructions,
            provider_model, created_at, updated_at, scene_config_json
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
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
                provider_model, created_at, updated_at, scene_config_json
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
                    provider_model, created_at, updated_at, scene_config_json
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
             provider_model = ?6, updated_at = ?7, scene_config_json = ?8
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

fn map_session(row: &rusqlite::Row<'_>) -> Result<SimulationSession, rusqlite::Error> {
    let mode_raw: String = row.get(2)?;
    let status_raw: String = row.get(4)?;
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
