export const INLINE_COMPLETION_STORAGE_KEY =
  "virelai.editor.inlineCompletion.v1";

/** Default on so writers can try Ghost Text / future Copilot without hunting Settings. */
let inlineCompletionEnabled = true;
const listeners = new Set<(enabled: boolean) => void>();

export function getInlineCompletionEnabled(): boolean {
  return inlineCompletionEnabled;
}

export function setInlineCompletionState(enabled: boolean): void {
  if (inlineCompletionEnabled === enabled) {
    return;
  }
  inlineCompletionEnabled = enabled;
  for (const listener of listeners) {
    listener(enabled);
  }
}

export function subscribeInlineCompletion(
  listener: (enabled: boolean) => void,
): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function readStoredInlineCompletion(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): boolean | null {
  if (!storage) {
    return null;
  }
  try {
    const raw = storage.getItem(INLINE_COMPLETION_STORAGE_KEY);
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

export function writeStoredInlineCompletion(
  enabled: boolean,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  try {
    storage.setItem(INLINE_COMPLETION_STORAGE_KEY, enabled ? "1" : "0");
  } catch {
    // ignore
  }
}

export function resolveInitialInlineCompletion(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): boolean {
  return readStoredInlineCompletion(storage) ?? true;
}

export function setAndPersistInlineCompletion(enabled: boolean): void {
  writeStoredInlineCompletion(enabled);
  setInlineCompletionState(enabled);
}

export function bootstrapInlineCompletionPreference(): boolean {
  const enabled = resolveInitialInlineCompletion();
  setInlineCompletionState(enabled);
  return enabled;
}
