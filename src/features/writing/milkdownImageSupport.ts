import type { Node } from "@milkdown/kit/prose/model";
import type { EditorView } from "@milkdown/kit/prose/view";
import {
  NodeSelection,
  Plugin,
  PluginKey,
  TextSelection,
} from "@milkdown/kit/prose/state";
import { $prose } from "@milkdown/kit/utils";

/**
 * After a doc change leaves an image-block NodeSelection (typical after insert /
 * paste / drop), put a paragraph after it if needed and move the caret there.
 * Otherwise the next keystroke replaces the atom and the picture vanishes.
 */
export const imageBlockCaretPlugin = $prose(() => {
  return new Plugin({
    key: new PluginKey("virelai-image-block-caret"),
    appendTransaction(transactions, oldState, newState) {
      if (!transactions.some((tr) => tr.docChanged)) {
        return null;
      }
      const sel = newState.selection;
      if (
        !(sel instanceof NodeSelection) ||
        sel.node.type.name !== "image-block"
      ) {
        return null;
      }
      const oldSel = oldState.selection;
      if (
        oldSel instanceof NodeSelection &&
        oldSel.node.type.name === "image-block" &&
        oldSel.from === sel.from
      ) {
        // Same block still selected (e.g. caption / ratio attr update).
        return null;
      }

      let tr = newState.tr;
      let afterPos = sel.to;
      const $after = tr.doc.resolve(afterPos);
      const needsParagraph =
        !$after.nodeAfter ||
        $after.nodeAfter.isAtom ||
        !$after.nodeAfter.isTextblock;
      const paragraph = newState.schema.nodes.paragraph;
      if (needsParagraph && paragraph) {
        tr = tr.insert(afterPos, paragraph.create());
        afterPos += 1;
      }
      tr = tr.setSelection(TextSelection.near(tr.doc.resolve(afterPos), 1));
      return tr.scrollIntoView();
    },
  });
});

/** Nearest Milkdown image-block host from a context-menu / click target. */
export function findImageBlockDom(target: EventTarget | null): HTMLElement | null {
  if (!(target instanceof Element)) {
    return null;
  }
  const block = target.closest(".milkdown-image-block");
  return block instanceof HTMLElement ? block : null;
}

export type ImageBlockHit = {
  pos: number;
  node: Node;
};

/** Resolve the ProseMirror image-block for a node-view host element. */
export function resolveImageBlockAtDom(
  view: EditorView,
  block: HTMLElement,
): ImageBlockHit | null {
  try {
    const pos = view.posAtDOM(block, 0);
    const direct = view.state.doc.nodeAt(pos);
    if (direct?.type.name === "image-block") {
      return { pos, node: direct };
    }
    const $pos = view.state.doc.resolve(pos);
    if ($pos.nodeAfter?.type.name === "image-block") {
      return { pos: $pos.pos, node: $pos.nodeAfter };
    }
    if ($pos.nodeBefore?.type.name === "image-block") {
      const before = $pos.nodeBefore;
      return { pos: $pos.pos - before.nodeSize, node: before };
    }
  } catch {
    return null;
  }
  return null;
}

/** Remove the image-block under `block` from the document (editor undoable). */
export function deleteImageBlockAtDom(
  view: EditorView,
  block: HTMLElement,
): boolean {
  const hit = resolveImageBlockAtDom(view, block);
  if (!hit || !view.editable) {
    return false;
  }
  const tr = view.state.tr.delete(hit.pos, hit.pos + hit.node.nodeSize);
  view.dispatch(tr.scrollIntoView());
  view.focus();
  return true;
}

/** Insert an image-block and leave the caret in a following paragraph. */
export function insertImageBlockNode(view: EditorView, node: Node): void {
  let tr = view.state.tr.replaceSelectionWith(node);
  const sel = tr.selection;
  if (sel instanceof NodeSelection && sel.node.type.name === "image-block") {
    let afterPos = sel.to;
    const $after = tr.doc.resolve(afterPos);
    const needsParagraph =
      !$after.nodeAfter ||
      $after.nodeAfter.isAtom ||
      !$after.nodeAfter.isTextblock;
    const paragraph = view.state.schema.nodes.paragraph;
    if (needsParagraph && paragraph) {
      tr = tr.insert(afterPos, paragraph.create());
      afterPos += 1;
    }
    tr = tr.setSelection(TextSelection.near(tr.doc.resolve(afterPos), 1));
  }
  view.dispatch(tr.scrollIntoView());
  view.focus();
}

/**
 * Milkdown hides the caption field until the chrome button is pressed.
 * Open it once per block so the gallery-style caption line is discoverable.
 */
export function attachAlwaysShowImageCaptions(root: HTMLElement): () => void {
  const opened = new WeakSet<Element>();

  const openMissing = () => {
    root.querySelectorAll(".milkdown-image-block").forEach((block) => {
      if (opened.has(block)) {
        return;
      }
      if (block.querySelector(".caption-input")) {
        opened.add(block);
        return;
      }
      const btn = block.querySelector(".operation-item");
      if (!(btn instanceof HTMLElement)) {
        return;
      }
      requestAnimationFrame(() => {
        if (opened.has(block) || block.querySelector(".caption-input")) {
          opened.add(block);
          return;
        }
        btn.dispatchEvent(
          new PointerEvent("pointerdown", { bubbles: true, cancelable: true }),
        );
        opened.add(block);
      });
    });
  };

  const observer = new MutationObserver(() => {
    openMissing();
  });
  observer.observe(root, { childList: true, subtree: true });
  openMissing();
  return () => observer.disconnect();
}
