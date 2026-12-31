export const UPDATE_CHECK_ON_STARTUP_KEY = "virelai.update.checkOnStartup";

let checkOnStartup = true;
const listeners = new Set<(enabled: boolean) => void>();

export function getUpdateCheckOnStartup(): boolean {
  return checkOnStartup;
}

export function setUpdateCheckOnStartupState(enabled: boolean): void {
  if (checkOnStartup === enabled) {
    return;
  }
  checkOnStartup = enabled;
  for (const listener of listeners) {
    listener(enabled);
  }
}

export function subscribeUpdateCheckOnStartup(
  listener: (enabled: boolean) => void,
): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function readStoredUpdateCheckOnStartup(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): boolean | null {
  if (!storage) {
    return null;
  }
  try {
    const raw = storage.getItem(UPDATE_CHECK_ON_STARTUP_KEY);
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

export function writeStoredUpdateCheckOnStartup(
  enabled: boolean,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  try {
    storage.setItem(UPDATE_CHECK_ON_STARTUP_KEY, enabled ? "1" : "0");
  } catch {
    // ignore
  }
}

export function resolveInitialUpdateCheckOnStartup(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): boolean {
  return readStoredUpdateCheckOnStartup(storage) ?? true;
}

export function setAndPersistUpdateCheckOnStartup(enabled: boolean): void {
  writeStoredUpdateCheckOnStartup(enabled);
  setUpdateCheckOnStartupState(enabled);
}

export function bootstrapUpdateCheckPreference(): boolean {
  const enabled = resolveInitialUpdateCheckOnStartup();
  setUpdateCheckOnStartupState(enabled);
  return enabled;
}
