import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type CSSProperties,
  type PointerEvent as ReactPointerEvent,
  type ReactElement,
  type ReactNode,
} from "react";
import { Header } from "../components/header/Header";
import { Sidebar } from "../components/sidebar/Sidebar";
import { WindowBar } from "../components/window/WindowBar";
import {
  getAgentPanelExpanded,
  subscribeAgentPanelExpanded,
} from "../features/agent/agentPanelStore";
import {
  ScratchBriefPanel,
  type ScratchBriefSelection,
} from "../features/scratchBrief/ScratchBriefPanel";
import {
  getScratchBriefPanelExpanded,
  subscribeScratchBriefPanelExpanded,
} from "../features/scratchBrief/scratchBriefPanelStore";
import { useLocale } from "../i18n";
import { getNavItem } from "../navigation/navItems";
import type { AppPage } from "../navigation/types";
import {
  getSidebarExpanded,
  subscribeSidebarExpanded,
} from "../preferences/sidebarExpandedStore";
import {
  agentColumnClassName,
  appShellRootClass,
  scratchColumnClassName,
} from "./appShellAgent";

const AGENT_WIDTH_STORAGE_KEY = "virelai.agent.width.v1";
const AGENT_DEFAULT_WIDTH = 320;
const AGENT_MIN_WIDTH = 264;
const AGENT_MAX_WIDTH = 520;

const SIDEBAR_WIDTH_STORAGE_KEY = "virelai.sidebar.width.v1";
const SIDEBAR_DEFAULT_WIDTH = 232;
const SIDEBAR_MIN_WIDTH = 168;
const SIDEBAR_MAX_WIDTH = 320;

const SCRATCH_WIDTH_STORAGE_KEY = "virelai.scratchBrief.width.v1";
const SCRATCH_DEFAULT_WIDTH = 340;
const SCRATCH_MIN_WIDTH = 280;
const SCRATCH_MAX_WIDTH = 520;

function readStoredWidth(
  key: string,
  fallback: number,
  min: number,
  max: number,
): number {
  try {
    const raw = localStorage.getItem(key);
    if (!raw) {
      return fallback;
    }
    const value = Number(raw);
    if (!Number.isFinite(value)) {
      return fallback;
    }
    return Math.min(max, Math.max(min, value));
  } catch {
    return fallback;
  }
}

type AppShellProps = {
  activePage: AppPage;
  onNavigate: (page: AppPage) => void;
  navigationLocked?: boolean;
  /** Always-mounted Global Agent panel. */
  agentPanel: ReactElement;
  /** Selected 随记 / 简纲 for Agent attach (workspace-global). */
  onScratchBriefSelectionChange?: (selection: ScratchBriefSelection) => void;
  onAttachScratchToAgent?: (note: { noteId: string; title: string }) => void;
  onAttachBriefToAgent?: (brief: { briefId: string; title: string }) => void;
  children: ReactNode;
};

export function AppShell({
  activePage,
  onNavigate,
  navigationLocked = false,
  agentPanel,
  onScratchBriefSelectionChange,
  onAttachScratchToAgent,
  onAttachBriefToAgent,
  children,
}: AppShellProps) {
  const { locale, t } = useLocale();
  const item = getNavItem(activePage, locale);
  const rootRef = useRef<HTMLDivElement>(null);
  const [agentExpanded, setAgentExpanded] = useState(() =>
    getAgentPanelExpanded(),
  );
  const [sidebarExpanded, setSidebarExpanded] = useState(() =>
    getSidebarExpanded(),
  );
  const [scratchExpanded, setScratchExpanded] = useState(() =>
    getScratchBriefPanelExpanded(),
  );
  const [agentWidth, setAgentWidth] = useState<number>(() =>
    readStoredWidth(
      AGENT_WIDTH_STORAGE_KEY,
      AGENT_DEFAULT_WIDTH,
      AGENT_MIN_WIDTH,
      AGENT_MAX_WIDTH,
    ),
  );
  const [sidebarWidth, setSidebarWidth] = useState<number>(() =>
    readStoredWidth(
      SIDEBAR_WIDTH_STORAGE_KEY,
      SIDEBAR_DEFAULT_WIDTH,
      SIDEBAR_MIN_WIDTH,
      SIDEBAR_MAX_WIDTH,
    ),
  );
  const [scratchWidth, setScratchWidth] = useState<number>(() =>
    readStoredWidth(
      SCRATCH_WIDTH_STORAGE_KEY,
      SCRATCH_DEFAULT_WIDTH,
      SCRATCH_MIN_WIDTH,
      SCRATCH_MAX_WIDTH,
    ),
  );
  const agentDragRef = useRef<{ startX: number; startWidth: number } | null>(
    null,
  );
  const sidebarDragRef = useRef<{ startX: number; startWidth: number } | null>(
    null,
  );
  const scratchDragRef = useRef<{ startX: number; startWidth: number } | null>(
    null,
  );

  useEffect(() => subscribeAgentPanelExpanded(setAgentExpanded), []);
  useEffect(() => subscribeSidebarExpanded(setSidebarExpanded), []);
  useEffect(
    () => subscribeScratchBriefPanelExpanded(setScratchExpanded),
    [],
  );

  const persistAgent = useCallback((next: number) => {
    try {
      localStorage.setItem(AGENT_WIDTH_STORAGE_KEY, String(next));
    } catch {
      // Ignore quota / private-mode failures.
    }
  }, []);

  const persistSidebar = useCallback((next: number) => {
    try {
      localStorage.setItem(SIDEBAR_WIDTH_STORAGE_KEY, String(next));
    } catch {
      // Ignore quota / private-mode failures.
    }
  }, []);

  const persistScratch = useCallback((next: number) => {
    try {
      localStorage.setItem(SCRATCH_WIDTH_STORAGE_KEY, String(next));
    } catch {
      // Ignore quota / private-mode failures.
    }
  }, []);

  const clampAgentWidth = useCallback((width: number) => {
    const viewport = rootRef.current?.clientWidth ?? window.innerWidth;
    const sideReserve = 720;
    const maxByViewport = Math.max(AGENT_MIN_WIDTH, viewport - sideReserve);
    return Math.min(
      AGENT_MAX_WIDTH,
      maxByViewport,
      Math.max(AGENT_MIN_WIDTH, width),
    );
  }, []);

  const clampSidebarWidth = useCallback((width: number) => {
    const viewport = rootRef.current?.clientWidth ?? window.innerWidth;
    const sideReserve = 640;
    const maxByViewport = Math.max(SIDEBAR_MIN_WIDTH, viewport - sideReserve);
    return Math.min(
      SIDEBAR_MAX_WIDTH,
      maxByViewport,
      Math.max(SIDEBAR_MIN_WIDTH, width),
    );
  }, []);

  const clampScratchWidth = useCallback((width: number) => {
    const viewport = rootRef.current?.clientWidth ?? window.innerWidth;
    const sideReserve = 720;
    const maxByViewport = Math.max(SCRATCH_MIN_WIDTH, viewport - sideReserve);
    return Math.min(
      SCRATCH_MAX_WIDTH,
      maxByViewport,
      Math.max(SCRATCH_MIN_WIDTH, width),
    );
  }, []);

  const applyAgentWidth = useCallback(
    (width: number, shouldPersist: boolean) => {
      const next = clampAgentWidth(width);
      setAgentWidth(next);
      if (shouldPersist) {
        persistAgent(next);
      }
    },
    [clampAgentWidth, persistAgent],
  );

  const applySidebarWidth = useCallback(
    (width: number, shouldPersist: boolean) => {
      const next = clampSidebarWidth(width);
      setSidebarWidth(next);
      if (shouldPersist) {
        persistSidebar(next);
      }
    },
    [clampSidebarWidth, persistSidebar],
  );

  const applyScratchWidth = useCallback(
    (width: number, shouldPersist: boolean) => {
      const next = clampScratchWidth(width);
      setScratchWidth(next);
      if (shouldPersist) {
        persistScratch(next);
      }
    },
    [clampScratchWidth, persistScratch],
  );

  useEffect(() => {
    function onResize() {
      setAgentWidth((prev) => clampAgentWidth(prev));
      setSidebarWidth((prev) => clampSidebarWidth(prev));
      setScratchWidth((prev) => clampScratchWidth(prev));
    }
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, [clampAgentWidth, clampSidebarWidth, clampScratchWidth]);

  function onAgentResizePointerDown(event: ReactPointerEvent<HTMLDivElement>) {
    if (event.button !== 0 || !agentExpanded) {
      return;
    }
    event.preventDefault();
    agentDragRef.current = { startX: event.clientX, startWidth: agentWidth };
    event.currentTarget.setPointerCapture(event.pointerId);
    document.body.classList.add("is-resizing-agent");
  }

  function onAgentResizePointerMove(event: ReactPointerEvent<HTMLDivElement>) {
    const drag = agentDragRef.current;
    if (!drag) {
      return;
    }
    applyAgentWidth(drag.startWidth - (event.clientX - drag.startX), false);
  }

  function onAgentResizePointerUp(event: ReactPointerEvent<HTMLDivElement>) {
    if (!agentDragRef.current) {
      return;
    }
    agentDragRef.current = null;
    document.body.classList.remove("is-resizing-agent");
    try {
      event.currentTarget.releasePointerCapture(event.pointerId);
    } catch {
      // Capture may already be released.
    }
    setAgentWidth((prev) => {
      const next = clampAgentWidth(prev);
      persistAgent(next);
      return next;
    });
  }

  function onSidebarResizePointerDown(
    event: ReactPointerEvent<HTMLDivElement>,
  ) {
    if (event.button !== 0 || !sidebarExpanded) {
      return;
    }
    event.preventDefault();
    sidebarDragRef.current = {
      startX: event.clientX,
      startWidth: sidebarWidth,
    };
    event.currentTarget.setPointerCapture(event.pointerId);
    document.body.classList.add("is-resizing-sidebar");
  }

  function onSidebarResizePointerMove(event: ReactPointerEvent<HTMLDivElement>) {
    const drag = sidebarDragRef.current;
    if (!drag) {
      return;
    }
    applySidebarWidth(drag.startWidth + (event.clientX - drag.startX), false);
  }

  function onSidebarResizePointerUp(event: ReactPointerEvent<HTMLDivElement>) {
    if (!sidebarDragRef.current) {
      return;
    }
    sidebarDragRef.current = null;
    document.body.classList.remove("is-resizing-sidebar");
    try {
      event.currentTarget.releasePointerCapture(event.pointerId);
    } catch {
      // Capture may already be released.
    }
    setSidebarWidth((prev) => {
      const next = clampSidebarWidth(prev);
      persistSidebar(next);
      return next;
    });
  }

  function onScratchResizePointerDown(
    event: ReactPointerEvent<HTMLDivElement>,
  ) {
    if (event.button !== 0 || !scratchExpanded) {
      return;
    }
    event.preventDefault();
    scratchDragRef.current = {
      startX: event.clientX,
      startWidth: scratchWidth,
    };
    event.currentTarget.setPointerCapture(event.pointerId);
    document.body.classList.add("is-resizing-scratch");
  }

  function onScratchResizePointerMove(
    event: ReactPointerEvent<HTMLDivElement>,
  ) {
    const drag = scratchDragRef.current;
    if (!drag) {
      return;
    }
    // Left-edge handle: drag left widens the panel (same as Agent).
    applyScratchWidth(drag.startWidth - (event.clientX - drag.startX), false);
  }

  function onScratchResizePointerUp(event: ReactPointerEvent<HTMLDivElement>) {
    if (!scratchDragRef.current) {
      return;
    }
    scratchDragRef.current = null;
    document.body.classList.remove("is-resizing-scratch");
    try {
      event.currentTarget.releasePointerCapture(event.pointerId);
    } catch {
      // Capture may already be released.
    }
    setScratchWidth((prev) => {
      const next = clampScratchWidth(prev);
      persistScratch(next);
      return next;
    });
  }

  return (
    <div className="app-window">
      <WindowBar />
      <div
        ref={rootRef}
        className={appShellRootClass({
          agentExpanded,
          sidebarExpanded,
          scratchExpanded,
        })}
        style={
          {
            "--agent-panel-width": agentExpanded ? `${agentWidth}px` : "0px",
            "--sidebar-width": sidebarExpanded ? `${sidebarWidth}px` : "0px",
            "--scratch-panel-width": scratchExpanded
              ? `${scratchWidth}px`
              : "0px",
          } as CSSProperties
        }
      >
        <div
          className={
            sidebarExpanded
              ? "app-shell__nav"
              : "app-shell__nav app-shell__nav--collapsed"
          }
        >
          {sidebarExpanded ? (
            <>
              <Sidebar
                activePage={activePage}
                onNavigate={onNavigate}
                navigationLocked={navigationLocked}
              />
              <div
                className="sidebar-resizer"
                role="separator"
                aria-orientation="vertical"
                aria-label={t("nav.resize")}
                tabIndex={0}
                onPointerDown={onSidebarResizePointerDown}
                onPointerMove={onSidebarResizePointerMove}
                onPointerUp={onSidebarResizePointerUp}
                onPointerCancel={onSidebarResizePointerUp}
                onKeyDown={(event) => {
                  if (event.key === "ArrowLeft") {
                    event.preventDefault();
                    applySidebarWidth(sidebarWidth - 16, true);
                  } else if (event.key === "ArrowRight") {
                    event.preventDefault();
                    applySidebarWidth(sidebarWidth + 16, true);
                  }
                }}
              />
            </>
          ) : null}
        </div>
        <div className="app-shell__main">
          <Header item={item} />
          <main className="app-shell__content">{children}</main>
        </div>
        <div className={scratchColumnClassName(scratchExpanded)}>
          {scratchExpanded ? (
            <>
              <div
                className="scratch-resizer"
                role="separator"
                aria-orientation="vertical"
                aria-label={t("scratchBrief.resize")}
                tabIndex={0}
                onPointerDown={onScratchResizePointerDown}
                onPointerMove={onScratchResizePointerMove}
                onPointerUp={onScratchResizePointerUp}
                onPointerCancel={onScratchResizePointerUp}
                onKeyDown={(event) => {
                  if (event.key === "ArrowLeft") {
                    event.preventDefault();
                    applyScratchWidth(scratchWidth + 24, true);
                  } else if (event.key === "ArrowRight") {
                    event.preventDefault();
                    applyScratchWidth(scratchWidth - 24, true);
                  }
                }}
              />
              <ScratchBriefPanel
                onSelectionChange={onScratchBriefSelectionChange}
                onAttachScratchToAgent={onAttachScratchToAgent}
                onAttachBriefToAgent={onAttachBriefToAgent}
              />
            </>
          ) : null}
        </div>
        <div className={agentColumnClassName(agentExpanded)}>
          {agentExpanded ? (
            <div
              className="agent-resizer"
              role="separator"
              aria-orientation="vertical"
              aria-label={t("agent.workspace.resize")}
              tabIndex={0}
              onPointerDown={onAgentResizePointerDown}
              onPointerMove={onAgentResizePointerMove}
              onPointerUp={onAgentResizePointerUp}
              onPointerCancel={onAgentResizePointerUp}
              onKeyDown={(event) => {
                if (event.key === "ArrowLeft") {
                  event.preventDefault();
                  applyAgentWidth(agentWidth + 24, true);
                } else if (event.key === "ArrowRight") {
                  event.preventDefault();
                  applyAgentWidth(agentWidth - 24, true);
                }
              }}
            />
          ) : null}
          {/* Keep AgentWorkspace mounted across collapse so review/keep state
              and composer draft are not reset by remount + stale snapshots. */}
          {agentPanel}
        </div>
      </div>
    </div>
  );
}
