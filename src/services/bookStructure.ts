import type { ChapterRole, ChapterSummary } from "../types/chapter";
import type { BookSections } from "../types/volume";
import { invokeCommand } from "./tauri";

export function ensureBookSections(projectId: string): Promise<BookSections> {
  return invokeCommand<BookSections>("ensure_book_sections", { projectId });
}

export function createMatterChapter(input: {
  projectId: string;
  role: ChapterRole;
  title?: string | null;
}): Promise<ChapterSummary> {
  return invokeCommand<ChapterSummary>("create_matter_chapter", {
    projectId: input.projectId,
    role: input.role,
    title: input.title ?? null,
  });
}

export function regenerateToc(projectId: string): Promise<ChapterSummary> {
  return invokeCommand<ChapterSummary>("regenerate_toc", {
    projectId,
  });
}
