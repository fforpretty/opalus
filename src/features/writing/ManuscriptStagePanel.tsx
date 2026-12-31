import {
  useCallback,
  useEffect,
  useMemo,
  useState,
} from "react";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { Icon } from "../../components/Icon";
import { getLocale, t, useT } from "../../i18n";
import {
  compareManuscriptStage,
  deleteManuscriptStage,
  forkManuscriptBranch,
  getManuscriptStageChapterContents,
  listManuscriptStages,
  mergeManuscriptStage,
  renameManuscriptStage,
  saveManuscriptStage,
  switchManuscriptStage,
} from "../../services/manuscriptStages";
import type {
  ManuscriptBranch,
  ManuscriptStageSummary,
  ManuscriptTreeView,
  StageChapterCompareRow,
  StageMergeAction,
} from "../../types/manuscriptStage";
import { isEditorDirty } from "./editorSession";

type ManuscriptStagePanelProps = {
  projectId: string;
  projectWritable?: boolean;
  onWorkingCopyChanged: () => void;
};

type PendingSwitch = { stage: ManuscriptStageSummary } | null;
type PendingDelete = {
  stage: ManuscriptStageSummary;
  recursive: boolean;
} | null;

/** Index 0 reserved for primary (Main); others cycle from 1. */
const BRANCH_PALETTE = [
  "#A67C52",
  "#5C7A8A",
  "#6B7F5E",
  "#7A6A8A",
  "#C47B4A",
  "#4A7A6B",
  "#8B5A6B",
  "#6A7A4A",
] as const;

function formatRelative(iso: string, locale: string): string {
  try {
    const date = new Date(iso);
    return new Intl.DateTimeFormat(locale, {
      month: "short",
      day: "numeric",
      hour: "2-digit",
      minute: "2-digit",
    }).format(date);
  } catch {
    return iso;
  }
}

/** Stable distinct colors: Main fixed, other branches by creation order. */
function buildBranchColorMap(
  branches: ManuscriptBranch[],
): Map<string, string> {
  const map = new Map<string, string>();
  const primary = branches.find((branch) => branch.is_primary);
  if (primary) {
    map.set(primary.id, BRANCH_PALETTE[0]!);
  }
  const others = branches
    .filter((branch) => !branch.is_primary)
    .slice()
    .sort(
      (a, b) =>
        a.created_at.localeCompare(b.created_at) || a.id.localeCompare(b.id),
    );
  const altCount = BRANCH_PALETTE.length - 1;
  others.forEach((branch, index) => {
    map.set(branch.id, BRANCH_PALETTE[(index % altCount) + 1]!);
  });
  return map;
}

function colorFromMap(
  map: Map<string, string>,
  branchId: string,
): string {
  return map.get(branchId) ?? BRANCH_PALETTE[1]!;
}

function displayStageTitle(
  stage: ManuscriptStageSummary,
  locale: string,
): string {
  const raw = stage.title.trim();
  if (
    /^Stage\s*·\s*\d{4}-\d{2}-\d{2}/i.test(raw) ||
    /^阶段\s*·/.test(raw)
  ) {
    return formatRelative(stage.created_at, locale);
  }
  return raw;
}

type LaneLineCap = "full" | "tip" | "root" | "none";

type StageGraphLane = {
  color: string;
  style: "solid" | "dashed";
  cap: LaneLineCap;
  hasCommit: boolean;
} | null;

type StageGraphRow = {
  stage: ManuscriptStageSummary;
  lane: number;
  laneCount: number;
  lanes: StageGraphLane[];
  /** Horizontal join into this commit from another lane (fork start / merge). */
  linkFrom: number | null;
  /** Outward stub to an empty pending branch lane (fork before first save). */
  linkTo: number | null;
};

type PendingBranchGraph = {
  branch: ManuscriptBranch;
  lane: number;
  laneCount: number;
  forkLane: number | null;
  color: string;
};

/** Git-style lanes; newest on top, oldest at bottom (timeline grows upward). */
function buildStageGraphRows(
  stages: ManuscriptStageSummary[],
  branches: ManuscriptBranch[],
  pendingBranchId: string | null = null,
  forkFromStageId: string | null = null,
  colorOf: (branchId: string) => string = (id) =>
    colorFromMap(new Map(), id),
): StageGraphRow[] {
  if (stages.length === 0) {
    return [];
  }

  const byId = new Map(stages.map((stage) => [stage.id, stage]));
  const primaryId = branches.find((branch) => branch.is_primary)?.id;
  const forkStage = forkFromStageId ? byId.get(forkFromStageId) : undefined;

  const branchFirstSeen = new Map<string, string>();
  const branchRange = new Map<string, { min: string; max: string }>();
  for (const stage of stages) {
    const first = branchFirstSeen.get(stage.branch_id);
    if (!first || stage.created_at < first) {
      branchFirstSeen.set(stage.branch_id, stage.created_at);
    }
    const range = branchRange.get(stage.branch_id);
    if (!range) {
      branchRange.set(stage.branch_id, {
        min: stage.created_at,
        max: stage.created_at,
      });
    } else {
      if (stage.created_at < range.min) {
        range.min = stage.created_at;
      }
      if (stage.created_at > range.max) {
        range.max = stage.created_at;
      }
    }
  }

  const laneBranches = [...branchFirstSeen.keys()].sort((a, b) => {
    if (a === primaryId) {
      return -1;
    }
    if (b === primaryId) {
      return 1;
    }
    return (branchFirstSeen.get(a) ?? "").localeCompare(
      branchFirstSeen.get(b) ?? "",
    );
  });
  if (pendingBranchId && !laneBranches.includes(pendingBranchId)) {
    laneBranches.push(pendingBranchId);
  }
  const laneOf = new Map(laneBranches.map((id, index) => [id, index]));
  const laneCount = laneBranches.length;
  const pendingLane = pendingBranchId
    ? (laneOf.get(pendingBranchId) ?? null)
    : null;

  const ordered = [...stages].sort((a, b) => {
    const byTime = b.created_at.localeCompare(a.created_at);
    if (byTime !== 0) {
      return byTime;
    }
    return b.id.localeCompare(a.id);
  });

  return ordered.map((stage) => {
    const lane = laneOf.get(stage.branch_id) ?? 0;
    const lanes: StageGraphLane[] = laneBranches.map((branchId, index) => {
      if (pendingBranchId && branchId === pendingBranchId && forkStage) {
        // Empty active fork: dashed line from tip down to the fork-from stage.
        const atFork = stage.id === forkStage.id;
        const aboveFork =
          stage.created_at > forkStage.created_at ||
          (stage.created_at === forkStage.created_at &&
            stage.id.localeCompare(forkStage.id) > 0);
        if (!atFork && !aboveFork) {
          return null;
        }
        return {
          color: colorOf(branchId),
          style: "dashed",
          cap: atFork ? "root" : "full",
          hasCommit: false,
        };
      }

      const range = branchRange.get(branchId);
      if (
        !range ||
        stage.created_at < range.min ||
        stage.created_at > range.max
      ) {
        return null;
      }
      const hasCommit = index === lane;
      const isTip = stage.created_at === range.max;
      const isRoot = stage.created_at === range.min;
      let cap: LaneLineCap = "full";
      if (hasCommit) {
        if (isTip && isRoot) {
          cap = "none";
        } else if (isTip) {
          cap = "tip";
        } else if (isRoot) {
          cap = "root";
        }
      }
      return {
        color: colorOf(branchId),
        style: branchId === primaryId ? "solid" : "dashed",
        cap,
        hasCommit,
      };
    });

    let linkFrom: number | null = null;
    let linkTo: number | null = null;
    if (stage.merge_parent_id) {
      const mergeParent = byId.get(stage.merge_parent_id);
      if (mergeParent) {
        const from = laneOf.get(mergeParent.branch_id);
        if (from != null && from !== lane) {
          linkFrom = from;
        }
      }
    } else if (stage.parent_id) {
      const parent = byId.get(stage.parent_id);
      const range = branchRange.get(stage.branch_id);
      if (
        parent &&
        range &&
        parent.branch_id !== stage.branch_id &&
        stage.created_at === range.min
      ) {
        const from = laneOf.get(parent.branch_id);
        if (from != null && from !== lane) {
          linkFrom = from;
        }
      }
    }

    if (
      pendingLane != null &&
      forkStage &&
      stage.id === forkStage.id &&
      pendingLane !== lane
    ) {
      linkTo = pendingLane;
    }

    return { stage, lane, laneCount, lanes, linkFrom, linkTo };
  });
}

export function ManuscriptStagePanel({
  projectId,
  projectWritable = true,
  onWorkingCopyChanged,
}: ManuscriptStagePanelProps) {
  const translate = useT();
  const [tree, setTree] = useState<ManuscriptTreeView | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [status, setStatus] = useState<string | null>(null);
  const [pendingSwitch, setPendingSwitch] = useState<PendingSwitch>(null);
  const [pendingDelete, setPendingDelete] = useState<PendingDelete>(null);
  const [forkStage, setForkStage] = useState<ManuscriptStageSummary | null>(
    null,
  );
  const [forkName, setForkName] = useState("");
  const [renameStage, setRenameStage] = useState<ManuscriptStageSummary | null>(
    null,
  );
  const [renameTitle, setRenameTitle] = useState("");
  const [compareStage, setCompareStage] =
    useState<ManuscriptStageSummary | null>(null);
  const [compareRows, setCompareRows] = useState<StageChapterCompareRow[]>([]);
  const [mergeMode, setMergeMode] = useState(false);
  const [mergeActions, setMergeActions] = useState<
    Record<string, StageMergeAction>
  >({});
  const [appendIds, setAppendIds] = useState<Record<string, boolean>>({});
  const [contentPreview, setContentPreview] = useState<{
    title: string;
    working: string;
    stage: string;
  } | null>(null);

  const refresh = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const next = await listManuscriptStages(projectId);
      setTree(next);
    } catch {
      setError(t("errors.generic", getLocale()));
    } finally {
      setLoading(false);
    }
  }, [projectId]);

  useEffect(() => {
    void refresh();
  }, [refresh]);

  const branchColors = useMemo(
    () => buildBranchColorMap(tree?.branches ?? []),
    [tree?.branches],
  );

  const colorOf = useCallback(
    (branchId: string) => colorFromMap(branchColors, branchId),
    [branchColors],
  );

  const pendingBranch = useMemo(() => {
    if (!tree?.state.active_branch_id) {
      return null;
    }
    const activeId = tree.state.active_branch_id;
    const owned = tree.stages.some((stage) => stage.branch_id === activeId);
    if (owned) {
      return null;
    }
    return tree.branches.find((branch) => branch.id === activeId) ?? null;
  }, [tree]);

  const treeRows = useMemo(
    () =>
      buildStageGraphRows(
        tree?.stages ?? [],
        tree?.branches ?? [],
        pendingBranch?.id ?? null,
        tree?.state.based_on_stage_id ?? null,
        colorOf,
      ),
    [
      tree?.stages,
      tree?.branches,
      tree?.state.based_on_stage_id,
      pendingBranch,
      colorOf,
    ],
  );

  const pendingGraph = useMemo((): PendingBranchGraph | null => {
    if (!pendingBranch || treeRows.length === 0) {
      return null;
    }
    const laneCount = treeRows[0]?.laneCount ?? 1;
    const lane = Math.max(laneCount - 1, 0);
    const forkStageId = tree?.state.based_on_stage_id;
    const forkRow = forkStageId
      ? treeRows.find((row) => row.stage.id === forkStageId)
      : undefined;
    return {
      branch: pendingBranch,
      lane,
      laneCount,
      forkLane: forkRow?.lane ?? null,
      color: colorOf(pendingBranch.id),
    };
  }, [pendingBranch, treeRows, tree?.state.based_on_stage_id, colorOf]);

  const branchLegend = useMemo(() => {
    if (!tree || tree.stage_count === 0) {
      return [];
    }
    const used = new Set(tree.stages.map((stage) => stage.branch_id));
    return tree.branches
      .filter(
        (branch) =>
          used.has(branch.id) || tree.state.active_branch_id === branch.id,
      )
      .map((branch) => ({
        id: branch.id,
        name: branch.name,
        color: colorOf(branch.id),
        isActive: tree.state.active_branch_id === branch.id,
        isPending:
          pendingBranch != null && branch.id === pendingBranch.id,
      }));
  }, [tree, pendingBranch, colorOf]);

  async function handleSave() {
    if (!projectWritable) {
      return;
    }
    setBusy(true);
    setError(null);
    setStatus(null);
    try {
      await saveManuscriptStage(projectId);
      setStatus(translate("writing.stages.saved"));
      await refresh();
    } catch {
      setError(translate("writing.stages.saveFailed"));
    } finally {
      setBusy(false);
    }
  }

  async function runSwitch(stage: ManuscriptStageSummary) {
    setBusy(true);
    setError(null);
    setStatus(null);
    try {
      const next = await switchManuscriptStage(projectId, stage.id);
      setTree(next);
      setStatus(translate("writing.stages.switched"));
      onWorkingCopyChanged();
    } catch {
      setError(translate("writing.stages.switchFailed"));
    } finally {
      setBusy(false);
      setPendingSwitch(null);
    }
  }

  function requestSwitch(stage: ManuscriptStageSummary) {
    if (isEditorDirty()) {
      setPendingSwitch({ stage });
      return;
    }
    void runSwitch(stage);
  }

  async function runDelete(stage: ManuscriptStageSummary, recursive: boolean) {
    setBusy(true);
    setError(null);
    try {
      const next = await deleteManuscriptStage(stage.id, recursive);
      setTree(next);
      setStatus(translate("writing.stages.deleted"));
    } catch {
      setError(translate("writing.stages.deleteFailed"));
    } finally {
      setBusy(false);
      setPendingDelete(null);
    }
  }

  function requestDelete(stage: ManuscriptStageSummary) {
    setPendingDelete({
      stage,
      recursive: stage.child_count > 0,
    });
  }

  async function confirmFork() {
    if (!forkStage || !forkName.trim()) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const name = forkName.trim();
      await forkManuscriptBranch({
        projectId,
        fromStageId: forkStage.id,
        name,
        switchToBranch: true,
      });
      setForkStage(null);
      setForkName("");
      setStatus(translate("writing.stages.forked", { name }));
      await refresh();
    } catch {
      setError(translate("writing.stages.forkFailed"));
    } finally {
      setBusy(false);
    }
  }

  async function confirmRename() {
    if (!renameStage || !renameTitle.trim()) {
      return;
    }
    setBusy(true);
    try {
      await renameManuscriptStage(renameStage.id, renameTitle.trim());
      setRenameStage(null);
      await refresh();
    } catch {
      setError(translate("writing.stages.renameFailed"));
    } finally {
      setBusy(false);
    }
  }

  async function openCompare(stage: ManuscriptStageSummary, forMerge: boolean) {
    setBusy(true);
    setError(null);
    try {
      const result = await compareManuscriptStage(projectId, stage.id);
      setCompareStage(stage);
      setCompareRows(result.rows);
      setMergeMode(forMerge);
      const actions: Record<string, StageMergeAction> = {};
      const append: Record<string, boolean> = {};
      for (const row of result.rows) {
        if (row.status === "different") {
          actions[row.chapter_id] = "keep_working";
        }
        if (row.status === "only_stage") {
          append[row.chapter_id] = false;
        }
      }
      setMergeActions(actions);
      setAppendIds(append);
    } catch {
      setError(translate("writing.stages.compareFailed"));
    } finally {
      setBusy(false);
    }
  }

  async function openContent(row: StageChapterCompareRow) {
    if (!compareStage) {
      return;
    }
    try {
      const view = await getManuscriptStageChapterContents(
        projectId,
        compareStage.id,
        row.chapter_id,
      );
      setContentPreview({
        title: view.title,
        working: view.working_content ?? "",
        stage: view.stage_content ?? "",
      });
    } catch {
      setError(translate("writing.stages.compareFailed"));
    }
  }

  async function confirmMerge() {
    if (!compareStage) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const decisions = Object.entries(mergeActions).map(
        ([chapter_id, action]) => ({ chapter_id, action }),
      );
      const appendChapterIds = Object.entries(appendIds)
        .filter(([, on]) => on)
        .map(([id]) => id);
      const next = await mergeManuscriptStage({
        projectId,
        sourceStageId: compareStage.id,
        decisions,
        appendChapterIds,
        title: translate("writing.stages.mergeTitle"),
      });
      setTree(next);
      setCompareStage(null);
      setStatus(translate("writing.stages.merged"));
      onWorkingCopyChanged();
    } catch {
      setError(translate("writing.stages.mergeFailed"));
    } finally {
      setBusy(false);
    }
  }

  const atLimit =
    tree != null && tree.stage_count >= tree.stage_limit;

  return (
    <div className="manuscript-stages">
      <div className="manuscript-stages__toolbar">
        {projectWritable ? (
          <button
            type="button"
            className="button button--quiet"
            disabled={busy || atLimit}
            onClick={() => void handleSave()}
            title={
              atLimit
                ? translate("writing.stages.limitReached", {
                    limit: String(tree?.stage_limit ?? 100),
                  })
                : translate("writing.stages.save")
            }
          >
            <Icon name="save" size={14} />
            <span>{translate("writing.stages.save")}</span>
          </button>
        ) : null}
        {tree ? (
          <span className="manuscript-stages__meta">
            {translate("writing.stages.count", {
              count: String(tree.stage_count),
              limit: String(tree.stage_limit),
            })}
          </span>
        ) : null}
      </div>

      {loading ? (
        <p className="status">{translate("writing.stages.loading")}</p>
      ) : null}
      {error ? <p className="status status--error">{error}</p> : null}
      {status ? <p className="status">{status}</p> : null}

      {!loading && treeRows.length === 0 ? (
        <div className="tree-empty tree-empty--hint">
          <p className="tree-empty__lead">
            {translate("writing.stages.empty")}
          </p>
          <p className="tree-empty__detail">
            {translate("writing.stages.emptyHint")}
          </p>
        </div>
      ) : null}

      {branchLegend.length > 0 ? (
        <div className="stage-branch-legend" aria-label={translate("writing.stages.branches")}>
          {branchLegend.map((branch) => (
            <span
              key={branch.id}
              className={[
                "stage-branch-chip",
                branch.isActive ? "is-active" : "",
                branch.isPending ? "is-pending" : "",
              ]
                .filter(Boolean)
                .join(" ")}
              style={{ ["--branch-color" as string]: branch.color }}
            >
              <span className="stage-branch-chip__swatch" aria-hidden="true" />
              <span className="stage-branch-chip__name">{branch.name}</span>
              {branch.isActive ? (
                <span className="stage-branch-chip__badge">
                  {translate("writing.stages.activeBranch")}
                </span>
              ) : null}
            </span>
          ))}
        </div>
      ) : null}

      {pendingBranch ? (
        <p className="stage-branch-pending" role="status">
          {translate("writing.stages.pendingBranchHint", {
            name: pendingBranch.name,
          })}
        </p>
      ) : null}

      <ul className="stage-tree">
        {pendingGraph ? (
          <li
            className="stage-tree__node is-pending"
            style={{
              ["--branch-color" as string]: pendingGraph.color,
              ["--stage-lanes" as string]: String(pendingGraph.laneCount),
            }}
          >
            <div
              className="stage-tree__gutter"
              aria-hidden="true"
              style={{
                ["--stage-lanes" as string]: String(pendingGraph.laneCount),
              }}
            >
              {Array.from({ length: pendingGraph.laneCount }, (_, index) => (
                <span key={`pending-lane-${index}`} className="stage-tree__lane">
                  {index === pendingGraph.lane ? (
                    <>
                      <span
                        className="stage-tree__lane-line is-dashed is-tip"
                        style={{
                          ["--lane-color" as string]: pendingGraph.color,
                        }}
                      />
                      <span className="stage-tree__dot is-pending" />
                    </>
                  ) : null}
                </span>
              ))}
            </div>
            <div className="stage-tree__body">
              <div className="stage-tree__title-row">
                <span className="stage-tree__title">
                  {translate("writing.stages.pendingBranchTitle")}
                </span>
                <span className="stage-tree__badge">
                  {translate("writing.stages.activeBranch")}
                </span>
              </div>
              <p className="stage-tree__meta">
                <span
                  className="stage-tree__branch"
                  style={{ ["--branch-color" as string]: pendingGraph.color }}
                >
                  {pendingGraph.branch.name}
                </span>
                <span className="stage-tree__meta-sep">·</span>
                <span>
                  {translate("writing.stages.pendingBranchMeta", {
                    name: pendingGraph.branch.name,
                  })}
                </span>
              </p>
            </div>
          </li>
        ) : null}
        {treeRows.map(({ stage, lane, laneCount, lanes, linkFrom, linkTo }) => {
          const color = colorOf(stage.branch_id);
          const joinLane =
            linkFrom != null ? linkFrom : linkTo != null ? linkTo : null;
          const linkLeft = joinLane == null ? null : Math.min(joinLane, lane);
          const linkSpan =
            joinLane == null ? 0 : Math.abs(joinLane - lane) + 1;
          const linkColor =
            linkTo != null
              ? colorOf(pendingBranch?.id ?? stage.branch_id)
              : color;
          return (
            <li
              key={stage.id}
              className={[
                "stage-tree__node",
                stage.is_based_on ? "is-current" : "",
                stage.is_branch_head ? "is-head" : "",
                stage.merge_parent_id ? "is-merge" : "",
              ]
                .filter(Boolean)
                .join(" ")}
              style={{
                ["--branch-color" as string]: color,
                ["--stage-lanes" as string]: String(laneCount),
              }}
            >
              <div
                className="stage-tree__gutter"
                aria-hidden="true"
                style={{
                  ["--stage-lanes" as string]: String(laneCount),
                }}
              >
                {lanes.map((laneInfo, index) => (
                  <span
                    key={`${stage.id}-lane-${index}`}
                    className="stage-tree__lane"
                  >
                    {laneInfo ? (
                      <>
                        {laneInfo.cap !== "none" ? (
                          <span
                            className={[
                              "stage-tree__lane-line",
                              laneInfo.style === "dashed" ? "is-dashed" : "",
                              laneInfo.cap === "tip" ? "is-tip" : "",
                              laneInfo.cap === "root" ? "is-root" : "",
                            ]
                              .filter(Boolean)
                              .join(" ")}
                            style={{
                              ["--lane-color" as string]: laneInfo.color,
                            }}
                          />
                        ) : null}
                        {laneInfo.hasCommit ? (
                          <span
                            className={[
                              "stage-tree__dot",
                              stage.is_based_on ? "is-filled" : "",
                              stage.is_branch_head ? "is-head" : "",
                              stage.merge_parent_id ? "is-merge" : "",
                            ]
                              .filter(Boolean)
                              .join(" ")}
                            style={{
                              ["--branch-color" as string]: laneInfo.color,
                            }}
                          />
                        ) : null}
                      </>
                    ) : null}
                  </span>
                ))}
                {joinLane != null && linkLeft != null ? (
                  <span
                    className="stage-tree__lane-link"
                    style={{
                      ["--lane-color" as string]: linkColor,
                      left: `calc(${linkLeft} * 12px + 6px)`,
                      width: `calc(${Math.max(linkSpan - 1, 0)} * 12px)`,
                    }}
                  />
                ) : null}
              </div>
              <div className="stage-tree__body">
                <div className="stage-tree__title-row">
                  <span
                    className="stage-tree__title"
                    title={stage.title}
                  >
                    {displayStageTitle(stage, getLocale())}
                  </span>
                  {stage.is_based_on ? (
                    <span className="stage-tree__badge">
                      {translate("writing.stages.current")}
                    </span>
                  ) : null}
                  {stage.merge_parent_id ? (
                    <span className="stage-tree__badge stage-tree__badge--merge">
                      {translate("writing.stages.mergeBadge")}
                    </span>
                  ) : null}
                </div>
                <p className="stage-tree__meta">
                  <span
                    className="stage-tree__branch"
                    style={{ ["--branch-color" as string]: color }}
                  >
                    {stage.branch_name}
                  </span>
                  <span className="stage-tree__meta-sep">·</span>
                  <span>{formatRelative(stage.created_at, getLocale())}</span>
                  <span className="stage-tree__meta-sep">·</span>
                  <span>
                    {translate("writing.stages.stats", {
                      chapters: String(stage.chapter_count),
                      words: String(stage.word_count),
                    })}
                  </span>
                </p>
                {projectWritable ? (
                  <div className="stage-tree__actions">
                    <button
                      type="button"
                      className="icon-button"
                      disabled={busy || stage.is_based_on}
                      title={translate("writing.stages.switch")}
                      aria-label={translate("writing.stages.switch")}
                      onClick={() => requestSwitch(stage)}
                    >
                      <Icon name="refresh" size={13} />
                    </button>
                    <button
                      type="button"
                      className="icon-button"
                      disabled={busy}
                      title={translate("writing.stages.fork")}
                      aria-label={translate("writing.stages.fork")}
                      onClick={() => {
                        setForkStage(stage);
                        setForkName("");
                      }}
                    >
                      <Icon name="branch" size={13} />
                    </button>
                    <button
                      type="button"
                      className="icon-button"
                      disabled={busy}
                      title={translate("writing.stages.compare")}
                      aria-label={translate("writing.stages.compare")}
                      onClick={() => void openCompare(stage, false)}
                    >
                      <Icon name="compare" size={13} />
                    </button>
                    <button
                      type="button"
                      className="icon-button"
                      disabled={busy}
                      title={translate("writing.stages.merge")}
                      aria-label={translate("writing.stages.merge")}
                      onClick={() => void openCompare(stage, true)}
                    >
                      <Icon name="check" size={13} />
                    </button>
                    <button
                      type="button"
                      className="icon-button"
                      disabled={busy}
                      title={translate("common.edit")}
                      aria-label={translate("common.edit")}
                      onClick={() => {
                        setRenameStage(stage);
                        setRenameTitle(stage.title);
                      }}
                    >
                      <Icon name="pencil" size={13} />
                    </button>
                    <button
                      type="button"
                      className="icon-button icon-button--danger"
                      disabled={busy}
                      title={translate("common.delete")}
                      aria-label={translate("common.delete")}
                      onClick={() => requestDelete(stage)}
                    >
                      <Icon name="trash" size={13} />
                    </button>
                  </div>
                ) : null}
              </div>
            </li>
          );
        })}
      </ul>

      {pendingSwitch ? (
        <ConfirmDialog
          title={translate("writing.stages.switchTitle")}
          message={translate("writing.stages.switchConfirm")}
          confirmLabel={translate("writing.stages.switch")}
          danger
          busy={busy}
          onCancel={() => setPendingSwitch(null)}
          onConfirm={() => void runSwitch(pendingSwitch.stage)}
        />
      ) : null}

      {pendingDelete ? (
        <ConfirmDialog
          title={translate("writing.stages.deleteTitle")}
          message={
            pendingDelete.recursive
              ? translate("writing.stages.deleteSubtreeConfirm")
              : translate("writing.stages.deleteConfirm")
          }
          confirmLabel={translate("common.delete")}
          danger
          busy={busy}
          onCancel={() => setPendingDelete(null)}
          onConfirm={() =>
            void runDelete(pendingDelete.stage, pendingDelete.recursive)
          }
        />
      ) : null}

      {forkStage ? (
        <DialogBackdrop
          onClose={() => !busy && setForkStage(null)}
          escapeDismissible={!busy}
        >
          <div className="dialog" role="dialog" aria-modal="true">
            <h2 className="dialog__title">
              {translate("writing.stages.forkTitle")}
            </h2>
            <label className="settings-field">
              <span>{translate("writing.stages.branchName")}</span>
              <input
                autoFocus
                value={forkName}
                onChange={(e) => setForkName(e.target.value)}
                disabled={busy}
              />
            </label>
            <p className="settings-field__hint">
              {translate("writing.stages.forkHint")}
            </p>
            <div className="dialog__actions">
              <button
                type="button"
                disabled={busy}
                onClick={() => setForkStage(null)}
              >
                {translate("common.cancel")}
              </button>
              <button
                type="button"
                disabled={busy || !forkName.trim()}
                onClick={() => void confirmFork()}
              >
                {translate("writing.stages.fork")}
              </button>
            </div>
          </div>
        </DialogBackdrop>
      ) : null}

      {renameStage ? (
        <DialogBackdrop
          onClose={() => !busy && setRenameStage(null)}
          escapeDismissible={!busy}
        >
          <div className="dialog" role="dialog" aria-modal="true">
            <h2 className="dialog__title">
              {translate("writing.stages.renameTitle")}
            </h2>
            <label className="settings-field">
              <span>{translate("common.name")}</span>
              <input
                autoFocus
                value={renameTitle}
                onChange={(e) => setRenameTitle(e.target.value)}
                disabled={busy}
              />
            </label>
            <div className="dialog__actions">
              <button
                type="button"
                disabled={busy}
                onClick={() => setRenameStage(null)}
              >
                {translate("common.cancel")}
              </button>
              <button
                type="button"
                disabled={busy || !renameTitle.trim()}
                onClick={() => void confirmRename()}
              >
                {translate("common.save")}
              </button>
            </div>
          </div>
        </DialogBackdrop>
      ) : null}

      {compareStage ? (
        <DialogBackdrop
          onClose={() => !busy && setCompareStage(null)}
          escapeDismissible={!busy}
        >
          <div
            className="dialog dialog--wide"
            role="dialog"
            aria-modal="true"
          >
            <h2 className="dialog__title">
              {mergeMode
                ? translate("writing.stages.mergeTitle")
                : translate("writing.stages.compareTitle")}
            </h2>
            <p className="settings-field__hint">
              {translate("writing.stages.compareHint", {
                title: compareStage.title,
              })}
            </p>
            <ul className="stage-compare-list">
              {compareRows.map((row) => (
                <li key={row.chapter_id} className="stage-compare-list__row">
                  <button
                    type="button"
                    className="stage-compare-list__open"
                    onClick={() => void openContent(row)}
                  >
                    <span>{row.title}</span>
                    <span className="stage-compare-list__status">
                      {row.status === "same"
                        ? translate("writing.stages.compare.same")
                        : row.status === "different"
                          ? translate("writing.stages.compare.different")
                          : row.status === "only_working"
                            ? translate("writing.stages.compare.onlyWorking")
                            : translate("writing.stages.compare.onlyStage")}
                    </span>
                  </button>
                  {mergeMode && row.status === "different" ? (
                    <select
                      value={mergeActions[row.chapter_id] ?? "keep_working"}
                      onChange={(e) =>
                        setMergeActions((current) => ({
                          ...current,
                          [row.chapter_id]: e.target
                            .value as StageMergeAction,
                        }))
                      }
                      disabled={busy}
                    >
                      <option value="keep_working">
                        {translate("writing.stages.merge.keepWorking")}
                      </option>
                      <option value="take_source">
                        {translate("writing.stages.merge.takeSource")}
                      </option>
                      <option value="keep_both">
                        {translate("writing.stages.merge.keepBoth")}
                      </option>
                    </select>
                  ) : null}
                  {mergeMode && row.status === "only_stage" ? (
                    <label className="stage-compare-list__append">
                      <input
                        type="checkbox"
                        checked={Boolean(appendIds[row.chapter_id])}
                        onChange={(e) =>
                          setAppendIds((current) => ({
                            ...current,
                            [row.chapter_id]: e.target.checked,
                          }))
                        }
                        disabled={busy}
                      />
                      {translate("writing.stages.merge.append")}
                    </label>
                  ) : null}
                </li>
              ))}
            </ul>
            <div className="dialog__actions">
              <button
                type="button"
                disabled={busy}
                onClick={() => setCompareStage(null)}
              >
                {translate("common.cancel")}
              </button>
              {mergeMode ? (
                <button
                  type="button"
                  disabled={busy}
                  onClick={() => void confirmMerge()}
                >
                  {translate("writing.stages.merge")}
                </button>
              ) : null}
            </div>
          </div>
        </DialogBackdrop>
      ) : null}

      {contentPreview ? (
        <DialogBackdrop
          onClose={() => setContentPreview(null)}
          escapeDismissible
        >
          <div
            className="dialog dialog--wide"
            role="dialog"
            aria-modal="true"
          >
            <h2 className="dialog__title">{contentPreview.title}</h2>
            <div className="stage-content-split">
              <section>
                <h3>{translate("writing.stages.workingCopy")}</h3>
                <pre className="stage-content-split__body">
                  {contentPreview.working || "—"}
                </pre>
              </section>
              <section>
                <h3>{translate("writing.stages.stageCopy")}</h3>
                <pre className="stage-content-split__body">
                  {contentPreview.stage || "—"}
                </pre>
              </section>
            </div>
            <div className="dialog__actions">
              <button type="button" onClick={() => setContentPreview(null)}>
                {translate("common.close")}
              </button>
            </div>
          </div>
        </DialogBackdrop>
      ) : null}
    </div>
  );
}
