export type ChapterStatus = "draft" | "in_progress" | "completed";

export type VolumeMatter = "front" | "body" | "back";

export type ChapterRole =
  | "title_page"
  | "copyright"
  | "dedication"
  | "toc"
  | "preface"
  | "afterword"
  | "acknowledgments"
  | "appendix"
  | "author_bio";

export type ChapterSummary = {
  id: string;
  project_id: string;
  /** Null when the chapter is independent of any volume. */
  volume_id: string | null;
  parent_id: string | null;
  title: string;
  sort_order: number;
  status: ChapterStatus;
  role: ChapterRole | null;
  matter: VolumeMatter;
  word_count: number;
  created_at: string;
  updated_at: string;
};

/** Full chapter from `get_chapter` (matter may be absent; use list summaries when needed). */
export type Chapter = {
  id: string;
  project_id: string;
  /** Null when the chapter is independent of any volume. */
  volume_id: string | null;
  parent_id: string | null;
  title: string;
  content: string;
  sort_order: number;
  status: ChapterStatus;
  role: ChapterRole | null;
  word_count: number;
  created_at: string;
  updated_at: string;
};
