import type { StoryBrief } from "../types/scratch";
import { invokeCommand } from "./tauri";

export function listStoryBriefs(): Promise<StoryBrief[]> {
  return invokeCommand<StoryBrief[]>("list_story_briefs");
}

export function createStoryBrief(input?: {
  title?: string;
}): Promise<StoryBrief> {
  return invokeCommand<StoryBrief>("create_story_brief", {
    title: input?.title ?? null,
  });
}

export function updateStoryBrief(
  brief: Omit<StoryBrief, "sort_order" | "created_at" | "updated_at">,
): Promise<StoryBrief> {
  return invokeCommand<StoryBrief>("update_story_brief", {
    id: brief.id,
    title: brief.title,
    coreDesire: brief.core_desire,
    coreEvent: brief.core_event,
    coreMidpoint: brief.core_midpoint,
    coreEnding: brief.core_ending,
  });
}

export function deleteStoryBrief(id: string): Promise<void> {
  return invokeCommand<void>("delete_story_brief", { id });
}
