import { invokeCommand } from "./tauri";

export type LocalWhisperStatus = {
  ready: boolean;
  binaryReady: boolean;
  modelReady: boolean;
  modelId: string;
  releaseTag: string;
  binDir: string;
  modelPath: string;
};

export type LocalWhisperProgress = {
  phase: string;
  doneBytes: number;
  totalBytes: number;
  active: boolean;
  error: string | null;
};

const listeners = new Set<() => void>();

export function subscribeLocalWhisperChanged(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function notifyLocalWhisperChanged(): void {
  for (const listener of listeners) {
    listener();
  }
}

export async function getLocalWhisperStatus(): Promise<LocalWhisperStatus> {
  return invokeCommand<LocalWhisperStatus>("get_local_whisper_status");
}

export async function getLocalWhisperProgress(): Promise<LocalWhisperProgress> {
  return invokeCommand<LocalWhisperProgress>("get_local_whisper_progress");
}

/** Kick off background install; does not wait for completion. */
export async function startLocalWhisperInstall(
  force = false,
): Promise<void> {
  await invokeCommand<void>("ensure_local_whisper", { force });
}

export async function waitForLocalWhisperInstall(
  onProgress?: (progress: LocalWhisperProgress) => void,
  pollMs = 250,
  force = false,
): Promise<LocalWhisperStatus> {
  await startLocalWhisperInstall(force);
  for (;;) {
    const progress = await getLocalWhisperProgress();
    onProgress?.(progress);
    if (!progress.active) {
      if (progress.error) {
        throw new Error(progress.error);
      }
      const status = await getLocalWhisperStatus();
      notifyLocalWhisperChanged();
      if (!status.ready) {
        throw new Error("local whisper install finished but runtime is not ready");
      }
      return status;
    }
    await new Promise((resolve) => {
      window.setTimeout(resolve, pollMs);
    });
  }
}
