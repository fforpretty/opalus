import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type MouseEvent as ReactMouseEvent,
  type ReactNode,
} from "react";
import { useT } from "../i18n";
import { ContextMenu, type ContextMenuItem } from "./ContextMenu";
import {
  buildTextEditMenuItems,
  resolveTextEditTarget,
  runTextEditAction,
  type TextEditCapability,
} from "./textEditActions";
import { useContextMenu } from "./useContextMenu";

export type TextEditHistoryControls = {
  canUndo: boolean;
  canRedo: boolean;
  undo: () => void;
  redo: () => void;
};

/** Append to the default edit menu, or replace it entirely (e.g. image actions). */
export type TextEditMenuExtras =
  | ContextMenuItem[]
  | { exclusive: true; items: ContextMenuItem[] };

type TextEditContextMenuProps = {
  /** When true, paste/cut are disabled even if the DOM field looks writable. */
  forceReadOnly?: boolean;
  /** Optional undo/redo shown above cut/copy/paste (evaluated when the menu opens). */
  getHistory?: () => TextEditHistoryControls | null;
  /**
   * Extra items after cut/copy/paste/selectAll (e.g. Add to chat),
   * or an exclusive menu that replaces the default edit items.
   * Built at open time so handlers can capture the current selection / click target.
   */
  getExtraItems?: (
    cap: TextEditCapability,
    event: ReactMouseEvent,
  ) => TextEditMenuExtras;
  onOpenChange?: (open: boolean) => void;
  children: (handlers: {
    onContextMenu: (event: ReactMouseEvent) => void;
    menuOpen: boolean;
  }) => ReactNode;
};

function normalizeExtras(raw: TextEditMenuExtras | undefined): {
  exclusive: boolean;
  items: ContextMenuItem[];
} {
  if (!raw) {
    return { exclusive: false, items: [] };
  }
  if (Array.isArray(raw)) {
    return { exclusive: false, items: raw };
  }
  return { exclusive: true, items: raw.items };
}

/** Drop unavailable actions; keep separators only between remaining groups/items. */
function assembleEnabledMenu(groups: ContextMenuItem[][]): ContextMenuItem[] {
  const result: ContextMenuItem[] = [];
  for (const group of groups) {
    const enabled = group.filter((item) => !item.disabled);
    if (enabled.length === 0) {
      continue;
    }
    enabled.forEach((item, index) => {
      result.push({
        ...item,
        separatorBefore:
          index === 0
            ? result.length > 0
            : Boolean(item.separatorBefore),
      });
    });
  }
  return result;
}

/**
 * Host for cut/copy/paste/selectAll on a text editing surface.
 * Captures the edit target at open time so menu actions still hit the field
 * after the menu steals focus.
 */
export function TextEditContextMenu({
  forceReadOnly = false,
  getHistory,
  getExtraItems,
  onOpenChange,
  children,
}: TextEditContextMenuProps) {
  const t = useT();
  const { open, x, y, openAt, close } = useContextMenu();
  const capRef = useRef<TextEditCapability | null>(null);
  const [items, setItems] = useState<ContextMenuItem[]>([]);
  const onOpenChangeRef = useRef(onOpenChange);
  onOpenChangeRef.current = onOpenChange;

  useEffect(() => {
    onOpenChangeRef.current?.(open);
  }, [open]);

  const onContextMenu = useCallback(
    (event: ReactMouseEvent) => {
      // Always suppress the WebView native menu on wired surfaces.
      event.preventDefault();
      const cap = resolveTextEditTarget(event.target);
      const { exclusive, items: extras } = normalizeExtras(
        getExtraItems?.(cap, event),
      );
      // Allow extras-only menus (e.g. image delete/export) when the click
      // target is not itself a text field.
      if (!cap.kind && extras.length === 0) {
        return;
      }
      if (exclusive) {
        const exclusiveItems = assembleEnabledMenu([extras]);
        if (exclusiveItems.length === 0) {
          return;
        }
        setItems(exclusiveItems);
        openAt(event);
        return;
      }
      // Prefer keeping an existing selection; focus without scrolling.
      if (cap.element && document.activeElement !== cap.element) {
        cap.element.focus({ preventScroll: true });
      }
      capRef.current = cap;
      const history = getHistory?.() ?? null;
      const historyItems: ContextMenuItem[] = history
        ? [
            {
              id: "undo",
              label: t("common.undo"),
              disabled: !history.canUndo || forceReadOnly,
              onSelect: () => history.undo(),
            },
            {
              id: "redo",
              label: t("common.redo"),
              disabled: !history.canRedo || forceReadOnly,
              onSelect: () => history.redo(),
            },
          ]
        : [];
      const built = cap.kind
        ? buildTextEditMenuItems(
            cap,
            {
              cut: t("common.cut"),
              copy: t("common.copy"),
              paste: t("common.paste"),
              selectAll: t("common.selectAll"),
            },
            { forceReadOnly },
          )
        : [];
      const mapped: ContextMenuItem[] = built.map((item) => ({
        id: item.id,
        label: item.label,
        disabled: item.disabled,
        separatorBefore: item.separatorBefore,
        onSelect: () => {
          const current = capRef.current;
          if (!current) {
            return;
          }
          void runTextEditAction(item.id, current);
        },
      }));
      const items = assembleEnabledMenu([historyItems, mapped, extras]);
      if (items.length === 0) {
        return;
      }
      setItems(items);
      openAt(event);
    },
    [forceReadOnly, getExtraItems, getHistory, openAt, t],
  );

  return (
    <>
      {children({ onContextMenu, menuOpen: open })}
      <ContextMenu
        open={open}
        x={x}
        y={y}
        items={items}
        onClose={close}
        ariaLabel={t("common.editMenu")}
      />
    </>
  );
}
