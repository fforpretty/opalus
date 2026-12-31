import {
  useCallback,
  useEffect,
  useId,
  useRef,
  useState,
  type FormEvent,
} from "react";
import { ConfirmDialog } from "../../components/ConfirmDialog";
import { Icon } from "../../components/Icon";
import { useT } from "../../i18n";
import { removeBriefAttachEverywhere } from "../agent/agentBriefAttach";
import { removeScratchAttachEverywhere } from "../agent/agentScratchAttach";
import {
  createScratchNote,
  deleteScratchNote,
  listScratchNotes,
  updateScratchNote,
} from "../../services/scratchNotes";
import {
  createStoryBrief,
  deleteStoryBrief,
  listStoryBriefs,
  updateStoryBrief,
} from "../../services/storyBriefs";
import type { ScratchNote, StoryBrief } from "../../types/scratch";
import {
  consumeScratchBriefFocus,
  subscribeScratchBriefFocus,
} from "./scratchBriefPanelStore";
import { summarizeBriefToNote } from "./summarizeBriefToNote";

type Tab = "notes" | "briefs";

const AUTOSAVE_MS = 700;

export type ScratchBriefSelection = {
  note: { noteId: string; title: string } | null;
  brief: { briefId: string; title: string } | null;
};

type ScratchBriefPanelProps = {
  onSelectionChange?: (selection: ScratchBriefSelection) => void;
  onAttachScratchToAgent?: (note: { noteId: string; title: string }) => void;
  onAttachBriefToAgent?: (brief: { briefId: string; title: string }) => void;
};

/** Docked AppShell column for workspace-global 随记 / 简纲. */
export function ScratchBriefPanel({
  onSelectionChange,
  onAttachScratchToAgent,
  onAttachBriefToAgent,
}: ScratchBriefPanelProps) {
  const t = useT();
  const titleId = useId();
  const [tab, setTab] = useState<Tab>("notes");
  const [notes, setNotes] = useState<ScratchNote[]>([]);
  const [briefs, setBriefs] = useState<StoryBrief[]>([]);
  const [selectedNoteId, setSelectedNoteId] = useState<string | null>(null);
  const [selectedBriefId, setSelectedBriefId] = useState<string | null>(null);
  const [noteDraft, setNoteDraft] = useState<{ title: string; body: string }>({
    title: "",
    body: "",
  });
  const [briefDraft, setBriefDraft] = useState<StoryBrief | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [saveState, setSaveState] = useState<"idle" | "saving" | "saved">(
    "idle",
  );
  const [deleteTarget, setDeleteTarget] = useState<
    | { kind: "note"; id: string; title: string }
    | { kind: "brief"; id: string; title: string }
    | null
  >(null);
  const noteSaveTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const briefSaveTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

  const selectedNote =
    notes.find((note) => note.id === selectedNoteId) ?? null;
  const selectedBrief =
    briefs.find((row) => row.id === selectedBriefId) ?? null;
  const editingBrief =
    briefDraft?.id === selectedBriefId ? briefDraft : selectedBrief;

  useEffect(() => {
    onSelectionChange?.({
      note: selectedNote
        ? { noteId: selectedNote.id, title: selectedNote.title }
        : null,
      brief: selectedBrief
        ? { briefId: selectedBrief.id, title: selectedBrief.title }
        : null,
    });
  }, [
    onSelectionChange,
    selectedNote?.id,
    selectedNote?.title,
    selectedBrief?.id,
    selectedBrief?.title,
  ]);

  useEffect(() => {
    return () => {
      onSelectionChange?.({ note: null, brief: null });
    };
  }, [onSelectionChange]);

  useEffect(() => {
    const applyFocus = (request: {
      kind: "note" | "brief";
      id: string;
    }) => {
      if (request.kind === "note") {
        setTab("notes");
        setSelectedNoteId(request.id);
      } else {
        setTab("briefs");
        setSelectedBriefId(request.id);
      }
    };
    const pending = consumeScratchBriefFocus();
    if (pending) {
      applyFocus(pending);
    }
    return subscribeScratchBriefFocus(applyFocus);
  }, []);

  const loadAll = useCallback(async () => {
    setBusy(true);
    setError(null);
    try {
      const [noteRows, briefRows] = await Promise.all([
        listScratchNotes(),
        listStoryBriefs(),
      ]);
      setNotes(noteRows);
      setBriefs(briefRows);
      setSelectedNoteId((current) => current ?? noteRows[0]?.id ?? null);
      setSelectedBriefId((current) => current ?? briefRows[0]?.id ?? null);
    } catch {
      setError(t("scratchBrief.loadFailed"));
    } finally {
      setBusy(false);
    }
  }, [t]);

  useEffect(() => {
    void loadAll();
  }, [loadAll]);

  useEffect(() => {
    if (!selectedNoteId) {
      setNoteDraft({ title: "", body: "" });
      return;
    }
    if (!selectedNote) {
      // Keep the current draft while the list catches up after create.
      return;
    }
    setNoteDraft({ title: selectedNote.title, body: selectedNote.body });
  }, [selectedNoteId, selectedNote?.id, selectedNote?.title, selectedNote?.body]);

  useEffect(() => {
    if (notes.length > 0 && !selectedNoteId) {
      setSelectedNoteId(notes[0].id);
    }
  }, [notes, selectedNoteId]);

  useEffect(() => {
    if (briefs.length > 0 && !selectedBriefId) {
      setSelectedBriefId(briefs[0].id);
    }
  }, [briefs, selectedBriefId]);

  useEffect(() => {
    if (!selectedBriefId) {
      setBriefDraft(null);
      return;
    }
    const brief = briefs.find((row) => row.id === selectedBriefId);
    if (!brief) {
      // Keep the current draft while the list catches up after create.
      return;
    }
    setBriefDraft({ ...brief });
  }, [selectedBriefId, briefs]);

  useEffect(() => {
    return () => {
      if (noteSaveTimer.current) {
        clearTimeout(noteSaveTimer.current);
      }
      if (briefSaveTimer.current) {
        clearTimeout(briefSaveTimer.current);
      }
    };
  }, []);

  function scheduleNoteSave(next: { title: string; body: string }) {
    if (!selectedNoteId) {
      return;
    }
    if (noteSaveTimer.current) {
      clearTimeout(noteSaveTimer.current);
    }
    noteSaveTimer.current = setTimeout(() => {
      void (async () => {
        setSaveState("saving");
        try {
          const saved = await updateScratchNote({
            id: selectedNoteId,
            title: next.title,
            body: next.body,
          });
          setNotes((rows) =>
            rows.map((row) => (row.id === saved.id ? saved : row)),
          );
          setSaveState("saved");
        } catch {
          setError(t("scratchBrief.saveFailed"));
          setSaveState("idle");
        }
      })();
    }, AUTOSAVE_MS);
  }

  function scheduleBriefSave(next: StoryBrief) {
    if (briefSaveTimer.current) {
      clearTimeout(briefSaveTimer.current);
    }
    briefSaveTimer.current = setTimeout(() => {
      void (async () => {
        setSaveState("saving");
        try {
          const saved = await updateStoryBrief(next);
          setBriefs((rows) =>
            rows.map((row) => (row.id === saved.id ? saved : row)),
          );
          setSaveState("saved");
        } catch {
          setError(t("scratchBrief.saveFailed"));
          setSaveState("idle");
        }
      })();
    }, AUTOSAVE_MS);
  }

  async function handleCreateNote() {
    setBusy(true);
    setError(null);
    try {
      const created = await createScratchNote({
        title: t("scratchBrief.noteUntitled"),
      });
      setNotes((rows) => [...rows, created]);
      setNoteDraft({ title: created.title, body: created.body });
      setSelectedNoteId(created.id);
      setTab("notes");
    } catch {
      setError(t("scratchBrief.createFailed"));
    } finally {
      setBusy(false);
    }
  }

  async function handleCreateBrief() {
    setBusy(true);
    setError(null);
    try {
      const created = await createStoryBrief({
        title: t("scratchBrief.briefUntitled"),
      });
      setBriefs((rows) => [...rows, created]);
      setBriefDraft({ ...created });
      setSelectedBriefId(created.id);
      setTab("briefs");
    } catch {
      setError(t("scratchBrief.createFailed"));
    } finally {
      setBusy(false);
    }
  }

  async function handleSummarizeBriefToNote() {
    const source = editingBrief;
    if (!source || busy) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      const summary = summarizeBriefToNote(
        source,
        {
          desire: t("scratchBrief.core.desireTitle"),
          event: t("scratchBrief.core.eventTitle"),
          midpoint: t("scratchBrief.core.midpointTitle"),
          ending: t("scratchBrief.core.endingTitle"),
        },
        t("scratchBrief.briefUntitled"),
      );
      const created = await createScratchNote({
        title: summary.title,
        body: summary.body,
      });
      setNotes((rows) => [...rows, created]);
      setSelectedNoteId(created.id);
      setTab("notes");
    } catch {
      setError(t("scratchBrief.summarizeToNoteFailed"));
    } finally {
      setBusy(false);
    }
  }

  async function confirmDelete() {
    if (!deleteTarget) {
      return;
    }
    setBusy(true);
    setError(null);
    try {
      if (deleteTarget.kind === "note") {
        await deleteScratchNote(deleteTarget.id);
        removeScratchAttachEverywhere(deleteTarget.id);
        setNotes((rows) => rows.filter((row) => row.id !== deleteTarget.id));
        setSelectedNoteId((current) =>
          current === deleteTarget.id ? null : current,
        );
      } else {
        await deleteStoryBrief(deleteTarget.id);
        removeBriefAttachEverywhere(deleteTarget.id);
        setBriefs((rows) => rows.filter((row) => row.id !== deleteTarget.id));
        setSelectedBriefId((current) =>
          current === deleteTarget.id ? null : current,
        );
      }
      setDeleteTarget(null);
    } catch {
      setError(t("scratchBrief.deleteFailed"));
    } finally {
      setBusy(false);
    }
  }

  function patchBrief<K extends keyof StoryBrief>(key: K, value: StoryBrief[K]) {
    setBriefDraft((current) => {
      const base =
        current?.id === selectedBriefId
          ? current
          : (briefs.find((row) => row.id === selectedBriefId) ?? null);
      if (!base) {
        return current;
      }
      const next = { ...base, [key]: value };
      scheduleBriefSave(next);
      return next;
    });
  }

  return (
    <>
      <aside
        className="scratch-brief-panel"
        aria-labelledby={titleId}
      >
          <header className="scratch-brief-panel__header">
            <div className="scratch-brief-panel__heading">
              <h2 id={titleId} className="scratch-brief-panel__title">
                {t("scratchBrief.title")}
              </h2>
              <p className="scratch-brief-panel__lead">
                {t("scratchBrief.description")}
              </p>
            </div>
          </header>

          <div className="scratch-brief-tabs" role="tablist">
            <button
              type="button"
              role="tab"
              aria-selected={tab === "notes"}
              className={
                tab === "notes"
                  ? "scratch-brief-tabs__btn scratch-brief-tabs__btn--active"
                  : "scratch-brief-tabs__btn"
              }
              onClick={() => setTab("notes")}
            >
              {t("scratchBrief.tabNotes")}
            </button>
            <button
              type="button"
              role="tab"
              aria-selected={tab === "briefs"}
              className={
                tab === "briefs"
                  ? "scratch-brief-tabs__btn scratch-brief-tabs__btn--active"
                  : "scratch-brief-tabs__btn"
              }
              onClick={() => setTab("briefs")}
            >
              {t("scratchBrief.tabBriefs")}
            </button>
          </div>

          {error ? <p className="status status--error">{error}</p> : null}
          <p className="scratch-brief-panel__save" aria-live="polite">
            {saveState === "saving"
              ? t("common.saving")
              : saveState === "saved"
                ? t("scratchBrief.saved")
                : "\u00a0"}
          </p>

          {tab === "notes" ? (
            <div className="scratch-brief-layout">
              <aside className="scratch-brief-rail">
                <button
                  type="button"
                  className="button--quiet button--sm"
                  disabled={busy}
                  onClick={() => void handleCreateNote()}
                >
                  <Icon name="plus" size={14} />
                  {t("scratchBrief.newNote")}
                </button>
                <ul className="scratch-brief-list virelai-scroll">
                  {notes.map((note) => (
                    <li key={note.id}>
                      <button
                        type="button"
                        className={
                          note.id === selectedNoteId
                            ? "scratch-brief-list__item scratch-brief-list__item--active"
                            : "scratch-brief-list__item"
                        }
                        onClick={() => setSelectedNoteId(note.id)}
                      >
                        {note.title || t("scratchBrief.noteUntitled")}
                      </button>
                    </li>
                  ))}
                </ul>
              </aside>
              <div className="scratch-brief-editor">
                {selectedNote ? (
                  <>
                    <div className="scratch-brief-editor__toolbar">
                      <div className="scratch-brief-title-field">
                        <input
                          className="scratch-brief-title"
                          value={noteDraft.title}
                          disabled={busy}
                          onChange={(event) => {
                            const title = event.target.value;
                            const next = { ...noteDraft, title };
                            setNoteDraft(next);
                            scheduleNoteSave(next);
                          }}
                          aria-label={t("common.title")}
                        />
                        <div className="scratch-brief-title-field__actions">
                          {onAttachScratchToAgent ? (
                            <button
                              type="button"
                              className="icon-button icon-button--sm"
                              disabled={busy}
                              title={t("agent.attach.toAgent")}
                              aria-label={t("agent.scratchAttach.addCurrent")}
                              onClick={() =>
                                onAttachScratchToAgent({
                                  noteId: selectedNote.id,
                                  title: noteDraft.title,
                                })
                              }
                            >
                              <Icon name="sparkles" size={15} />
                            </button>
                          ) : null}
                          <button
                            type="button"
                            className="icon-button icon-button--sm"
                            title={t("common.delete")}
                            aria-label={t("common.delete")}
                            disabled={busy}
                            onClick={() =>
                              setDeleteTarget({
                                kind: "note",
                                id: selectedNote.id,
                                title: noteDraft.title,
                              })
                            }
                          >
                            <Icon name="trash" size={15} />
                          </button>
                        </div>
                      </div>
                    </div>
                    <textarea
                      className="scratch-brief-body virelai-scroll"
                      value={noteDraft.body}
                      disabled={busy}
                      onChange={(event) => {
                        const body = event.target.value;
                        const next = { ...noteDraft, body };
                        setNoteDraft(next);
                        scheduleNoteSave(next);
                      }}
                      placeholder={t("scratchBrief.notePlaceholder")}
                    />
                  </>
                ) : (
                  <p className="statistics-quiet">
                    {notes.length === 0
                      ? t("scratchBrief.notesEmpty")
                      : t("scratchBrief.noteSelectPrompt")}
                  </p>
                )}
              </div>
            </div>
          ) : (
            <div className="scratch-brief-layout">
              <aside className="scratch-brief-rail">
                <button
                  type="button"
                  className="button--quiet button--sm"
                  disabled={busy}
                  onClick={() => void handleCreateBrief()}
                >
                  <Icon name="plus" size={14} />
                  {t("scratchBrief.newBrief")}
                </button>
                <ul className="scratch-brief-list virelai-scroll">
                  {briefs.map((brief) => (
                    <li key={brief.id}>
                      <button
                        type="button"
                        className={
                          brief.id === selectedBriefId
                            ? "scratch-brief-list__item scratch-brief-list__item--active"
                            : "scratch-brief-list__item"
                        }
                        onClick={() => setSelectedBriefId(brief.id)}
                      >
                        {brief.title || t("scratchBrief.briefUntitled")}
                      </button>
                    </li>
                  ))}
                </ul>
              </aside>
              <div className="scratch-brief-editor scratch-brief-editor--brief">
                {editingBrief ? (
                  <form
                    className="scratch-brief-form"
                    onSubmit={(event: FormEvent) => event.preventDefault()}
                  >
                    <div className="scratch-brief-editor__toolbar">
                      <div className="scratch-brief-title-field">
                        <input
                          className="scratch-brief-title"
                          value={editingBrief.title}
                          disabled={busy}
                          onChange={(event) =>
                            patchBrief("title", event.target.value)
                          }
                          aria-label={t("common.title")}
                        />
                        <div className="scratch-brief-title-field__actions">
                          {onAttachBriefToAgent ? (
                            <button
                              type="button"
                              className="icon-button icon-button--sm"
                              disabled={busy}
                              title={t("agent.attach.toAgent")}
                              aria-label={t("agent.briefAttach.addCurrent")}
                              onClick={() =>
                                onAttachBriefToAgent({
                                  briefId: editingBrief.id,
                                  title: editingBrief.title,
                                })
                              }
                            >
                              <Icon name="sparkles" size={15} />
                            </button>
                          ) : null}
                          <button
                            type="button"
                            className="icon-button icon-button--sm"
                            title={t("common.delete")}
                            aria-label={t("common.delete")}
                            disabled={busy}
                            onClick={() =>
                              setDeleteTarget({
                                kind: "brief",
                                id: editingBrief.id,
                                title: editingBrief.title,
                              })
                            }
                          >
                            <Icon name="trash" size={15} />
                          </button>
                        </div>
                      </div>
                    </div>

                    <section className="scratch-brief-section">
                      <h3>{t("scratchBrief.core.desireTitle")}</h3>
                      <p className="scratch-brief-section__hint">
                        {t("scratchBrief.core.desireHint")}
                      </p>
                      <label className="settings-field scratch-brief-section__field">
                        <span className="visually-hidden">
                          {t("scratchBrief.core.desireTitle")}
                        </span>
                        <textarea
                          className="virelai-scroll"
                          rows={2}
                          value={editingBrief.core_desire}
                          disabled={busy}
                          onChange={(event) =>
                            patchBrief("core_desire", event.target.value)
                          }
                        />
                      </label>
                    </section>

                    <section className="scratch-brief-section">
                      <h3>{t("scratchBrief.core.eventTitle")}</h3>
                      <p className="scratch-brief-section__hint">
                        {t("scratchBrief.core.eventHint")}
                      </p>
                      <label className="settings-field scratch-brief-section__field">
                        <span className="visually-hidden">
                          {t("scratchBrief.core.eventTitle")}
                        </span>
                        <textarea
                          className="virelai-scroll"
                          rows={2}
                          value={editingBrief.core_event}
                          disabled={busy}
                          onChange={(event) =>
                            patchBrief("core_event", event.target.value)
                          }
                        />
                      </label>
                    </section>

                    <section className="scratch-brief-section">
                      <h3>{t("scratchBrief.core.midpointTitle")}</h3>
                      <p className="scratch-brief-section__hint">
                        {t("scratchBrief.core.midpointHint")}
                      </p>
                      <label className="settings-field scratch-brief-section__field">
                        <span className="visually-hidden">
                          {t("scratchBrief.core.midpointTitle")}
                        </span>
                        <textarea
                          className="virelai-scroll"
                          rows={2}
                          value={editingBrief.core_midpoint}
                          disabled={busy}
                          onChange={(event) =>
                            patchBrief("core_midpoint", event.target.value)
                          }
                        />
                      </label>
                    </section>

                    <section className="scratch-brief-section">
                      <h3>{t("scratchBrief.core.endingTitle")}</h3>
                      <p className="scratch-brief-section__hint">
                        {t("scratchBrief.core.endingHint")}
                      </p>
                      <label className="settings-field scratch-brief-section__field">
                        <span className="visually-hidden">
                          {t("scratchBrief.core.endingTitle")}
                        </span>
                        <textarea
                          className="virelai-scroll"
                          rows={2}
                          value={editingBrief.core_ending}
                          disabled={busy}
                          onChange={(event) =>
                            patchBrief("core_ending", event.target.value)
                          }
                        />
                      </label>
                    </section>

                    <div className="scratch-brief-form__footer">
                      <button
                        type="button"
                        className="scratch-brief-summarize"
                        disabled={busy}
                        onClick={() => void handleSummarizeBriefToNote()}
                      >
                        <Icon name="notebook" size={15} />
                        <span>{t("scratchBrief.summarizeToNote")}</span>
                      </button>
                    </div>
                  </form>
                ) : (
                  <p className="statistics-quiet">
                    {briefs.length === 0
                      ? t("scratchBrief.briefsEmpty")
                      : t("scratchBrief.briefSelectPrompt")}
                  </p>
                )}
              </div>
            </div>
          )}
      </aside>

      {deleteTarget ? (
        <ConfirmDialog
          title={t("common.delete")}
          message={t("scratchBrief.deleteConfirm", {
            title: deleteTarget.title || t("scratchBrief.untitled"),
          })}
          confirmLabel={t("common.delete")}
          busy={busy}
          danger
          onCancel={() => {
            if (!busy) {
              setDeleteTarget(null);
            }
          }}
          onConfirm={() => void confirmDelete()}
        />
      ) : null}
    </>
  );
}
