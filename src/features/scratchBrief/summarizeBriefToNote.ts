import type { StoryBrief } from "../../types/scratch";

export type BriefCoreLabels = {
  desire: string;
  event: string;
  midpoint: string;
  ending: string;
};

/** Fold a four-kernel brief into scratch-note title + markdown body. */
export function summarizeBriefToNote(
  brief: Pick<
    StoryBrief,
    "title" | "core_desire" | "core_event" | "core_midpoint" | "core_ending"
  >,
  labels: BriefCoreLabels,
  untitledFallback: string,
): { title: string; body: string } {
  const sections: Array<{ heading: string; body: string }> = [
    { heading: labels.desire, body: brief.core_desire },
    { heading: labels.event, body: brief.core_event },
    { heading: labels.midpoint, body: brief.core_midpoint },
    { heading: labels.ending, body: brief.core_ending },
  ];

  const blocks = sections
    .map(({ heading, body }) => {
      const trimmed = body.trim();
      return trimmed.length > 0 ? `## ${heading}\n\n${trimmed}` : null;
    })
    .filter((block): block is string => block != null);

  const title = brief.title.trim() || untitledFallback;
  return {
    title,
    body: blocks.join("\n\n"),
  };
}
