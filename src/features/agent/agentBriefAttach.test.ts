import { beforeEach, describe, expect, it } from "vitest";
import {
  clearAllBriefAttaches,
  clearBriefAttaches,
  getBriefAttaches,
  MAX_AGENT_BRIEF_ATTACHES,
  removeBriefAttach,
  removeBriefAttachEverywhere,
  resolveFocusedBriefsForSubmit,
  tryAttachStoryBrief,
} from "./agentBriefAttach";

describe("agentBriefAttach", () => {
  beforeEach(() => {
    clearAllBriefAttaches();
  });

  it("attaches up to max then rejects", () => {
    const session = "s1";
    for (let i = 0; i < MAX_AGENT_BRIEF_ATTACHES; i += 1) {
      const result = tryAttachStoryBrief(session, {
        briefId: `b${i}`,
        title: `Brief ${i}`,
      });
      expect(result.ok).toBe(true);
    }
    const overflow = tryAttachStoryBrief(session, {
      briefId: "b-extra",
      title: "Extra",
    });
    expect(overflow.ok).toBe(false);
    if (!overflow.ok) {
      expect(overflow.reason).toBe("max");
    }
    expect(getBriefAttaches(session)).toHaveLength(3);
  });

  it("rejects duplicates", () => {
    tryAttachStoryBrief("s1", { briefId: "b1", title: "One" });
    const dup = tryAttachStoryBrief("s1", {
      briefId: "b1",
      title: "One again",
    });
    expect(dup.ok).toBe(false);
    if (!dup.ok) {
      expect(dup.reason).toBe("duplicate");
    }
  });

  it("removes per session and everywhere", () => {
    tryAttachStoryBrief("s1", { briefId: "b1", title: "A" });
    tryAttachStoryBrief("s2", { briefId: "b1", title: "A" });
    removeBriefAttach("s1", "b1");
    expect(getBriefAttaches("s1")).toEqual([]);
    expect(getBriefAttaches("s2")).toHaveLength(1);
    removeBriefAttachEverywhere("b1");
    expect(getBriefAttaches("s2")).toEqual([]);
    clearBriefAttaches("s2");
  });

  it("defaults to the open story brief when no chips are attached", () => {
    const current = { briefId: "b-open", title: "Open" };
    expect(resolveFocusedBriefsForSubmit([], current)).toEqual([current]);
    expect(resolveFocusedBriefsForSubmit([], null)).toEqual([]);
    expect(
      resolveFocusedBriefsForSubmit(
        [{ briefId: "b1", title: "Pinned" }],
        current,
      ),
    ).toEqual([{ briefId: "b1", title: "Pinned" }]);
  });
});
