import { describe, expect, it } from "vitest";
import type { SimulationMessage } from "../../types/simulation";
import {
  applyAssistantTimelineActivation,
  canRegenerateLatestAssistant,
  collapseMessagesForTimeline,
  completeAssistantVersions,
  latestTurnEditDraft,
} from "./responseVersions";

function msg(
  partial: Partial<SimulationMessage> &
    Pick<SimulationMessage, "id" | "seq" | "speaker">,
): SimulationMessage {
  return {
    session_id: "s1",
    parent_message_id: null,
    participant_id: null,
    content: partial.content ?? "",
    status: partial.status ?? "complete",
    response_group_id: partial.response_group_id ?? partial.id,
    version_index: partial.version_index ?? 1,
    is_active_version: partial.is_active_version ?? true,
    created_at: "t",
    updated_at: "t",
    ...partial,
  };
}

describe("responseVersions", () => {
  it("collapses inactive siblings and keeps active visible", () => {
    const messages = [
      msg({ id: "u1", seq: 0, speaker: "user", content: "hi" }),
      msg({
        id: "a1",
        seq: 1,
        speaker: "assistant",
        content: "v1",
        response_group_id: "g1",
        version_index: 1,
        is_active_version: false,
      }),
      msg({
        id: "a2",
        seq: 2,
        speaker: "assistant",
        content: "v2",
        response_group_id: "g1",
        version_index: 2,
        is_active_version: true,
      }),
    ];
    const collapsed = collapseMessagesForTimeline(messages);
    expect(collapsed.map((m) => m.id)).toEqual(["u1", "a2"]);
    expect(completeAssistantVersions(messages, "g1")).toHaveLength(2);
  });

  it("only allows regenerate on the latest complete active assistant", () => {
    const latest = msg({
      id: "a2",
      seq: 3,
      speaker: "assistant",
      content: "latest",
      response_group_id: "g2",
      is_active_version: true,
    });
    const messages = [
      msg({ id: "u1", seq: 0, speaker: "user", content: "one" }),
      msg({
        id: "a1",
        seq: 1,
        speaker: "assistant",
        content: "old",
        response_group_id: "g1",
      }),
      msg({ id: "u2", seq: 2, speaker: "user", content: "two" }),
      latest,
    ];
    expect(canRegenerateLatestAssistant(messages, false, false)?.id).toBe("a2");
    expect(canRegenerateLatestAssistant(messages, true, false)).toBeNull();
    expect(canRegenerateLatestAssistant(messages, false, true)).toBeNull();
  });

  it("collapses inactive user revisions and ignores them for regenerate gate", () => {
    const assistant = msg({
      id: "a1",
      seq: 1,
      speaker: "assistant",
      content: "reply",
      response_group_id: "ag",
      parent_message_id: "u1",
      is_active_version: true,
    });
    const messages = [
      msg({
        id: "u1",
        seq: 0,
        speaker: "user",
        content: "original",
        response_group_id: "ug",
        version_index: 1,
        is_active_version: true,
      }),
      assistant,
      msg({
        id: "u2",
        seq: 2,
        speaker: "user",
        content: "failed-edit",
        response_group_id: "ug",
        version_index: 2,
        is_active_version: false,
      }),
    ];
    expect(collapseMessagesForTimeline(messages).map((m) => m.id)).toEqual([
      "u1",
      "a1",
    ]);
    expect(canRegenerateLatestAssistant(messages, false, false)?.id).toBe("a1");
    expect(latestTurnEditDraft(messages, assistant)).toEqual({
      userText: "original",
      turnInstructions: "",
    });
  });

  it("version switch restores linked user and director on the timeline", () => {
    const messages = [
      msg({
        id: "d1",
        seq: 0,
        speaker: "director",
        content: "soft",
        response_group_id: "dg",
        version_index: 1,
        is_active_version: false,
      }),
      msg({
        id: "u1",
        seq: 1,
        speaker: "user",
        content: "original",
        response_group_id: "ug",
        parent_message_id: "d1",
        version_index: 1,
        is_active_version: false,
      }),
      msg({
        id: "a1",
        seq: 2,
        speaker: "assistant",
        content: "old-reply",
        response_group_id: "ag",
        parent_message_id: "u1",
        version_index: 1,
        is_active_version: false,
      }),
      msg({
        id: "d2",
        seq: 3,
        speaker: "director",
        content: "sharp",
        response_group_id: "dg",
        version_index: 2,
        is_active_version: true,
      }),
      msg({
        id: "u2",
        seq: 4,
        speaker: "user",
        content: "edited",
        response_group_id: "ug",
        parent_message_id: "d2",
        version_index: 2,
        is_active_version: true,
      }),
      msg({
        id: "a2",
        seq: 5,
        speaker: "assistant",
        content: "new-reply",
        response_group_id: "ag",
        parent_message_id: "u2",
        version_index: 2,
        is_active_version: true,
      }),
    ];
    expect(collapseMessagesForTimeline(messages).map((m) => m.id)).toEqual([
      "d2",
      "u2",
      "a2",
    ]);

    const switched = applyAssistantTimelineActivation(
      messages,
      messages.find((m) => m.id === "a1")!,
    );
    expect(collapseMessagesForTimeline(switched).map((m) => m.id)).toEqual([
      "d1",
      "u1",
      "a1",
    ]);
    expect(latestTurnEditDraft(switched, switched.find((m) => m.id === "a1")!)).toEqual({
      userText: "original",
      turnInstructions: "soft",
    });
  });
});
