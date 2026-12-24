import type { SimulationMessage, SimulationStoryLength } from "../../types/simulation";

/** Must match Rust `SimulationStoryLength::generated_char_cap`. */
export const STORY_LENGTH_CAPS: Record<
  SimulationStoryLength,
  number | null
> = {
  short: 8_000,
  medium: 25_000,
  long: 60_000,
  unlimited: null,
};

/** Must match Rust `SimulationStoryLength::SOFT_WARN_RATIO`. */
export const STORY_LENGTH_SOFT_WARN_RATIO = 0.85;

export const STORY_LENGTHS: readonly SimulationStoryLength[] = [
  "short",
  "medium",
  "long",
  "unlimited",
] as const;

export function isSimulationStoryLength(
  value: string,
): value is SimulationStoryLength {
  return (STORY_LENGTHS as readonly string[]).includes(value);
}

/** Active complete assistant Unicode scalars (excludes user/director intervention). */
export function countGeneratedStoryChars(
  messages: readonly SimulationMessage[],
): number {
  let total = 0;
  for (const message of messages) {
    if (
      message.speaker === "assistant" &&
      message.status === "complete" &&
      message.is_active_version
    ) {
      total += [...message.content].length;
    }
  }
  return total;
}

export type StoryLengthProgress = {
  used: number;
  cap: number | null;
  ratio: number | null;
  softWarn: boolean;
  atCap: boolean;
};

export function storyLengthProgress(
  length: SimulationStoryLength,
  used: number,
): StoryLengthProgress {
  const cap = STORY_LENGTH_CAPS[length];
  if (cap == null || cap <= 0) {
    return {
      used,
      cap: null,
      ratio: null,
      softWarn: false,
      atCap: false,
    };
  }
  const ratio = used / cap;
  return {
    used,
    cap,
    ratio,
    softWarn: ratio >= STORY_LENGTH_SOFT_WARN_RATIO && used < cap,
    atCap: used >= cap,
  };
}
