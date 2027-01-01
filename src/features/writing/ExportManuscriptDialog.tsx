import { useId, useMemo, useState, type FormEvent } from "react";
import { save } from "@tauri-apps/plugin-dialog";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { useT } from "../../i18n";
import {
  exportBodyDocx,
  exportBodyPdf,
  exportChapterDocx,
  exportChapterPdf,
  exportProjectDocx,
  exportProjectPdf,
  exportVolumeDocx,
  exportVolumePdf,
  type ExportFormat,
} from "../../services/exportPdf";
import type { ChapterSummary } from "../../types/chapter";
import type { WritingFormat } from "../../types/project";
import type { Volume } from "../../types/volume";
import { matterChapterDisplayTitle } from "./writingLabels";

export type ExportScopeKind =
  | "project"
  | "body"
  | "front"
  | "back"
  | "volume"
  | "chapter";

export type ExportDialogInitial = {
  scope: ExportScopeKind;
  volumeId?: string | null;
  chapterId?: string | null;
};

type ExportManuscriptDialogProps = {
  projectId: string;
  writingFormat?: WritingFormat;
  volumes: Volume[];
  chapters: ChapterSummary[];
  initial: ExportDialogInitial;
  onClose: () => void;
};

export function ExportManuscriptDialog({
  projectId,
  writingFormat = "book",
  volumes,
  chapters,
  initial,
  onClose,
}: ExportManuscriptDialogProps) {
  const t = useT();
  const titleId = useId();
  const scopeFieldId = useId();
  const volumeFieldId = useId();
  const chapterFieldId = useId();
  const formatFieldId = useId();
  const isBook = writingFormat !== "web_serial";

  const frontVolume = useMemo(
    () => volumes.find((volume) => volume.matter === "front") ?? null,
    [volumes],
  );
  const backVolume = useMemo(
    () => volumes.find((volume) => volume.matter === "back") ?? null,
    [volumes],
  );
  const bodyVolumes = useMemo(
    () => volumes.filter((volume) => volume.matter === "body"),
    [volumes],
  );
  const bodyChapters = useMemo(
    () => chapters.filter((chapter) => chapter.matter === "body"),
    [chapters],
  );

  const [scope, setScope] = useState<ExportScopeKind>(() => {
    if (!isBook && (initial.scope === "front" || initial.scope === "back")) {
      return "body";
    }
    return initial.scope;
  });
  const [volumeId, setVolumeId] = useState(() => {
    if (initial.volumeId) {
      return initial.volumeId;
    }
    if (initial.scope === "front" && frontVolume) {
      return frontVolume.id;
    }
    if (initial.scope === "back" && backVolume) {
      return backVolume.id;
    }
    return bodyVolumes[0]?.id ?? "";
  });
  const [chapterId, setChapterId] = useState(
    () => initial.chapterId ?? bodyChapters[0]?.id ?? chapters[0]?.id ?? "",
  );
  const [format, setFormat] = useState<ExportFormat>("pdf");
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const canSubmit = useMemo(() => {
    if (scope === "volume") {
      return volumeId.length > 0;
    }
    if (scope === "front") {
      return Boolean(frontVolume);
    }
    if (scope === "back") {
      return Boolean(backVolume);
    }
    if (scope === "chapter") {
      return chapterId.length > 0;
    }
    return true;
  }, [scope, volumeId, chapterId, frontVolume, backVolume]);

  async function pickPath(defaultName: string): Promise<string | null> {
    const extension = format === "docx" ? "docx" : "pdf";
    return save({
      title: t("writing.export.dialogTitle"),
      filters: [
        {
          name:
            format === "docx"
              ? t("writing.export.fileFilterDocx")
              : t("writing.export.fileFilterPdf"),
          extensions: [extension],
        },
      ],
      defaultPath: `${defaultName}.${extension}`,
    });
  }

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    if (busy || !canSubmit) {
      return;
    }
    setError(null);
    setBusy(true);
    try {
      const fallbackName = t("writing.export.defaultName");
      if (scope === "project") {
        const path = await pickPath(fallbackName);
        if (path === null) {
          return;
        }
        if (format === "docx") {
          await exportProjectDocx(projectId, path);
        } else {
          await exportProjectPdf(projectId, path);
        }
        onClose();
        return;
      }
      if (scope === "body") {
        const path = await pickPath(t("writing.tree.section.body"));
        if (path === null) {
          return;
        }
        if (format === "docx") {
          await exportBodyDocx(projectId, path);
        } else {
          await exportBodyPdf(projectId, path);
        }
        onClose();
        return;
      }
      if (scope === "front" || scope === "back" || scope === "volume") {
        const targetVolumeId =
          scope === "front"
            ? frontVolume?.id
            : scope === "back"
              ? backVolume?.id
              : volumeId;
        if (!targetVolumeId) {
          setError(t("writing.export.failed"));
          return;
        }
        const volume = volumes.find((row) => row.id === targetVolumeId);
        const name =
          scope === "front"
            ? t("writing.tree.section.front")
            : scope === "back"
              ? t("writing.tree.section.back")
              : volume?.title?.trim() || fallbackName;
        const path = await pickPath(name);
        if (path === null) {
          return;
        }
        if (format === "docx") {
          await exportVolumeDocx(targetVolumeId, path);
        } else {
          await exportVolumePdf(targetVolumeId, path);
        }
        onClose();
        return;
      }

      const chapter = chapters.find((row) => row.id === chapterId);
      const path = await pickPath(chapter?.title?.trim() || fallbackName);
      if (path === null) {
        return;
      }
      if (format === "docx") {
        await exportChapterDocx(chapterId, path);
      } else {
        await exportChapterPdf(chapterId, path);
      }
      onClose();
    } catch {
      setError(t("writing.export.failed"));
    } finally {
      setBusy(false);
    }
  }

  function handleClose() {
    if (busy) {
      return;
    }
    onClose();
  }

  return (
    <DialogBackdrop onClose={handleClose} escapeDismissible={!busy}>
      <div
        className="dialog dialog--wide export-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
      >
        <header className="import-dialog__header">
          <h2 id={titleId} className="dialog__title">
            {t("writing.export.dialogTitle")}
          </h2>
          <p className="import-dialog__lead">
            {t("writing.export.description")}
          </p>
        </header>

        <form
          className="dialog__form import-dialog__form"
          onSubmit={(event) => void handleSubmit(event)}
        >
          <section
            className="import-dialog__section"
            aria-label={t("writing.export.sectionScope")}
          >
            <div className="import-dialog__section-head">
              <span className="import-dialog__step">1</span>
              <h3 className="import-dialog__section-title">
                {t("writing.export.sectionScope")}
              </h3>
            </div>

            <div className="import-options">
              <label className="settings-field" htmlFor={scopeFieldId}>
                <span>{t("writing.export.scopeLabel")}</span>
                <select
                  id={scopeFieldId}
                  value={scope}
                  disabled={busy}
                  onChange={(event) =>
                    setScope(event.target.value as ExportScopeKind)
                  }
                >
                  <option value="project">{t("writing.export.scope.project")}</option>
                  <option value="body">{t("writing.export.scope.body")}</option>
                  {isBook ? (
                    <option value="front">{t("writing.export.scope.front")}</option>
                  ) : null}
                  {isBook ? (
                    <option value="back">{t("writing.export.scope.back")}</option>
                  ) : null}
                  <option value="volume">{t("writing.export.scope.volume")}</option>
                  <option value="chapter">
                    {t("writing.export.scope.chapter")}
                  </option>
                </select>
              </label>

              {scope === "volume" ? (
                <label className="settings-field" htmlFor={volumeFieldId}>
                  <span>{t("writing.export.volumeLabel")}</span>
                  <select
                    id={volumeFieldId}
                    value={volumeId}
                    disabled={busy || bodyVolumes.length === 0}
                    onChange={(event) => setVolumeId(event.target.value)}
                  >
                    {bodyVolumes.length === 0 ? (
                      <option value="">
                        {t("writing.export.noVolumes")}
                      </option>
                    ) : (
                      bodyVolumes.map((volume) => (
                        <option key={volume.id} value={volume.id}>
                          {volume.title}
                        </option>
                      ))
                    )}
                  </select>
                </label>
              ) : null}

              {scope === "chapter" ? (
                <label className="settings-field" htmlFor={chapterFieldId}>
                  <span>{t("writing.export.chapterLabel")}</span>
                  <select
                    id={chapterFieldId}
                    value={chapterId}
                    disabled={busy || chapters.length === 0}
                    onChange={(event) => setChapterId(event.target.value)}
                  >
                    {chapters.length === 0 ? (
                      <option value="">
                        {t("writing.export.noChapters")}
                      </option>
                    ) : (
                      chapters.map((chapter) => (
                        <option key={chapter.id} value={chapter.id}>
                          {matterChapterDisplayTitle(
                            chapter.role,
                            chapter.title,
                          )}
                        </option>
                      ))
                    )}
                  </select>
                </label>
              ) : null}
            </div>
          </section>

          <section
            className="import-dialog__section"
            aria-label={t("writing.export.sectionFormat")}
          >
            <div className="import-dialog__section-head">
              <span className="import-dialog__step">2</span>
              <h3 className="import-dialog__section-title">
                {t("writing.export.sectionFormat")}
              </h3>
            </div>

            <fieldset
              className="export-format"
              id={formatFieldId}
              disabled={busy}
            >
              <legend className="visually-hidden">
                {t("writing.export.sectionFormat")}
              </legend>
              <label className="settings-check">
                <input
                  type="radio"
                  name="export-format"
                  value="pdf"
                  checked={format === "pdf"}
                  onChange={() => setFormat("pdf")}
                />
                <span>{t("writing.export.formatPdf")}</span>
              </label>
              <label className="settings-check">
                <input
                  type="radio"
                  name="export-format"
                  value="docx"
                  checked={format === "docx"}
                  onChange={() => setFormat("docx")}
                />
                <span>{t("writing.export.formatDocx")}</span>
              </label>
              <p className="settings-field__hint">
                {format === "docx"
                  ? t("writing.export.formatHintDocx")
                  : t("writing.export.formatHintPdf")}
              </p>
            </fieldset>
          </section>

          {error ? <p className="status status--error">{error}</p> : null}

          <div className="dialog__actions">
            <button type="button" onClick={handleClose} disabled={busy}>
              {t("common.cancel")}
            </button>
            <button
              type="submit"
              className="button--primary"
              disabled={busy || !canSubmit}
            >
              {busy ? t("writing.export.exporting") : t("writing.export.action")}
            </button>
          </div>
        </form>
      </div>
    </DialogBackdrop>
  );
}

