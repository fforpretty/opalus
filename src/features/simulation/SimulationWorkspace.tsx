import { useCallback, useEffect, useId, useMemo, useRef, useState } from "react";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { EmptyState } from "../../components/EmptyState";
import { Icon } from "../../components/Icon";
import { useT } from "../../i18n";
import {
  SIMULATION_SPLIT_WIDTHS_KEY,
  subscribeWorkspaceLayoutChanged,
} from "../../preferences/workspaceLayoutStore";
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
  updateSimulationSession,
} from "../../services/simulation";
import { formatProjectStatus, type Project } from "../../types/project";
import { WritingSplitLayout } from "../writing/WritingSplitLayout";
import type {
  SceneConfig,
  SceneMemoryCandidateView,
  SceneMemoryExtraction,
  SceneMemoryKind,
  SceneMemoryOrigin,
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
  simulationModeLabelKey,
} from "./castConstraints";
import { CharacterPickerDialog } from "./CharacterPickerDialog";
import { ContextUsagePanel } from "./ContextUsagePanel";
import { CreateSessionDialog } from "./CreateSessionDialog";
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
  participantSourceProject,
  participantSummaryLine,
} from "./snapshotDisplay";

type SimulationWorkspaceProps = {
  project: Project;
  onBack: () => void;
};

type ConfirmState =
  | { kind: "closed" }
  | { kind: "delete-session"; session: SimulationSession }
  | { kind: "delete-memory"; memoryId: string };

const SCENE_MEMORY_KINDS: SceneMemoryKind[] = [
  "event",
  "fact",
  "object",
  "decision",
];

const SCENE_MEMORY_MODES: SimulationMemoryMode[] = [
  "inherit",
  "auto",
  "hybrid",
  "off",
];

const STORY_LENGTHS: SimulationStoryLength[] = ["short", "medium", "long"];

function isSimulationMemoryMode(value: string): value is SimulationMemoryMode {
  return (SCENE_MEMORY_MODES as readonly string[]).includes(value);
}

function isSimulationStoryLength(
  value: string,
): value is SimulationStoryLength {
  return (STORY_LENGTHS as readonly string[]).includes(value);
}

function isSceneMemoryKind(value: string): value is SceneMemoryKind {
  return (SCENE_MEMORY_KINDS as readonly string[]).includes(value);
}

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

function sceneMemoryKindLabelKey(
  kind: SceneMemoryKind,
):
  | "simulation.memory.kind.event"
  | "simulation.memory.kind.fact"
  | "simulation.memory.kind.object"
  | "simulation.memory.kind.decision" {
  switch (kind) {
    case "event":
      return "simulation.memory.kind.event";
    case "fact":
      return "simulation.memory.kind.fact";
    case "object":
      return "simulation.memory.kind.object";
    case "decision":
      return "simulation.memory.kind.decision";
  }
}

function sceneMemoryOriginLabelKey(
  origin: SceneMemoryOrigin,
):
  | "simulation.memory.origin.ai_auto"
  | "simulation.memory.origin.ai_confirmed"
  | "simulation.memory.origin.user_confirmed"
  | "simulation.memory.origin.user_created"
  | "simulation.memory.origin.user_edited" {
  switch (origin) {
    case "ai_auto":
      return "simulation.memory.origin.ai_auto";
    case "ai_confirmed":
      return "simulation.memory.origin.ai_confirmed";
    case "user_confirmed":
      return "simulation.memory.origin.user_confirmed";
    case "user_created":
      return "simulation.memory.origin.user_created";
    case "user_edited":
      return "simulation.memory.origin.user_edited";
  }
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
  youLabel: string,
  directorLabel: string,
): string {
  if (message.speaker === "user") {
    return youLabel;
  }
  if (message.speaker === "director") {
    return directorLabel;
  }
  if (message.participant_id) {
    const match = participants.find((item) => item.id === message.participant_id);
    if (match) {
      return match.display_name;
    }
  }
  return message.speaker;
}

export function SimulationWorkspace({ project, onBack }: SimulationWorkspaceProps) {
  const t = useT();
  const renameTitleId = useId();
  const [layoutEpoch, setLayoutEpoch] = useState(0);
  const [sessions, setSessions] = useState<SimulationSession[]>([]);
  const [activeSessionId, setActiveSessionId] = useState<string | null>(null);
  const [participants, setParticipants] = useState<SimulationParticipant[]>([]);
  const [messages, setMessages] = useState<SimulationMessage[]>([]);
  const [draft, setDraft] = useState("");
  const [turnInstructionsDraft, setTurnInstructionsDraft] = useState("");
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
  const [editTurnInstructions, setEditTurnInstructions] = useState("");
  const [createOpen, setCreateOpen] = useState(false);
  const [createBusy, setCreateBusy] = useState(false);
  const [createError, setCreateError] = useState<string | null>(null);
  const [pickerOpen, setPickerOpen] = useState(false);
  const [pickerBusy, setPickerBusy] = useState(false);
  const [renameId, setRenameId] = useState<string | null>(null);
  const [renameValue, setRenameValue] = useState("");
  const [renameBusy, setRenameBusy] = useState(false);
  const [confirm, setConfirm] = useState<ConfirmState>({ kind: "closed" });
  const [confirmBusy, setConfirmBusy] = useState(false);
  const [showArchived, setShowArchived] = useState(false);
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
    });
  }, []);

  useEffect(() => {
    if (!activeAssistantVersionKey || activeSession?.mode !== "scene") {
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
    canAddSimulationParticipant(activeSession.mode, participants.length);

  const refreshSessions = useCallback(async () => {
    const projectId = project.id;
    const currentId = activeSessionIdRef.current;
    setLoadingSessions(true);
    setListError(null);
    try {
      const listed = await listSimulationSessions(projectId, showArchived);
      if (projectIdRef.current !== projectId) {
        return;
      }
      let nextSessions = listed;
      if (currentId && !listed.some((item) => item.id === currentId)) {
        try {
          const held = await getSimulationSession(currentId);
          if (
            projectIdRef.current === projectId &&
            held.project_id === projectId
          ) {
            nextSessions = [...listed, held].sort((a, b) =>
              b.updated_at.localeCompare(a.updated_at),
            );
          }
        } catch {
          // Current session gone; fall through to listed selection.
        }
      }
      if (projectIdRef.current !== projectId) {
        return;
      }
      setSessions(nextSessions);
      setActiveSessionId((current) => {
        if (current && nextSessions.some((item) => item.id === current)) {
          return current;
        }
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
  }, [project.id, showArchived, t]);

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
    setTurnInstructionsDraft("");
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
    setRenameId(null);
    setConfirm({ kind: "closed" });
    setShowArchived(false);
    setArchiveBusyId(null);
  }, [project.id]);

  useEffect(() => {
    void refreshSessions();
  }, [refreshSessions]);

  useEffect(() => {
    setEditResendOpen(false);
    setEditTargetId(null);
    setEditUserText("");
    setEditTurnInstructions("");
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
      setTurnInstructionsDraft("");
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
    setTurnInstructionsDraft("");
    syncedInstructionsSessionIdRef.current = activeSessionId;
  }, [activeSessionId, sessions]);

  useEffect(() => {
    if (!activeSessionId || activeSession?.mode !== "scene") {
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
    if (!activeSessionId || activeSession?.mode !== "scene") {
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
      setSessions((prev) => {
        const mapped = prev.map((item) =>
          item.id === updated.id ? updated : item,
        );
        if (showArchived || updated.status !== "archived") {
          return mapped.sort((a, b) =>
            b.updated_at.localeCompare(a.updated_at),
          );
        }
        // Keep the open archived session visible even when the filter hides archives.
        if (activeSessionIdRef.current === updated.id) {
          return mapped.sort((a, b) =>
            b.updated_at.localeCompare(a.updated_at),
          );
        }
        return mapped
          .filter((item) => item.id !== updated.id)
          .sort((a, b) => b.updated_at.localeCompare(a.updated_at));
      });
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
      if (activeSessionIdRef.current === sessionId) {
        const next = await listSimulationParticipants(sessionId);
        if (activeSessionIdRef.current === sessionId) {
          setParticipants(next);
        }
      }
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
    if (activeSession.mode !== "scene") {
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
    if (!canSendSimulationTurn(activeSession.mode, participants.length)) {
      setWorkspaceError(t("simulation.cast.needAtLeastOne"));
      return;
    }

    const sessionId = activeSessionId;
    const turnNotes = turnInstructionsDraft.trim();
    setSending(true);
    setWorkspaceError(null);
    setDraft("");
    setTurnInstructionsDraft("");
    try {
      const result = await simulationSendTurn({
        sessionId,
        userText: text,
        turnInstructions: turnNotes || null,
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
        setTurnInstructionsDraft(turnNotes);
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
    setEditUserText(draftValues.userText);
    setEditTurnInstructions(draftValues.turnInstructions);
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
    setEditTurnInstructions("");
  }

  async function handleSubmitEditResend(target: SimulationMessage) {
    if (!activeSessionId || !sessionWritable || turnBusy) {
      return;
    }
    const text = editUserText.trim();
    if (!text) {
      return;
    }
    const sessionId = activeSessionId;
    const notes = editTurnInstructions.trim();
    setEditResending(true);
    setWorkspaceError(null);
    try {
      const result = await simulationEditResendTurn({
        sessionId,
        assistantMessageId: target.id,
        userText: text,
        turnInstructions: notes || null,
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
        setEditTurnInstructions("");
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
    !canSendSimulationTurn(activeSession.mode, participants.length)
      ? t("simulation.cast.needAtLeastOne")
      : null;

  return (
    <div className="simulation-workspace">
      <header className="simulation-workspace__toolbar">
        <div className="simulation-workspace__toolbar-start">
          <button
            type="button"
            className="button--ghost button--sm simulation-workspace__back"
            onClick={onBack}
          >
            <Icon name="arrowLeft" size={14} />
            {t("simulation.workspace.back")}
          </button>
          <h2
            className="simulation-workspace__title"
            title={project.description || project.name}
          >
            {project.name}
          </h2>
          <span className="status-chip" data-status={project.status}>
            {formatProjectStatus(project.status)}
          </span>
          {project.description ? (
            <span
              className="simulation-workspace__meta"
              title={project.description}
            >
              {project.description}
            </span>
          ) : null}
        </div>
      </header>

      {listError ? (
        <p className="status status--error banner-error">{listError}</p>
      ) : null}
      {workspaceError ? (
        <p className="status status--error banner-error">{workspaceError}</p>
      ) : null}

      <WritingSplitLayout
        key={layoutEpoch}
        storageKey={SIMULATION_SPLIT_WIDTHS_KEY}
        defaultLeftPx={240}
        defaultRightPx={280}
        minLeftPx={180}
        minRightPx={220}
        minCenterPx={280}
        resizeLeftLabel={t("simulation.split.resizeSessions")}
        resizeRightLabel={t("simulation.split.resizeCast")}
        left={
        <aside className="panel panel--rail simulation-workspace__sessions">
          <div className="rail-toolbar">
            <h2 className="rail-title">{t("simulation.sessions.title")}</h2>
            <button
              type="button"
              className="button--primary"
              onClick={() => {
                setCreateError(null);
                setCreateOpen(true);
              }}
            >
              <Icon name="plus" size={14} />
              {t("simulation.sessions.new")}
            </button>
          </div>
          <label className="simulation-sessions__filter">
            <input
              type="checkbox"
              checked={showArchived}
              onChange={(event) => setShowArchived(event.target.checked)}
            />
            <span>{t("simulation.sessions.showArchived")}</span>
          </label>
          {loadingSessions ? (
            <p className="settings-note">{t("writing.projects.opening")}</p>
          ) : sessions.length === 0 ? (
            <p className="settings-note">{t("simulation.sessions.empty")}</p>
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
                        className="button--ghost"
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
                        className="button--ghost"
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
                        className="button--ghost"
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
                    const label = speakerLabel(
                      message,
                      participants,
                      t("simulation.messages.you"),
                      t("simulation.messages.director"),
                    );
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
                                regenerateTarget == null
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
                  <label className="field simulation-thread__director-field">
                    <span>{t("simulation.input.turnInstructions")}</span>
                    <textarea
                      rows={2}
                      value={editTurnInstructions}
                      placeholder={t(
                        "simulation.input.turnInstructionsPlaceholder",
                      )}
                      disabled={editResending}
                      onChange={(event) =>
                        setEditTurnInstructions(event.target.value)
                      }
                    />
                  </label>
                  <label className="field">
                    <span>{t("simulation.input.userLine")}</span>
                    <textarea
                      rows={3}
                      value={editUserText}
                      placeholder={t("simulation.input.placeholder")}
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
                  <label className="field simulation-thread__director-field">
                    <span>{t("simulation.input.turnInstructions")}</span>
                    <textarea
                      rows={2}
                      value={turnInstructionsDraft}
                      placeholder={t(
                        "simulation.input.turnInstructionsPlaceholder",
                      )}
                      disabled={turnBusy}
                      onChange={(event) =>
                        setTurnInstructionsDraft(event.target.value)
                      }
                    />
                    <span className="settings-note">
                      {t("simulation.input.turnInstructionsHint")}
                    </span>
                  </label>
                  <label className="field">
                    <span>{t("simulation.input.userLine")}</span>
                    <textarea
                      rows={3}
                      value={draft}
                      placeholder={t("simulation.input.placeholder")}
                      disabled={turnBusy}
                      onChange={(event) => setDraft(event.target.value)}
                      onKeyDown={(event) => {
                        if (
                          event.key === "Enter" &&
                          (event.ctrlKey || event.metaKey)
                        ) {
                          event.preventDefault();
                          void handleSend();
                        }
                      }}
                    />
                  </label>
                  <div className="simulation-thread__composer-actions">
                    {turnBusy ? (
                      <button type="button" onClick={() => void handleCancel()}>
                        {t("simulation.input.cancel")}
                      </button>
                    ) : null}
                    <button
                      type="button"
                      className="button--primary"
                      disabled={
                        turnBusy ||
                        draft.trim().length === 0 ||
                        !activeSession
                      }
                      onClick={() => void handleSend()}
                    >
                      {sending
                        ? t("simulation.input.sending")
                        : t("simulation.input.send")}
                    </button>
                  </div>
                  <p className="settings-note">
                    {t("simulation.input.cancelHint")}
                  </p>
                </div>
              )}
            </>
          )}
        </section>
        }
        right={
        <aside className="panel panel--detail simulation-workspace__cast">
          <div className="rail-toolbar">
            <h2 className="rail-title">{t("simulation.cast.title")}</h2>
            <button
              type="button"
              disabled={!sessionWritable || !canAddCast}
              onClick={() => setPickerOpen(true)}
            >
              <Icon name="plus" size={14} />
              {t("simulation.cast.add")}
            </button>
          </div>
          {castHint && !sessionArchived ? (
            <p className="settings-note">{castHint}</p>
          ) : null}
          {!activeSession ? (
            <EmptyState
              title={t("simulation.cast.emptySession.title")}
              description={t("simulation.cast.emptySession.description")}
            />
          ) : participants.length === 0 ? (
            <p className="settings-note">{t("simulation.cast.empty")}</p>
          ) : (
            <ul className="simulation-cast-list">
              {participants.map((participant) => {
                const summary = participantSummaryLine(participant);
                const sourceProject = participantSourceProject(participant);
                return (
                  <li key={participant.id} className="simulation-cast-card">
                    <div>
                      <strong>{participant.display_name}</strong>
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
          {activeSession ? (
            <div className="simulation-session-instructions">
              <h3>{t("simulation.sessionInstructions.title")}</h3>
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
            </div>
          ) : null}
          {activeSession?.mode === "scene" ? (
            <div className="simulation-scene-config">
              <h3>{t("simulation.sceneConfig.title")}</h3>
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

              <div className="settings-stack">
                <label className="field">
                  <span>{t("simulation.memory.mode")}</span>
                  <select
                    value={memoryModeDraft}
                    disabled={memoryModeBusy || !sessionWritable}
                    aria-label={t("simulation.memory.mode")}
                    onChange={(event) => {
                      const next = event.target.value;
                      if (isSimulationMemoryMode(next)) {
                        setMemoryModeDraft(next);
                      }
                    }}
                  >
                    <option value="inherit">
                      {t("simulation.memory.mode.inherit")}
                    </option>
                    <option value="auto">
                      {t("simulation.memory.mode.auto")}
                    </option>
                    <option value="hybrid">
                      {t("simulation.memory.mode.hybrid")}
                    </option>
                    <option value="off">
                      {t("simulation.memory.mode.off")}
                    </option>
                  </select>
                </label>
                <p className="settings-note">{t("simulation.memory.modeHint")}</p>
                {memoryModeError ? (
                  <p className="status status--error">{memoryModeError}</p>
                ) : null}
                {sessionWritable ? (
                  <button
                    type="button"
                    className="button--secondary"
                    disabled={
                      memoryModeBusy ||
                      memoryModeDraft ===
                        (activeSession.memory_mode ?? "inherit")
                    }
                    onClick={() => void handleSaveMemoryMode()}
                  >
                    {memoryModeBusy
                      ? t("common.saving")
                      : t("simulation.memory.saveMode")}
                  </button>
                ) : null}
              </div>

              <div className="settings-stack">
                <h3>{t("simulation.memory.title")}</h3>
                <label className="field">
                  <span>
                    <input
                      type="checkbox"
                      checked={includeInactiveTimeline}
                      disabled={memoriesBusy || candidatesBusy}
                      onChange={(event) =>
                        setIncludeInactiveTimeline(event.target.checked)
                      }
                    />{" "}
                    {t("simulation.memory.showInactive")}
                  </span>
                </label>
                {memoriesError ? (
                  <p className="status status--error">{memoriesError}</p>
                ) : null}

                {latestSourceExtraction?.status === "pending" ||
                latestSourceExtraction?.status === "running" ||
                (expectingExtraction && !latestSourceExtraction) ? (
                  <p className="settings-note">
                    {t("simulation.memory.extract.running")}
                  </p>
                ) : null}
                {latestSourceExtraction?.status === "completed" ? (
                  <p className="settings-note">
                    {t("simulation.memory.extract.completed", {
                      n: String(latestSourceExtraction.created_count),
                    })}
                  </p>
                ) : null}
                {latestSourceExtraction?.status === "failed" ? (
                  <div className="settings-stack">
                    <p className="status status--error">
                      {t("simulation.memory.extract.failed")}
                    </p>
                    {sessionWritable ? (
                      <button
                        type="button"
                        className="button--secondary"
                        disabled={extractRetryBusy || !memorySourceAssistant}
                        onClick={() => void handleRetryExtraction()}
                      >
                        {extractRetryBusy
                          ? t("common.saving")
                          : t("simulation.memory.extract.retry")}
                      </button>
                    ) : null}
                  </div>
                ) : null}

                <h4>{t("simulation.memory.candidatesTitle")}</h4>
                <p className="settings-note">
                  {t("simulation.memory.candidateHint")}
                  {memoryCandidates.length > 0
                    ? ` · ${t("simulation.memory.candidatesCount", {
                        n: String(memoryCandidates.length),
                      })}`
                    : ""}
                </p>
                {memoryCandidates.length === 0 && !candidatesBusy ? (
                  <p className="settings-note">
                    {t("simulation.memory.candidatesEmpty")}
                  </p>
                ) : (
                  <ul className="settings-stack">
                    {memoryCandidates.map((candidate) => (
                      <li key={candidate.id} className="settings-note">
                        {editingCandidateId === candidate.id ? (
                          <div className="settings-stack">
                            <label className="field">
                              <span>{t("simulation.memory.kind")}</span>
                              <select
                                value={editCandidateKind}
                                disabled={candidateActionBusy}
                                onChange={(event) => {
                                  const next = event.target.value;
                                  if (isSceneMemoryKind(next)) {
                                    setEditCandidateKind(next);
                                  }
                                }}
                              >
                                {SCENE_MEMORY_KINDS.map((kind) => (
                                  <option key={kind} value={kind}>
                                    {t(sceneMemoryKindLabelKey(kind))}
                                  </option>
                                ))}
                              </select>
                            </label>
                            <label className="field">
                              <span>{t("simulation.memory.content")}</span>
                              <textarea
                                rows={3}
                                value={editCandidateContent}
                                disabled={candidateActionBusy}
                                onChange={(event) =>
                                  setEditCandidateContent(event.target.value)
                                }
                              />
                            </label>
                            <label className="field">
                              <span>
                                {t("simulation.memory.subjectOptional")}
                              </span>
                              <input
                                type="text"
                                value={editCandidateSubject}
                                disabled={candidateActionBusy}
                                onChange={(event) =>
                                  setEditCandidateSubject(event.target.value)
                                }
                              />
                            </label>
                            <div className="dialog__actions">
                              <button
                                type="button"
                                className="button--secondary"
                                disabled={candidateActionBusy}
                                onClick={handleCancelEditCandidate}
                              >
                                {t("simulation.memory.cancelEdit")}
                              </button>
                              <button
                                type="button"
                                className="button--primary"
                                disabled={
                                  candidateActionBusy ||
                                  editCandidateContent.trim().length === 0
                                }
                                onClick={() =>
                                  void handleConfirmCandidate(
                                    candidate.id,
                                    true,
                                  )
                                }
                              >
                                {candidateActionBusy
                                  ? t("common.saving")
                                  : t("simulation.memory.confirmEdit")}
                              </button>
                            </div>
                          </div>
                        ) : (
                          <>
                            <div>
                              <strong>
                                {t(sceneMemoryKindLabelKey(candidate.kind))}
                              </strong>
                              {candidate.subject
                                ? ` · ${candidate.subject}`
                                : ""}
                            </div>
                            <div>{candidate.draft_content}</div>
                            <div>
                              {candidate.source_version_index != null
                                ? t("simulation.memory.sourceVersion", {
                                    n: String(candidate.source_version_index),
                                  })
                                : t("simulation.memory.sourceUnknown")}
                              {" · "}
                              {candidate.on_active_timeline
                                ? t("simulation.memory.onTimeline")
                                : t("simulation.memory.offTimeline")}
                            </div>
                            {sessionWritable ? (
                              <div className="dialog__actions">
                                <button
                                  type="button"
                                  className="button--primary"
                                  disabled={
                                    candidateActionBusy ||
                                    memoriesBusy ||
                                    createMemoryBusy
                                  }
                                  onClick={() =>
                                    void handleConfirmCandidate(
                                      candidate.id,
                                      false,
                                    )
                                  }
                                >
                                  {t("simulation.memory.confirm")}
                                </button>
                                <button
                                  type="button"
                                  className="button--secondary"
                                  disabled={
                                    candidateActionBusy ||
                                    memoriesBusy ||
                                    createMemoryBusy
                                  }
                                  onClick={() =>
                                    handleStartEditCandidate(candidate)
                                  }
                                >
                                  {t("simulation.memory.edit")}
                                </button>
                                <button
                                  type="button"
                                  className="button--ghost"
                                  disabled={
                                    candidateActionBusy ||
                                    memoriesBusy ||
                                    createMemoryBusy
                                  }
                                  onClick={() =>
                                    void handleDismissCandidate(candidate.id)
                                  }
                                >
                                  {t("simulation.memory.dismiss")}
                                </button>
                              </div>
                            ) : null}
                          </>
                        )}
                      </li>
                    ))}
                  </ul>
                )}

                <h4>{t("simulation.memory.confirmedTitle")}</h4>
                {sceneMemories.length === 0 && !memoriesBusy ? (
                  <p className="settings-note">{t("simulation.memory.empty")}</p>
                ) : (
                  <ul className="settings-stack">
                    {sceneMemories.map((memory) => (
                      <li key={memory.id} className="settings-note">
                        {editingMemoryId === memory.id ? (
                          <div className="settings-stack">
                            <label className="field">
                              <span>{t("simulation.memory.kind")}</span>
                              <select
                                value={editMemoryKind}
                                disabled={editMemoryBusy}
                                onChange={(event) => {
                                  const next = event.target.value;
                                  if (isSceneMemoryKind(next)) {
                                    setEditMemoryKind(next);
                                  }
                                }}
                              >
                                {SCENE_MEMORY_KINDS.map((kind) => (
                                  <option key={kind} value={kind}>
                                    {t(sceneMemoryKindLabelKey(kind))}
                                  </option>
                                ))}
                              </select>
                            </label>
                            <label className="field">
                              <span>{t("simulation.memory.content")}</span>
                              <textarea
                                rows={3}
                                value={editMemoryContent}
                                disabled={editMemoryBusy}
                                onChange={(event) =>
                                  setEditMemoryContent(event.target.value)
                                }
                              />
                            </label>
                            <label className="field">
                              <span>{t("simulation.memory.subjectOptional")}</span>
                              <input
                                type="text"
                                value={editMemorySubject}
                                disabled={editMemoryBusy}
                                onChange={(event) =>
                                  setEditMemorySubject(event.target.value)
                                }
                              />
                            </label>
                            <div className="dialog__actions">
                              <button
                                type="button"
                                className="button--secondary"
                                disabled={editMemoryBusy}
                                onClick={handleCancelEditMemory}
                              >
                                {t("simulation.memory.cancelEdit")}
                              </button>
                              <button
                                type="button"
                                className="button--primary"
                                disabled={
                                  editMemoryBusy ||
                                  editMemoryContent.trim().length === 0
                                }
                                onClick={() => void handleSaveEditMemory()}
                              >
                                {editMemoryBusy
                                  ? t("common.saving")
                                  : t("simulation.memory.save")}
                              </button>
                            </div>
                          </div>
                        ) : (
                          <>
                            <div>
                              <strong>{t(sceneMemoryKindLabelKey(memory.kind))}</strong>
                              {memory.subject ? ` · ${memory.subject}` : ""}
                              {` · ${t(sceneMemoryOriginLabelKey(memory.origin))}`}
                            </div>
                            <div>{memory.content}</div>
                            <div>
                              {memory.source_version_index != null
                                ? t("simulation.memory.sourceVersion", {
                                    n: String(memory.source_version_index),
                                  })
                                : t("simulation.memory.sourceUnknown")}
                              {" · "}
                              {memory.on_active_timeline
                                ? t("simulation.memory.onTimeline")
                                : t("simulation.memory.offTimeline")}
                            </div>
                            {sessionWritable ? (
                              <div className="dialog__actions">
                                <button
                                  type="button"
                                  className="button--secondary"
                                  disabled={
                                    createMemoryBusy ||
                                    editMemoryBusy ||
                                    memoriesBusy
                                  }
                                  onClick={() => handleStartEditMemory(memory)}
                                >
                                  {t("simulation.memory.edit")}
                                </button>
                                <button
                                  type="button"
                                  className="button--ghost"
                                  disabled={
                                    createMemoryBusy ||
                                    editMemoryBusy ||
                                    memoriesBusy
                                  }
                                  onClick={() =>
                                    setConfirm({
                                      kind: "delete-memory",
                                      memoryId: memory.id,
                                    })
                                  }
                                >
                                  {t("simulation.memory.delete")}
                                </button>
                              </div>
                            ) : null}
                          </>
                        )}
                      </li>
                    ))}
                  </ul>
                )}

                {sessionWritable ? (
                  <div className="settings-stack">
                    <label className="field">
                      <span>{t("simulation.memory.kind")}</span>
                      <select
                        value={createMemoryKind}
                        disabled={createMemoryBusy || !memorySourceAssistant}
                        onChange={(event) => {
                          const next = event.target.value;
                          if (isSceneMemoryKind(next)) {
                            setCreateMemoryKind(next);
                          }
                        }}
                      >
                        {SCENE_MEMORY_KINDS.map((kind) => (
                          <option key={kind} value={kind}>
                            {t(sceneMemoryKindLabelKey(kind))}
                          </option>
                        ))}
                      </select>
                    </label>
                    <label className="field">
                      <span>{t("simulation.memory.content")}</span>
                      <textarea
                        rows={3}
                        value={createMemoryContent}
                        disabled={createMemoryBusy || !memorySourceAssistant}
                        onChange={(event) =>
                          setCreateMemoryContent(event.target.value)
                        }
                      />
                    </label>
                    <label className="field">
                      <span>{t("simulation.memory.subjectOptional")}</span>
                      <input
                        type="text"
                        value={createMemorySubject}
                        disabled={createMemoryBusy || !memorySourceAssistant}
                        onChange={(event) =>
                          setCreateMemorySubject(event.target.value)
                        }
                      />
                    </label>
                    {!memorySourceAssistant ? (
                      <p className="settings-note">
                        {t("simulation.memory.createHint")}
                      </p>
                    ) : null}
                    <button
                      type="button"
                      className="button--secondary"
                      disabled={
                        createMemoryBusy ||
                        !memorySourceAssistant ||
                        createMemoryContent.trim().length === 0
                      }
                      onClick={() => void handleCreateSceneMemory()}
                    >
                      {createMemoryBusy
                        ? t("common.saving")
                        : t("simulation.memory.create")}
                    </button>
                  </div>
                ) : null}
              </div>
            </div>
          ) : activeSession?.scene_brief.trim() ? (
            <div className="simulation-scene-brief">
              <h3>{t("simulation.create.sceneBrief")}</h3>
              <p>{activeSession.scene_brief}</p>
            </div>
          ) : null}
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
