import { ENTITY_HIGHLIGHT_CLASS } from "./milkdownEntityHighlight";
import {
  matchKnowledgeEntryBySelection,
  type NamedKnowledgeEntry,
} from "./matchKnowledgeEntrySelection";

type ClosestCapable = {
  closest: (selectors: string) => Element | null;
};

function asClosestCapable(target: EventTarget | null): ClosestCapable | null {
  if (target == null) {
    return null;
  }
  const candidate = target as unknown as ClosestCapable;
  if (typeof candidate.closest !== "function") {
    return null;
  }
  return candidate;
}

/** Resolve a Ctrl/⌘+Click target inside a related-knowledge highlight. */
export function resolveEntityHighlightNavigateTarget(
  target: EventTarget | null,
  entries: readonly NamedKnowledgeEntry[],
): NamedKnowledgeEntry | null {
  if (entries.length === 0) {
    return null;
  }
  const host = asClosestCapable(target);
  if (!host) {
    return null;
  }
  const highlight = host.closest(
    `.${ENTITY_HIGHLIGHT_CLASS}, [data-virelai-entity="1"]`,
  );
  if (!highlight) {
    return null;
  }
  const name = highlight.textContent ?? "";
  return matchKnowledgeEntryBySelection(name, entries);
}
