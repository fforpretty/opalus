use serde::{Deserialize, Serialize};

/// Story Simulation mode. Playable: `roleplay` (+ legacy RP) and `scene`.
/// `interactive` remains schema-reserved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationMode {
    Roleplay,
    CharacterRp,
    MultiRp,
    Scene,
    Interactive,
}

impl SimulationMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Roleplay => "roleplay",
            Self::CharacterRp => "character_rp",
            Self::MultiRp => "multi_rp",
            Self::Scene => "scene",
            Self::Interactive => "interactive",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "roleplay" => Some(Self::Roleplay),
            "character_rp" => Some(Self::CharacterRp),
            "multi_rp" => Some(Self::MultiRp),
            "scene" => Some(Self::Scene),
            "interactive" => Some(Self::Interactive),
            _ => None,
        }
    }

    /// Unified Roleplay family (new + legacy cast modes).
    pub fn is_roleplay_family(self) -> bool {
        matches!(self, Self::Roleplay | Self::CharacterRp | Self::MultiRp)
    }

    /// Modes that can run turns in Phase 2.0.
    pub fn is_playable(self) -> bool {
        self.is_roleplay_family() || matches!(self, Self::Scene)
    }
}

/// Scene Simulation V1 configuration (JSON on `simulation_sessions.scene_config_json`).
/// Missing keys deserialize as empty; Roleplay sessions keep the default empty config.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(default)]
pub struct SceneConfig {
    pub location: String,
    pub time: String,
    pub atmosphere: String,
    pub background: String,
    pub objective: String,
    pub conflict: String,
    pub constraints: String,
}

impl SceneConfig {
    pub fn is_empty(&self) -> bool {
        self.location.trim().is_empty()
            && self.time.trim().is_empty()
            && self.atmosphere.trim().is_empty()
            && self.background.trim().is_empty()
            && self.objective.trim().is_empty()
            && self.conflict.trim().is_empty()
            && self.constraints.trim().is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationSessionStatus {
    Active,
    Archived,
}

impl SimulationSessionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Archived => "archived",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "active" => Some(Self::Active),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationParticipantRole {
    Npc,
    UserAvatar,
    Narrator,
}

impl SimulationParticipantRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Npc => "npc",
            Self::UserAvatar => "user_avatar",
            Self::Narrator => "narrator",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "npc" => Some(Self::Npc),
            "user_avatar" => Some(Self::UserAvatar),
            "narrator" => Some(Self::Narrator),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationSpeaker {
    User,
    Assistant,
    Director,
    System,
}

impl SimulationSpeaker {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::Director => "director",
            Self::System => "system",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "user" => Some(Self::User),
            "assistant" => Some(Self::Assistant),
            "director" => Some(Self::Director),
            "system" => Some(Self::System),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationMessageStatus {
    Pending,
    Complete,
    Cancelled,
    Error,
}

impl SimulationMessageStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Complete => "complete",
            Self::Cancelled => "cancelled",
            Self::Error => "error",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "pending" => Some(Self::Pending),
            "complete" => Some(Self::Complete),
            "cancelled" => Some(Self::Cancelled),
            "error" => Some(Self::Error),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SimulationSession {
    pub id: String,
    pub project_id: String,
    pub mode: SimulationMode,
    pub title: String,
    pub status: SimulationSessionStatus,
    pub scene_brief: String,
    /// Author director notes for the whole session (not scene material).
    pub session_instructions: String,
    /// Scene Simulation settings. Empty for Roleplay / legacy sessions.
    pub scene_config: SceneConfig,
    pub provider_model: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Frozen character card stored in `simulation_participants.snapshot_json`.
/// Built from KnowledgeEntry (+ type name) at join time — not a live KB view.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ParticipantSnapshot {
    pub knowledge_entry_id: String,
    pub name: String,
    pub summary: String,
    pub content: String,
    pub custom_fields: String,
    pub type_id: String,
    pub type_name: String,
    /// Source project id at snapshot time (empty on pre-1.6 snapshots).
    #[serde(default)]
    pub project_id: String,
    /// Source project display name at snapshot time (empty on pre-1.6 snapshots).
    #[serde(default)]
    pub project_name: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SimulationParticipant {
    pub id: String,
    pub session_id: String,
    pub knowledge_entry_id: Option<String>,
    pub display_name: String,
    pub snapshot_json: String,
    pub snapshot_entry_updated_at: Option<String>,
    pub role: SimulationParticipantRole,
    pub sort_order: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SimulationMessage {
    pub id: String,
    pub session_id: String,
    pub parent_message_id: Option<String>,
    pub seq: i64,
    pub speaker: SimulationSpeaker,
    pub participant_id: Option<String>,
    pub content: String,
    pub status: SimulationMessageStatus,
    /// Stable id shared by regenerate siblings of one assistant reply turn.
    pub response_group_id: String,
    /// 1-based version number within [`Self::response_group_id`].
    pub version_index: i64,
    /// Whether this row is the active version for history / subsequent turns.
    pub is_active_version: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSimulationSessionInput {
    pub project_id: String,
    pub mode: SimulationMode,
    pub title: String,
    #[serde(default)]
    pub scene_brief: Option<String>,
    #[serde(default)]
    pub session_instructions: Option<String>,
    #[serde(default)]
    pub scene_config: Option<SceneConfig>,
    /// Knowledge entry ids to snapshot as participants at create time.
    /// Required (non-empty) for `scene` mode.
    #[serde(default)]
    pub participant_entry_ids: Option<Vec<String>>,
    #[serde(default)]
    pub provider_model: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSimulationSessionInput {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub scene_brief: Option<String>,
    #[serde(default)]
    pub session_instructions: Option<String>,
    /// When set, replaces the whole SceneConfig (affects subsequent turns only).
    #[serde(default)]
    pub scene_config: Option<SceneConfig>,
    #[serde(default)]
    pub provider_model: Option<String>,
}

/// Create a participant by selecting a live knowledge entry.
/// Snapshot is always built on the Rust side — callers must not supply snapshot_json.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSimulationParticipantInput {
    pub session_id: String,
    pub knowledge_entry_id: String,
    /// Optional display override; defaults to the entry name at snapshot time.
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub role: Option<SimulationParticipantRole>,
    #[serde(default)]
    pub sort_order: Option<i64>,
}

/// Knowledge types available for the character picker (project-scoped).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SimulationCharacterTypeOption {
    pub id: String,
    pub name: String,
    pub description: String,
    /// True when the type display name is exactly `"Character"` (recommendation only).
    pub is_preferred: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListSimulationCharacterCandidatesInput {
    /// Session / focus project. Required when `library` is false.
    /// When `library` is true, optional filter (empty = all projects).
    #[serde(default)]
    pub project_id: Option<String>,
    /// When true, search the Library catalog across projects (ADR-036).
    #[serde(default)]
    pub library: bool,
    /// When omitted in project scope, defaults to preferred `"Character"` type if present.
    #[serde(default)]
    pub type_id: Option<String>,
    /// Library scope: filter by type display name (defaults to `"Character"`).
    #[serde(default)]
    pub type_name: Option<String>,
    /// Case-insensitive substring match on entry name. Empty = no name filter.
    #[serde(default)]
    pub query: Option<String>,
}

/// Lightweight row for the character picker.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SimulationCharacterCandidate {
    pub entry_id: String,
    pub project_id: String,
    pub project_name: String,
    pub name: String,
    pub summary: String,
    pub type_id: String,
    pub type_name: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSimulationMessageInput {
    pub session_id: String,
    pub speaker: SimulationSpeaker,
    pub content: String,
    #[serde(default)]
    pub participant_id: Option<String>,
    #[serde(default)]
    pub parent_message_id: Option<String>,
    #[serde(default)]
    pub status: Option<SimulationMessageStatus>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSimulationMessageInput {
    pub id: String,
    pub content: String,
    pub status: SimulationMessageStatus,
}
