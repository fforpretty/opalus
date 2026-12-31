/**
 * Layout preference for the AppShell docked Agent Workspace (ADR-028).
 * Conversation / search ephemeral state lives in AgentWorkspace (memory only).
 */

export const AGENT_PANEL_STORAGE_KEY = "virelai.agent.panelExpanded";

/** Fixed width when the panel is expanded (px). */
export const AGENT_PANEL_WIDTH_PX = 300;

let agentPanelExpanded = true;
const listeners = new Set<(expanded: boolean) => void>();

export function getAgentPanelExpanded(): boolean {
  return agentPanelExpanded;
}

export function setAgentPanelExpandedState(expanded: boolean): void {
  if (agentPanelExpanded === expanded) {
    return;
  }
  agentPanelExpanded = expanded;
  for (const listener of listeners) {
    listener(expanded);
  }
}

export function subscribeAgentPanelExpanded(
  listener: (expanded: boolean) => void,
): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function readStoredAgentPanelExpanded(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): boolean | null {
  if (!storage) {
    return null;
  }
  try {
    const raw = storage.getItem(AGENT_PANEL_STORAGE_KEY);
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

export function writeStoredAgentPanelExpanded(
  expanded: boolean,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  try {
    storage.setItem(AGENT_PANEL_STORAGE_KEY, expanded ? "1" : "0");
  } catch {
    // ignore
  }
}

/**
 * Resolve initial expanded flag.
 * Stored preference wins; otherwise expand by default (matches Settings copy).
 */
export function resolveInitialAgentPanelExpanded(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): boolean {
  return readStoredAgentPanelExpanded(storage) ?? true;
}

export function setAndPersistAgentPanelExpanded(expanded: boolean): void {
  writeStoredAgentPanelExpanded(expanded);
  setAgentPanelExpandedState(expanded);
}

export function bootstrapAgentPanelPreference(): boolean {
  const expanded = resolveInitialAgentPanelExpanded();
  setAgentPanelExpandedState(expanded);
  return expanded;
}
