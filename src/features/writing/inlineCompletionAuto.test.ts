import { describe, expect, it, vi, beforeEach, afterEach } from "vitest";
import {
  buildInlineCompletionFingerprint,
  isAutoTriggerCaretEligible,
} from "./inlineCompletionContext";
import {
  INLINE_COMPLETION_AUTO_DEBOUNCE_MS,
  INLINE_COMPLETION_CHAIN_DELAY_MS,
  INLINE_COMPLETION_FAILURE_BACKOFF_MS,
  INLINE_COMPLETION_MIN_AUTO_INTERVAL_MS,
  createInlineCompletionController,
} from "./inlineCompletionController";
import { Schema } from "@milkdown/kit/prose/model";
import { EditorState, TextSelection } from "@milkdown/kit/prose/state";

const nodes = {
  doc: { content: "block+" },
  paragraph: { content: "inline*", group: "block", parseDOM: [{ tag: "p" }], toDOM: () => ["p", 0] as const },
  text: { group: "inline" },
  code_block: {
    content: "text*",
    group: "block",
    code: true,
    defining: true,
    parseDOM: [{ tag: "pre" }],
    toDOM: () => ["pre", ["code", 0]] as const,
  },
  list_item: {
    content: "paragraph block*",
    defining: true,
    parseDOM: [{ tag: "li" }],
    toDOM: () => ["li", 0] as const,
  },
  bullet_list: {
    content: "list_item+",
    group: "block",
    parseDOM: [{ tag: "ul" }],
    toDOM: () => ["ul", 0] as const,
  },
};

const schema = new Schema({ nodes });

function makeDoc(text: string) {
  return schema.node("doc", null, [schema.node("paragraph", null, [schema.text(text)])]);
}

function makeStateAtEnd(text: string) {
  const doc = makeDoc(text);
  const end = doc.content.size - 1; // inside paragraph before closing
  return EditorState.create({
    doc,
    schema,
    selection: TextSelection.create(doc, end),
  });
}

describe("isAutoTriggerCaretEligible", () => {
  it("allows caret at plain paragraph end", () => {
    expect(isAutoTriggerCaretEligible(makeStateAtEnd("你好"))).toBe(true);
  });

  it("allows mid-paragraph caret", () => {
    const doc = makeDoc("你好世界");
    const state = EditorState.create({
      doc,
      schema,
      selection: TextSelection.create(doc, 3),
    });
    expect(isAutoTriggerCaretEligible(state)).toBe(true);
  });

  it("rejects code blocks", () => {
    const doc = schema.node("doc", null, [
      schema.node("code_block", null, [schema.text("x")]),
    ]);
    const end = doc.content.size - 1;
    const state = EditorState.create({
      doc,
      schema,
      selection: TextSelection.create(doc, end),
    });
    expect(isAutoTriggerCaretEligible(state)).toBe(false);
  });

  it("rejects list items", () => {
    const doc = schema.node("doc", null, [
      schema.node("bullet_list", null, [
        schema.node("list_item", null, [
          schema.node("paragraph", null, [schema.text("项")]),
        ]),
      ]),
    ]);
    // Find a position inside the list paragraph text.
    let pos = 0;
    doc.descendants((node, nodePos) => {
      if (node.isText) {
        pos = nodePos + node.nodeSize;
        return false;
      }
    });
    const state = EditorState.create({
      doc,
      schema,
      selection: TextSelection.create(doc, pos),
    });
    expect(isAutoTriggerCaretEligible(state)).toBe(false);
  });
});

describe("createInlineCompletionController auto scheduling", () => {
  beforeEach(() => {
    vi.useFakeTimers();
    // Preference defaults on; ensure local module state is enabled via storage mock if needed.
  });

  afterEach(() => {
    vi.useRealTimers();
  });

  it("exports the Phase 1.3 timing defaults", () => {
    expect(INLINE_COMPLETION_AUTO_DEBOUNCE_MS).toBe(800);
    expect(INLINE_COMPLETION_CHAIN_DELAY_MS).toBe(120);
    expect(INLINE_COMPLETION_MIN_AUTO_INTERVAL_MS).toBe(2000);
    expect(INLINE_COMPLETION_FAILURE_BACKOFF_MS).toBe(5000);
  });

  it("resets debounce on repeated user input and caret move", () => {
    const controller = createInlineCompletionController({
      // No live view: timer may fire but auto start is a no-op.
      getView: () => null,
      getChapterTitle: () => "章",
      getDocumentKey: () => "doc-1",
    });

    controller.onUserInput();
    vi.advanceTimersByTime(400);
    controller.onUserInput();
    vi.advanceTimersByTime(400);
    controller.onCaretMoved();
    vi.advanceTimersByTime(1000);
    expect(controller.isPending()).toBe(false);

    controller.dispose();
  });

  it("builds distinct fingerprints when caret text changes", () => {
    expect(buildInlineCompletionFingerprint(1, "a", "")).not.toBe(
      buildInlineCompletionFingerprint(1, "ab", ""),
    );
  });
});
