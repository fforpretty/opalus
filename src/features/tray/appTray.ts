import { getLocale, subscribeLocale, t } from "../../i18n";

/** Must match `tray::TRAY_ID` / menu ids in src-tauri. */
const TRAY_ID = "virelai-main-tray";
const TRAY_SHOW_ID = "tray-show";
const TRAY_QUIT_ID = "tray-quit";

let localeUnsub: (() => void) | null = null;

function isTauriRuntime(): boolean {
  return (
    typeof window !== "undefined" &&
    ("__TAURI_INTERNALS__" in window || "__TAURI__" in window)
  );
}

export async function restoreMainWindowFromTray(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  try {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    const win = getCurrentWindow();
    await win.show();
    await win.unminimize();
    await win.setFocus();
  } catch {
    // Browser / incomplete Tauri bridge — ignore.
  }
}

async function applyLocalizedTrayMenu(
  tray: import("@tauri-apps/api/tray").TrayIcon,
): Promise<void> {
  const { Menu, MenuItem } = await import("@tauri-apps/api/menu");
  const locale = getLocale();
  // Keep the same item ids so Rust `on_menu_event` handlers still run.
  const showItem = await MenuItem.new({
    id: TRAY_SHOW_ID,
    text: t("tray.menu.show", locale),
  });
  const quitItem = await MenuItem.new({
    id: TRAY_QUIT_ID,
    text: t("tray.menu.quit", locale),
  });
  await tray.setMenu(await Menu.new({ items: [showItem, quitItem] }));
}

function watchLocaleForTrayMenu(): void {
  if (localeUnsub) {
    return;
  }
  localeUnsub = subscribeLocale(() => {
    void (async () => {
      if (!isTauriRuntime()) {
        return;
      }
      try {
        const { TrayIcon } = await import("@tauri-apps/api/tray");
        const existing = await TrayIcon.getById(TRAY_ID);
        if (existing) {
          await applyLocalizedTrayMenu(existing);
        }
      } catch {
        // ignore
      }
    })();
  });
}

/**
 * Show the Rust-created tray icon (close-to-tray mode) and localize its menu.
 */
export async function ensureAppTray(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  try {
    const { TrayIcon } = await import("@tauri-apps/api/tray");
    const existing = await TrayIcon.getById(TRAY_ID);
    if (existing) {
      await existing.setVisible(true);
      await applyLocalizedTrayMenu(existing);
      watchLocaleForTrayMenu();
    }
  } catch {
    // ignore
  }
}

/** Hide the tray when close-to-tray is turned off. */
export async function hideAppTray(): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }
  try {
    const { TrayIcon } = await import("@tauri-apps/api/tray");
    const existing = await TrayIcon.getById(TRAY_ID);
    if (existing) {
      await existing.setVisible(false);
    }
  } catch {
    // ignore
  }
}

/** Hide the main window into the tray (taskbar entry goes away). */
export async function hideMainWindowToTray(): Promise<void> {
  await ensureAppTray();
  if (!isTauriRuntime()) {
    return;
  }
  try {
    const { getCurrentWindow } = await import("@tauri-apps/api/window");
    await getCurrentWindow().hide();
  } catch {
    // ignore
  }
}

/** Test-only reset. */
export function resetAppTrayForTests(): void {
  localeUnsub?.();
  localeUnsub = null;
}
