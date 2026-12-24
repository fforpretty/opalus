export type SimulationMode =
  | "roleplay"
  | "character_rp"
  | "multi_rp"
  | "scene"
  | "interactive";

export type SimulationSessionStatus = "active" | "archived";

export type SimulationParticipantRole = "npc" | "user_avatar" | "narrator";

export type SimulationSpeaker = "user" | "assistant" | "director" | "system";

export type SimulationMessageStatus =
  | "pending"
  | "complete"
  | "cancelled"
  | "error";

/** Session override for Session Memory injection (Roleplay + Scene). */
export type SimulationMemoryMode = "inherit" | "auto" | "hybrid" | "off";

/**
 * Scene story scale: context/memory strategy + hard generated-char caps.
 * Roleplay ignores this at runtime. `unlimited` uses Long strategy with no hard stop.
 */
export type SimulationStoryLength = "short" | "medium" | "long" | "unlimited";

/** Global Scene Memory default (local preference). Never inherit/off. */
export type SimulationGlobalMemoryMode = "auto" | "hybrid";

export type SceneMemoryKind = "event" | "fact" | "object" | "decision";

export type SceneMemoryOrigin =
  | "user_created"
  | "user_edited"
  | "ai_auto"
  | "ai_confirmed"
  | "user_confirmed";

export type SceneMemoryExtractionStatus =
  | "pending"
  | "running"
  | "completed"
  | "failed";

export type SceneMemoryCandidateStatus =
  | "pending"
  | "confirmed"
  | "dismissed";

export type SimulationEffectiveMemoryMode = "auto" | "hybrid" | "off";

export type SceneMemoryExtraction = {
  id: string;
  session_id: string;
  source_assistant_message_id: string;
  source_response_group_id: string;
  status: SceneMemoryExtractionStatus;
  effective_mode: SimulationEffectiveMemoryMode;
  error_code: string | null;
  created_count: number;
  created_at: string;
  updated_at: string;
};

/**
 * Flattened from Rust `SceneMemoryCandidateView`
 * (`candidate` + timeline fields).
 */
export type SceneMemoryCandidateView = {
  id: string;
  session_id: string;
  extraction_id: string | null;
  kind: SceneMemoryKind;
  draft_content: string;
  subject: string | null;
  source_assistant_message_id: string;
  source_response_group_id: string;
  source_user_message_id: string | null;
  status: SceneMemoryCandidateStatus;
  created_at: string;
  updated_at: string;
  on_active_timeline: boolean;
  source_version_index: number | null;
};

export type SceneConfig = {
  location: string;
  time: string;
  atmosphere: string;
  background: string;
  objective: string;
  conflict: string;
  constraints: string;
};

export type SimulationSession = {
  id: string;
  project_id: string;
  mode: SimulationMode;
  title: string;
  status: SimulationSessionStatus;
  scene_brief: string;
  session_instructions: string;
  scene_config: SceneConfig;
  /** Scene Memory mode override. Roleplay ignores this field. */
  memory_mode: SimulationMemoryMode;
  /** Expected story scale. Roleplay stores medium and ignores at runtime. */
  story_length: SimulationStoryLength;
  provider_model: string | null;
  created_at: string;
  updated_at: string;
};

/** Confirmed Scene Memory row (soft-deleted rows keep tombstones). */
export type SceneMemory = {
  id: string;
  session_id: string;
  kind: SceneMemoryKind;
  content: string;
  subject: string | null;
  source_assistant_message_id: string;
  source_response_group_id: string;
  source_user_message_id: string | null;
  origin: SceneMemoryOrigin;
  user_deleted: boolean;
  created_at: string;
  updated_at: string;
};

/**
 * List view with dynamically computed timeline flag.
 * Flattened from Rust `SceneMemoryView` (`memory` + timeline fields).
 */
export type SceneMemoryView = SceneMemory & {
  on_active_timeline: boolean;
  source_version_index: number | null;
};

export type ParticipantSnapshot = {
  knowledge_entry_id: string;
  name: string;
  summary: string;
  content: string;
  custom_fields: string;
  type_id: string;
  type_name: string;
  /** Source project id at snapshot time; may be missing on older snapshots. */
  project_id?: string;
  /** Source project name at snapshot time; may be missing on older snapshots. */
  project_name?: string;
  updated_at: string;
};

export type SimulationParticipant = {
  id: string;
  session_id: string;
  knowledge_entry_id: string | null;
  display_name: string;
  snapshot_json: string;
  snapshot_entry_updated_at: string | null;
  role: SimulationParticipantRole;
  sort_order: number;
  created_at: string;
};

export type SimulationMessage = {
  id: string;
  session_id: string;
  parent_message_id: string | null;
  seq: number;
  speaker: SimulationSpeaker;
  participant_id: string | null;
  content: string;
  status: SimulationMessageStatus;
  /** Shared by regenerate siblings of one assistant reply turn. */
  response_group_id: string;
  /** 1-based version number within the response group. */
  version_index: number;
  /** Active version used for history / subsequent turns. */
  is_active_version: boolean;
  created_at: string;
  updated_at: string;
};

export type SimulationCharacterTypeOption = {
  id: string;
  name: string;
  description: string;
  /** True when display name is exactly "Character" (recommendation only). */
  is_preferred: boolean;
};

export type SimulationCharacterCandidate = {
  entry_id: string;
  project_id: string;
  project_name: string;
  name: string;
  summary: string;
  type_id: string;
  type_name: string;
  updated_at: string;
};

export type SimulationCardInjection =
  | "full"
  | "truncated_detail"
  | "identity_only"
  | "omitted";

export type SimulationCardUsage = {
  participant_id: string;
  display_name: string;
  original_chars: number;
  injected_chars: number;
  truncated: boolean;
  omitted: boolean;
  identity_only: boolean;
  identity_incomplete: boolean;
  injection: SimulationCardInjection;
};

export type SimulationCardsUsage = {
  budget: number;
  per_card_budget: number;
  injected_chars: number;
  participants: SimulationCardUsage[];
};

export type SimulationHistoryUsage = {
  budget: number;
  single_message_budget: number;
  candidate_count: number;
  injected_count: number;
  dropped_count: number;
  injected_chars: number;
  any_message_truncated: boolean;
  trimmed_by_total_budget: boolean;
};

export type SimulationMemoryUsage = {
  budget: number;
  memory_chars: number;
  memory_count: number;
  memory_truncated: boolean;
};

/** Per-turn prompt accounting from the Rust context builder (not persisted). */
export type SimulationContextUsage = {
  any_truncated_or_omitted: boolean;
  system_chars: number;
  session_instructions_chars: number;
  turn_instructions_chars: number;
  scene_brief_chars: number;
  scene_brief_budget: number;
  scene_brief_truncated: boolean;
  scene_config_chars: number;
  scene_config_budget: number;
  scene_config_truncated: boolean;
  user_text_chars: number;
  user_text_budget: number;
  cards: SimulationCardsUsage;
  history: SimulationHistoryUsage;
  /** Present on newer turns; optional for older in-session cache / Roleplay. */
  memory?: SimulationMemoryUsage;
};

export type SimulationSendTurnResult = {
  user_message: SimulationMessage;
  assistant_message: SimulationMessage;
  director_message: SimulationMessage | null;
  model: string;
  history_trimmed: boolean;
  context_usage: SimulationContextUsage;
};

export type SimulationRegenerateTurnResult = {
  assistant_message: SimulationMessage;
  previous_active_message_id: string;
  model: string;
  history_trimmed: boolean;
  context_usage: SimulationContextUsage;
  version_index: number;
  version_count: number;
};

export type SimulationContinueTurnResult = SimulationRegenerateTurnResult;

export type SimulationEditResendResult = {
  user_message: SimulationMessage;
  director_message: SimulationMessage | null;
  assistant_message: SimulationMessage;
  previous_active_message_id: string;
  model: string;
  history_trimmed: boolean;
  context_usage: SimulationContextUsage;
  version_index: number;
  version_count: number;
};
