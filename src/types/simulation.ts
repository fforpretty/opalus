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
  provider_model: string | null;
  created_at: string;
  updated_at: string;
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
