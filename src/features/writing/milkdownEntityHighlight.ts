import type { Node } from "@milkdown/kit/prose/model";
import type { EditorView } from "@milkdown/kit/prose/view";
import { Decoration, DecorationSet } from "@milkdown/kit/prose/view";
import { Plugin, PluginKey, type EditorState } from "@milkdown/kit/prose/state";
import { $prose } from "@milkdown/kit/utils";

export const ENTITY_HIGHLIGHT_CLASS = "milkdown-entity-highlight";

export type EntityHighlightRange = {
  from: number;
  to: number;
};

export type EntityHighlightConfig = {
  enabled: boolean;
  names: readonly string[];
};

type PluginState = {
  enabled: boolean;
  names: string[];
};

export const entityHighlightPluginKey = new PluginKey<PluginState>(
  "virelai-entity-highlight",
);

const CODE_NODE_TYPES = new Set(["code_block", "fence"]);

/** Normalize + dedupe names; drop blanks and single-character noise. */
export function normalizeEntityHighlightNames(
  names: readonly string[],
): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  for (const raw of names) {
    const name = raw.trim();
    if (name.length < 2) {
      continue;
    }
    if (seen.has(name)) {
      continue;
    }
    seen.add(name);
    out.push(name);
  }
  // Longest first so "青石镇码头" wins over "青石镇" when both are linked.
  out.sort((a, b) => b.length - a.length || a.localeCompare(b));
  return out;
}

/**
 * Find non-overlapping name spans in plain text (case-sensitive).
 * Prefer longer names when ranges overlap.
 */
export function collectEntityHighlightRangesInText(
  text: string,
  names: readonly string[],
  basePos: number,
): EntityHighlightRange[] {
  if (!text || names.length === 0) {
    return [];
  }
  const candidates: EntityHighlightRange[] = [];
  for (const name of names) {
    if (!name) {
      continue;
    }
    let idx = 0;
    while (idx <= text.length - name.length) {
      const found = text.indexOf(name, idx);
      if (found < 0) {
        break;
      }
      candidates.push({
        from: basePos + found,
        to: basePos + found + name.length,
      });
      idx = found + 1;
    }
  }
  if (candidates.length === 0) {
    return [];
  }
  candidates.sort(
    (a, b) =>
      a.from - b.from || b.to - b.from - (a.to - a.from) || a.to - b.to,
  );
  const accepted: EntityHighlightRange[] = [];
  let lastTo = -1;
  for (const range of candidates) {
    if (range.from < lastTo) {
      continue;
    }
    accepted.push(range);
    lastTo = range.to;
  }
  return accepted;
}

function nodeHasCodeMark(node: Node): boolean {
  return node.marks.some((mark) => mark.type.name === "code");
}

/** Build visual-only decorations for linked knowledge names in the doc. */
export function buildEntityHighlightDecorations(
  doc: Node,
  names: readonly string[],
): DecorationSet {
  const normalized = normalizeEntityHighlightNames(names);
  if (normalized.length === 0) {
    return DecorationSet.empty;
  }
  const decorations: Decoration[] = [];
  doc.descendants((node, pos) => {
    if (CODE_NODE_TYPES.has(node.type.name)) {
      return false;
    }
    if (!node.isTextblock) {
      return;
    }
    node.forEach((child, offset) => {
      if (!child.isText || !child.text || nodeHasCodeMark(child)) {
        return;
      }
      const ranges = collectEntityHighlightRangesInText(
        child.text,
        normalized,
        pos + 1 + offset,
      );
      for (const range of ranges) {
        decorations.push(
          Decoration.inline(range.from, range.to, {
            class: ENTITY_HIGHLIGHT_CLASS,
            "data-virelai-entity": "1",
          }),
        );
      }
    });
  });
  return DecorationSet.create(doc, decorations);
}

function readConfig(state: EditorState): PluginState {
  return (
    entityHighlightPluginKey.getState(state) ?? {
      enabled: true,
      names: [],
    }
  );
}

/**
 * Visual-only ProseMirror decorations for related-knowledge entry names.
 * Does not insert characters into Markdown export.
 */
export const entityHighlightPlugin = $prose(() => {
  return new Plugin<PluginState>({
    key: entityHighlightPluginKey,
    state: {
      init: () => ({ enabled: true, names: [] }),
      apply(tr, value) {
        const meta = tr.getMeta(entityHighlightPluginKey) as
          | Partial<PluginState>
          | undefined;
        if (!meta) {
          return value;
        }
        return {
          enabled: meta.enabled ?? value.enabled,
          names: meta.names ?? value.names,
        };
      },
    },
    props: {
      decorations(state) {
        const conf = readConfig(state);
        if (!conf.enabled || conf.names.length === 0) {
          return DecorationSet.empty;
        }
        return buildEntityHighlightDecorations(state.doc, conf.names);
      },
    },
  });
});

/** Push enabled/names into the live editor without changing document content. */
export function applyEntityHighlightConfig(
  view: EditorView,
  config: EntityHighlightConfig,
): void {
  const names = normalizeEntityHighlightNames(config.names);
  const current = readConfig(view.state);
  if (
    current.enabled === config.enabled &&
    current.names.length === names.length &&
    current.names.every((name, index) => name === names[index])
  ) {
    return;
  }
  view.dispatch(
    view.state.tr.setMeta(entityHighlightPluginKey, {
      enabled: config.enabled,
      names,
    }),
  );
}
