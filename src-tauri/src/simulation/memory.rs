//! Session Memory V1 (Phase 2.2.1): confirmed memories bound to assistant versions.
//! Shared by Roleplay and Scene. AI extraction lives in `extraction`.

use rusqlite::Connection;
use uuid::Uuid;

use crate::error::AppError;
use crate::services::project_guard;
use crate::simulation::models::{
    CreateSceneMemoryInput, ListSceneMemoriesInput, SceneMemory, SceneMemoryOrigin, SceneMemoryView,
    SimulationEffectiveMemoryMode, SimulationGlobalMemoryMode, SimulationMemoryMode,
    SimulationMessageStatus, SimulationMode, SimulationSpeaker, UpdateSceneMemoryInput,
};
use crate::simulation::{repository, service};
use crate::time_util::utc_now_iso;

pub const MAX_SCENE_MEMORY_CONTENT_CHARS: usize = 500;
pub const MAX_SCENE_MEMORY_SUBJECT_CHARS: usize = 200;

/// Resolve session override + global default into an effective mode.
pub fn resolve_effective_memory_mode(
    session_mode: SimulationMemoryMode,
    global_default: SimulationGlobalMemoryMode,
) -> SimulationEffectiveMemoryMode {
    match session_mode {
        SimulationMemoryMode::Off => SimulationEffectiveMemoryMode::Off,
        SimulationMemoryMode::Auto => SimulationEffectiveMemoryMode::Auto,
        SimulationMemoryMode::Hybrid => SimulationEffectiveMemoryMode::Hybrid,
        SimulationMemoryMode::Inherit => match global_default {
            SimulationGlobalMemoryMode::Auto => SimulationEffectiveMemoryMode::Auto,
            SimulationGlobalMemoryMode::Hybrid => SimulationEffectiveMemoryMode::Hybrid,
        },
    }
}

pub fn create_memory(
    connection: &Connection,
    input: CreateSceneMemoryInput,
) -> Result<SceneMemory, AppError> {
    let session = service::require_session(connection, &input.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    service::require_active_session(&session)?;
    if !session.mode.supports_memory() {
        return Err(AppError::Validation(
            "session memories require a Roleplay or Scene session".to_string(),
        ));
    }

    let content = normalize_memory_content(&input.content)?;
    let subject = normalize_memory_subject(input.subject)?;

    let source = repository::get_message_by_id(connection, &input.source_assistant_message_id)?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "simulation message not found: {}",
                input.source_assistant_message_id
            ))
        })?;
    if source.session_id != session.id {
        return Err(AppError::Validation(
            "memory source must belong to the same session".to_string(),
        ));
    }
    if source.speaker != SimulationSpeaker::Assistant {
        return Err(AppError::Validation(
            "memory source must be an assistant message".to_string(),
        ));
    }
    if source.status != SimulationMessageStatus::Complete {
        return Err(AppError::Validation(
            "memory source assistant message must be complete".to_string(),
        ));
    }
    if !source.is_active_version {
        return Err(AppError::Validation(
            "memory source must be the active assistant version on the timeline".to_string(),
        ));
    }

    let source_user_message_id = match source.parent_message_id.as_deref() {
        Some(parent_id) => {
            let parent = repository::get_message_by_id(connection, parent_id)?.ok_or_else(|| {
                AppError::Validation(
                    "memory source assistant is missing its parent user message".to_string(),
                )
            })?;
            if parent.session_id != session.id || parent.speaker != SimulationSpeaker::User {
                return Err(AppError::Validation(
                    "memory source parent must be a user message in the same session".to_string(),
                ));
            }
            Some(parent.id)
        }
        None => None,
    };

    let now = utc_now_iso();
    let memory = SceneMemory {
        id: Uuid::new_v4().to_string(),
        session_id: session.id,
        kind: input.kind,
        content,
        subject,
        source_assistant_message_id: source.id,
        source_response_group_id: source.response_group_id,
        source_user_message_id,
        origin: SceneMemoryOrigin::UserCreated,
        user_deleted: false,
        created_at: now.clone(),
        updated_at: now,
    };

    let tx = connection.unchecked_transaction()?;
    let still = service::require_session(&tx, &memory.session_id)?;
    project_guard::require_writable_project(&tx, &still.project_id)?;
    service::require_active_session(&still)?;
    // Re-check source still active/complete inside the write lock.
    let source_again = repository::get_message_by_id(&tx, &memory.source_assistant_message_id)?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "simulation message not found: {}",
                memory.source_assistant_message_id
            ))
        })?;
    if !source_again.is_active_version
        || source_again.status != SimulationMessageStatus::Complete
        || source_again.session_id != memory.session_id
    {
        return Err(AppError::Validation(
            "memory source must remain a complete active assistant version".to_string(),
        ));
    }
    repository::insert_scene_memory(&tx, &memory)?;
    tx.commit()?;
    Ok(memory)
}

pub fn list_memories(
    connection: &Connection,
    input: ListSceneMemoriesInput,
) -> Result<Vec<SceneMemoryView>, AppError> {
    let session = service::require_session(connection, &input.session_id)?;
    project_guard::require_existing_project(connection, &session.project_id)?;
    if !session.mode.supports_memory() {
        return Err(AppError::Validation(
            "session memories require a Roleplay or Scene session".to_string(),
        ));
    }

    let memories = repository::list_scene_memories_by_session(connection, &session.id)?;
    let mut views = Vec::with_capacity(memories.len());
    for memory in memories {
        let (on_active_timeline, source_version_index) =
            source_timeline_flags(connection, &memory)?;
        if !input.include_inactive_timeline && !on_active_timeline {
            continue;
        }
        views.push(SceneMemoryView {
            memory,
            on_active_timeline,
            source_version_index,
        });
    }
    Ok(views)
}

pub fn update_memory(
    connection: &Connection,
    input: UpdateSceneMemoryInput,
) -> Result<SceneMemory, AppError> {
    let existing = repository::get_scene_memory_by_id(connection, &input.id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation scene memory not found: {}", input.id))
    })?;
    if existing.user_deleted {
        return Err(AppError::NotFound(format!(
            "simulation scene memory not found: {}",
            input.id
        )));
    }
    let session = service::require_session(connection, &existing.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    service::require_active_session(&session)?;
    if !session.mode.supports_memory() {
        return Err(AppError::Validation(
            "session memories require a Roleplay or Scene session".to_string(),
        ));
    }

    let content = normalize_memory_content(&input.content)?;
    let subject = normalize_memory_subject(input.subject)?;
    let memory = SceneMemory {
        kind: input.kind,
        content,
        subject,
        origin: SceneMemoryOrigin::UserEdited,
        updated_at: utc_now_iso(),
        ..existing
    };

    let tx = connection.unchecked_transaction()?;
    let still_mem = repository::get_scene_memory_by_id(&tx, &memory.id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation scene memory not found: {}", memory.id))
    })?;
    if still_mem.user_deleted || still_mem.session_id != memory.session_id {
        return Err(AppError::NotFound(format!(
            "simulation scene memory not found: {}",
            memory.id
        )));
    }
    // Source binding is immutable in this phase.
    if still_mem.source_assistant_message_id != memory.source_assistant_message_id
        || still_mem.source_response_group_id != memory.source_response_group_id
    {
        return Err(AppError::Internal(
            "scene memory source binding changed unexpectedly".to_string(),
        ));
    }
    let still_session = service::require_session(&tx, &memory.session_id)?;
    project_guard::require_writable_project(&tx, &still_session.project_id)?;
    service::require_active_session(&still_session)?;
    repository::update_scene_memory_content(&tx, &memory)?;
    tx.commit()?;
    Ok(memory)
}

pub fn soft_delete_memory(connection: &Connection, id: &str) -> Result<(), AppError> {
    let existing = repository::get_scene_memory_by_id(connection, id)?.ok_or_else(|| {
        AppError::NotFound(format!("simulation scene memory not found: {id}"))
    })?;
    if existing.user_deleted {
        return Err(AppError::NotFound(format!(
            "simulation scene memory not found: {id}"
        )));
    }
    let session = service::require_session(connection, &existing.session_id)?;
    project_guard::require_writable_project(connection, &session.project_id)?;
    service::require_active_session(&session)?;
    if !session.mode.supports_memory() {
        return Err(AppError::Validation(
            "session memories require a Roleplay or Scene session".to_string(),
        ));
    }

    let now = utc_now_iso();
    let tx = connection.unchecked_transaction()?;
    let still = service::require_session(&tx, &existing.session_id)?;
    project_guard::require_writable_project(&tx, &still.project_id)?;
    service::require_active_session(&still)?;
    repository::soft_delete_scene_memory(&tx, id, &now)?;
    tx.commit()?;
    Ok(())
}

/// Load memories for context injection, or empty when mode/session disallows.
pub fn load_injectable_memories(
    connection: &Connection,
    session_mode: SimulationMode,
    session_id: &str,
    memory_mode: SimulationMemoryMode,
    global_default: SimulationGlobalMemoryMode,
) -> Result<Vec<SceneMemory>, AppError> {
    if !session_mode.supports_memory() {
        return Ok(Vec::new());
    }
    let effective = resolve_effective_memory_mode(memory_mode, global_default);
    if !effective.allows_injection() {
        return Ok(Vec::new());
    }
    repository::list_injectable_scene_memories(connection, session_id)
}

fn source_timeline_flags(
    connection: &Connection,
    memory: &SceneMemory,
) -> Result<(bool, Option<i64>), AppError> {
    let Some(source) =
        repository::get_message_by_id(connection, &memory.source_assistant_message_id)?
    else {
        return Ok((false, None));
    };
    let on_active = source.session_id == memory.session_id
        && source.speaker == SimulationSpeaker::Assistant
        && source.status == SimulationMessageStatus::Complete
        && source.is_active_version
        && source.response_group_id == memory.source_response_group_id;
    Ok((on_active, Some(source.version_index)))
}

pub(crate) fn normalize_memory_content_pub(raw: &str) -> Result<String, AppError> {
    normalize_memory_content(raw)
}

pub(crate) fn normalize_memory_subject_pub(raw: Option<String>) -> Result<Option<String>, AppError> {
    normalize_memory_subject(raw)
}

fn normalize_memory_content(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(
            "scene memory content is required".to_string(),
        ));
    }
    if trimmed.chars().count() > MAX_SCENE_MEMORY_CONTENT_CHARS {
        return Err(AppError::Validation(format!(
            "scene memory content exceeds {MAX_SCENE_MEMORY_CONTENT_CHARS} characters"
        )));
    }
    Ok(trimmed.to_string())
}

fn normalize_memory_subject(raw: Option<String>) -> Result<Option<String>, AppError> {
    let Some(value) = raw else {
        return Ok(None);
    };
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > MAX_SCENE_MEMORY_SUBJECT_CHARS {
        return Err(AppError::Validation(format!(
            "scene memory subject exceeds {MAX_SCENE_MEMORY_SUBJECT_CHARS} characters"
        )));
    }
    Ok(Some(trimmed.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::models::{CreateKnowledgeEntryInput, CreateProjectInput, ProjectStatus};
    use crate::services::{knowledge_entry_service, knowledge_type_service, project_service};
    use crate::simulation::models::{
        CreateSimulationSessionInput, SceneConfig, SceneMemoryKind,
    };
    use crate::simulation::service::create_session;
    use crate::time_util::utc_now_iso;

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
    ) -> String {
        let types = knowledge_type_service::list_knowledge_types(connection, project_id)
            .expect("types");
        let type_id = types
            .iter()
            .find(|t| t.name == "Character")
            .map(|t| t.id.clone())
            .unwrap_or_else(|| types[0].id.clone());
        knowledge_entry_service::create_knowledge_entry(
            connection,
            CreateKnowledgeEntryInput {
                project_id: project_id.to_string(),
                type_id,
                name: name.to_string(),
                summary: Some(String::new()),
                content: Some(String::new()),
                custom_fields: Some("{}".to_string()),
            },
        )
        .expect("entry")
        .id
    }

    fn seed_scene_session(connection: &rusqlite::Connection, project_id: &str) -> String {
        let entry = seed_character(connection, project_id, "Hero");
        let session = create_session(
            connection,
            CreateSimulationSessionInput {
                project_id: project_id.to_string(),
                mode: SimulationMode::Scene,
                title: "Scene".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: Some(SceneConfig::default()),
                memory_mode: None,
                    story_length: None,                participant_entry_ids: Some(vec![entry]),
                provider_model: None,
            },
        )
        .expect("scene session");
        session.id
    }

    fn insert_complete_assistant(
        connection: &rusqlite::Connection,
        session_id: &str,
        content: &str,
        active: bool,
    ) -> (String, String) {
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
                 ) VALUES (?1, ?2, NULL, ?3, 'user', NULL, 'go', 'complete', ?1, 1, ?4, ?5, ?5)",
                rusqlite::params![user_id, session_id, seq, if active { 1 } else { 0 }, now],
            )
            .expect("user");
        connection
            .execute(
                "INSERT INTO simulation_messages (
                    id, session_id, parent_message_id, seq, speaker, participant_id, content, status,
                    response_group_id, version_index, is_active_version, created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, 'assistant', NULL, ?5, 'complete', ?1, 1, ?6, ?7, ?7)",
                rusqlite::params![
                    assistant_id,
                    session_id,
                    user_id,
                    seq + 1,
                    content,
                    if active { 1 } else { 0 },
                    now
                ],
            )
            .expect("assistant");
        (assistant_id, user_id)
    }

    #[test]
    fn accepts_memory_on_roleplay_session() {
        let connection = setup();
        let project_id = seed_project(&connection, "P");
        let entry = seed_character(&connection, &project_id, "A");
        let session = create_session(
            &connection,
            CreateSimulationSessionInput {
                project_id,
                mode: SimulationMode::Roleplay,
                title: "RP".to_string(),
                scene_brief: None,
                session_instructions: None,
                scene_config: None,
                memory_mode: None,
                story_length: None,
                participant_entry_ids: Some(vec![entry]),
                provider_model: None,
            },
        )
        .expect("rp");
        let (assistant_id, _) = insert_complete_assistant(&connection, &session.id, "hi", true);
        let memory = create_memory(
            &connection,
            CreateSceneMemoryInput {
                session_id: session.id.clone(),
                kind: SceneMemoryKind::Fact,
                content: "has key".to_string(),
                subject: None,
                source_assistant_message_id: assistant_id,
            },
        )
        .expect("roleplay memory");
        assert_eq!(memory.session_id, session.id);
        assert_eq!(memory.content, "has key");
    }

    #[test]
    fn rejects_inactive_and_incomplete_source() {
        let connection = setup();
        let project_id = seed_project(&connection, "P");
        let session_id = seed_scene_session(&connection, &project_id);
        let (inactive_id, _) =
            insert_complete_assistant(&connection, &session_id, "old", false);
        let err = create_memory(
            &connection,
            CreateSceneMemoryInput {
                session_id: session_id.clone(),
                kind: SceneMemoryKind::Event,
                content: "found key".to_string(),
                subject: None,
                source_assistant_message_id: inactive_id,
            },
        )
        .expect_err("inactive");
        assert!(err.to_string().contains("active"));

        let now = utc_now_iso();
        let pending_id = Uuid::new_v4().to_string();
        let seq: i64 = connection
            .query_row(
                "SELECT COALESCE(MAX(seq), -1) + 1 FROM simulation_messages WHERE session_id = ?1",
                [&session_id],
                |row| row.get(0),
            )
            .expect("seq");
        connection
            .execute(
                "INSERT INTO simulation_messages (
                    id, session_id, parent_message_id, seq, speaker, participant_id, content, status,
                    response_group_id, version_index, is_active_version, created_at, updated_at
                 ) VALUES (?1, ?2, NULL, ?3, 'assistant', NULL, '…', 'pending', ?1, 1, 1, ?4, ?4)",
                rusqlite::params![pending_id, session_id, seq, now],
            )
            .expect("pending");
        let err = create_memory(
            &connection,
            CreateSceneMemoryInput {
                session_id,
                kind: SceneMemoryKind::Event,
                content: "found key".to_string(),
                subject: None,
                source_assistant_message_id: pending_id,
            },
        )
        .expect_err("pending");
        assert!(err.to_string().contains("complete"));
    }

    #[test]
    fn soft_delete_hides_from_list_and_injection() {
        let connection = setup();
        let project_id = seed_project(&connection, "P");
        let session_id = seed_scene_session(&connection, &project_id);
        let (assistant_id, _) =
            insert_complete_assistant(&connection, &session_id, "got the key", true);
        let memory = create_memory(
            &connection,
            CreateSceneMemoryInput {
                session_id: session_id.clone(),
                kind: SceneMemoryKind::Object,
                content: "Hero has the bronze key".to_string(),
                subject: Some("key".to_string()),
                source_assistant_message_id: assistant_id,
            },
        )
        .expect("create");
        assert_eq!(
            list_memories(
                &connection,
                ListSceneMemoriesInput {
                    session_id: session_id.clone(),
                    include_inactive_timeline: false,
                },
            )
            .expect("list")
            .len(),
            1
        );
        soft_delete_memory(&connection, &memory.id).expect("delete");
        assert!(list_memories(
            &connection,
            ListSceneMemoriesInput {
                session_id: session_id.clone(),
                include_inactive_timeline: true,
            },
        )
        .expect("list")
        .is_empty());
        assert!(
            load_injectable_memories(
                &connection,
                SimulationMode::Scene,
                &session_id,
                SimulationMemoryMode::Hybrid,
                SimulationGlobalMemoryMode::Hybrid,
            )
            .expect("inject")
            .is_empty()
        );
        // Tombstone row remains for future dedupe.
        let row = repository::get_scene_memory_by_id(&connection, &memory.id)
            .expect("get")
            .expect("row");
        assert!(row.user_deleted);
    }

    #[test]
    fn memory_mode_off_skips_injection() {
        let connection = setup();
        let project_id = seed_project(&connection, "P");
        let session_id = seed_scene_session(&connection, &project_id);
        let (assistant_id, _) =
            insert_complete_assistant(&connection, &session_id, "got key", true);
        create_memory(
            &connection,
            CreateSceneMemoryInput {
                session_id: session_id.clone(),
                kind: SceneMemoryKind::Fact,
                content: "has key".to_string(),
                subject: None,
                source_assistant_message_id: assistant_id,
            },
        )
        .expect("create");
        let loaded = load_injectable_memories(
            &connection,
            SimulationMode::Scene,
            &session_id,
            SimulationMemoryMode::Off,
            SimulationGlobalMemoryMode::Hybrid,
        )
        .expect("load");
        assert!(loaded.is_empty());
    }

    #[test]
    fn cross_session_source_rejected() {
        let connection = setup();
        let project_id = seed_project(&connection, "P");
        let a = seed_scene_session(&connection, &project_id);
        let b = seed_scene_session(&connection, &project_id);
        let (assistant_b, _) = insert_complete_assistant(&connection, &b, "secret", true);
        let err = create_memory(
            &connection,
            CreateSceneMemoryInput {
                session_id: a,
                kind: SceneMemoryKind::Fact,
                content: "leak".to_string(),
                subject: None,
                source_assistant_message_id: assistant_b,
            },
        )
        .expect_err("cross session");
        assert!(err.to_string().contains("same session"));
    }

    #[test]
    fn resolve_inherit_uses_global() {
        assert_eq!(
            resolve_effective_memory_mode(
                SimulationMemoryMode::Inherit,
                SimulationGlobalMemoryMode::Auto
            ),
            SimulationEffectiveMemoryMode::Auto
        );
        assert_eq!(
            resolve_effective_memory_mode(
                SimulationMemoryMode::Inherit,
                SimulationGlobalMemoryMode::Hybrid
            ),
            SimulationEffectiveMemoryMode::Hybrid
        );
        assert_eq!(
            resolve_effective_memory_mode(
                SimulationMemoryMode::Off,
                SimulationGlobalMemoryMode::Hybrid
            ),
            SimulationEffectiveMemoryMode::Off
        );
    }

    #[test]
    fn key_memory_follows_active_assistant_timeline() {
        let connection = setup();
        let project_id = seed_project(&connection, "KeyStory");
        let session_id = seed_scene_session(&connection, &project_id);
        let (v1_id, user_id) =
            insert_complete_assistant(&connection, &session_id, "Hero finds the bronze key.", true);

        let memory = create_memory(
            &connection,
            CreateSceneMemoryInput {
                session_id: session_id.clone(),
                kind: SceneMemoryKind::Object,
                content: "Hero obtained the bronze key".to_string(),
                subject: Some("bronze key".to_string()),
                source_assistant_message_id: v1_id.clone(),
            },
        )
        .expect("memory on v1");

        let injected = load_injectable_memories(
            &connection,
            SimulationMode::Scene,
            &session_id,
            SimulationMemoryMode::Hybrid,
            SimulationGlobalMemoryMode::Hybrid,
        )
        .expect("inject v1");
        assert_eq!(injected.len(), 1);
        assert!(injected[0].content.contains("bronze key"));

        // Regenerate sibling: deactivate v1, activate v2 without the key.
        // New version gets a new seq (session_id+seq is unique) but same response_group_id.
        let now = utc_now_iso();
        let v2_id = Uuid::new_v4().to_string();
        let group_id: String = connection
            .query_row(
                "SELECT response_group_id FROM simulation_messages WHERE id = ?1",
                [&v1_id],
                |row| row.get(0),
            )
            .expect("group");
        let next_seq: i64 = connection
            .query_row(
                "SELECT COALESCE(MAX(seq), -1) + 1 FROM simulation_messages WHERE session_id = ?1",
                [&session_id],
                |row| row.get(0),
            )
            .expect("next seq");
        connection
            .execute(
                "UPDATE simulation_messages SET is_active_version = 0 WHERE id = ?1",
                [&v1_id],
            )
            .expect("deactivate v1");
        connection
            .execute(
                "INSERT INTO simulation_messages (
                    id, session_id, parent_message_id, seq, speaker, participant_id, content, status,
                    response_group_id, version_index, is_active_version, created_at, updated_at
                 ) VALUES (?1, ?2, ?3, ?4, 'assistant', NULL, ?5, 'complete', ?6, 2, 1, ?7, ?7)",
                rusqlite::params![
                    v2_id,
                    session_id,
                    user_id,
                    next_seq,
                    "Hero leaves empty-handed. No key.",
                    group_id,
                    now
                ],
            )
            .expect("v2");

        let injected_v2 = load_injectable_memories(
            &connection,
            SimulationMode::Scene,
            &session_id,
            SimulationMemoryMode::Hybrid,
            SimulationGlobalMemoryMode::Hybrid,
        )
        .expect("inject v2");
        assert!(
            injected_v2.is_empty(),
            "old key memory must not inject on regenerated timeline"
        );

        // Soft-deleted? No — row still exists, just inactive timeline.
        let listed = list_memories(
            &connection,
            ListSceneMemoriesInput {
                session_id: session_id.clone(),
                include_inactive_timeline: true,
            },
        )
        .expect("list inactive");
        assert_eq!(listed.len(), 1);
        assert!(!listed[0].on_active_timeline);
        assert_eq!(listed[0].memory.id, memory.id);

        // Switch back to v1 — memory returns.
        connection
            .execute(
                "UPDATE simulation_messages SET is_active_version = 0 WHERE id = ?1",
                [&v2_id],
            )
            .expect("deactivate v2");
        connection
            .execute(
                "UPDATE simulation_messages SET is_active_version = 1 WHERE id = ?1",
                [&v1_id],
            )
            .expect("reactivate v1");

        let injected_back = load_injectable_memories(
            &connection,
            SimulationMode::Scene,
            &session_id,
            SimulationMemoryMode::Hybrid,
            SimulationGlobalMemoryMode::Hybrid,
        )
        .expect("inject back");
        assert_eq!(injected_back.len(), 1);
        assert_eq!(injected_back[0].id, memory.id);
    }
}
