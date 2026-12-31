use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ManuscriptBranch {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub head_stage_id: Option<String>,
    pub is_primary: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ManuscriptStageSummary {
    pub id: String,
    pub project_id: String,
    pub parent_id: Option<String>,
    pub merge_parent_id: Option<String>,
    pub branch_id: String,
    pub branch_name: String,
    pub title: String,
    pub chapter_count: i64,
    pub word_count: i64,
    pub created_at: String,
    pub is_based_on: bool,
    pub is_branch_head: bool,
    pub child_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManuscriptProjectState {
    pub project_id: String,
    pub active_branch_id: Option<String>,
    pub based_on_stage_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManuscriptTreeView {
    pub state: ManuscriptProjectState,
    pub branches: Vec<ManuscriptBranch>,
    pub stages: Vec<ManuscriptStageSummary>,
    pub stage_limit: i64,
    pub stage_count: i64,
}

#[derive(Debug, Deserialize)]
pub struct SaveManuscriptStageInput {
    pub project_id: String,
    #[serde(default)]
    pub title: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RenameManuscriptStageInput {
    pub stage_id: String,
    pub title: String,
}

#[derive(Debug, Deserialize)]
pub struct ForkManuscriptBranchInput {
    pub project_id: String,
    pub from_stage_id: String,
    pub name: String,
    /// When true (default), set active branch to the new branch.
    #[serde(default = "default_true")]
    pub switch_to_branch: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
pub struct SwitchManuscriptStageInput {
    pub project_id: String,
    pub stage_id: String,
}

#[derive(Debug, Deserialize)]
pub struct DeleteManuscriptStageInput {
    pub stage_id: String,
    /// When true, delete the whole descendant subtree.
    #[serde(default)]
    pub recursive: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StageCompareStatus {
    Same,
    Different,
    OnlyWorking,
    OnlyStage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageChapterCompareRow {
    pub chapter_id: String,
    pub title: String,
    pub working_title: Option<String>,
    pub stage_title: Option<String>,
    pub status: StageCompareStatus,
    pub working_word_count: i64,
    pub stage_word_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageCompareResult {
    pub stage_id: String,
    pub rows: Vec<StageChapterCompareRow>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StageMergeAction {
    KeepWorking,
    TakeSource,
    KeepBoth,
}

#[derive(Debug, Deserialize)]
pub struct StageMergeDecision {
    pub chapter_id: String,
    pub action: StageMergeAction,
}

#[derive(Debug, Deserialize)]
pub struct MergeManuscriptStageInput {
    pub project_id: String,
    pub source_stage_id: String,
    pub decisions: Vec<StageMergeDecision>,
    /// Source-only chapter ids to append into working copy.
    #[serde(default)]
    pub append_chapter_ids: Vec<String>,
    #[serde(default)]
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageChapterContentView {
    pub chapter_id: String,
    pub title: String,
    pub working_content: Option<String>,
    pub stage_content: Option<String>,
}
