import { useId, useState } from "react";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { useT } from "../../i18n";
import type {
  SceneConfig,
  SimulationMode,
  SimulationStoryLength,
} from "../../types/simulation";
import {
  emptySceneConfig,
  SUPPORTED_SIMULATION_MODES,
} from "./castConstraints";

const STORY_LENGTHS: SimulationStoryLength[] = ["short", "medium", "long"];

const SCENE_PAIR_FIELDS = [
  ["location", "simulation.sceneConfig.location"],
  ["time", "simulation.sceneConfig.time"],
] as const;

const SCENE_DETAIL_FIELDS = [
  ["atmosphere", "simulation.sceneConfig.atmosphere"],
  ["background", "simulation.sceneConfig.background"],
  ["objective", "simulation.sceneConfig.objective"],
  ["conflict", "simulation.sceneConfig.conflict"],
  ["constraints", "simulation.sceneConfig.constraints"],
] as const;

function isSimulationStoryLength(
  value: string,
): value is SimulationStoryLength {
  return (STORY_LENGTHS as readonly string[]).includes(value);
}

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
    storyLength: SimulationStoryLength;
    participantEntryIds: string[];
  }) => void;
};

export function CreateSessionDialog({
  projectId: _projectId,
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
  const [storyLength, setStoryLength] =
    useState<SimulationStoryLength>("medium");

  const canSubmit = title.trim().length > 0;

  function updateSceneField(key: keyof SceneConfig, value: string) {
    setSceneConfig((prev) => ({ ...prev, [key]: value }));
  }

  return (
    <DialogBackdrop
      onClose={busy ? () => undefined : onCancel}
      escapeDismissible={!busy}
      closeOnBackdropClick={!busy}
    >
      <div
        className="dialog dialog--wide simulation-create-dialog"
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
              storyLength,
              participantEntryIds: [],
            });
          }}
        >
          <section className="simulation-create-section simulation-create-section--flush">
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
                title={
                  mode === "scene"
                    ? t("simulation.mode.hint.scene")
                    : t("simulation.mode.hint.roleplay")
                }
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
            </label>
          </section>

          {mode === "roleplay" ? (
            <section className="simulation-create-section">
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
            </section>
          ) : (
            <section className="simulation-create-section">
              <label className="field">
                <span>{t("simulation.storyLength")}</span>
                <select
                  value={storyLength}
                  disabled={busy}
                  aria-label={t("simulation.storyLength")}
                  title={[
                    t("simulation.storyLength.hint"),
                    t(`simulation.storyLength.${storyLength}.detail`),
                  ].join(" ")}
                  onChange={(event) => {
                    const next = event.target.value;
                    if (isSimulationStoryLength(next)) {
                      setStoryLength(next);
                    }
                  }}
                >
                  {STORY_LENGTHS.map((value) => (
                    <option
                      key={value}
                      value={value}
                      title={t(`simulation.storyLength.${value}.detail`)}
                    >
                      {t(`simulation.storyLength.${value}`)}
                    </option>
                  ))}
                </select>
              </label>

              <div className="simulation-create-grid">
                {SCENE_PAIR_FIELDS.map(([key, labelKey]) => (
                  <label key={key} className="field field--compact">
                    <span>{t(labelKey)}</span>
                    <input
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

              <div className="simulation-create-stack">
                {SCENE_DETAIL_FIELDS.map(([key, labelKey]) => (
                  <label key={key} className="field field--compact">
                    <span>{t(labelKey)}</span>
                    <textarea
                      rows={key === "atmosphere" ? 1 : 2}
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
            </section>
          )}

          <section className="simulation-create-section">
            <label className="field">
              <span>{t("simulation.sessionInstructions.title")}</span>
              <textarea
                rows={3}
                value={sessionInstructions}
                disabled={busy}
                placeholder={t("simulation.sessionInstructions.placeholder")}
                title={t("simulation.sessionInstructions.hint")}
                onChange={(event) => setSessionInstructions(event.target.value)}
              />
            </label>
          </section>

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
  );
}
