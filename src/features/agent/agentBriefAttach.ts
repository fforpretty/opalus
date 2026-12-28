/**
 * Per Agent chat session: story-brief context attaches (memory only).
 * Workspace-global (no project_id) — mirrors scratch attach.
 */

export type AgentBriefAttach = {
  briefId: string;
  title: string;
};

export const MAX_AGENT_BRIEF_ATTACHES = 3;

export type AttachBriefResult =
  | { ok: true; attaches: AgentBriefAttach[] }
  | {
      ok: false;
      reason: "duplicate" | "max" | "empty_session";
      attaches: AgentBriefAttach[];
    };

const attachesBySession = new Map<string, AgentBriefAttach[]>();
const listeners = new Set<() => void>();

function notify(): void {
  for (const listener of listeners) {
    listener();
  }
}

function cloneList(sessionId: string): AgentBriefAttach[] {
  return [...(attachesBySession.get(sessionId) ?? [])];
}

export function getBriefAttaches(sessionId: string): AgentBriefAttach[] {
  const id = sessionId.trim();
  if (!id) {
    return [];
  }
  return cloneList(id);
}

/**
 * Briefs to inject on Agent submit. Explicit chips win; when none are
 * attached, optionally fall back to the brief currently selected in the
 * docked panel (caller decides via deixis heuristics).
 */
export function resolveFocusedBriefsForSubmit(
  attached: readonly AgentBriefAttach[],
  currentStoryBrief: AgentBriefAttach | null | undefined,
): AgentBriefAttach[] {
  if (attached.length > 0) {
    return [...attached];
  }
  if (!currentStoryBrief) {
    return [];
  }
  const briefId = currentStoryBrief.briefId.trim();
  if (!briefId) {
    return [];
  }
  return [
    {
      briefId,
      title: currentStoryBrief.title.trim() || briefId,
    },
  ];
}

export function tryAttachStoryBrief(
  sessionId: string,
  attach: AgentBriefAttach,
): AttachBriefResult {
  const id = sessionId.trim();
  if (!id) {
    return { ok: false, reason: "empty_session", attaches: [] };
  }
  const briefId = attach.briefId.trim();
  const title = attach.title.trim() || briefId;
  if (!briefId) {
    return { ok: false, reason: "empty_session", attaches: cloneList(id) };
  }

  const current = cloneList(id);
  if (current.some((item) => item.briefId === briefId)) {
    return { ok: false, reason: "duplicate", attaches: current };
  }
  if (current.length >= MAX_AGENT_BRIEF_ATTACHES) {
    return { ok: false, reason: "max", attaches: current };
  }

  const next = [...current, { briefId, title }];
  attachesBySession.set(id, next);
  notify();
  return { ok: true, attaches: [...next] };
}

export function removeBriefAttach(
  sessionId: string,
  briefId: string,
): AgentBriefAttach[] {
  const id = sessionId.trim();
  if (!id) {
    return [];
  }
  const next = cloneList(id).filter((item) => item.briefId !== briefId);
  if (next.length === 0) {
    attachesBySession.delete(id);
  } else {
    attachesBySession.set(id, next);
  }
  notify();
  return next;
}

export function clearBriefAttaches(sessionId: string): void {
  const id = sessionId.trim();
  if (!id) {
    return;
  }
  if (attachesBySession.delete(id)) {
    notify();
  }
}

export function clearAllBriefAttaches(): void {
  if (attachesBySession.size === 0) {
    return;
  }
  attachesBySession.clear();
  notify();
}

export function removeBriefAttachEverywhere(briefId: string): void {
  const target = briefId.trim();
  if (!target) {
    return;
  }
  let changed = false;
  for (const [sessionId, list] of attachesBySession) {
    const next = list.filter((item) => item.briefId !== target);
    if (next.length !== list.length) {
      changed = true;
      if (next.length === 0) {
        attachesBySession.delete(sessionId);
      } else {
        attachesBySession.set(sessionId, next);
      }
    }
  }
  if (changed) {
    notify();
  }
}

export function subscribeBriefAttaches(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}
