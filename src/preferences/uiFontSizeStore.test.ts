import { describe, expect, it } from "vitest";
import {
  UI_FONT_SIZE_STORAGE_KEY,
  isUiFontSize,
  readStoredUiFontSize,
  resolveInitialUiFontSize,
  writeStoredUiFontSize,
} from "./uiFontSizeStore";

function memoryStorage(initial: Record<string, string> = {}): Storage {
  const map = new Map<string, string>(Object.entries(initial));
  return {
    get length() {
      return map.size;
    },
    clear() {
      map.clear();
    },
    getItem(key: string) {
      return map.has(key) ? map.get(key)! : null;
    },
    key(index: number) {
      return [...map.keys()][index] ?? null;
    },
    removeItem(key: string) {
      map.delete(key);
    },
    setItem(key: string, value: string) {
      map.set(key, value);
    },
  };
}

describe("uiFontSizeStore", () => {
  it("defaults to md", () => {
    expect(resolveInitialUiFontSize(memoryStorage())).toBe("md");
  });

  it("validates values", () => {
    expect(isUiFontSize("sm")).toBe(true);
    expect(isUiFontSize("xl")).toBe(true);
    expect(isUiFontSize("xxl")).toBe(false);
  });

  it("persists font size", () => {
    const storage = memoryStorage();
    writeStoredUiFontSize("lg", storage);
    expect(storage.getItem(UI_FONT_SIZE_STORAGE_KEY)).toBe("lg");
    expect(readStoredUiFontSize(storage)).toBe("lg");
    expect(resolveInitialUiFontSize(storage)).toBe("lg");
  });
});
