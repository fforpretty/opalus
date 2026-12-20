import { Icon } from "../../components/Icon";
import { knowledgeTypeDisplayName, useT } from "../../i18n";
import type { KnowledgeType } from "../../types/knowledgeType";

export type TypeFilterId = "all" | string;

type KnowledgeTypeListProps = {
  types: KnowledgeType[];
  selectedTypeId: TypeFilterId;
  projectWritable: boolean;
  loading: boolean;
  error: string | null;
  onSelect: (id: TypeFilterId) => void;
  onCreate: () => void;
  onEdit: (type: KnowledgeType) => void;
  onDelete: (type: KnowledgeType) => void;
};

export function KnowledgeTypeList({
  types,
  selectedTypeId,
  projectWritable,
  loading,
  error,
  onSelect,
  onCreate,
  onEdit,
  onDelete,
}: KnowledgeTypeListProps) {
  const t = useT();

  return (
    <aside
      className="panel panel--rail"
      aria-label={t("knowledge.workspace.aria.types")}
    >
      <div className="rail-toolbar">
        <h3 className="rail-title">{t("knowledge.types.title")}</h3>
        <button
          type="button"
          className="button--quiet button--sm"
          disabled={!projectWritable}
          onClick={onCreate}
        >
          <Icon name="plus" size={14} />
          {t("knowledge.types.new")}
        </button>
      </div>

      {loading ? (
        <p className="status">{t("knowledge.types.loading")}</p>
      ) : null}
      {error ? <p className="status status--error">{error}</p> : null}

      <ul className="knowledge-type-list">
        <li>
          <button
            type="button"
            className={
              selectedTypeId === "all"
                ? "knowledge-type-list__item is-selected"
                : "knowledge-type-list__item"
            }
            onClick={() => onSelect("all")}
          >
            {t("knowledge.types.all")}
          </button>
        </li>
      </ul>

      <div className="knowledge-type-group">
        <h3 className="knowledge-type-group__title">
          {t("knowledge.types.list")}
        </h3>
        {types.length === 0 ? (
          <p className="tree-empty">{t("knowledge.types.empty")}</p>
        ) : (
          <ul className="knowledge-type-list">
            {types.map((type) => (
              <li key={type.id} className="knowledge-type-list__row">
                <button
                  type="button"
                  className={
                    selectedTypeId === type.id
                      ? "knowledge-type-list__item is-selected"
                      : "knowledge-type-list__item"
                  }
                  onClick={() => onSelect(type.id)}
                >
                  {knowledgeTypeDisplayName(type)}
                </button>
                {projectWritable ? (
                  <div className="knowledge-type-list__actions">
                    <button
                      type="button"
                      className="icon-button"
                      title={t("common.edit")}
                      aria-label={t("common.edit")}
                      onClick={() => onEdit(type)}
                    >
                      <Icon name="pencil" size={14} />
                    </button>
                    <button
                      type="button"
                      className="icon-button icon-button--danger"
                      title={t("common.delete")}
                      aria-label={t("common.delete")}
                      onClick={() => onDelete(type)}
                    >
                      <Icon name="trash" size={14} />
                    </button>
                  </div>
                ) : null}
              </li>
            ))}
          </ul>
        )}
      </div>
    </aside>
  );
}
