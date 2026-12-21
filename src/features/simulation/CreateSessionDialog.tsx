import { useId, useState } from "react";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { useT } from "../../i18n";

type CreateSessionDialogProps = {
  busy: boolean;
  error: string | null;
  onCancel: () => void;
  onSubmit: (input: {
    title: string;
    mode: "roleplay";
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
              mode: "roleplay",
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
          <div className="field">
            <span>{t("simulation.create.mode")}</span>
            <p className="settings-note" style={{ margin: 0 }}>
              {t("simulation.mode.roleplay")}
            </p>
            <span className="settings-note">
              {t("simulation.mode.hint.roleplay")}
            </span>
            <span className="settings-note">
              {t("simulation.create.modesComingSoon")}
            </span>
          </div>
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
