import { commandsCtx } from "@milkdown/kit/core";
import type { RenderType } from "@milkdown/kit/component/table-block";
import { insertHardbreakCommand } from "@milkdown/kit/preset/commonmark";
import {
  NodeSelection,
  Plugin,
  PluginKey,
} from "@milkdown/kit/prose/state";
import {
  CellSelection,
  deleteTable,
  TableMap,
} from "@milkdown/kit/prose/tables";
import { $prose } from "@milkdown/kit/utils";

function svgIcon(paths: string): string {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" width="16" height="16" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${paths}</svg>`;
}

/** Compact icons for Milkdown tableBlock handles (HTML → sanitized). */
export function renderTableBlockButton(renderType: RenderType): string {
  switch (renderType) {
    case "add_row":
    case "add_col":
      return svgIcon('<path d="M12 5v14M5 12h14"/>');
    case "delete_row":
    case "delete_col":
      return svgIcon('<path d="M5 12h14"/>');
    case "align_col_left":
      return svgIcon('<path d="M4 6h16M4 12h10M4 18h14"/>');
    case "align_col_center":
      return svgIcon('<path d="M4 6h16M7 12h10M5 18h14"/>');
    case "align_col_right":
      return svgIcon('<path d="M4 6h16M10 12h10M6 18h14"/>');
    case "col_drag_handle":
      return svgIcon('<path d="M8 9h8M8 15h8"/>');
    case "row_drag_handle":
      return svgIcon('<path d="M9 8v8M15 8v8"/>');
    default:
      return "+";
  }
}

function tableNodeFromCellSelection(selection: CellSelection) {
  const $cell = selection.$anchorCell;
  for (let depth = $cell.depth; depth > 0; depth -= 1) {
    const node = $cell.node(depth);
    if (node.type.name === "table") {
      return node;
    }
  }
  return null;
}

/** True when the cell selection covers every cell in its table. */
function cellSelectionCoversWholeTable(selection: CellSelection): boolean {
  if (selection.isRowSelection() && selection.isColSelection()) {
    return true;
  }
  const table = tableNodeFromCellSelection(selection);
  if (!table) {
    return false;
  }
  const map = TableMap.get(table);
  let count = 0;
  selection.forEachCell(() => {
    count += 1;
  });
  return count > 0 && count >= map.width * map.height;
}

/**
 * GFM table cells hold a single paragraph. Milkdown’s default Enter exits the
 * table; map Enter → hard break in-cell, and keep Mod-Enter to leave the table.
 */
export const tableCellEnterPlugin = $prose((ctx) => {
  return new Plugin({
    key: new PluginKey("virelai-table-cell-enter"),
    props: {
      handleKeyDown(view, event) {
        if (event.key !== "Enter") {
          return false;
        }
        if (event.shiftKey || event.altKey || event.ctrlKey || event.metaKey) {
          return false;
        }
        if (event.isComposing) {
          return false;
        }

        const { $from } = view.state.selection;
        let depth = $from.depth;
        let inCell = false;
        while (depth > 0) {
          const name = $from.node(depth).type.name;
          if (name === "table_cell" || name === "table_header") {
            inCell = true;
            break;
          }
          if (name === "table") {
            break;
          }
          depth -= 1;
        }
        if (!inCell) {
          return false;
        }

        return ctx.get(commandsCtx).call(insertHardbreakCommand.key);
      },
    },
  });
});

/**
 * Default table keymap only clears cell contents on Delete/Backspace.
 * When the whole table is selected (full cell box or node selection), remove it.
 */
export const tableDeleteKeyPlugin = $prose(() => {
  return new Plugin({
    key: new PluginKey("virelai-table-delete"),
    props: {
      handleKeyDown(view, event) {
        if (event.key !== "Delete" && event.key !== "Backspace") {
          return false;
        }
        if (event.altKey || event.shiftKey) {
          return false;
        }
        if (event.isComposing) {
          return false;
        }

        const { state, dispatch } = view;
        const { selection } = state;

        if (selection instanceof CellSelection) {
          if (!cellSelectionCoversWholeTable(selection)) {
            return false;
          }
          return deleteTable(state, dispatch);
        }

        if (
          selection instanceof NodeSelection &&
          selection.node.type.name === "table"
        ) {
          dispatch(
            state.tr.delete(selection.from, selection.to).scrollIntoView(),
          );
          return true;
        }

        return false;
      },
    },
  });
});
