import { useId, useState } from "react";
import { DialogBackdrop } from "./DialogBackdrop";
import { useT } from "../i18n";

export type BackupOptionsDialogProps = {
  onCancel: () => void;
  onContinue: (encrypt: boolean) => void;
};

/**
 * Chooses plain SQLite vs password-encrypted .vlbackup before the save dialog.
 */
export function BackupOptionsDialog({
  onCancel,
  onContinue,
}: BackupOptionsDialogProps) {
  const t = useT();
  const titleId = useId();
  const encryptId = useId();
  const [encrypt, setEncrypt] = useState(false);

  return (
    <DialogBackdrop
      onClose={onCancel}
      escapeDismissible
      closeOnBackdropClick
    >
      <div
        className="dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
      >
        <h2 id={titleId} className="dialog__title">
          {t("settings.data.backupOptionsTitle")}
        </h2>
        <p className="settings-note">{t("settings.data.backupOptionsNote")}</p>
        <label className="settings-field settings-field--checkbox" htmlFor={encryptId}>
          <input
            id={encryptId}
            type="checkbox"
            checked={encrypt}
            onChange={(event) => setEncrypt(event.target.checked)}
          />
          <span>{t("settings.data.encryptOption")}</span>
        </label>
        {encrypt ? (
          <p className="settings-note">{t("settings.data.encryptOptionHint")}</p>
        ) : null}
        <div className="dialog__actions">
          <button type="button" onClick={onCancel}>
            {t("common.cancel")}
          </button>
          <button
            type="button"
            className="button--primary"
            onClick={() => onContinue(encrypt)}
          >
            {t("settings.data.backupOptionsContinue")}
          </button>
        </div>
      </div>
    </DialogBackdrop>
  );
}
