use tauri::State;

use crate::ai::openai_compatible::ChatCompletionsAdapter;
use crate::commands::db_lock::lock_db;
use crate::db::Db;
use crate::error::CommandError;
use crate::services::credential_store::CredentialStore;
use crate::simulation::{
    self, ConfirmSceneMemoryCandidateInput, CreateSceneMemoryInput, CreateSimulationMessageInput,
    CreateSimulationParticipantInput, CreateSimulationSessionInput, ListSceneMemoriesInput,
    ListSceneMemoryCandidatesInput, ListSimulationCharacterCandidatesInput,
    RetrySceneMemoryExtractionInput, SceneMemory, SceneMemoryCandidateView, SceneMemoryExtraction,
    SceneMemoryView, SimulationCharacterCandidate, SimulationCharacterTypeOption,
    SimulationContinueTurnInput, SimulationContinueTurnResult, SimulationEditResendInput,
    SimulationEditResendResult, SimulationMessage, SimulationParticipant,
    SimulationRegenerateTurnInput, SimulationRegenerateTurnResult, SimulationSendTurnInput,
    SimulationSendTurnResult, SimulationSession, UpdateSceneMemoryInput,
    UpdateSimulationMessageInput, UpdateSimulationParticipantInput, UpdateSimulationSessionInput,
    UpsertSimulationUserAvatarInput,
};

#[tauri::command]
pub fn list_simulation_sessions(
    db: State<'_, Db>,
    project_id: String,
    include_archived: Option<bool>,
) -> Result<Vec<SimulationSession>, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::list_sessions(
        &connection,
        &project_id,
        include_archived.unwrap_or(false),
    )?)
}

#[tauri::command]
pub fn get_simulation_session(
    db: State<'_, Db>,
    id: String,
) -> Result<SimulationSession, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::get_session(&connection, &id)?)
}

#[tauri::command]
pub fn create_simulation_session(
    db: State<'_, Db>,
    input: CreateSimulationSessionInput,
) -> Result<SimulationSession, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::create_session(&connection, input)?)
}

#[tauri::command]
pub fn update_simulation_session(
    db: State<'_, Db>,
    input: UpdateSimulationSessionInput,
) -> Result<SimulationSession, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::update_session(&connection, input)?)
}

#[tauri::command]
pub fn archive_simulation_session(
    db: State<'_, Db>,
    id: String,
) -> Result<SimulationSession, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::archive_session(&connection, &id)?)
}

#[tauri::command]
pub fn unarchive_simulation_session(
    db: State<'_, Db>,
    id: String,
) -> Result<SimulationSession, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::unarchive_session(&connection, &id)?)
}

#[tauri::command]
pub fn delete_simulation_session(db: State<'_, Db>, id: String) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::delete_session(&connection, &id)?)
}

#[tauri::command]
pub fn list_simulation_character_types(
    db: State<'_, Db>,
    project_id: String,
) -> Result<Vec<SimulationCharacterTypeOption>, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::list_character_types(&connection, &project_id)?)
}

#[tauri::command]
pub fn list_simulation_character_candidates(
    db: State<'_, Db>,
    input: ListSimulationCharacterCandidatesInput,
) -> Result<Vec<SimulationCharacterCandidate>, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::list_character_candidates(&connection, input)?)
}

#[tauri::command]
pub fn list_simulation_participants(
    db: State<'_, Db>,
    session_id: String,
) -> Result<Vec<SimulationParticipant>, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::list_participants(&connection, &session_id)?)
}

#[tauri::command]
pub fn create_simulation_participant(
    db: State<'_, Db>,
    input: CreateSimulationParticipantInput,
) -> Result<SimulationParticipant, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::create_participant(&connection, input)?)
}

#[tauri::command]
pub fn upsert_simulation_user_avatar(
    db: State<'_, Db>,
    input: UpsertSimulationUserAvatarInput,
) -> Result<SimulationParticipant, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::upsert_user_avatar(&connection, input)?)
}

#[tauri::command]
pub fn update_simulation_participant(
    db: State<'_, Db>,
    input: UpdateSimulationParticipantInput,
) -> Result<SimulationParticipant, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::update_participant(&connection, input)?)
}

#[tauri::command]
pub fn refresh_simulation_participant(
    db: State<'_, Db>,
    id: String,
) -> Result<SimulationParticipant, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::refresh_participant(&connection, &id)?)
}

#[tauri::command]
pub fn delete_simulation_participant(db: State<'_, Db>, id: String) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::delete_participant(&connection, &id)?)
}

#[tauri::command]
pub fn list_simulation_messages(
    db: State<'_, Db>,
    session_id: String,
) -> Result<Vec<SimulationMessage>, CommandError> {
    // Idle-only recovery (skips sessions with an in-process active turn).
    let _ = simulation::recover_interrupted_messages(&db, &session_id);
    let connection = lock_db(&db)?;
    Ok(simulation::list_messages(&connection, &session_id)?)
}

#[tauri::command]
pub fn create_simulation_message(
    db: State<'_, Db>,
    input: CreateSimulationMessageInput,
) -> Result<SimulationMessage, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::create_message(&connection, input)?)
}

#[tauri::command]
pub fn update_simulation_message(
    db: State<'_, Db>,
    input: UpdateSimulationMessageInput,
) -> Result<SimulationMessage, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::update_message(&connection, input)?)
}

#[tauri::command]
pub fn delete_simulation_message(db: State<'_, Db>, id: String) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::delete_message(&connection, &id)?)
}

/// Run one Simulation turn (user message + assistant reply).
///
/// Sync command on Tauri's blocking pool (same pattern as Ask).
/// Cancel via `simulation_cancel_turn` aborts the in-flight provider HTTP request.
#[tauri::command]
pub fn simulation_send_turn(
    db: State<'_, Db>,
    credentials: State<'_, CredentialStore>,
    input: SimulationSendTurnInput,
) -> Result<SimulationSendTurnResult, CommandError> {
    let adapter = ChatCompletionsAdapter::new();
    Ok(simulation::send_turn(
        &db,
        credentials.inner(),
        &adapter,
        input,
    )?)
}

/// Cancel an in-flight turn for a session and abort its provider HTTP request.
#[tauri::command]
pub fn simulation_cancel_turn(
    session_id: String,
) -> Result<bool, CommandError> {
    Ok(simulation::cancel_turn(&session_id)?)
}

/// Regenerate the latest complete assistant reply as a new version.
#[tauri::command]
pub fn simulation_regenerate_turn(
    db: State<'_, Db>,
    credentials: State<'_, CredentialStore>,
    input: SimulationRegenerateTurnInput,
) -> Result<SimulationRegenerateTurnResult, CommandError> {
    let adapter = ChatCompletionsAdapter::new();
    Ok(simulation::regenerate_turn(
        &db,
        credentials.inner(),
        &adapter,
        input,
    )?)
}

/// Continue from the active assistant version as a new full readable version.
#[tauri::command]
pub fn simulation_continue_turn(
    db: State<'_, Db>,
    credentials: State<'_, CredentialStore>,
    input: SimulationContinueTurnInput,
) -> Result<SimulationContinueTurnResult, CommandError> {
    let adapter = ChatCompletionsAdapter::new();
    Ok(simulation::continue_turn(
        &db,
        credentials.inner(),
        &adapter,
        input,
    )?)
}

/// Edit the latest author input + turn instructions and regenerate a new assistant version.
#[tauri::command]
pub fn simulation_edit_resend_turn(
    db: State<'_, Db>,
    credentials: State<'_, CredentialStore>,
    input: SimulationEditResendInput,
) -> Result<SimulationEditResendResult, CommandError> {
    let adapter = ChatCompletionsAdapter::new();
    Ok(simulation::edit_resend_turn(
        &db,
        credentials.inner(),
        &adapter,
        input,
    )?)
}

/// Activate one complete assistant version within its response group.
#[tauri::command]
pub fn simulation_set_active_version(
    db: State<'_, Db>,
    message_id: String,
) -> Result<SimulationMessage, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::set_active_message_version(
        &connection,
        &message_id,
    )?)
}

#[tauri::command]
pub fn list_scene_memories(
    db: State<'_, Db>,
    input: ListSceneMemoriesInput,
) -> Result<Vec<SceneMemoryView>, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::list_memories(&connection, input)?)
}

#[tauri::command]
pub fn create_scene_memory(
    db: State<'_, Db>,
    input: CreateSceneMemoryInput,
) -> Result<SceneMemory, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::create_memory(&connection, input)?)
}

#[tauri::command]
pub fn update_scene_memory(
    db: State<'_, Db>,
    input: UpdateSceneMemoryInput,
) -> Result<SceneMemory, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::update_memory(&connection, input)?)
}

#[tauri::command]
pub fn delete_scene_memory(db: State<'_, Db>, id: String) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::soft_delete_memory(&connection, &id)?)
}

#[tauri::command]
pub fn list_scene_memory_candidates(
    db: State<'_, Db>,
    input: ListSceneMemoryCandidatesInput,
) -> Result<Vec<SceneMemoryCandidateView>, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::list_candidates(&connection, input)?)
}

#[tauri::command]
pub fn confirm_scene_memory_candidate(
    db: State<'_, Db>,
    input: ConfirmSceneMemoryCandidateInput,
) -> Result<SceneMemory, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::confirm_candidate(&connection, input)?)
}

#[tauri::command]
pub fn dismiss_scene_memory_candidate(
    db: State<'_, Db>,
    id: String,
) -> Result<(), CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::dismiss_candidate(&connection, &id)?)
}

#[tauri::command]
pub fn list_scene_memory_extractions(
    db: State<'_, Db>,
    session_id: String,
) -> Result<Vec<SceneMemoryExtraction>, CommandError> {
    let connection = lock_db(&db)?;
    Ok(simulation::list_extractions_for_session(
        &connection,
        &session_id,
    )?)
}

#[tauri::command]
pub fn retry_scene_memory_extraction(
    db: State<'_, Db>,
    credentials: State<'_, CredentialStore>,
    input: RetrySceneMemoryExtractionInput,
) -> Result<SceneMemoryExtraction, CommandError> {
    let connection = lock_db(&db)?;
    let global = input
        .global_memory_mode
        .unwrap_or(crate::simulation::SimulationGlobalMemoryMode::DEFAULT);
    Ok(simulation::retry_extraction(
        &db.path,
        &connection,
        credentials.inner(),
        &input.session_id,
        &input.source_assistant_message_id,
        global,
    )?)
}
