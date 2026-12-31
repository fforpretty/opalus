export const ENTITY_HIGHLIGHT_STORAGE_KEY =
  "virelai.editor.entityHighlight.v1";

/** Default on so linked knowledge names are visible when relationships exist. */
let entityHighlightEnabled = true;
const listeners = new Set<(enabled: boolean) => void>();

export function getEntityHighlightEnabled(): boolean {
  return entityHighlightEnabled;
}

export function setEntityHighlightState(enabled: boolean): void {
  if (entityHighlightEnabled === enabled) {
    return;
  }
  entityHighlightEnabled = enabled;
  for (const listener of listeners) {
    listener(enabled);
  }
}

export function subscribeEntityHighlight(
  listener: (enabled: boolean) => void,
): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function readStoredEntityHighlight(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): boolean | null {
  if (!storage) {
    return null;
  }
  try {
    const raw = storage.getItem(ENTITY_HIGHLIGHT_STORAGE_KEY);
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

export function writeStoredEntityHighlight(
  enabled: boolean,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  try {
    storage.setItem(ENTITY_HIGHLIGHT_STORAGE_KEY, enabled ? "1" : "0");
  } catch {
    // ignore
  }
}

export function resolveInitialEntityHighlight(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): boolean {
  return readStoredEntityHighlight(storage) ?? true;
}

export function setAndPersistEntityHighlight(enabled: boolean): void {
  writeStoredEntityHighlight(enabled);
  setEntityHighlightState(enabled);
}

export function bootstrapEntityHighlightPreference(): boolean {
  const enabled = resolveInitialEntityHighlight();
  setEntityHighlightState(enabled);
  return enabled;
}
