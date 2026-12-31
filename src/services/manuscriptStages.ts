import type {
  ManuscriptBranch,
  ManuscriptStageSummary,
  ManuscriptTreeView,
  StageChapterContentView,
  StageCompareResult,
  StageMergeDecision,
} from "../types/manuscriptStage";
import { invokeCommand } from "./tauri";

export function listManuscriptStages(
  projectId: string,
): Promise<ManuscriptTreeView> {
  return invokeCommand<ManuscriptTreeView>("list_manuscript_stages", {
    projectId,
  });
}

export function saveManuscriptStage(
  projectId: string,
  title?: string | null,
): Promise<ManuscriptStageSummary> {
  return invokeCommand<ManuscriptStageSummary>("save_manuscript_stage", {
    projectId,
    title: title ?? null,
  });
}

export function renameManuscriptStage(
  stageId: string,
  title: string,
): Promise<ManuscriptStageSummary> {
  return invokeCommand<ManuscriptStageSummary>("rename_manuscript_stage", {
    stageId,
    title,
  });
}

export function switchManuscriptStage(
  projectId: string,
  stageId: string,
): Promise<ManuscriptTreeView> {
  return invokeCommand<ManuscriptTreeView>("switch_manuscript_stage", {
    projectId,
    stageId,
  });
}

export function deleteManuscriptStage(
  stageId: string,
  recursive = false,
): Promise<ManuscriptTreeView> {
  return invokeCommand<ManuscriptTreeView>("delete_manuscript_stage", {
    stageId,
    recursive,
  });
}

export function forkManuscriptBranch(input: {
  projectId: string;
  fromStageId: string;
  name: string;
  switchToBranch?: boolean;
}): Promise<ManuscriptBranch> {
  return invokeCommand<ManuscriptBranch>("fork_manuscript_branch", {
    projectId: input.projectId,
    fromStageId: input.fromStageId,
    name: input.name,
    switchToBranch: input.switchToBranch ?? true,
  });
}

export function compareManuscriptStage(
  projectId: string,
  stageId: string,
): Promise<StageCompareResult> {
  return invokeCommand<StageCompareResult>("compare_manuscript_stage", {
    projectId,
    stageId,
  });
}

export function getManuscriptStageChapterContents(
  projectId: string,
  stageId: string,
  chapterId: string,
): Promise<StageChapterContentView> {
  return invokeCommand<StageChapterContentView>(
    "get_manuscript_stage_chapter_contents",
    { projectId, stageId, chapterId },
  );
}

export function mergeManuscriptStage(input: {
  projectId: string;
  sourceStageId: string;
  decisions: StageMergeDecision[];
  appendChapterIds?: string[];
  title?: string | null;
}): Promise<ManuscriptTreeView> {
  return invokeCommand<ManuscriptTreeView>("merge_manuscript_stage", {
    projectId: input.projectId,
    sourceStageId: input.sourceStageId,
    decisions: input.decisions,
    appendChapterIds: input.appendChapterIds ?? [],
    title: input.title ?? null,
  });
}
