import { createChapter, listChapters } from "../../services/chapters";
import type { ChapterSummary } from "../../types/chapter";

export type WritingDraftTitles = {
  /** @deprecated Kept for call-site compatibility; volumes are no longer auto-created. */
  volume: string;
  /** Title for a newly created draft document. */
  chapter: string;
};

const ensureLocks = new Map<string, Promise<ChapterSummary>>();

/** Prefer the most recently updated chapter so reopen feels continuous. */
export function pickDefaultChapter(
  chapters: ChapterSummary[],
): ChapterSummary | null {
  if (chapters.length === 0) {
    return null;
  }
  const body = chapters.filter((chapter) => chapter.matter === "body");
  const pool = body.length > 0 ? body : chapters;
  return [...pool].sort((a, b) =>
    b.updated_at.localeCompare(a.updated_at),
  )[0];
}

/**
 * Create a writable independent root document (no volume).
 * Freeform writers can start without a volume setup ritual.
 */
export async function createWritingDocument(
  projectId: string,
  titles: WritingDraftTitles,
): Promise<ChapterSummary> {
  return createChapter({
    projectId,
    volumeId: null,
    parentId: null,
    title: titles.chapter,
  });
}

async function ensureWritingDraftUnlocked(
  projectId: string,
  titles: WritingDraftTitles,
): Promise<ChapterSummary> {
  const chapters = await listChapters(projectId);
  const bodyExisting = pickDefaultChapter(
    chapters.filter((chapter) => chapter.matter === "body"),
  );
  if (bodyExisting) {
    return bodyExisting;
  }
  // Re-check after the lock wait / before create to absorb races.
  const again = pickDefaultChapter(
    (await listChapters(projectId)).filter(
      (chapter) => chapter.matter === "body",
    ),
  );
  if (again) {
    return again;
  }
  return createWritingDocument(projectId, titles);
}

/**
 * Ensure the project has something to write in: reuse the latest chapter, or
 * create an independent untitled document when empty.
 * Concurrent calls for the same project share one in-flight promise.
 */
export async function ensureWritingDraft(
  projectId: string,
  titles: WritingDraftTitles,
): Promise<ChapterSummary> {
  const pending = ensureLocks.get(projectId);
  if (pending) {
    return pending;
  }

  const task = ensureWritingDraftUnlocked(projectId, titles).finally(() => {
    if (ensureLocks.get(projectId) === task) {
      ensureLocks.delete(projectId);
    }
  });
  ensureLocks.set(projectId, task);
  return task;
}
