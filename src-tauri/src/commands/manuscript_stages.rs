use tauri::State;

use crate::commands::db_lock::lock_db;
use crate::db::Db;
use crate::error::CommandError;
use crate::models::{
    DeleteManuscriptStageInput, ForkManuscriptBranchInput, MergeManuscriptStageInput,
    ManuscriptBranch, ManuscriptStageSummary, ManuscriptTreeView, RenameManuscriptStageInput,
    SaveManuscriptStageInput, StageChapterContentView, StageCompareResult,
    SwitchManuscriptStageInput,
};
use crate::services::manuscript_stage_service;

#[tauri::command]
pub fn list_manuscript_stages(
    db: State<'_, Db>,
    project_id: String,
) -> Result<ManuscriptTreeView, CommandError> {
    let connection = lock_db(&db)?;
    Ok(manuscript_stage_service::get_tree(
        &connection,
        &project_id,
    )?)
}

#[tauri::command]
pub fn save_manuscript_stage(
    db: State<'_, Db>,
    project_id: String,
    title: Option<String>,
) -> Result<ManuscriptStageSummary, CommandError> {
    let connection = lock_db(&db)?;
    Ok(manuscript_stage_service::save_stage(
        &connection,
        SaveManuscriptStageInput { project_id, title },
    )?)
}

#[tauri::command]
pub fn rename_manuscript_stage(
    db: State<'_, Db>,
    stage_id: String,
    title: String,
) -> Result<ManuscriptStageSummary, CommandError> {
    let connection = lock_db(&db)?;
    Ok(manuscript_stage_service::rename_stage(
        &connection,
        RenameManuscriptStageInput { stage_id, title },
    )?)
}

#[tauri::command]
pub fn switch_manuscript_stage(
    db: State<'_, Db>,
    project_id: String,
    stage_id: String,
) -> Result<ManuscriptTreeView, CommandError> {
    let connection = lock_db(&db)?;
    Ok(manuscript_stage_service::switch_to_stage(
        &connection,
        SwitchManuscriptStageInput {
            project_id,
            stage_id,
        },
    )?)
}

#[tauri::command]
pub fn delete_manuscript_stage(
    db: State<'_, Db>,
    stage_id: String,
    recursive: Option<bool>,
) -> Result<ManuscriptTreeView, CommandError> {
    let connection = lock_db(&db)?;
    Ok(manuscript_stage_service::delete_stage(
        &connection,
        DeleteManuscriptStageInput {
            stage_id,
            recursive: recursive.unwrap_or(false),
        },
    )?)
}

#[tauri::command]
pub fn fork_manuscript_branch(
    db: State<'_, Db>,
    project_id: String,
    from_stage_id: String,
    name: String,
    switch_to_branch: Option<bool>,
) -> Result<ManuscriptBranch, CommandError> {
    let connection = lock_db(&db)?;
    Ok(manuscript_stage_service::fork_branch(
        &connection,
        ForkManuscriptBranchInput {
            project_id,
            from_stage_id,
            name,
            switch_to_branch: switch_to_branch.unwrap_or(true),
        },
    )?)
}

#[tauri::command]
pub fn compare_manuscript_stage(
    db: State<'_, Db>,
    project_id: String,
    stage_id: String,
) -> Result<StageCompareResult, CommandError> {
    let connection = lock_db(&db)?;
    Ok(manuscript_stage_service::compare_stage(
        &connection,
        &project_id,
        &stage_id,
    )?)
}

#[tauri::command]
pub fn get_manuscript_stage_chapter_contents(
    db: State<'_, Db>,
    project_id: String,
    stage_id: String,
    chapter_id: String,
) -> Result<StageChapterContentView, CommandError> {
    let connection = lock_db(&db)?;
    Ok(manuscript_stage_service::get_chapter_contents(
        &connection,
        &project_id,
        &stage_id,
        &chapter_id,
    )?)
}

#[tauri::command]
pub fn merge_manuscript_stage(
    db: State<'_, Db>,
    project_id: String,
    source_stage_id: String,
    decisions: Vec<crate::models::StageMergeDecision>,
    append_chapter_ids: Option<Vec<String>>,
    title: Option<String>,
) -> Result<ManuscriptTreeView, CommandError> {
    let connection = lock_db(&db)?;
    Ok(manuscript_stage_service::merge_from_stage(
        &connection,
        MergeManuscriptStageInput {
            project_id,
            source_stage_id,
            decisions,
            append_chapter_ids: append_chapter_ids.unwrap_or_default(),
            title,
        },
    )?)
}
