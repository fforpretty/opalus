import { useCallback, useEffect, useRef, useState } from "react";
import { ConfirmDialog } from "../components/ConfirmDialog";
import { subscribeAgentDataChanged } from "../features/agent/agentDataChanged";
import { notifyAppAfterProjectListAction } from "../features/agent/projectDeletedNotify";
import { notifyAppAfterProjectNotFound } from "../features/agent/projectNotFoundNotify";
import { KnowledgeWorkspace } from "../features/knowledge/KnowledgeWorkspace";
import { LibraryCatalog } from "../features/knowledge/LibraryCatalog";
import { useT } from "../i18n";
import {
  ProjectFormDialog,
  type ProjectFormValues,
} from "../features/writing/ProjectFormDialog";
import { ProjectList } from "../features/writing/ProjectList";
import {
  archiveProject,
  createProject,
  deleteProject,
  getProject,
  listProjects,
  updateProject,
} from "../services/projects";
import type { Project } from "../types/project";

type EntranceMode = "list" | "library";

type View =
  | { kind: "list" }
  | { kind: "library" }
  | { kind: "workspace"; projectId: string; returnTo: EntranceMode };

type DialogState =
  | { kind: "closed" }
  | { kind: "create" }
  | { kind: "edit"; project: Project };

type ConfirmState =
  | { kind: "closed" }
  | { kind: "archive"; project: Project }
  | { kind: "delete"; project: Project };

type KnowledgePageProps = {
  deepLink?: { projectId: string; entryId: string } | null;
  /**
   * App session memory: reopen this project after leaving Knowledge (e.g. Home)
   * unless the user explicitly returned to the list.
   */
  restoreProjectId?: string | null;
  onDeepLinkConsumed?: () => void;
  /** Reports Main route workspace project only (null = not in a project view). */
  onWorkspaceProjectIdChange?: (projectId: string | null) => void;
  /**
   * App session memory for Knowledge restore. Pass id when workspace is open;
   * pass null only for intentional leave to list (not page unmount).
   */
  onRememberWorkspaceProjectId?: (projectId: string | null) => void;
  /** App-owned: notify only after deleteProject succeeds (never archive). */
  onProjectDeleted?: (deletedProjectId: string) => void;
  /** App-owned: notify only for explicit getProject NOT_FOUND. */
  onProjectNotFound?: (failedProjectId: string) => void;
  /** Reports the open Knowledge entry for Agent context affordances. */
  onKnowledgeEntryChange?: (
    entry: { projectId: string; entryId: string; title: string } | null,
  ) => void;
  onAttachKnowledgeToAgent?: (entry: {
    projectId: string;
    entryId: string;
    title: string;
  }) => void;
  onOpenWritingChapter?: (projectId: string, chapterId: string) => void;
};

function entranceView(mode: EntranceMode): View {
  return mode === "library" ? { kind: "library" } : { kind: "list" };
}

export function KnowledgePage({
  deepLink = null,
  restoreProjectId = null,
  onDeepLinkConsumed,
  onWorkspaceProjectIdChange,
  onRememberWorkspaceProjectId,
  onProjectDeleted,
  onProjectNotFound,
  onKnowledgeEntryChange,
  onAttachKnowledgeToAgent,
  onOpenWritingChapter,
}: KnowledgePageProps) {
  const translate = useT();
  const [view, setView] = useState<View>(() =>
    restoreProjectId
      ? {
          kind: "workspace",
          projectId: restoreProjectId,
          returnTo: "list",
        }
      : { kind: "list" },
  );
  const [projects, setProjects] = useState<Project[]>([]);
  const [workspaceProject, setWorkspaceProject] = useState<Project | null>(null);
  const [loading, setLoading] = useState(true);
  const [listError, setListError] = useState<unknown | null>(null);
  const [dialog, setDialog] = useState<DialogState>({ kind: "closed" });
  const [dialogBusy, setDialogBusy] = useState(false);
  const [dialogError, setDialogError] = useState<unknown | null>(null);
  const [confirm, setConfirm] = useState<ConfirmState>({ kind: "closed" });
  const [confirmBusy, setConfirmBusy] = useState(false);
  const [actionError, setActionError] = useState<unknown | null>(null);
  const [listScope, setListScope] = useState<"active" | "archived">("active");
  const [pendingEntryId, setPendingEntryId] = useState<string | null>(null);
  const onDeepLinkConsumedRef = useRef(onDeepLinkConsumed);
  onDeepLinkConsumedRef.current = onDeepLinkConsumed;
  const onWorkspaceProjectIdChangeRef = useRef(onWorkspaceProjectIdChange);
  onWorkspaceProjectIdChangeRef.current = onWorkspaceProjectIdChange;
  const onRememberWorkspaceProjectIdRef = useRef(onRememberWorkspaceProjectId);
  onRememberWorkspaceProjectIdRef.current = onRememberWorkspaceProjectId;
  const onProjectNotFoundRef = useRef(onProjectNotFound);
  onProjectNotFoundRef.current = onProjectNotFound;

  useEffect(() => {
    if (!deepLink) {
      return;
    }
    setView((prev) => ({
      kind: "workspace",
      projectId: deepLink.projectId,
      returnTo: prev.kind === "workspace" ? prev.returnTo : prev.kind,
    }));
    setPendingEntryId(deepLink.entryId);
    onDeepLinkConsumedRef.current?.();
  }, [deepLink]);

  useEffect(() => {
    const open =
      view.kind === "workspace" &&
      workspaceProject !== null &&
      workspaceProject.id === view.projectId;
    onWorkspaceProjectIdChangeRef.current?.(open ? workspaceProject.id : null);
    if (open) {
      onRememberWorkspaceProjectIdRef.current?.(workspaceProject.id);
    }
  }, [view, workspaceProject]);

  useEffect(() => {
    return () => {
      onWorkspaceProjectIdChangeRef.current?.(null);
    };
  }, []);

  const refreshProjects = useCallback(async () => {
    setLoading(true);
    setListError(null);
    try {
      const rows = await listProjects(listScope === "archived");
      setProjects(
        listScope === "archived"
          ? rows.filter((project) => project.status === "archived")
          : rows,
      );
    } catch (error) {
      setListError(error);
    } finally {
      setLoading(false);
    }
  }, [listScope]);

  useEffect(() => {
    void refreshProjects();
  }, [refreshProjects]);

  useEffect(() => {
    return subscribeAgentDataChanged(() => {
      void refreshProjects();
      if (view.kind !== "workspace") {
        return;
      }
      const projectId = view.projectId;
      const returnTo = view.returnTo;
      void getProject(projectId)
        .then((project) => {
          setWorkspaceProject(project);
          setActionError(null);
        })
        .catch((error) => {
          setActionError(error);
          setView(entranceView(returnTo));
          onRememberWorkspaceProjectIdRef.current?.(null);
          notifyAppAfterProjectNotFound({
            error,
            projectId,
            onProjectNotFound: onProjectNotFoundRef.current,
          });
        });
    });
  }, [refreshProjects, view]);

  useEffect(() => {
    if (view.kind !== "workspace") {
      setWorkspaceProject(null);
      return;
    }

    let cancelled = false;
    const tokenProjectId = view.projectId;
    const returnTo = view.returnTo;
    void (async () => {
      try {
        const project = await getProject(tokenProjectId);
        if (!cancelled) {
          setWorkspaceProject(project);
          setActionError(null);
        }
      } catch (error) {
        if (!cancelled) {
          setActionError(error);
          setView(entranceView(returnTo));
          onRememberWorkspaceProjectIdRef.current?.(null);
          notifyAppAfterProjectNotFound({
            error,
            projectId: tokenProjectId,
            onProjectNotFound: onProjectNotFoundRef.current,
          });
          await refreshProjects();
        }
      }
    })();

    return () => {
      cancelled = true;
    };
  }, [view, refreshProjects]);

  async function handleSubmit(values: ProjectFormValues) {
    setDialogBusy(true);
    setDialogError(null);
    try {
      if (dialog.kind === "create") {
        await createProject(values);
      } else if (dialog.kind === "edit") {
        await updateProject({
          id: dialog.project.id,
          name: values.name,
          description: values.description,
          status: values.status,
        });
      }
      setDialog({ kind: "closed" });
      await refreshProjects();
      if (view.kind === "workspace" && dialog.kind === "edit") {
        const refreshed = await getProject(dialog.project.id);
        setWorkspaceProject(refreshed);
      }
    } catch (error) {
      setDialogError(error);
    } finally {
      setDialogBusy(false);
    }
  }

  async function runConfirmedAction() {
    if (confirm.kind === "closed" || confirmBusy) {
      return;
    }
    const project = confirm.project;
    const action = confirm.kind;
    setConfirmBusy(true);
    setActionError(null);
    try {
      if (action === "archive") {
        await archiveProject(project.id);
      } else {
        await deleteProject(project.id);
      }
      setConfirm({ kind: "closed" });
      // App clears Agent binding when deleted id matches; archive never notifies.
      notifyAppAfterProjectListAction({
        action,
        projectId: project.id,
        onProjectDeleted,
      });
      if (view.kind === "workspace" && view.projectId === project.id) {
        setView(entranceView(view.returnTo));
        setPendingEntryId(null);
        onRememberWorkspaceProjectId?.(null);
      }
      await refreshProjects();
    } catch (error) {
      setActionError(error);
    } finally {
      setConfirmBusy(false);
    }
  }

  function openWorkspace(projectId: string, returnTo: EntranceMode) {
    setView({ kind: "workspace", projectId, returnTo });
  }

  const entranceMode: EntranceMode =
    view.kind === "workspace" ? view.returnTo : view.kind;

  return (
    <>
      {actionError != null ? (
        <p className="status status--error banner-error">
          {translate("errors.generic")}
        </p>
      ) : null}

      {view.kind === "list" || view.kind === "library" ? (
        <div className="knowledge-entrance">
          <div
            className="knowledge-mode-tabs"
            role="tablist"
            aria-label={translate("knowledge.mode.aria")}
          >
            <button
              type="button"
              role="tab"
              className={
                entranceMode === "list"
                  ? "knowledge-mode-tabs__btn is-active"
                  : "knowledge-mode-tabs__btn"
              }
              aria-selected={entranceMode === "list"}
              onClick={() => setView({ kind: "list" })}
            >
              {translate("knowledge.mode.projects")}
            </button>
            <button
              type="button"
              role="tab"
              className={
                entranceMode === "library"
                  ? "knowledge-mode-tabs__btn is-active"
                  : "knowledge-mode-tabs__btn"
              }
              aria-selected={entranceMode === "library"}
              onClick={() => setView({ kind: "library" })}
            >
              {translate("knowledge.mode.library")}
            </button>
          </div>

          {view.kind === "list" ? (
            <ProjectList
              note={translate("knowledge.page.note")}
              projects={projects}
              loading={loading}
              error={listError != null ? translate("errors.generic") : null}
              listScope={listScope}
              onListScopeChange={setListScope}
              onCreate={() => {
                setDialogError(null);
                setDialog({ kind: "create" });
              }}
              onOpen={(project) => openWorkspace(project.id, "list")}
              onEdit={(project) => {
                setDialogError(null);
                setDialog({ kind: "edit", project });
              }}
              onArchive={(project) =>
                setConfirm({ kind: "archive", project })
              }
              onDelete={(project) =>
                setConfirm({ kind: "delete", project })
              }
            />
          ) : (
            <LibraryCatalog
              onOpenEntry={(projectId, entryId) => {
                setPendingEntryId(entryId);
                openWorkspace(projectId, "library");
              }}
            />
          )}
        </div>
      ) : workspaceProject &&
        view.kind === "workspace" &&
        workspaceProject.id === view.projectId ? (
        <KnowledgeWorkspace
          project={workspaceProject}
          initialEntryId={pendingEntryId}
          onInitialEntryApplied={() => setPendingEntryId(null)}
          onKnowledgeEntryChange={onKnowledgeEntryChange}
          onAttachKnowledgeToAgent={onAttachKnowledgeToAgent}
          onOpenChapter={
            onOpenWritingChapter
              ? (projectId, chapterId) => {
                  void onOpenWritingChapter(projectId, chapterId);
                }
              : undefined
          }
          onBack={() => {
            setView(entranceView(view.returnTo));
            setPendingEntryId(null);
            onRememberWorkspaceProjectId?.(null);
            void refreshProjects();
          }}
        />
      ) : (
        <p className="status">{translate("writing.projects.opening")}</p>
      )}

      {dialog.kind !== "closed" ? (
        <ProjectFormDialog
          mode={dialog.kind === "create" ? "create" : "edit"}
          initial={dialog.kind === "edit" ? dialog.project : null}
          busy={dialogBusy}
          error={dialogError != null ? translate("errors.generic") : null}
          onClose={() => {
            if (!dialogBusy) {
              setDialog({ kind: "closed" });
            }
          }}
          onSubmit={handleSubmit}
        />
      ) : null}

      {confirm.kind !== "closed" ? (
        <ConfirmDialog
          title={
            confirm.kind === "delete"
              ? translate("writing.projects.deleteTitle")
              : translate("writing.projects.archiveTitle")
          }
          message={
            confirm.kind === "delete"
              ? translate("writing.projects.deleteConfirm", {
                  name: confirm.project.name,
                })
              : translate("writing.projects.archiveConfirm", {
                  name: confirm.project.name,
                })
          }
          confirmLabel={
            confirm.kind === "delete"
              ? translate("writing.projects.delete")
              : translate("writing.projects.archive")
          }
          busy={confirmBusy}
          danger={confirm.kind === "delete"}
          onCancel={() => {
            if (!confirmBusy) {
              setConfirm({ kind: "closed" });
            }
          }}
          onConfirm={() => void runConfirmedAction()}
        />
      ) : null}
    </>
  );
}
