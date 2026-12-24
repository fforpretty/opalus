import { knowledgeFieldDisplayLabel, useT } from "../../i18n";
import type { KnowledgeField } from "../knowledge/knowledgeSchema";
import {
  applyCustomFieldDraftValue,
  booleanDraftToChecked,
  numberDraftToInputValue,
  numberInputToDraftValue,
  textDraftToInputValue,
  textInputToDraftValue,
} from "../knowledge/knowledgeEntryCustomFieldInputs";

export type PlayerIdentityFormDraft = {
  displayName: string;
  content: string;
  customFieldsDraft: Record<string, unknown>;
};

type PlayerIdentityFormFieldsProps = {
  draft: PlayerIdentityFormDraft;
  /** Schema-driven fields (Knowledge type). Empty → freeform key/value mode when allowAddFields. */
  schemaFields: readonly KnowledgeField[];
  /** Full list to render (schema + orphans). */
  fieldDefinitions: readonly KnowledgeField[];
  disabled: boolean;
  allowAddFields: boolean;
  onChange: (next: PlayerIdentityFormDraft) => void;
};

export function PlayerIdentityFormFields({
  draft,
  schemaFields,
  fieldDefinitions,
  disabled,
  allowAddFields,
  onChange,
}: PlayerIdentityFormFieldsProps) {
  const t = useT();
  const schemaKeys = new Set(schemaFields.map((field) => field.key));

  function patchCustomField(key: string, value: unknown) {
    onChange({
      ...draft,
      customFieldsDraft: applyCustomFieldDraftValue(
        draft.customFieldsDraft,
        key,
        value,
      ),
    });
  }

  function handleAddField() {
    const base = t("simulation.playerIdentity.newFieldKey");
    let key = base;
    let index = 2;
    while (Object.prototype.hasOwnProperty.call(draft.customFieldsDraft, key)) {
      key = `${base}${index}`;
      index += 1;
    }
    onChange({
      ...draft,
      customFieldsDraft: applyCustomFieldDraftValue(
        draft.customFieldsDraft,
        key,
        "",
      ),
    });
  }

  function handleRenameFreeField(oldKey: string, nextRaw: string) {
    const nextKey = nextRaw.trim();
    if (!nextKey || nextKey === oldKey) {
      return;
    }
    if (
      Object.prototype.hasOwnProperty.call(draft.customFieldsDraft, nextKey)
    ) {
      return;
    }
    const value = draft.customFieldsDraft[oldKey];
    let next = applyCustomFieldDraftValue(
      draft.customFieldsDraft,
      oldKey,
      undefined,
    );
    next = applyCustomFieldDraftValue(next, nextKey, value ?? "");
    onChange({ ...draft, customFieldsDraft: next });
  }

  return (
    <div className="form-stack">
      <label className="field">
        <span>{t("common.name")}</span>
        <input
          value={draft.displayName}
          autoFocus
          disabled={disabled}
          onChange={(event) =>
            onChange({ ...draft, displayName: event.target.value })
          }
        />
      </label>

      <label className="field">
        <span>{t("knowledge.entries.summary")}</span>
        <textarea
          rows={8}
          value={draft.content}
          disabled={disabled}
          placeholder={t("simulation.playerIdentity.contentPlaceholder")}
          onChange={(event) =>
            onChange({ ...draft, content: event.target.value })
          }
        />
        <span className="knowledge-entry-detail__char-count" aria-live="polite">
          {t("knowledge.entries.charCount", {
            count: [...draft.content].length,
          })}
        </span>
      </label>

      <div className="form-stack" aria-label={t("knowledge.fields.title")}>
        <div className="simulation-player-identity__fields-label">
          <span className="field__label">{t("knowledge.fields.title")}</span>
          <span className="settings-note">
            {t("knowledge.section.fieldCount", {
              count: fieldDefinitions.length,
            })}
          </span>
        </div>

        {fieldDefinitions.length === 0 ? (
          <p className="settings-note">
            {t("simulation.playerIdentity.fieldsEmpty")}
          </p>
        ) : (
          fieldDefinitions.map((field) => {
            const value = draft.customFieldsDraft[field.key];
            const fieldLabel = knowledgeFieldDisplayLabel(field);
            const freeform = allowAddFields && !schemaKeys.has(field.key);

            if (freeform) {
              return (
                <div key={field.key} className="form-stack">
                  <label className="field">
                    <span>{t("simulation.playerIdentity.fieldKey")}</span>
                    <input
                      type="text"
                      defaultValue={field.key}
                      disabled={disabled}
                      onBlur={(event) =>
                        handleRenameFreeField(field.key, event.target.value)
                      }
                    />
                  </label>
                  <label className="field">
                    <span>{t("simulation.playerIdentity.fieldValue")}</span>
                    <input
                      type="text"
                      value={textDraftToInputValue(value)}
                      disabled={disabled}
                      onChange={(event) =>
                        patchCustomField(
                          field.key,
                          textInputToDraftValue(event.target.value) ?? "",
                        )
                      }
                    />
                  </label>
                  <div>
                    <button
                      type="button"
                      className="button--ghost button--sm"
                      disabled={disabled}
                      onClick={() => patchCustomField(field.key, undefined)}
                    >
                      {t("simulation.playerIdentity.removeField")}
                    </button>
                  </div>
                </div>
              );
            }

            if (field.type === "textarea") {
              return (
                <label key={field.key} className="field">
                  <span>{fieldLabel}</span>
                  <textarea
                    value={textDraftToInputValue(value)}
                    disabled={disabled}
                    rows={3}
                    onChange={(event) =>
                      patchCustomField(
                        field.key,
                        textInputToDraftValue(event.target.value),
                      )
                    }
                  />
                </label>
              );
            }
            if (field.type === "number") {
              return (
                <label key={field.key} className="field">
                  <span>{fieldLabel}</span>
                  <input
                    type="number"
                    value={numberDraftToInputValue(value)}
                    disabled={disabled}
                    onChange={(event) => {
                      const next = numberInputToDraftValue(event.target.value);
                      if (next === null) {
                        return;
                      }
                      patchCustomField(field.key, next);
                    }}
                  />
                </label>
              );
            }
            if (field.type === "boolean") {
              return (
                <label key={field.key} className="field field--checkbox">
                  <span>{fieldLabel}</span>
                  <input
                    type="checkbox"
                    checked={booleanDraftToChecked(value)}
                    disabled={disabled}
                    onChange={(event) =>
                      patchCustomField(field.key, event.target.checked)
                    }
                  />
                </label>
              );
            }
            return (
              <label key={field.key} className="field">
                <span>{fieldLabel}</span>
                <input
                  type="text"
                  value={textDraftToInputValue(value)}
                  disabled={disabled}
                  onChange={(event) =>
                    patchCustomField(
                      field.key,
                      textInputToDraftValue(event.target.value),
                    )
                  }
                />
              </label>
            );
          })
        )}

        {allowAddFields ? (
          <div>
            <button
              type="button"
              className="button--ghost button--sm"
              disabled={disabled}
              onClick={handleAddField}
            >
              {t("simulation.playerIdentity.addField")}
            </button>
          </div>
        ) : null}
      </div>
    </div>
  );
}
