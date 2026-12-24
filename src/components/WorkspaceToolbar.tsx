import type { ReactNode } from "react";
import { Icon } from "./Icon";

type WorkspaceToolbarProps = {
  backLabel: string;
  onBack: () => void;
  backDisabled?: boolean;
  title: string;
  status?: ReactNode;
  description?: string | null;
  end?: ReactNode;
};

/**
 * Shared chrome for Writing / Knowledge / Simulation project workspaces:
 * compact back control, title + status, optional meta, trailing actions.
 */
export function WorkspaceToolbar({
  backLabel,
  onBack,
  backDisabled = false,
  title,
  status,
  description,
  end,
}: WorkspaceToolbarProps) {
  return (
    <header className="workspace-toolbar">
      <div className="workspace-toolbar__start">
        <button
          type="button"
          className="icon-button workspace-toolbar__back"
          disabled={backDisabled}
          aria-label={backLabel}
          title={backLabel}
          onClick={onBack}
        >
          <Icon name="arrowLeft" size={16} />
        </button>
        <div className="workspace-toolbar__divider" aria-hidden="true" />
        <div className="workspace-toolbar__heading">
          <div className="workspace-toolbar__title-row">
            <h2 className="workspace-toolbar__title" title={title}>
              {title}
            </h2>
            {status}
          </div>
          {description ? (
            <p className="workspace-toolbar__meta" title={description}>
              {description}
            </p>
          ) : null}
        </div>
      </div>
      {end ? <div className="workspace-toolbar__end">{end}</div> : null}
    </header>
  );
}
