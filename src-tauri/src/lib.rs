mod account;
mod ai;
mod cloud_backup;
mod commands;
mod db;
mod diagnostics;
mod error;
mod logging;
mod models;
mod repositories;
mod services;
mod simulation;
mod time_util;
mod tray;

#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod vacuum_into_ro_probe_tests;

use std::sync::{Arc, Mutex};

use tauri::Manager;

use crate::account::AccountAuthService;
use crate::db::Db;
use crate::diagnostics::{DiagEvent, TARGET_STARTUP};
use crate::services::credential_store::CredentialStore;
use crate::services::agent_image_staging::{self, AgentImageStagingStore};
use crate::services::import_staging::{self, ImportStagingStore};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            // Soft file-logger install: failures leave no global logger and do not
            // abort setup. DB / path errors below still fail startup normally.
            let _ = logging::try_init_file_logger(app.handle());

            diagnostics::emit_info(TARGET_STARTUP, DiagEvent::AppStart);

            let app_data_dir = app.path().app_data_dir()?;
            let db_path = app_data_dir.join("virelai.sqlite");
            // AppError Display may include paths for the setup failure surface; logs use codes only.
            let connection = db::open_and_migrate(&db_path)
                .map_err(|error| Box::<dyn std::error::Error>::from(error.to_string()))?;
            app.manage(Db {
                connection: Mutex::new(Some(connection)),
                path: db_path,
            });
            app.manage(CredentialStore::new());
            // Soft account init: missing Supabase config / keyring issues never
            // abort startup or touch SQLite.
            app.manage(AccountAuthService::bootstrap());
            app.manage(crate::cloud_backup::CloudBackupService::bootstrap());
            let import_staging = Arc::new(ImportStagingStore::new());
            import_staging::init_global(import_staging.clone());
            app.manage(import_staging);
            let agent_image_staging = Arc::new(AgentImageStagingStore::new());
            agent_image_staging::init_global(agent_image_staging.clone());
            app.manage(agent_image_staging);
            app.manage(crate::ai::agent::AgentRuntimeState::default());
            app.manage(crate::ai::local_whisper::LocalWhisperInstallState::default());
            app.manage(crate::ai::local_whisper::LocalWhisperServerState::default());
            // Soft tray install: missing icon must not abort startup.
            if let Err(error) = tray::setup_tray(app) {
                log::warn!("tray setup skipped: {error}");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::health::ping,
            commands::auth::auth_get_account,
            commands::auth::auth_sign_up,
            commands::auth::auth_sign_in,
            commands::auth::auth_resend_verification,
            commands::auth::auth_sign_out,
            commands::auth::auth_delete_account,
            commands::auth::auth_request_password_reset,
            commands::auth::auth_reset_password_with_otp,
            commands::auth::auth_change_password,
            commands::health::db_health,
            commands::app_data::get_app_data_info,
            commands::app_data::open_app_data_dir,
            commands::app_data::open_feedback_url,
            commands::app_data::open_external_url,
            commands::editor_font::import_editor_font,
            commands::editor_font::get_editor_custom_font_meta,
            commands::editor_font::load_editor_custom_font,
            commands::editor_font::clear_editor_custom_font,
            commands::media_asset::import_media_asset_cmd,
            commands::media_asset::import_media_asset_from_path_cmd,
            commands::media_asset::get_media_asset_cmd,
            commands::media_asset::get_media_asset_summary_cmd,
            commands::media_asset::export_media_asset_to_path_cmd,
            commands::agent_image::agent_stage_image,
            commands::agent_image::agent_stage_image_from_path,
            commands::agent_image::agent_get_staged_image,
            commands::agent_image::agent_discard_staged_image,
            commands::agent_image::export_base64_image_to_path,
            commands::import::import_parse_path,
            commands::import::import_parse_text,
            commands::import::import_preview_plan,
            commands::import::import_apply,
            commands::import::import_discard,
            commands::export::export_project_pdf,
            commands::export::export_chapter_pdf,
            commands::export::export_body_pdf,
            commands::export::export_volume_pdf,
            commands::export::export_project_docx,
            commands::export::export_chapter_docx,
            commands::export::export_body_docx,
            commands::export::export_volume_docx,
            commands::backup::backup_database,
            commands::restore::restore_database,
            commands::encrypted_backup::export_encrypted_backup,
            commands::encrypted_backup::verify_encrypted_backup_password,
            commands::encrypted_backup::import_encrypted_backup,
            commands::cloud_backup::cloud_backup_status,
            commands::cloud_backup::cloud_backup_connect_google,
            commands::cloud_backup::cloud_backup_disconnect_google,
            commands::cloud_backup::cloud_backup_list,
            commands::cloud_backup::cloud_backup_create,
            commands::cloud_backup::cloud_backup_delete,
            commands::cloud_backup::cloud_backup_restore,
            commands::cloud_backup::cloud_backup_progress,
            commands::cloud_backup::cloud_backup_cancel,
            commands::ai::ask_ai_about_project,
            commands::ai::ai_inline_complete,
            commands::ai::ai_inline_complete_cancel,
            commands::ai::transcribe_audio,
            commands::ai::get_local_whisper_status,
            commands::ai::ensure_local_whisper,
            commands::ai::get_local_whisper_progress,
            commands::agent::agent_list_sessions,
            commands::agent::agent_create_session,
            commands::agent::agent_delete_session,
            commands::agent::agent_get_session,
            commands::agent::agent_ensure_session,
            commands::agent::agent_start_task,
            commands::agent::agent_confirm_proposal,
            commands::agent::agent_reject_proposal,
            commands::agent::agent_cancel_task,
            commands::agent::agent_get_task_snapshot,
            commands::agent::agent_list_undoable,
            commands::agent::agent_undo_change,
            commands::agent::agent_undo_task_changes,
            commands::agent::agent_keep_changes,
            commands::agent::agent_rewind_session,
            commands::agent::agent_append_ask_turn,
            commands::agent::agent_notify_restore_succeeded,
            commands::ai_provider_configs::list_ai_provider_configs,
            commands::ai_provider_configs::get_ai_provider_config,
            commands::ai_provider_configs::create_ai_provider_config,
            commands::ai_provider_configs::update_ai_provider_config,
            commands::ai_provider_configs::enable_ai_provider_config,
            commands::ai_provider_configs::disable_ai_provider_config,
            commands::ai_provider_configs::set_ai_provider_api_key,
            commands::ai_provider_configs::clear_ai_provider_api_key,
            commands::ai_provider_configs::delete_ai_provider_config,
            commands::manuscript_stages::list_manuscript_stages,
            commands::manuscript_stages::save_manuscript_stage,
            commands::manuscript_stages::rename_manuscript_stage,
            commands::manuscript_stages::switch_manuscript_stage,
            commands::manuscript_stages::delete_manuscript_stage,
            commands::manuscript_stages::fork_manuscript_branch,
            commands::manuscript_stages::compare_manuscript_stage,
            commands::manuscript_stages::get_manuscript_stage_chapter_contents,
            commands::manuscript_stages::merge_manuscript_stage,
            commands::projects::list_projects,
            commands::recent_edits::list_recently_edited,
            commands::statistics::get_workspace_statistics,
            commands::statistics::get_project_statistics,
            commands::statistics::persist_writing_focus_segments,
            commands::projects::get_project,
            commands::projects::create_project,
            commands::projects::update_project,
            commands::projects::archive_project,
            commands::projects::delete_project,
            commands::volumes::list_volumes,
            commands::volumes::create_volume,
            commands::volumes::update_volume,
            commands::volumes::preview_delete_volume,
            commands::volumes::delete_volume,
            commands::volumes::move_volume,
            commands::volumes::reorder_volume,
            commands::book_structure::ensure_book_sections,
            commands::book_structure::create_matter_chapter,
            commands::book_structure::regenerate_toc,
            commands::knowledge_types::list_knowledge_types,
            commands::knowledge_types::create_custom_knowledge_type,
            commands::knowledge_types::update_custom_knowledge_type,
            commands::knowledge_types::preview_delete_custom_knowledge_type,
            commands::knowledge_types::delete_custom_knowledge_type,
            commands::knowledge_entries::list_library_knowledge_entries,
            commands::knowledge_entries::list_library_type_names,
            commands::knowledge_entries::list_knowledge_entries,
            commands::knowledge_entries::get_knowledge_entry,
            commands::knowledge_entries::create_knowledge_entry,
            commands::knowledge_entries::update_knowledge_entry,
            commands::knowledge_entries::preview_delete_knowledge_entry,
            commands::knowledge_entries::delete_knowledge_entry,
            commands::search::search_project,
            commands::relationships::list_project_relationship_graph,
            commands::relationships::list_entry_relationships,
            commands::relationships::create_entry_relationship,
            commands::relationships::update_relationship,
            commands::relationships::list_chapter_relationships,
            commands::relationships::list_entry_chapter_relationships,
            commands::relationships::create_chapter_entry_relationship,
            commands::relationships::update_chapter_entry_relationship,
            commands::relationships::delete_relationship,
            commands::relationship_suggestions::list_entry_relationship_suggestions,
            commands::relationship_suggestions::recompute_entry_relationship_suggestions,
            commands::relationship_suggestions::list_chapter_relationship_suggestions,
            commands::relationship_suggestions::recompute_chapter_relationship_suggestions,
            commands::relationship_suggestions::accept_relationship_suggestion,
            commands::relationship_suggestions::dismiss_relationship_suggestion,
            commands::tags::list_tags,
            commands::tags::create_tag,
            commands::tags::rename_tag,
            commands::tags::preview_delete_tag,
            commands::tags::delete_tag,
            commands::tags::list_entry_tags,
            commands::tags::attach_tag_to_entry,
            commands::tags::detach_tag_from_entry,
            commands::scratch::list_scratch_notes,
            commands::scratch::get_scratch_note,
            commands::scratch::create_scratch_note,
            commands::scratch::update_scratch_note,
            commands::scratch::delete_scratch_note,
            commands::scratch::list_story_briefs,
            commands::scratch::get_story_brief,
            commands::scratch::create_story_brief,
            commands::scratch::update_story_brief,
            commands::scratch::delete_story_brief,
            commands::chapters::list_chapters,
            commands::chapters::get_chapter,
            commands::chapters::create_chapter,
            commands::chapters::update_chapter,
            commands::chapters::save_chapter_content,
            commands::chapters::preview_delete_chapter,
            commands::chapters::delete_chapter,
            commands::chapters::move_chapter,
            commands::chapters::reorder_chapter,
            commands::chapters::relocate_chapter,
            commands::simulation::list_simulation_sessions,
            commands::simulation::get_simulation_session,
            commands::simulation::create_simulation_session,
            commands::simulation::update_simulation_session,
            commands::simulation::archive_simulation_session,
            commands::simulation::unarchive_simulation_session,
            commands::simulation::delete_simulation_session,
            commands::simulation::list_simulation_character_types,
            commands::simulation::list_simulation_character_candidates,
            commands::simulation::list_simulation_participants,
            commands::simulation::create_simulation_participant,
            commands::simulation::upsert_simulation_user_avatar,
            commands::simulation::update_simulation_participant,
            commands::simulation::refresh_simulation_participant,
            commands::simulation::delete_simulation_participant,
            commands::simulation::list_simulation_messages,
            commands::simulation::create_simulation_message,
            commands::simulation::update_simulation_message,
            commands::simulation::delete_simulation_message,
            commands::simulation::simulation_send_turn,
            commands::simulation::simulation_cancel_turn,
            commands::simulation::simulation_regenerate_turn,
            commands::simulation::simulation_continue_turn,
            commands::simulation::simulation_edit_resend_turn,
            commands::simulation::simulation_set_active_version,
            commands::simulation::list_scene_memories,
            commands::simulation::create_scene_memory,
            commands::simulation::update_scene_memory,
            commands::simulation::delete_scene_memory,
            commands::simulation::list_scene_memory_candidates,
            commands::simulation::confirm_scene_memory_candidate,
            commands::simulation::dismiss_scene_memory_candidate,
            commands::simulation::list_scene_memory_extractions,
            commands::simulation::retry_scene_memory_extraction,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
