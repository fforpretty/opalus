export const UI_FONT_SIZE_STORAGE_KEY = "virelai.ui.fontSize";

export type UiFontSize = "sm" | "md" | "lg" | "xl";

const UI_FONT_SIZES: readonly UiFontSize[] = ["sm", "md", "lg", "xl"];

/** Multiplier applied to the 16px root so rem-based chrome scales together. */
const UI_FONT_SCALE_CSS: Record<UiFontSize, string> = {
  sm: "0.9",
  md: "1",
  lg: "1.1",
  xl: "1.2",
};

let uiFontSize: UiFontSize = "md";
const listeners = new Set<(value: UiFontSize) => void>();

export function isUiFontSize(value: string): value is UiFontSize {
  return (UI_FONT_SIZES as readonly string[]).includes(value);
}

export function getUiFontSize(): UiFontSize {
  return uiFontSize;
}

export function applyUiFontSize(
  value: UiFontSize = uiFontSize,
  root: HTMLElement | null = typeof document !== "undefined"
    ? document.documentElement
    : null,
): void {
  if (!root) {
    return;
  }
  root.style.setProperty("--ui-font-scale", UI_FONT_SCALE_CSS[value]);
  root.dataset.uiFontSize = value;
}

export function setUiFontSizeState(value: UiFontSize): void {
  if (uiFontSize === value) {
    return;
  }
  uiFontSize = value;
  for (const listener of listeners) {
    listener(value);
  }
}

export function subscribeUiFontSize(
  listener: (value: UiFontSize) => void,
): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function readStoredUiFontSize(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): UiFontSize | null {
  if (!storage) {
    return null;
  }
  try {
    const raw = storage.getItem(UI_FONT_SIZE_STORAGE_KEY);
    if (raw && isUiFontSize(raw)) {
      return raw;
    }
  } catch {
    // ignore
  }
  return null;
}

export function writeStoredUiFontSize(
  value: UiFontSize,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  try {
    storage.setItem(UI_FONT_SIZE_STORAGE_KEY, value);
  } catch {
    // ignore
  }
}

export function resolveInitialUiFontSize(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): UiFontSize {
  return readStoredUiFontSize(storage) ?? "md";
}

export function setAndPersistUiFontSize(value: UiFontSize): void {
  writeStoredUiFontSize(value);
  setUiFontSizeState(value);
  applyUiFontSize(value);
}

export function bootstrapUiFontSize(): UiFontSize {
  const next = resolveInitialUiFontSize();
  setUiFontSizeState(next);
  applyUiFontSize(next);
  return next;
}
