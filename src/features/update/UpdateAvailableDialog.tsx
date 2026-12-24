import { useId } from "react";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { useT } from "../../i18n";
import type { AvailableAppUpdate, UpdateDownloadProgress } from "./checkForAppUpdate";

export type UpdateAvailableDialogProps = {
  update: AvailableAppUpdate;
  busy: boolean;
  progress: UpdateDownloadProgress | null;
  error: string | null;
  onLater: () => void;
  onUpdate: () => void;
};

export function UpdateAvailableDialog({
  update,
  busy,
  progress,
  error,
  onLater,
  onUpdate,
}: UpdateAvailableDialogProps) {
  const t = useT();
  const titleId = useId();
  const notes = update.body?.trim() || t("update.dialog.noNotes");
  const progressLabel =
    progress == null
      ? null
      : progress.contentLength != null && progress.contentLength > 0
        ? t("update.dialog.progressBytes")
            .replace("{downloaded}", String(progress.downloaded))
            .replace("{total}", String(progress.contentLength))
        : t("update.dialog.progressIndefinite").replace(
            "{downloaded}",
            String(progress.downloaded),
          );

  return (
    <DialogBackdrop
      onClose={busy ? () => undefined : onLater}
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
          {t("update.dialog.title")}
        </h2>
        <p className="settings-note">
          {t("update.dialog.message").replace("{version}", update.version)}
        </p>
        <pre className="update-dialog__notes">{notes}</pre>
        {progressLabel ? (
          <p className="settings-note" aria-live="polite">
            {progressLabel}
          </p>
        ) : null}
        {error ? <p className="status status--error">{error}</p> : null}
        <div className="dialog__actions">
          <button type="button" disabled={busy} onClick={onLater}>
            {t("update.dialog.later")}
          </button>
          <button type="button" disabled={busy} onClick={onUpdate}>
            {busy ? t("update.dialog.installing") : t("update.dialog.updateNow")}
          </button>
        </div>
      </div>
    </DialogBackdrop>
  );
}
