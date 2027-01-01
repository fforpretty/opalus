import {
  Editor,
  defaultValueCtx,
  editorViewCtx,
  editorViewOptionsCtx,
  rootCtx,
} from "@milkdown/kit/core";
import {
  imageBlockComponent,
  imageBlockConfig,
} from "@milkdown/kit/component/image-block";
import {
  tableBlock,
  tableBlockConfig,
} from "@milkdown/kit/component/table-block";
import { commonmark } from "@milkdown/kit/preset/commonmark";
import {
  createCodeBlockCommand,
  toggleEmphasisCommand,
  toggleLinkCommand,
  toggleStrongCommand,
  updateLinkCommand,
  wrapInHeadingCommand,
  wrapInBulletListCommand,
  wrapInOrderedListCommand,
} from "@milkdown/kit/preset/commonmark";
import { gfm } from "@milkdown/kit/preset/gfm";
import {
  insertTableCommand,
  tableKeymap,
  toggleStrikethroughCommand,
} from "@milkdown/kit/preset/gfm";
import {
  history,
  redoCommand,
  undoCommand,
} from "@milkdown/kit/plugin/history";
import { listener, listenerCtx } from "@milkdown/kit/plugin/listener";
import { upload, uploadConfig } from "@milkdown/kit/plugin/upload";
import { Milkdown, MilkdownProvider, useEditor, useInstance } from "@milkdown/react";
import { redoDepth, undoDepth } from "@milkdown/kit/prose/history";
import { TextSelection } from "@milkdown/kit/prose/state";
import { callCommand, getMarkdown } from "@milkdown/kit/utils";
import { open, save } from "@tauri-apps/plugin-dialog";
import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type MouseEvent as ReactMouseEvent,
} from "react";
import { dialogLayerDepth } from "../../components/dialogLayer";
import type { ContextMenuItem } from "../../components/ContextMenu";
import {
  TextEditContextMenu,
  type TextEditHistoryControls,
  type TextEditMenuExtras,
} from "../../components/TextEditContextMenu";
import type { TextEditCapability } from "../../components/textEditActions";
import { useT } from "../../i18n";
import { VoiceDictationButton } from "../voice/VoiceDictationButton";
import { joinDictationText } from "../voice/useVoiceDictation";
import {
  exportMediaAssetToPath,
  getMediaAssetSummary,
  mimeToImageExtension,
  parseMediaUri,
} from "../../services/mediaAssets";
import {
  getEntityHighlightEnabled,
  subscribeEntityHighlight,
} from "../../preferences/entityHighlightStore";
import {
  getInlineCompletionEnabled,
  subscribeInlineCompletion,
} from "../../preferences/inlineCompletionStore";
import {
  createInlineCompletionController,
  registerInlineCompletionManualHandler,
  registerInlineCompletionPendingProbe,
  type InlineCompletionController,
} from "./inlineCompletionController";
import {
  getFindCaseSensitive,
  setAndPersistFindCaseSensitive,
} from "../../preferences/findCaseSensitiveStore";
import { isImeCompositionKeyEvent } from "../workspaceSaveShortcut";
import { EditorFindReplaceBar } from "./EditorFindReplaceBar";
import { LinkUrlDialog } from "./LinkUrlDialog";
import {
  renderTableBlockButton,
  tableCellEnterPlugin,
  tableDeleteKeyPlugin,
} from "./milkdownTableSupport";
import {
  attachAlwaysShowImageCaptions,
  deleteImageBlockAtDom,
  findImageBlockDom,
  imageBlockCaretPlugin,
  insertImageBlockNode,
  resolveImageBlockAtDom,
} from "./milkdownImageSupport";
import {
  applyEntityHighlightConfig,
  entityHighlightPlugin,
} from "./milkdownEntityHighlight";
import {
  clearInlineCompletionSuggestion,
  inlineCompletionPlugin,
  registerInlineCompletionEditorHandlers,
} from "./milkdownInlineCompletion";
import {
  findLinkAroundSelection,
  selectLinkRange,
} from "./milkdownLinkSupport";
import { openExternalUrl } from "../../services/appData";
import {
  collectTextMatches,
  nextMatchIndex,
  prevMatchIndex,
  type TextRange,
} from "./editorFindReplace";
import {
  resolveEditActivityEnabled,
  resolveEditorCommandsEnabled,
  resolveEditorEditable,
} from "./editorEditableGate";
import { resolveEntityHighlightNavigateTarget } from "./entityHighlightNavigate";
import { matchKnowledgeEntryBySelection } from "./matchKnowledgeEntrySelection";
import {
  createVirelaiUploader,
  resolveMediaDomUrl,
  revokeMediaBlobCacheForProject,
  uploadImageFile,
  uploadImagePath,
} from "./mediaUpload";

export type MilkdownChapterEditorProps = {
  /** Stable per open document; changing this remounts the editor. */
  documentKey: string;
  /** Needed to store/resolve chapter illustrations. */
  projectId: string;
  initialMarkdown: string;
  onMarkdownChange: (markdown: string) => void;
  /**
   * Fires on local typing / IME composition start, before markdown may update.
   * Used to show Unsaved immediately while composing.
   */
  onEditActivity?: () => void;
  /** Fires when IME composition ends; parent can clear optimistic Unsaved if draft unchanged. */
  onCompositionEnd?: () => void;
  disabled?: boolean;
  /** Cursor-like: add the current text selection to Agent chat context. */
  onAddSelectionToChat?: (text: string) => void;
  /** Project knowledge entries for selection → Knowledge jump. */
  knowledgeEntries?: ReadonlyArray<{ id: string; name: string }>;
  onOpenKnowledgeEntry?: (entryId: string) => void;
  /** Related-knowledge entry names to decorate in the body (visual only). */
  linkedEntryNames?: readonly string[];
  /** Current chapter title for inline completion context (optional). */
  chapterTitle?: string;
  /** Current chapter id for backend story context (Phase 2.2). */
  chapterId?: string;
};

type SelectionToolbarState = {
  text: string;
  top: number;
  left: number;
};

/** Line icons for Milkdown image-block (innerHTML; no emoji chrome). */
const IMAGE_BLOCK_CAPTION_ICON = `<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="3" width="18" height="12" rx="1.5"/><path d="M7 19h10"/><path d="M9 22h6"/></svg>`;
const IMAGE_BLOCK_IMAGE_ICON = `<svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="5" width="18" height="14" rx="2"/><circle cx="9" cy="10" r="1.5"/><path d="m21 15-4.5-4.5L9 18"/></svg>`;

function MilkdownInner({
  documentKey,
  projectId,
  initialMarkdown,
  onMarkdownChange,
  onEditActivity,
  onCompositionEnd,
  disabled = false,
  onAddSelectionToChat,
  knowledgeEntries = [],
  onOpenKnowledgeEntry,
  linkedEntryNames = [],
  chapterTitle = "",
  chapterId = "",
}: MilkdownChapterEditorProps) {
  const translate = useT();
  const rootElRef = useRef<HTMLDivElement>(null);
  const initialRef = useRef(initialMarkdown);
  const onChangeRef = useRef(onMarkdownChange);
  const onEditActivityRef = useRef(onEditActivity);
  const onCompositionEndRef = useRef(onCompositionEnd);
  const disabledRef = useRef(disabled);
  const projectIdRef = useRef(projectId);
  projectIdRef.current = projectId;
  const chapterTitleRef = useRef(chapterTitle);
  chapterTitleRef.current = chapterTitle;
  const chapterIdRef = useRef(chapterId);
  chapterIdRef.current = chapterId;
  const documentKeyRef = useRef(documentKey);
  documentKeyRef.current = documentKey;
  const [entityHighlightEnabled, setEntityHighlightEnabled] = useState(() =>
    getEntityHighlightEnabled(),
  );
  const [inlineCompletionEnabled, setInlineCompletionEnabled] = useState(() =>
    getInlineCompletionEnabled(),
  );
  const [completionError, setCompletionError] = useState<string | null>(null);
  const [completionPending, setCompletionPending] = useState(false);
  const inlineCompletionControllerRef = useRef<InlineCompletionController | null>(
    null,
  );
  const [modNavigateArmed, setModNavigateArmed] = useState(false);
  const knowledgeEntriesRef = useRef(knowledgeEntries);
  knowledgeEntriesRef.current = knowledgeEntries;
  const onOpenKnowledgeEntryRef = useRef(onOpenKnowledgeEntry);
  onOpenKnowledgeEntryRef.current = onOpenKnowledgeEntry;
  const [imageBusy, setImageBusy] = useState(false);
  const [imageError, setImageError] = useState<string | null>(null);
  const [selectionToolbar, setSelectionToolbar] =
    useState<SelectionToolbarState | null>(null);
  /** Hide the floating chip while the context menu is open. */
  const contextMenuOpenRef = useRef(false);
  const [contextMenuOpen, setContextMenuOpen] = useState(false);
  const [linkDialog, setLinkDialog] = useState<{
    open: boolean;
    href: string;
    editing: boolean;
  }>({ open: false, href: "https://", editing: false });
  const [findOpen, setFindOpen] = useState(false);
  const [findMode, setFindMode] = useState<"find" | "replace">("find");
  const [findQuery, setFindQuery] = useState("");
  const [replaceWith, setReplaceWith] = useState("");
  const [findCaseSensitive, setFindCaseSensitive] = useState(() =>
    getFindCaseSensitive(),
  );
  const [findMatches, setFindMatches] = useState<TextRange[]>([]);
  const [findMatchIndex, setFindMatchIndex] = useState(-1);
  const [findFocusToken, setFindFocusToken] = useState(0);
  /** Scheme A: false until the first markdownUpdated has been delivered to the parent. */
  const initialAcceptDoneRef = useRef(false);
  const [initialAcceptDone, setInitialAcceptDone] = useState(false);

  onChangeRef.current = onMarkdownChange;
  onEditActivityRef.current = onEditActivity;
  onCompositionEndRef.current = onCompositionEnd;
  disabledRef.current = disabled;

  function isEditableNow(): boolean {
    return resolveEditorEditable({
      disabled: disabledRef.current,
      initialAcceptDone: initialAcceptDoneRef.current,
    });
  }

  function syncViewEditable(
    view: { setProps: (props: { editable: () => boolean }) => void },
  ): void {
    view.setProps({
      editable: () => isEditableNow(),
    });
  }

  /** Complete Scheme A accept while still non-editable, then unlock. */
  function finishInitialAccept(markdown: string, view: {
    setProps: (props: { editable: () => boolean }) => void;
  }): void {
    if (initialAcceptDoneRef.current) {
      return;
    }
    onChangeRef.current(markdown);
    initialAcceptDoneRef.current = true;
    setInitialAcceptDone(true);
    syncViewEditable(view);
  }

  useEffect(() => {
    return () => {
      revokeMediaBlobCacheForProject(projectId);
    };
  }, [projectId, documentKey]);

  useEditor(
    (root) =>
      Editor.make()
        .config((ctx) => {
          ctx.set(rootCtx, root);
          ctx.set(defaultValueCtx, initialRef.current);
          ctx.update(editorViewOptionsCtx, (prev) => ({
            ...prev,
            editable: () => isEditableNow(),
          }));
          ctx.update(tableBlockConfig.key, (prev) => ({
            ...prev,
            // First click places the caret; row/col chrome still uses handles.
            selectCellOnClick: false,
            renderButton: renderTableBlockButton,
          }));
          // Leave the table with Mod-Enter; plain Enter inserts a hard break in-cell.
          ctx.update(tableKeymap.key, (keymap) => ({
            ...keymap,
            ExitTable: {
              shortcuts: ["Mod-Enter"],
            },
          }));
          ctx.update(uploadConfig.key, (prev) => ({
            ...prev,
            uploader: createVirelaiUploader(projectIdRef.current),
            enableHtmlFileUploader: true,
          }));
          ctx.update(imageBlockConfig.key, (prev) => ({
            ...prev,
            imageIcon: IMAGE_BLOCK_IMAGE_ICON,
            captionIcon: IMAGE_BLOCK_CAPTION_ICON,
            uploadButton: translate("writing.imageBlock.upload"),
            confirmButton: translate("writing.imageBlock.confirm"),
            uploadPlaceholderText: translate(
              "writing.imageBlock.uploadPlaceholder",
            ),
            captionPlaceholderText: translate(
              "writing.imageBlock.captionPlaceholder",
            ),
            onUpload: (file) => uploadImageFile(projectIdRef.current, file),
            proxyDomURL: (url) =>
              resolveMediaDomUrl(projectIdRef.current, url),
          }));
          ctx.get(listenerCtx).markdownUpdated((listenerCtxInner, markdown) => {
            // Real edits after hydrate. Also a defense path if a doc change
            // is reported before the Created-effect hydrate runs.
            if (!initialAcceptDoneRef.current) {
              finishInitialAccept(
                markdown,
                listenerCtxInner.get(editorViewCtx),
              );
              return;
            }
            onChangeRef.current(markdown);
          });
        })
        .use(commonmark)
        .use(gfm)
        .use(imageBlockComponent)
        .use(imageBlockCaretPlugin)
        .use(upload)
        .use(tableBlock)
        .use(tableCellEnterPlugin)
        .use(tableDeleteKeyPlugin)
        .use(entityHighlightPlugin)
        .use(inlineCompletionPlugin)
        .use(history)
        .use(listener),
    [documentKey],
  );

  const [loading, get] = useInstance();

  useEffect(() => {
    return subscribeEntityHighlight(setEntityHighlightEnabled);
  }, []);

  useEffect(() => {
    return subscribeInlineCompletion(() => {
      // Manual continuation is always on; keep enabled so ghosts stay usable.
      setInlineCompletionEnabled(true);
    });
  }, []);

  useEffect(() => {
    if (loading) {
      return;
    }
    const editor = get();
    if (!editor) {
      return;
    }
    editor.action((ctx) => {
      applyEntityHighlightConfig(ctx.get(editorViewCtx), {
        enabled: entityHighlightEnabled,
        names: linkedEntryNames,
      });
    });
  }, [loading, get, entityHighlightEnabled, linkedEntryNames]);

  useEffect(() => {
    const controller = createInlineCompletionController({
      getView: () => {
        const editor = get();
        if (!editor || loading) {
          return null;
        }
        let view = null as import("@milkdown/kit/prose/view").EditorView | null;
        editor.action((ctx) => {
          view = ctx.get(editorViewCtx);
        });
        return view;
      },
      getChapterTitle: () => chapterTitleRef.current,
      getProjectId: () => projectIdRef.current,
      getChapterId: () => chapterIdRef.current || undefined,
      getDocumentKey: () => documentKeyRef.current,
      onError: setCompletionError,
      onPendingChange: setCompletionPending,
    });
    inlineCompletionControllerRef.current = controller;
    const unregisterManual = registerInlineCompletionManualHandler((view) =>
      controller.triggerManual(view),
    );
    const unregisterPending = registerInlineCompletionPendingProbe(() =>
      controller.isPending(),
    );
    const unregisterHandlers = registerInlineCompletionEditorHandlers({
      onUserInput: () => controller.onUserInput(),
      onCaretMoved: () => controller.onCaretMoved(),
      onInterrupt: () => controller.onInterrupt(),
      onDismiss: (fingerprint) => controller.onDismiss(fingerprint),
      onAccept: () => controller.onAccept(),
    });
    return () => {
      unregisterManual();
      unregisterPending();
      unregisterHandlers();
      controller.dispose();
      if (inlineCompletionControllerRef.current === controller) {
        inlineCompletionControllerRef.current = null;
      }
    };
  }, [documentKey, loading, get]);

  useEffect(() => {
    if (inlineCompletionEnabled) {
      return;
    }
    inlineCompletionControllerRef.current?.invalidate();
    if (loading) {
      return;
    }
    const editor = get();
    if (!editor) {
      return;
    }
    editor.action((ctx) => {
      clearInlineCompletionSuggestion(ctx.get(editorViewCtx));
    });
  }, [inlineCompletionEnabled, loading, get]);

  // Ctrl/⌘ held: show pointer on entity marks (same chord opens them on click).
  useEffect(() => {
    if (!entityHighlightEnabled || linkedEntryNames.length === 0) {
      setModNavigateArmed(false);
      return;
    }
    function syncMod(event: KeyboardEvent | MouseEvent) {
      setModNavigateArmed(event.ctrlKey || event.metaKey);
    }
    function clearMod() {
      setModNavigateArmed(false);
    }
    window.addEventListener("keydown", syncMod);
    window.addEventListener("keyup", syncMod);
    window.addEventListener("blur", clearMod);
    return () => {
      window.removeEventListener("keydown", syncMod);
      window.removeEventListener("keyup", syncMod);
      window.removeEventListener("blur", clearMod);
    };
  }, [entityHighlightEnabled, linkedEntryNames.length]);

  // Milkdown does not emit markdownUpdated on quiet open (only on doc change).
  // Hydrate from getMarkdown as soon as the instance is Created, then unlock.
  useEffect(() => {
    if (loading) {
      return;
    }
    const editor = get();
    if (!editor) {
      return;
    }
    editor.action((ctx) => {
      const view = ctx.get(editorViewCtx);
      if (!initialAcceptDoneRef.current) {
        const markdown = getMarkdown()(ctx);
        finishInitialAccept(markdown, view);
        return;
      }
      syncViewEditable(view);
    });
  }, [disabled, loading, get, initialAcceptDone]);

  // Caption field is toggle-gated in Milkdown; open it once so writers can find it.
  useEffect(() => {
    if (loading || !initialAcceptDone) {
      return;
    }
    const root = rootElRef.current;
    if (!root) {
      return;
    }
    return attachAlwaysShowImageCaptions(root);
  }, [documentKey, loading, initialAcceptDone]);

  const commandsEnabled = resolveEditorCommandsEnabled({
    disabled,
    loading,
    initialAcceptDone,
  });
  const activityEnabled = resolveEditActivityEnabled({
    disabled,
    initialAcceptDone,
  });

  function runCommand(action: (editor: NonNullable<ReturnType<typeof get>>) => void) {
    if (!commandsEnabled) {
      return;
    }
    const editor = get();
    if (!editor) {
      return;
    }
    action(editor);
  }

  function notifyEditActivity() {
    if (!activityEnabled) {
      return;
    }
    onEditActivityRef.current?.();
  }

  function notifyCompositionEnd() {
    if (!activityEnabled) {
      return;
    }
    onCompositionEndRef.current?.();
  }

  const lockedChrome = disabled || !initialAcceptDone;

  function withEditorView(
    action: (view: {
      state: {
        doc: {
          descendants: (
            f: (node: { isText: boolean; text?: string }, pos: number) => void,
          ) => void;
          textBetween: (from: number, to: number, blockSep?: string) => string;
        };
        selection: { from: number; to: number };
        tr: {
          insertText: (text: string, from: number, to?: number) => unknown;
          setSelection: (sel: unknown) => unknown;
        };
      };
      dispatch: (tr: unknown) => void;
      focus: () => void;
      editable: boolean;
    }) => void,
  ): boolean {
    const editor = get();
    if (!editor || loading) {
      return false;
    }
    let ok = false;
    editor.action((ctx) => {
      action(ctx.get(editorViewCtx) as never);
      ok = true;
    });
    return ok;
  }

  function readDocMatches(
    query: string,
    caseSensitive: boolean,
  ): TextRange[] {
    let matches: TextRange[] = [];
    withEditorView((view) => {
      const nodes: { text: string; pos: number }[] = [];
      view.state.doc.descendants((node, pos) => {
        if (node.isText && node.text) {
          nodes.push({ text: node.text, pos });
        }
      });
      matches = collectTextMatches(nodes, query, { caseSensitive });
    });
    return matches;
  }

  function selectMatch(match: TextRange) {
    withEditorView((view) => {
      const selection = TextSelection.create(view.state.doc as never, match.from, match.to);
      view.dispatch(view.state.tr.setSelection(selection));
      view.focus();
    });
  }

  function refreshFindMatches(
    query: string,
    caseSensitive: boolean,
    preferFrom?: number,
  ): TextRange[] {
    const matches = readDocMatches(query, caseSensitive);
    setFindMatches(matches);
    if (matches.length === 0) {
      setFindMatchIndex(-1);
      return matches;
    }
    let from = preferFrom;
    if (from == null) {
      withEditorView((view) => {
        from = view.state.selection.from;
      });
    }
    const index = nextMatchIndex(matches, from ?? 0);
    setFindMatchIndex(index);
    if (index >= 0) {
      selectMatch(matches[index]!);
    }
    return matches;
  }

  function openFindBar(mode: "find" | "replace", seedQuery?: string) {
    if (lockedChrome) {
      return;
    }
    let seed = seedQuery ?? "";
    if (!seed) {
      const selected =
        window.getSelection()?.toString().replace(/\u00a0/g, " ").trim() ?? "";
      if (selected.length > 0 && !selected.includes("\n")) {
        seed = selected;
      }
    }
    setFindMode(mode);
    setFindOpen(true);
    setFindFocusToken((token) => token + 1);
    setSelectionToolbar(null);
    if (seed) {
      setFindQuery(seed);
      refreshFindMatches(seed, findCaseSensitive);
    } else if (findQuery) {
      refreshFindMatches(findQuery, findCaseSensitive);
    } else {
      setFindMatches([]);
      setFindMatchIndex(-1);
    }
  }

  function closeFindBar() {
    setFindOpen(false);
  }

  function handleFindNext() {
    if (findMatches.length === 0) {
      refreshFindMatches(findQuery, findCaseSensitive);
      return;
    }
    let from = 0;
    withEditorView((view) => {
      from = view.state.selection.to;
    });
    const index = nextMatchIndex(findMatches, from);
    setFindMatchIndex(index);
    if (index >= 0) {
      selectMatch(findMatches[index]!);
    }
  }

  function handleFindPrev() {
    if (findMatches.length === 0) {
      refreshFindMatches(findQuery, findCaseSensitive);
      return;
    }
    let from = 0;
    withEditorView((view) => {
      from = view.state.selection.from;
    });
    const index = prevMatchIndex(findMatches, from);
    setFindMatchIndex(index);
    if (index >= 0) {
      selectMatch(findMatches[index]!);
    }
  }

  function handleReplaceOne() {
    if (!isEditableNow() || findMatchIndex < 0) {
      return;
    }
    const current = findMatches[findMatchIndex];
    if (!current) {
      return;
    }
    notifyEditActivity();
    withEditorView((view) => {
      if (!view.editable) {
        return;
      }
      const tr = view.state.tr.insertText(replaceWith, current.from, current.to);
      view.dispatch(tr);
      view.focus();
    });
    const nextFrom = current.from + replaceWith.length;
    window.requestAnimationFrame(() => {
      const matches = refreshFindMatches(findQuery, findCaseSensitive, nextFrom);
      if (matches.length === 0) {
        setFindMatchIndex(-1);
      }
    });
  }

  function handleReplaceAll() {
    if (!isEditableNow() || findQuery.length === 0) {
      return;
    }
    const matches = readDocMatches(findQuery, findCaseSensitive);
    if (matches.length === 0) {
      setFindMatches([]);
      setFindMatchIndex(-1);
      return;
    }
    notifyEditActivity();
    withEditorView((view) => {
      if (!view.editable) {
        return;
      }
      let tr = view.state.tr;
      for (let i = matches.length - 1; i >= 0; i -= 1) {
        const match = matches[i]!;
        tr = tr.insertText(replaceWith, match.from, match.to) as typeof tr;
      }
      view.dispatch(tr);
      view.focus();
    });
    window.requestAnimationFrame(() => {
      refreshFindMatches(findQuery, findCaseSensitive);
    });
  }

  function handleContextMenuOpenChange(open: boolean) {
    contextMenuOpenRef.current = open;
    setContextMenuOpen(open);
    if (open) {
      setSelectionToolbar(null);
    }
  }

  const getHistoryControls = useCallback((): TextEditHistoryControls | null => {
    if (!isEditableNow()) {
      return {
        canUndo: false,
        canRedo: false,
        undo: () => undefined,
        redo: () => undefined,
      };
    }
    let canUndo = false;
    let canRedo = false;
    withEditorView((view) => {
      canUndo = undoDepth(view.state as never) > 0;
      canRedo = redoDepth(view.state as never) > 0;
    });
    return {
      canUndo,
      canRedo,
      undo: () => {
        runCommand((editor) =>
          editor.action(callCommand(undoCommand.key)),
        );
      },
      redo: () => {
        runCommand((editor) =>
          editor.action(callCommand(redoCommand.key)),
        );
      },
    };
  }, [loading, get, commandsEnabled]);

  const getExtraContextItems = useCallback(
    (cap: TextEditCapability, event: ReactMouseEvent): TextEditMenuExtras => {
      const imageBlock = findImageBlockDom(event.target);
      const onCaption =
        event.target instanceof Element &&
        Boolean(event.target.closest(".caption-input"));
      // Image chrome: short object menu only (not mixed with text edit clutter).
      if (imageBlock && !onCaption) {
        return {
          exclusive: true,
          items: [
            {
              id: "exportImage",
              label: translate("writing.imageBlock.export"),
              onSelect: () => {
                void (async () => {
                  setImageError(null);
                  const editor = get();
                  if (!editor || loading) {
                    return;
                  }
                  let src = "";
                  let alt = "";
                  editor.action((ctx) => {
                    const view = ctx.get(editorViewCtx);
                    const hit = resolveImageBlockAtDom(view, imageBlock);
                    if (!hit) {
                      return;
                    }
                    src = String(hit.node.attrs.src ?? "");
                    alt = String(hit.node.attrs.alt ?? "");
                  });
                  const mediaId = parseMediaUri(src);
                  if (!mediaId) {
                    setImageError(translate("writing.imageBlock.exportFailed"));
                    return;
                  }
                  try {
                    const summary = await getMediaAssetSummary({
                      projectId: projectIdRef.current,
                      id: mediaId,
                    });
                    const ext = mimeToImageExtension(summary.mime);
                    const base =
                      alt
                        .trim()
                        .replace(/[<>:"/\\|?*]+/g, "_")
                        .replace(/[\x00-\x1f]/g, "_") ||
                      translate("writing.imageBlock.exportDefaultName");
                    const path = await save({
                      title: translate("writing.imageBlock.exportDialogTitle"),
                      filters: [
                        {
                          name: translate("writing.imageBlock.exportFilter"),
                          extensions: [ext],
                        },
                      ],
                      defaultPath: `${base}.${ext}`,
                    });
                    if (path === null) {
                      return;
                    }
                    await exportMediaAssetToPath({
                      projectId: projectIdRef.current,
                      id: mediaId,
                      destinationPath: path,
                    });
                  } catch {
                    setImageError(translate("writing.imageBlock.exportFailed"));
                  }
                })();
              },
            },
            {
              id: "deleteImage",
              label: translate("writing.imageBlock.delete"),
              danger: true,
              disabled: !isEditableNow(),
              onSelect: () => {
                const editor = get();
                if (!editor || loading || !isEditableNow()) {
                  return;
                }
                editor.action((ctx) => {
                  deleteImageBlockAtDom(ctx.get(editorViewCtx), imageBlock);
                });
                notifyEditActivity();
              },
            },
          ],
        };
      }

      const items: ContextMenuItem[] = [
        {
          id: "find",
          label: translate("writing.find.find"),
          onSelect: () => openFindBar("find"),
        },
        {
          id: "replace",
          label: translate("writing.find.replace"),
          disabled: !isEditableNow(),
          onSelect: () => openFindBar("replace"),
        },
      ];

      if (!cap.hasSelection) {
        return items;
      }
      const text =
        window.getSelection()?.toString().replace(/\u00a0/g, " ").trim() ?? "";
      if (text.length < 1) {
        return items;
      }
      const matched = matchKnowledgeEntryBySelection(text, knowledgeEntries);
      if (matched && onOpenKnowledgeEntry) {
        items.push({
          id: "openInKnowledge",
          label: translate("writing.editor.openInKnowledge"),
          separatorBefore: true,
          onSelect: () => {
            onOpenKnowledgeEntry(matched.id);
          },
        });
      }
      if (onAddSelectionToChat) {
        items.push({
          id: "addToChat",
          label: translate("agent.selection.addToChat"),
          separatorBefore: !matched || !onOpenKnowledgeEntry,
          onSelect: () => {
            onAddSelectionToChat(text);
            window.getSelection()?.removeAllRanges();
          },
        });
      }
      return items;
    },
    [
      findCaseSensitive,
      findQuery,
      get,
      knowledgeEntries,
      loading,
      lockedChrome,
      onAddSelectionToChat,
      onOpenKnowledgeEntry,
      translate,
    ],
  );

  useEffect(() => {
    setFindOpen(false);
    setFindQuery("");
    setReplaceWith("");
    setFindMatches([]);
    setFindMatchIndex(-1);
    setCompletionError(null);
  }, [documentKey]);

  useEffect(() => {
    if (lockedChrome) {
      return;
    }
    function onKeyDown(event: KeyboardEvent) {
      if (isImeCompositionKeyEvent(event) || event.defaultPrevented) {
        return;
      }
      if (dialogLayerDepth() > 0) {
        return;
      }
      const mod = event.ctrlKey || event.metaKey;
      if (!mod || event.altKey) {
        return;
      }
      const root = rootElRef.current;
      const active = document.activeElement;
      if (
        root &&
        active &&
        !root.contains(active) &&
        (active instanceof HTMLInputElement ||
          active instanceof HTMLTextAreaElement ||
          (active instanceof HTMLElement && active.isContentEditable))
      ) {
        return;
      }
      const key = event.key.toLowerCase();
      if (key === "f" && !event.shiftKey) {
        event.preventDefault();
        openFindBar(findOpen && findMode === "replace" ? "replace" : "find");
        return;
      }
      if (key === "h" && !event.shiftKey) {
        event.preventDefault();
        openFindBar("replace");
      }
    }
    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [lockedChrome, findOpen, findMode, findCaseSensitive, findQuery]);

  useEffect(() => {
    if (!onAddSelectionToChat || lockedChrome) {
      setSelectionToolbar(null);
      return;
    }

    function hideToolbar() {
      setSelectionToolbar(null);
    }

    function updateToolbar() {
      if (contextMenuOpenRef.current) {
        hideToolbar();
        return;
      }
      const root = rootElRef.current;
      if (!root) {
        hideToolbar();
        return;
      }
      const selection = window.getSelection();
      if (
        !selection ||
        selection.isCollapsed ||
        selection.rangeCount === 0 ||
        !selection.anchorNode ||
        !selection.focusNode ||
        (!root.contains(selection.anchorNode) &&
          !root.contains(selection.focusNode))
      ) {
        hideToolbar();
        return;
      }
      const text = selection.toString().replace(/\u00a0/g, " ").trim();
      if (text.length < 1) {
        hideToolbar();
        return;
      }
      const range = selection.getRangeAt(0);
      // Multi-line selections: bounding box spans full line width. Use the
      // last client rect so the chip sits next to the selection end.
      const clientRects = Array.from(range.getClientRects()).filter(
        (item) => item.width > 0 || item.height > 0,
      );
      const endRect =
        clientRects.length > 0
          ? clientRects[clientRects.length - 1]!
          : range.getBoundingClientRect();
      if (endRect.width === 0 && endRect.height === 0) {
        hideToolbar();
        return;
      }
      const toolbarWidth = 132;
      const top = Math.min(endRect.bottom + 6, window.innerHeight - 44);
      // Prefer sitting under the last selected glyphs, not the block's right edge.
      const preferredLeft = endRect.right - toolbarWidth;
      const left = Math.max(
        8,
        Math.min(preferredLeft, window.innerWidth - toolbarWidth - 8),
      );
      setSelectionToolbar({ text, top, left });
    }

    function onPointerUp() {
      window.requestAnimationFrame(updateToolbar);
    }

    function onKeyUp(event: KeyboardEvent) {
      if (
        event.key === "Shift" ||
        event.key.startsWith("Arrow") ||
        event.key === "Home" ||
        event.key === "End" ||
        event.key === "A"
      ) {
        window.requestAnimationFrame(updateToolbar);
      }
    }

    function onScroll() {
      hideToolbar();
    }

    document.addEventListener("selectionchange", updateToolbar);
    document.addEventListener("pointerup", onPointerUp);
    document.addEventListener("keyup", onKeyUp);
    rootElRef.current?.addEventListener("scroll", onScroll, true);
    return () => {
      document.removeEventListener("selectionchange", updateToolbar);
      document.removeEventListener("pointerup", onPointerUp);
      document.removeEventListener("keyup", onKeyUp);
      rootElRef.current?.removeEventListener("scroll", onScroll, true);
    };
  }, [onAddSelectionToChat, lockedChrome, documentKey]);

  return (
    <TextEditContextMenu
      forceReadOnly={!isEditableNow()}
      getHistory={getHistoryControls}
      getExtraItems={getExtraContextItems}
      onOpenChange={handleContextMenuOpenChange}
    >
      {({ onContextMenu }) => (
    <div
      ref={rootElRef}
      className={`milkdown-chapter ${disabled ? "is-disabled" : ""}${
        !disabled && !initialAcceptDone ? " is-awaiting-accept" : ""
      }`}
      onBeforeInput={notifyEditActivity}
      onCompositionStart={notifyEditActivity}
      onCompositionEnd={notifyCompositionEnd}
      onContextMenu={onContextMenu}
    >
      <div
        className="editor-toolbar"
        role="toolbar"
        aria-label={translate("writing.toolbar.aria")}
      >
        <button
          type="button"
          disabled={!commandsEnabled}
          onClick={() =>
            runCommand((editor) => editor.action(callCommand(wrapInHeadingCommand.key, 1)))
          }
        >
          H1
        </button>
        <button
          type="button"
          disabled={!commandsEnabled}
          onClick={() =>
            runCommand((editor) => editor.action(callCommand(wrapInHeadingCommand.key, 2)))
          }
        >
          H2
        </button>
        <button
          type="button"
          disabled={!commandsEnabled}
          onClick={() =>
            runCommand((editor) => editor.action(callCommand(wrapInHeadingCommand.key, 3)))
          }
        >
          H3
        </button>
        <span className="editor-toolbar__sep" />
        <button
          type="button"
          disabled={!commandsEnabled}
          onClick={() =>
            runCommand((editor) => editor.action(callCommand(toggleStrongCommand.key)))
          }
        >
          {translate("writing.toolbar.bold")}
        </button>
        <button
          type="button"
          disabled={!commandsEnabled}
          onClick={() =>
            runCommand((editor) => editor.action(callCommand(toggleEmphasisCommand.key)))
          }
        >
          {translate("writing.toolbar.italic")}
        </button>
        <button
          type="button"
          disabled={!commandsEnabled}
          onClick={() =>
            runCommand((editor) =>
              editor.action(callCommand(toggleStrikethroughCommand.key)),
            )
          }
        >
          {translate("writing.toolbar.strike")}
        </button>
        <span className="editor-toolbar__sep" />
        <button
          type="button"
          disabled={!commandsEnabled}
          onClick={() =>
            runCommand((editor) => editor.action(callCommand(wrapInBulletListCommand.key)))
          }
        >
          {translate("writing.toolbar.bullets")}
        </button>
        <button
          type="button"
          disabled={!commandsEnabled}
          onClick={() =>
            runCommand((editor) =>
              editor.action(callCommand(wrapInOrderedListCommand.key)),
            )
          }
        >
          {translate("writing.toolbar.numbers")}
        </button>
        <button
          type="button"
          disabled={!commandsEnabled}
          title={translate("writing.toolbar.codeHint")}
          onClick={() =>
            runCommand((editor) => editor.action(callCommand(createCodeBlockCommand.key)))
          }
        >
          {translate("writing.toolbar.code")}
        </button>
        <button
          type="button"
          disabled={!commandsEnabled}
          title={translate("writing.toolbar.linkToolbarHint")}
          onClick={() => {
            let href = "https://";
            let editing = false;
            const editor = get();
            if (editor && !loading) {
              editor.action((ctx) => {
                const view = ctx.get(editorViewCtx);
                const hit = findLinkAroundSelection(view);
                if (hit) {
                  selectLinkRange(view, hit);
                  href = hit.href || "https://";
                  editing = true;
                }
              });
            }
            setLinkDialog({ open: true, href, editing });
          }}
        >
          {translate("writing.toolbar.link")}
        </button>
        <button
          type="button"
          disabled={!commandsEnabled}
          title={translate("writing.toolbar.tableHint")}
          onClick={() =>
            runCommand((editor) =>
              editor.action(callCommand(insertTableCommand.key, { row: 3, col: 3 })),
            )
          }
        >
          {translate("writing.toolbar.table")}
        </button>
        <button
          type="button"
          disabled={!commandsEnabled || imageBusy}
          title={translate("writing.toolbar.imageHint")}
          onClick={() => {
            if (!commandsEnabled || imageBusy) {
              return;
            }
            setImageError(null);
            void (async () => {
              try {
                const selected = await open({
                  multiple: true,
                  filters: [
                    {
                      name: translate("writing.toolbar.imageFilter"),
                      extensions: ["png", "jpg", "jpeg", "webp", "gif"],
                    },
                  ],
                });
                if (selected === null) {
                  return;
                }
                const paths = (
                  Array.isArray(selected) ? selected : [selected]
                ).filter(
                  (path): path is string =>
                    typeof path === "string" && path.length > 0,
                );
                if (paths.length === 0) {
                  return;
                }
                setImageBusy(true);
                let inserted = 0;
                for (const path of paths) {
                  try {
                    const { src, alt } = await uploadImagePath(
                      projectIdRef.current,
                      path,
                    );
                    runCommand((editor) => {
                      editor.action((ctx) => {
                        const view = ctx.get(editorViewCtx);
                        const imageBlock = view.state.schema.nodes["image-block"];
                        if (!imageBlock) {
                          return;
                        }
                        insertImageBlockNode(
                          view,
                          imageBlock.create({
                            src,
                            alt,
                            caption: "",
                            ratio: 1,
                          }),
                        );
                      });
                    });
                    inserted += 1;
                  } catch {
                    // Continue remaining files; surface failure if none insert.
                  }
                }
                if (inserted === 0) {
                  setImageError(translate("writing.toolbar.imageFailed"));
                } else {
                  notifyEditActivity();
                }
              } catch {
                setImageError(translate("writing.toolbar.imageFailed"));
              } finally {
                setImageBusy(false);
              }
            })();
          }}
        >
          {translate("writing.toolbar.image")}
        </button>
        <span className="editor-toolbar__sep" />
        <VoiceDictationButton
          className="editor-toolbar__voice"
          disabled={!commandsEnabled}
          onText={(text) => {
            if (!commandsEnabled) {
              return;
            }
            notifyEditActivity();
            withEditorView((view) => {
              if (!view.editable) {
                return;
              }
              const { from, to } = view.state.selection;
              const prevChar =
                from > 0 ? view.state.doc.textBetween(from - 1, from) : "";
              const joined = joinDictationText(prevChar, text);
              const insert = prevChar ? joined.slice(prevChar.length) : joined;
              view.dispatch(view.state.tr.insertText(insert, from, to));
              view.focus();
            });
          }}
          onErrorMessage={(message) => setImageError(message)}
        />
      </div>
      {imageError ? (
        <p className="editor-status editor-status--error" role="alert">
          {imageError}
        </p>
      ) : null}
      {completionError ? (
        <p className="editor-status editor-status--error" role="alert">
          {completionError}
        </p>
      ) : null}
      {completionPending ? (
        <p className="editor-status" aria-live="polite">
          {translate("writing.inlineCompletion.pending")}
        </p>
      ) : null}
      {linkDialog.open ? (
        <LinkUrlDialog
          initialHref={linkDialog.href}
          editing={linkDialog.editing}
          onCancel={() =>
            setLinkDialog({ open: false, href: "https://", editing: false })
          }
          onRemove={() => {
            setLinkDialog({ open: false, href: "https://", editing: false });
            runCommand((editor) => {
              editor.action((ctx) => {
                const view = ctx.get(editorViewCtx);
                const hit = findLinkAroundSelection(view);
                if (hit) {
                  selectLinkRange(view, hit);
                }
              });
              editor.action(callCommand(toggleLinkCommand.key));
            });
            notifyEditActivity();
          }}
          onSubmit={(href) => {
            const editing = linkDialog.editing;
            setLinkDialog({ open: false, href: "https://", editing: false });
            runCommand((editor) => {
              if (editing) {
                editor.action((ctx) => {
                  const view = ctx.get(editorViewCtx);
                  const hit = findLinkAroundSelection(view);
                  if (hit) {
                    selectLinkRange(view, hit);
                  }
                });
                editor.action(callCommand(updateLinkCommand.key, { href }));
                return;
              }
              let insertedAsText = false;
              editor.action((ctx) => {
                const view = ctx.get(editorViewCtx);
                const { from, empty } = view.state.selection;
                const linkType = view.state.schema.marks.link;
                if (empty && linkType) {
                  const tr = view.state.tr
                    .insertText(href, from)
                    .addMark(
                      from,
                      from + href.length,
                      linkType.create({ href, title: null }),
                    );
                  view.dispatch(tr.scrollIntoView());
                  view.focus();
                  insertedAsText = true;
                }
              });
              if (!insertedAsText) {
                editor.action(callCommand(toggleLinkCommand.key, { href }));
              }
            });
            notifyEditActivity();
          }}
        />
      ) : null}
      {findOpen ? (
        <EditorFindReplaceBar
          key={findFocusToken}
          mode={findMode}
          query={findQuery}
          replaceWith={replaceWith}
          caseSensitive={findCaseSensitive}
          matchIndex={findMatchIndex}
          matchCount={findMatches.length}
          replaceEnabled={isEditableNow()}
          onQueryChange={(value) => {
            setFindQuery(value);
            refreshFindMatches(value, findCaseSensitive);
          }}
          onReplaceWithChange={setReplaceWith}
          onCaseSensitiveChange={(value) => {
            setFindCaseSensitive(value);
            setAndPersistFindCaseSensitive(value);
            refreshFindMatches(findQuery, value);
          }}
          onFindNext={handleFindNext}
          onFindPrev={handleFindPrev}
          onReplace={handleReplaceOne}
          onReplaceAll={handleReplaceAll}
          onClose={closeFindBar}
          onShowReplace={() => setFindMode("replace")}
        />
      ) : null}
      <div
        className={
          modNavigateArmed
            ? "milkdown-chapter__surface milkdown-chapter__surface--mod-nav"
            : "milkdown-chapter__surface"
        }
        aria-busy={lockedChrome && !disabled ? true : undefined}
        onMouseMove={(event) => {
          if (!entityHighlightEnabled || linkedEntryNames.length === 0) {
            return;
          }
          const armed = event.ctrlKey || event.metaKey;
          setModNavigateArmed((prev) => (prev === armed ? prev : armed));
        }}
        onClick={(event) => {
          if (!(event.ctrlKey || event.metaKey)) {
            return;
          }
          const openEntry = onOpenKnowledgeEntryRef.current;
          if (openEntry && entityHighlightEnabled) {
            const matched = resolveEntityHighlightNavigateTarget(
              event.target,
              knowledgeEntriesRef.current,
            );
            if (matched) {
              event.preventDefault();
              event.stopPropagation();
              openEntry(matched.id);
              return;
            }
          }
          const target = event.target;
          if (!(target instanceof Element)) {
            return;
          }
          const anchor = target.closest("a[href]");
          if (!(anchor instanceof HTMLAnchorElement)) {
            return;
          }
          const href = anchor.getAttribute("href")?.trim() ?? "";
          if (!href || href.startsWith("#")) {
            return;
          }
          event.preventDefault();
          event.stopPropagation();
          void openExternalUrl(href).catch(() => undefined);
        }}
      >
        <Milkdown />
      </div>
      {selectionToolbar && onAddSelectionToChat && !contextMenuOpen ? (
        <div
          className="editor-selection-toolbar"
          style={{
            top: selectionToolbar.top,
            left: selectionToolbar.left,
          }}
          role="toolbar"
          aria-label={translate("agent.selection.addToChatAria")}
        >
          <button
            type="button"
            className="editor-selection-toolbar__btn"
            onMouseDown={(event) => {
              // Keep the selection while activating the button.
              event.preventDefault();
            }}
            onClick={() => {
              onAddSelectionToChat(selectionToolbar.text);
              setSelectionToolbar(null);
              window.getSelection()?.removeAllRanges();
            }}
          >
            {translate("agent.selection.addToChat")}
          </button>
        </div>
      ) : null}
    </div>
      )}
    </TextEditContextMenu>
  );
}

export function MilkdownChapterEditor(props: MilkdownChapterEditorProps) {
  return (
    <MilkdownProvider key={props.documentKey}>
      <MilkdownInner {...props} />
    </MilkdownProvider>
  );
}
