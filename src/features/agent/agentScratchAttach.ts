/**
 * Per Agent chat session: scratch-note context attaches (memory only).
 * Workspace-global (no project_id) — mirrors chapter attach without project focus.
 */

export type AgentScratchAttach = {
  noteId: string;
  title: string;
};

export const MAX_AGENT_SCRATCH_ATTACHES = 3;

export type AttachScratchResult =
  | { ok: true; attaches: AgentScratchAttach[] }
  | {
      ok: false;
      reason: "duplicate" | "max" | "empty_session";
      attaches: AgentScratchAttach[];
    };

const attachesBySession = new Map<string, AgentScratchAttach[]>();
const listeners = new Set<() => void>();

function notify(): void {
  for (const listener of listeners) {
    listener();
  }
}

function cloneList(sessionId: string): AgentScratchAttach[] {
  return [...(attachesBySession.get(sessionId) ?? [])];
}

export function getScratchAttaches(sessionId: string): AgentScratchAttach[] {
  const id = sessionId.trim();
  if (!id) {
    return [];
  }
  return cloneList(id);
}

/**
 * Notes to inject on Agent submit. Explicit chips win; when none are
 * attached, optionally fall back to the scratch note currently selected
 * in the docked panel (caller decides via deixis heuristics).
 */
export function resolveFocusedScratchNotesForSubmit(
  attached: readonly AgentScratchAttach[],
  currentScratchNote: AgentScratchAttach | null | undefined,
): AgentScratchAttach[] {
  if (attached.length > 0) {
    return [...attached];
  }
  if (!currentScratchNote) {
    return [];
  }
  const noteId = currentScratchNote.noteId.trim();
  if (!noteId) {
    return [];
  }
  return [
    {
      noteId,
      title: currentScratchNote.title.trim() || noteId,
    },
  ];
}

export function tryAttachScratchNote(
  sessionId: string,
  attach: AgentScratchAttach,
): AttachScratchResult {
  const id = sessionId.trim();
  if (!id) {
    return { ok: false, reason: "empty_session", attaches: [] };
  }
  const noteId = attach.noteId.trim();
  const title = attach.title.trim() || noteId;
  if (!noteId) {
    return { ok: false, reason: "empty_session", attaches: cloneList(id) };
  }

  const current = cloneList(id);
  if (current.some((item) => item.noteId === noteId)) {
    return { ok: false, reason: "duplicate", attaches: current };
  }
  if (current.length >= MAX_AGENT_SCRATCH_ATTACHES) {
    return { ok: false, reason: "max", attaches: current };
  }

  const next = [...current, { noteId, title }];
  attachesBySession.set(id, next);
  notify();
  return { ok: true, attaches: [...next] };
}

export function removeScratchAttach(
  sessionId: string,
  noteId: string,
): AgentScratchAttach[] {
  const id = sessionId.trim();
  if (!id) {
    return [];
  }
  const next = cloneList(id).filter((item) => item.noteId !== noteId);
  if (next.length === 0) {
    attachesBySession.delete(id);
  } else {
    attachesBySession.set(id, next);
  }
  notify();
  return next;
}

export function clearScratchAttaches(sessionId: string): void {
  const id = sessionId.trim();
  if (!id) {
    return;
  }
  if (attachesBySession.delete(id)) {
    notify();
  }
}

export function clearAllScratchAttaches(): void {
  if (attachesBySession.size === 0) {
    return;
  }
  attachesBySession.clear();
  notify();
}

export function removeScratchAttachEverywhere(noteId: string): void {
  const target = noteId.trim();
  if (!target) {
    return;
  }
  let changed = false;
  for (const [sessionId, list] of attachesBySession) {
    const next = list.filter((item) => item.noteId !== target);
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

export function subscribeScratchAttaches(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}
