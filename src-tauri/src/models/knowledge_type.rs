use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KnowledgeType {
    pub id: String,
    pub project_id: Option<String>,
    pub name: String,
    pub description: String,
    pub is_builtin: bool,
    pub schema: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateCustomKnowledgeTypeInput {
    pub project_id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub schema: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateCustomKnowledgeTypeInput {
    pub id: String,
    pub name: String,
    pub description: String,
    pub schema: String,
}

#[derive(Debug, Serialize)]
pub struct KnowledgeTypeDeletePreview {
    pub entry_count: i64,
}
