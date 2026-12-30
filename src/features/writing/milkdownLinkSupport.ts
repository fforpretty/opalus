import type { MarkType } from "@milkdown/kit/prose/model";
import type { EditorView } from "@milkdown/kit/prose/view";
import { TextSelection } from "@milkdown/kit/prose/state";

export type LinkAroundSelection = {
  href: string;
  from: number;
  to: number;
};

function linkMarkType(view: EditorView): MarkType | null {
  return view.state.schema.marks.link ?? null;
}

/**
 * Expand from `pos` to the contiguous text range that shares the same link href.
 */
function expandLinkRange(
  view: EditorView,
  pos: number,
  type: MarkType,
): LinkAroundSelection | null {
  const $pos = view.state.doc.resolve(pos);
  const mark = type.isInSet(
    $pos.marks().length > 0
      ? $pos.marks()
      : ($pos.nodeAfter?.marks ?? $pos.nodeBefore?.marks ?? []),
  );
  if (!mark) {
    return null;
  }
  const href = String(mark.attrs.href ?? "");
  const parentStart = $pos.start();
  const parentEnd = $pos.end();
  let from = pos;
  let to = pos;

  // Scan parent textblock for contiguous same-href link text including pos.
  view.state.doc.nodesBetween(parentStart, parentEnd, (node, nodePos) => {
    if (!node.isText) {
      return;
    }
    const nodeMark = type.isInSet(node.marks);
    if (!nodeMark || String(nodeMark.attrs.href ?? "") !== href) {
      return;
    }
    const nodeEnd = nodePos + node.nodeSize;
    if (nodeEnd < from || nodePos > to) {
      // Only absorb nodes that touch the growing range (or the original pos).
      if (!(nodePos <= pos && pos <= nodeEnd)) {
        return;
      }
    }
    from = Math.min(from, nodePos);
    to = Math.max(to, nodeEnd);
  });

  // Grow until no adjacent same-href text remains.
  let expanded = true;
  while (expanded) {
    expanded = false;
    view.state.doc.nodesBetween(parentStart, parentEnd, (node, nodePos) => {
      if (!node.isText) {
        return;
      }
      const nodeMark = type.isInSet(node.marks);
      if (!nodeMark || String(nodeMark.attrs.href ?? "") !== href) {
        return;
      }
      const nodeEnd = nodePos + node.nodeSize;
      if (nodeEnd === from || nodePos === to) {
        const nextFrom = Math.min(from, nodePos);
        const nextTo = Math.max(to, nodeEnd);
        if (nextFrom !== from || nextTo !== to) {
          from = nextFrom;
          to = nextTo;
          expanded = true;
        }
      }
    });
  }

  if (from >= to) {
    return null;
  }
  return { href, from, to };
}

/** Link mark covering the caret / overlapping the selection, if any. */
export function findLinkAroundSelection(
  view: EditorView,
): LinkAroundSelection | null {
  const type = linkMarkType(view);
  if (!type) {
    return null;
  }
  const { from, to, empty, $from } = view.state.selection;
  if (empty) {
    return (
      expandLinkRange(view, from, type) ??
      expandLinkRange(view, Math.max(0, from - 1), type)
    );
  }
  let hitPos: number | null = null;
  view.state.doc.nodesBetween(from, to, (node, pos) => {
    if (hitPos != null || !node.isText) {
      return;
    }
    if (type.isInSet(node.marks)) {
      hitPos = pos;
    }
  });
  if (hitPos != null) {
    return expandLinkRange(view, hitPos, type);
  }
  if (type.isInSet($from.marks())) {
    return expandLinkRange(view, from, type);
  }
  return null;
}

/** Select the full link span so update/remove covers the whole mark. */
export function selectLinkRange(
  view: EditorView,
  range: LinkAroundSelection,
): void {
  view.dispatch(
    view.state.tr.setSelection(
      TextSelection.create(view.state.doc, range.from, range.to),
    ),
  );
}
