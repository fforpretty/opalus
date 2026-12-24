import { useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import {
  ContextMenu,
  type ContextMenuItem,
} from "../../components/ContextMenu";
import { Icon } from "../../components/Icon";
import { useContextMenu } from "../../components/useContextMenu";
import { useT } from "../../i18n";
import type { AgentSessionSummary } from "../../types/agent";

type AgentSessionListProps = {
  sessions: AgentSessionSummary[];
  activeSessionId: string | null;
  busy?: boolean;
  onSelect: (sessionId: string) => void;
  onCreate: () => void;
  onDelete: (sessionId: string) => void;
};

const DRAG_THRESHOLD_PX = 4;

export function AgentSessionList({
  sessions,
  activeSessionId,
  busy = false,
  onSelect,
  onCreate,
  onDelete,
}: AgentSessionListProps) {
  const t = useT();
  const { open, x, y, openAt, close } = useContextMenu();
  const [menuItems, setMenuItems] = useState<ContextMenuItem[]>([]);
  const itemsRef = useRef<HTMLUListElement>(null);
  const dragRef = useRef<{
    pointerId: number;
    startX: number;
    startScrollLeft: number;
    moved: boolean;
  } | null>(null);
  const suppressClickRef = useRef(false);
  const canDelete = sessions.length > 1;

  const handlePointerDown = (event: ReactPointerEvent<HTMLUListElement>) => {
    if (event.button !== 0) {
      return;
    }
    const target = event.target;
    if (
      target instanceof Element &&
      target.closest(".agent-session-list__delete")
    ) {
      return;
    }
    const el = itemsRef.current;
    if (!el) {
      return;
    }
    // Defer pointer capture until drag threshold so clicks (e.g. delete) still work.
    dragRef.current = {
      pointerId: event.pointerId,
      startX: event.clientX,
      startScrollLeft: el.scrollLeft,
      moved: false,
    };
  };

  const handlePointerMove = (event: ReactPointerEvent<HTMLUListElement>) => {
    const drag = dragRef.current;
    const el = itemsRef.current;
    if (!drag || !el || drag.pointerId !== event.pointerId) {
      return;
    }
    const delta = event.clientX - drag.startX;
    if (!drag.moved && Math.abs(delta) < DRAG_THRESHOLD_PX) {
      return;
    }
    if (!drag.moved) {
      el.setPointerCapture(event.pointerId);
      el.classList.add("is-dragging");
      drag.moved = true;
    }
    el.scrollLeft = drag.startScrollLeft - delta;
  };

  const endDrag = (event: ReactPointerEvent<HTMLUListElement>) => {
    const drag = dragRef.current;
    const el = itemsRef.current;
    if (!drag || drag.pointerId !== event.pointerId) {
      return;
    }
    if (drag.moved) {
      suppressClickRef.current = true;
    }
    dragRef.current = null;
    el?.classList.remove("is-dragging");
    if (el?.hasPointerCapture(event.pointerId)) {
      el.releasePointerCapture(event.pointerId);
    }
  };

  const handleSelect = (sessionId: string) => {
    if (suppressClickRef.current) {
      suppressClickRef.current = false;
      return;
    }
    onSelect(sessionId);
  };

  return (
    <div className="agent-session-list" aria-label={t("agent.sessions.title")}>
      <button
        type="button"
        className="agent-session-list__new"
        disabled={busy}
        title={t("agent.sessions.new")}
        aria-label={t("agent.sessions.new")}
        onClick={onCreate}
      >
        <Icon name="plus" size={14} />
      </button>
      <ul
        ref={itemsRef}
        className="agent-session-list__items"
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={endDrag}
        onPointerCancel={endDrag}
      >
        {sessions.map((session) => {
          const active = session.id === activeSessionId;
          return (
            <li key={session.id} className="agent-session-list__item">
              <div
                className={
                  active
                    ? "agent-session-list__chip agent-session-list__chip--active"
                    : "agent-session-list__chip"
                }
              >
                <button
                  type="button"
                  className="agent-session-list__select"
                  disabled={busy}
                  onClick={() => handleSelect(session.id)}
                  onContextMenu={(event) => {
                    if (busy || !canDelete) {
                      event.preventDefault();
                      return;
                    }
                    setMenuItems([
                      {
                        id: "delete",
                        label: t("agent.sessions.delete"),
                        danger: true,
                        onSelect: () => onDelete(session.id),
                      },
                    ]);
                    openAt(event);
                  }}
                >
                  <span className="agent-session-list__name">
                    {session.title}
                  </span>
                </button>
                {active && canDelete ? (
                  <button
                    type="button"
                    className="agent-session-list__delete"
                    disabled={busy}
                    title={t("agent.sessions.delete")}
                    aria-label={t("agent.sessions.delete")}
                    onPointerDown={(event) => event.stopPropagation()}
                    onClick={() => onDelete(session.id)}
                  >
                    <Icon name="close" size={12} />
                  </button>
                ) : null}
              </div>
            </li>
          );
        })}
      </ul>
      <ContextMenu
        open={open}
        x={x}
        y={y}
        items={menuItems}
        onClose={close}
        ariaLabel={t("agent.sessions.title")}
      />
    </div>
  );
}
