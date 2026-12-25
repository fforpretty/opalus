import { getLocale, t, type Locale } from "../../i18n";
import type { ChapterRole, ChapterStatus } from "../../types/chapter";
import type { LeavePromptKind } from "./editorSession";
import type { ChapterSaveStatus } from "./chapterSaveController";

/** Backend English seed titles — detect defaults so UI can show locale role names. */
const MATTER_ROLE_SEED_TITLES: Record<Exclude<ChapterRole, "appendix">, string> =
  {
    title_page: "Title Page",
    copyright: "Copyright",
    dedication: "Dedication",
    toc: "Contents",
    preface: "Preface",
    afterword: "Afterword",
    acknowledgments: "Acknowledgments",
    author_bio: "About the Author",
  };

/**
 * Single-locale label for outline / editor. Avoids "扉页 · Title Page" mixes.
 * Appendix keeps the user title; other roles use i18n unless renamed.
 */
export function matterChapterDisplayTitle(
  role: ChapterRole | null | undefined,
  title: string,
  locale: Locale = getLocale(),
): string {
  if (!role) {
    return title;
  }
  if (role === "appendix") {
    return title;
  }
  const seed = MATTER_ROLE_SEED_TITLES[role];
  const trimmed = title.trim();
  if (trimmed && trimmed !== seed) {
    return trimmed;
  }
  return t(`writing.role.${role}`, locale);
}

export type EditorSaveUiStatus = "idle" | ChapterSaveStatus;

export function chapterStatusLabel(
  status: ChapterStatus,
  locale: Locale = getLocale(),
): string {
  switch (status) {
    case "draft":
      return t("chapter.status.draft", locale);
    case "in_progress":
      return t("chapter.status.in_progress", locale);
    case "completed":
      return t("chapter.status.completed", locale);
  }
}

export function editorSaveStatusLabel(
  status: EditorSaveUiStatus,
  locale: Locale = getLocale(),
): string {
  switch (status) {
    case "clean":
      return t("writing.editor.status.saved", locale);
    case "dirty":
      return t("writing.editor.status.unsaved", locale);
    case "saving":
      return t("writing.editor.status.saving", locale);
    case "error":
      return t("writing.editor.status.failed", locale);
    default:
      return t("writing.editor.noChapter", locale);
  }
}

export function leaveDialogCopy(
  kind: LeavePromptKind,
  locale: Locale = getLocale(),
): {
  title: string;
  description: string;
  save: string;
  discard: string;
  stay: string;
  busy: string;
} {
  if (kind === "quit") {
    return {
      title: t("writing.leave.title", locale),
      description: t("writing.leave.descriptionQuit", locale),
      save: t("writing.leave.saveQuit", locale),
      discard: t("writing.leave.discardQuit", locale),
      stay: t("writing.leave.stay", locale),
      busy: t("writing.leave.busy", locale),
    };
  }
  return {
    title: t("writing.leave.title", locale),
    description: t("writing.leave.description", locale),
    save: t("writing.leave.saveLeave", locale),
    discard: t("writing.leave.discardLeave", locale),
    stay: t("writing.leave.stay", locale),
    busy: t("writing.leave.busy", locale),
  };
}

export function volumeDeleteConfirmMessage(
  title: string,
  count: number,
  losesUnsavedDraft: boolean,
  locale: Locale = getLocale(),
): string {
  const base = t("writing.volume.deleteConfirm", locale, { title, count });
  if (!losesUnsavedDraft) {
    return base;
  }
  return base + t("writing.volume.deleteConfirmUnsaved", locale);
}

export function chapterDeleteConfirmMessage(
  title: string,
  count: number,
  losesUnsavedDraft: boolean,
  locale: Locale = getLocale(),
): string {
  const base = t("writing.chapter.deleteConfirm", locale, { title, count });
  if (!losesUnsavedDraft) {
    return base;
  }
  return base + t("writing.chapter.deleteConfirmUnsaved", locale);
}
