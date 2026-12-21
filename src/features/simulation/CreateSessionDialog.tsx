import { useId, useState } from "react";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { useT } from "../../i18n";
import type { SimulationMode } from "../../types/simulation";
import { SUPPORTED_SIMULATION_MODES } from "./castConstraints";

type CreateSessionDialogProps = {
  busy: boolean;
  error: string | null;
  onCancel: () => void;
  onSubmit: (input: {
    title: string;
    mode: SimulationMode;
    sceneBrief: string;
    sessionInstructions: string;
  }) => void;
};

export function CreateSessionDialog({
  busy,
  error,
  onCancel,
  onSubmit,
}: CreateSessionDialogProps) {
  const t = useT();
  const titleId = useId();
  const [title, setTitle] = useState("");
  const [mode, setMode] = useState<SimulationMode>("character_rp");
  const [sceneBrief, setSceneBrief] = useState("");
  const [sessionInstructions, setSessionInstructions] = useState("");

  return (
    <DialogBackdrop
      onClose={busy ? () => undefined : onCancel}
      escapeDismissible={!busy}
      closeOnBackdropClick={!busy}
    >
      <div
        className="dialog"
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
            if (busy || title.trim().length === 0) {
              return;
            }
            onSubmit({
              title: title.trim(),
              mode,
              sceneBrief: sceneBrief.trim(),
              sessionInstructions: sessionInstructions.trim(),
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
              onChange={(event) =>
                setMode(event.target.value as SimulationMode)
              }
            >
              {SUPPORTED_SIMULATION_MODES.map((value) => (
                <option key={value} value={value}>
                  {t(`simulation.mode.${value}`)}
                </option>
              ))}
            </select>
            <span className="settings-note">
              {mode === "character_rp"
                ? t("simulation.mode.hint.character_rp")
                : t("simulation.mode.hint.multi_rp")}
            </span>
            <span className="settings-note">
              {t("simulation.create.modesComingSoon")}
            </span>
          </label>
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
          {error ? <p className="status status--error">{error}</p> : null}
          <div className="dialog__actions">
            <button type="button" disabled={busy} onClick={onCancel}>
              {t("common.cancel")}
            </button>
            <button
              type="submit"
              className="button--primary"
              disabled={busy || title.trim().length === 0}
            >
              {busy ? t("common.saving") : t("simulation.create.submit")}
            </button>
          </div>
        </form>
      </div>
    </DialogBackdrop>
  );
}
