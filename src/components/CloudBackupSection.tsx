import { useCallback, useEffect, useState } from "react";
import { BackupPasswordDialog } from "./BackupPasswordDialog";
import { ConfirmDialog } from "./ConfirmDialog";
import { useLocale, useT, type MessageKey } from "../i18n";
import { AppError } from "../services/errors";
import {
  cloudBackupCancel,
  cloudBackupConnectGoogle,
  cloudBackupCreate,
  cloudBackupDelete,
  cloudBackupDisconnectGoogle,
  cloudBackupList,
  cloudBackupProgress,
  cloudBackupRestore,
  cloudBackupStatus,
  type CloudBackupStatus,
  type CloudRemoteBackup,
} from "../services/cloudBackup";
import { formatRestoreSuccess } from "../pages/settingsDataOps";

type Props = {
  busy: boolean;
  onBusyChange: (busy: boolean) => void;
  onRestoreSucceeded: () => void;
};

const CLOUD_ERROR_KEYS: Record<string, MessageKey> = {
  ACCOUNT_REQUIRED: "errors.cloudBackup.accountRequired",
  GOOGLE_NOT_CONFIGURED: "errors.cloudBackup.googleNotConfigured",
  GOOGLE_AUTH_REQUIRED: "errors.cloudBackup.googleAuthRequired",
  GOOGLE_AUTH_EXPIRED: "errors.cloudBackup.googleAuthExpired",
  GOOGLE_AUTH_REVOKED: "errors.cloudBackup.googleAuthRevoked",
  GOOGLE_OAUTH_CANCELLED: "errors.cloudBackup.googleOauthCancelled",
  GOOGLE_DRIVE_PERMISSION_DENIED: "errors.cloudBackup.permissionDenied",
  GOOGLE_DRIVE_QUOTA_EXCEEDED: "errors.cloudBackup.quotaExceeded",
  GOOGLE_DRIVE_NOT_FOUND: "errors.cloudBackup.notFound",
  GOOGLE_DRIVE_NETWORK_ERROR: "errors.cloudBackup.network",
  GOOGLE_DRIVE_UPLOAD_FAILED: "errors.cloudBackup.uploadFailed",
  GOOGLE_DRIVE_DOWNLOAD_FAILED: "errors.cloudBackup.downloadFailed",
  CLOUD_BACKUP_INVALID: "errors.cloudBackup.invalid",
  CREDENTIAL_UNAVAILABLE: "errors.cloudBackup.keyringUnavailable",
  BACKUP_DECRYPT_FAILED: "errors.encryptedBackup.decryptFailed",
  BACKUP_PACKAGE_INVALID: "errors.encryptedBackup.packageInvalid",
};

function formatCloudBackupWhen(iso: string, locale: string): string {
  const ms = Date.parse(iso);
  if (Number.isNaN(ms)) {
    return iso;
  }
  return new Intl.DateTimeFormat(locale === "zh-Hans" ? "zh-CN" : "en-US", {
    dateStyle: "medium",
    timeStyle: "short",
  }).format(ms);
}

function formatSizeMb(bytes: number): string {
  return (bytes / (1024 * 1024)).toFixed(2);
}

export function CloudBackupSection({
  busy,
  onBusyChange,
  onRestoreSucceeded,
}: Props) {
  const t = useT();
  const { locale } = useLocale();
  const [status, setStatus] = useState<CloudBackupStatus | null>(null);
  const [items, setItems] = useState<CloudRemoteBackup[]>([]);
  const [message, setMessage] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [progressLabel, setProgressLabel] = useState<string | null>(null);
  const [createPasswordOpen, setCreatePasswordOpen] = useState(false);
  const [passwordError, setPasswordError] = useState<string | null>(null);
  const [restoreTarget, setRestoreTarget] = useState<CloudRemoteBackup | null>(
    null,
  );
  const [restorePasswordOpen, setRestorePasswordOpen] = useState(false);
  const [restorePending, setRestorePending] = useState<{
    remote: CloudRemoteBackup;
    password: string;
  } | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<CloudRemoteBackup | null>(
    null,
  );
  const [disconnectConfirm, setDisconnectConfirm] = useState(false);

  const formatCloudError = useCallback(
    (err: unknown) => {
      if (err instanceof AppError) {
        const key = CLOUD_ERROR_KEYS[err.code];
        if (key) {
          return t(key);
        }
        if (
          (err.code === "VALIDATION" || err.code === "IO") &&
          err.message.trim().length > 0
        ) {
          return err.message;
        }
      }
      return t("errors.generic");
    },
    [t],
  );

  const refresh = useCallback(async () => {
    const next = await cloudBackupStatus();
    setStatus(next);
    if (next.account_signed_in && next.google_connected) {
      const list = await cloudBackupList();
      setItems(list);
    } else {
      setItems([]);
    }
  }, []);

  useEffect(() => {
    let cancelled = false;
    void refresh().catch((err) => {
      if (!cancelled) {
        setError(formatCloudError(err));
      }
    });
    return () => {
      cancelled = true;
    };
  }, [refresh, formatCloudError]);

  useEffect(() => {
    if (!busy) {
      setProgressLabel(null);
      return;
    }
    const timer = window.setInterval(() => {
      void cloudBackupProgress()
        .then((p) => {
          if (!p.active) {
            return;
          }
          if (p.total_bytes > 0) {
            const pct = Math.min(
              100,
              Math.round((p.done_bytes / p.total_bytes) * 100),
            );
            setProgressLabel(`${p.message || p.phase} (${pct}%)`);
          } else {
            setProgressLabel(p.message || p.phase);
          }
        })
        .catch(() => undefined);
    }, 500);
    return () => window.clearInterval(timer);
  }, [busy]);

  async function handleConnect() {
    if (busy) {
      return;
    }
    onBusyChange(true);
    setError(null);
    setMessage(null);
    setProgressLabel(t("settings.data.cloud.connecting"));
    try {
      const next = await cloudBackupConnectGoogle();
      setStatus(next);
      if (next.google_connected) {
        setItems(await cloudBackupList());
      }
    } catch (err) {
      setError(formatCloudError(err));
      try {
        const next = await cloudBackupStatus();
        setStatus(next);
        if (next.google_connected) {
          setItems(await cloudBackupList());
        }
      } catch {
        // Keep the original connect error.
      }
    } finally {
      onBusyChange(false);
    }
  }

  function handleCancelBusy() {
    void cloudBackupCancel().catch(() => undefined);
  }

  async function handleDisconnect() {
    if (busy) {
      return;
    }
    onBusyChange(true);
    setError(null);
    setMessage(null);
    try {
      const next = await cloudBackupDisconnectGoogle();
      setStatus(next);
      setItems([]);
      setDisconnectConfirm(false);
    } catch (err) {
      setError(formatCloudError(err));
    } finally {
      onBusyChange(false);
    }
  }

  async function submitCreatePassword(password: string) {
    if (busy) {
      return;
    }
    onBusyChange(true);
    setPasswordError(null);
    setError(null);
    try {
      const report = await cloudBackupCreate(password);
      setCreatePasswordOpen(false);
      setMessage(
        t("settings.data.cloud.createSuccess", {
          sizeMb: formatSizeMb(report.size_bytes),
        }),
      );
      setItems(await cloudBackupList());
    } catch (err) {
      setPasswordError(formatCloudError(err));
    } finally {
      onBusyChange(false);
    }
  }

  function submitRestorePassword(password: string) {
    if (busy || restoreTarget == null) {
      return;
    }
    setRestorePasswordOpen(false);
    setPasswordError(null);
    setRestorePending({ remote: restoreTarget, password });
  }

  async function confirmRestore() {
    if (busy || restorePending == null) {
      return;
    }
    onBusyChange(true);
    setError(null);
    try {
      const report = await cloudBackupRestore(
        restorePending.remote.id,
        restorePending.password,
      );
      setRestorePending(null);
      setRestoreTarget(null);
      onRestoreSucceeded();
      setMessage(formatRestoreSuccess(report.restore, locale));
    } catch (err) {
      setError(formatCloudError(err));
      setRestorePending(null);
    } finally {
      onBusyChange(false);
    }
  }

  async function confirmDelete() {
    if (busy || deleteTarget == null) {
      return;
    }
    onBusyChange(true);
    setError(null);
    try {
      await cloudBackupDelete(deleteTarget.id);
      setDeleteTarget(null);
      setItems(await cloudBackupList());
      setMessage(t("settings.data.cloud.deleteSuccess"));
    } catch (err) {
      setError(formatCloudError(err));
    } finally {
      onBusyChange(false);
    }
  }

  if (status == null) {
    return (
      <div className="settings-subsection cloud-backup">
        <h3 className="settings-subsection__title">
          {t("settings.data.cloud.sectionTitle")}
        </h3>
        <div className="settings-stack">
          <div className="settings-row">
            <div className="settings-row__copy">
              <p className="status">{t("settings.data.cloud.loading")}</p>
            </div>
          </div>
        </div>
      </div>
    );
  }

  const gateHint = !status.account_signed_in
    ? t("settings.data.cloud.signInRequired")
    : !status.google_configured
      ? t("settings.data.cloud.notConfigured")
      : null;

  const showList =
    status.account_signed_in &&
    status.google_configured &&
    status.google_connected;

  const showFeedback =
    progressLabel != null || message != null || error != null;

  return (
    <div className="settings-subsection cloud-backup">
      <h3 className="settings-subsection__title">
        {t("settings.data.cloud.sectionTitle")}
      </h3>
      <div className="settings-stack">
        <div className="settings-row">
          <div className="settings-row__copy">
            <p className="settings-row__label">
              {t("settings.data.cloud.rowLabel")}
            </p>
            <p className="settings-row__hint">
              {t("settings.data.cloud.sectionNote")}
            </p>
            {gateHint ? (
              <p className="settings-row__hint">{gateHint}</p>
            ) : null}
          </div>
          <div className="settings-row__control settings-row__control--actions">
            {status.account_signed_in && status.google_configured ? (
              !status.google_connected ? (
                <>
                  <button
                    type="button"
                    className="button--secondary button--sm"
                    disabled={busy || !status.keyring_available}
                    onClick={() => void handleConnect()}
                  >
                    {busy
                      ? t("settings.data.cloud.connecting")
                      : t("settings.data.cloud.connect")}
                  </button>
                  {busy ? (
                    <button
                      type="button"
                      className="button--ghost button--sm"
                      onClick={handleCancelBusy}
                    >
                      {t("settings.data.cloud.cancel")}
                    </button>
                  ) : null}
                </>
              ) : (
                <>
                  <span className="status-chip" data-status="enabled">
                    {status.google_account_email?.trim()
                      ? status.google_account_email
                      : t("settings.data.cloud.connectedChip")}
                  </span>
                  <button
                    type="button"
                    className="button--secondary button--sm"
                    disabled={busy}
                    onClick={() => {
                      setPasswordError(null);
                      setCreatePasswordOpen(true);
                    }}
                  >
                    {t("settings.data.cloud.create")}
                  </button>
                  <button
                    type="button"
                    className="button--ghost button--sm"
                    disabled={busy}
                    onClick={() => setDisconnectConfirm(true)}
                  >
                    {t("settings.data.cloud.disconnect")}
                  </button>
                  {busy ? (
                    <button
                      type="button"
                      className="button--ghost button--sm"
                      onClick={handleCancelBusy}
                    >
                      {t("settings.data.cloud.cancel")}
                    </button>
                  ) : null}
                </>
              )
            ) : null}
          </div>
        </div>

        {showList && items.length === 0 ? (
          <div className="settings-row">
            <div className="settings-row__copy">
              <p className="settings-row__label">
                {t("settings.data.cloud.backupsLabel")}
              </p>
              <p className="settings-row__hint">
                {t("settings.data.cloud.emptyList")}
              </p>
            </div>
          </div>
        ) : null}

        {showList
          ? items.map((item) => (
              <div key={item.id} className="settings-row">
                <div className="settings-row__copy">
                  <p className="settings-row__label">
                    {formatCloudBackupWhen(item.created_at_utc, locale)}
                  </p>
                  <p className="settings-row__hint">
                    {t("settings.data.cloud.backupMeta", {
                      sizeMb: formatSizeMb(item.size_bytes),
                    })}
                  </p>
                </div>
                <div className="settings-row__control settings-row__control--actions">
                  <button
                    type="button"
                    className="button--secondary button--sm"
                    disabled={busy}
                    onClick={() => {
                      setRestoreTarget(item);
                      setPasswordError(null);
                      setRestorePasswordOpen(true);
                    }}
                  >
                    {t("settings.data.cloud.restore")}
                  </button>
                  <button
                    type="button"
                    className="button--danger button--sm"
                    disabled={busy}
                    onClick={() => setDeleteTarget(item)}
                  >
                    {t("settings.data.cloud.delete")}
                  </button>
                </div>
              </div>
            ))
          : null}

        {showFeedback ? (
          <div className="settings-row">
            <div className="settings-row__copy">
              {progressLabel ? <p className="status">{progressLabel}</p> : null}
              {message ? (
                <p className="status status--ok">{message}</p>
              ) : null}
              {error ? (
                <p className="status status--error">{error}</p>
              ) : null}
            </div>
          </div>
        ) : null}
      </div>

      {createPasswordOpen ? (
        <BackupPasswordDialog
          mode="export"
          busy={busy}
          errorMessage={passwordError}
          onCancel={() => {
            if (!busy) {
              setCreatePasswordOpen(false);
              setPasswordError(null);
            }
          }}
          onSubmit={(password) => void submitCreatePassword(password)}
        />
      ) : null}

      {restorePasswordOpen && restoreTarget != null ? (
        <BackupPasswordDialog
          mode="import"
          busy={busy}
          errorMessage={passwordError}
          onCancel={() => {
            if (!busy) {
              setRestorePasswordOpen(false);
              setRestoreTarget(null);
              setPasswordError(null);
            }
          }}
          onSubmit={(password) => void submitRestorePassword(password)}
        />
      ) : null}

      {restorePending != null ? (
        <ConfirmDialog
          title={t("settings.data.cloud.restore")}
          message={t("settings.data.cloud.restoreConfirm")}
          confirmLabel={
            busy
              ? t("settings.data.encrypted.importing")
              : t("settings.data.cloud.restore")
          }
          busy={busy}
          danger
          onCancel={() => {
            if (!busy) {
              setRestorePending(null);
            }
          }}
          onConfirm={() => void confirmRestore()}
        />
      ) : null}

      {deleteTarget != null ? (
        <ConfirmDialog
          title={t("settings.data.cloud.deleteTitle")}
          message={t("settings.data.cloud.deleteConfirm")}
          confirmLabel={t("settings.data.cloud.delete")}
          busy={busy}
          danger
          onCancel={() => {
            if (!busy) {
              setDeleteTarget(null);
            }
          }}
          onConfirm={() => void confirmDelete()}
        />
      ) : null}

      {disconnectConfirm ? (
        <ConfirmDialog
          title={t("settings.data.cloud.disconnect")}
          message={t("settings.data.cloud.disconnectConfirm")}
          confirmLabel={t("settings.data.cloud.disconnect")}
          busy={busy}
          danger
          onCancel={() => {
            if (!busy) {
              setDisconnectConfirm(false);
            }
          }}
          onConfirm={() => void handleDisconnect()}
        />
      ) : null}
    </div>
  );
}
