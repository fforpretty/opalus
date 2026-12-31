export const EDITOR_FONT_SCALE_STORAGE_KEY = "virelai.editor.fontScale";
export const EDITOR_LINE_HEIGHT_STORAGE_KEY = "virelai.editor.lineHeight";
export const EDITOR_FONT_FAMILY_STORAGE_KEY = "virelai.editor.fontFamily";

export type EditorFontScale = "sm" | "md" | "lg";
export type EditorLineHeight = "compact" | "comfortable";
export type EditorFontFamily =
  | "serif"
  | "sans"
  | "song"
  | "kai"
  | "hei"
  | "custom";

const FONT_SCALES: readonly EditorFontScale[] = ["sm", "md", "lg"];
const LINE_HEIGHTS: readonly EditorLineHeight[] = ["compact", "comfortable"];
/** Built-in presets shown in Settings (custom is listed separately when imported). */
export const EDITOR_FONT_FAMILIES: readonly Exclude<
  EditorFontFamily,
  "custom"
>[] = ["serif", "sans", "song", "kai", "hei"];

const FONT_SCALE_CSS: Record<EditorFontScale, string> = {
  sm: "0.95",
  md: "1.08",
  lg: "1.2",
};

const LINE_HEIGHT_CSS: Record<EditorLineHeight, string> = {
  compact: "1.45",
  comfortable: "1.7",
};

/** System stacks; Windows-first with macOS / cross-platform fallbacks. */
const FONT_FAMILY_CSS: Record<EditorFontFamily, string> = {
  serif: '"Georgia", "Songti SC", "SimSun", "Noto Serif SC", serif',
  sans: '"Segoe UI", "PingFang SC", "Microsoft YaHei UI", "Noto Sans SC", system-ui, sans-serif',
  song: '"SimSun", "Songti SC", "STSong", "Noto Serif SC", serif',
  kai: '"KaiTi", "STKaiti", "Kaiti SC", "Noto Serif SC", serif',
  hei: '"Microsoft YaHei", "PingFang SC", "SimHei", "Noto Sans SC", sans-serif',
  custom:
    '"VirelaiEditorCustom", "Georgia", "Songti SC", "SimSun", "Noto Serif SC", serif',
};

let fontScale: EditorFontScale = "md";
let lineHeight: EditorLineHeight = "comfortable";
let fontFamily: EditorFontFamily = "serif";
const fontListeners = new Set<(value: EditorFontScale) => void>();
const lineListeners = new Set<(value: EditorLineHeight) => void>();
const familyListeners = new Set<(value: EditorFontFamily) => void>();

export function isEditorFontScale(value: string): value is EditorFontScale {
  return (FONT_SCALES as readonly string[]).includes(value);
}

export function isEditorLineHeight(value: string): value is EditorLineHeight {
  return (LINE_HEIGHTS as readonly string[]).includes(value);
}

export function isEditorFontFamily(value: string): value is EditorFontFamily {
  return (
    value === "custom" ||
    (EDITOR_FONT_FAMILIES as readonly string[]).includes(value)
  );
}

export function getEditorFontScale(): EditorFontScale {
  return fontScale;
}

export function getEditorLineHeight(): EditorLineHeight {
  return lineHeight;
}

export function getEditorFontFamily(): EditorFontFamily {
  return fontFamily;
}

export function applyEditorTypography(
  nextFont: EditorFontScale = fontScale,
  nextLine: EditorLineHeight = lineHeight,
  nextFamily: EditorFontFamily = fontFamily,
  root: HTMLElement | null = typeof document !== "undefined"
    ? document.documentElement
    : null,
): void {
  if (!root) {
    return;
  }
  root.style.setProperty("--editor-font-scale", FONT_SCALE_CSS[nextFont]);
  root.style.setProperty("--editor-line-height", LINE_HEIGHT_CSS[nextLine]);
  root.style.setProperty("--editor-font-family", FONT_FAMILY_CSS[nextFamily]);
}

export function setEditorFontScaleState(value: EditorFontScale): void {
  if (fontScale === value) {
    return;
  }
  fontScale = value;
  for (const listener of fontListeners) {
    listener(value);
  }
}

export function setEditorLineHeightState(value: EditorLineHeight): void {
  if (lineHeight === value) {
    return;
  }
  lineHeight = value;
  for (const listener of lineListeners) {
    listener(value);
  }
}

export function setEditorFontFamilyState(value: EditorFontFamily): void {
  if (fontFamily === value) {
    return;
  }
  fontFamily = value;
  for (const listener of familyListeners) {
    listener(value);
  }
}

export function subscribeEditorFontScale(
  listener: (value: EditorFontScale) => void,
): () => void {
  fontListeners.add(listener);
  return () => {
    fontListeners.delete(listener);
  };
}

export function subscribeEditorLineHeight(
  listener: (value: EditorLineHeight) => void,
): () => void {
  lineListeners.add(listener);
  return () => {
    lineListeners.delete(listener);
  };
}

export function subscribeEditorFontFamily(
  listener: (value: EditorFontFamily) => void,
): () => void {
  familyListeners.add(listener);
  return () => {
    familyListeners.delete(listener);
  };
}

export function readStoredEditorFontScale(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): EditorFontScale | null {
  if (!storage) {
    return null;
  }
  try {
    const raw = storage.getItem(EDITOR_FONT_SCALE_STORAGE_KEY);
    if (raw && isEditorFontScale(raw)) {
      return raw;
    }
  } catch {
    // ignore
  }
  return null;
}

export function readStoredEditorLineHeight(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): EditorLineHeight | null {
  if (!storage) {
    return null;
  }
  try {
    const raw = storage.getItem(EDITOR_LINE_HEIGHT_STORAGE_KEY);
    if (raw && isEditorLineHeight(raw)) {
      return raw;
    }
  } catch {
    // ignore
  }
  return null;
}

export function readStoredEditorFontFamily(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): EditorFontFamily | null {
  if (!storage) {
    return null;
  }
  try {
    const raw = storage.getItem(EDITOR_FONT_FAMILY_STORAGE_KEY);
    if (raw && isEditorFontFamily(raw)) {
      return raw;
    }
  } catch {
    // ignore
  }
  return null;
}

export function writeStoredEditorFontScale(
  value: EditorFontScale,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  try {
    storage.setItem(EDITOR_FONT_SCALE_STORAGE_KEY, value);
  } catch {
    // ignore
  }
}

export function writeStoredEditorLineHeight(
  value: EditorLineHeight,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  try {
    storage.setItem(EDITOR_LINE_HEIGHT_STORAGE_KEY, value);
  } catch {
    // ignore
  }
}

export function writeStoredEditorFontFamily(
  value: EditorFontFamily,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  try {
    storage.setItem(EDITOR_FONT_FAMILY_STORAGE_KEY, value);
  } catch {
    // ignore
  }
}

export function resolveInitialEditorFontScale(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): EditorFontScale {
  return readStoredEditorFontScale(storage) ?? "md";
}

export function resolveInitialEditorLineHeight(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): EditorLineHeight {
  return readStoredEditorLineHeight(storage) ?? "comfortable";
}

export function resolveInitialEditorFontFamily(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): EditorFontFamily {
  return readStoredEditorFontFamily(storage) ?? "serif";
}

export function setAndPersistEditorFontScale(value: EditorFontScale): void {
  writeStoredEditorFontScale(value);
  setEditorFontScaleState(value);
  applyEditorTypography(value, lineHeight, fontFamily);
}

export function setAndPersistEditorLineHeight(value: EditorLineHeight): void {
  writeStoredEditorLineHeight(value);
  setEditorLineHeightState(value);
  applyEditorTypography(fontScale, value, fontFamily);
}

export function setAndPersistEditorFontFamily(value: EditorFontFamily): void {
  writeStoredEditorFontFamily(value);
  setEditorFontFamilyState(value);
  applyEditorTypography(fontScale, lineHeight, value);
}

export function bootstrapEditorTypography(): {
  fontScale: EditorFontScale;
  lineHeight: EditorLineHeight;
  fontFamily: EditorFontFamily;
} {
  const nextFont = resolveInitialEditorFontScale();
  const nextLine = resolveInitialEditorLineHeight();
  const nextFamily = resolveInitialEditorFontFamily();
  setEditorFontScaleState(nextFont);
  setEditorLineHeightState(nextLine);
  setEditorFontFamilyState(nextFamily);
  applyEditorTypography(nextFont, nextLine, nextFamily);
  return { fontScale: nextFont, lineHeight: nextLine, fontFamily: nextFamily };
}
