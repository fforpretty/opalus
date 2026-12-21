import { useCallback, useEffect, useState } from "react";
import { EmptyState } from "../components/EmptyState";
import { PageHeader } from "../components/PageHeader";
import { subscribeAgentDataChanged } from "../features/agent/agentDataChanged";
import { useT } from "../i18n";
import { listProjects } from "../services/projects";
import {
  listRecentlyEdited,
  recentlyEditedTitle,
  type RecentlyEditedItem,
} from "../services/recentEdits";
import { formatProjectStatus, type Project } from "../types/project";

const HOME_RECENT_PROJECTS_LIMIT = 5;

type HomePageProps = {
  onOpenWritingProject?: (
    projectId: string,
  ) => Promise<boolean> | boolean;
  onOpenWritingChapter?: (
    projectId: string,
    chapterId: string,
  ) => Promise<boolean> | boolean;
  onOpenKnowledgeEntry?: (
    projectId: string,
    entryId: string,
  ) => Promise<boolean> | boolean;
};

export function HomePage({
  onOpenWritingProject,
  onOpenWritingChapter,
  onOpenKnowledgeEntry,
}: HomePageProps) {
  const t = useT();
  const [projects, setProjects] = useState<Project[]>([]);
  const [recentItems, setRecentItems] = useState<RecentlyEditedItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [loadFailed, setLoadFailed] = useState(false);
  const [recentFailed, setRecentFailed] = useState(false);
  const [openingId, setOpeningId] = useState<string | null>(null);

  const refreshHome = useCallback(async () => {
    setLoading(true);
    setLoadFailed(false);
    setRecentFailed(false);
    const projectsResult = await listProjects()
      .then((rows) => ({ ok: true as const, rows }))
      .catch(() => ({ ok: false as const }));
    const recentResult = await listRecentlyEdited(HOME_RECENT_PROJECTS_LIMIT)
      .then((rows) => ({ ok: true as const, rows }))
      .catch(() => ({ ok: false as const }));
    if (projectsResult.ok) {
      setProjects(projectsResult.rows.slice(0, HOME_RECENT_PROJECTS_LIMIT));
    } else {
      setLoadFailed(true);
      setProjects([]);
    }
    if (recentResult.ok) {
      setRecentItems(recentResult.rows);
    } else {
      setRecentFailed(true);
      setRecentItems([]);
    }
    setLoading(false);
  }, []);

  useEffect(() => {
    void refreshHome();
  }, [refreshHome]);

  useEffect(() => subscribeAgentDataChanged(() => {
    void refreshHome();
  }), [refreshHome]);

  async function handleOpenProject(project: Project) {
    if (openingId !== null) {
      return;
    }
    setOpeningId(project.id);
    try {
      await onOpenWritingProject?.(project.id);
    } finally {
      setOpeningId(null);
    }
  }

  async function handleOpenRecent(item: RecentlyEditedItem) {
    if (openingId !== null) {
      return;
    }
    setOpeningId(item.id);
    try {
      if (item.kind === "chapter") {
        await onOpenWritingChapter?.(item.project_id, item.id);
      } else {
        await onOpenKnowledgeEntry?.(item.project_id, item.id);
      }
    } finally {
      setOpeningId(null);
    }
  }

  return (
    <div className="page-stack home-page">
      <section className="home-hero">
        <p className="home-hero__eyebrow">{t("nav.home.description")}</p>
        <h2 className="home-hero__title">{t("home.greeting")}</h2>
        <p className="home-hero__lede">{t("home.lede")}</p>
      </section>

      <section className="panel home-section">
        <PageHeader title={t("home.recentProjects")} />
        {loading ? <p className="status">{t("home.loading")}</p> : null}
        {loadFailed ? (
          <p className="status status--error">{t("errors.generic")}</p>
        ) : null}
        {!loading && !loadFailed && projects.length === 0 ? (
          <EmptyState
            title={t("home.empty.title")}
            description={t("home.empty.description")}
          />
        ) : null}
        {!loading && projects.length > 0 ? (
          <ul className="home-list">
            {projects.map((project) => {
              const busy = openingId === project.id;
              return (
                <li key={project.id} className="home-list__item">
                  <div className="home-list__body">
                    <div className="home-list__title-row">
                      <h3 className="home-list__name">{project.name}</h3>
                      <span
                        className="status-chip"
                        data-status={project.status}
                      >
                        {formatProjectStatus(project.status)}
                      </span>
                    </div>
                    {project.description ? (
                      <p className="home-list__description">
                        {project.description}
                      </p>
                    ) : null}
                  </div>
                  <div className="home-list__actions">
                    <button
                      type="button"
                      className="button--quiet button--sm"
                      disabled={openingId !== null}
                      onClick={() => void handleOpenProject(project)}
                    >
                      {busy
                        ? t("home.recentProjects.opening")
                        : t("home.recentProjects.open")}
                    </button>
                  </div>
                </li>
              );
            })}
          </ul>
        ) : null}
      </section>

      <section className="panel home-section">
        <PageHeader
          title={t("home.recentlyEdited")}
          description={t("home.recentlyEdited.description")}
        />
        {loading ? <p className="status">{t("home.loading")}</p> : null}
        {!loading && recentFailed ? (
          <p className="status status--error">{t("errors.generic")}</p>
        ) : null}
        {!loading && !recentFailed && recentItems.length === 0 ? (
          <p className="home-page__quiet-empty">{t("home.nothingEdited")}</p>
        ) : null}
        {!loading && !recentFailed && recentItems.length > 0 ? (
          <ul className="home-list">
            {recentItems.map((item) => {
              const title = recentlyEditedTitle(item);
              const kindLabel =
                item.kind === "chapter"
                  ? t("home.recentlyEdited.kindChapter")
                  : t("home.recentlyEdited.kindKnowledge");
              const busy = openingId === item.id;
              return (
                <li key={`${item.kind}:${item.id}`} className="home-list__item">
                  <div className="home-list__body">
                    <div className="home-list__title-row">
                      <h3 className="home-list__name">{title}</h3>
                      <span className="status-chip">{kindLabel}</span>
                    </div>
                    <p className="home-list__description">{item.project_name}</p>
                  </div>
                  <div className="home-list__actions">
                    <button
                      type="button"
                      className="button--quiet button--sm"
                      disabled={openingId !== null}
                      onClick={() => void handleOpenRecent(item)}
                    >
                      {busy
                        ? t("home.recentlyEdited.opening")
                        : t("home.recentlyEdited.open")}
                    </button>
                  </div>
                </li>
              );
            })}
          </ul>
        ) : null}
      </section>
    </div>
  );
}
