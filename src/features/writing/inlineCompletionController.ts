import type { EditorView } from "@milkdown/kit/prose/view";
import { formatAskAiError } from "../ai/askAiError";
import {
  getInlineCompletionAutoEnabled,
  getInlineCompletionEnabled,
  getInlineCompletionManualEnabled,
} from "../../preferences/inlineCompletionStore";
import {
  aiInlineComplete,
  aiInlineCompleteCancel,
} from "../../services/inlineCompletion";
import { AppError } from "../../services/errors";
import {
  applyInlineCompletionSuggestion,
  clearInlineCompletionSuggestion,
  hasInlineCompletionSuggestion,
} from "./milkdownInlineCompletion";
import {
  collectInlineCompletionSnapshot,
  isAutoTriggerCaretEligible,
  snapshotMatchesView,
  type InlineCompletionSnapshot,
} from "./inlineCompletionContext";

/** Pause after typing / caret settle before an automatic request. */
export const INLINE_COMPLETION_AUTO_DEBOUNCE_MS = 800;
/** After Tab accepts, briefly wait then fetch the next continuation. */
export const INLINE_COMPLETION_CHAIN_DELAY_MS = 120;
/** Minimum gap between automatic requests (manual Alt+W / Tab-chain bypass this). */
export const INLINE_COMPLETION_MIN_AUTO_INTERVAL_MS = 2000;
/** Backoff after a failed automatic request. */
export const INLINE_COMPLETION_FAILURE_BACKOFF_MS = 5000;

export type InlineCompletionControllerDeps = {
  getView: () => EditorView | null;
  getChapterTitle: () => string | undefined;
  /** Current project id for backend story context (Phase 2.2). */
  getProjectId?: () => string | undefined;
  /** Current chapter id for backend story context (Phase 2.2). */
  getChapterId?: () => string | undefined;
  getDocumentKey: () => string;
  onError?: (message: string | null) => void;
  onPendingChange?: (pending: boolean) => void;
};

export type InlineCompletionController = {
  /** Alt+W manual trigger. Returns false when ignored (busy / disabled / bad caret). */
  triggerManual: (view?: EditorView | null) => boolean;
  /** Invalidate in-flight work, clear ghost, cancel debounce. */
  invalidate: () => void;
  /** Caret moved without a doc edit — cancel in-flight; reschedule auto if enabled. */
  onCaretMoved: () => void;
  /** Blur / composition start — cancel timer + in-flight. */
  onInterrupt: () => void;
  /** Real user typing/deletion — reset suppress and start debounce. */
  onUserInput: () => void;
  /** Esc dismissed a ghost (or cancelled pending) for this fingerprint. */
  onDismiss: (fingerprint: string | null) => void;
  /** Tab accepted the full ghost — immediately request the next continuation. */
  onAccept: () => void;
  dispose: () => void;
  isPending: () => boolean;
};

type PendingRequest = {
  requestId: string;
  generation: number;
  documentKey: string;
  snapshot: InlineCompletionSnapshot;
  source: "auto" | "manual";
};

let manualHandler: ((view: EditorView) => boolean) | null = null;
let pendingProbe: (() => boolean) | null = null;

/** Used by the PM plugin Alt+W path without closing over React. */
export function registerInlineCompletionManualHandler(
  handler: ((view: EditorView) => boolean) | null,
): () => void {
  manualHandler = handler;
  return () => {
    if (manualHandler === handler) {
      manualHandler = null;
    }
  };
}

export function invokeInlineCompletionManualHandler(
  view: EditorView,
): boolean {
  return manualHandler?.(view) ?? false;
}

export function registerInlineCompletionPendingProbe(
  probe: (() => boolean) | null,
): () => void {
  pendingProbe = probe;
  return () => {
    if (pendingProbe === probe) {
      pendingProbe = null;
    }
  };
}

export function isInlineCompletionRequestPending(): boolean {
  return pendingProbe?.() ?? false;
}

export function createInlineCompletionController(
  deps: InlineCompletionControllerDeps,
): InlineCompletionController {
  let generation = 0;
  let pendingRequest: PendingRequest | null = null;
  let disposed = false;
  let debounceTimer: ReturnType<typeof setTimeout> | null = null;
  /** After Esc, block auto for this fingerprint until the user edits. */
  let suppressedFingerprint: string | null = null;
  /** Last fingerprint we already auto-requested (success or fail). */
  let lastAutoAttemptFingerprint: string | null = null;
  /** Full Tab accept blocks auto until the next real user input when auto is off. */
  let blockAutoUntilUserInput = false;
  let lastAutoRequestAt = 0;
  let failureBackoffUntil = 0;

  function getPending(): PendingRequest | null {
    return pendingRequest;
  }

  function setPending(next: PendingRequest | null) {
    pendingRequest = next;
    deps.onPendingChange?.(next !== null);
  }

  function bumpGeneration(): number {
    generation += 1;
    return generation;
  }

  function clearDebounceTimer(): void {
    if (debounceTimer !== null) {
      clearTimeout(debounceTimer);
      debounceTimer = null;
    }
  }

  function cancelInFlight(): void {
    bumpGeneration();
    const active = getPending();
    setPending(null);
    if (active) {
      void aiInlineCompleteCancel(active.requestId).catch(() => undefined);
    }
  }

  function scheduleAutoDebounce(): void {
    if (disposed || !getInlineCompletionAutoEnabled()) {
      return;
    }
    clearDebounceTimer();
    debounceTimer = setTimeout(() => {
      debounceTimer = null;
      void tryAutoTrigger();
    }, INLINE_COMPLETION_AUTO_DEBOUNCE_MS);
  }

  function invalidate(): void {
    clearDebounceTimer();
    cancelInFlight();
    const view = deps.getView();
    if (view) {
      clearInlineCompletionSuggestion(view);
    }
    deps.onError?.(null);
  }

  function onCaretMoved(): void {
    clearDebounceTimer();
    cancelInFlight();
    // Full-auto: wherever the caret settles, offer a continuation.
    scheduleAutoDebounce();
  }

  function onInterrupt(): void {
    clearDebounceTimer();
    cancelInFlight();
    const view = deps.getView();
    if (view) {
      clearInlineCompletionSuggestion(view);
    }
  }

  function onDismiss(fingerprint: string | null): void {
    clearDebounceTimer();
    cancelInFlight();
    const view = deps.getView();
    if (view) {
      clearInlineCompletionSuggestion(view);
    }
    if (fingerprint) {
      suppressedFingerprint = fingerprint;
    }
    deps.onError?.(null);
  }

  function scheduleChainAfterAccept(): void {
    if (disposed || !getInlineCompletionEnabled()) {
      return;
    }
    clearDebounceTimer();
    debounceTimer = setTimeout(() => {
      debounceTimer = null;
      tryChainAfterAccept();
    }, INLINE_COMPLETION_CHAIN_DELAY_MS);
  }

  function tryChainAfterAccept(): void {
    const view = deps.getView();
    if (!view || disposed || getPending()) {
      return;
    }
    if (!view.editable || view.composing) {
      return;
    }
    if (hasInlineCompletionSuggestion(view.state)) {
      return;
    }
    // Prefer the auto path when enabled (silent failures, caret gates).
    if (getInlineCompletionAutoEnabled() && canStartAuto(view)) {
      startRequest(view, "auto");
      return;
    }
    // Manual-only (or auto gate miss): still continue the next segment after Tab.
    if (getInlineCompletionManualEnabled()) {
      startRequest(view, "manual");
    }
  }

  function onAccept(): void {
    clearDebounceTimer();
    // Accept clears ghost via plugin; in-flight should already be idle.
    cancelInFlight();
    deps.onError?.(null);

    if (!getInlineCompletionEnabled()) {
      blockAutoUntilUserInput = true;
      return;
    }

    // Cursor-style: Tab inserts this ghost, then immediately ask for the next one.
    blockAutoUntilUserInput = false;
    lastAutoAttemptFingerprint = null;
    lastAutoRequestAt = 0;
    scheduleChainAfterAccept();
  }

  function onUserInput(): void {
    if (disposed) {
      return;
    }
    clearDebounceTimer();
    cancelInFlight();
    suppressedFingerprint = null;
    blockAutoUntilUserInput = false;
    deps.onError?.(null);
    if (!getInlineCompletionAutoEnabled()) {
      return;
    }
    scheduleAutoDebounce();
  }

  function canStartAuto(view: EditorView): boolean {
    if (!getInlineCompletionAutoEnabled() || disposed) {
      return false;
    }
    if (getPending()) {
      return false;
    }
    if (blockAutoUntilUserInput) {
      return false;
    }
    if (view.composing) {
      return false;
    }
    if (!view.editable || !view.hasFocus()) {
      return false;
    }
    if (hasInlineCompletionSuggestion(view.state)) {
      return false;
    }
    if (!isAutoTriggerCaretEligible(view.state)) {
      return false;
    }
    const now = Date.now();
    if (now < failureBackoffUntil) {
      return false;
    }
    if (now - lastAutoRequestAt < INLINE_COMPLETION_MIN_AUTO_INTERVAL_MS) {
      return false;
    }
    const snapshot = collectInlineCompletionSnapshot(view.state);
    if (!snapshot) {
      return false;
    }
    if (
      suppressedFingerprint !== null &&
      snapshot.fingerprint === suppressedFingerprint
    ) {
      return false;
    }
    if (
      lastAutoAttemptFingerprint !== null &&
      snapshot.fingerprint === lastAutoAttemptFingerprint
    ) {
      return false;
    }
    return true;
  }

  function tryAutoTrigger(): void {
    const view = deps.getView();
    if (!view || !canStartAuto(view)) {
      return;
    }
    startRequest(view, "auto");
  }

  function startRequest(
    view: EditorView,
    source: "auto" | "manual",
  ): boolean {
    if (disposed) {
      return false;
    }
    if (source === "auto" && !getInlineCompletionAutoEnabled()) {
      return false;
    }
    if (source === "manual" && !getInlineCompletionManualEnabled()) {
      return false;
    }
    if (getPending()) {
      return false;
    }
    if (view.composing) {
      return false;
    }
    const snapshot = collectInlineCompletionSnapshot(view.state);
    if (!snapshot) {
      return false;
    }

    clearDebounceTimer();
    clearInlineCompletionSuggestion(view);
    deps.onError?.(null);

    const gen = bumpGeneration();
    const requestId = crypto.randomUUID();
    const documentKey = deps.getDocumentKey();
    const chapterTitle = deps.getChapterTitle()?.trim() || null;
    const projectId = deps.getProjectId?.()?.trim() || null;
    const chapterId = deps.getChapterId?.()?.trim() || null;
    const tracked: PendingRequest = {
      requestId,
      generation: gen,
      documentKey,
      snapshot,
      source,
    };
    setPending(tracked);

    if (source === "auto") {
      lastAutoRequestAt = Date.now();
      lastAutoAttemptFingerprint = snapshot.fingerprint;
    }

    void (async () => {
      try {
        const result = await aiInlineComplete({
          prefix: snapshot.prefix,
          suffix: snapshot.suffix,
          paragraph: snapshot.paragraph || null,
          chapterTitle,
          projectId,
          chapterId,
          requestId,
        });

        if (
          disposed ||
          gen !== generation ||
          getPending()?.requestId !== requestId
        ) {
          return;
        }
        if (deps.getDocumentKey() !== documentKey) {
          return;
        }
        const live = deps.getView();
        if (!live || !getInlineCompletionEnabled()) {
          return;
        }
        if (source === "auto" && !getInlineCompletionAutoEnabled()) {
          return;
        }
        if (source === "manual" && !getInlineCompletionManualEnabled()) {
          return;
        }
        if (live.composing) {
          return;
        }
        if (!snapshotMatchesView(live, snapshot)) {
          return;
        }
        if (result.requestId !== requestId) {
          return;
        }
        const text = result.text.trim();
        if (!text) {
          if (source === "auto") {
            failureBackoffUntil = Date.now() + INLINE_COMPLETION_FAILURE_BACKOFF_MS;
          }
          return;
        }
        if (source === "auto") {
          failureBackoffUntil = 0;
        }
        applyInlineCompletionSuggestion(live, text);
      } catch (error) {
        if (
          disposed ||
          gen !== generation ||
          getPending()?.requestId !== requestId
        ) {
          return;
        }
        if (error instanceof AppError && error.code === "AI_CANCELLED") {
          return;
        }
        if (source === "auto") {
          failureBackoffUntil = Date.now() + INLINE_COMPLETION_FAILURE_BACKOFF_MS;
          // Background / Tab-chain misses stay quiet — no red banner.
          return;
        }
        // Soft miss: empty-ish / unusable model payload after Tab-chain as manual.
        if (error instanceof AppError && error.code === "AI_PROTOCOL") {
          return;
        }
        deps.onError?.(formatAskAiError(error));
      } finally {
        if (getPending()?.requestId === requestId) {
          setPending(null);
        }
      }
    })();

    return true;
  }

  function triggerManual(viewArg?: EditorView | null): boolean {
    if (disposed) {
      return false;
    }
    if (!getInlineCompletionManualEnabled()) {
      return false;
    }
    if (getPending()) {
      return false;
    }
    const view = viewArg ?? deps.getView();
    if (!view || !view.editable) {
      return false;
    }
    // Manual wins over a pending auto timer.
    clearDebounceTimer();
    return startRequest(view, "manual");
  }

  return {
    triggerManual,
    invalidate,
    onCaretMoved,
    onInterrupt,
    onUserInput,
    onDismiss,
    onAccept,
    dispose() {
      disposed = true;
      invalidate();
      deps.onPendingChange?.(false);
    },
    isPending() {
      return getPending() !== null;
    },
  };
}
