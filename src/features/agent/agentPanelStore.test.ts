import { describe, expect, it } from "vitest";
import {
  AGENT_PANEL_STORAGE_KEY,
  readStoredAgentPanelExpanded,
  resolveInitialAgentPanelExpanded,
  writeStoredAgentPanelExpanded,
} from "./agentPanelStore";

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

describe("agentPanelStore", () => {
  it("persists and reads preference", () => {
    const storage = memoryStorage();
    writeStoredAgentPanelExpanded(true, storage);
    expect(storage.getItem(AGENT_PANEL_STORAGE_KEY)).toBe("1");
    expect(readStoredAgentPanelExpanded(storage)).toBe(true);
    writeStoredAgentPanelExpanded(false, storage);
    expect(readStoredAgentPanelExpanded(storage)).toBe(false);
  });

  it("stored preference overrides the expand-by-default fallback", () => {
    expect(
      resolveInitialAgentPanelExpanded(
        memoryStorage({ [AGENT_PANEL_STORAGE_KEY]: "1" }),
      ),
    ).toBe(true);
    expect(
      resolveInitialAgentPanelExpanded(
        memoryStorage({ [AGENT_PANEL_STORAGE_KEY]: "0" }),
      ),
    ).toBe(false);
  });

  it("defaults to expanded when nothing is stored", () => {
    expect(resolveInitialAgentPanelExpanded(memoryStorage())).toBe(true);
  });
});
