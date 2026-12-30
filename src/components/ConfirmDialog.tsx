import { useId } from "react";
import { DialogBackdrop } from "./DialogBackdrop";
import { useT } from "../i18n";

export type ConfirmDialogProps = {
  title: string;
  message: string;
  confirmLabel: string;
  busy?: boolean;
  /** Styles the confirm action as a destructive control. */
  danger?: boolean;
  /** Acknowledge-only: hide Cancel and treat confirm as dismiss. */
  hideCancel?: boolean;
  /** Shown under the message when the confirm action failed. */
  error?: string | null;
  onCancel: () => void;
  onConfirm: () => void;
};

/**
 * Shared yes/no confirm modal (DialogBackdrop + dialog chrome).
 * Prefer this over `window.confirm` so confirm UI matches the app.
 */
export function ConfirmDialog({
  title,
  message,
  confirmLabel,
  busy = false,
  danger = false,
  hideCancel = false,
  error = null,
  onCancel,
  onConfirm,
}: ConfirmDialogProps) {
  const t = useT();
  const titleId = useId();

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
          {title}
        </h2>
        <p className="settings-note">{message}</p>
        {error ? <p className="status status--error">{error}</p> : null}
        <div className="dialog__actions">
          {hideCancel ? null : (
            <button type="button" disabled={busy} onClick={onCancel}>
              {t("common.cancel")}
            </button>
          )}
          <button
            type="button"
            className={danger ? "button--danger" : undefined}
            disabled={busy}
            onClick={onConfirm}
          >
            {confirmLabel}
          </button>
        </div>
      </div>
    </DialogBackdrop>
  );
}
