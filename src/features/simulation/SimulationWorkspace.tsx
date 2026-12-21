import { useCallback, useEffect, useId, useMemo, useRef, useState } from "react";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { Icon } from "../../components/Icon";
import { useT } from "../../i18n";
import {
  archiveSimulationSession,
  createSimulationParticipant,
  createSimulationSession,
  deleteSimulationParticipant,
  deleteSimulationSession,
  getSimulationSession,
  listSimulationMessages,
  listSimulationParticipants,
  listSimulationSessions,
  refreshSimulationParticipant,
  simulationCancelTurn,
  simulationContinueTurn,
  simulationEditResendTurn,
  simulationRegenerateTurn,
  simulationSetActiveVersion,
  simulationSendTurn,
  unarchiveSimulationSession,
  updateSimulationSession,
} from "../../services/simulation";
import type { Project } from "../../types/project";
import type {
  SceneConfig,
  SimulationContextUsage,
  SimulationMessage,
  SimulationParticipant,
  SimulationSession,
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
  | { kind: "delete-session"; session: SimulationSession };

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
    setTurnInstructionsDraft("");
    syncedInstructionsSessionIdRef.current = activeSessionId;
  }, [activeSessionId, sessions]);

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ block: "end" });
  }, [messages, sending]);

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
    } catch (error) {
      setSceneConfigError(t(simulationErrorMessageKey(error)));
    } finally {
      setSceneConfigBusy(false);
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
        <button
          type="button"
          className="button--ghost simulation-workspace__back"
          onClick={onBack}
        >
          <Icon name="sidebar" size={16} />
          {t("simulation.workspace.back")}
        </button>
        <div className="simulation-workspace__heading">
          <h1 className="simulation-workspace__title">{project.name}</h1>
          <p className="simulation-workspace__meta">
            {t("simulation.workspace.title")}
          </p>
        </div>
      </header>

      {listError ? (
        <p className="status status--error banner-error">{listError}</p>
      ) : null}
      {workspaceError ? (
        <p className="status status--error banner-error">{workspaceError}</p>
      ) : null}

      <div className="simulation-workspace__body">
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

        <section className="panel panel--editor simulation-workspace__thread">
          {!activeSession ? (
            <p className="settings-note simulation-workspace__empty">
              {t("simulation.messages.selectSession")}
            </p>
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
            <p className="settings-note">
              {t("simulation.messages.selectSession")}
            </p>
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
            </div>
          ) : activeSession?.scene_brief.trim() ? (
            <div className="simulation-scene-brief">
              <h3>{t("simulation.create.sceneBrief")}</h3>
              <p>{activeSession.scene_brief}</p>
            </div>
          ) : null}
        </aside>
      </div>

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
    </div>
  );
}
