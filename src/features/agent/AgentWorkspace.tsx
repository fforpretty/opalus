import {
  forwardRef,
  useEffect,
  useImperativeHandle,
  useRef,
  useState,
  type ClipboardEvent,
  type FormEvent,
  type KeyboardEvent,
} from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { Icon } from "../../components/Icon";
import { TextEditContextMenu } from "../../components/TextEditContextMenu";
import { VoiceDictationButton } from "../voice/VoiceDictationButton";
import { joinDictationText } from "../voice/useVoiceDictation";
import { useT } from "../../i18n";
import { getAgentAllowRelationshipWrites } from "../../preferences/agentRelationshipsStore";
import { listAiProviderConfigs } from "../../services/aiProviders";
import { AppError } from "../../services/errors";
import {
  agentCancelTask,
  agentConfirmProposal,
  agentCreateSession,
  agentDeleteSession,
  agentEnsureSession,
  agentGetSession,
  agentGetTaskSnapshot,
  agentKeepChanges,
  agentListSessions,
  agentListUndoable,
  agentNotifyRestoreSucceeded,
  agentRejectProposal,
  agentRewindSession,
  agentStartTask,
  agentUndoChange,
  agentUndoTaskChanges,
} from "../../services/agentRuntime";
import {
  agentDiscardStagedImage,
  agentGetStagedImage,
  agentStageImage,
  agentStageImageFromPath,
  journalImageDataUrl,
  MAX_AGENT_STAGED_IMAGES,
  type StagedAgentImageView,
} from "../../services/agentImages";
import {
  importDiscard,
  importParsePath,
  importParseText,
  type StagedImportView,
} from "../../services/importText";
import { fileToBase64 } from "../../services/mediaAssets";
import { isAllowedImageFile } from "../writing/mediaUpload";
import type {
  AgentAppliedChange,
  AgentJournalImage,
  AgentJournalEntry,
  AgentProposalView,
  AgentSessionSummary,
  AgentTaskSnapshot,
} from "../../types/agent";
import { canSubmitAskAi } from "../ai/projectAskAi";
import { noteActivity } from "../writing/writingFocusTracker";
import {
  clearAllBriefAttaches,
  clearBriefAttaches,
  getBriefAttaches,
  MAX_AGENT_BRIEF_ATTACHES,
  removeBriefAttach,
  resolveFocusedBriefsForSubmit,
  subscribeBriefAttaches,
  tryAttachStoryBrief,
  type AgentBriefAttach,
} from "./agentBriefAttach";
import {
  clearAllChapterAttaches,
  clearChapterAttaches,
  getChapterAttaches,
  resolveFocusedChaptersForSubmit,
  MAX_AGENT_CHAPTER_ATTACHES,
  removeChapterAttach,
  removeChapterAttachEverywhere,
  subscribeChapterAttaches,
  tryAttachChapter,
  type AgentChapterAttach,
} from "./agentChapterAttach";
import { messageImpliesOpenDocumentContext } from "./agentImplicitContext";
import {
  clearAllKnowledgeAttaches,
  clearKnowledgeAttaches,
  getKnowledgeAttaches,
  MAX_AGENT_KNOWLEDGE_ATTACHES,
  removeKnowledgeAttach,
  removeKnowledgeAttachEverywhere,
  resolveFocusedEntriesForSubmit,
  subscribeKnowledgeAttaches,
  tryAttachKnowledgeEntry,
  type AgentKnowledgeAttach,
} from "./agentKnowledgeAttach";
import {
  clearAllScratchAttaches,
  clearScratchAttaches,
  getScratchAttaches,
  MAX_AGENT_SCRATCH_ATTACHES,
  removeScratchAttach,
  resolveFocusedScratchNotesForSubmit,
  subscribeScratchAttaches,
  tryAttachScratchNote,
  type AgentScratchAttach,
} from "./agentScratchAttach";
import { requestScratchBriefFocus } from "../scratchBrief/scratchBriefPanelStore";
import {
  clearAllTextAttaches,
  clearTextAttaches,
  formatTextAttachesForPrompt,
  getTextAttaches,
  MAX_AGENT_TEXT_ATTACHES,
  removeTextAttach,
  subscribeTextAttaches,
  tryAttachText,
  type AgentTextAttach,
} from "./agentTextAttach";
import { notifyAgentDataChanged } from "./agentDataChanged";
import { collectAgentUiNavIntents } from "./agentNavFromJournal";
import {
  displayUserJournalText,
  isMutatingToolId,
} from "./agentTranscriptDisplay";
import { isRewindableUserJournalIndex } from "./agentRewindWindow";
import {
  detailFromAgentSnapshot,
  snapshotNeedsUiRefresh,
} from "./agentWriteNotify";
import { AgentGlobalTranscript } from "./AgentGlobalTranscript";
import { AgentSessionList } from "./AgentSessionList";

const AGENT_PASTE_ATTACH_MIN_CHARS = 500;
const ACTIVE_SESSION_KEY = "virelai.agent.activeSessionId";

export type AgentWorkspaceHandle = {
  focusInput: () => void;
  attachChapter: (chapter: AgentChapterAttach) => boolean;
  attachKnowledgeEntry: (entry: AgentKnowledgeAttach) => boolean;
  attachScratchNote: (note: AgentScratchAttach) => boolean;
  attachStoryBrief: (brief: AgentBriefAttach) => boolean;
  attachTextSelection: (input: {
    text: string;
    sourceLabel: string;
    projectId?: string;
    chapterId?: string;
  }) => boolean;
};

type AgentWorkspaceProps = {
  /** App-owned: bumps after Restore success. */
  restoreGeneration?: number;
  /** Currently open Writing chapter, if any. */
  currentWritingChapter?: AgentChapterAttach | null;
  /** Currently open Knowledge entry, if any. */
  currentKnowledgeEntry?: AgentKnowledgeAttach | null;
  /** Currently selected scratch note in the docked panel, if any. */
  currentScratchNote?: AgentScratchAttach | null;
  /** Currently selected story brief in the docked panel, if any. */
  currentStoryBrief?: AgentBriefAttach | null;
  /** Optional Agent-bound project for focus attribution (may be null). */
  boundProjectId?: string | null;
  onOpenWritingProject: (projectId: string) => Promise<boolean>;
  onOpenChapter: (projectId: string, chapterId: string) => Promise<boolean>;
  onOpenKnowledgeEntry: (
    projectId: string,
    entryId: string,
  ) => Promise<boolean>;
  onOpenSimulationSession: (
    projectId: string,
    sessionId: string,
  ) => Promise<boolean>;
};

export const AgentWorkspace = forwardRef<
  AgentWorkspaceHandle,
  AgentWorkspaceProps
>(function AgentWorkspace(
  {
    restoreGeneration = 0,
    currentWritingChapter = null,
    currentKnowledgeEntry = null,
    currentScratchNote = null,
    currentStoryBrief = null,
    boundProjectId = null,
    onOpenWritingProject,
    onOpenChapter,
    onOpenKnowledgeEntry,
    onOpenSimulationSession,
  },
  ref,
) {
  const t = useT();
  const inputRef = useRef<HTMLTextAreaElement>(null);
  const bodyRef = useRef<HTMLDivElement>(null);
  const askRequestIdRef = useRef(0);
  const activeSessionIdRef = useRef<string | null>(null);
  const queryRef = useRef("");
  const boundProjectIdRef = useRef<string | null>(boundProjectId);
  const handledNavCallIdsRef = useRef<Set<string>>(new Set());
  const onOpenWritingProjectRef = useRef(onOpenWritingProject);
  const onOpenChapterRef = useRef(onOpenChapter);
  const onOpenKnowledgeEntryRef = useRef(onOpenKnowledgeEntry);
  const onOpenSimulationSessionRef = useRef(onOpenSimulationSession);
  onOpenWritingProjectRef.current = onOpenWritingProject;
  onOpenChapterRef.current = onOpenChapter;
  onOpenKnowledgeEntryRef.current = onOpenKnowledgeEntry;
  onOpenSimulationSessionRef.current = onOpenSimulationSession;

  const [sessions, setSessions] = useState<AgentSessionSummary[]>([]);
  const [activeSessionId, setActiveSessionId] = useState<string | null>(null);
  const [sessionBusy, setSessionBusy] = useState(false);
  const [transcriptEntries, setTranscriptEntries] = useState<
    AgentJournalEntry[]
  >([]);
  const [query, setQuery] = useState("");
  const [askLoading, setAskLoading] = useState(false);
  const [askError, setAskError] = useState<unknown | null>(null);
  const [toolsSupported, setToolsSupported] = useState(false);
  const [pendingProposal, setPendingProposal] =
    useState<AgentProposalView | null>(null);
  const [proposalBusy, setProposalBusy] = useState(false);
  const [proposalError, setProposalError] = useState<string | null>(null);
  const [reviewChanges, setReviewChanges] = useState<AgentAppliedChange[]>([]);
  const [reviewBusy, setReviewBusy] = useState(false);
  const [reviewError, setReviewError] = useState<string | null>(null);
  const [stagedImport, setStagedImport] = useState<StagedImportView | null>(
    null,
  );
  const [stagedImages, setStagedImages] = useState<
    Array<
      StagedAgentImageView & { previewUrl?: string; dataBase64?: string }
    >
  >([]);
  const [imageAttachError, setImageAttachError] = useState<string | null>(null);
  const [voiceError, setVoiceError] = useState<string | null>(null);
  const [importAttachBusy, setImportAttachBusy] = useState(false);
  const stagedImagesRef = useRef(stagedImages);
  stagedImagesRef.current = stagedImages;
  const [clearConfirmOpen, setClearConfirmOpen] = useState(false);
  const [clearBusy, setClearBusy] = useState(false);
  const [rewindPending, setRewindPending] = useState<
    | { kind: "restore"; journalIndex: number }
    | { kind: "edit_resubmit"; journalIndex: number; text: string }
    | null
  >(null);
  const [rewindBusy, setRewindBusy] = useState(false);
  const [chapterAttaches, setChapterAttaches] = useState<AgentChapterAttach[]>(
    [],
  );
  const [chapterAttachError, setChapterAttachError] = useState<string | null>(
    null,
  );
  const [knowledgeAttaches, setKnowledgeAttaches] = useState<
    AgentKnowledgeAttach[]
  >([]);
  const [knowledgeAttachError, setKnowledgeAttachError] = useState<
    string | null
  >(null);
  const [scratchAttaches, setScratchAttaches] = useState<AgentScratchAttach[]>(
    [],
  );
  const [scratchAttachError, setScratchAttachError] = useState<string | null>(
    null,
  );
  const [briefAttaches, setBriefAttaches] = useState<AgentBriefAttach[]>([]);
  const [briefAttachError, setBriefAttachError] = useState<string | null>(null);
  const [textAttaches, setTextAttaches] = useState<AgentTextAttach[]>([]);
  const [textAttachError, setTextAttachError] = useState<string | null>(null);
  const [rewindNotice, setRewindNotice] = useState<string | null>(null);

  activeSessionIdRef.current = activeSessionId;
  queryRef.current = query;
  boundProjectIdRef.current = boundProjectId;

  function applyAttachResult(
    result: ReturnType<typeof tryAttachChapter>,
  ): boolean {
    setChapterAttaches(result.attaches);
    if (result.ok) {
      setChapterAttachError(null);
      return true;
    }
    if (result.reason === "max") {
      setChapterAttachError(
        t("agent.chapterAttach.max", {
          max: String(MAX_AGENT_CHAPTER_ATTACHES),
        }),
      );
    } else if (result.reason === "duplicate") {
      setChapterAttachError(t("agent.chapterAttach.duplicate"));
    }
    return false;
  }

  function applyTextAttachResult(
    result: ReturnType<typeof tryAttachText>,
  ): boolean {
    setTextAttaches(result.attaches);
    if (result.ok) {
      setTextAttachError(null);
      return true;
    }
    if (result.reason === "max") {
      setTextAttachError(
        t("agent.selection.max", { max: String(MAX_AGENT_TEXT_ATTACHES) }),
      );
    } else if (result.reason === "duplicate") {
      setTextAttachError(t("agent.selection.duplicate"));
    } else if (result.reason === "empty") {
      setTextAttachError(t("agent.selection.empty"));
    }
    return false;
  }

  function attachChapterToActive(chapter: AgentChapterAttach): boolean {
    const sessionId = activeSessionIdRef.current;
    if (!sessionId) {
      return false;
    }
    return applyAttachResult(tryAttachChapter(sessionId, chapter));
  }

  function applyKnowledgeAttachResult(
    result: ReturnType<typeof tryAttachKnowledgeEntry>,
  ): boolean {
    setKnowledgeAttaches(result.attaches);
    if (result.ok) {
      setKnowledgeAttachError(null);
      return true;
    }
    if (result.reason === "max") {
      setKnowledgeAttachError(
        t("agent.knowledgeAttach.max", {
          max: String(MAX_AGENT_KNOWLEDGE_ATTACHES),
        }),
      );
    } else if (result.reason === "duplicate") {
      setKnowledgeAttachError(t("agent.knowledgeAttach.duplicate"));
    }
    return false;
  }

  function attachKnowledgeToActive(entry: AgentKnowledgeAttach): boolean {
    const sessionId = activeSessionIdRef.current;
    if (!sessionId) {
      return false;
    }
    return applyKnowledgeAttachResult(tryAttachKnowledgeEntry(sessionId, entry));
  }

  function applyScratchAttachResult(
    result: ReturnType<typeof tryAttachScratchNote>,
  ): boolean {
    setScratchAttaches(result.attaches);
    if (result.ok) {
      setScratchAttachError(null);
      return true;
    }
    if (result.reason === "max") {
      setScratchAttachError(
        t("agent.scratchAttach.max", {
          max: String(MAX_AGENT_SCRATCH_ATTACHES),
        }),
      );
    } else if (result.reason === "duplicate") {
      setScratchAttachError(t("agent.scratchAttach.duplicate"));
    }
    return false;
  }

  function attachScratchToActive(note: AgentScratchAttach): boolean {
    const sessionId = activeSessionIdRef.current;
    if (!sessionId) {
      return false;
    }
    return applyScratchAttachResult(tryAttachScratchNote(sessionId, note));
  }

  function applyBriefAttachResult(
    result: ReturnType<typeof tryAttachStoryBrief>,
  ): boolean {
    setBriefAttaches(result.attaches);
    if (result.ok) {
      setBriefAttachError(null);
      return true;
    }
    if (result.reason === "max") {
      setBriefAttachError(
        t("agent.briefAttach.max", {
          max: String(MAX_AGENT_BRIEF_ATTACHES),
        }),
      );
    } else if (result.reason === "duplicate") {
      setBriefAttachError(t("agent.briefAttach.duplicate"));
    }
    return false;
  }

  function attachBriefToActive(brief: AgentBriefAttach): boolean {
    const sessionId = activeSessionIdRef.current;
    if (!sessionId) {
      return false;
    }
    return applyBriefAttachResult(tryAttachStoryBrief(sessionId, brief));
  }

  function attachTextToActive(input: {
    text: string;
    sourceLabel: string;
    projectId?: string;
    chapterId?: string;
  }): boolean {
    const sessionId = activeSessionIdRef.current;
    if (!sessionId) {
      return false;
    }
    return applyTextAttachResult(tryAttachText(sessionId, input));
  }

  function fileExtension(path: string): string {
    const base = path.replace(/\\/g, "/").split("/").pop() ?? "";
    const dot = base.lastIndexOf(".");
    return dot >= 0 ? base.slice(dot + 1).toLowerCase() : "";
  }

  function isAgentImagePath(path: string): boolean {
    return ["png", "jpg", "jpeg", "webp", "gif"].includes(fileExtension(path));
  }

  function isAgentImportPath(path: string): boolean {
    return ["txt", "md", "markdown", "docx", "pdf"].includes(
      fileExtension(path),
    );
  }

  async function stageImageFromPath(path: string): Promise<boolean> {
    if (stagedImagesRef.current.length >= MAX_AGENT_STAGED_IMAGES) {
      setImageAttachError(t("agent.image.maxReached"));
      return false;
    }
    try {
      const view = await agentStageImageFromPath(path);
      const payload = await agentGetStagedImage(view.id);
      setStagedImages((prev) => [
        ...prev,
        {
          ...view,
          previewUrl: journalImageDataUrl(payload),
          dataBase64: payload.data_base64,
        },
      ]);
      return true;
    } catch {
      setImageAttachError(t("agent.image.stageFailed"));
      return false;
    }
  }

  async function stageImageFile(file: File): Promise<boolean> {
    if (stagedImagesRef.current.length >= MAX_AGENT_STAGED_IMAGES) {
      setImageAttachError(t("agent.image.maxReached"));
      return false;
    }
    if (!isAllowedImageFile(file)) {
      setImageAttachError(t("agent.image.unsupported"));
      return false;
    }
    const mime = file.type || "image/png";
    const dataBase64 = await fileToBase64(file);
    const view = await agentStageImage({
      dataBase64,
      mime,
      label: file.name || "image",
    });
    const previewUrl = URL.createObjectURL(file);
    setStagedImages((prev) => [
      ...prev,
      { ...view, previewUrl, dataBase64 },
    ]);
    setImageAttachError(null);
    return true;
  }

  /** One paperclip: documents for import staging, images for vision staging. */
  async function attachComposerFiles(): Promise<void> {
    setImportAttachBusy(true);
    setImageAttachError(null);
    try {
      const selected = await open({
        multiple: true,
        filters: [
          {
            name: t("agent.import.attachFilter"),
            extensions: [
              "txt",
              "md",
              "markdown",
              "docx",
              "pdf",
              "png",
              "jpg",
              "jpeg",
              "webp",
              "gif",
            ],
          },
        ],
      });
      if (selected === null) {
        return;
      }
      const paths = (Array.isArray(selected) ? selected : [selected]).filter(
        (path): path is string => typeof path === "string" && path.length > 0,
      );
      let importPath: string | null = null;
      let imagesAdded = 0;
      for (const path of paths) {
        if (isAgentImagePath(path)) {
          if (
            stagedImagesRef.current.length + imagesAdded >=
            MAX_AGENT_STAGED_IMAGES
          ) {
            setImageAttachError(t("agent.image.maxReached"));
            continue;
          }
          if (await stageImageFromPath(path)) {
            imagesAdded += 1;
          }
        } else if (isAgentImportPath(path)) {
          importPath = path;
        }
      }
      if (importPath) {
        if (stagedImport) {
          void importDiscard(stagedImport.id).catch(() => undefined);
        }
        try {
          const view = await importParsePath(importPath);
          setStagedImport(view);
        } catch {
          setAskError(
            new AppError("VALIDATION", t("writing.import.parseFailed")),
          );
        }
      }
      if (imagesAdded > 0) {
        setImageAttachError(null);
      }
    } catch {
      setAskError(
        new AppError("VALIDATION", t("writing.import.parseFailed")),
      );
    } finally {
      setImportAttachBusy(false);
    }
  }

  function revokeStagedPreview(url: string | undefined) {
    if (url?.startsWith("blob:")) {
      URL.revokeObjectURL(url);
    }
  }

  function removeStagedImage(id: string) {
    setStagedImages((prev) => {
      const target = prev.find((item) => item.id === id);
      revokeStagedPreview(target?.previewUrl);
      return prev.filter((item) => item.id !== id);
    });
    void agentDiscardStagedImage(id).catch(() => undefined);
    setImageAttachError(null);
  }

  function clearStagedImagesLocal() {
    for (const item of stagedImagesRef.current) {
      revokeStagedPreview(item.previewUrl);
    }
    stagedImagesRef.current = [];
    setStagedImages([]);
    setImageAttachError(null);
  }

  /** Re-stage journal images into the composer after a chat rewind. */
  async function restageRewoundImages(
    images: AgentJournalImage[],
  ): Promise<void> {
    clearStagedImagesLocal();
    if (images.length === 0) {
      return;
    }
    const next: Array<
      StagedAgentImageView & { previewUrl?: string; dataBase64?: string }
    > = [];
    for (const image of images.slice(0, MAX_AGENT_STAGED_IMAGES)) {
      const dataBase64 = image.data_base64?.trim() ?? "";
      const mime = image.mime?.trim() || "image/png";
      if (!dataBase64) {
        continue;
      }
      try {
        const view = await agentStageImage({
          dataBase64,
          mime,
          label: image.label || "image",
        });
        next.push({
          ...view,
          previewUrl: journalImageDataUrl({ mime, data_base64: dataBase64 }),
          dataBase64,
        });
      } catch {
        setImageAttachError(t("agent.image.stageFailed"));
      }
    }
    stagedImagesRef.current = next;
    setStagedImages(next);
  }

  function withSessionAttach(run: () => boolean): boolean {
    if (activeSessionIdRef.current) {
      const ok = run();
      if (ok) {
        window.requestAnimationFrame(() => inputRef.current?.focus());
      }
      return ok;
    }
    void (async () => {
      try {
        await refreshSessions();
      } catch {
        return;
      }
      const ok = run();
      if (ok) {
        window.requestAnimationFrame(() => inputRef.current?.focus());
      }
    })();
    return true;
  }

  useImperativeHandle(ref, () => ({
    focusInput: () => inputRef.current?.focus(),
    attachChapter: (chapter) =>
      withSessionAttach(() => attachChapterToActive(chapter)),
    attachKnowledgeEntry: (entry) =>
      withSessionAttach(() => attachKnowledgeToActive(entry)),
    attachScratchNote: (note) =>
      withSessionAttach(() => attachScratchToActive(note)),
    attachStoryBrief: (brief) =>
      withSessionAttach(() => attachBriefToActive(brief)),
    attachTextSelection: (input) =>
      withSessionAttach(() => attachTextToActive(input)),
  }));

  useEffect(() => {
    const sync = () => {
      const sessionId = activeSessionIdRef.current;
      setChapterAttaches(sessionId ? getChapterAttaches(sessionId) : []);
      setKnowledgeAttaches(sessionId ? getKnowledgeAttaches(sessionId) : []);
      setScratchAttaches(sessionId ? getScratchAttaches(sessionId) : []);
      setBriefAttaches(sessionId ? getBriefAttaches(sessionId) : []);
      setTextAttaches(sessionId ? getTextAttaches(sessionId) : []);
    };
    sync();
    const unsubChapters = subscribeChapterAttaches(sync);
    const unsubKnowledge = subscribeKnowledgeAttaches(sync);
    const unsubScratch = subscribeScratchAttaches(sync);
    const unsubBrief = subscribeBriefAttaches(sync);
    const unsubText = subscribeTextAttaches(sync);
    return () => {
      unsubChapters();
      unsubKnowledge();
      unsubScratch();
      unsubBrief();
      unsubText();
    };
  }, [activeSessionId]);

  useEffect(() => {
    const el = bodyRef.current;
    if (!el) {
      return;
    }
    el.scrollTop = el.scrollHeight;
  }, [transcriptEntries, pendingProposal, askLoading, proposalBusy]);

  useEffect(() => {
    void (async () => {
      try {
        const configs = await listAiProviderConfigs();
        setToolsSupported(configs.some((c) => c.enabled && c.supports_tools));
      } catch {
        setToolsSupported(false);
      }
    })();
  }, []);

  async function refreshSessions(preferId?: string | null) {
    let list = await agentListSessions();
    if (list.length === 0) {
      const ensured = await agentEnsureSession();
      list = await agentListSessions();
      const id = preferId && list.some((s) => s.id === preferId) ? preferId : ensured.id;
      setSessions(list);
      await selectSession(id);
      return;
    }
    setSessions(list);
    const stored =
      preferId ??
      (typeof localStorage !== "undefined"
        ? localStorage.getItem(ACTIVE_SESSION_KEY)
        : null);
    const next =
      (stored && list.some((s) => s.id === stored) ? stored : null) ??
      list[0]?.id ??
      null;
    if (next) {
      await selectSession(next);
    }
  }

  async function selectSession(sessionId: string) {
    setSessionBusy(true);
    try {
      const session = await agentGetSession(sessionId);
      setActiveSessionId(sessionId);
      try {
        localStorage.setItem(ACTIVE_SESSION_KEY, sessionId);
      } catch {
        // ignore
      }
      setTranscriptEntries(session?.journal ?? []);
      setProposalError(null);
      setReviewError(null);
      setAskError(null);
      setQuery("");
      // DANGER proposals live in memory only; re-attach if still paused.
      // Review strip must follow the undo ledger (Keep/Undo), not a stale
      // in-memory task snapshot that still lists dismissed “applied” rows.
      try {
        const snap = await agentGetTaskSnapshot({ sessionId });
        if (
          snap &&
          snap.session_id === sessionId &&
          snap.pending_proposal &&
          snap.status === "awaiting_confirmation"
        ) {
          setPendingProposal(snap.pending_proposal);
          setAskLoading(false);
        } else {
          setPendingProposal(null);
        }
        const undoable = await agentListUndoable({ sessionId });
        setReviewChanges(undoable.filter((c) => c.status === "applied"));
      } catch {
        setPendingProposal(null);
        setReviewChanges([]);
      }
    } finally {
      setSessionBusy(false);
    }
  }

  useEffect(() => {
    void refreshSessions().catch(() => undefined);
    // eslint-disable-next-line react-hooks/exhaustive-deps -- mount hydrate once
  }, []);

  useEffect(() => {
    if (restoreGeneration <= 0) {
      return;
    }
    void (async () => {
      try {
        await agentNotifyRestoreSucceeded();
        clearAllChapterAttaches();
        clearAllKnowledgeAttaches();
        clearAllScratchAttaches();
        clearAllBriefAttaches();
        clearAllTextAttaches();
        setChapterAttaches([]);
        setChapterAttachError(null);
        setKnowledgeAttaches([]);
        setKnowledgeAttachError(null);
        setScratchAttaches([]);
        setScratchAttachError(null);
        setBriefAttaches([]);
        setBriefAttachError(null);
        setTextAttaches([]);
        setTextAttachError(null);
        setStagedImport(null);
        setPendingProposal(null);
        setReviewChanges([]);
        setAskError(null);
        setQuery("");
        try {
          localStorage.removeItem(ACTIVE_SESSION_KEY);
        } catch {
          // ignore
        }
        await refreshSessions(null);
      } catch {
        // ignore
      }
    })();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [restoreGeneration]);

  function applyUiNavigationFromJournal(journal: AgentJournalEntry[]) {
    const intents = collectAgentUiNavIntents(journal);
    for (const intent of intents) {
      if (handledNavCallIdsRef.current.has(intent.callId)) {
        continue;
      }
      handledNavCallIdsRef.current.add(intent.callId);
      if (intent.kind === "writing_project") {
        void onOpenWritingProjectRef.current(intent.projectId);
      } else if (intent.kind === "chapter") {
        void onOpenChapterRef.current(intent.projectId, intent.chapterId);
      } else if (intent.kind === "knowledge_entry") {
        void onOpenKnowledgeEntryRef.current(intent.projectId, intent.entryId);
      } else {
        void onOpenSimulationSessionRef.current(
          intent.projectId,
          intent.sessionId,
        );
      }
    }
  }

  function applyAgentSnapshot(snap: AgentTaskSnapshot) {
    if (
      snap.session_id &&
      activeSessionIdRef.current &&
      snap.session_id !== activeSessionIdRef.current
    ) {
      // Background session finished; refresh list titles only.
      void agentListSessions()
        .then(setSessions)
        .catch(() => undefined);
      return;
    }
    setTranscriptEntries(snap.journal);
    applyUiNavigationFromJournal(snap.journal);
    setPendingProposal(snap.pending_proposal ?? null);
    const applied = (snap.applied_changes ?? []).filter(
      (c) => c.status === "applied",
    );
    if (applied.length > 0) {
      // Keep undoable WRITEs in state across DANGER pauses; the transcript only
      // shows Keep/Undo after the task is idle (no pending proposal / loading).
      setReviewChanges(applied);
    }
    // Refresh Writing/Knowledge whenever a mutating tool succeeded — do not
    // gate on undo-ledger rows (some WRITEs may omit them).
    if (
      (snap.status === "succeeded" ||
        snap.status === "failed" ||
        snap.status === "cancelled" ||
        snap.status === "awaiting_confirmation") &&
      snapshotNeedsUiRefresh(snap)
    ) {
      const detail = detailFromAgentSnapshot(snap);
      notifyAgentDataChanged(detail);
      // Outline listeners occasionally miss the first pass while the task
      // thread still touches SQLite; a short follow-up forces a second reload.
      window.setTimeout(() => {
        notifyAgentDataChanged(detail);
      }, 150);
    }
    if (snap.status === "succeeded") {
      setAskError(null);
      setAskLoading(false);
    } else if (snap.status === "awaiting_confirmation") {
      setAskError(null);
      setAskLoading(false);
    } else if (snap.status === "failed" || snap.status === "cancelled") {
      // Terminal outcomes are already rendered in the transcript notice.
      setAskError(null);
      setAskLoading(false);
    } else if (snap.status === "running") {
      setAskLoading(true);
    }
    void agentListSessions()
      .then(setSessions)
      .catch(() => undefined);
  }

  function handleInputPaste(event: ClipboardEvent<HTMLTextAreaElement>) {
    if (importAttachBusy) {
      return;
    }
    const imageItems = Array.from(event.clipboardData.items).filter((item) =>
      item.type.startsWith("image/"),
    );
    if (imageItems.length > 0) {
      event.preventDefault();
      void (async () => {
        setImportAttachBusy(true);
        try {
          let added = 0;
          for (const item of imageItems) {
            if (
              stagedImagesRef.current.length + added >=
              MAX_AGENT_STAGED_IMAGES
            ) {
              setImageAttachError(t("agent.image.maxReached"));
              break;
            }
            const file = item.getAsFile();
            if (!file) {
              continue;
            }
            try {
              const ok = await stageImageFile(file);
              if (ok) {
                added += 1;
              }
            } catch {
              setImageAttachError(t("agent.image.stageFailed"));
            }
          }
        } finally {
          setImportAttachBusy(false);
        }
      })();
      return;
    }
    const pasted = event.clipboardData.getData("text/plain");
    if (pasted.length < AGENT_PASTE_ATTACH_MIN_CHARS) {
      return;
    }
    event.preventDefault();
    void (async () => {
      setImportAttachBusy(true);
      try {
        if (stagedImport) {
          void importDiscard(stagedImport.id).catch(() => undefined);
        }
        const view = await importParseText({
          text: pasted,
          sourceLabel: t("writing.import.pastedLabel"),
          formatHint: "txt",
        });
        setStagedImport(view);
      } catch {
        setAskError(
          new AppError("VALIDATION", t("writing.import.parseFailed")),
        );
      } finally {
        setImportAttachBusy(false);
      }
    })();
  }

  async function rewindSessionTo(journalIndex: number): Promise<{
    restoredText: string;
    restoredImages: AgentJournalImage[];
    undoneCount: number;
    conflictCount: number;
  } | null> {
    const sessionId = activeSessionIdRef.current;
    if (!sessionId) {
      return null;
    }
    // Invalidate in-flight polls / late snapshots for the previous task.
    const previousRequestId = askRequestIdRef.current;
    askRequestIdRef.current += 1;
    if (askLoading) {
      try {
        await agentCancelTask({
          sessionId,
          requestId: previousRequestId,
        });
      } catch {
        // Best-effort; rewind still proceeds.
      }
    }
    setAskLoading(false);
    setPendingProposal(null);
    setProposalError(null);
    setReviewChanges([]);
    setReviewError(null);
    setRewindNotice(null);
    try {
      const result = await agentRewindSession({
        sessionId,
        journalIndex,
      });
      setTranscriptEntries(result.session.journal);
      setAskError(null);
      const projectId =
        result.undone_changes.find((change) => change.project_id)?.project_id ??
        null;
      // Always refresh Writing/Knowledge — rewind may delete/restore chapters.
      notifyAgentDataChanged({ projectId });
      window.setTimeout(() => {
        notifyAgentDataChanged({ projectId });
      }, 150);
      void agentListSessions()
        .then(setSessions)
        .catch(() => undefined);
      return {
        restoredText: displayUserJournalText(result.restored_text),
        restoredImages: result.restored_images ?? [],
        undoneCount: result.undone_change_count,
        conflictCount: result.undone_changes.filter(
          (change) => change.status === "conflict",
        ).length,
      };
    } catch (err) {
      setAskError(err);
      return null;
    }
  }

  function rewindNoticeFor(result: {
    undoneCount: number;
    conflictCount: number;
  }): string {
    if (result.undoneCount > 0 && result.conflictCount > 0) {
      return t("agent.transcript.rewindUndoneWithConflicts", {
        count: String(result.undoneCount),
        conflicts: String(result.conflictCount),
      });
    }
    if (result.undoneCount > 0) {
      return t("agent.transcript.rewindUndone", {
        count: String(result.undoneCount),
      });
    }
    if (result.conflictCount > 0) {
      return t("agent.transcript.rewindConflictsOnly", {
        conflicts: String(result.conflictCount),
      });
    }
    return t("agent.transcript.rewindChatOnly");
  }

  function handleRestoreToHere(journalIndex: number) {
    if (
      !isRewindableUserJournalIndex(transcriptEntries, journalIndex)
    ) {
      setRewindNotice(t("agent.transcript.rewindTooOld"));
      return;
    }
    setRewindPending({ kind: "restore", journalIndex });
  }

  function handleEditResubmit(journalIndex: number, text: string) {
    if (
      !isRewindableUserJournalIndex(transcriptEntries, journalIndex)
    ) {
      setRewindNotice(t("agent.transcript.rewindTooOld"));
      return;
    }
    setRewindPending({ kind: "edit_resubmit", journalIndex, text });
  }

  async function confirmRewindPending() {
    if (rewindPending == null || rewindBusy) {
      return;
    }
    const pending = rewindPending;
    setRewindBusy(true);
    try {
      const result = await rewindSessionTo(pending.journalIndex);
      if (!result) {
        return;
      }
      setRewindNotice(rewindNoticeFor(result));
      await restageRewoundImages(result.restoredImages);
      if (pending.kind === "restore") {
        setQuery(result.restoredText);
        window.requestAnimationFrame(() => {
          inputRef.current?.focus();
        });
      } else {
        submitAgentOrAsk(pending.text, { ignoreLoading: true });
      }
    } finally {
      setRewindBusy(false);
      setRewindPending(null);
    }
  }

  function submitAgentOrAsk(
    overrideMessage?: string,
    options?: { ignoreLoading?: boolean },
  ) {
    const trimmed = (overrideMessage ?? query).trim();
    const sessionId = activeSessionIdRef.current;
    const loading = options?.ignoreLoading ? false : askLoading;
    const imageIds = stagedImagesRef.current.map((item) => item.id);
    const hasImages = imageIds.length > 0;
    if (
      !sessionId ||
      loading ||
      (!hasImages && !canSubmitAskAi(trimmed, false))
    ) {
      return;
    }
    if (!toolsSupported) {
      setAskError(
        new AppError(
          "AGENT_TOOLS_UNSUPPORTED",
          t("agent.workspace.toolsUnsupportedUnbound"),
        ),
      );
      setQuery("");
      return;
    }

    const requestId = ++askRequestIdRef.current;
    const selectionBlock = formatTextAttachesForPrompt(
      getTextAttaches(sessionId),
    );
    let userMessage = `${selectionBlock}${trimmed}`;
    if (stagedImport) {
      userMessage = `${userMessage}\n\n[${t("agent.import.stagedHint", {
        label: stagedImport.source_label,
        id: stagedImport.id,
        chars: String(stagedImport.char_count),
      })}]`;
    }
    // Backend accepts empty text when images are present; journal still needs a line.
    const outboundMessage =
      userMessage.trim().length > 0
        ? userMessage
        : t("agent.image.defaultPrompt");

    setAskLoading(true);
    setAskError(null);
    setRewindNotice(null);
    setQuery("");
    setPendingProposal(null);
    setReviewChanges([]);
    setReviewError(null);
    // Clear attach chips on send (ids/hints are already baked into userMessage).
    // Staged import stays in memory for apply_staged_import until consumed/TTL.
    // Staged images are taken by the backend on start_task.
    const sentImageIds = imageIds;
    const sentJournalImages = stagedImagesRef.current
      .filter(
        (item) =>
          sentImageIds.includes(item.id) &&
          typeof item.dataBase64 === "string" &&
          item.dataBase64.length > 0,
      )
      .map((item) => ({
        id: item.id,
        mime: item.mime,
        label: item.label,
        data_base64: item.dataBase64!,
      }));
    clearStagedImagesLocal();
    if (selectionBlock || textAttaches.length > 0) {
      clearTextAttaches(sessionId);
      setTextAttaches([]);
      setTextAttachError(null);
    }
    // Only fall back to the open document when the prompt seems to refer to it
    // and the user did not attach that kind of context chip.
    const impliesOpenDoc = messageImpliesOpenDocumentContext(trimmed);
    const attachedChapters = getChapterAttaches(sessionId);
    const focusedChapters = resolveFocusedChaptersForSubmit(
      attachedChapters,
      impliesOpenDoc ? currentWritingChapter : null,
    );
    if (attachedChapters.length > 0 || chapterAttaches.length > 0) {
      clearChapterAttaches(sessionId);
      setChapterAttaches([]);
      setChapterAttachError(null);
    }
    const attachedEntries = getKnowledgeAttaches(sessionId);
    const focusedEntries = resolveFocusedEntriesForSubmit(
      attachedEntries,
      impliesOpenDoc ? currentKnowledgeEntry : null,
    );
    if (attachedEntries.length > 0 || knowledgeAttaches.length > 0) {
      clearKnowledgeAttaches(sessionId);
      setKnowledgeAttaches([]);
      setKnowledgeAttachError(null);
    }
    const attachedScratch = getScratchAttaches(sessionId);
    const focusedScratchNotes = resolveFocusedScratchNotesForSubmit(
      attachedScratch,
      impliesOpenDoc ? currentScratchNote : null,
    );
    if (attachedScratch.length > 0 || scratchAttaches.length > 0) {
      clearScratchAttaches(sessionId);
      setScratchAttaches([]);
      setScratchAttachError(null);
    }
    const attachedBriefs = getBriefAttaches(sessionId);
    const focusedBriefs = resolveFocusedBriefsForSubmit(
      attachedBriefs,
      impliesOpenDoc ? currentStoryBrief : null,
    );
    if (attachedBriefs.length > 0 || briefAttaches.length > 0) {
      clearBriefAttaches(sessionId);
      setBriefAttaches([]);
      setBriefAttachError(null);
    }
    if (stagedImport) {
      setStagedImport(null);
    }
    // Optimistic user bubble so the rail reacts immediately (IPC can take many seconds).
    setTranscriptEntries((prev) => [
      ...prev,
      {
        kind: "user_message",
        text: outboundMessage,
        images: sentJournalImages,
      },
    ]);

    void (async () => {
      let polling = true;
      let lastNotifiedMutationCount = 0;
      const pollId = window.setInterval(() => {
        if (!polling || askRequestIdRef.current !== requestId) {
          return;
        }
        void agentGetTaskSnapshot({ sessionId })
          .then((snap) => {
            if (
              !polling ||
              !snap ||
              askRequestIdRef.current !== requestId ||
              snap.session_id !== sessionId ||
              snap.request_id !== requestId
            ) {
              return;
            }
            setTranscriptEntries(snap.journal);
            if (snap.pending_proposal) {
              setPendingProposal(snap.pending_proposal);
            }
            // Refresh Writing/Knowledge as soon as WRITEs land — do not wait
            // for the final answer (outline was staying stale until remount).
            if (snapshotNeedsUiRefresh(snap)) {
              const mutationCount =
                (snap.applied_changes ?? []).filter((c) => c.status === "applied")
                  .length +
                snap.journal.filter(
                  (e) =>
                    e.kind === "tool_result" &&
                    e.ok &&
                    isMutatingToolId(e.tool_id),
                ).length;
              if (mutationCount > lastNotifiedMutationCount) {
                lastNotifiedMutationCount = mutationCount;
                notifyAgentDataChanged(detailFromAgentSnapshot(snap));
              }
            }
          })
          .catch(() => undefined);
      }, 450);

      try {
        const snap = await agentStartTask({
          requestId,
          sessionId,
          userMessage: outboundMessage,
          focusedChapterIds: focusedChapters.map((item) => item.chapterId),
          focusedEntryIds: focusedEntries.map((item) => item.entryId),
          focusedScratchNoteIds: focusedScratchNotes.map((item) => item.noteId),
          focusedStoryBriefIds: focusedBriefs.map((item) => item.briefId),
          stagedImageIds: sentImageIds,
          allowRelationshipWrites: getAgentAllowRelationshipWrites(),
        });
        polling = false;
        window.clearInterval(pollId);
        if (askRequestIdRef.current !== requestId) {
          return;
        }
        applyAgentSnapshot(snap);
      } catch (err) {
        polling = false;
        window.clearInterval(pollId);
        if (askRequestIdRef.current !== requestId) {
          return;
        }
        setAskError(err);
        setAskLoading(false);
      } finally {
        polling = false;
        window.clearInterval(pollId);
      }
    })();
  }

  function handleSubmit(event: FormEvent) {
    event.preventDefault();
    submitAgentOrAsk();
  }

  function handleCancelTask() {
    const sessionId = activeSessionIdRef.current;
    if (!sessionId || !askLoading) {
      return;
    }
    void agentCancelTask({
      sessionId,
      requestId: askRequestIdRef.current,
    }).catch(() => undefined);
  }

  function handleInputKeyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
    if (event.key !== "Enter" || event.shiftKey || event.nativeEvent.isComposing) {
      return;
    }
    event.preventDefault();
    submitAgentOrAsk();
  }

  async function handleConfirmProposal(
    strong: boolean,
    approveRemaining: boolean,
  ) {
    const proposal = pendingProposal;
    const sessionId = activeSessionIdRef.current;
    if (!proposal) {
      return;
    }
    setProposalBusy(true);
    setProposalError(null);
    setPendingProposal(null);
    setAskLoading(true);
    let lastNotifiedMutationCount = 0;
    const pollId =
      sessionId != null
        ? window.setInterval(() => {
            void agentGetTaskSnapshot({ sessionId })
              .then((snap) => {
                if (!snap || snap.session_id !== sessionId) {
                  return;
                }
                setTranscriptEntries(snap.journal);
                if (snap.pending_proposal) {
                  setPendingProposal(snap.pending_proposal);
                }
                if (snapshotNeedsUiRefresh(snap)) {
                  const mutationCount =
                    (snap.applied_changes ?? []).filter(
                      (c) => c.status === "applied",
                    ).length +
                    snap.journal.filter(
                      (e) =>
                        e.kind === "tool_result" &&
                        e.ok &&
                        isMutatingToolId(e.tool_id),
                    ).length;
                  if (mutationCount > lastNotifiedMutationCount) {
                    lastNotifiedMutationCount = mutationCount;
                    notifyAgentDataChanged(detailFromAgentSnapshot(snap));
                  }
                }
              })
              .catch(() => undefined);
          }, 450)
        : null;
    try {
      const snap = await agentConfirmProposal({
        proposalId: proposal.proposal_id,
        strong,
        approveRemaining,
      });
      applyAgentSnapshot(snap);
      if (proposal.tool_id === "delete_chapter") {
        const preview = proposal.preview as { chapter_id?: string } | null;
        if (preview?.chapter_id) {
          removeChapterAttachEverywhere(preview.chapter_id);
          setChapterAttaches(
            activeSessionIdRef.current
              ? getChapterAttaches(activeSessionIdRef.current)
              : [],
          );
        }
      }
      if (proposal.tool_id === "delete_knowledge_entry") {
        const preview = proposal.preview as { entry_id?: string } | null;
        if (preview?.entry_id) {
          removeKnowledgeAttachEverywhere(preview.entry_id);
          setKnowledgeAttaches(
            activeSessionIdRef.current
              ? getKnowledgeAttaches(activeSessionIdRef.current)
              : [],
          );
        }
      }
      // DANGER path may not create undo ledger entries; still force UI refresh.
      const fromSnap = detailFromAgentSnapshot(snap);
      notifyAgentDataChanged({
        ...fromSnap,
        toolId: proposal.tool_id,
        projectId: proposal.project_id ?? fromSnap.projectId,
      });
    } catch (err) {
      setProposalError(
        err instanceof Error ? err.message : t("agent.proposal.failed"),
      );
      setAskLoading(false);
    } finally {
      if (pollId != null) {
        window.clearInterval(pollId);
      }
      setProposalBusy(false);
    }
  }

  async function handleUndoAllReview() {
    const taskId = reviewChanges[0]?.task_id;
    if (!taskId) {
      return;
    }
    setReviewBusy(true);
    setReviewError(null);
    try {
      const results = await agentUndoTaskChanges({ taskId });
      setReviewChanges(
        results.filter((c) => c.status === "applied"),
      );
      const conflicts = results.filter((c) => c.status === "conflict");
      if (conflicts.length > 0) {
        setReviewError(t("agent.review.failed"));
      }
      notifyAgentDataChanged();
    } catch (err) {
      setReviewError(
        err instanceof Error ? err.message : t("agent.review.failed"),
      );
    } finally {
      setReviewBusy(false);
    }
  }

  async function handleUndoOneReview(changeId: string) {
    setReviewBusy(true);
    setReviewError(null);
    try {
      const result = await agentUndoChange({ changeId });
      setReviewChanges((prev) =>
        prev.filter((c) => c.id !== changeId && c.status === "applied"),
      );
      if (result.status === "conflict") {
        setReviewError(t("agent.review.failed"));
      }
      notifyAgentDataChanged();
    } catch (err) {
      setReviewError(
        err instanceof Error ? err.message : t("agent.review.failed"),
      );
    } finally {
      setReviewBusy(false);
    }
  }

  async function handleKeepReview() {
    const ids = reviewChanges.map((c) => c.id);
    if (ids.length === 0) {
      setReviewChanges([]);
      setReviewError(null);
      return;
    }
    setReviewBusy(true);
    setReviewError(null);
    try {
      await agentKeepChanges({ changeIds: ids });
      setReviewChanges([]);
      setReviewError(null);
    } catch (err) {
      setReviewError(
        err instanceof Error ? err.message : t("agent.review.failed"),
      );
    } finally {
      setReviewBusy(false);
    }
  }

  async function handleRejectProposal() {
    const proposal = pendingProposal;
    if (!proposal) {
      return;
    }
    setProposalBusy(true);
    setProposalError(null);
    try {
      const snap = await agentRejectProposal({
        proposalId: proposal.proposal_id,
      });
      applyAgentSnapshot(snap);
    } catch (err) {
      setProposalError(
        err instanceof Error ? err.message : t("agent.proposal.failed"),
      );
    } finally {
      setProposalBusy(false);
    }
  }

  async function handleCreateSession() {
    setSessionBusy(true);
    try {
      const created = await agentCreateSession();
      const list = await agentListSessions();
      setSessions(list);
      await selectSession(created.id);
    } finally {
      setSessionBusy(false);
    }
  }

  async function handleDeleteSession(sessionId: string) {
    setSessionBusy(true);
    try {
      if (sessionId === activeSessionId) {
        void agentCancelTask({ sessionId }).catch(() => undefined);
      }
      await agentDeleteSession(sessionId);
      await refreshSessions(
        activeSessionId === sessionId ? null : activeSessionId,
      );
    } finally {
      setSessionBusy(false);
    }
  }

  async function handleClearTranscript() {
    if (!activeSessionId) {
      return;
    }
    setClearBusy(true);
    try {
      void agentCancelTask({ sessionId: activeSessionId }).catch(() => undefined);
      // Backend `agent_delete_session` already ensures one blank session when
      // the last chat is removed; creating another here would leave two.
      const hadOthers = sessions.some((session) => session.id !== activeSessionId);
      await agentDeleteSession(activeSessionId);
      if (hadOthers) {
        const created = await agentCreateSession();
        await refreshSessions(created.id);
      } else {
        await refreshSessions(null);
      }
      setClearConfirmOpen(false);
    } finally {
      setClearBusy(false);
    }
  }

  const submitEnabled =
    pendingProposal === null &&
    toolsSupported &&
    !askLoading &&
    (stagedImages.length > 0 || canSubmitAskAi(query, false));

  return (
    <aside className="agent-workspace" aria-label={t("agent.workspace.aria")}>
      <header className="agent-workspace__header">
        <div className="agent-workspace__header-text">
          <h2 className="agent-workspace__title">{t("agent.workspace.title")}</h2>
          <p className="agent-workspace__lead">{t("agent.workspace.hint")}</p>
        </div>
        <div className="agent-workspace__header-actions">
          <button
            type="button"
            className="agent-workspace__text-action"
            disabled={transcriptEntries.length === 0 || clearBusy}
            onClick={() => setClearConfirmOpen(true)}
          >
            {t("agent.workspace.clearTranscript")}
          </button>
        </div>
      </header>

      <AgentSessionList
        sessions={sessions}
        activeSessionId={activeSessionId}
        busy={sessionBusy}
        onSelect={(id) => void selectSession(id)}
        onCreate={() => void handleCreateSession()}
        onDelete={(id) => void handleDeleteSession(id)}
      />

      <div className="agent-workspace__main">
        <div
          ref={bodyRef}
          className="agent-workspace__body"
          aria-live="polite"
        >
          <AgentGlobalTranscript
            entries={transcriptEntries}
            working={
              (askLoading || proposalBusy) && pendingProposal === null
            }
            actionsEnabled={
              activeSessionId != null && !askLoading && !proposalBusy
            }
            onRestoreToHere={handleRestoreToHere}
            onEditResubmit={handleEditResubmit}
            pendingProposal={pendingProposal}
            proposalBusy={proposalBusy}
            proposalError={proposalError}
            onConfirmProposal={(strong, approveRemaining) =>
              void handleConfirmProposal(strong, approveRemaining)
            }
            onRejectProposal={() => void handleRejectProposal()}
            reviewChanges={reviewChanges}
            reviewBusy={reviewBusy}
            reviewError={reviewError}
            showReview={
              !askLoading &&
              !proposalBusy &&
              pendingProposal === null &&
              reviewChanges.length > 0
            }
            onUndoAllReview={() => void handleUndoAllReview()}
            onUndoOneReview={(id) => void handleUndoOneReview(id)}
            onKeepReview={() => void handleKeepReview()}
          />
          {rewindNotice != null ? (
            <p className="agent-transcript__notice" role="status">
              {rewindNotice}
            </p>
          ) : null}
          {askError != null ? (
            <p
              className="agent-transcript__notice agent-transcript__notice--error"
              role="alert"
            >
              {askError instanceof AppError &&
              askError.code === "AGENT_TOOLS_UNSUPPORTED"
                ? t("agent.workspace.toolsUnsupportedUnbound")
                : askError instanceof Error
                  ? askError.message
                  : t("errors.generic")}
            </p>
          ) : null}
        </div>

        {clearConfirmOpen ? (
          <ConfirmDialog
            title={t("agent.workspace.clearTranscriptTitle")}
            message={t("agent.workspace.clearTranscriptMessage")}
            confirmLabel={t("agent.workspace.clearTranscript")}
            busy={clearBusy}
            danger
            onCancel={() => setClearConfirmOpen(false)}
            onConfirm={() => void handleClearTranscript()}
          />
        ) : null}

        {rewindPending != null ? (
          <ConfirmDialog
            title={
              rewindPending.kind === "edit_resubmit"
                ? t("agent.transcript.rewindEditConfirmTitle")
                : t("agent.transcript.rewindConfirmTitle")
            }
            message={
              rewindPending.kind === "edit_resubmit"
                ? t("agent.transcript.rewindEditConfirmMessage")
                : t("agent.transcript.rewindConfirmMessage")
            }
            confirmLabel={
              rewindPending.kind === "edit_resubmit"
                ? t("agent.transcript.rewindEditConfirm")
                : t("agent.transcript.rewindConfirm")
            }
            busy={rewindBusy}
            danger
            onCancel={() => {
              if (!rewindBusy) {
                setRewindPending(null);
              }
            }}
            onConfirm={() => void confirmRewindPending()}
          />
        ) : null}

        <form className="agent-workspace__footer" onSubmit={handleSubmit}>
          {chapterAttaches.length > 0 ||
          knowledgeAttaches.length > 0 ||
          scratchAttaches.length > 0 ||
          briefAttaches.length > 0 ||
          textAttaches.length > 0 ||
          stagedImages.length > 0 ||
          stagedImport != null ? (
            <div className="agent-chapter-attach">
              <p className="agent-chapter-attach__label">
                {t("agent.attach.title")}
              </p>
              <ul className="agent-chapter-attach__chips">
                {chapterAttaches.map((item) => (
                  <li
                    key={`chapter-${item.chapterId}`}
                    className="agent-chapter-attach__chip"
                    aria-label={t("agent.chapterAttach.ariaChip", {
                      title: item.title,
                    })}
                  >
                    <button
                      type="button"
                      className="agent-chapter-attach__chip-title"
                      title={t("agent.chapterAttach.open")}
                      onClick={() => {
                        void onOpenChapter(item.projectId, item.chapterId);
                      }}
                    >
                      {item.title}
                    </button>
                    <button
                      type="button"
                      className="agent-chapter-attach__chip-remove"
                      title={t("agent.chapterAttach.remove")}
                      aria-label={t("agent.chapterAttach.remove")}
                      onClick={() => {
                        if (!activeSessionId) {
                          return;
                        }
                        setChapterAttaches(
                          removeChapterAttach(activeSessionId, item.chapterId),
                        );
                        setChapterAttachError(null);
                      }}
                    >
                      ×
                    </button>
                  </li>
                ))}
                {knowledgeAttaches.map((item) => (
                  <li
                    key={`entry-${item.entryId}`}
                    className="agent-chapter-attach__chip"
                    aria-label={t("agent.knowledgeAttach.ariaChip", {
                      title: item.title,
                    })}
                  >
                    <button
                      type="button"
                      className="agent-chapter-attach__chip-title"
                      title={t("agent.knowledgeAttach.open")}
                      onClick={() => {
                        void onOpenKnowledgeEntry(item.projectId, item.entryId);
                      }}
                    >
                      {item.title}
                    </button>
                    <button
                      type="button"
                      className="agent-chapter-attach__chip-remove"
                      title={t("agent.knowledgeAttach.remove")}
                      aria-label={t("agent.knowledgeAttach.remove")}
                      onClick={() => {
                        if (!activeSessionId) {
                          return;
                        }
                        setKnowledgeAttaches(
                          removeKnowledgeAttach(activeSessionId, item.entryId),
                        );
                        setKnowledgeAttachError(null);
                      }}
                    >
                      ×
                    </button>
                  </li>
                ))}
                {scratchAttaches.map((item) => (
                  <li
                    key={`scratch-${item.noteId}`}
                    className="agent-chapter-attach__chip"
                    aria-label={t("agent.scratchAttach.ariaChip", {
                      title: item.title,
                    })}
                  >
                    <button
                      type="button"
                      className="agent-chapter-attach__chip-title"
                      title={t("agent.scratchAttach.open")}
                      onClick={() => {
                        requestScratchBriefFocus({
                          kind: "note",
                          id: item.noteId,
                        });
                      }}
                    >
                      {item.title}
                    </button>
                    <button
                      type="button"
                      className="agent-chapter-attach__chip-remove"
                      title={t("agent.scratchAttach.remove")}
                      aria-label={t("agent.scratchAttach.remove")}
                      onClick={() => {
                        if (!activeSessionId) {
                          return;
                        }
                        setScratchAttaches(
                          removeScratchAttach(activeSessionId, item.noteId),
                        );
                        setScratchAttachError(null);
                      }}
                    >
                      ×
                    </button>
                  </li>
                ))}
                {briefAttaches.map((item) => (
                  <li
                    key={`brief-${item.briefId}`}
                    className="agent-chapter-attach__chip"
                    aria-label={t("agent.briefAttach.ariaChip", {
                      title: item.title,
                    })}
                  >
                    <button
                      type="button"
                      className="agent-chapter-attach__chip-title"
                      title={t("agent.briefAttach.open")}
                      onClick={() => {
                        requestScratchBriefFocus({
                          kind: "brief",
                          id: item.briefId,
                        });
                      }}
                    >
                      {item.title}
                    </button>
                    <button
                      type="button"
                      className="agent-chapter-attach__chip-remove"
                      title={t("agent.briefAttach.remove")}
                      aria-label={t("agent.briefAttach.remove")}
                      onClick={() => {
                        if (!activeSessionId) {
                          return;
                        }
                        setBriefAttaches(
                          removeBriefAttach(activeSessionId, item.briefId),
                        );
                        setBriefAttachError(null);
                      }}
                    >
                      ×
                    </button>
                  </li>
                ))}
                {textAttaches.map((item) => (
                  <li
                    key={`text-${item.id}`}
                    className="agent-chapter-attach__chip"
                    aria-label={t("agent.selection.ariaChip", {
                      label: item.sourceLabel,
                    })}
                    title={item.text}
                  >
                    <span className="agent-chapter-attach__chip-title agent-chapter-attach__chip-title--wide">
                      {t("agent.selection.chipPreview", {
                        label: item.sourceLabel,
                        chars: String(item.text.length),
                      })}
                    </span>
                    <button
                      type="button"
                      className="agent-chapter-attach__chip-remove"
                      title={t("agent.selection.remove")}
                      aria-label={t("agent.selection.remove")}
                      onClick={() => {
                        if (!activeSessionId) {
                          return;
                        }
                        setTextAttaches(
                          removeTextAttach(activeSessionId, item.id),
                        );
                        setTextAttachError(null);
                      }}
                    >
                      ×
                    </button>
                  </li>
                ))}
                {stagedImages.map((item) => (
                  <li
                    key={`image-${item.id}`}
                    className="agent-chapter-attach__chip agent-chapter-attach__chip--image"
                    aria-label={t("agent.image.ariaChip", {
                      label: item.label,
                    })}
                  >
                    {item.previewUrl ? (
                      <img
                        className="agent-chapter-attach__thumb"
                        src={item.previewUrl}
                        alt=""
                      />
                    ) : null}
                    <span className="agent-chapter-attach__chip-title agent-chapter-attach__chip-title--wide">
                      {t("agent.image.chipPreview", {
                        label: item.label,
                      })}
                    </span>
                    <button
                      type="button"
                      className="agent-chapter-attach__chip-remove"
                      title={t("agent.image.clear")}
                      aria-label={t("agent.image.clear")}
                      disabled={importAttachBusy}
                      onClick={() => removeStagedImage(item.id)}
                    >
                      ×
                    </button>
                  </li>
                ))}
                {stagedImport ? (
                  <li
                    key={`import-${stagedImport.id}`}
                    className="agent-chapter-attach__chip"
                    aria-label={t("agent.import.ariaChip", {
                      label: stagedImport.source_label,
                    })}
                  >
                    <span className="agent-chapter-attach__chip-title agent-chapter-attach__chip-title--wide">
                      {t("agent.import.chipPreview", {
                        label: stagedImport.source_label,
                        chars: String(stagedImport.char_count),
                      })}
                    </span>
                    <button
                      type="button"
                      className="agent-chapter-attach__chip-remove"
                      title={t("agent.import.clear")}
                      aria-label={t("agent.import.clear")}
                      disabled={importAttachBusy}
                      onClick={() => {
                        const id = stagedImport.id;
                        setStagedImport(null);
                        void importDiscard(id).catch(() => undefined);
                      }}
                    >
                      ×
                    </button>
                  </li>
                ) : null}
              </ul>
            </div>
          ) : null}
          {chapterAttachError ? (
            <p className="status status--error">{chapterAttachError}</p>
          ) : null}
          {knowledgeAttachError ? (
            <p className="status status--error">{knowledgeAttachError}</p>
          ) : null}
          {scratchAttachError ? (
            <p className="status status--error">{scratchAttachError}</p>
          ) : null}
          {briefAttachError ? (
            <p className="status status--error">{briefAttachError}</p>
          ) : null}
          {textAttachError ? (
            <p className="status status--error">{textAttachError}</p>
          ) : null}
          {imageAttachError ? (
            <p className="status status--error">{imageAttachError}</p>
          ) : null}
          {voiceError ? (
            <p className="status status--error">{voiceError}</p>
          ) : null}
          <div className="agent-composer">
            <TextEditContextMenu forceReadOnly={!activeSessionId}>
              {({ onContextMenu }) => (
                <label
                  className="agent-composer__field"
                  onContextMenu={onContextMenu}
                >
                  <span className="visually-hidden">
                    {t("askAi.aria.question")}
                  </span>
                  <textarea
                    ref={inputRef}
                    className="agent-composer__input"
                    rows={3}
                    value={query}
                    disabled={!activeSessionId}
                    onChange={(event) => {
                      const next = event.target.value;
                      const previous = queryRef.current;
                      const sessionId = activeSessionIdRef.current;
                      setQuery(next);
                      if (sessionId) {
                        noteActivity({
                          activityKind: "agent",
                          projectId:
                            boundProjectIdRef.current ??
                            currentWritingChapter?.projectId ??
                            currentKnowledgeEntry?.projectId ??
                            null,
                          entityId: sessionId,
                          previousContent: previous,
                          content: next,
                        });
                      }
                    }}
                    onKeyDown={handleInputKeyDown}
                    onPaste={handleInputPaste}
                    placeholder={t("agent.workspace.placeholderUnbound")}
                    aria-label={t("askAi.aria.question")}
                  />
                </label>
              )}
            </TextEditContextMenu>
            <div className="agent-composer__bar">
              <button
                type="button"
                className="agent-composer__tool"
                disabled={importAttachBusy}
                title={t("agent.import.attachFile")}
                aria-label={t("agent.import.attachFile")}
                onClick={() => void attachComposerFiles()}
              >
                <Icon name="paperclip" size={16} />
              </button>
              <VoiceDictationButton
                className="agent-composer__tool"
                disabled={!activeSessionId || askLoading}
                onText={(text) => {
                  const previous = queryRef.current;
                  const next = joinDictationText(previous, text);
                  setQuery(next);
                  const sessionId = activeSessionIdRef.current;
                  if (sessionId) {
                    noteActivity({
                      activityKind: "agent",
                      projectId:
                        boundProjectIdRef.current ??
                        currentWritingChapter?.projectId ??
                        currentKnowledgeEntry?.projectId ??
                        null,
                      entityId: sessionId,
                      previousContent: previous,
                      content: next,
                    });
                  }
                }}
                onErrorMessage={setVoiceError}
              />
              {askLoading ? (
                <button
                  type="button"
                  className="button--primary agent-composer__send"
                  onClick={handleCancelTask}
                  aria-label={t("agent.workspace.cancelAria")}
                >
                  {t("agent.workspace.cancel")}
                </button>
              ) : query.trim() || stagedImages.length > 0 ? (
                <button
                  type="submit"
                  className="button--primary agent-composer__send"
                  disabled={!submitEnabled}
                >
                  {t("agent.workspace.submit")}
                </button>
              ) : null}
            </div>
          </div>
        </form>
      </div>
    </aside>
  );
});
