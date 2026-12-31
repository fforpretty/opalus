import { useCallback, useEffect, useRef, useState } from "react";
import { Icon } from "../../components/Icon";
import { WorkspaceToolbar } from "../../components/WorkspaceToolbar";
import type { AgentChapterAttach } from "../agent/agentChapterAttach";
import { removeChapterAttachEverywhere } from "../agent/agentChapterAttach";
import { subscribeAgentDataChanged } from "../agent/agentDataChanged";
import { getLocale, t, useT } from "../../i18n";
import {
  DEFAULT_WORKSPACE_PANE_DEFAULTS,
  WRITING_OUTLINE_OPEN_KEY,
  WRITING_PROPERTIES_OPEN_KEY,
  readWorkspaceFlag,
  subscribeWorkspaceLayoutChanged,
  writeWorkspaceFlag,
} from "../../preferences/workspaceLayoutStore";
import { listChapters } from "../../services/chapters";
import { formatProjectStatus, type Project } from "../../types/project";
import type { ChapterSummary } from "../../types/chapter";
import {
  ChapterEditor,
  type ChapterEditorHandle,
} from "./ChapterEditor";
import { ChapterRelatedKnowledgePanel } from "./ChapterRelatedKnowledgePanel";
import {
  ensureWritingDraft,
  pickDefaultChapter,
} from "./ensureWritingDraft";
import {
  isEditorFrozen,
  requestLeaveWorkspace,
  subscribeEditorFrozen,
} from "./editorSession";
import { FocusScoreRing } from "./FocusScoreRing";
import { WritingOutlineRail } from "./WritingOutlineRail";
import { WritingSplitLayout } from "./WritingSplitLayout";
import { chapterStatusLabel } from "./writingLabels";

type ProjectWorkspaceProps = {
  project: Project;
  onBack: () => void;
  onOpenKnowledgeEntry: (entryId: string) => void;
  initialChapterId?: string | null;
  onInitialChapterApplied?: () => void;
  onWritingChapterChange?: (chapter: AgentChapterAttach | null) => void;
  onAddSelectionToChat?: (input: {
    text: string;
    sourceLabel: string;
    projectId: string;
    chapterId: string;
  }) => void;
  onAttachChapterToAgent?: (chapter: {
    projectId: string;
    chapterId: string;
    title: string;
  }) => void;
};

export function ProjectWorkspace({
  project,
  onBack,
  onOpenKnowledgeEntry,
  initialChapterId = null,
  onInitialChapterApplied,
  onWritingChapterChange,
  onAddSelectionToChat,
  onAttachChapterToAgent,
}: ProjectWorkspaceProps) {
  const translate = useT();
  const [selectedChapter, setSelectedChapter] = useState<ChapterSummary | null>(
    null,
  );
  const [leaving, setLeaving] = useState(false);
  const [editorFrozen, setEditorFrozen] = useState(isEditorFrozen());
  const [deepLinkError, setDeepLinkError] = useState<string | null>(null);
  const [draftError, setDraftError] = useState<string | null>(null);
  const [draftBusy, setDraftBusy] = useState(false);
  const [outlineTick, setOutlineTick] = useState(0);
  const [layoutEpoch, setLayoutEpoch] = useState(0);
  const [propertiesOpen, setPropertiesOpen] = useState(() =>
    readWorkspaceFlag(
      WRITING_PROPERTIES_OPEN_KEY,
      DEFAULT_WORKSPACE_PANE_DEFAULTS.writingPropertiesOpen,
    ),
  );
  const [outlineOpen, setOutlineOpen] = useState(() =>
    readWorkspaceFlag(
      WRITING_OUTLINE_OPEN_KEY,
      DEFAULT_WORKSPACE_PANE_DEFAULTS.writingOutlineOpen,
    ),
  );
  const [linkedEntryNames, setLinkedEntryNames] = useState<string[]>([]);
  const editorRef = useRef<ChapterEditorHandle>(null);
  const initialChapterIdRef = useRef<string | null>(initialChapterId);
  const onInitialChapterAppliedRef = useRef(onInitialChapterApplied);
  const onWritingChapterChangeRef = useRef(onWritingChapterChange);
  onWritingChapterChangeRef.current = onWritingChapterChange;
  const autoOpenStartedRef = useRef(false);
  initialChapterIdRef.current = initialChapterId;
  onInitialChapterAppliedRef.current = onInitialChapterApplied;
  const projectWritable = project.status !== "archived";

  const draftTitles = useCallback(
    () => ({
      volume: t("writing.workspace.defaultVolume", getLocale()),
      chapter: t("writing.workspace.defaultDocument", getLocale()),
    }),
    [],
  );

  useEffect(() => subscribeEditorFrozen(setEditorFrozen), []);

  useEffect(() => {
    return subscribeWorkspaceLayoutChanged(() => {
      setPropertiesOpen(
        readWorkspaceFlag(
          WRITING_PROPERTIES_OPEN_KEY,
          DEFAULT_WORKSPACE_PANE_DEFAULTS.writingPropertiesOpen,
        ),
      );
      setOutlineOpen(
        readWorkspaceFlag(
          WRITING_OUTLINE_OPEN_KEY,
          DEFAULT_WORKSPACE_PANE_DEFAULTS.writingOutlineOpen,
        ),
      );
      setLayoutEpoch((value) => value + 1);
    });
  }, []);

  const selectedChapterIdRef = useRef<string | null>(null);
  selectedChapterIdRef.current = selectedChapter?.id ?? null;

  useEffect(() => {
    setLinkedEntryNames([]);
  }, [selectedChapter?.id]);

  useEffect(() => {
    return subscribeAgentDataChanged((detail) => {
      if (
        detail.projectId != null &&
        detail.projectId !== "" &&
        detail.projectId !== project.id
      ) {
        return;
      }
      // Ensure the outline pane is visible so a remounted tree can paint.
      setOutlineOpen((open) => {
        if (!open) {
          writeWorkspaceFlag(WRITING_OUTLINE_OPEN_KEY, true);
          return true;
        }
        return open;
      });
      setOutlineTick((value) => value + 1);
      // Keep selectedChapter metadata (title, etc.) aligned with DB — outline
      // reload alone does not update this state, and ChapterEditor syncs title
      // from the chapter prop when the same id stays selected.
      const selectedId = selectedChapterIdRef.current;
      if (!selectedId) {
        return;
      }
      void listChapters(project.id)
        .then((chapters) => {
          const fresh = chapters.find((c) => c.id === selectedId);
          if (!fresh) {
            setSelectedChapter(null);
            return;
          }
          setSelectedChapter((prev) => {
            if (!prev || prev.id !== fresh.id) {
              return prev;
            }
            if (
              prev.title === fresh.title &&
              prev.status === fresh.status &&
              prev.updated_at === fresh.updated_at &&
              prev.volume_id === fresh.volume_id &&
              prev.parent_id === fresh.parent_id
            ) {
              return prev;
            }
            return fresh;
          });
        })
        .catch(() => undefined);
    });
  }, [project.id]);

  const commitSelectChapter = useCallback((chapter: ChapterSummary | null) => {
    setSelectedChapter(chapter);
  }, []);

  useEffect(() => {
    if (!selectedChapter) {
      onWritingChapterChangeRef.current?.(null);
      return;
    }
    onWritingChapterChangeRef.current?.({
      projectId: project.id,
      chapterId: selectedChapter.id,
      title: selectedChapter.title,
    });
  }, [project.id, selectedChapter]);

  useEffect(() => {
    return () => {
      onWritingChapterChangeRef.current?.(null);
    };
  }, []);

  function handleTreeSelect(chapter: ChapterSummary | null) {
    const editor = editorRef.current;
    if (!editor) {
      setSelectedChapter(chapter);
      return;
    }
    editor.attemptSelectChapter(chapter);
  }

  function handleChapterDeleted(chapterId: string) {
    removeChapterAttachEverywhere(chapterId);
    if (selectedChapter?.id === chapterId) {
      setSelectedChapter(null);
    }
  }

  function toggleProperties() {
    setPropertiesOpen((current) => {
      const next = !current;
      writeWorkspaceFlag(WRITING_PROPERTIES_OPEN_KEY, next);
      return next;
    });
  }

  function toggleOutline() {
    setOutlineOpen((current) => {
      const next = !current;
      writeWorkspaceFlag(WRITING_OUTLINE_OPEN_KEY, next);
      return next;
    });
  }

  const bumpOutline = useCallback(() => {
    setOutlineTick((value) => value + 1);
  }, []);

  const startOrOpenDraft = useCallback(async () => {
    if (!projectWritable || draftBusy) {
      return;
    }
    setDraftBusy(true);
    setDraftError(null);
    try {
      const chapter = await ensureWritingDraft(project.id, draftTitles());
      bumpOutline();
      const editor = editorRef.current;
      if (!editor) {
        setSelectedChapter(chapter);
      } else {
        editor.attemptSelectChapter(chapter);
      }
    } catch {
      setDraftError(t("writing.workspace.startWritingFailed", getLocale()));
    } finally {
      setDraftBusy(false);
    }
  }, [bumpOutline, draftBusy, draftTitles, project.id, projectWritable]);

  useEffect(() => {
    autoOpenStartedRef.current = false;
  }, [project.id]);

  useEffect(() => {
    if (!initialChapterId) {
      return;
    }

    const targetChapterId = initialChapterId;
    const projectId = project.id;
    let cancelled = false;

    void (async () => {
      try {
        const chapters = await listChapters(projectId);
        if (cancelled || initialChapterIdRef.current !== targetChapterId) {
          return;
        }

        const found = chapters.find((chapter) => chapter.id === targetChapterId);
        if (!found || found.project_id !== projectId) {
          setDeepLinkError(
            t("writing.workspace.chapterNotFound", getLocale()),
          );
          onInitialChapterAppliedRef.current?.();
          return;
        }

        setDeepLinkError(null);
        const editor = editorRef.current;
        if (!editor) {
          setSelectedChapter(found);
        } else {
          editor.attemptSelectChapter(found);
        }
        onInitialChapterAppliedRef.current?.();
      } catch {
        if (cancelled || initialChapterIdRef.current !== targetChapterId) {
          return;
        }
        setDeepLinkError(t("errors.generic", getLocale()));
        onInitialChapterAppliedRef.current?.();
      }
    })();

    return () => {
      cancelled = true;
    };
  }, [initialChapterId, project.id]);

  // Restore the latest chapter when the project already has content.
  // Empty projects stay empty until the user starts writing.
  useEffect(() => {
    if (initialChapterId || autoOpenStartedRef.current) {
      return;
    }
    autoOpenStartedRef.current = true;
    const projectId = project.id;
    let cancelled = false;

    void (async () => {
      try {
        const chapters = await listChapters(projectId);
        if (cancelled) {
          return;
        }
        const chapter = pickDefaultChapter(chapters);
        if (!chapter) {
          return;
        }
        const editor = editorRef.current;
        if (!editor) {
          setSelectedChapter(chapter);
        } else {
          editor.attemptSelectChapter(chapter);
        }
      } catch {
        // Leave empty; user can start writing manually.
      }
    })();

    return () => {
      cancelled = true;
    };
  }, [initialChapterId, project.id]);

  async function handleBack() {
    if (leaving) {
      return;
    }
    setLeaving(true);
    try {
      const allowed = await requestLeaveWorkspace();
      if (!allowed) {
        return;
      }
      onBack();
    } finally {
      setLeaving(false);
    }
  }

  return (
    <div className="project-workspace">
      <WorkspaceToolbar
        backLabel={translate("writing.workspace.back")}
        onBack={() => void handleBack()}
        backDisabled={leaving}
        title={project.name}
        status={
          <span className="status-chip" data-status={project.status}>
            {formatProjectStatus(project.status)}
          </span>
        }
        description={project.description}
        end={
          <>
            <FocusScoreRing />
            <button
              type="button"
              className={
                outlineOpen
                  ? "icon-button project-workspace__outline-toggle is-active"
                  : "icon-button project-workspace__outline-toggle"
              }
              aria-pressed={outlineOpen}
              aria-label={
                outlineOpen
                  ? translate("writing.workspace.hideOutline")
                  : translate("writing.workspace.showOutline")
              }
              title={
                outlineOpen
                  ? translate("writing.workspace.hideOutline")
                  : translate("writing.workspace.showOutline")
              }
              onClick={toggleOutline}
            >
              <Icon name="writing" size={16} />
            </button>
            <button
              type="button"
              className={
                propertiesOpen
                  ? "icon-button project-workspace__properties-toggle is-active"
                  : "icon-button project-workspace__properties-toggle"
              }
              aria-pressed={propertiesOpen}
              aria-label={
                propertiesOpen
                  ? translate("writing.workspace.hideProperties")
                  : translate("writing.workspace.showProperties")
              }
              title={
                propertiesOpen
                  ? translate("writing.workspace.hideProperties")
                  : translate("writing.workspace.showProperties")
              }
              onClick={toggleProperties}
            >
              <Icon name="panel" size={16} />
            </button>
          </>
        }
      />

      {deepLinkError ? (
        <p className="status status--error banner-error">{deepLinkError}</p>
      ) : null}
      {draftError ? (
        <p className="status status--error banner-error">{draftError}</p>
      ) : null}

      <WritingSplitLayout
        key={layoutEpoch}
        leftCollapsed={!outlineOpen}
        rightCollapsed={!propertiesOpen}
        resizeLeftLabel={translate("writing.split.resizeVolumes")}
        resizeRightLabel={translate("writing.split.resizeProperties")}
        left={
          <WritingOutlineRail
            key={`outline-${project.id}`}
            projectId={project.id}
            writingFormat={project.writing_format}
            projectWritable={projectWritable}
            selectedChapterId={selectedChapter?.id ?? null}
            reloadToken={outlineTick}
            draftBusy={draftBusy}
            onSelectChapter={handleTreeSelect}
            onClearSelection={() => {
              editorRef.current?.discardAndClear();
              setSelectedChapter(null);
            }}
            onChapterDeleted={handleChapterDeleted}
            onStagesChangedWorkingCopy={() => {
              // Keep stages tab; restore the same chapter if it still exists
              // after switch/merge (IDs are stable across snapshots).
              const keepId = selectedChapterIdRef.current;
              editorRef.current?.discardAndClear();
              setOutlineTick((n) => n + 1);
              void listChapters(project.id)
                .then((chapters) => {
                  const kept = keepId
                    ? (chapters.find((chapter) => chapter.id === keepId) ??
                      null)
                    : null;
                  setSelectedChapter(kept ?? pickDefaultChapter(chapters));
                })
                .catch(() => {
                  setSelectedChapter(null);
                });
            }}
          />
        }
        center={
          <ChapterEditor
            ref={editorRef}
            projectId={project.id}
            chapter={selectedChapter}
            projectWritable={projectWritable}
            onSelectChapter={commitSelectChapter}
            onStartWriting={
              projectWritable ? () => void startOrOpenDraft() : undefined
            }
            startWritingBusy={draftBusy}
            onAddSelectionToChat={onAddSelectionToChat}
            onAttachChapterToAgent={onAttachChapterToAgent}
            onOpenKnowledgeEntry={onOpenKnowledgeEntry}
            linkedEntryNames={linkedEntryNames}
          />
        }
        right={
          <aside
            className="panel panel--detail writing-properties-rail"
            aria-label={translate("writing.workspace.aria.properties")}
          >
            <div className="rail-toolbar">
              <h3 className="rail-title">
                {translate("writing.related.title")}
              </h3>
              {selectedChapter ? (
                <span className="rail-meta">
                  {translate("writing.workspace.propertiesStatus", {
                    status: chapterStatusLabel(selectedChapter.status),
                  })}
                </span>
              ) : null}
            </div>
            {!projectWritable ? (
              <p className="status">
                {translate("writing.workspace.archivedNotice")}
              </p>
            ) : null}
            <ChapterRelatedKnowledgePanel
              projectId={project.id}
              chapterId={selectedChapter?.id ?? null}
              projectWritable={projectWritable}
              editorFrozen={editorFrozen}
              onOpenEntry={onOpenKnowledgeEntry}
              onLinkedEntryNamesChange={setLinkedEntryNames}
            />
          </aside>
        }
      />
    </div>
  );
}
