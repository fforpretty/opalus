import { describe, expect, it } from "vitest";
import { createSimulationParticipant } from "./simulation";

describe("createSimulationParticipant payload", () => {
  it("accepts entry id without frontend snapshot_json", () => {
    const input = {
      sessionId: "session-1",
      knowledgeEntryId: "entry-1",
    } satisfies Parameters<typeof createSimulationParticipant>[0];

    expect("snapshot_json" in input).toBe(false);
    expect("snapshotJson" in input).toBe(false);
  });
});
