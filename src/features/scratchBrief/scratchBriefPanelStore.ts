/**
 * Layout preference for the AppShell docked 随记/简纲 panel (ADR-045).
 */

export const SCRATCH_BRIEF_PANEL_STORAGE_KEY = "opalus.scratchBrief.panelExpanded";

let scratchBriefPanelExpanded = false;
const listeners = new Set<(expanded: boolean) => void>();

export function getScratchBriefPanelExpanded(): boolean {
  return scratchBriefPanelExpanded;
}

export function setScratchBriefPanelExpandedState(expanded: boolean): void {
  if (scratchBriefPanelExpanded === expanded) {
    return;
  }
  scratchBriefPanelExpanded = expanded;
  for (const listener of listeners) {
    listener(expanded);
  }
}

export function subscribeScratchBriefPanelExpanded(
  listener: (expanded: boolean) => void,
): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function readStoredScratchBriefPanelExpanded(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): boolean | null {
  if (!storage) {
    return null;
  }
  try {
    const raw = storage.getItem(SCRATCH_BRIEF_PANEL_STORAGE_KEY);
    if (raw === "1" || raw === "true") {
      return true;
    }
    if (raw === "0" || raw === "false") {
      return false;
    }
  } catch {
    // ignore
  }
  return null;
}

export function writeStoredScratchBriefPanelExpanded(
  expanded: boolean,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  try {
    storage.setItem(SCRATCH_BRIEF_PANEL_STORAGE_KEY, expanded ? "1" : "0");
  } catch {
    // ignore
  }
}

/** Stored preference wins; default collapsed so the shell stays uncrowded. */
export function resolveInitialScratchBriefPanelExpanded(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): boolean {
  return readStoredScratchBriefPanelExpanded(storage) ?? false;
}

export function setAndPersistScratchBriefPanelExpanded(expanded: boolean): void {
  writeStoredScratchBriefPanelExpanded(expanded);
  setScratchBriefPanelExpandedState(expanded);
}

export function bootstrapScratchBriefPanelPreference(): boolean {
  const expanded = resolveInitialScratchBriefPanelExpanded();
  setScratchBriefPanelExpandedState(expanded);
  return expanded;
}
