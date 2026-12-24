import { describe, expect, it } from "vitest";
import {
  readStoredUpdateCheckOnStartup,
  resolveInitialUpdateCheckOnStartup,
  writeStoredUpdateCheckOnStartup,
} from "./updateCheckStore";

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

describe("updateCheckStore", () => {
  it("defaults to true when unset", () => {
    expect(resolveInitialUpdateCheckOnStartup(memoryStorage())).toBe(true);
  });

  it("round-trips false", () => {
    const storage = memoryStorage();
    writeStoredUpdateCheckOnStartup(false, storage);
    expect(readStoredUpdateCheckOnStartup(storage)).toBe(false);
    expect(resolveInitialUpdateCheckOnStartup(storage)).toBe(false);
  });
});
