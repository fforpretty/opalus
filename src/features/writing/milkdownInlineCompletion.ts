import type { EditorView } from "@milkdown/kit/prose/view";
import { Decoration, DecorationSet } from "@milkdown/kit/prose/view";
import {
  Plugin,
  PluginKey,
  type EditorState,
  type Transaction,
} from "@milkdown/kit/prose/state";
import { $prose } from "@milkdown/kit/utils";
import {
  getInlineCompletionEnabled,
  getInlineCompletionManualEnabled,
} from "../../preferences/inlineCompletionStore";
import { isImeCompositionKeyEvent } from "../workspaceSaveShortcut";
import { collectInlineCompletionSnapshot } from "./inlineCompletionContext";
import {
  invokeInlineCompletionManualHandler,
  isInlineCompletionRequestPending,
} from "./inlineCompletionController";

export const INLINE_COMPLETION_CLASS = "milkdown-inline-completion";

/** Marks the accept insertText transaction so callers can ignore it as user typing. */
export const INLINE_COMPLETION_ACCEPT_META = "virelai-inline-completion-accept";

export type InlineCompletionState = {
  text: string | null;
  /** Document position where the ghost widget is anchored (collapsed caret). */
  anchor: number | null;
  /** Caret context fingerprint at request/apply time. */
  fingerprint: string | null;
};

type InlineCompletionMeta =
  | { clear: true }
  | { text: string; anchor: number; fingerprint: string };

export const inlineCompletionPluginKey = new PluginKey<InlineCompletionState>(
  "virelai-inline-completion",
);

const EMPTY_STATE: InlineCompletionState = {
  text: null,
  anchor: null,
  fingerprint: null,
};

export type InlineCompletionEditorHandlers = {
  onUserInput: () => void;
  onCaretMoved: () => void;
  onInterrupt: () => void;
  onDismiss: (fingerprint: string | null) => void;
  onAccept: () => void;
};

let editorHandlers: InlineCompletionEditorHandlers | null = null;

/** Notify controller of typing / caret / dismiss / accept without React closures. */
export function registerInlineCompletionEditorHandlers(
  handlers: InlineCompletionEditorHandlers | null,
): () => void {
  editorHandlers = handlers;
  return () => {
    if (editorHandlers === handlers) {
      editorHandlers = null;
    }
  };
}

/** @deprecated Prefer registerInlineCompletionEditorHandlers */
export function registerInlineCompletionEditorActivityHandler(
  handler: (() => void) | null,
): () => void {
  if (!handler) {
    return registerInlineCompletionEditorHandlers(null);
  }
  return registerInlineCompletionEditorHandlers({
    onUserInput: handler,
    onCaretMoved: handler,
    onInterrupt: handler,
    onDismiss: () => handler(),
    onAccept: handler,
  });
}

export function readInlineCompletionState(
  state: EditorState,
): InlineCompletionState {
  return inlineCompletionPluginKey.getState(state) ?? EMPTY_STATE;
}

export function hasInlineCompletionSuggestion(state: EditorState): boolean {
  const current = readInlineCompletionState(state);
  return Boolean(current.text && current.anchor != null);
}

/** Show a ghost suggestion at the current collapsed caret. */
export function applyInlineCompletionSuggestion(
  view: EditorView,
  text: string,
): boolean {
  if (!getInlineCompletionEnabled()) {
    return false;
  }
  if (!view.editable) {
    return false;
  }
  const trimmed = text.trim();
  if (!trimmed) {
    return false;
  }
  const snapshot = collectInlineCompletionSnapshot(view.state);
  if (!snapshot) {
    return false;
  }
  view.dispatch(
    view.state.tr.setMeta(inlineCompletionPluginKey, {
      text: trimmed,
      anchor: snapshot.anchor,
      fingerprint: snapshot.fingerprint,
    } satisfies InlineCompletionMeta),
  );
  return true;
}

export function clearInlineCompletionSuggestion(view: EditorView): boolean {
  if (!hasInlineCompletionSuggestion(view.state)) {
    return false;
  }
  view.dispatch(
    view.state.tr.setMeta(inlineCompletionPluginKey, {
      clear: true,
    } satisfies InlineCompletionMeta),
  );
  return true;
}

function acceptInlineCompletion(view: EditorView): boolean {
  const current = readInlineCompletionState(view.state);
  if (!current.text || current.anchor == null) {
    return false;
  }
  if (!view.editable) {
    return false;
  }
  const { selection } = view.state;
  if (!selection.empty || selection.from !== current.anchor) {
    clearInlineCompletionSuggestion(view);
    return false;
  }
  const snapshot = collectInlineCompletionSnapshot(view.state);
  if (
    !snapshot ||
    snapshot.anchor !== current.anchor ||
    (current.fingerprint != null &&
      snapshot.fingerprint !== current.fingerprint)
  ) {
    clearInlineCompletionSuggestion(view);
    return false;
  }

  const { text, anchor } = current;
  view.dispatch(
    view.state.tr
      .insertText(text, anchor)
      .setMeta(inlineCompletionPluginKey, {
        clear: true,
      } satisfies InlineCompletionMeta)
      .setMeta(INLINE_COMPLETION_ACCEPT_META, true),
  );
  editorHandlers?.onAccept();
  return true;
}

function buildGhostDecorations(state: EditorState): DecorationSet {
  const current = readInlineCompletionState(state);
  if (!current.text || current.anchor == null) {
    return DecorationSet.empty;
  }
  if (current.anchor < 0 || current.anchor > state.doc.content.size) {
    return DecorationSet.empty;
  }
  const text = current.text;
  const decoration = Decoration.widget(
    current.anchor,
    () => {
      const span = document.createElement("span");
      span.className = INLINE_COMPLETION_CLASS;
      span.textContent = text;
      span.setAttribute("contenteditable", "false");
      span.setAttribute("aria-hidden", "true");
      return span;
    },
    {
      side: 1,
      key: "virelai-inline-completion-ghost",
    },
  );
  return DecorationSet.create(state.doc, [decoration]);
}

function applyPluginState(
  tr: Transaction,
  value: InlineCompletionState,
  oldState: EditorState,
  newState: EditorState,
): InlineCompletionState {
  const meta = tr.getMeta(inlineCompletionPluginKey) as
    | InlineCompletionMeta
    | undefined;
  if (meta) {
    if ("clear" in meta && meta.clear) {
      return EMPTY_STATE;
    }
    if ("text" in meta) {
      return {
        text: meta.text,
        anchor: meta.anchor,
        fingerprint: meta.fingerprint,
      };
    }
  }

  if (!value.text || value.anchor == null) {
    return EMPTY_STATE;
  }

  // Real document edits invalidate the ghost (accept clears via meta first).
  if (tr.docChanged) {
    return EMPTY_STATE;
  }

  // Caret move or non-collapsed selection invalidates.
  if (!newState.selection.empty) {
    return EMPTY_STATE;
  }
  if (!oldState.selection.eq(newState.selection)) {
    return EMPTY_STATE;
  }

  return value;
}

function isUserEditInputType(inputType: string): boolean {
  return (
    inputType.startsWith("insert") ||
    inputType.startsWith("delete") ||
    inputType.startsWith("history")
  );
}

/**
 * Visual-only ghost completion at the caret.
 * Does not insert into the document until the user accepts (Tab).
 */
export const inlineCompletionPlugin = $prose(() => {
  return new Plugin<InlineCompletionState>({
    key: inlineCompletionPluginKey,
    state: {
      init: () => EMPTY_STATE,
      apply: applyPluginState,
    },
    view() {
      return {
        update(view, prevState) {
          const docChanged = !prevState.doc.eq(view.state.doc);
          const selChanged = !prevState.selection.eq(view.state.selection);
          // Caret-only moves cancel auto debounce; typing also moves the caret
          // but is scheduled via beforeinput / handleTextInput instead.
          if (selChanged && !docChanged) {
            editorHandlers?.onCaretMoved();
          }
        },
      };
    },
    props: {
      decorations(state) {
        return buildGhostDecorations(state);
      },
      handleTextInput() {
        editorHandlers?.onUserInput();
        return false;
      },
      handleDOMEvents: {
        beforeinput(_view, event) {
          if (event.isComposing) {
            return false;
          }
          if (isUserEditInputType(event.inputType)) {
            editorHandlers?.onUserInput();
          }
          return false;
        },
        compositionstart(view) {
          clearInlineCompletionSuggestion(view);
          editorHandlers?.onInterrupt();
          return false;
        },
        compositionend() {
          // Composition committed text — start debounce like normal typing.
          editorHandlers?.onUserInput();
          return false;
        },
        blur() {
          editorHandlers?.onInterrupt();
          return false;
        },
      },
      handleKeyDown(view, event) {
        if (isImeCompositionKeyEvent(event)) {
          return false;
        }

        // Manual trigger: Alt+W
        if (
          event.altKey &&
          !event.ctrlKey &&
          !event.metaKey &&
          !event.shiftKey &&
          (event.code === "KeyW" ||
            event.key === "w" ||
            event.key === "W")
        ) {
          if (!getInlineCompletionManualEnabled()) {
            return false;
          }
          if (!invokeInlineCompletionManualHandler(view)) {
            return false;
          }
          event.preventDefault();
          return true;
        }

        if (event.key === "Escape") {
          const current = readInlineCompletionState(view.state);
          const fingerprint = current.fingerprint;
          const hadGhost = Boolean(current.text && current.anchor != null);
          const hadPending = isInlineCompletionRequestPending();
          if (!hadGhost && !hadPending) {
            return false;
          }
          event.preventDefault();
          editorHandlers?.onDismiss(fingerprint);
          return true;
        }

        if (
          event.key === "Tab" &&
          !event.altKey &&
          !event.ctrlKey &&
          !event.metaKey &&
          !event.shiftKey
        ) {
          if (!hasInlineCompletionSuggestion(view.state)) {
            // Preserve Commonmark listItemKeymap SinkListItem, etc.
            return false;
          }
          // Only swallow Tab when accept succeeds; stale ghost clears and
          // returns false so list indent can still run.
          if (!acceptInlineCompletion(view)) {
            return false;
          }
          event.preventDefault();
          return true;
        }

        return false;
      },
    },
  });
});
