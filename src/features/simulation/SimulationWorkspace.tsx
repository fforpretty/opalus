import { useCallback, useEffect, useId, useMemo, useRef, useState } from "react";
import { ArchiveListToggle } from "../../components/ArchiveListToggle";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { EmptyState } from "../../components/EmptyState";
import { Icon } from "../../components/Icon";
import { WorkspaceToolbar } from "../../components/WorkspaceToolbar";
import { useT } from "../../i18n";
import {
  DEFAULT_WORKSPACE_PANE_DEFAULTS,
  SIMULATION_SESSIONS_OPEN_KEY,
  SIMULATION_SETTINGS_OPEN_KEY,
  SIMULATION_SPLIT_WIDTHS_KEY,
  SIMULATION_THREAD_OPEN_KEY,
  readWorkspaceFlag,
  subscribeWorkspaceLayoutChanged,
  writeWorkspaceFlag,
} from "../../preferences/workspaceLayoutStore";
import {
  shouldReloadOpenProjectSurface,
  subscribeAgentDataChanged,
} from "../agent/agentDataChanged";
import {
  archiveSimulationSession,
  confirmSceneMemoryCandidate,
  createSceneMemory,
  createSimulationParticipant,
  createSimulationSession,
  deleteSceneMemory,
  deleteSimulationParticipant,
  deleteSimulationSession,
  dismissSceneMemoryCandidate,
  getSimulationSession,
  listSceneMemories,
  listSceneMemoryCandidates,
  listSceneMemoryExtractions,
  listSimulationMessages,
  listSimulationParticipants,
  listSimulationSessions,
  refreshSimulationParticipant,
  retrySceneMemoryExtraction,
  simulationCancelTurn,
  simulationContinueTurn,
  simulationEditResendTurn,
  simulationRegenerateTurn,
  simulationSetActiveVersion,
  simulationSendTurn,
  unarchiveSimulationSession,
  updateSceneMemory,
  updateSimulationParticipant,
  updateSimulationSession,
  upsertSimulationUserAvatar,
} from "../../services/simulation";
import { formatProjectStatus, type Project } from "../../types/project";
import { WritingSplitLayout } from "../writing/WritingSplitLayout";
import type {
  SceneConfig,
  SceneMemoryCandidateView,
  SceneMemoryExtraction,
  SceneMemoryKind,
  SceneMemoryView,
  SimulationContextUsage,
  SimulationMemoryMode,
  SimulationMessage,
  SimulationParticipant,
  SimulationSession,
  SimulationStoryLength,
} from "../../types/simulation";
import {
  canAddSimulationParticipant,
  canSendSimulationTurn,
  emptySceneConfig,
  isRoleplaySimulationMode,
  npcParticipants,
  sessionSupportsMemory,
  simulationModeLabelKey,
  userAvatarParticipant,
} from "./castConstraints";
import {
  countGeneratedStoryChars,
  isSimulationStoryLength,
  STORY_LENGTHS,
  storyLengthProgress,
} from "./storyLength";
import { CharacterPickerDialog } from "./CharacterPickerDialog";
import { ContextUsagePanel } from "./ContextUsagePanel";
import { CreateSessionDialog } from "./CreateSessionDialog";
import {
  ManualIdentityDialog,
  PlayerIdentityPanel,
} from "./PlayerIdentityPanel";
import { SceneMemoryPanel } from "./SceneMemoryPanel";
import { SimulationRailSection } from "./SimulationRailSection";
import {
  readSimulationRailSections,
  writeSimulationRailSections,
  type SimulationRailSectionId,
  type SimulationRailSectionOpen,
} from "./simulationRailSections";
import { simulationErrorMessageKey } from "./mapSimulationError";
import {
  applyAssistantTimelineActivation,
  assistantVersionGroup,
  canRegenerateLatestAssistant,
  collapseMessagesForTimeline,
  completeAssistantVersions,
  latestAssistantResponseGroupId,
  latestTurnEditDraft,
} from "./responseVersions";
import {
  participantKnowledgeTarget,
  participantSourceProject,
  participantSummaryLine,
} from "./snapshotDisplay";

type SimulationWorkspaceProps = {
  project: Project;
  onBack: () => void;
  /** Agent navigation: select this session after list load. */
  focusSessionId?: string | null;
  focusSessionGeneration?: number;
  onFocusSessionConsumed?: () => void;
  /** Open a linked Knowledge entry (may be cross-project). */
  onOpenKnowledgeEntry?: (projectId: string, entryId: string) => void;
};

type ConfirmState =
  | { kind: "closed" }
  | { kind: "delete-session"; session: SimulationSession }
  | { kind: "delete-memory"; memoryId: string };


function latestCompleteActiveAssistant(
  messages: SimulationMessage[],
): SimulationMessage | null {
  let latest: SimulationMessage | null = null;
  for (const message of messages) {
    if (
      message.speaker !== "assistant" ||
      message.status !== "complete" ||
      !message.is_active_version
    ) {
      continue;
    }
    if (!latest || message.seq > latest.seq) {
      latest = message;
    }
  }
  return latest;
}

function latestExtractionForSource(
  extractions: SceneMemoryExtraction[],
  sourceAssistantMessageId: string | null,
): SceneMemoryExtraction | null {
  if (!sourceAssistantMessageId) {
    return null;
  }
  let latest: SceneMemoryExtraction | null = null;
  for (const row of extractions) {
    if (row.source_assistant_message_id !== sourceAssistantMessageId) {
      continue;
    }
    if (!latest || row.updated_at > latest.updated_at) {
      latest = row;
    }
  }
  return latest;
}

function formatUpdatedAt(value: string): string {
  try {
    return new Date(value).toLocaleString();
  } catch {
    return value;
  }
}

function speakerLabel(
  message: SimulationMessage,
  participants: SimulationParticipant[],
  labels: {
    you: string;
    director: string;
    assistant: string;
    system: string;
  },
): string {
  if (message.speaker === "user") {
    return labels.you;
  }
  if (message.speaker === "director") {
    return labels.director;
  }
  if (message.speaker === "system") {
    return labels.system;
  }
  if (message.participant_id) {
    const match = participants.find((item) => item.id === message.participant_id);
    if (match) {
      return match.display_name;
    }
  }
  return labels.assistant;
}

export function SimulationWorkspace({
  project,
  onBack,
  focusSessionId = null,
  focusSessionGeneration = 0,
  onFocusSessionConsumed,
  onOpenKnowledgeEntry,
}: SimulationWorkspaceProps) {
  const t = useT();
  const renameTitleId = useId();
  const [layoutEpoch, setLayoutEpoch] = useState(0);
  const [sessionsOpen, setSessionsOpen] = useState(() =>
    readWorkspaceFlag(
      SIMULATION_SESSIONS_OPEN_KEY,
      DEFAULT_WORKSPACE_PANE_DEFAULTS.simulationSessionsOpen,
    ),
  );
  const [threadOpen, setThreadOpen] = useState(() =>
    readWorkspaceFlag(
      SIMULATION_THREAD_OPEN_KEY,
      DEFAULT_WORKSPACE_PANE_DEFAULTS.simulationThreadOpen,
    ),
  );
  const [settingsOpen, setSettingsOpen] = useState(() =>
    readWorkspaceFlag(
      SIMULATION_SETTINGS_OPEN_KEY,
      DEFAULT_WORKSPACE_PANE_DEFAULTS.simulationSettingsOpen,
    ),
  );
  const [railSections, setRailSections] = useState<SimulationRailSectionOpen>(
    () => readSimulationRailSections(),
  );
  const [sessions, setSessions] = useState<SimulationSession[]>([]);
  const [activeSessionId, setActiveSessionId] = useState<string | null>(null);
  const [participants, setParticipants] = useState<SimulationParticipant[]>([]);
  const [messages, setMessages] = useState<SimulationMessage[]>([]);
  const [draft, setDraft] = useState("");
  const [sessionInstructionsDraft, setSessionInstructionsDraft] = useState("");
  const [sessionInstructionsBusy, setSessionInstructionsBusy] = useState(false);
  const [sessionInstructionsError, setSessionInstructionsError] = useState<
    string | null
  >(null);
  const [sceneConfigDraft, setSceneConfigDraft] = useState<SceneConfig>(
    emptySceneConfig,
  );
  const [sceneConfigBusy, setSceneConfigBusy] = useState(false);
  const [sceneConfigError, setSceneConfigError] = useState<string | null>(null);
  const [memoryModeDraft, setMemoryModeDraft] =
    useState<SimulationMemoryMode>("inherit");
  const [memoryModeBusy, setMemoryModeBusy] = useState(false);
  const [memoryModeError, setMemoryModeError] = useState<string | null>(null);
  const [storyLengthDraft, setStoryLengthDraft] =
    useState<SimulationStoryLength>("medium");
  const [storyLengthBusy, setStoryLengthBusy] = useState(false);
  const [storyLengthError, setStoryLengthError] = useState<string | null>(null);
  const [sceneMemories, setSceneMemories] = useState<SceneMemoryView[]>([]);
  const [memoryCandidates, setMemoryCandidates] = useState<
    SceneMemoryCandidateView[]
  >([]);
  const [memoryExtractions, setMemoryExtractions] = useState<
    SceneMemoryExtraction[]
  >([]);
  const [includeInactiveTimeline, setIncludeInactiveTimeline] = useState(false);
  const [memoriesBusy, setMemoriesBusy] = useState(false);
  const [memoriesError, setMemoriesError] = useState<string | null>(null);
  const [candidatesBusy, setCandidatesBusy] = useState(false);
  const [createMemoryKind, setCreateMemoryKind] =
    useState<SceneMemoryKind>("fact");
  const [createMemoryContent, setCreateMemoryContent] = useState("");
  const [createMemorySubject, setCreateMemorySubject] = useState("");
  const [createMemoryBusy, setCreateMemoryBusy] = useState(false);
  const [editingMemoryId, setEditingMemoryId] = useState<string | null>(null);
  const [editMemoryKind, setEditMemoryKind] = useState<SceneMemoryKind>("fact");
  const [editMemoryContent, setEditMemoryContent] = useState("");
  const [editMemorySubject, setEditMemorySubject] = useState("");
  const [editMemoryBusy, setEditMemoryBusy] = useState(false);
  const [editingCandidateId, setEditingCandidateId] = useState<string | null>(
    null,
  );
  const [editCandidateKind, setEditCandidateKind] =
    useState<SceneMemoryKind>("fact");
  const [editCandidateContent, setEditCandidateContent] = useState("");
  const [editCandidateSubject, setEditCandidateSubject] = useState("");
  const [candidateActionBusy, setCandidateActionBusy] = useState(false);
  const [extractRetryBusy, setExtractRetryBusy] = useState(false);
  const [expectingExtraction, setExpectingExtraction] = useState(false);
  /** Ephemeral: ContextUsage keyed by assistant message id (session-local only). */
  const [contextUsageByAssistantId, setContextUsageByAssistantId] = useState<
    Record<string, SimulationContextUsage>
  >({});
  const [listError, setListError] = useState<string | null>(null);
  const [workspaceError, setWorkspaceError] = useState<string | null>(null);
  const [loadingSessions, setLoadingSessions] = useState(true);
  const [loadingThread, setLoadingThread] = useState(false);
  const [sending, setSending] = useState(false);
  const [regenerating, setRegenerating] = useState(false);
  const [continuing, setContinuing] = useState(false);
  const [editResending, setEditResending] = useState(false);
  const [editResendOpen, setEditResendOpen] = useState(false);
  const [editTargetId, setEditTargetId] = useState<string | null>(null);
  const [editUserText, setEditUserText] = useState("");
  const [createOpen, setCreateOpen] = useState(false);
  const [createBusy, setCreateBusy] = useState(false);
  const [createError, setCreateError] = useState<string | null>(null);
  const [pickerOpen, setPickerOpen] = useState(false);
  const [avatarPickerOpen, setAvatarPickerOpen] = useState(false);
  const [manualIdentityOpen, setManualIdentityOpen] = useState(false);
  const [playerIdentityBusy, setPlayerIdentityBusy] = useState(false);
  const [pickerBusy, setPickerBusy] = useState(false);
  const [renameId, setRenameId] = useState<string | null>(null);
  const [renameValue, setRenameValue] = useState("");
  const [renameBusy, setRenameBusy] = useState(false);
  const [confirm, setConfirm] = useState<ConfirmState>({ kind: "closed" });
  const [confirmBusy, setConfirmBusy] = useState(false);
  const [listScope, setListScope] = useState<"active" | "archived">("active");
  const [archiveBusyId, setArchiveBusyId] = useState<string | null>(null);

  const projectIdRef = useRef(project.id);
  projectIdRef.current = project.id;
  const activeSessionIdRef = useRef<string | null>(null);
  activeSessionIdRef.current = activeSessionId;
  const loadGenerationRef = useRef(0);
  const messagesEndRef = useRef<HTMLDivElement | null>(null);
  const syncedInstructionsSessionIdRef = useRef<string | null>(null);
  const expectExtractionUntilRef = useRef(0);

  const activeSession =
    sessions.find((item) => item.id === activeSessionId) ?? null;
  const sessionArchived = activeSession?.status === "archived";
  const sessionWritable = activeSession != null && !sessionArchived;
  const hasPending = messages.some(
    (item) => item.speaker === "assistant" && item.status === "pending",
  );
  const timelineMessages = useMemo(
    () => collapseMessagesForTimeline(messages),
    [messages],
  );
  const latestResponseGroupId = useMemo(
    () => latestAssistantResponseGroupId(messages),
    [messages],
  );
  const turnBusy =
    sending || regenerating || continuing || editResending || hasPending;
  const regenerateTarget = useMemo(
    () =>
      canRegenerateLatestAssistant(
        messages,
        sessionArchived,
        turnBusy || editResendOpen,
      ),
    [messages, sessionArchived, turnBusy, editResendOpen],
  );
  const editTarget = useMemo(() => {
    if (!editResendOpen || !editTargetId) {
      return null;
    }
    return messages.find((item) => item.id === editTargetId) ?? null;
  }, [editResendOpen, editTargetId, messages]);
  const npcCast = useMemo(
    () => npcParticipants(participants),
    [participants],
  );
  const playerAvatar = useMemo(
    () => userAvatarParticipant(participants),
    [participants],
  );
  const excludeEntryIds = useMemo(() => {
    const ids = new Set<string>();
    for (const participant of participants) {
      if (participant.knowledge_entry_id) {
        ids.add(participant.knowledge_entry_id);
      }
    }
    return ids;
  }, [participants]);
  const memorySourceAssistant = useMemo(
    () => latestCompleteActiveAssistant(messages),
    [messages],
  );
  const latestSourceExtraction = useMemo(
    () =>
      latestExtractionForSource(
        memoryExtractions,
        memorySourceAssistant?.id ?? null,
      ),
    [memoryExtractions, memorySourceAssistant?.id],
  );
  const extractionInFlight =
    latestSourceExtraction?.status === "pending" ||
    latestSourceExtraction?.status === "running";
  const activeAssistantVersionKey = useMemo(
    () =>
      messages
        .filter(
          (item) =>
            item.speaker === "assistant" &&
            item.status === "complete" &&
            item.is_active_version,
        )
        .map((item) => item.id)
        .sort()
        .join("|"),
    [messages],
  );

  useEffect(() => {
    return subscribeWorkspaceLayoutChanged(() => {
      setLayoutEpoch((value) => value + 1);
      setRailSections(readSimulationRailSections());
      setSessionsOpen(
        readWorkspaceFlag(
          SIMULATION_SESSIONS_OPEN_KEY,
          DEFAULT_WORKSPACE_PANE_DEFAULTS.simulationSessionsOpen,
        ),
      );
      setThreadOpen(
        readWorkspaceFlag(
          SIMULATION_THREAD_OPEN_KEY,
          DEFAULT_WORKSPACE_PANE_DEFAULTS.simulationThreadOpen,
        ),
      );
      setSettingsOpen(
        readWorkspaceFlag(
          SIMULATION_SETTINGS_OPEN_KEY,
          DEFAULT_WORKSPACE_PANE_DEFAULTS.simulationSettingsOpen,
        ),
      );
    });
  }, []);

  function openPaneCount(
    next: Partial<{
      sessions: boolean;
      thread: boolean;
      settings: boolean;
    }> = {},
  ): number {
    const sessions = next.sessions ?? sessionsOpen;
    const thread = next.thread ?? threadOpen;
    const settings = next.settings ?? settingsOpen;
    return (sessions ? 1 : 0) + (thread ? 1 : 0) + (settings ? 1 : 0);
  }

  function toggleSessions(): void {
    const next = !sessionsOpen;
    if (!next && openPaneCount({ sessions: false }) === 0) {
      return;
    }
    setSessionsOpen(next);
    writeWorkspaceFlag(SIMULATION_SESSIONS_OPEN_KEY, next);
  }

  function toggleThread(): void {
    const next = !threadOpen;
    if (!next && openPaneCount({ thread: false }) === 0) {
      return;
    }
    setThreadOpen(next);
    writeWorkspaceFlag(SIMULATION_THREAD_OPEN_KEY, next);
  }

  function toggleSettings(): void {
    const next = !settingsOpen;
    if (!next && openPaneCount({ settings: false }) === 0) {
      return;
    }
    setSettingsOpen(next);
    writeWorkspaceFlag(SIMULATION_SETTINGS_OPEN_KEY, next);
  }

  function toggleRailSection(id: SimulationRailSectionId) {
    setRailSections((prev) => {
      const next = { ...prev, [id]: !prev[id] };
      writeSimulationRailSections(next);
      return next;
    });
  }

  useEffect(() => {
    if (
      !activeAssistantVersionKey ||
      !activeSession ||
      !sessionSupportsMemory(activeSession.mode)
    ) {
      setExpectingExtraction(false);
      return;
    }
    if ((activeSession.memory_mode ?? "inherit") === "off") {
      setExpectingExtraction(false);
      return;
    }
    // Cover the race before the background job inserts a Running row.
    expectExtractionUntilRef.current = Date.now() + 12_000;
    setExpectingExtraction(true);
    const handle = window.setTimeout(() => {
      setExpectingExtraction(false);
    }, 12_000);
    return () => {
      window.clearTimeout(handle);
    };
  }, [activeAssistantVersionKey, activeSession?.mode, activeSession?.memory_mode]);

  useEffect(() => {
    if (
      latestSourceExtraction &&
      (latestSourceExtraction.status === "completed" ||
        latestSourceExtraction.status === "failed" ||
        latestSourceExtraction.status === "running" ||
        latestSourceExtraction.status === "pending")
    ) {
      if (
        latestSourceExtraction.status === "completed" ||
        latestSourceExtraction.status === "failed"
      ) {
        setExpectingExtraction(false);
      }
    }
  }, [latestSourceExtraction]);

  const canAddCast =
    activeSession != null &&
    !sessionArchived &&
    canAddSimulationParticipant(activeSession.mode, npcCast.length);
  const showPlayerIdentity =
    activeSession != null && isRoleplaySimulationMode(activeSession.mode);

  const refreshSessions = useCallback(async () => {
    const projectId = project.id;
    setLoadingSessions(true);
    setListError(null);
    try {
      const listedRaw = await listSimulationSessions(
        projectId,
        listScope === "archived",
      );
      if (projectIdRef.current !== projectId) {
        return;
      }
      const listed =
        listScope === "archived"
          ? listedRaw.filter((item) => item.status === "archived")
          : listedRaw.filter((item) => item.status !== "archived");
      if (projectIdRef.current !== projectId) {
        return;
      }
      setSessions(listed);
      setActiveSessionId((current) => {
        if (current && listed.some((item) => item.id === current)) {
          return current;
        }
        // Scope switch: pick the first session in this list (do not mix scopes in the rail).
        return listed[0]?.id ?? null;
      });
    } catch (error) {
      if (projectIdRef.current !== projectId) {
        return;
      }
      setListError(t(simulationErrorMessageKey(error)));
    } finally {
      if (projectIdRef.current === projectId) {
        setLoadingSessions(false);
      }
    }
  }, [project.id, listScope, t]);

  const loadThread = useCallback(
    async (sessionId: string) => {
      const generation = ++loadGenerationRef.current;
      setLoadingThread(true);
      setWorkspaceError(null);
      try {
        const [nextParticipants, nextMessages] = await Promise.all([
          listSimulationParticipants(sessionId),
          listSimulationMessages(sessionId),
        ]);
        if (
          generation !== loadGenerationRef.current ||
          activeSessionIdRef.current !== sessionId ||
          projectIdRef.current !== project.id
        ) {
          return;
        }
        setParticipants(nextParticipants);
        setMessages(nextMessages);
      } catch (error) {
        if (
          generation !== loadGenerationRef.current ||
          activeSessionIdRef.current !== sessionId ||
          projectIdRef.current !== project.id
        ) {
          return;
        }
        setWorkspaceError(t(simulationErrorMessageKey(error)));
      } finally {
        if (generation === loadGenerationRef.current) {
          setLoadingThread(false);
        }
      }
    },
    [project.id, t],
  );

  // Project switch: clear local state so old sessions/messages never linger.
  useEffect(() => {
    loadGenerationRef.current += 1;
    syncedInstructionsSessionIdRef.current = null;
    setSessions([]);
    setActiveSessionId(null);
    setParticipants([]);
    setMessages([]);
    setDraft("");
    setSessionInstructionsDraft("");
    setSessionInstructionsError(null);
    setSceneConfigDraft(emptySceneConfig());
    setSceneConfigError(null);
    setMemoryModeDraft("inherit");
    setMemoryModeError(null);
    setSceneMemories([]);
    setIncludeInactiveTimeline(false);
    setMemoriesError(null);
    setCreateMemoryKind("fact");
    setCreateMemoryContent("");
    setCreateMemorySubject("");
    setEditingMemoryId(null);
    setContextUsageByAssistantId({});
    setListError(null);
    setWorkspaceError(null);
    setCreateOpen(false);
    setPickerOpen(false);
    setAvatarPickerOpen(false);
    setManualIdentityOpen(false);
    setPlayerIdentityBusy(false);
    setRenameId(null);
    setConfirm({ kind: "closed" });
    setListScope("active");
    setArchiveBusyId(null);
  }, [project.id]);

  useEffect(() => {
    void refreshSessions();
  }, [refreshSessions]);

  // Agent open_simulation_session: select the target session (switch list scope if needed).
  useEffect(() => {
    if (!focusSessionId || focusSessionGeneration <= 0) {
      return;
    }
    let cancelled = false;
    void (async () => {
      try {
        const session = await getSimulationSession(focusSessionId);
        if (cancelled || projectIdRef.current !== project.id) {
          return;
        }
        if (session.project_id !== project.id) {
          onFocusSessionConsumed?.();
          return;
        }
        const nextScope =
          session.status === "archived" ? "archived" : "active";
        if (listScope !== nextScope) {
          setListScope(nextScope);
          return;
        }
        setActiveSessionId(focusSessionId);
        onFocusSessionConsumed?.();
      } catch {
        if (!cancelled) {
          onFocusSessionConsumed?.();
        }
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [
    focusSessionId,
    focusSessionGeneration,
    listScope,
    project.id,
    onFocusSessionConsumed,
  ]);

  // After scope switch for focus, select once the session appears in the list.
  useEffect(() => {
    if (!focusSessionId || focusSessionGeneration <= 0) {
      return;
    }
    if (sessions.some((item) => item.id === focusSessionId)) {
      setActiveSessionId(focusSessionId);
      onFocusSessionConsumed?.();
    }
  }, [
    sessions,
    focusSessionId,
    focusSessionGeneration,
    onFocusSessionConsumed,
  ]);

  // Agent WRITE/DANGER to Simulation: refresh open workspace for this project.
  useEffect(() => {
    return subscribeAgentDataChanged((detail) => {
      if (!shouldReloadOpenProjectSurface(detail, project.id)) {
        return;
      }
      void refreshSessions();
      const sessionId = activeSessionIdRef.current;
      if (sessionId) {
        void loadThread(sessionId);
      }
    });
  }, [project.id, refreshSessions, loadThread]);

  useEffect(() => {
    setEditResendOpen(false);
    setEditTargetId(null);
    setEditUserText("");
    if (!activeSessionId) {
      setParticipants([]);
      setMessages([]);
      setContextUsageByAssistantId({});
      return;
    }
    setContextUsageByAssistantId({});
    void loadThread(activeSessionId);
  }, [activeSessionId, loadThread]);

  useEffect(() => {
    if (!activeSessionId) {
      syncedInstructionsSessionIdRef.current = null;
      setSessionInstructionsDraft("");
      setSessionInstructionsError(null);
      setSceneConfigDraft(emptySceneConfig());
      setSceneConfigError(null);
      return;
    }
    if (syncedInstructionsSessionIdRef.current === activeSessionId) {
      return;
    }
    const listed = sessions.find((item) => item.id === activeSessionId);
    if (!listed) {
      return;
    }
    setSessionInstructionsDraft(listed.session_instructions);
    setSessionInstructionsError(null);
    setSceneConfigDraft(listed.scene_config ?? emptySceneConfig());
    setSceneConfigError(null);
    setMemoryModeDraft(listed.memory_mode ?? "inherit");
    setMemoryModeError(null);
    setStoryLengthDraft(listed.story_length ?? "medium");
    setStoryLengthError(null);
    setIncludeInactiveTimeline(false);
    setEditingMemoryId(null);
    setEditingCandidateId(null);
    setCreateMemoryContent("");
    setCreateMemorySubject("");
    setCreateMemoryKind("fact");
    setMemoryCandidates([]);
    setMemoryExtractions([]);
    syncedInstructionsSessionIdRef.current = activeSessionId;
  }, [activeSessionId, sessions]);

  useEffect(() => {
    if (
      !activeSessionId ||
      !activeSession ||
      !sessionSupportsMemory(activeSession.mode)
    ) {
      setSceneMemories([]);
      setMemoryCandidates([]);
      setMemoryExtractions([]);
      setMemoriesError(null);
      return;
    }
    const sessionId = activeSessionId;
    let cancelled = false;
    setMemoriesBusy(true);
    setCandidatesBusy(true);
    setMemoriesError(null);
    void (async () => {
      try {
        const [listed, candidates, extractions] = await Promise.all([
          listSceneMemories({
            sessionId,
            includeInactiveTimeline,
          }),
          listSceneMemoryCandidates({
            sessionId,
            includeInactiveTimeline,
          }),
          listSceneMemoryExtractions(sessionId),
        ]);
        if (
          cancelled ||
          activeSessionIdRef.current !== sessionId ||
          projectIdRef.current !== project.id
        ) {
          return;
        }
        setSceneMemories(listed);
        setMemoryCandidates(candidates);
        setMemoryExtractions(extractions);
      } catch {
        if (
          cancelled ||
          activeSessionIdRef.current !== sessionId ||
          projectIdRef.current !== project.id
        ) {
          return;
        }
        setMemoriesError(t("simulation.memory.loadError"));
      } finally {
        if (!cancelled && activeSessionIdRef.current === sessionId) {
          setMemoriesBusy(false);
          setCandidatesBusy(false);
        }
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [
    activeSessionId,
    activeSession?.mode,
    includeInactiveTimeline,
    activeAssistantVersionKey,
    project.id,
    t,
  ]);

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ block: "end" });
  }, [messages, sending]);

  // Poll extraction status while a source job may still be in flight.
  useEffect(() => {
    if (
      !activeSessionId ||
      !activeSession ||
      !sessionSupportsMemory(activeSession.mode)
    ) {
      return;
    }
    if ((activeSession.memory_mode ?? "inherit") === "off") {
      return;
    }
    const awaitingRow =
      expectingExtraction &&
      !!memorySourceAssistant &&
      !latestSourceExtraction;
    if (!extractionInFlight && !awaitingRow) {
      return;
    }
    const sessionId = activeSessionId;
    const projectId = project.id;
    const handle = window.setInterval(() => {
      if (
        activeSessionIdRef.current !== sessionId ||
        projectIdRef.current !== projectId
      ) {
        return;
      }
      void reloadSceneMemories(sessionId);
    }, 1500);
    return () => {
      window.clearInterval(handle);
    };
  }, [
    activeSessionId,
    activeSession?.mode,
    activeSession?.memory_mode,
    extractionInFlight,
    expectingExtraction,
    memorySourceAssistant,
    latestSourceExtraction,
    project.id,
    includeInactiveTimeline,
  ]);

  // Poll only while this session has a pending assistant message.
  useEffect(() => {
    if (!activeSessionId || !hasPending || sending) {
      return;
    }
    const sessionId = activeSessionId;
    const projectId = project.id;
    const handle = window.setInterval(() => {
      if (
        activeSessionIdRef.current !== sessionId ||
        projectIdRef.current !== projectId
      ) {
        return;
      }
      void (async () => {
        try {
          const nextMessages = await listSimulationMessages(sessionId);
          if (
            activeSessionIdRef.current !== sessionId ||
            projectIdRef.current !== projectId
          ) {
            return;
          }
          setMessages(nextMessages);
        } catch {
          // Keep last known messages; avoid wiping on transient poll errors.
        }
      })();
    }, 1500);
    return () => window.clearInterval(handle);
  }, [activeSessionId, hasPending, sending, project.id]);

  async function handleCreateSession(input: {
    title: string;
    mode: "roleplay" | "scene";
    sceneBrief: string;
    sessionInstructions: string;
    sceneConfig: SceneConfig;
    storyLength: SimulationStoryLength;
    participantEntryIds: string[];
  }) {
    setCreateBusy(true);
    setCreateError(null);
    try {
      const created = await createSimulationSession({
        projectId: project.id,
        mode: input.mode,
        title: input.title,
        sceneBrief: input.mode === "roleplay" ? input.sceneBrief || null : null,
        sessionInstructions: input.sessionInstructions || null,
        sceneConfig: input.mode === "scene" ? input.sceneConfig : null,
        storyLength: input.mode === "scene" ? input.storyLength : null,
        participantEntryIds:
          input.mode === "scene" ? input.participantEntryIds : null,
      });
      if (projectIdRef.current !== project.id) {
        return;
      }
      setSessions((prev) => [created, ...prev]);
      setActiveSessionId(created.id);
      setCreateOpen(false);
    } catch (error) {
      setCreateError(t(simulationErrorMessageKey(error)));
    } finally {
      setCreateBusy(false);
    }
  }

  async function handleArchiveToggle(session: SimulationSession) {
    if (archiveBusyId) {
      return;
    }
    setArchiveBusyId(session.id);
    setWorkspaceError(null);
    try {
      const updated =
        session.status === "archived"
          ? await unarchiveSimulationSession(session.id)
          : await archiveSimulationSession(session.id);
      if (projectIdRef.current !== project.id) {
        return;
      }
      const belongsInScope =
        listScope === "archived"
          ? updated.status === "archived"
          : updated.status !== "archived";
      if (belongsInScope) {
        setSessions((prev) =>
          prev
            .map((item) => (item.id === updated.id ? updated : item))
            .sort((a, b) => b.updated_at.localeCompare(a.updated_at)),
        );
      } else {
        // Follow the session into the matching exclusive list (never mix scopes).
        setActiveSessionId(updated.id);
        setListScope(updated.status === "archived" ? "archived" : "active");
      }
    } catch (error) {
      if (projectIdRef.current === project.id) {
        setWorkspaceError(t(simulationErrorMessageKey(error)));
      }
    } finally {
      setArchiveBusyId(null);
    }
  }

  async function handleRenameSubmit() {
    if (!renameId || !renameValue.trim() || renameBusy) {
      return;
    }
    const target = sessions.find((item) => item.id === renameId);
    if (!target || target.status === "archived") {
      setRenameId(null);
      return;
    }
    setRenameBusy(true);
    try {
      const updated = await updateSimulationSession({
        id: target.id,
        title: renameValue.trim(),
        sceneBrief: target.scene_brief,
        sessionInstructions: target.session_instructions,
        sceneConfig: target.scene_config,
        providerModel: target.provider_model,
      });
      if (projectIdRef.current !== project.id) {
        return;
      }
      setSessions((prev) =>
        prev.map((item) => (item.id === updated.id ? updated : item)),
      );
      setRenameId(null);
    } catch (error) {
      setWorkspaceError(t(simulationErrorMessageKey(error)));
    } finally {
      setRenameBusy(false);
    }
  }

  async function handleDeleteSession(session: SimulationSession) {
    setConfirmBusy(true);
    try {
      await deleteSimulationSession(session.id);
      if (projectIdRef.current !== project.id) {
        return;
      }
      setSessions((prev) => {
        const next = prev.filter((item) => item.id !== session.id);
        if (activeSessionIdRef.current === session.id) {
          setActiveSessionId(next[0]?.id ?? null);
          if (!next[0]) {
            setParticipants([]);
            setMessages([]);
          }
        }
        return next;
      });
      setConfirm({ kind: "closed" });
    } catch (error) {
      setWorkspaceError(t(simulationErrorMessageKey(error)));
    } finally {
      setConfirmBusy(false);
    }
  }

  async function reloadParticipants(sessionId: string) {
    if (activeSessionIdRef.current !== sessionId) {
      return;
    }
    const next = await listSimulationParticipants(sessionId);
    if (activeSessionIdRef.current === sessionId) {
      setParticipants(next);
    }
  }

  async function handleAddParticipant(entryId: string) {
    if (!activeSessionId || !activeSession || !canAddCast || !sessionWritable) {
      return;
    }
    const sessionId = activeSessionId;
    setPickerBusy(true);
    try {
      await createSimulationParticipant({
        sessionId,
        knowledgeEntryId: entryId,
      });
      await reloadParticipants(sessionId);
      setPickerOpen(false);
      setWorkspaceError(null);
    } catch (error) {
      setWorkspaceError(t(simulationErrorMessageKey(error)));
    } finally {
      setPickerBusy(false);
    }
  }

  async function handleRemoveParticipant(id: string) {
    if (!activeSessionId || !sessionWritable) {
      return;
    }
    const sessionId = activeSessionId;
    try {
      await deleteSimulationParticipant(id);
      if (activeSessionIdRef.current === sessionId) {
        setParticipants((prev) => prev.filter((item) => item.id !== id));
      }
    } catch (error) {
      setWorkspaceError(t(simulationErrorMessageKey(error)));
    }
  }

  async function handleRefreshParticipant(id: string) {
    if (!activeSessionId || !sessionWritable) {
      return;
    }
    const sessionId = activeSessionId;
    try {
      const refreshed = await refreshSimulationParticipant(id);
      if (activeSessionIdRef.current === sessionId) {
        setParticipants((prev) =>
          prev.map((item) => (item.id === refreshed.id ? refreshed : item)),
        );
        setWorkspaceError(null);
      }
    } catch {
      setWorkspaceError(t("simulation.cast.refreshFailed"));
    }
  }

  async function handleUpsertAvatarFromKnowledge(entryId: string) {
    if (!activeSessionId || !sessionWritable || !showPlayerIdentity) {
      return;
    }
    const sessionId = activeSessionId;
    setPickerBusy(true);
    setPlayerIdentityBusy(true);
    try {
      await upsertSimulationUserAvatar({
        sessionId,
        knowledgeEntryId: entryId,
      });
      await reloadParticipants(sessionId);
      setAvatarPickerOpen(false);
      setWorkspaceError(null);
    } catch (error) {
      setWorkspaceError(t(simulationErrorMessageKey(error)));
    } finally {
      setPickerBusy(false);
      setPlayerIdentityBusy(false);
    }
  }

  async function handleUpsertAvatarManual(draft: {
    displayName: string;
    summary: string;
    content: string;
    customFields: string;
  }) {
    if (!activeSessionId || !sessionWritable || !showPlayerIdentity) {
      return;
    }
    const sessionId = activeSessionId;
    setPlayerIdentityBusy(true);
    try {
      await upsertSimulationUserAvatar({
        sessionId,
        displayName: draft.displayName,
        summary: draft.summary,
        content: draft.content,
        customFields: draft.customFields,
      });
      await reloadParticipants(sessionId);
      setManualIdentityOpen(false);
      setWorkspaceError(null);
    } catch (error) {
      setWorkspaceError(t(simulationErrorMessageKey(error)));
      throw error;
    } finally {
      setPlayerIdentityBusy(false);
    }
  }

  async function handleEditAvatar(draft: {
    displayName: string;
    summary: string;
    content: string;
    customFields: string;
  }) {
    if (!activeSessionId || !playerAvatar || !sessionWritable) {
      return;
    }
    const sessionId = activeSessionId;
    setPlayerIdentityBusy(true);
    try {
      const updated = await updateSimulationParticipant({
        id: playerAvatar.id,
        displayName: draft.displayName,
        summary: draft.summary,
        content: draft.content,
        customFields: draft.customFields,
      });
      if (activeSessionIdRef.current === sessionId) {
        setParticipants((prev) =>
          prev.map((item) => (item.id === updated.id ? updated : item)),
        );
        setWorkspaceError(null);
      }
    } catch (error) {
      setWorkspaceError(t(simulationErrorMessageKey(error)));
      throw error;
    } finally {
      setPlayerIdentityBusy(false);
    }
  }

  async function handleClearAvatar() {
    if (!activeSessionId || !playerAvatar || !sessionWritable) {
      return;
    }
    const sessionId = activeSessionId;
    const avatarId = playerAvatar.id;
    setPlayerIdentityBusy(true);
    try {
      await deleteSimulationParticipant(avatarId);
      if (activeSessionIdRef.current === sessionId) {
        setParticipants((prev) => prev.filter((item) => item.id !== avatarId));
      }
      setWorkspaceError(null);
    } catch (error) {
      setWorkspaceError(t(simulationErrorMessageKey(error)));
    } finally {
      setPlayerIdentityBusy(false);
    }
  }

  async function handleRefreshAvatar() {
    if (!activeSessionId || !playerAvatar || !sessionWritable) {
      return;
    }
    await handleRefreshParticipant(playerAvatar.id);
  }

  async function handleSaveSessionInstructions() {
    if (!activeSession || sessionInstructionsBusy || !sessionWritable) {
      return;
    }
    setSessionInstructionsBusy(true);
    setSessionInstructionsError(null);
    try {
      const updated = await updateSimulationSession({
        id: activeSession.id,
        title: activeSession.title,
        sceneBrief: activeSession.scene_brief,
        sessionInstructions: sessionInstructionsDraft,
        sceneConfig: activeSession.scene_config,
        providerModel: activeSession.provider_model,
      });
      if (projectIdRef.current !== project.id) {
        return;
      }
      setSessions((prev) =>
        prev.map((item) => (item.id === updated.id ? updated : item)),
      );
      setSessionInstructionsDraft(updated.session_instructions);
    } catch (error) {
      setSessionInstructionsError(t(simulationErrorMessageKey(error)));
    } finally {
      setSessionInstructionsBusy(false);
    }
  }

  async function handleSaveSceneConfig() {
    if (!activeSession || sceneConfigBusy || !sessionWritable) {
      return;
    }
    if (activeSession.mode !== "scene") {
      return;
    }
    setSceneConfigBusy(true);
    setSceneConfigError(null);
    try {
      const updated = await updateSimulationSession({
        id: activeSession.id,
        title: activeSession.title,
        sceneBrief: activeSession.scene_brief,
        sessionInstructions: activeSession.session_instructions,
        sceneConfig: {
          location: sceneConfigDraft.location.trim(),
          time: sceneConfigDraft.time.trim(),
          atmosphere: sceneConfigDraft.atmosphere.trim(),
          background: sceneConfigDraft.background.trim(),
          objective: sceneConfigDraft.objective.trim(),
          conflict: sceneConfigDraft.conflict.trim(),
          constraints: sceneConfigDraft.constraints.trim(),
        },
        providerModel: activeSession.provider_model,
      });
      if (projectIdRef.current !== project.id) {
        return;
      }
      setSessions((prev) =>
        prev.map((item) => (item.id === updated.id ? updated : item)),
      );
      setSceneConfigDraft(updated.scene_config);
      setMemoryModeDraft(updated.memory_mode ?? "inherit");
      setStoryLengthDraft(updated.story_length ?? "medium");
    } catch (error) {
      setSceneConfigError(t(simulationErrorMessageKey(error)));
    } finally {
      setSceneConfigBusy(false);
    }
  }

  async function handleSaveMemoryMode() {
    if (!activeSession || memoryModeBusy || !sessionWritable) {
      return;
    }
    if (!sessionSupportsMemory(activeSession.mode)) {
      return;
    }
    setMemoryModeBusy(true);
    setMemoryModeError(null);
    try {
      const updated = await updateSimulationSession({
        id: activeSession.id,
        title: activeSession.title,
        sceneBrief: activeSession.scene_brief,
        sessionInstructions: activeSession.session_instructions,
        sceneConfig: activeSession.scene_config,
        memoryMode: memoryModeDraft,
        providerModel: activeSession.provider_model,
      });
      if (projectIdRef.current !== project.id) {
        return;
      }
      setSessions((prev) =>
        prev.map((item) => (item.id === updated.id ? updated : item)),
      );
      setMemoryModeDraft(updated.memory_mode ?? "inherit");
      setStoryLengthDraft(updated.story_length ?? "medium");
    } catch (error) {
      setMemoryModeError(t(simulationErrorMessageKey(error)));
    } finally {
      setMemoryModeBusy(false);
    }
  }

  async function handleSaveStoryLength() {
    if (!activeSession || storyLengthBusy || !sessionWritable) {
      return;
    }
    if (activeSession.mode !== "scene") {
      return;
    }
    setStoryLengthBusy(true);
    setStoryLengthError(null);
    try {
      const updated = await updateSimulationSession({
        id: activeSession.id,
        title: activeSession.title,
        sceneBrief: activeSession.scene_brief,
        sessionInstructions: activeSession.session_instructions,
        sceneConfig: activeSession.scene_config,
        storyLength: storyLengthDraft,
        providerModel: activeSession.provider_model,
      });
      if (projectIdRef.current !== project.id) {
        return;
      }
      setSessions((prev) =>
        prev.map((item) => (item.id === updated.id ? updated : item)),
      );
      setStoryLengthDraft(updated.story_length ?? "medium");
      setMemoryModeDraft(updated.memory_mode ?? "inherit");
    } catch (error) {
      setStoryLengthError(t(simulationErrorMessageKey(error)));
    } finally {
      setStoryLengthBusy(false);
    }
  }

  async function reloadSceneMemories(sessionId: string) {
    try {
      const [listed, candidates, extractions] = await Promise.all([
        listSceneMemories({
          sessionId,
          includeInactiveTimeline,
        }),
        listSceneMemoryCandidates({
          sessionId,
          includeInactiveTimeline,
        }),
        listSceneMemoryExtractions(sessionId),
      ]);
      if (activeSessionIdRef.current !== sessionId) {
        return;
      }
      setSceneMemories(listed);
      setMemoryCandidates(candidates);
      setMemoryExtractions(extractions);
      setMemoriesError(null);
    } catch {
      if (activeSessionIdRef.current === sessionId) {
        setMemoriesError(t("simulation.memory.loadError"));
      }
    }
  }

  async function handleCreateSceneMemory() {
    if (
      !activeSessionId ||
      !sessionWritable ||
      createMemoryBusy ||
      !memorySourceAssistant
    ) {
      return;
    }
    const content = createMemoryContent.trim();
    if (!content) {
      return;
    }
    const sessionId = activeSessionId;
    setCreateMemoryBusy(true);
    setMemoriesError(null);
    try {
      await createSceneMemory({
        sessionId,
        kind: createMemoryKind,
        content,
        subject: createMemorySubject.trim() || null,
        sourceAssistantMessageId: memorySourceAssistant.id,
      });
      if (activeSessionIdRef.current !== sessionId) {
        return;
      }
      setCreateMemoryContent("");
      setCreateMemorySubject("");
      await reloadSceneMemories(sessionId);
    } catch {
      if (activeSessionIdRef.current === sessionId) {
        setMemoriesError(t("simulation.memory.saveError"));
      }
    } finally {
      setCreateMemoryBusy(false);
    }
  }

  function handleStartEditMemory(memory: SceneMemoryView) {
    if (!sessionWritable || editMemoryBusy) {
      return;
    }
    setEditingMemoryId(memory.id);
    setEditMemoryKind(memory.kind);
    setEditMemoryContent(memory.content);
    setEditMemorySubject(memory.subject ?? "");
    setMemoriesError(null);
  }

  function handleCancelEditMemory() {
    if (editMemoryBusy) {
      return;
    }
    setEditingMemoryId(null);
  }

  async function handleSaveEditMemory() {
    if (!activeSessionId || !editingMemoryId || !sessionWritable || editMemoryBusy) {
      return;
    }
    const content = editMemoryContent.trim();
    if (!content) {
      return;
    }
    const sessionId = activeSessionId;
    const memoryId = editingMemoryId;
    setEditMemoryBusy(true);
    setMemoriesError(null);
    try {
      await updateSceneMemory({
        id: memoryId,
        kind: editMemoryKind,
        content,
        subject: editMemorySubject.trim() || null,
      });
      if (activeSessionIdRef.current !== sessionId) {
        return;
      }
      setEditingMemoryId(null);
      await reloadSceneMemories(sessionId);
    } catch {
      if (activeSessionIdRef.current === sessionId) {
        setMemoriesError(t("simulation.memory.saveError"));
      }
    } finally {
      setEditMemoryBusy(false);
    }
  }

  async function handleDeleteSceneMemory(memoryId: string) {
    if (!activeSessionId || confirmBusy) {
      return;
    }
    const sessionId = activeSessionId;
    setConfirmBusy(true);
    try {
      await deleteSceneMemory(memoryId);
      if (activeSessionIdRef.current !== sessionId) {
        return;
      }
      setConfirm({ kind: "closed" });
      if (editingMemoryId === memoryId) {
        setEditingMemoryId(null);
      }
      await reloadSceneMemories(sessionId);
    } catch {
      if (activeSessionIdRef.current === sessionId) {
        setMemoriesError(t("simulation.memory.saveError"));
        setConfirm({ kind: "closed" });
      }
    } finally {
      setConfirmBusy(false);
    }
  }

  function handleStartEditCandidate(candidate: SceneMemoryCandidateView) {
    if (!sessionWritable || candidateActionBusy) {
      return;
    }
    setEditingCandidateId(candidate.id);
    setEditCandidateKind(candidate.kind);
    setEditCandidateContent(candidate.draft_content);
    setEditCandidateSubject(candidate.subject ?? "");
    setMemoriesError(null);
  }

  function handleCancelEditCandidate() {
    if (candidateActionBusy) {
      return;
    }
    setEditingCandidateId(null);
  }

  async function handleConfirmCandidate(
    candidateId: string,
    edited: boolean,
  ) {
    if (!activeSessionId || !sessionWritable || candidateActionBusy) {
      return;
    }
    const sessionId = activeSessionId;
    setCandidateActionBusy(true);
    setMemoriesError(null);
    try {
      if (edited) {
        const content = editCandidateContent.trim();
        if (!content) {
          return;
        }
        await confirmSceneMemoryCandidate({
          id: candidateId,
          kind: editCandidateKind,
          content,
          subject: editCandidateSubject.trim() || null,
        });
      } else {
        await confirmSceneMemoryCandidate({ id: candidateId });
      }
      if (activeSessionIdRef.current !== sessionId) {
        return;
      }
      setEditingCandidateId(null);
      await reloadSceneMemories(sessionId);
    } catch {
      if (activeSessionIdRef.current === sessionId) {
        setMemoriesError(t("simulation.memory.candidateError"));
      }
    } finally {
      setCandidateActionBusy(false);
    }
  }

  async function handleDismissCandidate(candidateId: string) {
    if (!activeSessionId || !sessionWritable || candidateActionBusy) {
      return;
    }
    const sessionId = activeSessionId;
    setCandidateActionBusy(true);
    setMemoriesError(null);
    try {
      await dismissSceneMemoryCandidate(candidateId);
      if (activeSessionIdRef.current !== sessionId) {
        return;
      }
      if (editingCandidateId === candidateId) {
        setEditingCandidateId(null);
      }
      await reloadSceneMemories(sessionId);
    } catch {
      if (activeSessionIdRef.current === sessionId) {
        setMemoriesError(t("simulation.memory.candidateError"));
      }
    } finally {
      setCandidateActionBusy(false);
    }
  }

  async function handleRetryExtraction() {
    if (
      !activeSessionId ||
      !sessionWritable ||
      !memorySourceAssistant ||
      extractRetryBusy
    ) {
      return;
    }
    const sessionId = activeSessionId;
    setExtractRetryBusy(true);
    setMemoriesError(null);
    try {
      await retrySceneMemoryExtraction({
        sessionId,
        sourceAssistantMessageId: memorySourceAssistant.id,
      });
      if (activeSessionIdRef.current !== sessionId) {
        return;
      }
      await reloadSceneMemories(sessionId);
    } catch {
      if (activeSessionIdRef.current === sessionId) {
        setMemoriesError(t("simulation.memory.extract.loadError"));
      }
    } finally {
      setExtractRetryBusy(false);
    }
  }

  async function handleSend() {
    if (
      !activeSessionId ||
      !activeSession ||
      !sessionWritable ||
      turnBusy ||
      editResendOpen
    ) {
      return;
    }
    const text = draft.trim();
    if (!text) {
      return;
    }
    if (!canSendSimulationTurn(activeSession.mode, npcCast.length)) {
      setWorkspaceError(t("simulation.cast.needAtLeastOne"));
      return;
    }

    const sessionId = activeSessionId;
    setSending(true);
    setWorkspaceError(null);
    setDraft("");
    try {
      const result = await simulationSendTurn({
        sessionId,
        userText: text,
        turnInstructions: null,
      });
      if (
        activeSessionIdRef.current !== sessionId ||
        projectIdRef.current !== project.id
      ) {
        return;
      }
      setMessages((prev) => {
        const ids = new Set(
          [
            result.director_message?.id,
            result.user_message.id,
            result.assistant_message.id,
          ].filter((id): id is string => Boolean(id)),
        );
        const withoutDup = prev.filter((item) => !ids.has(item.id));
        const next = [...withoutDup, result.user_message, result.assistant_message];
        if (result.director_message) {
          next.push(result.director_message);
        }
        return next.sort((a, b) => a.seq - b.seq);
      });
      setContextUsageByAssistantId((prev) => ({
        ...prev,
        [result.assistant_message.id]: result.context_usage,
      }));
      setSessions((prev) => {
        const updatedAt = result.assistant_message.updated_at;
        return prev
          .map((item) =>
            item.id === sessionId
              ? { ...item, updated_at: updatedAt, provider_model: result.model }
              : item,
          )
          .sort((a, b) => b.updated_at.localeCompare(a.updated_at));
      });
    } catch (error) {
      if (
        activeSessionIdRef.current === sessionId &&
        projectIdRef.current === project.id
      ) {
        setDraft(text);
        setWorkspaceError(t(simulationErrorMessageKey(error)));
        void loadThread(sessionId);
      }
    } finally {
      setSending(false);
    }
  }

  async function handleCancel() {
    if (!activeSessionId || sessionArchived) {
      return;
    }
    const sessionId = activeSessionId;
    try {
      await simulationCancelTurn(sessionId);
      if (activeSessionIdRef.current === sessionId) {
        void loadThread(sessionId);
      }
    } catch (error) {
      setWorkspaceError(t(simulationErrorMessageKey(error)));
    }
  }

  function applyAssistantVersionResult(result: {
    assistant_message: SimulationMessage;
    context_usage: SimulationContextUsage;
  }) {
    setMessages((prev) => {
      const withoutPending = prev.filter(
        (item) =>
          !(
            item.response_group_id ===
              result.assistant_message.response_group_id &&
            item.status === "pending"
          ),
      );
      const mapped = withoutPending.map((item) =>
        item.response_group_id === result.assistant_message.response_group_id &&
        item.speaker === "assistant" &&
        item.status === "complete"
          ? {
              ...item,
              is_active_version: item.id === result.assistant_message.id,
            }
          : item,
      );
      const withoutDup = mapped.filter(
        (item) => item.id !== result.assistant_message.id,
      );
      return [...withoutDup, result.assistant_message].sort(
        (a, b) => a.seq - b.seq,
      );
    });
    if (result.assistant_message.status === "complete") {
      setContextUsageByAssistantId((prev) => ({
        ...prev,
        [result.assistant_message.id]: result.context_usage,
      }));
    }
  }

  async function handleRegenerate(target: SimulationMessage) {
    if (!activeSessionId || !sessionWritable || turnBusy || editResendOpen) {
      return;
    }
    const sessionId = activeSessionId;
    setRegenerating(true);
    setWorkspaceError(null);
    try {
      const result = await simulationRegenerateTurn({
        sessionId,
        assistantMessageId: target.id,
      });
      if (
        activeSessionIdRef.current !== sessionId ||
        projectIdRef.current !== project.id
      ) {
        return;
      }
      applyAssistantVersionResult(result);
    } catch (error) {
      if (
        activeSessionIdRef.current === sessionId &&
        projectIdRef.current === project.id
      ) {
        setWorkspaceError(t(simulationErrorMessageKey(error)));
        void loadThread(sessionId);
      }
    } finally {
      setRegenerating(false);
    }
  }

  async function handleContinue(target: SimulationMessage) {
    if (!activeSessionId || !sessionWritable || turnBusy || editResendOpen) {
      return;
    }
    const sessionId = activeSessionId;
    setContinuing(true);
    setWorkspaceError(null);
    try {
      const result = await simulationContinueTurn({
        sessionId,
        assistantMessageId: target.id,
      });
      if (
        activeSessionIdRef.current !== sessionId ||
        projectIdRef.current !== project.id
      ) {
        return;
      }
      applyAssistantVersionResult(result);
    } catch (error) {
      if (
        activeSessionIdRef.current === sessionId &&
        projectIdRef.current === project.id
      ) {
        setWorkspaceError(t(simulationErrorMessageKey(error)));
        void loadThread(sessionId);
      }
    } finally {
      setContinuing(false);
    }
  }

  function handleOpenEditResend(target: SimulationMessage) {
    if (!sessionWritable || turnBusy || editResendOpen) {
      return;
    }
    const draftValues = latestTurnEditDraft(messages, target);
    if (!draftValues) {
      return;
    }
    setEditTargetId(target.id);
    // Older turns may have split director notes + user text; merge into one field.
    const advanceCue = t("simulation.input.sceneAdvanceCue");
    const userPart =
      draftValues.userText.trim() === advanceCue
        ? ""
        : draftValues.userText.trim();
    const notesPart = draftValues.turnInstructions.trim();
    const merged = [notesPart, userPart].filter(Boolean).join("\n\n");
    setEditUserText(merged || draftValues.userText);
    setEditResendOpen(true);
    setWorkspaceError(null);
  }

  function handleCancelEditResend() {
    if (editResending) {
      return;
    }
    setEditResendOpen(false);
    setEditTargetId(null);
    setEditUserText("");
  }

  async function handleSubmitEditResend(target: SimulationMessage) {
    if (!activeSessionId || !activeSession || !sessionWritable || turnBusy) {
      return;
    }
    const text = editUserText.trim();
    if (!text) {
      return;
    }
    const sessionId = activeSessionId;
    setEditResending(true);
    setWorkspaceError(null);
    try {
      const result = await simulationEditResendTurn({
        sessionId,
        assistantMessageId: target.id,
        userText: text,
        turnInstructions: null,
      });
      if (
        activeSessionIdRef.current !== sessionId ||
        projectIdRef.current !== project.id
      ) {
        return;
      }
      if (result.assistant_message.status === "complete") {
        setContextUsageByAssistantId((prev) => ({
          ...prev,
          [result.assistant_message.id]: result.context_usage,
        }));
        setEditResendOpen(false);
        setEditTargetId(null);
        setEditUserText("");
      }
      // Reload so user/director active flags match the backend (incl. cleared notes).
      void loadThread(sessionId);
    } catch (error) {
      if (
        activeSessionIdRef.current === sessionId &&
        projectIdRef.current === project.id
      ) {
        setWorkspaceError(t(simulationErrorMessageKey(error)));
        void loadThread(sessionId);
      }
    } finally {
      setEditResending(false);
    }
  }

  async function handleSwitchVersion(messageId: string) {
    if (!activeSessionId || !sessionWritable || turnBusy || editResendOpen) {
      return;
    }
    const sessionId = activeSessionId;
    setWorkspaceError(null);
    try {
      const activated = await simulationSetActiveVersion(messageId);
      if (activeSessionIdRef.current !== sessionId) {
        return;
      }
      setMessages((prev) =>
        applyAssistantTimelineActivation(prev, activated),
      );
    } catch (error) {
      setWorkspaceError(t(simulationErrorMessageKey(error)));
    }
  }

  const castHint =
    activeSession &&
    !canSendSimulationTurn(activeSession.mode, npcCast.length)
      ? t("simulation.cast.needAtLeastOne")
      : null;
  const sceneStoryProgress =
    activeSession?.mode === "scene"
      ? storyLengthProgress(
          activeSession.story_length ?? "medium",
          countGeneratedStoryChars(messages),
        )
      : null;
  const storyLengthBlocksSend = sceneStoryProgress?.atCap === true;
  const canComposeSend = draft.trim().length > 0 && !storyLengthBlocksSend;

  return (
    <div className="simulation-workspace">
      <WorkspaceToolbar
        backLabel={t("simulation.workspace.back")}
        onBack={onBack}
        title={project.name}
        status={
          <span className="status-chip" data-status={project.status}>
            {formatProjectStatus(project.status)}
          </span>
        }
        description={project.description}
        end={
          <>
            <button
              type="button"
              className={
                sessionsOpen
                  ? "icon-button simulation-workspace__pane-toggle is-active"
                  : "icon-button simulation-workspace__pane-toggle"
              }
              aria-pressed={sessionsOpen}
              aria-label={
                sessionsOpen
                  ? t("simulation.workspace.hideSessions")
                  : t("simulation.workspace.showSessions")
              }
              title={
                sessionsOpen
                  ? t("simulation.workspace.hideSessions")
                  : t("simulation.workspace.showSessions")
              }
              onClick={toggleSessions}
            >
              <Icon name="sidebar" size={16} />
            </button>
            <button
              type="button"
              className={
                threadOpen
                  ? "icon-button simulation-workspace__pane-toggle is-active"
                  : "icon-button simulation-workspace__pane-toggle"
              }
              aria-pressed={threadOpen}
              aria-label={
                threadOpen
                  ? t("simulation.workspace.hideThread")
                  : t("simulation.workspace.showThread")
              }
              title={
                threadOpen
                  ? t("simulation.workspace.hideThread")
                  : t("simulation.workspace.showThread")
              }
              onClick={toggleThread}
            >
              <Icon name="writing" size={16} />
            </button>
            <button
              type="button"
              className={
                settingsOpen
                  ? "icon-button simulation-workspace__pane-toggle is-active"
                  : "icon-button simulation-workspace__pane-toggle"
              }
              aria-pressed={settingsOpen}
              aria-label={
                settingsOpen
                  ? t("simulation.workspace.hideSettings")
                  : t("simulation.workspace.showSettings")
              }
              title={
                settingsOpen
                  ? t("simulation.workspace.hideSettings")
                  : t("simulation.workspace.showSettings")
              }
              onClick={toggleSettings}
            >
              <Icon name="panel" size={16} />
            </button>
          </>
        }
      />

      {listError ? (
        <p className="status status--error banner-error">{listError}</p>
      ) : null}
      {workspaceError ? (
        <p className="status status--error banner-error">{workspaceError}</p>
      ) : null}

      <WritingSplitLayout
        key={layoutEpoch}
        storageKey={SIMULATION_SPLIT_WIDTHS_KEY}
        defaultLeftPx={220}
        defaultRightPx={320}
        minLeftPx={180}
        minRightPx={240}
        minCenterPx={280}
        leftCollapsed={!sessionsOpen}
        centerCollapsed={!threadOpen}
        rightCollapsed={!settingsOpen}
        resizeLeftLabel={t("simulation.split.resizeSessions")}
        resizeRightLabel={t("simulation.split.resizeSide")}
        left={
        <aside className="panel panel--rail simulation-workspace__sessions">
          <div className="rail-toolbar">
            <h2 className="rail-title">{t("simulation.sessions.title")}</h2>
            <button
              type="button"
              className="button--quiet button--sm"
              disabled={listScope === "archived"}
              title={
                listScope === "archived"
                  ? t("simulation.sessions.createFromActive")
                  : undefined
              }
              onClick={() => {
                setCreateError(null);
                setCreateOpen(true);
              }}
            >
              <Icon name="plus" size={14} />
              {t("simulation.sessions.new")}
            </button>
          </div>
          <div className="simulation-sessions__filter">
            <ArchiveListToggle
              value={listScope}
              onChange={setListScope}
              activeLabel={t("simulation.sessions.listActive")}
              archivedLabel={t("simulation.sessions.listArchived")}
              ariaLabel={t("simulation.sessions.listScope")}
            />
          </div>
          {loadingSessions ? (
            <p className="settings-note">{t("writing.projects.opening")}</p>
          ) : sessions.length === 0 ? (
            <p className="settings-note">
              {listScope === "archived"
                ? t("simulation.sessions.emptyArchived")
                : t("simulation.sessions.empty")}
            </p>
          ) : (
            <ul className="simulation-session-list">
              {sessions.map((session) => {
                const selected = session.id === activeSessionId;
                const archived = session.status === "archived";
                return (
                  <li key={session.id} className="simulation-session-row">
                    <button
                      type="button"
                      className={[
                        "simulation-session",
                        selected ? "is-selected" : "",
                        archived ? "is-archived" : "",
                      ]
                        .filter(Boolean)
                        .join(" ")}
                      onClick={() => setActiveSessionId(session.id)}
                    >
                      <span className="simulation-session__title">
                        {session.title.trim() ||
                          t("simulation.sessions.untitled")}
                      </span>
                      <span className="simulation-session__meta">
                        {t(simulationModeLabelKey(session.mode))}
                        {archived
                          ? ` · ${t("simulation.sessions.archived")}`
                          : ""}
                      </span>
                      <span className="simulation-session__meta">
                        {t("simulation.sessions.updated").replace(
                          "{time}",
                          formatUpdatedAt(session.updated_at),
                        )}
                      </span>
                    </button>
                    <div className="simulation-session__actions">
                      <button
                        type="button"
                        className="icon-button"
                        title={
                          archived
                            ? t("simulation.sessions.unarchive")
                            : t("simulation.sessions.archive")
                        }
                        disabled={archiveBusyId === session.id}
                        onClick={() => void handleArchiveToggle(session)}
                      >
                        <Icon name={archived ? "upload" : "download"} size={14} />
                      </button>
                      <button
                        type="button"
                        className="icon-button"
                        title={t("simulation.sessions.rename")}
                        disabled={archived}
                        onClick={() => {
                          setRenameId(session.id);
                          setRenameValue(session.title);
                        }}
                      >
                        <Icon name="pencil" size={14} />
                      </button>
                      <button
                        type="button"
                        className="icon-button icon-button--danger"
                        title={t("simulation.sessions.delete")}
                        onClick={() =>
                          setConfirm({ kind: "delete-session", session })
                        }
                      >
                        <Icon name="trash" size={14} />
                      </button>
                    </div>
                  </li>
                );
              })}
            </ul>
          )}
        </aside>
        }
        center={
        <section className="panel panel--editor simulation-workspace__thread">
          {!activeSession ? (
            <div className="editor-empty simulation-workspace__empty">
              <EmptyState
                title={t("simulation.thread.empty.title")}
                description={t("simulation.thread.empty.description")}
              />
            </div>
          ) : (
            <>
              <div className="simulation-thread__header">
                <h2>
                  {activeSession.title.trim() ||
                    t("simulation.sessions.untitled")}
                </h2>
                <p>
                  {t(simulationModeLabelKey(activeSession.mode))}
                  {sessionArchived
                    ? ` · ${t("simulation.sessions.archived")}`
                    : ""}
                </p>
                {sessionArchived ? (
                  <p className="status simulation-thread__archived-notice">
                    {t("simulation.sessions.archivedNotice")}
                  </p>
                ) : null}
              </div>
              <div className="simulation-thread__messages" role="log">
                {loadingThread && messages.length === 0 ? (
                  <p className="settings-note">{t("writing.projects.opening")}</p>
                ) : messages.length === 0 ? (
                  <p className="settings-note">{t("simulation.messages.empty")}</p>
                ) : (
                  timelineMessages.map((message) => {
                    const label = speakerLabel(message, participants, {
                      you: t("simulation.messages.you"),
                      director: t("simulation.messages.director"),
                      assistant: t("simulation.messages.assistant"),
                      system: t("simulation.messages.system"),
                    });
                    const statusClass =
                      message.status === "pending"
                        ? "is-pending"
                        : message.status === "error"
                          ? "is-error"
                          : message.status === "cancelled"
                            ? "is-cancelled"
                            : "";
                    const isLatestAssistant =
                      message.speaker === "assistant" &&
                      latestResponseGroupId != null &&
                      message.response_group_id === latestResponseGroupId;
                    const versionGroup =
                      message.speaker === "assistant"
                        ? assistantVersionGroup(
                            messages,
                            message.response_group_id,
                          )
                        : null;
                    const completeVersions = versionGroup
                      ? completeAssistantVersions(
                          messages,
                          message.response_group_id,
                        )
                      : [];
                    const activeIndex = completeVersions.findIndex(
                      (item) => item.id === message.id,
                    );
                    const groupPending = versionGroup?.pending != null;
                    return (
                      <article
                        key={message.id}
                        className={`simulation-message simulation-message--${message.speaker} ${statusClass}`.trim()}
                      >
                        <header>
                          <strong>{label}</strong>
                          {message.status === "pending" ||
                          (isLatestAssistant &&
                            (regenerating ||
                              continuing ||
                              editResending ||
                              groupPending)) ? (
                            <span>
                              {continuing
                                ? t("simulation.versions.continuing")
                                : editResending
                                  ? t("simulation.versions.editResending")
                                  : regenerating || groupPending
                                    ? t("simulation.versions.regenerating")
                                    : t("simulation.messages.generating")}
                            </span>
                          ) : null}
                          {message.status === "error" ? (
                            <span>{t("simulation.messages.error")}</span>
                          ) : null}
                          {message.status === "cancelled" ? (
                            <span>{t("simulation.messages.cancelled")}</span>
                          ) : null}
                        </header>
                        <pre className="simulation-message__body">
                          {message.content ||
                            (message.status === "pending"
                              ? t("simulation.messages.generating")
                              : "")}
                        </pre>
                        {message.speaker === "assistant" &&
                        contextUsageByAssistantId[message.id] ? (
                          <ContextUsagePanel
                            usage={contextUsageByAssistantId[message.id]}
                          />
                        ) : null}
                        {isLatestAssistant &&
                        message.status === "complete" &&
                        !sessionArchived ? (
                          <div className="simulation-message__versions">
                            {completeVersions.length > 1 ? (
                              <div className="simulation-message__version-nav">
                                <button
                                  type="button"
                                  className="button--ghost"
                                  disabled={
                                    turnBusy ||
                                    editResendOpen ||
                                    activeIndex <= 0
                                  }
                                  onClick={() => {
                                    const prev =
                                      completeVersions[activeIndex - 1];
                                    if (prev) {
                                      void handleSwitchVersion(prev.id);
                                    }
                                  }}
                                >
                                  {t("simulation.versions.prev")}
                                </button>
                                <span className="simulation-message__version-label">
                                  {t("simulation.versions.label")
                                    .replace(
                                      "{current}",
                                      String(
                                        message.version_index,
                                      ),
                                    )
                                    .replace(
                                      "{total}",
                                      String(completeVersions.length),
                                    )}
                                </span>
                                <button
                                  type="button"
                                  className="button--ghost"
                                  disabled={
                                    turnBusy ||
                                    editResendOpen ||
                                    activeIndex < 0 ||
                                    activeIndex >= completeVersions.length - 1
                                  }
                                  onClick={() => {
                                    const next =
                                      completeVersions[activeIndex + 1];
                                    if (next) {
                                      void handleSwitchVersion(next.id);
                                    }
                                  }}
                                >
                                  {t("simulation.versions.next")}
                                </button>
                              </div>
                            ) : (
                              <span className="simulation-message__version-label">
                                {t("simulation.versions.label")
                                  .replace("{current}", "1")
                                  .replace("{total}", "1")}
                              </span>
                            )}
                            <button
                              type="button"
                              className="button--ghost"
                              disabled={
                                turnBusy ||
                                editResendOpen ||
                                regenerateTarget == null ||
                                storyLengthBlocksSend
                              }
                              onClick={() => {
                                if (regenerateTarget) {
                                  void handleContinue(regenerateTarget);
                                }
                              }}
                            >
                              {continuing
                                ? t("simulation.versions.continuing")
                                : t("simulation.versions.continue")}
                            </button>
                            <button
                              type="button"
                              className="button--ghost"
                              disabled={
                                turnBusy ||
                                editResendOpen ||
                                regenerateTarget == null
                              }
                              onClick={() => {
                                if (regenerateTarget) {
                                  void handleRegenerate(regenerateTarget);
                                }
                              }}
                            >
                              {regenerating
                                ? t("simulation.versions.regenerating")
                                : t("simulation.versions.regenerate")}
                            </button>
                            <button
                              type="button"
                              className="button--ghost"
                              disabled={
                                turnBusy ||
                                editResendOpen ||
                                regenerateTarget == null
                              }
                              onClick={() => {
                                if (regenerateTarget) {
                                  handleOpenEditResend(regenerateTarget);
                                }
                              }}
                            >
                              {t("simulation.versions.editResend")}
                            </button>
                          </div>
                        ) : null}
                      </article>
                    );
                  })
                )}
                <div ref={messagesEndRef} />
              </div>
              {sessionArchived ? (
                <div className="simulation-thread__composer simulation-thread__composer--archived">
                  <p className="status">
                    {t("simulation.sessions.archivedNotice")}
                  </p>
                  <button
                    type="button"
                    className="button--primary"
                    disabled={archiveBusyId === activeSession.id}
                    onClick={() => void handleArchiveToggle(activeSession)}
                  >
                    {t("simulation.sessions.unarchive")}
                  </button>
                </div>
              ) : editResendOpen && editTarget ? (
                <div className="simulation-thread__composer simulation-thread__composer--edit">
                  <h3 className="simulation-thread__edit-title">
                    {t("simulation.versions.editTitle")}
                  </h3>
                  <label className="field">
                    <span>
                      {activeSession.mode === "scene"
                        ? t("simulation.input.writerIntervention")
                        : t("simulation.input.userLine")}
                    </span>
                    <textarea
                      rows={3}
                      value={editUserText}
                      placeholder={
                        activeSession.mode === "scene"
                          ? t("simulation.input.writerInterventionPlaceholder")
                          : t("simulation.input.placeholder")
                      }
                      disabled={editResending}
                      onChange={(event) => setEditUserText(event.target.value)}
                    />
                  </label>
                  <div className="simulation-thread__composer-actions">
                    {editResending ? (
                      <button type="button" onClick={() => void handleCancel()}>
                        {t("simulation.input.cancel")}
                      </button>
                    ) : (
                      <button
                        type="button"
                        className="button--ghost"
                        onClick={handleCancelEditResend}
                      >
                        {t("simulation.versions.editCancel")}
                      </button>
                    )}
                    <button
                      type="button"
                      className="button--primary"
                      disabled={
                        editResending || editUserText.trim().length === 0
                      }
                      onClick={() => void handleSubmitEditResend(editTarget)}
                    >
                      {editResending
                        ? t("simulation.versions.editResending")
                        : t("simulation.versions.editSubmit")}
                    </button>
                  </div>
                </div>
              ) : (
                <div className="simulation-thread__composer">
                  <label className="field">
                    <span>
                      {activeSession.mode === "scene"
                        ? t("simulation.input.writerIntervention")
                        : t("simulation.input.userLine")}
                    </span>
                    <textarea
                      rows={3}
                      value={draft}
                      placeholder={
                        activeSession.mode === "scene"
                          ? t("simulation.input.writerInterventionPlaceholder")
                          : t("simulation.input.placeholder")
                      }
                      disabled={turnBusy}
                      onChange={(event) => setDraft(event.target.value)}
                      onKeyDown={(event) => {
                        if (
                          event.key === "Enter" &&
                          (event.ctrlKey || event.metaKey)
                        ) {
                          event.preventDefault();
                          if (canComposeSend) {
                            void handleSend();
                          }
                        }
                      }}
                    />
                  </label>
                  {storyLengthBlocksSend ? (
                    <p className="status status--error">
                      {t("simulation.storyLength.atCap")}
                    </p>
                  ) : sceneStoryProgress?.softWarn ? (
                    <p className="status">{t("simulation.storyLength.softWarn")}</p>
                  ) : null}
                  <div className="simulation-thread__composer-actions">
                    {turnBusy ? (
                      <button type="button" onClick={() => void handleCancel()}>
                        {t("simulation.input.cancel")}
                      </button>
                    ) : null}
                    <button
                      type="button"
                      className="button--primary"
                      disabled={turnBusy || !canComposeSend || !activeSession}
                      onClick={() => void handleSend()}
                    >
                      {sending
                        ? t("simulation.input.sending")
                        : t("simulation.input.send")}
                    </button>
                  </div>
                </div>
              )}
            </>
          )}
        </section>
        }
        right={
        <aside
          className="panel panel--detail simulation-workspace__side"
          aria-label={t("simulation.settings.aria")}
        >
          <div className="rail-toolbar">
            <h2 className="rail-title">{t("simulation.settings.title")}</h2>
          </div>
          {!activeSession ? (
            <EmptyState
              title={t("simulation.cast.emptySession.title")}
              description={t("simulation.settings.emptySession.description")}
            />
          ) : (
            <div className="simulation-workspace__settings-stack">
          {showPlayerIdentity ? (
            <SimulationRailSection
              title={t("simulation.playerIdentity.title")}
              open={railSections.playerIdentity}
              onToggle={() => toggleRailSection("playerIdentity")}
              meta={playerAvatar ? "1" : null}
            >
              <PlayerIdentityPanel
                avatar={playerAvatar}
                sessionWritable={sessionWritable}
                busy={playerIdentityBusy || pickerBusy}
                fallbackProjectId={project.id}
                knowledgeTarget={
                  playerAvatar
                    ? participantKnowledgeTarget(playerAvatar, project.id)
                    : null
                }
                onOpenKnowledgeEntry={onOpenKnowledgeEntry}
                onWriteManual={() => setManualIdentityOpen(true)}
                onPickKnowledge={() => setAvatarPickerOpen(true)}
                onEdit={handleEditAvatar}
                onRefresh={handleRefreshAvatar}
                onClear={handleClearAvatar}
              />
            </SimulationRailSection>
          ) : null}
          <SimulationRailSection
            title={t("simulation.cast.title")}
            open={railSections.cast}
            onToggle={() => toggleRailSection("cast")}
            meta={npcCast.length > 0 ? String(npcCast.length) : null}
            actions={
              <button
                type="button"
                className="button--ghost button--sm"
                disabled={!sessionWritable || !canAddCast}
                onClick={() => setPickerOpen(true)}
              >
                <Icon name="plus" size={14} />
                {t("simulation.cast.add")}
              </button>
            }
          >
          {castHint && !sessionArchived ? (
            <p className="settings-note">{castHint}</p>
          ) : null}
          {npcCast.length === 0 ? (
            <p className="settings-note">{t("simulation.cast.empty")}</p>
          ) : (
            <ul className="simulation-cast-list">
              {npcCast.map((participant) => {
                const summary = participantSummaryLine(participant);
                const sourceProject = participantSourceProject(participant);
                const knowledgeTarget = participantKnowledgeTarget(
                  participant,
                  project.id,
                );
                return (
                  <li key={participant.id} className="simulation-cast-card">
                    <div>
                      {knowledgeTarget && onOpenKnowledgeEntry ? (
                        <button
                          type="button"
                          className="simulation-cast-card__name"
                          title={t("simulation.cast.openInKnowledge")}
                          onClick={() =>
                            onOpenKnowledgeEntry(
                              knowledgeTarget.projectId,
                              knowledgeTarget.entryId,
                            )
                          }
                        >
                          {participant.display_name}
                        </button>
                      ) : (
                        <strong>{participant.display_name}</strong>
                      )}
                      {sourceProject ? (
                        <p className="simulation-cast-card__source">
                          {t("simulation.cast.fromProject").replace(
                            "{project}",
                            sourceProject,
                          )}
                        </p>
                      ) : null}
                      {summary ? (
                        <p className="simulation-cast-card__summary">{summary}</p>
                      ) : null}
                    </div>
                    <div className="simulation-cast-card__actions">
                      <button
                        type="button"
                        className="button--ghost"
                        disabled={!sessionWritable}
                        onClick={() =>
                          void handleRefreshParticipant(participant.id)
                        }
                      >
                        {t("simulation.cast.refresh")}
                      </button>
                      <button
                        type="button"
                        className="button--ghost"
                        disabled={!sessionWritable}
                        onClick={() =>
                          void handleRemoveParticipant(participant.id)
                        }
                      >
                        {t("simulation.cast.remove")}
                      </button>
                    </div>
                  </li>
                );
              })}
            </ul>
          )}
          </SimulationRailSection>
              <SimulationRailSection
                title={t("simulation.sessionInstructions.title")}
                open={railSections.sessionInstructions}
                onToggle={() => toggleRailSection("sessionInstructions")}
              >
              <p className="settings-note">
                {t("simulation.sessionInstructions.hint")}
              </p>
              <textarea
                rows={4}
                value={sessionInstructionsDraft}
                disabled={sessionInstructionsBusy || !sessionWritable}
                readOnly={!sessionWritable}
                placeholder={t("simulation.sessionInstructions.placeholder")}
                onChange={(event) =>
                  setSessionInstructionsDraft(event.target.value)
                }
              />
              {sessionInstructionsError ? (
                <p className="status status--error">
                  {sessionInstructionsError}
                </p>
              ) : null}
              {sessionWritable ? (
                <button
                  type="button"
                  className="button--primary"
                  disabled={
                    sessionInstructionsBusy ||
                    sessionInstructionsDraft ===
                      activeSession.session_instructions
                  }
                  onClick={() => void handleSaveSessionInstructions()}
                >
                  {sessionInstructionsBusy
                    ? t("common.saving")
                    : t("simulation.sessionInstructions.save")}
                </button>
              ) : null}
              </SimulationRailSection>
              {activeSession.mode === "scene" ? (
                <SimulationRailSection
                  title={t("simulation.sceneConfig.title")}
                  open={railSections.sceneConfig}
                  onToggle={() => toggleRailSection("sceneConfig")}
                >
              <p className="settings-note">
                {t("simulation.sceneConfig.editHint")}
              </p>
              {(
                [
                  ["location", "simulation.sceneConfig.location"],
                  ["time", "simulation.sceneConfig.time"],
                  ["atmosphere", "simulation.sceneConfig.atmosphere"],
                  ["background", "simulation.sceneConfig.background"],
                  ["objective", "simulation.sceneConfig.objective"],
                  ["conflict", "simulation.sceneConfig.conflict"],
                  ["constraints", "simulation.sceneConfig.constraints"],
                ] as const
              ).map(([key, labelKey]) => (
                <label key={key} className="field">
                  <span>{t(labelKey)}</span>
                  <textarea
                    rows={key === "location" || key === "time" ? 1 : 2}
                    value={sceneConfigDraft[key]}
                    disabled={sceneConfigBusy || !sessionWritable}
                    readOnly={!sessionWritable}
                    placeholder={t(`${labelKey}Placeholder`)}
                    onChange={(event) =>
                      setSceneConfigDraft((prev) => ({
                        ...prev,
                        [key]: event.target.value,
                      }))
                    }
                  />
                </label>
              ))}
              {sceneConfigError ? (
                <p className="status status--error">{sceneConfigError}</p>
              ) : null}
              {sessionWritable ? (
                <button
                  type="button"
                  className="button--primary"
                  disabled={
                    sceneConfigBusy ||
                    JSON.stringify(sceneConfigDraft) ===
                      JSON.stringify(activeSession.scene_config)
                  }
                  onClick={() => void handleSaveSceneConfig()}
                >
                  {sceneConfigBusy
                    ? t("common.saving")
                    : t("simulation.sceneConfig.save")}
                </button>
              ) : null}

              <div className="settings-stack">
                <label className="field">
                  <span>{t("simulation.storyLength")}</span>
                  <select
                    value={storyLengthDraft}
                    disabled={storyLengthBusy || !sessionWritable}
                    aria-label={t("simulation.storyLength")}
                    onChange={(event) => {
                      const next = event.target.value;
                      if (isSimulationStoryLength(next)) {
                        setStoryLengthDraft(next);
                      }
                    }}
                  >
                    {STORY_LENGTHS.map((value) => (
                      <option key={value} value={value}>
                        {t(`simulation.storyLength.${value}`)}
                      </option>
                    ))}
                  </select>
                </label>
                <p className="settings-note">
                  {t("simulation.storyLength.sessionHint")}
                </p>
                <p className="settings-note">
                  {t(`simulation.storyLength.${storyLengthDraft}.detail`)}
                </p>
                {sceneStoryProgress ? (
                  <p
                    className={
                      sceneStoryProgress.atCap
                        ? "status status--error"
                        : sceneStoryProgress.softWarn
                          ? "status"
                          : "settings-note"
                    }
                  >
                    {sceneStoryProgress.cap == null
                      ? t("simulation.storyLength.progressUnlimited", {
                          used: String(sceneStoryProgress.used),
                        })
                      : t("simulation.storyLength.progress", {
                          used: String(sceneStoryProgress.used),
                          cap: String(sceneStoryProgress.cap),
                        })}
                    {sceneStoryProgress.softWarn
                      ? ` ${t("simulation.storyLength.softWarn")}`
                      : ""}
                    {sceneStoryProgress.atCap
                      ? ` ${t("simulation.storyLength.atCap")}`
                      : ""}
                  </p>
                ) : null}
                {storyLengthError ? (
                  <p className="status status--error">{storyLengthError}</p>
                ) : null}
                {sessionWritable ? (
                  <button
                    type="button"
                    className="button--secondary"
                    disabled={
                      storyLengthBusy ||
                      storyLengthDraft ===
                        (activeSession.story_length ?? "medium")
                    }
                    onClick={() => void handleSaveStoryLength()}
                  >
                    {storyLengthBusy
                      ? t("common.saving")
                      : t("simulation.storyLength.save")}
                  </button>
                ) : null}
              </div>

                </SimulationRailSection>
              ) : null}
              {sessionSupportsMemory(activeSession.mode) ? (
                <SimulationRailSection
                  title={t("simulation.memory.title")}
                  open={railSections.memory}
                  onToggle={() => toggleRailSection("memory")}
                  meta={
                    memoryCandidates.length > 0
                      ? t("simulation.memory.candidatesCount", {
                          n: String(memoryCandidates.length),
                        })
                      : sceneMemories.length > 0
                        ? String(sceneMemories.length)
                        : null
                  }
                >
                  <SceneMemoryPanel
                    writable={sessionWritable}
                    memories={sceneMemories}
                    candidates={memoryCandidates}
                    latestExtraction={latestSourceExtraction}
                    expectingExtraction={expectingExtraction}
                    memoriesBusy={memoriesBusy}
                    candidatesBusy={candidatesBusy}
                    memoriesError={memoriesError}
                    memoryMode={memoryModeDraft}
                    memoryModeSaved={activeSession.memory_mode ?? "inherit"}
                    memoryModeBusy={memoryModeBusy}
                    memoryModeError={memoryModeError}
                    onMemoryModeChange={setMemoryModeDraft}
                    onSaveMemoryMode={() => void handleSaveMemoryMode()}
                    includeInactiveTimeline={includeInactiveTimeline}
                    onIncludeInactiveChange={setIncludeInactiveTimeline}
                    canCreate={memorySourceAssistant != null}
                    createBusy={createMemoryBusy}
                    extractRetryBusy={extractRetryBusy}
                    onRetryExtraction={() => void handleRetryExtraction()}
                    onConfirmCandidate={(id, edited) =>
                      void handleConfirmCandidate(id, edited)
                    }
                    onDismissCandidate={(id) => void handleDismissCandidate(id)}
                    onStartEditCandidate={handleStartEditCandidate}
                    onCancelEditCandidate={handleCancelEditCandidate}
                    editingCandidateId={editingCandidateId}
                    editCandidateKind={editCandidateKind}
                    editCandidateContent={editCandidateContent}
                    editCandidateSubject={editCandidateSubject}
                    onEditCandidateKind={setEditCandidateKind}
                    onEditCandidateContent={setEditCandidateContent}
                    onEditCandidateSubject={setEditCandidateSubject}
                    candidateActionBusy={candidateActionBusy}
                    editingMemoryId={editingMemoryId}
                    editMemoryKind={editMemoryKind}
                    editMemoryContent={editMemoryContent}
                    editMemorySubject={editMemorySubject}
                    editMemoryBusy={editMemoryBusy}
                    onStartEditMemory={handleStartEditMemory}
                    onCancelEditMemory={handleCancelEditMemory}
                    onSaveEditMemory={() => void handleSaveEditMemory()}
                    onEditMemoryKind={setEditMemoryKind}
                    onEditMemoryContent={setEditMemoryContent}
                    onEditMemorySubject={setEditMemorySubject}
                    onDeleteMemory={(id) =>
                      setConfirm({ kind: "delete-memory", memoryId: id })
                    }
                    createKind={createMemoryKind}
                    createContent={createMemoryContent}
                    createSubject={createMemorySubject}
                    onCreateKind={setCreateMemoryKind}
                    onCreateContent={setCreateMemoryContent}
                    onCreateSubject={setCreateMemorySubject}
                    onCreate={() => void handleCreateSceneMemory()}
                  />
                </SimulationRailSection>
              ) : null}
              {activeSession.mode !== "scene" &&
              activeSession.scene_brief.trim() ? (
                <SimulationRailSection
                  title={t("simulation.create.sceneBrief")}
                  open={railSections.sceneBrief}
                  onToggle={() => toggleRailSection("sceneBrief")}
                >
              <p>{activeSession.scene_brief}</p>
                </SimulationRailSection>
              ) : null}
            </div>
          )}
        </aside>
        }
      />

      {createOpen ? (
        <CreateSessionDialog
          projectId={project.id}
          busy={createBusy}
          error={createError}
          onCancel={() => setCreateOpen(false)}
          onSubmit={(input) => void handleCreateSession(input)}
        />
      ) : null}

      {pickerOpen && activeSession ? (
        <CharacterPickerDialog
          projectId={project.id}
          busy={pickerBusy}
          excludeEntryIds={excludeEntryIds}
          onCancel={() => setPickerOpen(false)}
          onSelect={(candidate) =>
            void handleAddParticipant(candidate.entry_id)
          }
        />
      ) : null}

      {avatarPickerOpen && activeSession ? (
        <CharacterPickerDialog
          projectId={project.id}
          busy={pickerBusy || playerIdentityBusy}
          excludeEntryIds={excludeEntryIds}
          onCancel={() => setAvatarPickerOpen(false)}
          onSelect={(candidate) =>
            void handleUpsertAvatarFromKnowledge(candidate.entry_id)
          }
        />
      ) : null}

      {manualIdentityOpen && activeSession ? (
        <ManualIdentityDialog
          busy={playerIdentityBusy}
          onCancel={() => setManualIdentityOpen(false)}
          onSubmit={handleUpsertAvatarManual}
        />
      ) : null}

      {renameId ? (
        <DialogBackdrop
          onClose={renameBusy ? () => undefined : () => setRenameId(null)}
          escapeDismissible={!renameBusy}
          closeOnBackdropClick={!renameBusy}
        >
          <div
            className="dialog"
            role="dialog"
            aria-modal="true"
            aria-labelledby={renameTitleId}
          >
            <h2 id={renameTitleId} className="dialog__title">
              {t("simulation.rename.title")}
            </h2>
            <form
              className="dialog__form"
              onSubmit={(event) => {
                event.preventDefault();
                void handleRenameSubmit();
              }}
            >
              <label className="field">
                <span>{t("simulation.create.name")}</span>
                <input
                  value={renameValue}
                  autoFocus
                  disabled={renameBusy}
                  onChange={(event) => setRenameValue(event.target.value)}
                />
              </label>
              <div className="dialog__actions">
                <button
                  type="button"
                  disabled={renameBusy}
                  onClick={() => setRenameId(null)}
                >
                  {t("common.cancel")}
                </button>
                <button
                  type="submit"
                  className="button--primary"
                  disabled={renameBusy || renameValue.trim().length === 0}
                >
                  {renameBusy ? t("common.saving") : t("common.save")}
                </button>
              </div>
            </form>
          </div>
        </DialogBackdrop>
      ) : null}

      {confirm.kind === "delete-session" ? (
        <ConfirmDialog
          title={t("simulation.sessions.deleteConfirmTitle")}
          message={t("simulation.sessions.deleteConfirmMessage")}
          confirmLabel={t("common.delete")}
          danger
          busy={confirmBusy}
          onCancel={() => setConfirm({ kind: "closed" })}
          onConfirm={() => void handleDeleteSession(confirm.session)}
        />
      ) : null}

      {confirm.kind === "delete-memory" ? (
        <ConfirmDialog
          title={t("simulation.memory.deleteConfirmTitle")}
          message={t("simulation.memory.deleteConfirmMessage")}
          confirmLabel={t("common.delete")}
          danger
          busy={confirmBusy}
          onCancel={() => setConfirm({ kind: "closed" })}
          onConfirm={() => void handleDeleteSceneMemory(confirm.memoryId)}
        />
      ) : null}
    </div>
  );
}
