import {
  clearEditorCustomFont,
  getEditorCustomFontMeta,
  importEditorFont,
  loadEditorCustomFont,
  type CustomEditorFontMeta,
} from "../services/editorFont";
import {
  getEditorFontFamily,
  setAndPersistEditorFontFamily,
} from "./editorTypographyStore";

/** CSS family name registered via FontFace for imported chapter body fonts. */
export const CUSTOM_EDITOR_FONT_CSS_FAMILY = "VirelaiEditorCustom";

export const EDITOR_CUSTOM_FONT_NAME_STORAGE_KEY =
  "virelai.editor.customFontName";

let customDisplayName: string | null = null;
let registeredFace: FontFace | null = null;
const listeners = new Set<(name: string | null) => void>();

export function getCustomEditorFontDisplayName(): string | null {
  return customDisplayName;
}

export function subscribeCustomEditorFontDisplayName(
  listener: (name: string | null) => void,
): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

function setCustomDisplayName(name: string | null): void {
  if (customDisplayName === name) {
    return;
  }
  customDisplayName = name;
  for (const listener of listeners) {
    listener(name);
  }
}

function writeStoredCustomName(
  name: string | null,
  storage: Pick<Storage, "setItem" | "removeItem"> | null = typeof localStorage !==
  "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  try {
    if (name) {
      storage.setItem(EDITOR_CUSTOM_FONT_NAME_STORAGE_KEY, name);
    } else {
      storage.removeItem(EDITOR_CUSTOM_FONT_NAME_STORAGE_KEY);
    }
  } catch {
    // ignore
  }
}

export function readStoredCustomEditorFontName(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): string | null {
  if (!storage) {
    return null;
  }
  try {
    const raw = storage.getItem(EDITOR_CUSTOM_FONT_NAME_STORAGE_KEY);
    const trimmed = raw?.trim();
    return trimmed ? trimmed : null;
  } catch {
    return null;
  }
}

function base64ToArrayBuffer(base64: string): ArrayBuffer {
  const binary = atob(base64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) {
    bytes[i] = binary.charCodeAt(i);
  }
  return bytes.buffer;
}

async function unregisterCustomFace(): Promise<void> {
  if (!registeredFace) {
    return;
  }
  try {
    if (typeof document !== "undefined" && document.fonts?.delete) {
      document.fonts.delete(registeredFace);
    }
  } catch {
    // ignore
  }
  registeredFace = null;
}

async function registerCustomFace(
  dataBase64: string,
): Promise<void> {
  if (typeof document === "undefined" || !document.fonts) {
    return;
  }
  await unregisterCustomFace();
  const face = new FontFace(
    CUSTOM_EDITOR_FONT_CSS_FAMILY,
    base64ToArrayBuffer(dataBase64),
  );
  await face.load();
  document.fonts.add(face);
  registeredFace = face;
}

export async function ensureCustomEditorFontLoaded(): Promise<boolean> {
  try {
    const payload = await loadEditorCustomFont();
    if (!payload) {
      await unregisterCustomFace();
      setCustomDisplayName(null);
      writeStoredCustomName(null);
      if (getEditorFontFamily() === "custom") {
        setAndPersistEditorFontFamily("serif");
      }
      return false;
    }
    await registerCustomFace(payload.data_base64);
    setCustomDisplayName(payload.display_name);
    writeStoredCustomName(payload.display_name);
    return true;
  } catch {
    await unregisterCustomFace();
    if (getEditorFontFamily() === "custom") {
      setAndPersistEditorFontFamily("serif");
    }
    return false;
  }
}

export async function bootstrapCustomEditorFont(): Promise<void> {
  const cached = readStoredCustomEditorFontName();
  if (cached) {
    setCustomDisplayName(cached);
  }
  try {
    const meta = await getEditorCustomFontMeta();
    if (!meta) {
      setCustomDisplayName(null);
      writeStoredCustomName(null);
      if (getEditorFontFamily() === "custom") {
        setAndPersistEditorFontFamily("serif");
      }
      return;
    }
    setCustomDisplayName(meta.display_name);
    writeStoredCustomName(meta.display_name);
  } catch {
    // Meta probe failed (e.g. web preview); keep cached name if any.
  }
  // Always register when a file exists so switching to Custom is immediate.
  await ensureCustomEditorFontLoaded();
}

export async function importAndApplyCustomEditorFont(
  path: string,
): Promise<CustomEditorFontMeta> {
  const meta = await importEditorFont(path);
  const loaded = await ensureCustomEditorFontLoaded();
  if (!loaded) {
    throw new Error("Failed to load imported font");
  }
  setAndPersistEditorFontFamily("custom");
  return meta;
}

export async function removeCustomEditorFont(): Promise<void> {
  await clearEditorCustomFont();
  await unregisterCustomFace();
  setCustomDisplayName(null);
  writeStoredCustomName(null);
  if (getEditorFontFamily() === "custom") {
    setAndPersistEditorFontFamily("serif");
  }
}
