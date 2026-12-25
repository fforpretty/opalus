use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VolumeMatter {
    Front,
    Body,
    Back,
}

impl VolumeMatter {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Front => "front",
            Self::Body => "body",
            Self::Back => "back",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "front" => Some(Self::Front),
            "body" => Some(Self::Body),
            "back" => Some(Self::Back),
            _ => None,
        }
    }

    pub fn sort_rank(self) -> i64 {
        match self {
            Self::Front => 0,
            Self::Body => 1,
            Self::Back => 2,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Volume {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub description: String,
    pub matter: VolumeMatter,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateVolumeInput {
    pub project_id: String,
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateVolumeInput {
    pub id: String,
    pub title: String,
    pub description: String,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum MoveDirection {
    Up,
    Down,
}

#[derive(Debug, Serialize)]
pub struct DeletePreview {
    pub chapter_count: i64,
    pub relationship_count: i64,
}
