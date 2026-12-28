import { useEffect, useId, useRef, useState, type FormEvent } from "react";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { useT } from "../../i18n";

export type LinkUrlDialogProps = {
  initialHref?: string;
  onCancel: () => void;
  onSubmit: (href: string) => void;
};

/**
 * In-app link URL prompt for the chapter toolbar (replaces window.prompt).
 */
export function LinkUrlDialog({
  initialHref = "https://",
  onCancel,
  onSubmit,
}: LinkUrlDialogProps) {
  const t = useT();
  const titleId = useId();
  const inputId = useId();
  const inputRef = useRef<HTMLInputElement>(null);
  const [href, setHref] = useState(initialHref);

  useEffect(() => {
    const el = inputRef.current;
    if (!el) {
      return;
    }
    el.focus();
    el.select();
  }, []);

  function handleSubmit(event: FormEvent) {
    event.preventDefault();
    const trimmed = href.trim();
    if (!trimmed) {
      return;
    }
    onSubmit(trimmed);
  }

  return (
    <DialogBackdrop onClose={onCancel}>
      <div
        className="dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
      >
        <h2 id={titleId} className="dialog__title">
          {t("writing.toolbar.link")}
        </h2>
        <form className="dialog__form" onSubmit={handleSubmit}>
          <label className="settings-field" htmlFor={inputId}>
            <span>{t("writing.toolbar.linkPrompt")}</span>
            <input
              ref={inputRef}
              id={inputId}
              type="url"
              inputMode="url"
              autoComplete="url"
              spellCheck={false}
              value={href}
              onChange={(event) => setHref(event.target.value)}
              placeholder="https://"
            />
          </label>
          <div className="dialog__actions">
            <button type="button" onClick={onCancel}>
              {t("common.cancel")}
            </button>
            <button type="submit" disabled={!href.trim()}>
              {t("writing.toolbar.linkApply")}
            </button>
          </div>
        </form>
      </div>
    </DialogBackdrop>
  );
}
