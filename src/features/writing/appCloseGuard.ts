import { hideMainWindowToTray } from "../tray/appTray";
import { getMinimizeOnClose } from "../../preferences/minimizeOnCloseStore";
import {
  isEditorDirty,
  isLeaveBusy,
  isLeavePromptOpen,
  requestAppClose,
} from "./editorSession";

type UnlistenFn = () => void;

type CloseRequestedEventLike = {
  preventDefault: () => void;
};

type AppWindowLike = {
  onCloseRequested: (
    handler: (event: CloseRequestedEventLike) => void | Promise<void>,
  ) => Promise<UnlistenFn>;
  destroy: () => Promise<void>;
};

let installGeneration = 0;
let forceCloseApproved = false;

function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" &&
    ("__TAURI_INTERNALS__" in window || "__TAURI__" in window)
  );
}

/**
 * Register a single Tauri close-requested guard at the app root.
 * Safe no-op outside Tauri. Cleanup unlisten for StrictMode remounts.
 */
export function installAppCloseGuard(): () => void {
  const generation = ++installGeneration;
  let cancelled = false;
  let unlisten: UnlistenFn | null = null;

  void (async () => {
    if (!isTauriRuntime()) {
      return;
    }

    try {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      if (cancelled || generation !== installGeneration) {
        return;
      }

      const appWindow = getCurrentWindow() as unknown as AppWindowLike;
      unlisten = await appWindow.onCloseRequested(async (event) => {
        await handleCloseRequested(
          event,
          () => appWindow.destroy(),
          () => hideMainWindowToTray(),
        );
      });

      if (cancelled || generation !== installGeneration) {
        unlisten();
        unlisten = null;
      }
    } catch {
      // Browser / incomplete Tauri bridge — ignore.
    }
  })();

  return () => {
    cancelled = true;
    if (generation === installGeneration) {
      unlisten?.();
      unlisten = null;
    }
  };
}

/** Test seam for close-requested decision + destroy/hide-to-tray side effects. */
export async function handleCloseRequested(
  event: CloseRequestedEventLike,
  destroyWindow: () => Promise<void>,
  hideToTray: () => Promise<void> = async () => undefined,
): Promise<void> {
  if (forceCloseApproved) {
    return;
  }

  // Do not tear down while another leave/quit prompt or flush is in flight.
  if (isLeaveBusy() || isLeavePromptOpen()) {
    event.preventDefault();
    return;
  }

  const hideInstead = getMinimizeOnClose();

  if (!isEditorDirty()) {
    if (hideInstead) {
      event.preventDefault();
      await hideToTray();
    }
    return;
  }

  event.preventDefault();

  const allowed = await requestAppClose();
  if (!allowed) {
    return;
  }

  if (hideInstead) {
    await hideToTray();
    return;
  }

  forceCloseApproved = true;
  try {
    await destroyWindow();
  } catch {
    forceCloseApproved = false;
  }
}

/** Explicit quit (Settings → About / tray Exit). Bypasses close-to-tray. */
export async function requestForceQuit(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  forceCloseApproved = true;
  try {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    await getCurrentWindow().destroy();
  } catch {
    forceCloseApproved = false;
  }
}

/** Test-only reset. */
export function resetAppCloseGuardForTests(): void {
  forceCloseApproved = false;
  installGeneration += 1;
}
