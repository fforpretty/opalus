import type { ReactNode } from "react";
import { Icon } from "../../components/Icon";

type SimulationRailSectionProps = {
  title: string;
  open: boolean;
  onToggle: () => void;
  meta?: string | null;
  actions?: ReactNode;
  children: ReactNode;
};

/** Collapsible side-rail block — same visual language as knowledge entry sections. */
export function SimulationRailSection({
  title,
  open,
  onToggle,
  meta = null,
  actions = null,
  children,
}: SimulationRailSectionProps) {
  return (
    <section className="knowledge-entry-section simulation-rail-section">
      <div className="simulation-rail-section__header">
        <button
          type="button"
          className="knowledge-entry-section__toggle"
          aria-expanded={open}
          onClick={onToggle}
        >
          <Icon name={open ? "chevronDown" : "chevronRight"} size={14} />
          <span>{title}</span>
          {meta ? (
            <span className="knowledge-entry-section__meta">{meta}</span>
          ) : null}
        </button>
        {actions}
      </div>
      {open ? (
        <div className="knowledge-entry-section__body">{children}</div>
      ) : null}
    </section>
  );
}
