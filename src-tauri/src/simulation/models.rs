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

    /// Modes that support confirmed session memory (inject + extract).
    /// Interactive remains excluded.
    pub fn supports_memory(self) -> bool {
        self.is_playable()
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

/// Scene story scale: context/memory strategy + hard generated-char caps (Scene only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationStoryLength {
    Short,
    Medium,
    Long,
    /// No hard stop; uses Long context/memory strategy.
    Unlimited,
}

impl SimulationStoryLength {
    pub const DEFAULT: Self = Self::Medium;

    /// Soft warning when used/cap reaches this ratio (Scene capped tiers only).
    /// Kept in sync with frontend `STORY_LENGTH_SOFT_WARN_RATIO`.
    #[allow(dead_code)] // enforced in UI; documented contract for clients
    pub const SOFT_WARN_RATIO: f64 = 0.85;

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Short => "short",
            Self::Medium => "medium",
            Self::Long => "long",
            Self::Unlimited => "unlimited",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "short" => Some(Self::Short),
            "medium" => Some(Self::Medium),
            "long" => Some(Self::Long),
            "unlimited" => Some(Self::Unlimited),
            _ => None,
        }
    }

    /// Hard cap on active complete assistant Unicode scalars. `None` = unlimited.
    /// Counts generated scene text only (not user/director intervention).
    pub fn generated_char_cap(self) -> Option<usize> {
        match self {
            Self::Short => Some(8_000),
            Self::Medium => Some(25_000),
            Self::Long => Some(60_000),
            Self::Unlimited => None,
        }
    }

    /// Context/memory budget + extraction strategy tier (Unlimited → Long).
    pub fn strategy_tier(self) -> Self {
        match self {
            Self::Unlimited => Self::Long,
            other => other,
        }
    }
}

/// Session-level memory mode override (Roleplay + Scene).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationMemoryMode {
    Inherit,
    Auto,
    Hybrid,
    Off,
}

impl SimulationMemoryMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Inherit => "inherit",
            Self::Auto => "auto",
            Self::Hybrid => "hybrid",
            Self::Off => "off",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "inherit" => Some(Self::Inherit),
            "auto" => Some(Self::Auto),
            "hybrid" => Some(Self::Hybrid),
            "off" => Some(Self::Off),
            _ => None,
        }
    }
}

/// Global Scene Memory default (localStorage). Never `inherit` or `off`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationGlobalMemoryMode {
    Auto,
    Hybrid,
}

impl SimulationGlobalMemoryMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Hybrid => "hybrid",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "auto" => Some(Self::Auto),
            "hybrid" => Some(Self::Hybrid),
            _ => None,
        }
    }

    pub const DEFAULT: Self = Self::Hybrid;
}

/// Resolved mode used for injection (and future extract gating).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationEffectiveMemoryMode {
    Auto,
    Hybrid,
    Off,
}

impl SimulationEffectiveMemoryMode {
    pub fn allows_injection(self) -> bool {
        !matches!(self, Self::Off)
    }

    pub fn allows_extraction(self) -> bool {
        matches!(self, Self::Auto | Self::Hybrid)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Hybrid => "hybrid",
            Self::Off => "off",
        }
    }

    /// Parse modes persisted on extraction runs (`auto` | `hybrid` only).
    pub fn parse_extract_mode(raw: &str) -> Option<Self> {
        match raw {
            "auto" => Some(Self::Auto),
            "hybrid" => Some(Self::Hybrid),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneMemoryKind {
    Event,
    Fact,
    Object,
    Decision,
}

impl SceneMemoryKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Event => "event",
            Self::Fact => "fact",
            Self::Object => "object",
            Self::Decision => "decision",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "event" => Some(Self::Event),
            "fact" => Some(Self::Fact),
            "object" => Some(Self::Object),
            "decision" => Some(Self::Decision),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneMemoryOrigin {
    UserCreated,
    UserEdited,
    /// Auto mode: AI extracted and saved without review.
    AiAuto,
    /// Hybrid: user confirmed candidate without editing content.
    AiConfirmed,
    /// Hybrid: user edited candidate then confirmed.
    UserConfirmed,
}

impl SceneMemoryOrigin {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::UserCreated => "user_created",
            Self::UserEdited => "user_edited",
            Self::AiAuto => "ai_auto",
            Self::AiConfirmed => "ai_confirmed",
            Self::UserConfirmed => "user_confirmed",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "user_created" => Some(Self::UserCreated),
            "user_edited" => Some(Self::UserEdited),
            "ai_auto" => Some(Self::AiAuto),
            "ai_confirmed" => Some(Self::AiConfirmed),
            "user_confirmed" => Some(Self::UserConfirmed),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneMemoryExtractionStatus {
    Pending,
    Running,
    Completed,
    Failed,
}

impl SceneMemoryExtractionStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Running => "running",
            Self::Completed => "completed",
            Self::Failed => "failed",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "pending" => Some(Self::Pending),
            "running" => Some(Self::Running),
            "completed" => Some(Self::Completed),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SceneMemoryCandidateStatus {
    Pending,
    Confirmed,
    Dismissed,
}

impl SceneMemoryCandidateStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Confirmed => "confirmed",
            Self::Dismissed => "dismissed",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "pending" => Some(Self::Pending),
            "confirmed" => Some(Self::Confirmed),
            "dismissed" => Some(Self::Dismissed),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SceneMemoryExtraction {
    pub id: String,
    pub session_id: String,
    pub source_assistant_message_id: String,
    pub source_response_group_id: String,
    pub status: SceneMemoryExtractionStatus,
    pub effective_mode: SimulationEffectiveMemoryMode,
    pub error_code: Option<String>,
    pub created_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SceneMemoryCandidate {
    pub id: String,
    pub session_id: String,
    pub extraction_id: Option<String>,
    pub kind: SceneMemoryKind,
    pub draft_content: String,
    pub subject: Option<String>,
    pub source_assistant_message_id: String,
    pub source_response_group_id: String,
    pub source_user_message_id: Option<String>,
    pub status: SceneMemoryCandidateStatus,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SceneMemoryCandidateView {
    #[serde(flatten)]
    pub candidate: SceneMemoryCandidate,
    pub on_active_timeline: bool,
    pub source_version_index: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListSceneMemoryCandidatesInput {
    pub session_id: String,
    #[serde(default)]
    pub include_inactive_timeline: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmSceneMemoryCandidateInput {
    pub id: String,
    /// When set, confirms with edited content/kind/subject.
    #[serde(default)]
    pub kind: Option<SceneMemoryKind>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default)]
    pub subject: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetrySceneMemoryExtractionInput {
    pub session_id: String,
    pub source_assistant_message_id: String,
    #[serde(default)]
    pub global_memory_mode: Option<SimulationGlobalMemoryMode>,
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
    /// Session memory mode override (Roleplay + Scene).
    pub memory_mode: SimulationMemoryMode,
    /// Expected story scale. Scene only at runtime; Roleplay stores default.
    pub story_length: SimulationStoryLength,
    pub provider_model: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Confirmed Scene Memory row (soft-deleted rows keep tombstones).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SceneMemory {
    pub id: String,
    pub session_id: String,
    pub kind: SceneMemoryKind,
    pub content: String,
    pub subject: Option<String>,
    pub source_assistant_message_id: String,
    pub source_response_group_id: String,
    pub source_user_message_id: Option<String>,
    pub origin: SceneMemoryOrigin,
    pub user_deleted: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// List view with dynamically computed timeline flag (not persisted).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SceneMemoryView {
    #[serde(flatten)]
    pub memory: SceneMemory,
    /// True when the source assistant message is complete + active on the timeline.
    pub on_active_timeline: bool,
    pub source_version_index: Option<i64>,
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
    /// Roleplay + Scene. Defaults to `inherit`.
    #[serde(default)]
    pub memory_mode: Option<SimulationMemoryMode>,
    /// Scene-only. Defaults to `medium`. Roleplay always stores `medium`.
    #[serde(default)]
    pub story_length: Option<SimulationStoryLength>,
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
    /// Roleplay + Scene memory mode override.
    #[serde(default)]
    pub memory_mode: Option<SimulationMemoryMode>,
    /// Scene-only story length. When set on Scene sessions, updates the field.
    #[serde(default)]
    pub story_length: Option<SimulationStoryLength>,
    #[serde(default)]
    pub provider_model: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateSceneMemoryInput {
    pub session_id: String,
    pub kind: SceneMemoryKind,
    pub content: String,
    #[serde(default)]
    pub subject: Option<String>,
    /// Must be a complete, active assistant message in this session.
    pub source_assistant_message_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSceneMemoryInput {
    pub id: String,
    pub kind: SceneMemoryKind,
    pub content: String,
    #[serde(default)]
    pub subject: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListSceneMemoriesInput {
    pub session_id: String,
    /// When true, include memories whose source is not on the active timeline.
    #[serde(default)]
    pub include_inactive_timeline: bool,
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

/// Upsert Roleplay player identity (`user_avatar`).
/// Provide `knowledge_entry_id` to import a Knowledge snapshot, or freeform fields.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpsertSimulationUserAvatarInput {
    pub session_id: String,
    /// When set, snapshot is built from the live knowledge entry.
    #[serde(default)]
    pub knowledge_entry_id: Option<String>,
    /// Required when `knowledge_entry_id` is absent; optional override when importing.
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    /// JSON object for session-local custom fields (manual create/replace only).
    #[serde(default)]
    pub custom_fields: Option<String>,
}

/// Edit a participant's session-local identity fields (does not write back to Knowledge).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSimulationParticipantInput {
    pub id: String,
    pub display_name: String,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    /// When set, replaces snapshot `custom_fields` (must be a JSON object).
    #[serde(default)]
    pub custom_fields: Option<String>,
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
