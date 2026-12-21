use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KnowledgeEntrySummary {
    pub id: String,
    pub project_id: String,
    pub type_id: String,
    pub name: String,
    pub summary: String,
    pub custom_fields: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Cross-project Library catalog row (ADR-036). No `content` body.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryKnowledgeEntry {
    pub id: String,
    pub project_id: String,
    pub project_name: String,
    pub type_id: String,
    pub type_name: String,
    pub name: String,
    pub summary: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListLibraryKnowledgeEntriesInput {
    #[serde(default)]
    pub project_id: Option<String>,
    /// Match knowledge type display name (types are per-project; ids differ).
    #[serde(default)]
    pub type_name: Option<String>,
    /// Case-insensitive substring on name or summary.
    #[serde(default)]
    pub query: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KnowledgeEntry {
    pub id: String,
    pub project_id: String,
    pub type_id: String,
    pub name: String,
    pub summary: String,
    pub content: String,
    pub custom_fields: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<&KnowledgeEntry> for KnowledgeEntrySummary {
    fn from(entry: &KnowledgeEntry) -> Self {
        Self {
            id: entry.id.clone(),
            project_id: entry.project_id.clone(),
            type_id: entry.type_id.clone(),
            name: entry.name.clone(),
            summary: entry.summary.clone(),
            custom_fields: entry.custom_fields.clone(),
            created_at: entry.created_at.clone(),
            updated_at: entry.updated_at.clone(),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateKnowledgeEntryInput {
    pub project_id: String,
    pub type_id: String,
    pub name: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub custom_fields: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateKnowledgeEntryInput {
    pub id: String,
    pub name: String,
    pub summary: String,
    pub content: String,
    pub custom_fields: String,
}

#[derive(Debug, Serialize)]
pub struct KnowledgeEntryDeletePreview {
    pub name: String,
    pub relationship_count: i64,
}
