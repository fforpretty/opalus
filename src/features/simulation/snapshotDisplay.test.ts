import { describe, expect, it } from "vitest";
import type { SimulationParticipant } from "../../types/simulation";
import {
  parseParticipantSnapshot,
  participantKnowledgeTarget,
  participantSourceProject,
  participantSummaryLine,
} from "./snapshotDisplay";

function participant(
  snapshot_json: string,
  overrides: Partial<SimulationParticipant> = {},
): SimulationParticipant {
  return {
    id: "p1",
    session_id: "s1",
    knowledge_entry_id: "e1",
    display_name: "Ava",
    snapshot_json,
    snapshot_entry_updated_at: null,
    role: "npc",
    sort_order: 0,
    created_at: "2026-01-01T00:00:00Z",
    ...overrides,
  };
}

describe("snapshotDisplay", () => {
  it("reads summary from backend snapshot JSON without inventing fields", () => {
    const row = participant(
      JSON.stringify({
        knowledge_entry_id: "e1",
        name: "Ava",
        summary: "Quiet observer",
        content: "full",
        custom_fields: "{}",
        type_id: "t1",
        type_name: "Character",
        updated_at: "2026-01-01T00:00:00Z",
      }),
    );
    expect(parseParticipantSnapshot(row)?.name).toBe("Ava");
    expect(participantSummaryLine(row)).toBe("Quiet observer");
  });

  it("tolerates corrupt snapshot JSON", () => {
    const row = participant("{not-json");
    expect(parseParticipantSnapshot(row)).toBeNull();
    expect(participantSummaryLine(row)).toBe("");
  });

  it("reads source project from snapshot when present", () => {
    const withProject = participant(
      JSON.stringify({
        knowledge_entry_id: "e1",
        name: "Ava",
        summary: "Quiet",
        content: "full",
        custom_fields: "{}",
        type_id: "t1",
        type_name: "Character",
        project_id: "p-other",
        project_name: "Book B",
        updated_at: "2026-01-01T00:00:00Z",
      }),
    );
    expect(participantSourceProject(withProject)).toBe("Book B");
    const legacy = participant(
      JSON.stringify({
        knowledge_entry_id: "e1",
        name: "Ava",
        summary: "Quiet",
        content: "full",
        custom_fields: "{}",
        type_id: "t1",
        type_name: "Character",
        updated_at: "2026-01-01T00:00:00Z",
      }),
    );
    expect(participantSourceProject(legacy)).toBe("");
  });

  it("resolves knowledge deep-link from snapshot project or fallback", () => {
    const cross = participant(
      JSON.stringify({
        knowledge_entry_id: "e1",
        name: "Ava",
        summary: "Quiet",
        content: "full",
        custom_fields: "{}",
        type_id: "t1",
        type_name: "Character",
        project_id: "p-other",
        project_name: "Book B",
        updated_at: "2026-01-01T00:00:00Z",
      }),
    );
    expect(participantKnowledgeTarget(cross, "p-current")).toEqual({
      projectId: "p-other",
      entryId: "e1",
    });

    const legacy = participant(
      JSON.stringify({
        knowledge_entry_id: "e1",
        name: "Ava",
        summary: "Quiet",
        content: "full",
        custom_fields: "{}",
        type_id: "t1",
        type_name: "Character",
        updated_at: "2026-01-01T00:00:00Z",
      }),
    );
    expect(participantKnowledgeTarget(legacy, "p-current")).toEqual({
      projectId: "p-current",
      entryId: "e1",
    });

    const manual = participant("{}", {
      knowledge_entry_id: null,
    });
    expect(participantKnowledgeTarget(manual, "p-current")).toBeNull();
  });
});
