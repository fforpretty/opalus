export const MINIMIZE_ON_CLOSE_KEY = "virelai.window.minimizeOnClose";

let minimizeOnClose = false;
const listeners = new Set<(enabled: boolean) => void>();

export function getMinimizeOnClose(): boolean {
  return minimizeOnClose;
}

export function setMinimizeOnCloseState(enabled: boolean): void {
  if (minimizeOnClose === enabled) {
    return;
  }
  minimizeOnClose = enabled;
  for (const listener of listeners) {
    listener(enabled);
  }
}

export function subscribeMinimizeOnClose(
  listener: (enabled: boolean) => void,
): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function readStoredMinimizeOnClose(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): boolean | null {
  if (!storage) {
    return null;
  }
  try {
    const raw = storage.getItem(MINIMIZE_ON_CLOSE_KEY);
    if (raw === "0" || raw === "false") {
      return false;
    }
    if (raw === "1" || raw === "true") {
      return true;
    }
  } catch {
    // ignore
  }
  return null;
}

export function writeStoredMinimizeOnClose(
  enabled: boolean,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  try {
    storage.setItem(MINIMIZE_ON_CLOSE_KEY, enabled ? "1" : "0");
  } catch {
    // ignore
  }
}

export function resolveInitialMinimizeOnClose(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): boolean {
  return readStoredMinimizeOnClose(storage) ?? false;
}

export function setAndPersistMinimizeOnClose(enabled: boolean): void {
  writeStoredMinimizeOnClose(enabled);
  setMinimizeOnCloseState(enabled);
}

export function bootstrapMinimizeOnClosePreference(): boolean {
  const enabled = resolveInitialMinimizeOnClose();
  setMinimizeOnCloseState(enabled);
  return enabled;
}
