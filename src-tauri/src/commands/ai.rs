//! Thin Tauri commands for project-grounded AI Q&A (Phase 5.3-D).

use tauri::{AppHandle, Manager, State};

use crate::ai::ai_service::{ask_about_project, AskProjectQuestionInput, AskProjectQuestionResult};
use crate::ai::inline_completion::{
    self, InlineCompleteInput, InlineCompleteResult,
};
use crate::ai::local_whisper::{
    self, LocalWhisperInstallState, LocalWhisperProgress, LocalWhisperServerState,
    LocalWhisperStatus,
};
use crate::ai::openai_compatible::{ChatCompletionsAdapter, ChatCompletionsClient};
use crate::ai::transcription::{
    self, TranscribeAudioInput, TranscribeAudioResult,
};
use crate::db::Db;
use crate::error::{AppError, CommandError};
use crate::services::credential_store::{CredentialPort, CredentialStore};

/// Ask a read-only, project-scoped question. Runs on Tauri's blocking pool (sync command).
///
/// Does not cancel remote inference; callers must ignore stale results after project switches.
#[tauri::command]
pub fn ask_ai_about_project(
    db: State<'_, Db>,
    credentials: State<'_, CredentialStore>,
    project_id: String,
    question: String,
) -> Result<AskProjectQuestionResult, CommandError> {
    let adapter = ChatCompletionsAdapter::new();
    Ok(ask_ai_about_project_inner(
        &db,
        credentials.inner(),
        &adapter,
        project_id,
        question,
    )?)
}

/// Manual inline manuscript continuation (no tools / Agent).
///
/// Uses the enabled provider + keyring. Cancel via `ai_inline_complete_cancel`.
/// Frontend must still discard stale responses after caret/doc changes.
#[tauri::command]
pub fn ai_inline_complete(
    db: State<'_, Db>,
    credentials: State<'_, CredentialStore>,
    input: InlineCompleteInput,
) -> Result<InlineCompleteResult, CommandError> {
    let adapter = ChatCompletionsAdapter::new();
    Ok(inline_completion::inline_complete(
        &db,
        credentials.inner(),
        &adapter,
        input,
    )?)
}

/// Abort an in-flight `ai_inline_complete` HTTP request when still active.
#[tauri::command]
pub fn ai_inline_complete_cancel(request_id: String) -> Result<bool, CommandError> {
    Ok(inline_completion::cancel_inline_complete(&request_id)?)
}

/// Transcribe recorded audio via cloud Provider or on-device whisper.cpp.
///
/// `backend`: `"cloud"` (default) or `"local"`.
#[tauri::command]
pub fn transcribe_audio(
    app: AppHandle,
    db: State<'_, Db>,
    credentials: State<'_, CredentialStore>,
    audio_base64: String,
    mime_type: String,
    language: Option<String>,
    backend: Option<String>,
) -> Result<TranscribeAudioResult, CommandError> {
    let input = TranscribeAudioInput {
        audio_base64,
        mime_type,
        language,
    };
    let backend = backend.unwrap_or_else(|| "cloud".to_string());
    match backend.trim().to_ascii_lowercase().as_str() {
        "local" => {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|error| AppError::Internal(error.to_string()))?;
            let server = app.state::<LocalWhisperServerState>();
            Ok(local_whisper::transcribe(
                &app_data_dir,
                server.inner(),
                input,
            )?)
        }
        "cloud" | "" => Ok(transcription::transcribe_audio(
            &db,
            credentials.inner(),
            input,
        )?),
        other => Err(CommandError::from(AppError::Validation(format!(
            "unknown transcription backend: {other}"
        )))),
    }
}

#[tauri::command]
pub fn get_local_whisper_status(app: AppHandle) -> Result<LocalWhisperStatus, CommandError> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| AppError::Internal(error.to_string()))?;
    Ok(local_whisper::get_status(&app_data_dir))
}

/// Start on-demand whisper.cpp download/install in a background thread.
/// Returns immediately; poll `get_local_whisper_progress` until `active` is false.
#[tauri::command]
pub fn ensure_local_whisper(
    app: AppHandle,
    install: State<'_, LocalWhisperInstallState>,
    server: State<'_, LocalWhisperServerState>,
    force: Option<bool>,
) -> Result<(), CommandError> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| AppError::Internal(error.to_string()))?;
    let force = force.unwrap_or(false);
    if force {
        server.stop();
    }
    Ok(local_whisper::start_runtime_install(
        app_data_dir,
        install.inner().clone(),
        force,
    )?)
}

#[tauri::command]
pub fn get_local_whisper_progress(
    install: State<'_, LocalWhisperInstallState>,
) -> Result<LocalWhisperProgress, CommandError> {
    Ok(install.progress_snapshot())
}

fn ask_ai_about_project_inner(
    db: &Db,
    credentials: &impl CredentialPort,
    chat: &impl ChatCompletionsClient,
    project_id: String,
    question: String,
) -> Result<AskProjectQuestionResult, AppError> {
    ask_about_project(
        db,
        credentials,
        chat,
        AskProjectQuestionInput {
            project_id,
            question,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::Mutex;

    use crate::ai::ai_service::{SourceReference, SourceType};
    use crate::ai::openai_compatible::{
        ChatCompletionRequest, ChatCompletionResult, ChatCompletionsClient,
    };
    use crate::db::open_memory_migrated;
    use crate::error::CommandError;
    use crate::models::{
        CreateAiProviderConfigInput, CreateChapterInput, CreateProjectInput, CreateVolumeInput,
        ProjectStatus, SaveChapterContentInput,
    };
    use crate::services::ai_provider_config_service;
    use crate::services::chapter_service;
    use crate::services::credential_store::MemoryCredentialStore;
    use crate::services::project_service;
    use crate::services::volume_service;

    struct FixedChat {
        answer: String,
        last: Mutex<Option<ChatCompletionRequest>>,
        fail: Mutex<Option<AppError>>,
    }

    impl FixedChat {
        fn ok(answer: &str) -> Self {
            Self {
                answer: answer.to_string(),
                last: Mutex::new(None),
                fail: Mutex::new(None),
            }
        }

        fn failing(error: AppError) -> Self {
            Self {
                answer: String::new(),
                last: Mutex::new(None),
                fail: Mutex::new(Some(error)),
            }
        }
    }

    impl ChatCompletionsClient for FixedChat {
        fn complete(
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

    fn test_db() -> Db {
        Db {
            connection: Mutex::new(Some(open_memory_migrated().expect("memory"))),
            path: PathBuf::from("test-ask-ai.sqlite"),
        }
    }

    fn seed_ready_project(db: &Db, credentials: &MemoryCredentialStore) -> String {
        use crate::commands::db_lock::lock_db;

        let conn = lock_db(db).expect("lock");
        let project = project_service::create_project(
            &conn,
            CreateProjectInput {
                name: "Ask Cmd".to_string(),
                description: None,
                status: Some(ProjectStatus::Active),
                writing_format: None,
            },
        )
        .expect("project");
        let volume = volume_service::create_volume(
            &conn,
            CreateVolumeInput {
                project_id: project.id.clone(),
                title: "V".to_string(),
                description: None,
            },
        )
        .expect("volume");
        let chapter = chapter_service::create_chapter(
            &conn,
            CreateChapterInput {
                project_id: project.id.clone(),
                volume_id: Some(volume.id),
                parent_id: None,
                title: "CmdToken Chapter".to_string(),
                        role: None,
        },
        )
        .expect("chapter");
        chapter_service::save_chapter_content(
            &conn,
            SaveChapterContentInput {
                id: chapter.id,
                content: "CmdToken material body".to_string(),
            },
        )
        .expect("save");

        let provider = ai_provider_config_service::create_provider_config(
            &conn,
            CreateAiProviderConfigInput {
                display_name: "P".to_string(),
                base_url: "https://api.example.com".to_string(),
                model: "gpt-test".to_string(),
                supports_tools: false,
                supports_transcription: false,
                transcription_model: String::new(),
            },
        )
        .expect("provider");
        ai_provider_config_service::enable_provider_config(&conn, &provider.id).expect("enable");
        credentials
            .set(&provider.id, "sk-command-layer-secret")
            .expect("key");
        project.id
    }

    #[test]
    fn command_inner_forwards_answer_and_sources() {
        let db = test_db();
        let credentials = MemoryCredentialStore::new();
        let project_id = seed_ready_project(&db, &credentials);
        let chat = FixedChat::ok("command answer");

        let result = ask_ai_about_project_inner(
            &db,
            &credentials,
            &chat,
            project_id,
            "CmdToken".to_string(),
        )
        .expect("ask");

        assert_eq!(result.answer, "command answer");
        assert_eq!(result.sources.len(), 1);
        assert_eq!(result.sources[0].source_type, SourceType::Chapter);
        assert_eq!(result.sources[0].title, "CmdToken Chapter");

        let request = chat.last.lock().expect("lock").clone().expect("captured");
        assert_eq!(request.model, "gpt-test");
        assert_eq!(request.api_key, "sk-command-layer-secret");
        assert!(request.messages[1]
            .content
            .contains("CmdToken material body"));

        let json = serde_json::to_value(&result).expect("json");
        assert_eq!(json["answer"], "command answer");
        assert_eq!(json["sources"][0]["source_type"], "chapter");
        assert_eq!(json["sources"][0]["source_id"], result.sources[0].source_id);
        assert_eq!(json["sources"][0]["title"], "CmdToken Chapter");
        let encoded = json.to_string();
        assert!(!encoded.contains("sk-command-layer-secret"));
        assert!(!encoded.contains("Bearer"));
        assert!(!encoded.contains("system prompt"));
    }

    #[test]
    fn command_errors_map_without_leaking_secrets() {
        let db = test_db();
        let credentials = MemoryCredentialStore::new();
        let project_id = seed_ready_project(&db, &credentials);
        let chat = FixedChat::failing(AppError::AiHttp);

        let err = ask_ai_about_project_inner(
            &db,
            &credentials,
            &chat,
            project_id,
            "CmdToken".to_string(),
        )
        .expect_err("http");

        let mapped = CommandError::from(err);
        assert_eq!(mapped.code, "AI_HTTP");
        assert!(!mapped.message.contains("sk-"));
        assert!(!mapped.message.to_ascii_lowercase().contains("bearer"));
        assert!(!mapped.message.contains("CmdToken material"));
    }

    #[test]
    fn validation_errors_propagate_from_service() {
        let db = test_db();
        let credentials = MemoryCredentialStore::new();
        let chat = FixedChat::ok("unused");

        let err = ask_ai_about_project_inner(
            &db,
            &credentials,
            &chat,
            "not-a-uuid".to_string(),
            "hello".to_string(),
        )
        .expect_err("bad id");
        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(CommandError::from(err).code, "VALIDATION");
    }

    #[test]
    fn source_reference_dto_uses_stable_snake_case_fields() {
        let source = SourceReference {
            source_type: SourceType::KnowledgeEntry,
            source_id: "e1".to_string(),
            title: "Hero".to_string(),
        };
        let value = serde_json::to_value(&source).expect("json");
        assert_eq!(
            value,
            serde_json::json!({
                "source_type": "knowledge_entry",
                "source_id": "e1",
                "title": "Hero",
            })
        );
    }

    #[test]
    fn production_command_path_constructs_real_adapter_type() {
        // Compile-time / construction smoke: the public command builds
        // ChatCompletionsAdapter (not only a test double).
        let adapter = ChatCompletionsAdapter::new();
        let _: &dyn ChatCompletionsClient = &adapter;
    }

    #[test]
    fn ask_result_json_contract_exposes_only_answer_and_sources() {
        let result = AskProjectQuestionResult {
            answer: "ok".to_string(),
            sources: vec![
                SourceReference {
                    source_type: SourceType::Chapter,
                    source_id: "c1".to_string(),
                    title: "C".to_string(),
                },
                SourceReference {
                    source_type: SourceType::KnowledgeEntry,
                    source_id: "e1".to_string(),
                    title: "E".to_string(),
                },
            ],
        };
        let value = serde_json::to_value(&result).expect("json");
        let obj = value.as_object().expect("object");
        assert_eq!(obj.len(), 2);
        assert!(obj.contains_key("answer"));
        assert!(obj.contains_key("sources"));
        assert!(!obj.contains_key("api_key"));
        assert!(!obj.contains_key("project_id"));
        assert_eq!(value["sources"][1]["source_type"], "knowledge_entry");
    }
}
