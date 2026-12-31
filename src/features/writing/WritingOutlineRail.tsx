import { useState } from "react";
import { useT } from "../../i18n";
import type { ChapterSummary } from "../../types/chapter";
import type { WritingFormat } from "../../types/project";
import { ManuscriptStagePanel } from "./ManuscriptStagePanel";
import { VolumeChapterTree } from "./VolumeChapterTree";

type OutlineTab = "outline" | "stages";

type WritingOutlineRailProps = {
  projectId: string;
  writingFormat?: WritingFormat;
  projectWritable?: boolean;
  selectedChapterId: string | null;
  reloadToken?: number;
  draftBusy?: boolean;
  onSelectChapter: (chapter: ChapterSummary | null) => void;
  onClearSelection: () => void;
  onChapterDeleted?: (chapterId: string) => void;
  onStagesChangedWorkingCopy: () => void;
};

export function WritingOutlineRail({
  projectId,
  writingFormat,
  projectWritable = true,
  selectedChapterId,
  reloadToken = 0,
  draftBusy = false,
  onSelectChapter,
  onClearSelection,
  onChapterDeleted,
  onStagesChangedWorkingCopy,
}: WritingOutlineRailProps) {
  const translate = useT();
  const [tab, setTab] = useState<OutlineTab>("outline");

  return (
    <div className="writing-outline-rail">
      <div
        className="outline-tabs"
        role="tablist"
        aria-label={translate("writing.outline.tabs")}
      >
        <button
          type="button"
          role="tab"
          aria-selected={tab === "outline"}
          className={[
            "outline-tabs__tab",
            tab === "outline" ? "is-active" : "",
          ]
            .filter(Boolean)
            .join(" ")}
          onClick={() => setTab("outline")}
        >
          {translate("writing.tree.title")}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === "stages"}
          className={[
            "outline-tabs__tab",
            tab === "stages" ? "is-active" : "",
          ]
            .filter(Boolean)
            .join(" ")}
          onClick={() => setTab("stages")}
        >
          {translate("writing.stages.tab")}
        </button>
      </div>
      {tab === "outline" ? (
        <VolumeChapterTree
          projectId={projectId}
          writingFormat={writingFormat}
          projectWritable={projectWritable}
          selectedChapterId={selectedChapterId}
          reloadToken={reloadToken}
          draftBusy={draftBusy}
          onSelectChapter={onSelectChapter}
          onClearSelection={onClearSelection}
          onChapterDeleted={onChapterDeleted}
        />
      ) : (
        <aside
          className="panel panel--rail volume-chapter-tree manuscript-stages-rail"
          aria-label={translate("writing.stages.tab")}
        >
          <ManuscriptStagePanel
            projectId={projectId}
            projectWritable={projectWritable}
            onWorkingCopyChanged={onStagesChangedWorkingCopy}
          />
        </aside>
      )}
    </div>
  );
}
