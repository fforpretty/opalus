import { useId, useState } from "react";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { useT } from "../../i18n";
import type { SceneConfig, SimulationMode } from "../../types/simulation";
import {
  emptySceneConfig,
  SUPPORTED_SIMULATION_MODES,
} from "./castConstraints";
import { CharacterPickerDialog } from "./CharacterPickerDialog";

type PendingCast = {
  entryId: string;
  name: string;
  projectName: string;
};

type CreateSessionDialogProps = {
  projectId: string;
  busy: boolean;
  error: string | null;
  onCancel: () => void;
  onSubmit: (input: {
    title: string;
    mode: "roleplay" | "scene";
    sceneBrief: string;
    sessionInstructions: string;
    sceneConfig: SceneConfig;
    participantEntryIds: string[];
  }) => void;
};

export function CreateSessionDialog({
  projectId,
  busy,
  error,
  onCancel,
  onSubmit,
}: CreateSessionDialogProps) {
  const t = useT();
  const titleId = useId();
  const [title, setTitle] = useState("");
  const [mode, setMode] = useState<"roleplay" | "scene">("roleplay");
  const [sceneBrief, setSceneBrief] = useState("");
  const [sessionInstructions, setSessionInstructions] = useState("");
  const [sceneConfig, setSceneConfig] = useState<SceneConfig>(emptySceneConfig);
  const [cast, setCast] = useState<PendingCast[]>([]);
  const [pickerOpen, setPickerOpen] = useState(false);

  const excludeEntryIds = new Set(cast.map((item) => item.entryId));
  const canSubmit =
    title.trim().length > 0 && (mode !== "scene" || cast.length >= 1);

  function updateSceneField(key: keyof SceneConfig, value: string) {
    setSceneConfig((prev) => ({ ...prev, [key]: value }));
  }

  return (
    <>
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
            {t("simulation.create.title")}
          </h2>
          <form
            className="dialog__form"
            onSubmit={(event) => {
              event.preventDefault();
              if (busy || !canSubmit) {
                return;
              }
              onSubmit({
                title: title.trim(),
                mode,
                sceneBrief: sceneBrief.trim(),
                sessionInstructions: sessionInstructions.trim(),
                sceneConfig: {
                  location: sceneConfig.location.trim(),
                  time: sceneConfig.time.trim(),
                  atmosphere: sceneConfig.atmosphere.trim(),
                  background: sceneConfig.background.trim(),
                  objective: sceneConfig.objective.trim(),
                  conflict: sceneConfig.conflict.trim(),
                  constraints: sceneConfig.constraints.trim(),
                },
                participantEntryIds: cast.map((item) => item.entryId),
              });
            }}
          >
            <label className="field">
              <span>{t("simulation.create.name")}</span>
              <input
                value={title}
                disabled={busy}
                autoFocus
                onChange={(event) => setTitle(event.target.value)}
              />
            </label>
            <label className="field">
              <span>{t("simulation.create.mode")}</span>
              <select
                value={mode}
                disabled={busy}
                onChange={(event) => {
                  const next = event.target.value as SimulationMode;
                  if (next === "roleplay" || next === "scene") {
                    setMode(next);
                  }
                }}
              >
                {SUPPORTED_SIMULATION_MODES.map((value) => (
                  <option key={value} value={value}>
                    {t(`simulation.mode.${value}`)}
                  </option>
                ))}
              </select>
              <span className="settings-note">
                {mode === "scene"
                  ? t("simulation.mode.hint.scene")
                  : t("simulation.mode.hint.roleplay")}
              </span>
              <span className="settings-note">
                {t("simulation.create.interactiveComingSoon")}
              </span>
            </label>

            {mode === "roleplay" ? (
              <label className="field">
                <span>{t("simulation.create.sceneBrief")}</span>
                <textarea
                  rows={3}
                  value={sceneBrief}
                  disabled={busy}
                  placeholder={t("simulation.create.sceneBriefPlaceholder")}
                  onChange={(event) => setSceneBrief(event.target.value)}
                />
              </label>
            ) : (
              <div className="simulation-scene-fields">
                <p className="settings-note">
                  {t("simulation.sceneConfig.createHint")}
                </p>
                {(
                  [
                    ["location", "simulation.sceneConfig.location"],
                    ["time", "simulation.sceneConfig.time"],
                    ["atmosphere", "simulation.sceneConfig.atmosphere"],
                    ["background", "simulation.sceneConfig.background"],
                    ["objective", "simulation.sceneConfig.objective"],
                    ["conflict", "simulation.sceneConfig.conflict"],
                    ["constraints", "simulation.sceneConfig.constraints"],
                  ] as const
                ).map(([key, labelKey]) => (
                  <label key={key} className="field">
                    <span>{t(labelKey)}</span>
                    <textarea
                      rows={key === "location" || key === "time" ? 1 : 2}
                      value={sceneConfig[key]}
                      disabled={busy}
                      placeholder={t(`${labelKey}Placeholder`)}
                      onChange={(event) =>
                        updateSceneField(key, event.target.value)
                      }
                    />
                  </label>
                ))}
              </div>
            )}

            <label className="field">
              <span>{t("simulation.sessionInstructions.title")}</span>
              <textarea
                rows={3}
                value={sessionInstructions}
                disabled={busy}
                placeholder={t("simulation.sessionInstructions.placeholder")}
                onChange={(event) => setSessionInstructions(event.target.value)}
              />
              <span className="settings-note">
                {t("simulation.sessionInstructions.hint")}
              </span>
            </label>

            {mode === "scene" ? (
              <div className="field">
                <span>{t("simulation.cast.title")}</span>
                <p className="settings-note" style={{ margin: 0 }}>
                  {t("simulation.sceneConfig.castRequired")}
                </p>
                {cast.length === 0 ? (
                  <p className="settings-note">{t("simulation.cast.empty")}</p>
                ) : (
                  <ul className="simulation-cast-list">
                    {cast.map((item) => (
                      <li key={item.entryId} className="simulation-cast-item">
                        <div>
                          <strong>{item.name}</strong>
                          <span className="settings-note">
                            {t("simulation.cast.fromProject").replace(
                              "{project}",
                              item.projectName,
                            )}
                          </span>
                        </div>
                        <button
                          type="button"
                          className="button--ghost"
                          disabled={busy}
                          onClick={() =>
                            setCast((prev) =>
                              prev.filter(
                                (row) => row.entryId !== item.entryId,
                              ),
                            )
                          }
                        >
                          {t("simulation.cast.remove")}
                        </button>
                      </li>
                    ))}
                  </ul>
                )}
                <button
                  type="button"
                  className="button--ghost"
                  disabled={busy}
                  onClick={() => setPickerOpen(true)}
                >
                  {t("simulation.cast.add")}
                </button>
              </div>
            ) : null}

            {error ? <p className="status status--error">{error}</p> : null}
            <div className="dialog__actions">
              <button type="button" disabled={busy} onClick={onCancel}>
                {t("common.cancel")}
              </button>
              <button
                type="submit"
                className="button--primary"
                disabled={busy || !canSubmit}
              >
                {busy ? t("common.saving") : t("simulation.create.submit")}
              </button>
            </div>
          </form>
        </div>
      </DialogBackdrop>

      {pickerOpen ? (
        <CharacterPickerDialog
          projectId={projectId}
          busy={busy}
          excludeEntryIds={excludeEntryIds}
          onCancel={() => setPickerOpen(false)}
          onSelect={(candidate) => {
            setCast((prev) => {
              if (prev.some((row) => row.entryId === candidate.entry_id)) {
                return prev;
              }
              return [
                ...prev,
                {
                  entryId: candidate.entry_id,
                  name: candidate.name,
                  projectName: candidate.project_name,
                },
              ];
            });
            setPickerOpen(false);
          }}
        />
      ) : null}
    </>
  );
}
