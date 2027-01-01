/** Voice dictation backend preference (localStorage). */

export const DICTATION_BACKEND_STORAGE_KEY = "virelai.voice.dictationBackend";

export type DictationBackend = "cloud" | "local";

const BACKENDS: readonly DictationBackend[] = ["cloud", "local"];

let dictationBackend: DictationBackend = "cloud";
const listeners = new Set<(value: DictationBackend) => void>();

export function isDictationBackend(value: string): value is DictationBackend {
  return (BACKENDS as readonly string[]).includes(value);
}

export function getDictationBackend(): DictationBackend {
  return dictationBackend;
}

export function setDictationBackendState(value: DictationBackend): void {
  if (dictationBackend === value) {
    return;
  }
  dictationBackend = value;
  for (const listener of listeners) {
    listener(value);
  }
}

export function subscribeDictationBackend(
  listener: (value: DictationBackend) => void,
): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function readStoredDictationBackend(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): DictationBackend | null {
  if (!storage) {
    return null;
  }
  const raw = storage.getItem(DICTATION_BACKEND_STORAGE_KEY);
  if (!raw || !isDictationBackend(raw)) {
    return null;
  }
  return raw;
}

export function writeStoredDictationBackend(
  value: DictationBackend,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  storage.setItem(DICTATION_BACKEND_STORAGE_KEY, value);
}

export function resolveInitialDictationBackend(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): DictationBackend {
  return readStoredDictationBackend(storage) ?? "cloud";
}

export function setAndPersistDictationBackend(value: DictationBackend): void {
  writeStoredDictationBackend(value);
  setDictationBackendState(value);
}

export function bootstrapDictationBackend(): DictationBackend {
  const next = resolveInitialDictationBackend();
  setDictationBackendState(next);
  return next;
}
