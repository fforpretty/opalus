use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Active,
    OnHold,
    Completed,
    Archived,
}

impl ProjectStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::OnHold => "on_hold",
            Self::Completed => "completed",
            Self::Archived => "archived",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "active" => Some(Self::Active),
            "on_hold" => Some(Self::OnHold),
            "completed" => Some(Self::Completed),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }

    pub fn is_editable(&self) -> bool {
        !matches!(self, Self::Archived)
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum WritingFormat {
    #[default]
    Book,
    WebSerial,
}

impl WritingFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Book => "book",
            Self::WebSerial => "web_serial",
        }
    }

    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "book" => Ok(Self::Book),
            "web_serial" => Ok(Self::WebSerial),
            other => Err(format!(
                "Invalid writing_format '{other}'. Expected 'book' or 'web_serial'."
            )),
        }
    }

    pub fn is_book(self) -> bool {
        matches!(self, Self::Book)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: ProjectStatus,
    pub writing_format: WritingFormat,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateProjectInput {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub status: Option<ProjectStatus>,
    /// Defaults to `book` when omitted (Agent tools / legacy callers).
    #[serde(default)]
    pub writing_format: Option<WritingFormat>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProjectInput {
    pub id: String,
    pub name: String,
    pub description: String,
    pub status: ProjectStatus,
}
