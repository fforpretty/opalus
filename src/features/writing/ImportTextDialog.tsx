import { useEffect, useId, useRef, useState, type FormEvent } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { useT } from "../../i18n";
import {
  importApply,
  importDiscard,
  importParsePath,
  importParseText,
  importPreviewPlan,
  type ImportPreviewPlan,
  type ImportSplitMode,
  type StagedImportView,
} from "../../services/importText";
import type { Volume } from "../../types/volume";

type ImportTextDialogProps = {
  projectId: string;
  volumes: Volume[];
  defaultVolumeId?: string | null;
  onClose: () => void;
  onImported: (chapterIds: string[]) => void;
};

type Tab = "file" | "paste";

type BatchItem = {
  view: StagedImportView;
  plan: ImportPreviewPlan;
};

export function ImportTextDialog({
  projectId,
  volumes,
  defaultVolumeId = null,
  onClose,
  onImported,
}: ImportTextDialogProps) {
  const t = useT();
  const titleId = useId();
  const volumeFieldId = useId();
  const [tab, setTab] = useState<Tab>("file");
  // Empty string = independent body chapters (no volume).
  const [volumeId, setVolumeId] = useState(
    defaultVolumeId ?? volumes[0]?.id ?? "",
  );
  const [splitMode, setSplitMode] = useState<ImportSplitMode>("single");
  const [pasteText, setPasteText] = useState("");
  const [pasteAsMd, setPasteAsMd] = useState(false);
  const [batch, setBatch] = useState<BatchItem[]>([]);
  const batchIdsRef = useRef<string[]>([]);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const chapterCount = batch.reduce(
    (sum, item) => sum + item.plan.chapters.length,
    0,
  );
  const showingFileBatch =
    batch.length > 0 && batch[0]?.view.source_kind === "file";

  useEffect(() => {
    return () => {
      for (const id of batchIdsRef.current) {
        void importDiscard(id).catch(() => undefined);
      }
    };
  }, []);

  function syncBatchIds(items: BatchItem[]) {
    batchIdsRef.current = items.map((item) => item.view.id);
  }

  async function discardPreviousBatch() {
    for (const id of batchIdsRef.current) {
      void importDiscard(id).catch(() => undefined);
    }
    batchIdsRef.current = [];
  }

  async function buildBatchItem(
    view: StagedImportView,
    mode: ImportSplitMode,
  ): Promise<BatchItem> {
    const plan = await importPreviewPlan(view.id, mode);
    return { view, plan };
  }

  async function replaceBatch(views: StagedImportView[], mode: ImportSplitMode) {
    await discardPreviousBatch();
    const items: BatchItem[] = [];
    for (const view of views) {
      items.push(await buildBatchItem(view, mode));
    }
    syncBatchIds(items);
    setBatch(items);
  }

  async function handlePickFile() {
    setError(null);
    const selected = await open({
      multiple: true,
      filters: [
        {
          name: t("writing.import.fileFilter"),
          extensions: ["txt", "md", "markdown", "docx", "pdf"],
        },
      ],
    });
    if (selected === null) {
      return;
    }
    const paths = (Array.isArray(selected) ? selected : [selected]).filter(
      (path): path is string => typeof path === "string" && path.length > 0,
    );
    if (paths.length === 0) {
      return;
    }

    setBusy(true);
    try {
      const views: StagedImportView[] = [];
      let failed = 0;
      for (const path of paths) {
        try {
          views.push(await importParsePath(path));
        } catch {
          failed += 1;
        }
      }
      if (views.length === 0) {
        setError(t("writing.import.parseFailed"));
        return;
      }
      await replaceBatch(views, splitMode);
      if (failed > 0) {
        setError(
          t("writing.import.partialParseFailed", {
            ok: String(views.length),
            failed: String(failed),
          }),
        );
      }
    } catch {
      setError(t("writing.import.parseFailed"));
    } finally {
      setBusy(false);
    }
  }

  async function handleStagePaste() {
    setError(null);
    if (!pasteText.trim()) {
      setError(t("writing.import.pasteRequired"));
      return;
    }
    setBusy(true);
    try {
      const view = await importParseText({
        text: pasteText,
        sourceLabel: t("writing.import.pastedLabel"),
        formatHint: pasteAsMd ? "md" : "txt",
      });
      await replaceBatch([view], splitMode);
    } catch {
      setError(t("writing.import.parseFailed"));
    } finally {
      setBusy(false);
    }
  }

  async function handleModeChange(mode: ImportSplitMode) {
    setSplitMode(mode);
    if (batch.length === 0) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const next: BatchItem[] = [];
      for (const item of batch) {
        next.push(await buildBatchItem(item.view, mode));
      }
      syncBatchIds(next);
      setBatch(next);
    } catch {
      setError(t("writing.import.parseFailed"));
    } finally {
      setBusy(false);
    }
  }

  async function handleApply(event: FormEvent) {
    event.preventDefault();
    if (batch.length === 0 || chapterCount === 0) {
      setError(t("writing.import.needPreview"));
      return;
    }
    setBusy(true);
    setError(null);
    const importedIds: string[] = [];
    try {
      for (const item of batch) {
        const result = await importApply({
          stagedImportId: item.view.id,
          projectId,
          volumeId: volumeId || null,
          mode: splitMode,
        });
        importedIds.push(...result.chapter_ids);
        batchIdsRef.current = batchIdsRef.current.filter(
          (id) => id !== item.view.id,
        );
      }
      setBatch([]);
      onImported(importedIds);
    } catch {
      for (const id of batchIdsRef.current) {
        void importDiscard(id).catch(() => undefined);
      }
      batchIdsRef.current = [];
      setBatch([]);
      if (importedIds.length > 0) {
        onImported(importedIds);
      } else {
        setError(t("writing.import.applyFailed"));
      }
    } finally {
      setBusy(false);
    }
  }

  function handleClose() {
    if (busy) {
      return;
    }
    for (const id of batchIdsRef.current) {
      void importDiscard(id).catch(() => undefined);
    }
    batchIdsRef.current = [];
    onClose();
  }

  function switchTab(next: Tab) {
    if (busy || next === tab) {
      return;
    }
    setTab(next);
    setError(null);
  }

  return (
    <DialogBackdrop onClose={handleClose} escapeDismissible={!busy}>
      <div
        className="dialog dialog--wide import-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
      >
        <header className="import-dialog__header">
          <h2 id={titleId} className="dialog__title">
            {t("writing.import.title")}
          </h2>
          <p className="import-dialog__lead">{t("writing.import.description")}</p>
        </header>

        <form className="dialog__form import-dialog__form" onSubmit={(e) => void handleApply(e)}>
          <section className="import-dialog__section" aria-label={t("writing.import.sectionSource")}>
            <div className="import-dialog__section-head">
              <span className="import-dialog__step">1</span>
              <h3 className="import-dialog__section-title">
                {t("writing.import.sectionSource")}
              </h3>
            </div>

            <div className="import-source">
              <div className="import-tabs" role="tablist">
                <button
                  type="button"
                  role="tab"
                  aria-selected={tab === "file"}
                  className={
                    tab === "file"
                      ? "import-tabs__btn import-tabs__btn--active"
                      : "import-tabs__btn"
                  }
                  disabled={busy}
                  onClick={() => switchTab("file")}
                >
                  {t("writing.import.tabFile")}
                </button>
                <button
                  type="button"
                  role="tab"
                  aria-selected={tab === "paste"}
                  className={
                    tab === "paste"
                      ? "import-tabs__btn import-tabs__btn--active"
                      : "import-tabs__btn"
                  }
                  disabled={busy}
                  onClick={() => switchTab("paste")}
                >
                  {t("writing.import.tabPaste")}
                </button>
              </div>

              <div className="import-source__body">
                {tab === "file" ? (
                  <div className="import-file">
                    <button
                      type="button"
                      className="import-file__pick"
                      disabled={busy}
                      onClick={() => void handlePickFile()}
                    >
                      <span className="import-file__pick-title">
                        {t("writing.import.chooseFile")}
                      </span>
                      <span className="import-file__pick-hint">
                        {t("writing.import.formatsHint")}
                      </span>
                    </button>
                    {showingFileBatch ? (
                      <div className="import-file-list">
                        <p className="import-dialog__meta">
                          {t("writing.import.filesSelected", {
                            count: String(batch.length),
                          })}
                        </p>
                        <ul className="import-preview__list">
                          {batch.map((item) => (
                            <li key={item.view.id}>
                              <strong>{item.view.source_label}</strong>
                              <span>
                                {item.view.char_count}{" "}
                                {t("writing.import.chars")}
                              </span>
                            </li>
                          ))}
                        </ul>
                      </div>
                    ) : null}
                  </div>
                ) : (
                  <div className="import-paste">
                    <label className="settings-field import-paste__field">
                      <span>{t("writing.import.pasteLabel")}</span>
                      <textarea
                        rows={7}
                        value={pasteText}
                        disabled={busy}
                        onChange={(event) => setPasteText(event.target.value)}
                        placeholder={t("writing.import.pastePlaceholder")}
                      />
                    </label>
                    <div className="import-paste__toolbar">
                      <label className="settings-check">
                        <input
                          type="checkbox"
                          checked={pasteAsMd}
                          disabled={busy}
                          onChange={(event) =>
                            setPasteAsMd(event.target.checked)
                          }
                        />
                        <span>{t("writing.import.pasteAsMarkdown")}</span>
                      </label>
                      <button
                        type="button"
                        className="button--quiet button--sm"
                        disabled={busy}
                        onClick={() => void handleStagePaste()}
                      >
                        {t("writing.import.stagePaste")}
                      </button>
                    </div>
                  </div>
                )}
              </div>
            </div>
          </section>

          <section className="import-dialog__section" aria-label={t("writing.import.sectionOptions")}>
            <div className="import-dialog__section-head">
              <span className="import-dialog__step">2</span>
              <h3 className="import-dialog__section-title">
                {t("writing.import.sectionOptions")}
              </h3>
            </div>

            <div className="import-options">
              <label className="settings-field" htmlFor={volumeFieldId}>
                <span>{t("writing.import.targetVolume")}</span>
                <select
                  id={volumeFieldId}
                  value={volumeId}
                  disabled={busy}
                  onChange={(event) => setVolumeId(event.target.value)}
                >
                  <option value="">
                    {t("writing.import.independentChapters")}
                  </option>
                  {volumes.map((volume) => (
                    <option key={volume.id} value={volume.id}>
                      {volume.title}
                    </option>
                  ))}
                </select>
              </label>

              <label className="settings-check import-options__split">
                <input
                  type="checkbox"
                  checked={splitMode === "split_md_headings"}
                  disabled={busy || batch.length === 0}
                  onChange={(event) =>
                    void handleModeChange(
                      event.target.checked ? "split_md_headings" : "single",
                    )
                  }
                />
                <span>{t("writing.import.splitHeadings")}</span>
              </label>
            </div>
          </section>

          {batch.length > 0 ? (
            <section
              className="import-dialog__section"
              aria-label={t("writing.import.sectionPreview")}
            >
              <div className="import-dialog__section-head">
                <span className="import-dialog__step">3</span>
                <h3 className="import-dialog__section-title">
                  {t("writing.import.sectionPreview")}
                </h3>
              </div>
              <div className="import-preview">
                <p className="import-dialog__meta">
                  {t("writing.import.previewCount", {
                    count: String(chapterCount),
                  })}
                </p>
                <ul className="import-preview__list">
                  {batch.flatMap((item) =>
                    item.plan.chapters.map((chapter, index) => (
                      <li key={`${item.view.id}-${chapter.title}-${index}`}>
                        <strong>{chapter.title}</strong>
                        <span>
                          {chapter.content_chars} {t("writing.import.chars")}
                          {batch.length > 1
                            ? ` · ${item.view.source_label}`
                            : ""}
                        </span>
                      </li>
                    )),
                  )}
                </ul>
              </div>
            </section>
          ) : null}

          {error ? <p className="status status--error">{error}</p> : null}

          <div className="dialog__actions">
            <button type="button" onClick={handleClose} disabled={busy}>
              {t("common.cancel")}
            </button>
            <button
              type="submit"
              className="button--primary"
              disabled={busy || chapterCount === 0}
            >
              {busy
                ? t("writing.import.applying")
                : t("writing.import.apply")}
            </button>
          </div>
        </form>
      </div>
    </DialogBackdrop>
  );
}
