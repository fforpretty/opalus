import { useState } from "react";
import { useT } from "../../i18n";
import type {
  SceneMemoryCandidateView,
  SceneMemoryExtraction,
  SceneMemoryKind,
  SceneMemoryOrigin,
  SceneMemoryView,
  SimulationMemoryMode,
} from "../../types/simulation";

const SCENE_MEMORY_MODES: SimulationMemoryMode[] = [
  "inherit",
  "auto",
  "hybrid",
  "off",
];

function isSimulationMemoryMode(value: string): value is SimulationMemoryMode {
  return (SCENE_MEMORY_MODES as readonly string[]).includes(value);
}

function memoryModeLabelKey(
  mode: SimulationMemoryMode,
):
  | "simulation.memory.mode.inherit"
  | "simulation.memory.mode.auto"
  | "simulation.memory.mode.hybrid"
  | "simulation.memory.mode.off" {
  switch (mode) {
    case "inherit":
      return "simulation.memory.mode.inherit";
    case "auto":
      return "simulation.memory.mode.auto";
    case "hybrid":
      return "simulation.memory.mode.hybrid";
    case "off":
      return "simulation.memory.mode.off";
  }
}

const SCENE_MEMORY_KINDS: SceneMemoryKind[] = [
  "event",
  "fact",
  "object",
  "decision",
];

function isSceneMemoryKind(value: string): value is SceneMemoryKind {
  return (SCENE_MEMORY_KINDS as readonly string[]).includes(value);
}

function kindLabelKey(
  kind: SceneMemoryKind,
):
  | "simulation.memory.kind.event"
  | "simulation.memory.kind.fact"
  | "simulation.memory.kind.object"
  | "simulation.memory.kind.decision" {
  switch (kind) {
    case "event":
      return "simulation.memory.kind.event";
    case "fact":
      return "simulation.memory.kind.fact";
    case "object":
      return "simulation.memory.kind.object";
    case "decision":
      return "simulation.memory.kind.decision";
  }
}

function originLabelKey(
  origin: SceneMemoryOrigin,
):
  | "simulation.memory.origin.ai_auto"
  | "simulation.memory.origin.ai_confirmed"
  | "simulation.memory.origin.user_confirmed"
  | "simulation.memory.origin.user_created"
  | "simulation.memory.origin.user_edited" {
  switch (origin) {
    case "ai_auto":
      return "simulation.memory.origin.ai_auto";
    case "ai_confirmed":
      return "simulation.memory.origin.ai_confirmed";
    case "user_confirmed":
      return "simulation.memory.origin.user_confirmed";
    case "user_created":
      return "simulation.memory.origin.user_created";
    case "user_edited":
      return "simulation.memory.origin.user_edited";
  }
}

export type SceneMemoryPanelProps = {
  writable: boolean;
  memories: SceneMemoryView[];
  candidates: SceneMemoryCandidateView[];
  latestExtraction: SceneMemoryExtraction | null;
  expectingExtraction: boolean;
  memoriesBusy: boolean;
  candidatesBusy: boolean;
  memoriesError: string | null;
  memoryMode: SimulationMemoryMode;
  memoryModeSaved: SimulationMemoryMode;
  memoryModeBusy: boolean;
  memoryModeError: string | null;
  onMemoryModeChange: (value: SimulationMemoryMode) => void;
  onSaveMemoryMode: () => void;
  includeInactiveTimeline: boolean;
  onIncludeInactiveChange: (value: boolean) => void;
  canCreate: boolean;
  createBusy: boolean;
  extractRetryBusy: boolean;
  onRetryExtraction: () => void;
  onConfirmCandidate: (id: string, edited: boolean) => void;
  onDismissCandidate: (id: string) => void;
  onStartEditCandidate: (candidate: SceneMemoryCandidateView) => void;
  onCancelEditCandidate: () => void;
  editingCandidateId: string | null;
  editCandidateKind: SceneMemoryKind;
  editCandidateContent: string;
  editCandidateSubject: string;
  onEditCandidateKind: (value: SceneMemoryKind) => void;
  onEditCandidateContent: (value: string) => void;
  onEditCandidateSubject: (value: string) => void;
  candidateActionBusy: boolean;
  editingMemoryId: string | null;
  editMemoryKind: SceneMemoryKind;
  editMemoryContent: string;
  editMemorySubject: string;
  editMemoryBusy: boolean;
  onStartEditMemory: (memory: SceneMemoryView) => void;
  onCancelEditMemory: () => void;
  onSaveEditMemory: () => void;
  onEditMemoryKind: (value: SceneMemoryKind) => void;
  onEditMemoryContent: (value: string) => void;
  onEditMemorySubject: (value: string) => void;
  onDeleteMemory: (id: string) => void;
  createKind: SceneMemoryKind;
  createContent: string;
  createSubject: string;
  onCreateKind: (value: SceneMemoryKind) => void;
  onCreateContent: (value: string) => void;
  onCreateSubject: (value: string) => void;
  onCreate: () => void;
};

export function SceneMemoryPanel({
  writable,
  memories,
  candidates,
  latestExtraction,
  expectingExtraction,
  memoriesBusy,
  candidatesBusy,
  memoriesError,
  memoryMode,
  memoryModeSaved,
  memoryModeBusy,
  memoryModeError,
  onMemoryModeChange,
  onSaveMemoryMode,
  includeInactiveTimeline,
  onIncludeInactiveChange,
  canCreate,
  createBusy,
  extractRetryBusy,
  onRetryExtraction,
  onConfirmCandidate,
  onDismissCandidate,
  onStartEditCandidate,
  onCancelEditCandidate,
  editingCandidateId,
  editCandidateKind,
  editCandidateContent,
  editCandidateSubject,
  onEditCandidateKind,
  onEditCandidateContent,
  onEditCandidateSubject,
  candidateActionBusy,
  editingMemoryId,
  editMemoryKind,
  editMemoryContent,
  editMemorySubject,
  editMemoryBusy,
  onStartEditMemory,
  onCancelEditMemory,
  onSaveEditMemory,
  onEditMemoryKind,
  onEditMemoryContent,
  onEditMemorySubject,
  onDeleteMemory,
  createKind,
  createContent,
  createSubject,
  onCreateKind,
  onCreateContent,
  onCreateSubject,
  onCreate,
}: SceneMemoryPanelProps) {
  const t = useT();
  const [createOpen, setCreateOpen] = useState(false);

  const extracting =
    latestExtraction?.status === "pending" ||
    latestExtraction?.status === "running" ||
    (expectingExtraction && !latestExtraction);

  const modeDirty = memoryMode !== memoryModeSaved;

  return (
    <div className="simulation-memory">
      <div className="simulation-memory__toolbar">
        <div className="simulation-memory__mode-row">
          <label className="field field--compact simulation-memory__mode">
            <span>{t("simulation.memory.mode")}</span>
            <select
              value={memoryMode}
              disabled={memoryModeBusy || !writable}
              aria-label={t("simulation.memory.mode")}
              onChange={(event) => {
                const next = event.target.value;
                if (isSimulationMemoryMode(next)) {
                  onMemoryModeChange(next);
                }
              }}
            >
              {SCENE_MEMORY_MODES.map((mode) => (
                <option key={mode} value={mode}>
                  {t(memoryModeLabelKey(mode))}
                </option>
              ))}
            </select>
          </label>
          {writable ? (
            <button
              type="button"
              className="button--secondary button--sm"
              disabled={memoryModeBusy || !modeDirty}
              onClick={onSaveMemoryMode}
            >
              {memoryModeBusy
                ? t("common.saving")
                : t("simulation.memory.saveMode")}
            </button>
          ) : null}
        </div>
        <p className="simulation-memory__hint">{t("simulation.memory.modeHint")}</p>
        {memoryModeError ? (
          <p className="status status--error">{memoryModeError}</p>
        ) : null}
        <label className="simulation-memory__filter">
          <input
            type="checkbox"
            checked={includeInactiveTimeline}
            disabled={memoriesBusy || candidatesBusy}
            onChange={(event) => onIncludeInactiveChange(event.target.checked)}
          />
          <span>{t("simulation.memory.showInactive")}</span>
        </label>
        {extracting ? (
          <span className="simulation-memory__status">
            {t("simulation.memory.extract.running")}
          </span>
        ) : null}
        {latestExtraction?.status === "completed" && !extracting ? (
          <span className="simulation-memory__status">
            {t("simulation.memory.extract.completed", {
              n: String(latestExtraction.created_count),
            })}
          </span>
        ) : null}
        {latestExtraction?.status === "failed" && !extracting ? (
          <div className="simulation-memory__status-row">
            <span className="simulation-memory__status simulation-memory__status--error">
              {t("simulation.memory.extract.failed")}
            </span>
            {writable ? (
              <button
                type="button"
                className="button--ghost button--sm"
                disabled={extractRetryBusy || !canCreate}
                onClick={onRetryExtraction}
              >
                {extractRetryBusy
                  ? t("common.saving")
                  : t("simulation.memory.extract.retry")}
              </button>
            ) : null}
          </div>
        ) : null}
      </div>

      {memoriesError ? (
        <p className="status status--error">{memoriesError}</p>
      ) : null}

      {candidates.length > 0 ? (
        <section className="simulation-memory__group">
          <header className="simulation-memory__group-head">
            <h4>{t("simulation.memory.candidatesTitle")}</h4>
            <span className="simulation-memory__count">
              {t("simulation.memory.candidatesCount", {
                n: String(candidates.length),
              })}
            </span>
          </header>
          <p className="simulation-memory__hint">
            {t("simulation.memory.candidateHint")}
          </p>
          <ul className="simulation-memory__list">
            {candidates.map((candidate) => {
              const editing = editingCandidateId === candidate.id;
              return (
                <li
                  key={candidate.id}
                  className="simulation-memory-card simulation-memory-card--candidate"
                >
                  {editing ? (
                    <div className="simulation-memory-card__form">
                      <label className="field field--compact">
                        <span>{t("simulation.memory.kind")}</span>
                        <select
                          value={editCandidateKind}
                          disabled={candidateActionBusy}
                          onChange={(event) => {
                            const next = event.target.value;
                            if (isSceneMemoryKind(next)) {
                              onEditCandidateKind(next);
                            }
                          }}
                        >
                          {SCENE_MEMORY_KINDS.map((kind) => (
                            <option key={kind} value={kind}>
                              {t(kindLabelKey(kind))}
                            </option>
                          ))}
                        </select>
                      </label>
                      <label className="field field--compact">
                        <span>{t("simulation.memory.content")}</span>
                        <textarea
                          rows={3}
                          value={editCandidateContent}
                          disabled={candidateActionBusy}
                          onChange={(event) =>
                            onEditCandidateContent(event.target.value)
                          }
                        />
                      </label>
                      <label className="field field--compact">
                        <span>{t("simulation.memory.subjectOptional")}</span>
                        <input
                          type="text"
                          value={editCandidateSubject}
                          disabled={candidateActionBusy}
                          onChange={(event) =>
                            onEditCandidateSubject(event.target.value)
                          }
                        />
                      </label>
                      <div className="simulation-memory-card__actions">
                        <button
                          type="button"
                          className="button--secondary button--sm"
                          disabled={candidateActionBusy}
                          onClick={onCancelEditCandidate}
                        >
                          {t("simulation.memory.cancelEdit")}
                        </button>
                        <button
                          type="button"
                          className="button--primary button--sm"
                          disabled={
                            candidateActionBusy ||
                            editCandidateContent.trim().length === 0
                          }
                          onClick={() =>
                            onConfirmCandidate(candidate.id, true)
                          }
                        >
                          {candidateActionBusy
                            ? t("common.saving")
                            : t("simulation.memory.confirmEdit")}
                        </button>
                      </div>
                    </div>
                  ) : (
                    <>
                      <div className="simulation-memory-card__title">
                        <span className="simulation-memory-card__kind">
                          {t(kindLabelKey(candidate.kind))}
                        </span>
                        {candidate.subject ? (
                          <span className="simulation-memory-card__subject">
                            {candidate.subject}
                          </span>
                        ) : null}
                      </div>
                      <p className="simulation-memory-card__content">
                        {candidate.draft_content}
                      </p>
                      <p className="simulation-memory-card__meta">
                        {candidate.source_version_index != null
                          ? t("simulation.memory.sourceVersion", {
                              n: String(candidate.source_version_index),
                            })
                          : t("simulation.memory.sourceUnknown")}
                        {" · "}
                        {candidate.on_active_timeline
                          ? t("simulation.memory.onTimeline")
                          : t("simulation.memory.offTimeline")}
                      </p>
                      {writable ? (
                        <div className="simulation-memory-card__actions">
                          <button
                            type="button"
                            className="button--primary button--sm"
                            disabled={
                              candidateActionBusy ||
                              memoriesBusy ||
                              createBusy
                            }
                            onClick={() =>
                              onConfirmCandidate(candidate.id, false)
                            }
                          >
                            {t("simulation.memory.confirm")}
                          </button>
                          <button
                            type="button"
                            className="button--secondary button--sm"
                            disabled={
                              candidateActionBusy ||
                              memoriesBusy ||
                              createBusy
                            }
                            onClick={() => onStartEditCandidate(candidate)}
                          >
                            {t("simulation.memory.edit")}
                          </button>
                          <button
                            type="button"
                            className="button--ghost button--sm"
                            disabled={
                              candidateActionBusy ||
                              memoriesBusy ||
                              createBusy
                            }
                            onClick={() => onDismissCandidate(candidate.id)}
                          >
                            {t("simulation.memory.dismiss")}
                          </button>
                        </div>
                      ) : null}
                    </>
                  )}
                </li>
              );
            })}
          </ul>
        </section>
      ) : null}

      <section className="simulation-memory__group">
        <header className="simulation-memory__group-head">
          <h4>{t("simulation.memory.confirmedTitle")}</h4>
          {memories.length > 0 ? (
            <span className="simulation-memory__count">
              {String(memories.length)}
            </span>
          ) : null}
        </header>
        {memories.length === 0 && !memoriesBusy ? (
          <p className="simulation-memory__empty">
            {t("simulation.memory.empty")}
          </p>
        ) : (
          <ul className="simulation-memory__list">
            {memories.map((memory) => {
              const editing = editingMemoryId === memory.id;
              return (
                <li key={memory.id} className="simulation-memory-card">
                  {editing ? (
                    <div className="simulation-memory-card__form">
                      <label className="field field--compact">
                        <span>{t("simulation.memory.kind")}</span>
                        <select
                          value={editMemoryKind}
                          disabled={editMemoryBusy}
                          onChange={(event) => {
                            const next = event.target.value;
                            if (isSceneMemoryKind(next)) {
                              onEditMemoryKind(next);
                            }
                          }}
                        >
                          {SCENE_MEMORY_KINDS.map((kind) => (
                            <option key={kind} value={kind}>
                              {t(kindLabelKey(kind))}
                            </option>
                          ))}
                        </select>
                      </label>
                      <label className="field field--compact">
                        <span>{t("simulation.memory.content")}</span>
                        <textarea
                          rows={3}
                          value={editMemoryContent}
                          disabled={editMemoryBusy}
                          onChange={(event) =>
                            onEditMemoryContent(event.target.value)
                          }
                        />
                      </label>
                      <label className="field field--compact">
                        <span>{t("simulation.memory.subjectOptional")}</span>
                        <input
                          type="text"
                          value={editMemorySubject}
                          disabled={editMemoryBusy}
                          onChange={(event) =>
                            onEditMemorySubject(event.target.value)
                          }
                        />
                      </label>
                      <div className="simulation-memory-card__actions">
                        <button
                          type="button"
                          className="button--secondary button--sm"
                          disabled={editMemoryBusy}
                          onClick={onCancelEditMemory}
                        >
                          {t("simulation.memory.cancelEdit")}
                        </button>
                        <button
                          type="button"
                          className="button--primary button--sm"
                          disabled={
                            editMemoryBusy ||
                            editMemoryContent.trim().length === 0
                          }
                          onClick={onSaveEditMemory}
                        >
                          {editMemoryBusy
                            ? t("common.saving")
                            : t("simulation.memory.save")}
                        </button>
                      </div>
                    </div>
                  ) : (
                    <>
                      <div className="simulation-memory-card__title">
                        <span className="simulation-memory-card__kind">
                          {t(kindLabelKey(memory.kind))}
                        </span>
                        {memory.subject ? (
                          <span className="simulation-memory-card__subject">
                            {memory.subject}
                          </span>
                        ) : null}
                        <span className="simulation-memory-card__origin">
                          {t(originLabelKey(memory.origin))}
                        </span>
                      </div>
                      <p className="simulation-memory-card__content">
                        {memory.content}
                      </p>
                      <p className="simulation-memory-card__meta">
                        {memory.source_version_index != null
                          ? t("simulation.memory.sourceVersion", {
                              n: String(memory.source_version_index),
                            })
                          : t("simulation.memory.sourceUnknown")}
                        {" · "}
                        {memory.on_active_timeline
                          ? t("simulation.memory.onTimeline")
                          : t("simulation.memory.offTimeline")}
                      </p>
                      {writable ? (
                        <div className="simulation-memory-card__actions">
                          <button
                            type="button"
                            className="button--secondary button--sm"
                            disabled={
                              createBusy || editMemoryBusy || memoriesBusy
                            }
                            onClick={() => onStartEditMemory(memory)}
                          >
                            {t("simulation.memory.edit")}
                          </button>
                          <button
                            type="button"
                            className="button--ghost button--sm"
                            disabled={
                              createBusy || editMemoryBusy || memoriesBusy
                            }
                            onClick={() => onDeleteMemory(memory.id)}
                          >
                            {t("simulation.memory.delete")}
                          </button>
                        </div>
                      ) : null}
                    </>
                  )}
                </li>
              );
            })}
          </ul>
        )}
      </section>

      {writable ? (
        <section className="simulation-memory__create">
          <button
            type="button"
            className="button--ghost button--sm simulation-memory__create-toggle"
            aria-expanded={createOpen}
            onClick={() => setCreateOpen((value) => !value)}
          >
            {createOpen
              ? t("simulation.memory.hideCreate")
              : t("simulation.memory.showCreate")}
          </button>
          {createOpen ? (
            <div className="simulation-memory-card__form">
              {!canCreate ? (
                <p className="simulation-memory__hint">
                  {t("simulation.memory.createHint")}
                </p>
              ) : null}
              <label className="field field--compact">
                <span>{t("simulation.memory.kind")}</span>
                <select
                  value={createKind}
                  disabled={createBusy || !canCreate}
                  onChange={(event) => {
                    const next = event.target.value;
                    if (isSceneMemoryKind(next)) {
                      onCreateKind(next);
                    }
                  }}
                >
                  {SCENE_MEMORY_KINDS.map((kind) => (
                    <option key={kind} value={kind}>
                      {t(kindLabelKey(kind))}
                    </option>
                  ))}
                </select>
              </label>
              <label className="field field--compact">
                <span>{t("simulation.memory.content")}</span>
                <textarea
                  rows={3}
                  value={createContent}
                  disabled={createBusy || !canCreate}
                  onChange={(event) => onCreateContent(event.target.value)}
                />
              </label>
              <label className="field field--compact">
                <span>{t("simulation.memory.subjectOptional")}</span>
                <input
                  type="text"
                  value={createSubject}
                  disabled={createBusy || !canCreate}
                  onChange={(event) => onCreateSubject(event.target.value)}
                />
              </label>
              <div className="simulation-memory-card__actions">
                <button
                  type="button"
                  className="button--primary button--sm"
                  disabled={
                    createBusy ||
                    !canCreate ||
                    createContent.trim().length === 0
                  }
                  onClick={onCreate}
                >
                  {createBusy
                    ? t("common.saving")
                    : t("simulation.memory.create")}
                </button>
              </div>
            </div>
          ) : null}
        </section>
      ) : null}
    </div>
  );
}
