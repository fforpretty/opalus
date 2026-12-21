import { useEffect, useId, useState } from "react";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { useT } from "../../i18n";
import { listLibraryTypeNames } from "../../services/library";
import {
  listSimulationCharacterCandidates,
  listSimulationCharacterTypes,
} from "../../services/simulation";
import type {
  SimulationCharacterCandidate,
  SimulationCharacterTypeOption,
} from "../../types/simulation";
import { simulationErrorMessageKey } from "./mapSimulationError";

type CharacterPickerDialogProps = {
  projectId: string;
  busy: boolean;
  excludeEntryIds: Set<string>;
  onCancel: () => void;
  onSelect: (candidate: SimulationCharacterCandidate) => void;
};

type CastScope = "project" | "library";

export function CharacterPickerDialog({
  projectId,
  busy,
  excludeEntryIds,
  onCancel,
  onSelect,
}: CharacterPickerDialogProps) {
  const t = useT();
  const titleId = useId();
  const [scope, setScope] = useState<CastScope>("project");
  const [types, setTypes] = useState<SimulationCharacterTypeOption[]>([]);
  const [libraryTypeNames, setLibraryTypeNames] = useState<string[]>([]);
  const [typeId, setTypeId] = useState<string>("");
  const [typeName, setTypeName] = useState<string>("Character");
  const [query, setQuery] = useState("");
  const [candidates, setCandidates] = useState<SimulationCharacterCandidate[]>(
    [],
  );
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    void (async () => {
      try {
        if (scope === "project") {
          const loaded = await listSimulationCharacterTypes(projectId);
          if (cancelled) return;
          setTypes(loaded);
          const preferred = loaded.find((item) => item.is_preferred);
          setTypeId(preferred?.id ?? loaded[0]?.id ?? "");
          setError(null);
        } else {
          const names = await listLibraryTypeNames();
          if (cancelled) return;
          setLibraryTypeNames(names);
          setTypeName(
            names.includes("Character") ? "Character" : (names[0] ?? ""),
          );
          setError(null);
        }
      } catch (err) {
        if (!cancelled) {
          setError(t(simulationErrorMessageKey(err)));
        }
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [projectId, scope, t]);

  useEffect(() => {
    if (scope === "project" && !typeId && types.length === 0) {
      setLoading(false);
      return;
    }
    if (scope === "library" && !typeName && libraryTypeNames.length === 0) {
      setLoading(false);
      return;
    }
    let cancelled = false;
    setLoading(true);
    const handle = window.setTimeout(() => {
      void (async () => {
        try {
          const loaded =
            scope === "library"
              ? await listSimulationCharacterCandidates({
                  library: true,
                  typeName: typeName || null,
                  query: query.trim() || null,
                })
              : await listSimulationCharacterCandidates({
                  projectId,
                  library: false,
                  typeId: typeId || null,
                  query: query.trim() || null,
                });
          if (cancelled) return;
          setCandidates(
            loaded.filter((item) => !excludeEntryIds.has(item.entry_id)),
          );
          setError(null);
        } catch (err) {
          if (!cancelled) {
            setError(t(simulationErrorMessageKey(err)));
          }
        } finally {
          if (!cancelled) {
            setLoading(false);
          }
        }
      })();
    }, 150);
    return () => {
      cancelled = true;
      window.clearTimeout(handle);
    };
  }, [
    projectId,
    scope,
    typeId,
    typeName,
    query,
    excludeEntryIds,
    types.length,
    libraryTypeNames.length,
    t,
  ]);

  return (
    <DialogBackdrop
      onClose={busy ? () => undefined : onCancel}
      escapeDismissible={!busy}
      closeOnBackdropClick={!busy}
    >
      <div
        className="dialog dialog--wide"
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
      >
        <h2 id={titleId} className="dialog__title">
          {t("simulation.cast.pickerTitle")}
        </h2>
        <div className="dialog__form">
          <label className="field">
            <span>{t("simulation.cast.scope")}</span>
            <select
              value={scope}
              disabled={busy}
              onChange={(event) =>
                setScope(event.target.value as CastScope)
              }
            >
              <option value="project">
                {t("simulation.cast.scopeProject")}
              </option>
              <option value="library">
                {t("simulation.cast.scopeLibrary")}
              </option>
            </select>
          </label>
          {scope === "project" ? (
            <label className="field">
              <span>{t("simulation.cast.type")}</span>
              <select
                value={typeId}
                disabled={busy || types.length === 0}
                onChange={(event) => setTypeId(event.target.value)}
              >
                {types.map((item) => (
                  <option key={item.id} value={item.id}>
                    {item.name}
                    {item.is_preferred ? " ★" : ""}
                  </option>
                ))}
              </select>
            </label>
          ) : (
            <label className="field">
              <span>{t("simulation.cast.type")}</span>
              <select
                value={typeName}
                disabled={busy || libraryTypeNames.length === 0}
                onChange={(event) => setTypeName(event.target.value)}
              >
                {libraryTypeNames.map((name) => (
                  <option key={name} value={name}>
                    {name}
                  </option>
                ))}
              </select>
            </label>
          )}
          <label className="field">
            <span>{t("simulation.cast.search")}</span>
            <input
              value={query}
              disabled={busy}
              onChange={(event) => setQuery(event.target.value)}
            />
          </label>
          {error ? <p className="status status--error">{error}</p> : null}
          {loading ? (
            <p className="settings-note">{t("writing.projects.opening")}</p>
          ) : candidates.length === 0 ? (
            <p className="settings-note">{t("simulation.cast.noCandidates")}</p>
          ) : (
            <ul className="simulation-candidate-list">
              {candidates.map((item) => (
                <li key={item.entry_id}>
                  <button
                    type="button"
                    className="simulation-candidate"
                    disabled={busy}
                    onClick={() => onSelect(item)}
                  >
                    <span className="simulation-candidate__name">
                      {item.name}
                    </span>
                    <span className="simulation-candidate__meta">
                      {item.type_name}
                      {scope === "library"
                        ? ` · ${item.project_name}`
                        : ""}
                    </span>
                    {item.summary.trim() ? (
                      <span className="simulation-candidate__summary">
                        {item.summary}
                      </span>
                    ) : null}
                  </button>
                </li>
              ))}
            </ul>
          )}
          <div className="dialog__actions">
            <button type="button" disabled={busy} onClick={onCancel}>
              {t("common.cancel")}
            </button>
          </div>
        </div>
      </div>
    </DialogBackdrop>
  );
}
