import type { EditorState } from "@milkdown/kit/prose/state";
import type { EditorView } from "@milkdown/kit/prose/view";

export const INLINE_COMPLETION_PREFIX_CHARS = 1500;
export const INLINE_COMPLETION_SUFFIX_CHARS = 400;

/** Structures where Phase 1.3 auto-trigger stays off (manual Alt+\ may still run). */
const AUTO_BLOCK_NODE_TYPES = new Set([
  "list_item",
  "bullet_list",
  "ordered_list",
  "table",
  "table_row",
  "table_cell",
  "table_header",
  "code_block",
  "fence",
  "image-block",
  "blockquote",
]);

export type InlineCompletionSnapshot = {
  anchor: number;
  prefix: string;
  suffix: string;
  paragraph: string;
  /** Stable token used to detect caret/doc drift before applying a response. */
  fingerprint: string;
};

function takeEndChars(text: string, maxChars: number): string {
  const chars = [...text];
  if (chars.length <= maxChars) {
    return text;
  }
  return chars.slice(chars.length - maxChars).join("");
}

function takeStartChars(text: string, maxChars: number): string {
  const chars = [...text];
  if (chars.length <= maxChars) {
    return text;
  }
  return chars.slice(0, maxChars).join("");
}

export function buildInlineCompletionFingerprint(
  anchor: number,
  prefix: string,
  suffix: string,
): string {
  return `${anchor}\n${prefix}\n${suffix}`;
}

/**
 * Read live caret context from the ProseMirror doc (not SQLite / React draft).
 * Returns null when the selection is non-collapsed or the doc has no usable text.
 */
export function collectInlineCompletionSnapshot(
  state: EditorState,
): InlineCompletionSnapshot | null {
  const { selection, doc } = state;
  if (!selection.empty) {
    return null;
  }
  const anchor = selection.from;
  const before = doc.textBetween(0, anchor, "\n\n", "\n");
  const after = doc.textBetween(anchor, doc.content.size, "\n\n", "\n");
  const prefix = takeEndChars(before, INLINE_COMPLETION_PREFIX_CHARS);
  const suffix = takeStartChars(after, INLINE_COMPLETION_SUFFIX_CHARS);
  const $from = selection.$from;
  const paragraph = $from.parent.isTextblock ? $from.parent.textContent : "";

  if (!prefix && !suffix && !paragraph.trim()) {
    return null;
  }

  return {
    anchor,
    prefix,
    suffix,
    paragraph,
    fingerprint: buildInlineCompletionFingerprint(anchor, prefix, suffix),
  };
}

export function snapshotMatchesView(
  view: EditorView,
  snapshot: InlineCompletionSnapshot,
): boolean {
  const current = collectInlineCompletionSnapshot(view.state);
  if (!current) {
    return false;
  }
  return (
    current.anchor === snapshot.anchor &&
    current.fingerprint === snapshot.fingerprint
  );
}

function selectionInBlockedStructure(state: EditorState): boolean {
  const $from = state.selection.$from;
  for (let depth = $from.depth; depth > 0; depth -= 1) {
    if (AUTO_BLOCK_NODE_TYPES.has($from.node(depth).type.name)) {
      return true;
    }
  }
  return false;
}

/**
 * Conservative auto-trigger gate: empty caret at the end of a plain paragraph.
 * Does not itself check preference, IME, pending requests, or suppress state.
 */
export function isAutoTriggerCaretEligible(state: EditorState): boolean {
  const { selection } = state;
  if (!selection.empty) {
    return false;
  }
  const $from = selection.$from;
  if (!$from.parent.isTextblock || $from.parent.type.name !== "paragraph") {
    return false;
  }
  if (selectionInBlockedStructure(state)) {
    return false;
  }
  // Caret must sit at the end of the current paragraph.
  if ($from.parentOffset !== $from.parent.content.size) {
    return false;
  }
  return collectInlineCompletionSnapshot(state) !== null;
}
