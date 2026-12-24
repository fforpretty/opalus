import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";

export type AvailableAppUpdate = {
  version: string;
  body: string | null;
  date: string | null;
  /** Underlying plugin update; only call downloadAndInstall once. */
  raw: Update;
};

export type UpdateDownloadProgress = {
  downloaded: number;
  contentLength: number | null;
};

let inFlight = false;

export function isUpdateInstallInFlight(): boolean {
  return inFlight;
}

/**
 * Quiet check. Returns null when up to date, offline, or plugin errors.
 * Does not download.
 */
export async function checkForAppUpdate(): Promise<AvailableAppUpdate | null> {
  if (inFlight) {
    return null;
  }
  try {
    const update = await check();
    if (!update) {
      return null;
    }
    return {
      version: update.version,
      body: update.body ?? null,
      date: update.date ?? null,
      raw: update,
    };
  } catch {
    // Offline, 404, or misconfigured endpoint — silent for startup.
    return null;
  }
}

/**
 * Download, verify signature, install (Windows passive), then relaunch.
 */
export async function downloadAndInstallAppUpdate(
  update: AvailableAppUpdate,
  onProgress?: (progress: UpdateDownloadProgress) => void,
): Promise<void> {
  if (inFlight) {
    throw new Error("update already in progress");
  }
  inFlight = true;
  let downloaded = 0;
  let contentLength: number | null = null;
  try {
    await update.raw.downloadAndInstall((event) => {
      switch (event.event) {
        case "Started":
          contentLength = event.data.contentLength ?? null;
          downloaded = 0;
          onProgress?.({ downloaded, contentLength });
          break;
        case "Progress":
          downloaded += event.data.chunkLength;
          onProgress?.({ downloaded, contentLength });
          break;
        case "Finished":
          onProgress?.({ downloaded, contentLength });
          break;
        default:
          break;
      }
    });
    await relaunch();
  } finally {
    inFlight = false;
  }
}
