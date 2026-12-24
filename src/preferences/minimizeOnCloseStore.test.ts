import { describe, expect, it } from "vitest";
import {
  readStoredMinimizeOnClose,
  resolveInitialMinimizeOnClose,
  writeStoredMinimizeOnClose,
} from "./minimizeOnCloseStore";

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

describe("minimizeOnCloseStore", () => {
  it("defaults to false when unset", () => {
    expect(resolveInitialMinimizeOnClose(memoryStorage())).toBe(false);
  });

  it("round-trips true", () => {
    const storage = memoryStorage();
    writeStoredMinimizeOnClose(true, storage);
    expect(readStoredMinimizeOnClose(storage)).toBe(true);
    expect(resolveInitialMinimizeOnClose(storage)).toBe(true);
  });
});
