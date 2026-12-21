import { useCallback, useEffect, useState } from "react";
import { EmptyState } from "../../components/EmptyState";
import { useT } from "../../i18n";
import {
  listLibraryKnowledgeEntries,
  listLibraryTypeNames,
} from "../../services/library";
import { listProjects } from "../../services/projects";
import { toAppError } from "../../services/errors";
import type { LibraryKnowledgeEntry } from "../../types/library";
import type { Project } from "../../types/project";

type LibraryCatalogProps = {
  onOpenEntry: (projectId: string, entryId: string) => void;
};

function formatUpdatedAt(value: string): string {
  try {
    return new Date(value).toLocaleString();
  } catch {
    return value;
  }
}

export function LibraryCatalog({ onOpenEntry }: LibraryCatalogProps) {
  const t = useT();
  const [projects, setProjects] = useState<Project[]>([]);
  const [typeNames, setTypeNames] = useState<string[]>([]);
  const [entries, setEntries] = useState<LibraryKnowledgeEntry[]>([]);
  const [projectId, setProjectId] = useState("");
  const [typeName, setTypeName] = useState("");
  const [query, setQuery] = useState("");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  const refreshMeta = useCallback(async () => {
    try {
      const [projectRows, types] = await Promise.all([
        listProjects(false),
        listLibraryTypeNames(),
      ]);
      setProjects(projectRows);
      setTypeNames(types);
    } catch (err) {
      setError(toAppError(err).message);
    }
  }, []);

  const refreshEntries = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const rows = await listLibraryKnowledgeEntries({
        projectId: projectId || null,
        typeName: typeName || null,
        query: query.trim() || null,
      });
      setEntries(rows);
    } catch (err) {
      setError(toAppError(err).message);
      setEntries([]);
    } finally {
      setLoading(false);
    }
  }, [projectId, typeName, query]);

  useEffect(() => {
    void refreshMeta();
  }, [refreshMeta]);

  useEffect(() => {
    const handle = window.setTimeout(() => {
      void refreshEntries();
    }, 150);
    return () => window.clearTimeout(handle);
  }, [refreshEntries]);

  return (
    <div className="page-stack library-page">
      <section className="panel">
        <p className="project-list-page__note">
          {t("knowledge.library.page.note")}
        </p>
        <div className="library-page__filters">
          <label className="field">
            <span>{t("knowledge.library.filters.project")}</span>
            <select
              value={projectId}
              onChange={(event) => setProjectId(event.target.value)}
            >
              <option value="">
                {t("knowledge.library.filters.projectAll")}
              </option>
              {projects.map((project) => (
                <option key={project.id} value={project.id}>
                  {project.name}
                </option>
              ))}
            </select>
          </label>
          <label className="field">
            <span>{t("knowledge.library.filters.type")}</span>
            <select
              value={typeName}
              onChange={(event) => setTypeName(event.target.value)}
            >
              <option value="">{t("knowledge.library.filters.typeAll")}</option>
              {typeNames.map((name) => (
                <option key={name} value={name}>
                  {name}
                </option>
              ))}
            </select>
          </label>
          <label className="field">
            <span>{t("knowledge.library.filters.search")}</span>
            <input
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder={t("knowledge.library.filters.search")}
            />
          </label>
        </div>

        {error ? <p className="status status--error">{error}</p> : null}
        {loading ? (
          <p className="status">{t("knowledge.library.loading")}</p>
        ) : null}

        {!loading && !error && entries.length === 0 ? (
          <EmptyState
            title={t("knowledge.library.empty")}
            description={t("knowledge.library.page.note")}
          />
        ) : null}

        {!loading && entries.length > 0 ? (
          <ul className="library-entry-list">
            {entries.map((entry) => (
              <li key={entry.id} className="library-entry-card">
                <div className="library-entry-card__main">
                  <h3 className="library-entry-card__name">{entry.name}</h3>
                  <p className="library-entry-card__meta">
                    <span>
                      {t("knowledge.library.column.project")}:{" "}
                      {entry.project_name}
                    </span>
                    <span>
                      {t("knowledge.library.column.type")}: {entry.type_name}
                    </span>
                    <span>
                      {t("knowledge.library.column.updated")}:{" "}
                      {formatUpdatedAt(entry.updated_at)}
                    </span>
                  </p>
                  {entry.summary.trim() ? (
                    <p className="library-entry-card__summary">
                      {entry.summary}
                    </p>
                  ) : null}
                </div>
                <div className="library-entry-card__actions">
                  <button
                    type="button"
                    className="button--primary"
                    onClick={() => onOpenEntry(entry.project_id, entry.id)}
                  >
                    {t("knowledge.library.openInKnowledge")}
                  </button>
                </div>
              </li>
            ))}
          </ul>
        ) : null}
      </section>
    </div>
  );
}
