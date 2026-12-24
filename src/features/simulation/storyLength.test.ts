import { describe, expect, it } from "vitest";
import type { SimulationMessage } from "../../types/simulation";
import {
  countGeneratedStoryChars,
  isSimulationStoryLength,
  storyLengthProgress,
  STORY_LENGTH_CAPS,
} from "./storyLength";

function msg(
  overrides: Partial<SimulationMessage> &
    Pick<SimulationMessage, "speaker" | "content">,
): SimulationMessage {
  return {
    id: "m1",
    session_id: "s1",
    parent_message_id: null,
    seq: 0,
    participant_id: null,
    status: "complete",
    response_group_id: "g1",
    version_index: 1,
    is_active_version: true,
    created_at: "t",
    updated_at: "t",
    ...overrides,
  };
}

describe("storyLength", () => {
  it("parses known tiers including unlimited", () => {
    expect(isSimulationStoryLength("short")).toBe(true);
    expect(isSimulationStoryLength("unlimited")).toBe(true);
    expect(isSimulationStoryLength("huge")).toBe(false);
  });

  it("counts only active complete assistant text", () => {
    const used = countGeneratedStoryChars([
      msg({ speaker: "user", content: "导演介入不计入" }),
      msg({ speaker: "director", content: "指令也不计入" }),
      msg({ speaker: "assistant", content: "甲乙丙" }),
      msg({
        id: "old",
        speaker: "assistant",
        content: "旧版很长很长",
        is_active_version: false,
      }),
      msg({
        id: "pending",
        speaker: "assistant",
        content: "生成中",
        status: "pending",
      }),
    ]);
    expect(used).toBe(3);
  });

  it("reports soft warn and hard cap against fixed tiers", () => {
    const shortCap = STORY_LENGTH_CAPS.short!;
    const soft = storyLengthProgress("short", Math.ceil(shortCap * 0.85));
    expect(soft.softWarn).toBe(true);
    expect(soft.atCap).toBe(false);

    const hard = storyLengthProgress("short", shortCap);
    expect(hard.atCap).toBe(true);
    expect(hard.softWarn).toBe(false);

    const open = storyLengthProgress("unlimited", 999_999);
    expect(open.cap).toBeNull();
    expect(open.atCap).toBe(false);
  });
});
