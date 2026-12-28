import { beforeEach, describe, expect, it } from "vitest";
import {
  clearAllScratchAttaches,
  clearScratchAttaches,
  getScratchAttaches,
  MAX_AGENT_SCRATCH_ATTACHES,
  removeScratchAttach,
  removeScratchAttachEverywhere,
  resolveFocusedScratchNotesForSubmit,
  tryAttachScratchNote,
} from "./agentScratchAttach";

describe("agentScratchAttach", () => {
  beforeEach(() => {
    clearAllScratchAttaches();
  });

  it("attaches up to max then rejects", () => {
    const session = "s1";
    for (let i = 0; i < MAX_AGENT_SCRATCH_ATTACHES; i += 1) {
      const result = tryAttachScratchNote(session, {
        noteId: `n${i}`,
        title: `Note ${i}`,
      });
      expect(result.ok).toBe(true);
    }
    const overflow = tryAttachScratchNote(session, {
      noteId: "n-extra",
      title: "Extra",
    });
    expect(overflow.ok).toBe(false);
    if (!overflow.ok) {
      expect(overflow.reason).toBe("max");
    }
    expect(getScratchAttaches(session)).toHaveLength(3);
  });

  it("rejects duplicates", () => {
    tryAttachScratchNote("s1", { noteId: "n1", title: "One" });
    const dup = tryAttachScratchNote("s1", {
      noteId: "n1",
      title: "One again",
    });
    expect(dup.ok).toBe(false);
    if (!dup.ok) {
      expect(dup.reason).toBe("duplicate");
    }
  });

  it("removes per session and everywhere", () => {
    tryAttachScratchNote("s1", { noteId: "n1", title: "A" });
    tryAttachScratchNote("s2", { noteId: "n1", title: "A" });
    removeScratchAttach("s1", "n1");
    expect(getScratchAttaches("s1")).toEqual([]);
    expect(getScratchAttaches("s2")).toHaveLength(1);
    removeScratchAttachEverywhere("n1");
    expect(getScratchAttaches("s2")).toEqual([]);
    clearScratchAttaches("s2");
  });

  it("defaults to the open scratch note when no chips are attached", () => {
    const current = { noteId: "n-open", title: "Open" };
    expect(resolveFocusedScratchNotesForSubmit([], current)).toEqual([current]);
    expect(resolveFocusedScratchNotesForSubmit([], null)).toEqual([]);
    expect(
      resolveFocusedScratchNotesForSubmit(
        [{ noteId: "n1", title: "Pinned" }],
        current,
      ),
    ).toEqual([{ noteId: "n1", title: "Pinned" }]);
  });
});
