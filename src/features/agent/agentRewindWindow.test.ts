import { describe, expect, it } from "vitest";
import {
  AGENT_REWIND_USER_TURN_LIMIT,
  isRewindableUserJournalIndex,
  recentRewindableUserIndexes,
} from "./agentRewindWindow";

describe("agentRewindWindow", () => {
  it("keeps only the last five user turns", () => {
    const journal = [
      { kind: "user_message" },
      { kind: "final_answer" },
      { kind: "user_message" },
      { kind: "final_answer" },
      { kind: "user_message" },
      { kind: "final_answer" },
      { kind: "user_message" },
      { kind: "final_answer" },
      { kind: "user_message" },
      { kind: "final_answer" },
      { kind: "user_message" },
      { kind: "final_answer" },
    ];
    expect(AGENT_REWIND_USER_TURN_LIMIT).toBe(5);
    expect(recentRewindableUserIndexes(journal)).toEqual([2, 4, 6, 8, 10]);
    expect(isRewindableUserJournalIndex(journal, 0)).toBe(false);
    expect(isRewindableUserJournalIndex(journal, 2)).toBe(true);
    expect(isRewindableUserJournalIndex(journal, 10)).toBe(true);
  });

  it("allows all turns when fewer than the limit", () => {
    const journal = [
      { kind: "user_message" },
      { kind: "final_answer" },
      { kind: "user_message" },
    ];
    expect(recentRewindableUserIndexes(journal)).toEqual([0, 2]);
  });
});
