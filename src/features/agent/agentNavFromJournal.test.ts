import { describe, expect, it } from "vitest";
import { collectAgentUiNavIntents } from "./agentNavFromJournal";
import type { AgentJournalEntry } from "../../types/agent";

describe("collectAgentUiNavIntents", () => {
  it("extracts open_writing_project / open_chapter / open_knowledge_entry / open_simulation_session", () => {
    const journal: AgentJournalEntry[] = [
      {
        kind: "tool_result",
        call_id: "c1",
        tool_id: "open_writing_project",
        ok: true,
        payload: {
          ok: true,
          action: "open_writing_project",
          project_id: "p1",
        },
      },
      {
        kind: "tool_result",
        call_id: "c2",
        tool_id: "open_chapter",
        ok: true,
        payload: {
          ok: true,
          action: "open_chapter",
          project_id: "p1",
          chapter_id: "ch1",
        },
      },
      {
        kind: "tool_result",
        call_id: "c3",
        tool_id: "open_knowledge_entry",
        ok: false,
        payload: { error: "nope" },
      },
      {
        kind: "tool_result",
        call_id: "c4",
        tool_id: "open_knowledge_entry",
        ok: true,
        payload: {
          ok: true,
          action: "open_knowledge_entry",
          project_id: "p1",
          entry_id: "e1",
        },
      },
      {
        kind: "tool_result",
        call_id: "c5",
        tool_id: "open_simulation_session",
        ok: true,
        payload: {
          ok: true,
          action: "open_simulation_session",
          project_id: "p1",
          session_id: "s1",
        },
      },
    ];
    expect(collectAgentUiNavIntents(journal)).toEqual([
      { kind: "writing_project", projectId: "p1", callId: "c1" },
      {
        kind: "chapter",
        projectId: "p1",
        chapterId: "ch1",
        callId: "c2",
      },
      {
        kind: "knowledge_entry",
        projectId: "p1",
        entryId: "e1",
        callId: "c4",
      },
      {
        kind: "simulation_session",
        projectId: "p1",
        sessionId: "s1",
        callId: "c5",
      },
    ]);
  });
});
