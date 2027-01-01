import { invokeCommand } from "./tauri";

export type InlineCompleteInput = {
  prefix: string;
  suffix: string;
  paragraph?: string | null;
  chapterTitle?: string | null;
  /** Trusted scope for backend story metadata (Phase 2.2). */
  projectId?: string | null;
  chapterId?: string | null;
  requestId: string;
};

export type InlineCompleteResult = {
  requestId: string;
  text: string;
};

/** Manual caret continuation via the enabled OpenAI-compatible provider. */
export function aiInlineComplete(
  input: InlineCompleteInput,
): Promise<InlineCompleteResult> {
  return invokeCommand<InlineCompleteResult>("ai_inline_complete", {
    input: {
      prefix: input.prefix,
      suffix: input.suffix,
      paragraph: input.paragraph ?? null,
      chapterTitle: input.chapterTitle ?? null,
      projectId: input.projectId ?? null,
      chapterId: input.chapterId ?? null,
      requestId: input.requestId,
    },
  });
}

/** Best-effort mid-flight abort; frontend must still discard stale results. */
export function aiInlineCompleteCancel(requestId: string): Promise<boolean> {
  return invokeCommand<boolean>("ai_inline_complete_cancel", { requestId });
}
