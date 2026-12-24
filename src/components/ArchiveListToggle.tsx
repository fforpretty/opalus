/**
 * Mutually exclusive Active | Archived list scope (not a “show both” checkbox).
 */
export type ArchiveListScope = "active" | "archived";

export type ArchiveListToggleProps = {
  value: ArchiveListScope;
  onChange: (value: ArchiveListScope) => void;
  activeLabel: string;
  archivedLabel: string;
  /** Accessible name for the control group. */
  ariaLabel: string;
};

export function ArchiveListToggle({
  value,
  onChange,
  activeLabel,
  archivedLabel,
  ariaLabel,
}: ArchiveListToggleProps) {
  return (
    <div className="archive-list-toggle" role="group" aria-label={ariaLabel}>
      <button
        type="button"
        className={
          value === "active"
            ? "archive-list-toggle__btn is-active"
            : "archive-list-toggle__btn"
        }
        aria-pressed={value === "active"}
        onClick={() => onChange("active")}
      >
        {activeLabel}
      </button>
      <button
        type="button"
        className={
          value === "archived"
            ? "archive-list-toggle__btn is-active"
            : "archive-list-toggle__btn"
        }
        aria-pressed={value === "archived"}
        onClick={() => onChange("archived")}
      >
        {archivedLabel}
      </button>
    </div>
  );
}
