import { useEffect, useId, useMemo, useState } from "react";
import { DialogBackdrop } from "../../components/DialogBackdrop";
import { useT } from "../../i18n";
import { listKnowledgeTypes } from "../../services/knowledgeTypes";
import type { SimulationParticipant } from "../../types/simulation";
import type { KnowledgeField } from "../knowledge/knowledgeSchema";
import { simulationErrorMessageKey } from "./mapSimulationError";
import {
  PlayerIdentityFormFields,
  type PlayerIdentityFormDraft,
} from "./PlayerIdentityFormFields";
import {
  identityFieldDefinitions,
  parseSnapshotCustomFields,
  schemaFieldsFromTypeSchema,
  serializeCustomFieldsDraft,
  summaryPreviewFromContent,
} from "./playerIdentityFields";
import {
  parseParticipantSnapshot,
  participantSourceProject,
  participantSummaryLine,
} from "./snapshotDisplay";

export type PlayerIdentitySaveDraft = {
  displayName: string;
  summary: string;
  content: string;
  customFields: string;
};

type PlayerIdentityPanelProps = {
  avatar: SimulationParticipant | null;
  sessionWritable: boolean;
  busy: boolean;
  fallbackProjectId: string;
  knowledgeTarget: { projectId: string; entryId: string } | null;
  onOpenKnowledgeEntry?: (projectId: string, entryId: string) => void;
  onWriteManual: () => void;
  onPickKnowledge: () => void;
  onEdit: (draft: PlayerIdentitySaveDraft) => Promise<void>;
  onRefresh: () => Promise<void>;
  onClear: () => Promise<void>;
};

function emptyFormDraft(): PlayerIdentityFormDraft {
  return {
    displayName: "",
    content: "",
    customFieldsDraft: {},
  };
}

function draftFromAvatar(avatar: SimulationParticipant): PlayerIdentityFormDraft {
  const snapshot = parseParticipantSnapshot(avatar);
  return {
    displayName: avatar.display_name,
    content: snapshot?.content ?? "",
    customFieldsDraft: parseSnapshotCustomFields(snapshot),
  };
}

function toSaveDraft(draft: PlayerIdentityFormDraft): PlayerIdentitySaveDraft {
  return {
    displayName: draft.displayName.trim(),
    summary: summaryPreviewFromContent(draft.content),
    content: draft.content,
    customFields: serializeCustomFieldsDraft(draft.customFieldsDraft),
  };
}

function useIdentitySchemaFields(
  open: boolean,
  projectId: string | null,
  typeId: string | null,
): { schemaFields: KnowledgeField[]; loading: boolean } {
  const [schemaFields, setSchemaFields] = useState<KnowledgeField[]>([]);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (!open || !projectId || !typeId) {
      setSchemaFields([]);
      setLoading(false);
      return;
    }
    let cancelled = false;
    setLoading(true);
    void (async () => {
      try {
        const types = await listKnowledgeTypes(projectId);
        if (cancelled) {
          return;
        }
        const match = types.find((item) => item.id === typeId);
        setSchemaFields(schemaFieldsFromTypeSchema(match?.schema));
      } catch {
        if (!cancelled) {
          setSchemaFields([]);
        }
      } finally {
        if (!cancelled) {
          setLoading(false);
        }
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [open, projectId, typeId]);

  return { schemaFields, loading };
}

export function PlayerIdentityPanel({
  avatar,
  sessionWritable,
  busy,
  fallbackProjectId,
  knowledgeTarget,
  onOpenKnowledgeEntry,
  onWriteManual,
  onPickKnowledge,
  onEdit,
  onRefresh,
  onClear,
}: PlayerIdentityPanelProps) {
  const t = useT();
  const editTitleId = useId();
  const [editOpen, setEditOpen] = useState(false);
  const [formDraft, setFormDraft] = useState<PlayerIdentityFormDraft>(
    emptyFormDraft,
  );
  const [editBusy, setEditBusy] = useState(false);
  const [editError, setEditError] = useState<string | null>(null);

  const snapshot = avatar ? parseParticipantSnapshot(avatar) : null;
  const schemaProjectId =
    snapshot?.project_id?.trim() ||
    (avatar?.knowledge_entry_id ? fallbackProjectId : null);
  const schemaTypeId = snapshot?.type_id?.trim() || null;
  const { schemaFields, loading: schemaLoading } = useIdentitySchemaFields(
    editOpen,
    schemaProjectId,
    schemaTypeId,
  );
  const fieldDefinitions = useMemo(
    () =>
      identityFieldDefinitions(schemaFields, formDraft.customFieldsDraft),
    [schemaFields, formDraft.customFieldsDraft],
  );
  const allowAddFields = !schemaTypeId || schemaFields.length === 0;

  function openEditor() {
    if (!avatar) {
      return;
    }
    setFormDraft(draftFromAvatar(avatar));
    setEditError(null);
    setEditOpen(true);
  }

  async function handleSaveEdit() {
    const name = formDraft.displayName.trim();
    if (!name) {
      setEditError(t("simulation.playerIdentity.nameRequired"));
      return;
    }
    setEditBusy(true);
    setEditError(null);
    try {
      await onEdit(toSaveDraft(formDraft));
      setEditOpen(false);
    } catch (error) {
      setEditError(t(simulationErrorMessageKey(error)));
    } finally {
      setEditBusy(false);
    }
  }

  const summary = avatar ? participantSummaryLine(avatar) : "";
  const sourceProject = avatar ? participantSourceProject(avatar) : "";
  const canRefresh = Boolean(avatar?.knowledge_entry_id);

  return (
    <div className="simulation-player-identity">
      <p className="settings-note">{t("simulation.playerIdentity.hint")}</p>
      {!avatar ? (
        <div className="simulation-player-identity__empty">
          <button
            type="button"
            className="button--ghost button--sm"
            disabled={!sessionWritable || busy}
            onClick={onWriteManual}
          >
            {t("simulation.playerIdentity.writeManual")}
          </button>
          <button
            type="button"
            className="button--ghost button--sm"
            disabled={!sessionWritable || busy}
            onClick={onPickKnowledge}
          >
            {t("simulation.playerIdentity.fromKnowledge")}
          </button>
        </div>
      ) : (
        <div className="simulation-cast-card">
          <div>
            {knowledgeTarget && onOpenKnowledgeEntry ? (
              <button
                type="button"
                className="simulation-cast-card__name"
                title={t("simulation.cast.openInKnowledge")}
                onClick={() =>
                  onOpenKnowledgeEntry(
                    knowledgeTarget.projectId,
                    knowledgeTarget.entryId,
                  )
                }
              >
                {avatar.display_name}
              </button>
            ) : (
              <strong>{avatar.display_name}</strong>
            )}
            {sourceProject ? (
              <p className="simulation-cast-card__source">
                {t("simulation.cast.fromProject").replace(
                  "{project}",
                  sourceProject,
                )}
              </p>
            ) : (
              <p className="simulation-cast-card__source">
                {t("simulation.playerIdentity.manualLabel")}
              </p>
            )}
            {summary ? (
              <p className="simulation-cast-card__summary">{summary}</p>
            ) : null}
          </div>
          <div className="simulation-cast-card__actions">
            <button
              type="button"
              className="button--ghost"
              disabled={!sessionWritable || busy}
              onClick={openEditor}
            >
              {t("simulation.playerIdentity.edit")}
            </button>
            {canRefresh ? (
              <button
                type="button"
                className="button--ghost"
                disabled={!sessionWritable || busy}
                onClick={() => void onRefresh()}
              >
                {t("simulation.cast.refresh")}
              </button>
            ) : null}
            <button
              type="button"
              className="button--ghost"
              disabled={!sessionWritable || busy}
              onClick={() => void onClear()}
            >
              {t("simulation.playerIdentity.clear")}
            </button>
          </div>
        </div>
      )}

      {editOpen ? (
        <DialogBackdrop
          onClose={editBusy ? () => undefined : () => setEditOpen(false)}
          escapeDismissible={!editBusy}
          closeOnBackdropClick={!editBusy}
        >
          <div
            className="dialog dialog--wide"
            role="dialog"
            aria-modal="true"
            aria-labelledby={editTitleId}
          >
            <h2 id={editTitleId} className="dialog__title">
              {t("simulation.playerIdentity.editTitle")}
            </h2>
            <form
              className="dialog__form"
              onSubmit={(event) => {
                event.preventDefault();
                void handleSaveEdit();
              }}
            >
              <PlayerIdentityFormFields
                draft={formDraft}
                schemaFields={schemaFields}
                fieldDefinitions={fieldDefinitions}
                disabled={editBusy || schemaLoading}
                allowAddFields={allowAddFields}
                onChange={setFormDraft}
              />
              {editError ? (
                <p className="status status--error">{editError}</p>
              ) : null}
              <div className="dialog__actions">
                <button
                  type="button"
                  disabled={editBusy}
                  onClick={() => setEditOpen(false)}
                >
                  {t("common.cancel")}
                </button>
                <button
                  type="submit"
                  className="button--primary"
                  disabled={editBusy || schemaLoading}
                >
                  {t("common.save")}
                </button>
              </div>
            </form>
          </div>
        </DialogBackdrop>
      ) : null}
    </div>
  );
}

type ManualIdentityDialogProps = {
  busy: boolean;
  onCancel: () => void;
  onSubmit: (draft: PlayerIdentitySaveDraft) => Promise<void>;
};

export function ManualIdentityDialog({
  busy,
  onCancel,
  onSubmit,
}: ManualIdentityDialogProps) {
  const t = useT();
  const titleId = useId();
  const [formDraft, setFormDraft] = useState<PlayerIdentityFormDraft>(
    emptyFormDraft,
  );
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  const fieldDefinitions = useMemo(
    () =>
      identityFieldDefinitions([], formDraft.customFieldsDraft),
    [formDraft.customFieldsDraft],
  );

  async function handleSubmit() {
    const trimmed = formDraft.displayName.trim();
    if (!trimmed) {
      setError(t("simulation.playerIdentity.nameRequired"));
      return;
    }
    setSaving(true);
    setError(null);
    try {
      await onSubmit(toSaveDraft(formDraft));
    } catch (err) {
      setError(t(simulationErrorMessageKey(err)));
    } finally {
      setSaving(false);
    }
  }

  const blocked = busy || saving;

  return (
    <DialogBackdrop
      onClose={blocked ? () => undefined : onCancel}
      escapeDismissible={!blocked}
      closeOnBackdropClick={!blocked}
    >
      <div
        className="dialog dialog--wide"
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
      >
        <h2 id={titleId} className="dialog__title">
          {t("simulation.playerIdentity.writeTitle")}
        </h2>
        <form
          className="dialog__form"
          onSubmit={(event) => {
            event.preventDefault();
            void handleSubmit();
          }}
        >
          <PlayerIdentityFormFields
            draft={formDraft}
            schemaFields={[]}
            fieldDefinitions={fieldDefinitions}
            disabled={blocked}
            allowAddFields
            onChange={setFormDraft}
          />
          {error ? <p className="status status--error">{error}</p> : null}
          <div className="dialog__actions">
            <button type="button" disabled={blocked} onClick={onCancel}>
              {t("common.cancel")}
            </button>
            <button
              type="submit"
              className="button--primary"
              disabled={blocked}
            >
              {t("common.save")}
            </button>
          </div>
        </form>
      </div>
    </DialogBackdrop>
  );
}
