import { getSimulationGlobalMemoryMode } from "../preferences/simulationMemoryModeStore";
import type {
  SceneConfig,
  SceneMemory,
  SceneMemoryCandidateView,
  SceneMemoryExtraction,
  SceneMemoryKind,
  SceneMemoryView,
  SimulationCharacterCandidate,
  SimulationStoryLength,
  SimulationCharacterTypeOption,
  SimulationContinueTurnResult,
  SimulationEditResendResult,
  SimulationMemoryMode,
  SimulationMessage,
  SimulationMessageStatus,
  SimulationMode,
  SimulationParticipant,
  SimulationParticipantRole,
  SimulationRegenerateTurnResult,
  SimulationSendTurnResult,
  SimulationSession,
  SimulationSpeaker,
} from "../types/simulation";
import { invokeCommand } from "./tauri";

export function listSimulationSessions(
  projectId: string,
  includeArchived = false,
): Promise<SimulationSession[]> {
  return invokeCommand<SimulationSession[]>("list_simulation_sessions", {
    projectId,
    includeArchived,
  });
}

export function getSimulationSession(id: string): Promise<SimulationSession> {
  return invokeCommand<SimulationSession>("get_simulation_session", { id });
}

export function createSimulationSession(input: {
  projectId: string;
  mode: SimulationMode;
  title: string;
  sceneBrief?: string | null;
  sessionInstructions?: string | null;
  sceneConfig?: SceneConfig | null;
  memoryMode?: SimulationMemoryMode | null;
  storyLength?: SimulationStoryLength | null;
  participantEntryIds?: string[] | null;
  providerModel?: string | null;
}): Promise<SimulationSession> {
  return invokeCommand<SimulationSession>("create_simulation_session", {
    input: {
      projectId: input.projectId,
      mode: input.mode,
      title: input.title,
      sceneBrief: input.sceneBrief ?? null,
      sessionInstructions: input.sessionInstructions ?? null,
      sceneConfig: input.sceneConfig ?? null,
      memoryMode: input.memoryMode ?? null,
      storyLength: input.storyLength ?? null,
      participantEntryIds: input.participantEntryIds ?? null,
      providerModel: input.providerModel ?? null,
    },
  });
}

export function updateSimulationSession(input: {
  id: string;
  title: string;
  sceneBrief?: string | null;
  sessionInstructions?: string | null;
  sceneConfig?: SceneConfig | null;
  memoryMode?: SimulationMemoryMode | null;
  storyLength?: SimulationStoryLength | null;
  providerModel?: string | null;
}): Promise<SimulationSession> {
  return invokeCommand<SimulationSession>("update_simulation_session", {
    input: {
      id: input.id,
      title: input.title,
      sceneBrief: input.sceneBrief ?? null,
      sessionInstructions: input.sessionInstructions ?? null,
      sceneConfig: input.sceneConfig ?? null,
      memoryMode: input.memoryMode ?? null,
      storyLength: input.storyLength ?? null,
      providerModel: input.providerModel ?? null,
    },
  });
}

export function archiveSimulationSession(
  id: string,
): Promise<SimulationSession> {
  return invokeCommand<SimulationSession>("archive_simulation_session", {
    id,
  });
}

export function unarchiveSimulationSession(
  id: string,
): Promise<SimulationSession> {
  return invokeCommand<SimulationSession>("unarchive_simulation_session", {
    id,
  });
}

export function deleteSimulationSession(id: string): Promise<void> {
  return invokeCommand<void>("delete_simulation_session", { id });
}

export function listSimulationCharacterTypes(
  projectId: string,
): Promise<SimulationCharacterTypeOption[]> {
  return invokeCommand<SimulationCharacterTypeOption[]>(
    "list_simulation_character_types",
    { projectId },
  );
}

export function listSimulationCharacterCandidates(input: {
  projectId?: string | null;
  library?: boolean;
  typeId?: string | null;
  typeName?: string | null;
  query?: string | null;
}): Promise<SimulationCharacterCandidate[]> {
  return invokeCommand<SimulationCharacterCandidate[]>(
    "list_simulation_character_candidates",
    {
      input: {
        projectId: input.projectId ?? null,
        library: input.library ?? false,
        typeId: input.typeId ?? null,
        typeName: input.typeName ?? null,
        query: input.query ?? null,
      },
    },
  );
}

export function listSimulationParticipants(
  sessionId: string,
): Promise<SimulationParticipant[]> {
  return invokeCommand<SimulationParticipant[]>(
    "list_simulation_participants",
    { sessionId },
  );
}

/** Snapshot is built on the Rust side from the live knowledge entry. */
export function createSimulationParticipant(input: {
  sessionId: string;
  knowledgeEntryId: string;
  displayName?: string | null;
  role?: SimulationParticipantRole | null;
  sortOrder?: number | null;
}): Promise<SimulationParticipant> {
  return invokeCommand<SimulationParticipant>("create_simulation_participant", {
    input: {
      sessionId: input.sessionId,
      knowledgeEntryId: input.knowledgeEntryId,
      displayName: input.displayName ?? null,
      role: input.role ?? null,
      sortOrder: input.sortOrder ?? null,
    },
  });
}

/** Create or replace Roleplay player identity (manual fields and/or Knowledge import). */
export function upsertSimulationUserAvatar(input: {
  sessionId: string;
  knowledgeEntryId?: string | null;
  displayName?: string | null;
  summary?: string | null;
  content?: string | null;
  customFields?: string | null;
}): Promise<SimulationParticipant> {
  return invokeCommand<SimulationParticipant>("upsert_simulation_user_avatar", {
    input: {
      sessionId: input.sessionId,
      knowledgeEntryId: input.knowledgeEntryId ?? null,
      displayName: input.displayName ?? null,
      summary: input.summary ?? null,
      content: input.content ?? null,
      customFields: input.customFields ?? null,
    },
  });
}

/** Edit session-local player identity fields (does not write Knowledge). */
export function updateSimulationParticipant(input: {
  id: string;
  displayName: string;
  summary?: string | null;
  content?: string | null;
  customFields?: string | null;
}): Promise<SimulationParticipant> {
  return invokeCommand<SimulationParticipant>("update_simulation_participant", {
    input: {
      id: input.id,
      displayName: input.displayName,
      summary: input.summary ?? null,
      content: input.content ?? null,
      customFields: input.customFields ?? null,
    },
  });
}

export function refreshSimulationParticipant(
  id: string,
): Promise<SimulationParticipant> {
  return invokeCommand<SimulationParticipant>(
    "refresh_simulation_participant",
    { id },
  );
}

export function deleteSimulationParticipant(id: string): Promise<void> {
  return invokeCommand<void>("delete_simulation_participant", { id });
}

export function listSimulationMessages(
  sessionId: string,
): Promise<SimulationMessage[]> {
  return invokeCommand<SimulationMessage[]>("list_simulation_messages", {
    sessionId,
  });
}

export function createSimulationMessage(input: {
  sessionId: string;
  speaker: SimulationSpeaker;
  content: string;
  participantId?: string | null;
  parentMessageId?: string | null;
  status?: SimulationMessageStatus | null;
}): Promise<SimulationMessage> {
  return invokeCommand<SimulationMessage>("create_simulation_message", {
    input: {
      sessionId: input.sessionId,
      speaker: input.speaker,
      content: input.content,
      participantId: input.participantId ?? null,
      parentMessageId: input.parentMessageId ?? null,
      status: input.status ?? null,
    },
  });
}

export function updateSimulationMessage(input: {
  id: string;
  content: string;
  status: SimulationMessageStatus;
}): Promise<SimulationMessage> {
  return invokeCommand<SimulationMessage>("update_simulation_message", {
    input: {
      id: input.id,
      content: input.content,
      status: input.status,
    },
  });
}

export function deleteSimulationMessage(id: string): Promise<void> {
  return invokeCommand<void>("delete_simulation_message", { id });
}

export function listSceneMemories(input: {
  sessionId: string;
  includeInactiveTimeline?: boolean;
}): Promise<SceneMemoryView[]> {
  return invokeCommand<SceneMemoryView[]>("list_scene_memories", {
    input: {
      sessionId: input.sessionId,
      includeInactiveTimeline: input.includeInactiveTimeline ?? false,
    },
  });
}

export function createSceneMemory(input: {
  sessionId: string;
  kind: SceneMemoryKind;
  content: string;
  subject?: string | null;
  sourceAssistantMessageId: string;
}): Promise<SceneMemory> {
  return invokeCommand<SceneMemory>("create_scene_memory", {
    input: {
      sessionId: input.sessionId,
      kind: input.kind,
      content: input.content,
      subject: input.subject ?? null,
      sourceAssistantMessageId: input.sourceAssistantMessageId,
    },
  });
}

export function updateSceneMemory(input: {
  id: string;
  kind: SceneMemoryKind;
  content: string;
  subject?: string | null;
}): Promise<SceneMemory> {
  return invokeCommand<SceneMemory>("update_scene_memory", {
    input: {
      id: input.id,
      kind: input.kind,
      content: input.content,
      subject: input.subject ?? null,
    },
  });
}

export function deleteSceneMemory(id: string): Promise<void> {
  return invokeCommand<void>("delete_scene_memory", { id });
}

export function listSceneMemoryCandidates(input: {
  sessionId: string;
  includeInactiveTimeline?: boolean;
}): Promise<SceneMemoryCandidateView[]> {
  return invokeCommand<SceneMemoryCandidateView[]>(
    "list_scene_memory_candidates",
    {
      input: {
        sessionId: input.sessionId,
        includeInactiveTimeline: input.includeInactiveTimeline ?? false,
      },
    },
  );
}

export function confirmSceneMemoryCandidate(input: {
  id: string;
  kind?: SceneMemoryKind | null;
  content?: string | null;
  subject?: string | null;
}): Promise<SceneMemory> {
  return invokeCommand<SceneMemory>("confirm_scene_memory_candidate", {
    input: {
      id: input.id,
      kind: input.kind ?? null,
      content: input.content ?? null,
      subject: input.subject ?? null,
    },
  });
}

export function dismissSceneMemoryCandidate(id: string): Promise<void> {
  return invokeCommand<void>("dismiss_scene_memory_candidate", { id });
}

export function listSceneMemoryExtractions(
  sessionId: string,
): Promise<SceneMemoryExtraction[]> {
  return invokeCommand<SceneMemoryExtraction[]>(
    "list_scene_memory_extractions",
    { sessionId },
  );
}

export function retrySceneMemoryExtraction(input: {
  sessionId: string;
  sourceAssistantMessageId: string;
}): Promise<SceneMemoryExtraction> {
  return invokeCommand<SceneMemoryExtraction>(
    "retry_scene_memory_extraction",
    {
      input: {
        sessionId: input.sessionId,
        sourceAssistantMessageId: input.sourceAssistantMessageId,
        globalMemoryMode: getSimulationGlobalMemoryMode(),
      },
    },
  );
}

/** One Simulation turn. Snapshot/history/prompt are assembled on the Rust side. */
export function simulationSendTurn(input: {
  sessionId: string;
  userText: string;
  turnInstructions?: string | null;
  model?: string | null;
}): Promise<SimulationSendTurnResult> {
  return invokeCommand<SimulationSendTurnResult>("simulation_send_turn", {
    input: {
      sessionId: input.sessionId,
      userText: input.userText,
      turnInstructions: input.turnInstructions ?? null,
      model: input.model ?? null,
      globalMemoryMode: getSimulationGlobalMemoryMode(),
    },
  });
}

/** Soft cancel: discards the in-flight result after HTTP returns (no mid-request abort). */
export function simulationCancelTurn(sessionId: string): Promise<boolean> {
  return invokeCommand<boolean>("simulation_cancel_turn", { sessionId });
}

/** Regenerate the latest complete assistant reply as a new version. */
export function simulationRegenerateTurn(input: {
  sessionId: string;
  assistantMessageId: string;
  model?: string | null;
}): Promise<SimulationRegenerateTurnResult> {
  return invokeCommand<SimulationRegenerateTurnResult>(
    "simulation_regenerate_turn",
    {
      input: {
        sessionId: input.sessionId,
        assistantMessageId: input.assistantMessageId,
        model: input.model ?? null,
        globalMemoryMode: getSimulationGlobalMemoryMode(),
      },
    },
  );
}

/** Continue from the active assistant version as a new full readable version. */
export function simulationContinueTurn(input: {
  sessionId: string;
  assistantMessageId: string;
  model?: string | null;
}): Promise<SimulationContinueTurnResult> {
  return invokeCommand<SimulationContinueTurnResult>(
    "simulation_continue_turn",
    {
      input: {
        sessionId: input.sessionId,
        assistantMessageId: input.assistantMessageId,
        model: input.model ?? null,
        globalMemoryMode: getSimulationGlobalMemoryMode(),
      },
    },
  );
}

/** Edit latest author input + turn instructions and regenerate a new assistant version. */
export function simulationEditResendTurn(input: {
  sessionId: string;
  assistantMessageId: string;
  userText: string;
  turnInstructions?: string | null;
  model?: string | null;
}): Promise<SimulationEditResendResult> {
  return invokeCommand<SimulationEditResendResult>(
    "simulation_edit_resend_turn",
    {
      input: {
        sessionId: input.sessionId,
        assistantMessageId: input.assistantMessageId,
        userText: input.userText,
        turnInstructions: input.turnInstructions ?? null,
        model: input.model ?? null,
        globalMemoryMode: getSimulationGlobalMemoryMode(),
      },
    },
  );
}

/** Activate one complete assistant version within its response group. */
export function simulationSetActiveVersion(
  messageId: string,
): Promise<SimulationMessage> {
  return invokeCommand<SimulationMessage>("simulation_set_active_version", {
    messageId,
  });
}
