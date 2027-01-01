export const INLINE_COMPLETION_STORAGE_KEY_V1 =
  "virelai.editor.inlineCompletion.v1";
export const INLINE_COMPLETION_STORAGE_KEY =
  "virelai.editor.inlineCompletion.v2";

export type InlineCompletionPreferences = {
  /**
   * Alt+W manual trigger. Always on as a built-in writing tool;
   * kept in the shape for storage compatibility.
   */
  manual: true;
  /** Idle caret auto suggestions (user toggle). */
  auto: boolean;
};

const DEFAULT_PREFERENCES: InlineCompletionPreferences = {
  manual: true,
  auto: false,
};

let preferences: InlineCompletionPreferences = { ...DEFAULT_PREFERENCES };
const listeners = new Set<(value: InlineCompletionPreferences) => void>();

function normalize(
  value: { manual?: boolean; auto?: boolean } | null | undefined,
): InlineCompletionPreferences {
  return {
    manual: true,
    auto: Boolean(value?.auto),
  };
}

function notify(): void {
  const snapshot = { ...preferences };
  for (const listener of listeners) {
    listener(snapshot);
  }
}

export function getInlineCompletionPreferences(): InlineCompletionPreferences {
  return { ...preferences };
}

/** Manual is always available; auto may also be on. */
export function getInlineCompletionEnabled(): boolean {
  return true;
}

export function getInlineCompletionManualEnabled(): boolean {
  return true;
}

export function getInlineCompletionAutoEnabled(): boolean {
  return preferences.auto;
}

export function setInlineCompletionPreferencesState(
  next: InlineCompletionPreferences | { manual?: boolean; auto: boolean },
): void {
  const normalized = normalize(next);
  if (preferences.auto === normalized.auto) {
    return;
  }
  preferences = normalized;
  notify();
}

export function subscribeInlineCompletion(
  listener: (value: InlineCompletionPreferences) => void,
): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function parseV2(raw: string): InlineCompletionPreferences | null {
  try {
    const parsed = JSON.parse(raw) as Partial<InlineCompletionPreferences>;
    if (typeof parsed !== "object" || parsed == null) {
      return null;
    }
    if (typeof parsed.auto !== "boolean") {
      return null;
    }
    return normalize(parsed);
  } catch {
    return null;
  }
}

function readV1Boolean(
  storage: Pick<Storage, "getItem">,
): boolean | null {
  try {
    const raw = storage.getItem(INLINE_COMPLETION_STORAGE_KEY_V1);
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

export function readStoredInlineCompletion(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): InlineCompletionPreferences | null {
  if (!storage) {
    return null;
  }
  try {
    const rawV2 = storage.getItem(INLINE_COMPLETION_STORAGE_KEY);
    if (rawV2 != null) {
      const parsed = parseV2(rawV2);
      if (parsed) {
        return parsed;
      }
    }
  } catch {
    // ignore
  }

  const legacy = readV1Boolean(storage);
  if (legacy == null) {
    return null;
  }
  // v1 was a single switch; map it onto auto only. Manual stays built-in.
  return { manual: true, auto: legacy };
}

export function writeStoredInlineCompletion(
  value: InlineCompletionPreferences | { auto: boolean },
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  const normalized = normalize(value);
  try {
    storage.setItem(
      INLINE_COMPLETION_STORAGE_KEY,
      JSON.stringify(normalized satisfies InlineCompletionPreferences),
    );
  } catch {
    // ignore
  }
}

export function resolveInitialInlineCompletion(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): InlineCompletionPreferences {
  return readStoredInlineCompletion(storage) ?? { ...DEFAULT_PREFERENCES };
}

export function setAndPersistInlineCompletionAuto(enabled: boolean): void {
  const next = normalize({ auto: enabled });
  writeStoredInlineCompletion(next);
  setInlineCompletionPreferencesState(next);
}

/** @deprecated Manual is always on; this only toggles auto. */
export function setAndPersistInlineCompletion(enabled: boolean): void {
  setAndPersistInlineCompletionAuto(enabled);
}

export function bootstrapInlineCompletionPreference(): InlineCompletionPreferences {
  const resolved = resolveInitialInlineCompletion();
  preferences = resolved;
  notify();
  return resolved;
}
