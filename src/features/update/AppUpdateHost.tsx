import { useEffect, useRef, useState } from "react";
import { useT } from "../../i18n";
import { getUpdateCheckOnStartup } from "../../preferences/updateCheckStore";
import {
  checkForAppUpdate,
  downloadAndInstallAppUpdate,
  isUpdateInstallInFlight,
  type AvailableAppUpdate,
  type UpdateDownloadProgress,
} from "./checkForAppUpdate";
import { UpdateAvailableDialog } from "./UpdateAvailableDialog";
import {
  registerManualUpdateCheck,
  type ManualUpdateCheckResult,
} from "./updateHostBridge";

const STARTUP_DELAY_MS = 2500;

/**
 * Owns startup update check + confirm dialog. Settings uses the bridge for manual checks.
 */
export function AppUpdateHost() {
  const t = useT();
  const [pending, setPending] = useState<AvailableAppUpdate | null>(null);
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<UpdateDownloadProgress | null>(null);
  const [error, setError] = useState<string | null>(null);
  const dismissedThisSession = useRef(false);
  const pendingRef = useRef<AvailableAppUpdate | null>(null);

  useEffect(() => {
    pendingRef.current = pending;
  }, [pending]);

  useEffect(() => {
    return registerManualUpdateCheck(async (): Promise<ManualUpdateCheckResult> => {
      if (isUpdateInstallInFlight() || busy) {
        return "busy";
      }
      if (pendingRef.current) {
        return "available";
      }
      const update = await checkForAppUpdate();
      if (!update) {
        // Distinguishing offline vs up-to-date is not exposed by check(); treat as none.
        return "none";
      }
      dismissedThisSession.current = false;
      setError(null);
      setProgress(null);
      setPending(update);
      return "available";
    });
  }, [busy]);

  useEffect(() => {
    if (!getUpdateCheckOnStartup()) {
      return;
    }
    let cancelled = false;
    const timer = window.setTimeout(() => {
      void (async () => {
        if (cancelled || dismissedThisSession.current || pendingRef.current) {
          return;
        }
        const update = await checkForAppUpdate();
        if (cancelled || !update || dismissedThisSession.current) {
          return;
        }
        setPending(update);
      })();
    }, STARTUP_DELAY_MS);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, []);

  async function handleUpdate() {
    if (!pending || busy) {
      return;
    }
    setBusy(true);
    setError(null);
    setProgress({ downloaded: 0, contentLength: null });
    try {
      await downloadAndInstallAppUpdate(pending, setProgress);
    } catch {
      setError(t("update.dialog.installError"));
      setBusy(false);
      setProgress(null);
    }
  }

  function handleLater() {
    if (busy) {
      return;
    }
    dismissedThisSession.current = true;
    setPending(null);
    setError(null);
    setProgress(null);
  }

  if (!pending) {
    return null;
  }

  return (
    <UpdateAvailableDialog
      update={pending}
      busy={busy}
      progress={progress}
      error={error}
      onLater={handleLater}
      onUpdate={() => void handleUpdate()}
    />
  );
}
