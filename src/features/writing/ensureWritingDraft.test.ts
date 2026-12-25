import { describe, expect, it } from "vitest";
import type { ChapterSummary } from "../../types/chapter";
import { pickDefaultChapter } from "./ensureWritingDraft";

function chapter(
  partial: Pick<ChapterSummary, "id" | "updated_at"> &
    Partial<ChapterSummary>,
): ChapterSummary {
  return {
    project_id: "p1",
    volume_id: "v1",
    parent_id: null,
    title: "Doc",
    sort_order: 0,
    status: "draft",
    role: null,
    matter: "body",
    word_count: 0,
    created_at: partial.updated_at,
    ...partial,
  };
}

describe("pickDefaultChapter", () => {
  it("returns null for an empty list", () => {
    expect(pickDefaultChapter([])).toBeNull();
  });

  it("prefers the most recently updated chapter", () => {
    const older = chapter({ id: "a", updated_at: "2026-01-01T00:00:00Z" });
    const newer = chapter({ id: "b", updated_at: "2026-06-01T00:00:00Z" });
    expect(pickDefaultChapter([older, newer])?.id).toBe("b");
  });

  it("prefers body chapters over newer front matter", () => {
    const front = chapter({
      id: "front",
      updated_at: "2026-09-01T00:00:00Z",
      matter: "front",
      role: "toc",
    });
    const body = chapter({
      id: "body",
      updated_at: "2026-01-01T00:00:00Z",
      matter: "body",
    });
    expect(pickDefaultChapter([front, body])?.id).toBe("body");
  });
});
