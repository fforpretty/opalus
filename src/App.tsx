import { useEffect, useRef, useState } from "react";
import {
  AgentWorkspace,
  type AgentWorkspaceHandle,
} from "./features/agent/AgentWorkspace";
import type { AgentBriefAttach } from "./features/agent/agentBriefAttach";
import type { AgentChapterAttach } from "./features/agent/agentChapterAttach";
import type { AgentKnowledgeAttach } from "./features/agent/agentKnowledgeAttach";
import type { AgentScratchAttach } from "./features/agent/agentScratchAttach";
import {
  applyRouteWorkspaceProjectId,
  clearAfterProjectDeleted,
  clearAfterProjectNotFound,
  clearAfterRestoreSuccess,
  type AgentProjectContextState,
} from "./features/agent/agentContext";
import { setAndPersistAgentPanelExpanded } from "./features/agent/agentPanelStore";
import { installWorkspaceSaveShortcut } from "./features/workspaceSaveShortcut";
import { installWorkspaceSearchShortcut } from "./features/workspaceSearchShortcut";
import { installAppCloseGuard } from "./features/writing/appCloseGuard";
import { EditorLeaveDialog } from "./features/writing/EditorLeaveDialog";
import { requestLeaveWorkspace } from "./features/writing/editorSession";
import { AppShell } from "./layouts/AppShell";
import {
  consumeKnowledgeDeepLink,
  setKnowledgeDeepLink,
  type KnowledgeDeepLink,
} from "./navigation/knowledgeDeepLink";
import {
  consumeWritingDeepLink,
  setWritingDeepLink,
  type WritingDeepLink,
} from "./navigation/writingDeepLink";
import type { AppPage } from "./navigation/types";
import { HomePage } from "./pages/HomePage";
import { KnowledgePage } from "./pages/KnowledgePage";
import { shouldBlockNavigateDuringRestore } from "./pages/settingsDataOps";
import { SettingsPage } from "./pages/SettingsPage";
import { SimulationPage } from "./pages/SimulationPage";
import { StatisticsPage } from "./pages/StatisticsPage";
import { WritingPage } from "./pages/WritingPage";
import { AppUpdateHost } from "./features/update/AppUpdateHost";

export function App() {
  const [activePage, setActivePage] = useState<AppPage>("home");
  const [navigating, setNavigating] = useState(false);
  const [restoreBusy, setRestoreBusy] = useState(false);
  const [knowledgeDeepLink, setKnowledgeDeepLinkState] =
    useState<KnowledgeDeepLink | null>(null);
  const [writingDeepLink, setWritingDeepLinkState] =
    useState<WritingDeepLink | null>(null);
  /**
   * routeWorkspaceProjectId: Main Writing/Knowledge open project (route fact).
   * agentBoundProjectId: Agent Search/Ask binding; retained when route is null.
   */
  const [projectContext, setProjectContext] = useState<AgentProjectContextState>(
    {
      routeWorkspaceProjectId: null,
      agentBoundProjectId: null,
    },
  );
  /**
   * Last Writing workspace project while navigating away (session memory).
   * Kept on Home/Settings leave; cleared on Back-to-list, delete/NOT_FOUND, Restore.
   */
  const [lastWritingWorkspaceProjectId, setLastWritingWorkspaceProjectId] =
    useState<string | null>(null);
  /**
   * Last Knowledge workspace project while navigating away (session memory).
   * Same lifecycle as Writing restore memory.
   */
  const [lastKnowledgeWorkspaceProjectId, setLastKnowledgeWorkspaceProjectId] =
    useState<string | null>(null);
  /**
   * Last Simulation workspace project while navigating away (session memory).
   * Same lifecycle as Writing / Knowledge restore memory.
   */
  const [lastSimulationWorkspaceProjectId, setLastSimulationWorkspaceProjectId] =
    useState<string | null>(null);
  /** Agent open_simulation_session: focus a session after switching to Simulation. */
  const [simulationFocus, setSimulationFocus] = useState<{
    projectId: string;
    sessionId: string;
    generation: number;
  } | null>(null);
  /** Bumps only on Restore success; AgentWorkspace listens without remounting. */
  const [restoreGeneration, setRestoreGeneration] = useState(0);
  /** Open Writing chapter for Agent “add current chapter”. */
  const [currentWritingChapter, setCurrentWritingChapter] =
    useState<AgentChapterAttach | null>(null);
  /** Open Knowledge entry for Agent default / “add current entry”. */
  const [currentKnowledgeEntry, setCurrentKnowledgeEntry] =
    useState<AgentKnowledgeAttach | null>(null);
  /** Selected 随记 / 简纲 in the docked panel for Agent attach. */
  const [currentScratchNote, setCurrentScratchNote] =
    useState<AgentScratchAttach | null>(null);
  const [currentStoryBrief, setCurrentStoryBrief] =
    useState<AgentBriefAttach | null>(null);
  const agentWorkspaceRef = useRef<AgentWorkspaceHandle>(null);

  useEffect(() => installAppCloseGuard(), []);
  useEffect(() => installWorkspaceSaveShortcut(), []);

  function clearDeepLinks() {
    consumeKnowledgeDeepLink();
    setKnowledgeDeepLinkState(null);
    consumeWritingDeepLink();
    setWritingDeepLinkState(null);
  }

  /**
   * Writing/Knowledge report route workspace only.
   * Non-null syncs Agent binding; null clears route without clearing binding.
   * Functional update so rapid unmount→remount reports do not race.
   */
  function reportRouteWorkspaceProjectId(nextId: string | null) {
    setProjectContext((prev) => applyRouteWorkspaceProjectId(prev, nextId));
  }

  function handleRestoreSucceeded() {
    clearDeepLinks();
    // Unified Restore cleanup (C2-B4-B1): clear route + bound together.
    // Do not use reportRouteWorkspaceProjectId(null) — that retains binding.
    setProjectContext((prev) => clearAfterRestoreSuccess(prev));
    setLastWritingWorkspaceProjectId(null);
    setLastKnowledgeWorkspaceProjectId(null);
    setLastSimulationWorkspaceProjectId(null);
    setCurrentWritingChapter(null);
    setCurrentKnowledgeEntry(null);
    setCurrentScratchNote(null);
    setCurrentStoryBrief(null);
    setRestoreGeneration((generation) => generation + 1);
    setActivePage("settings");
  }

  function revealAgentAfterAttach(ok: boolean) {
    if (!ok) {
      return;
    }
    setAndPersistAgentPanelExpanded(true);
    window.requestAnimationFrame(() => {
      agentWorkspaceRef.current?.focusInput();
    });
  }

  function handleAddSelectionToChat(input: {
    text: string;
    sourceLabel: string;
    projectId: string;
    chapterId: string;
  }) {
    revealAgentAfterAttach(
      agentWorkspaceRef.current?.attachTextSelection(input) ?? false,
    );
  }

  function handleAttachChapterToAgent(chapter: {
    projectId: string;
    chapterId: string;
    title: string;
  }) {
    revealAgentAfterAttach(
      agentWorkspaceRef.current?.attachChapter(chapter) ?? false,
    );
  }

  function handleAttachKnowledgeToAgent(entry: {
    projectId: string;
    entryId: string;
    title: string;
  }) {
    revealAgentAfterAttach(
      agentWorkspaceRef.current?.attachKnowledgeEntry(entry) ?? false,
    );
  }

  function handleAttachScratchToAgent(note: {
    noteId: string;
    title: string;
  }) {
    revealAgentAfterAttach(
      agentWorkspaceRef.current?.attachScratchNote(note) ?? false,
    );
  }

  function handleAttachBriefToAgent(brief: {
    briefId: string;
    title: string;
  }) {
    revealAgentAfterAttach(
      agentWorkspaceRef.current?.attachStoryBrief(brief) ?? false,
    );
  }

  /**
   * Writing/Knowledge notify only after deleteProject succeeds.
   * Functional update uses latest projectContext — never a stale capture from
   * when the confirm dialog opened. Archive must not call this.
   */
  function handleProjectDeleted(deletedProjectId: string) {
    setProjectContext((prev) =>
      clearAfterProjectDeleted(prev, deletedProjectId),
    );
    setLastWritingWorkspaceProjectId((prev) =>
      prev === deletedProjectId ? null : prev,
    );
    setLastKnowledgeWorkspaceProjectId((prev) =>
      prev === deletedProjectId ? null : prev,
    );
    setLastSimulationWorkspaceProjectId((prev) =>
      prev === deletedProjectId ? null : prev,
    );
    setCurrentWritingChapter((prev) =>
      prev?.projectId === deletedProjectId ? null : prev,
    );
    setCurrentKnowledgeEntry((prev) =>
      prev?.projectId === deletedProjectId ? null : prev,
    );
  }

  /**
   * AgentWorkspace / Writing / Knowledge notify only for explicit NOT_FOUND.
   * Functional update: stale NotFound for project A cannot clear a later bound B.
   */
  function handleProjectNotFound(failedProjectId: string) {
    setProjectContext((prev) =>
      clearAfterProjectNotFound(prev, failedProjectId),
    );
    setLastWritingWorkspaceProjectId((prev) =>
      prev === failedProjectId ? null : prev,
    );
    setLastKnowledgeWorkspaceProjectId((prev) =>
      prev === failedProjectId ? null : prev,
    );
    setLastSimulationWorkspaceProjectId((prev) =>
      prev === failedProjectId ? null : prev,
    );
    setCurrentWritingChapter((prev) =>
      prev?.projectId === failedProjectId ? null : prev,
    );
    setCurrentKnowledgeEntry((prev) =>
      prev?.projectId === failedProjectId ? null : prev,
    );
  }

  /** Writing: remember open project; null = intentional leave to list. */
  function rememberWritingWorkspaceProjectId(projectId: string | null) {
    setLastWritingWorkspaceProjectId(projectId);
  }

  /** Knowledge: remember open project; null = intentional leave to list. */
  function rememberKnowledgeWorkspaceProjectId(projectId: string | null) {
    setLastKnowledgeWorkspaceProjectId(projectId);
  }

  /** Simulation: remember open project; null = intentional leave to list. */
  function rememberSimulationWorkspaceProjectId(projectId: string | null) {
    setLastSimulationWorkspaceProjectId(projectId);
  }

  async function handleNavigate(page: AppPage) {
    if (page === activePage || navigating) {
      return;
    }
    if (shouldBlockNavigateDuringRestore(restoreBusy, page, activePage)) {
      return;
    }
    if (activePage === "writing" || activePage === "knowledge") {
      setNavigating(true);
      try {
        const allowed = await requestLeaveWorkspace();
        if (!allowed) {
          return;
        }
      } finally {
        setNavigating(false);
      }
    }
    clearDeepLinks();
    setActivePage(page);
  }

  async function openKnowledgeEntry(
    projectId: string,
    entryId: string,
  ): Promise<boolean> {
    if (navigating || restoreBusy) {
      return false;
    }
    if (activePage === "writing" || activePage === "knowledge") {
      setNavigating(true);
      try {
        const allowed = await requestLeaveWorkspace();
        if (!allowed) {
          return false;
        }
      } finally {
        setNavigating(false);
      }
    }
    consumeWritingDeepLink();
    setWritingDeepLinkState(null);
    const link = { projectId, entryId };
    setKnowledgeDeepLink(link);
    setKnowledgeDeepLinkState(link);
    setLastKnowledgeWorkspaceProjectId(projectId);
    setActivePage("knowledge");
    return true;
  }

  async function openWritingChapter(
    projectId: string,
    chapterId: string,
  ): Promise<boolean> {
    if (navigating || restoreBusy) {
      return false;
    }
    if (activePage === "writing" || activePage === "knowledge") {
      setNavigating(true);
      try {
        const allowed = await requestLeaveWorkspace();
        if (!allowed) {
          return false;
        }
      } finally {
        setNavigating(false);
      }
    }
    consumeKnowledgeDeepLink();
    setKnowledgeDeepLinkState(null);
    const link = { projectId, chapterId };
    setWritingDeepLink(link);
    setWritingDeepLinkState(link);
    setLastWritingWorkspaceProjectId(projectId);
    setActivePage("writing");
    return true;
  }

  /** Open Writing workspace for a project (no specific chapter deep link). */
  async function openWritingProject(projectId: string): Promise<boolean> {
    if (navigating || restoreBusy) {
      return false;
    }
    if (activePage === "writing" || activePage === "knowledge") {
      setNavigating(true);
      try {
        const allowed = await requestLeaveWorkspace();
        if (!allowed) {
          return false;
        }
      } finally {
        setNavigating(false);
      }
    }
    consumeKnowledgeDeepLink();
    setKnowledgeDeepLinkState(null);
    consumeWritingDeepLink();
    setWritingDeepLinkState(null);
    setLastWritingWorkspaceProjectId(projectId);
    setActivePage("writing");
    return true;
  }

  /** Open Simulation workspace and focus a session (Agent navigation). */
  async function openSimulationSession(
    projectId: string,
    sessionId: string,
  ): Promise<boolean> {
    if (navigating || restoreBusy) {
      return false;
    }
    if (activePage === "writing" || activePage === "knowledge") {
      setNavigating(true);
      try {
        const allowed = await requestLeaveWorkspace();
        if (!allowed) {
          return false;
        }
      } finally {
        setNavigating(false);
      }
    }
    consumeKnowledgeDeepLink();
    setKnowledgeDeepLinkState(null);
    consumeWritingDeepLink();
    setWritingDeepLinkState(null);
    setLastSimulationWorkspaceProjectId(projectId);
    setSimulationFocus((prev) => ({
      projectId,
      sessionId,
      generation: (prev?.generation ?? 0) + 1,
    }));
    setActivePage("simulation");
    return true;
  }

  function handleSimulationFocusConsumed() {
    setSimulationFocus(null);
  }

  function handleKnowledgeDeepLinkConsumed() {
    consumeKnowledgeDeepLink();
    setKnowledgeDeepLinkState(null);
  }

  function handleWritingDeepLinkConsumed() {
    consumeWritingDeepLink();
    setWritingDeepLinkState(null);
  }

  useEffect(() => {
    return installWorkspaceSearchShortcut(() => ({
      focusAgentInput: () => {
        window.requestAnimationFrame(() => {
          agentWorkspaceRef.current?.focusInput();
        });
      },
    }));
  }, []);

  return (
    <>
      <AppShell
        activePage={activePage}
        onNavigate={(page) => void handleNavigate(page)}
        navigationLocked={restoreBusy}
        onScratchBriefSelectionChange={(selection) => {
          setCurrentScratchNote(selection.note);
          setCurrentStoryBrief(selection.brief);
        }}
        onAttachScratchToAgent={handleAttachScratchToAgent}
        onAttachBriefToAgent={handleAttachBriefToAgent}
        agentPanel={
          <AgentWorkspace
            ref={agentWorkspaceRef}
            restoreGeneration={restoreGeneration}
            currentWritingChapter={currentWritingChapter}
            currentKnowledgeEntry={currentKnowledgeEntry}
            currentScratchNote={currentScratchNote}
            currentStoryBrief={currentStoryBrief}
            boundProjectId={projectContext.agentBoundProjectId}
            onOpenWritingProject={openWritingProject}
            onOpenChapter={openWritingChapter}
            onOpenKnowledgeEntry={openKnowledgeEntry}
            onOpenSimulationSession={openSimulationSession}
          />
        }
      >
        {renderPage(activePage, {
          knowledgeDeepLink,
          writingDeepLink,
          lastWritingWorkspaceProjectId,
          lastKnowledgeWorkspaceProjectId,
          lastSimulationWorkspaceProjectId,
          simulationFocus,
          onKnowledgeDeepLinkConsumed: handleKnowledgeDeepLinkConsumed,
          onWritingDeepLinkConsumed: handleWritingDeepLinkConsumed,
          onSimulationFocusConsumed: handleSimulationFocusConsumed,
          onOpenKnowledgeEntry: openKnowledgeEntry,
          onOpenWritingChapter: openWritingChapter,
          onOpenWritingProject: openWritingProject,
          onWorkspaceProjectIdChange: reportRouteWorkspaceProjectId,
          onRememberWritingWorkspaceProjectId:
            rememberWritingWorkspaceProjectId,
          onRememberKnowledgeWorkspaceProjectId:
            rememberKnowledgeWorkspaceProjectId,
          onRememberSimulationWorkspaceProjectId:
            rememberSimulationWorkspaceProjectId,
          onWritingChapterChange: setCurrentWritingChapter,
          onKnowledgeEntryChange: setCurrentKnowledgeEntry,
          onAddSelectionToChat: handleAddSelectionToChat,
          onAttachChapterToAgent: handleAttachChapterToAgent,
          onAttachKnowledgeToAgent: handleAttachKnowledgeToAgent,
          onProjectDeleted: handleProjectDeleted,
          onProjectNotFound: handleProjectNotFound,
          onRestoreSucceeded: handleRestoreSucceeded,
          onRestoreBusyChange: setRestoreBusy,
        })}
      </AppShell>
      <EditorLeaveDialog />
      <AppUpdateHost />
    </>
  );
}

type PageCallbacks = {
  knowledgeDeepLink: KnowledgeDeepLink | null;
  writingDeepLink: WritingDeepLink | null;
  lastWritingWorkspaceProjectId: string | null;
  lastKnowledgeWorkspaceProjectId: string | null;
  lastSimulationWorkspaceProjectId: string | null;
  simulationFocus: {
    projectId: string;
    sessionId: string;
    generation: number;
  } | null;
  onKnowledgeDeepLinkConsumed: () => void;
  onWritingDeepLinkConsumed: () => void;
  onSimulationFocusConsumed: () => void;
  onOpenKnowledgeEntry: (projectId: string, entryId: string) => Promise<boolean>;
  onOpenWritingChapter: (projectId: string, chapterId: string) => Promise<boolean>;
  onOpenWritingProject: (projectId: string) => Promise<boolean>;
  onWorkspaceProjectIdChange: (projectId: string | null) => void;
  onRememberWritingWorkspaceProjectId: (projectId: string | null) => void;
  onRememberKnowledgeWorkspaceProjectId: (projectId: string | null) => void;
  onRememberSimulationWorkspaceProjectId: (projectId: string | null) => void;
  onWritingChapterChange: (chapter: AgentChapterAttach | null) => void;
  onKnowledgeEntryChange: (entry: AgentKnowledgeAttach | null) => void;
  onAddSelectionToChat: (input: {
    text: string;
    sourceLabel: string;
    projectId: string;
    chapterId: string;
  }) => void;
  onAttachChapterToAgent: (chapter: {
    projectId: string;
    chapterId: string;
    title: string;
  }) => void;
  onAttachKnowledgeToAgent: (entry: {
    projectId: string;
    entryId: string;
    title: string;
  }) => void;
  onProjectDeleted: (deletedProjectId: string) => void;
  onProjectNotFound: (failedProjectId: string) => void;
  onRestoreSucceeded: () => void;
  onRestoreBusyChange: (busy: boolean) => void;
};

function renderPage(page: AppPage, callbacks: PageCallbacks) {
  switch (page) {
    case "home":
      return (
        <HomePage
          onOpenWritingProject={callbacks.onOpenWritingProject}
          onOpenWritingChapter={callbacks.onOpenWritingChapter}
          onOpenKnowledgeEntry={callbacks.onOpenKnowledgeEntry}
        />
      );
    case "writing":
      return (
        <WritingPage
          deepLink={callbacks.writingDeepLink}
          restoreProjectId={callbacks.lastWritingWorkspaceProjectId}
          onDeepLinkConsumed={callbacks.onWritingDeepLinkConsumed}
          onWorkspaceProjectIdChange={callbacks.onWorkspaceProjectIdChange}
          onRememberWorkspaceProjectId={
            callbacks.onRememberWritingWorkspaceProjectId
          }
          onWritingChapterChange={callbacks.onWritingChapterChange}
          onAddSelectionToChat={callbacks.onAddSelectionToChat}
          onAttachChapterToAgent={callbacks.onAttachChapterToAgent}
          onProjectDeleted={callbacks.onProjectDeleted}
          onProjectNotFound={callbacks.onProjectNotFound}
          onOpenKnowledgeEntry={(projectId, entryId) =>
            void callbacks.onOpenKnowledgeEntry(projectId, entryId)
          }
        />
      );
    case "knowledge":
      return (
        <KnowledgePage
          deepLink={callbacks.knowledgeDeepLink}
          restoreProjectId={callbacks.lastKnowledgeWorkspaceProjectId}
          onDeepLinkConsumed={callbacks.onKnowledgeDeepLinkConsumed}
          onWorkspaceProjectIdChange={callbacks.onWorkspaceProjectIdChange}
          onRememberWorkspaceProjectId={
            callbacks.onRememberKnowledgeWorkspaceProjectId
          }
          onProjectDeleted={callbacks.onProjectDeleted}
          onProjectNotFound={callbacks.onProjectNotFound}
          onKnowledgeEntryChange={callbacks.onKnowledgeEntryChange}
          onAttachKnowledgeToAgent={callbacks.onAttachKnowledgeToAgent}
          onOpenWritingChapter={(projectId, chapterId) => {
            void callbacks.onOpenWritingChapter(projectId, chapterId);
          }}
        />
      );
    case "simulation":
      return (
        <SimulationPage
          restoreProjectId={callbacks.lastSimulationWorkspaceProjectId}
          focusSession={callbacks.simulationFocus}
          onFocusSessionConsumed={callbacks.onSimulationFocusConsumed}
          onWorkspaceProjectIdChange={callbacks.onWorkspaceProjectIdChange}
          onRememberWorkspaceProjectId={
            callbacks.onRememberSimulationWorkspaceProjectId
          }
          onProjectDeleted={callbacks.onProjectDeleted}
          onProjectNotFound={callbacks.onProjectNotFound}
          onOpenKnowledgeEntry={(projectId, entryId) =>
            void callbacks.onOpenKnowledgeEntry(projectId, entryId)
          }
        />
      );
    case "statistics":
      return (
        <StatisticsPage
          preferredProjectId={callbacks.lastWritingWorkspaceProjectId}
        />
      );
    case "settings":
      return (
        <SettingsPage
          onRestoreSucceeded={callbacks.onRestoreSucceeded}
          onRestoreBusyChange={callbacks.onRestoreBusyChange}
        />
      );
  }
}
