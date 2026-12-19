import { useId, useState, type FormEvent } from "react";
import { DialogBackdrop } from "./DialogBackdrop";
import { useT } from "../i18n";

export type BackupPasswordDialogMode = "export" | "import";

export type BackupPasswordDialogProps = {
  mode: BackupPasswordDialogMode;
  busy?: boolean;
  /** Server/verify error shown inside the dialog (keeps the form open). */
  errorMessage?: string | null;
  onCancel: () => void;
  onSubmit: (password: string) => void;
};

const MIN_PASSWORD_LEN = 8;

/**
 * Password entry for encrypted backup export/import.
 * Does not persist the password; clears local state on unmount via remount key.
 */
export function BackupPasswordDialog({
  mode,
  busy = false,
  errorMessage = null,
  onCancel,
  onSubmit,
}: BackupPasswordDialogProps) {
  const t = useT();
  const titleId = useId();
  const passwordId = useId();
  const confirmId = useId();
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [localError, setLocalError] = useState<string | null>(null);

  function handleSubmit(event: FormEvent) {
    event.preventDefault();
    if (busy) {
      return;
    }
    const trimmed = password;
    if (trimmed.length < MIN_PASSWORD_LEN) {
      setLocalError(t("settings.data.encrypted.passwordTooShort"));
      return;
    }
    if (mode === "export" && trimmed !== confirm) {
      setLocalError(t("settings.data.encrypted.passwordMismatch"));
      return;
    }
    setLocalError(null);
    onSubmit(trimmed);
  }

  const displayError = localError ?? errorMessage;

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
          {mode === "export"
            ? t("settings.data.encrypted.exportPasswordTitle")
            : t("settings.data.encrypted.importPasswordTitle")}
        </h2>
        <p className="settings-note">
          {mode === "export"
            ? t("settings.data.encrypted.exportPasswordNote")
            : t("settings.data.encrypted.importPasswordNote")}
        </p>
        <p className="settings-note">
          {t("settings.data.encrypted.passwordLossWarning")}
        </p>
        <form className="dialog__form" onSubmit={handleSubmit}>
          <label className="settings-field" htmlFor={passwordId}>
            <span>{t("settings.data.encrypted.password")}</span>
            <input
              id={passwordId}
              type="password"
              autoComplete="new-password"
              value={password}
              disabled={busy}
              onChange={(e) => setPassword(e.target.value)}
            />
          </label>
          {mode === "export" ? (
            <label className="settings-field" htmlFor={confirmId}>
              <span>{t("settings.data.encrypted.passwordConfirm")}</span>
              <input
                id={confirmId}
                type="password"
                autoComplete="new-password"
                value={confirm}
                disabled={busy}
                onChange={(e) => setConfirm(e.target.value)}
              />
            </label>
          ) : null}
          {displayError ? (
            <p className="status status--error">{displayError}</p>
          ) : null}
          <div className="dialog__actions">
            <button type="button" disabled={busy} onClick={onCancel}>
              {t("common.cancel")}
            </button>
            <button type="submit" disabled={busy}>
              {busy
                ? mode === "export"
                  ? t("settings.data.encrypted.exporting")
                  : t("settings.data.encrypted.verifying")
                : mode === "export"
                  ? t("settings.data.encrypted.exportConfirm")
                  : t("settings.data.encrypted.continue")}
            </button>
          </div>
        </form>
      </div>
    </DialogBackdrop>
  );
}
