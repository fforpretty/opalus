import { useCallback, useEffect, useId, useState } from "react";
import { useT } from "../i18n";
import {
  getDictationBackend,
  isDictationBackend,
  setAndPersistDictationBackend,
  subscribeDictationBackend,
  type DictationBackend,
} from "../preferences/dictationBackendStore";
import {
  getLocalWhisperStatus,
  notifyLocalWhisperChanged,
  waitForLocalWhisperInstall,
  type LocalWhisperProgress,
  type LocalWhisperStatus,
} from "../services/localWhisper";

function formatStatus(
  status: LocalWhisperStatus | null,
  t: ReturnType<typeof useT>,
): string {
  if (!status) {
    return t("settings.voice.localStatusUnknown");
  }
  if (status.ready) {
    return t("settings.voice.localStatusReady", {
      model: status.modelId,
      tag: status.releaseTag,
    });
  }
  if (!status.binaryReady && !status.modelReady) {
    return t("settings.voice.localStatusMissingBoth");
  }
  if (!status.binaryReady) {
    return t("settings.voice.localStatusMissingBinary");
  }
  return t("settings.voice.localStatusMissingModel");
}

function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return "0 MiB";
  }
  const mib = bytes / (1024 * 1024);
  if (mib < 10) {
    return `${mib.toFixed(1)} MiB`;
  }
  return `${Math.round(mib)} MiB`;
}

function formatProgressLabel(
  progress: LocalWhisperProgress | null,
  t: ReturnType<typeof useT>,
): { label: string; percent: number | null } {
  if (!progress || !progress.active) {
    return { label: t("settings.voice.localDownloading"), percent: null };
  }
  const percent =
    progress.totalBytes > 0
      ? Math.min(
          100,
          Math.round((progress.doneBytes / progress.totalBytes) * 100),
        )
      : null;
  const downloaded = formatBytes(progress.doneBytes);
  const total = formatBytes(progress.totalBytes);
  switch (progress.phase) {
    case "binary":
      return {
        label:
          percent == null
            ? t("settings.voice.localProgressBinaryIndefinite", { downloaded })
            : t("settings.voice.localProgressBinary", {
                percent,
                downloaded,
                total,
              }),
        percent,
      };
    case "extract":
      return { label: t("settings.voice.localProgressExtract"), percent };
    case "model":
      return {
        label:
          percent == null
            ? t("settings.voice.localProgressModelIndefinite", { downloaded })
            : t("settings.voice.localProgressModel", {
                percent,
                downloaded,
                total,
              }),
        percent,
      };
    default:
      return { label: t("settings.voice.localDownloading"), percent };
  }
}

export function LocalWhisperSettingsSection() {
  const t = useT();
  const selectId = useId();
  const backendHintId = useId();
  const runtimeHintId = useId();
  const [backend, setBackend] = useState<DictationBackend>(() =>
    getDictationBackend(),
  );
  const [status, setStatus] = useState<LocalWhisperStatus | null>(null);
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<LocalWhisperProgress | null>(null);
  const [error, setError] = useState<string | null>(null);

  const refreshStatus = useCallback(async () => {
    try {
      const next = await getLocalWhisperStatus();
      setStatus(next);
      setError(null);
      notifyLocalWhisperChanged();
    } catch {
      setStatus(null);
      setError(t("settings.voice.localStatusFailed"));
    }
  }, [t]);

  useEffect(() => subscribeDictationBackend(setBackend), []);
  useEffect(() => {
    void refreshStatus();
  }, [refreshStatus]);

  const onDownload = async (force = false) => {
    setBusy(true);
    setError(null);
    setProgress({
      phase: "binary",
      doneBytes: 0,
      totalBytes: 0,
      active: true,
      error: null,
    });
    try {
      const next = await waitForLocalWhisperInstall(
        (nextProgress) => {
          setProgress(nextProgress);
        },
        250,
        force,
      );
      setStatus(next);
    } catch {
      setError(t("settings.voice.localDownloadFailed"));
      await refreshStatus();
    } finally {
      setBusy(false);
      setProgress(null);
    }
  };

  const progressView = formatProgressLabel(progress, t);

  return (
    <div className="settings-subsection">
      <h3 className="settings-subsection__title">
        {t("settings.voice.group")}
      </h3>
      <div className="settings-stack">
        <div className="settings-row settings-row--select">
          <div className="settings-row__copy">
            <label className="settings-row__label" htmlFor={selectId}>
              {t("settings.voice.backend")}
            </label>
            <p className="settings-row__hint" id={backendHintId}>
              {t("settings.voice.backendHint")}
            </p>
          </div>
          <div className="settings-row__control">
            <select
              id={selectId}
              aria-describedby={backendHintId}
              value={backend}
              onChange={(event) => {
                const next = event.target.value;
                if (isDictationBackend(next)) {
                  setAndPersistDictationBackend(next);
                }
              }}
            >
              <option value="cloud">{t("settings.voice.backendCloud")}</option>
              <option value="local">{t("settings.voice.backendLocal")}</option>
            </select>
          </div>
        </div>

        {backend === "local" ? (
          <div className="settings-row">
            <div className="settings-row__copy">
              <p className="settings-row__label">
                {t("settings.voice.localRuntime")}
              </p>
              <p className="settings-row__hint" id={runtimeHintId}>
                {busy ? progressView.label : formatStatus(status, t)}
              </p>
              {busy ? (
                <div
                  className="settings-progress"
                  role="progressbar"
                  aria-valuemin={0}
                  aria-valuemax={100}
                  aria-valuenow={progressView.percent ?? undefined}
                  aria-label={progressView.label}
                >
                  <div
                    className={[
                      "settings-progress__bar",
                      progressView.percent == null
                        ? "settings-progress__bar--indeterminate"
                        : "",
                    ]
                      .filter(Boolean)
                      .join(" ")}
                    style={
                      progressView.percent == null
                        ? undefined
                        : { width: `${progressView.percent}%` }
                    }
                  />
                </div>
              ) : (
                <p className="settings-row__hint">
                  {t("settings.voice.localDownloadNote")}
                </p>
              )}
              {error ? (
                <p
                  className="settings-row__hint settings-row__hint--error"
                  role="alert"
                >
                  {error}
                </p>
              ) : null}
            </div>
            <div className="settings-row__control settings-row__control--actions">
              <button
                type="button"
                className="button--secondary button--sm"
                disabled={busy}
                aria-describedby={runtimeHintId}
                onClick={() => {
                  void onDownload(Boolean(status?.ready));
                }}
              >
                {busy
                  ? progressView.percent == null
                    ? t("settings.voice.localDownloading")
                    : t("settings.voice.localDownloadingPercent", {
                        percent: progressView.percent,
                      })
                  : status?.ready
                    ? t("settings.voice.localRedownload")
                    : t("settings.voice.localDownload")}
              </button>
              <button
                type="button"
                className="button--ghost button--sm"
                disabled={busy}
                onClick={() => {
                  void refreshStatus();
                }}
              >
                {t("settings.voice.localRefresh")}
              </button>
            </div>
          </div>
        ) : null}
      </div>
    </div>
  );
}
