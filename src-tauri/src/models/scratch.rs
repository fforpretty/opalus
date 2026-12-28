use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScratchNote {
    pub id: String,
    pub title: String,
    pub body: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateScratchNoteInput {
    pub title: Option<String>,
    pub body: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateScratchNoteInput {
    pub id: String,
    pub title: String,
    pub body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoryBrief {
    pub id: String,
    pub title: String,
    /// Desire-driven protagonist: what they want, why now.
    pub core_desire: String,
    /// Forcing event that breaks routine with no return.
    pub core_event: String,
    /// Midpoint reversal: qualitative change in understanding or situation.
    pub core_midpoint: String,
    /// Ending with cost: what they gain and lose/change.
    pub core_ending: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CreateStoryBriefInput {
    pub title: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateStoryBriefInput {
    pub id: String,
    pub title: String,
    pub core_desire: String,
    pub core_event: String,
    pub core_midpoint: String,
    pub core_ending: String,
}
