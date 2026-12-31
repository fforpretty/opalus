export type ManuscriptBranch = {
  id: string;
  project_id: string;
  name: string;
  head_stage_id: string | null;
  is_primary: boolean;
  created_at: string;
};

export type ManuscriptStageSummary = {
  id: string;
  project_id: string;
  parent_id: string | null;
  merge_parent_id: string | null;
  branch_id: string;
  branch_name: string;
  title: string;
  chapter_count: number;
  word_count: number;
  created_at: string;
  is_based_on: boolean;
  is_branch_head: boolean;
  child_count: number;
};

export type ManuscriptProjectState = {
  project_id: string;
  active_branch_id: string | null;
  based_on_stage_id: string | null;
};

export type ManuscriptTreeView = {
  state: ManuscriptProjectState;
  branches: ManuscriptBranch[];
  stages: ManuscriptStageSummary[];
  stage_limit: number;
  stage_count: number;
};

export type StageCompareStatus =
  | "same"
  | "different"
  | "only_working"
  | "only_stage";

export type StageChapterCompareRow = {
  chapter_id: string;
  title: string;
  working_title: string | null;
  stage_title: string | null;
  status: StageCompareStatus;
  working_word_count: number;
  stage_word_count: number;
};

export type StageCompareResult = {
  stage_id: string;
  rows: StageChapterCompareRow[];
};

export type StageMergeAction = "keep_working" | "take_source" | "keep_both";

export type StageMergeDecision = {
  chapter_id: string;
  action: StageMergeAction;
};

export type StageChapterContentView = {
  chapter_id: string;
  title: string;
  working_content: string | null;
  stage_content: string | null;
};
