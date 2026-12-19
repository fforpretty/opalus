import { AppError } from "../services/errors";
import type {
  EncryptedBackupExportReport,
  RestoreReport,
} from "../types/commands";
import { getLocale, t, type Locale } from "../i18n";

export function restoreConfirmMessage(locale: Locale = getLocale()): string {
  return t("settings.data.restoreConfirm", locale);
}

export function encryptedRestoreConfirmMessage(
  locale: Locale = getLocale(),
): string {
  return t("settings.data.encrypted.restoreConfirm", locale);
}

/** Which Settings data operation produced the error (drives fixed copy). */
export type DataOpKind =
  | "backup"
  | "restore"
  | "encryptedBackup"
  | "encryptedRestore";

const BACKUP_ERROR_KEYS = {
  VALIDATION: "errors.backup.validation",
  IO: "errors.backup.io",
  DATABASE: "errors.backup.database",
  DATABASE_UNAVAILABLE: "errors.backup.databaseUnavailable",
} as const;

const ENCRYPTED_BACKUP_ERROR_KEYS = {
  VALIDATION: "errors.encryptedBackup.validation",
  IO: "errors.encryptedBackup.io",
  DATABASE: "errors.encryptedBackup.database",
  DATABASE_UNAVAILABLE: "errors.encryptedBackup.databaseUnavailable",
  BACKUP_PACKAGE_INVALID: "errors.encryptedBackup.packageInvalid",
  BACKUP_DECRYPT_FAILED: "errors.encryptedBackup.decryptFailed",
} as const;

const RESTORE_ERROR_KEYS = {
  RESTORE_VALIDATION_FAILED: "errors.restore.validation",
  VALIDATION: "errors.restore.validation",
  RESTORE_ABORTED: "errors.restore.aborted",
  RESTORE_ROLLED_BACK: "errors.restore.rolledBack",
  DATABASE_UNAVAILABLE: "errors.restore.databaseUnavailable",
  IO: "errors.restore.io",
  DATABASE: "errors.restore.database",
  BACKUP_PACKAGE_INVALID: "errors.encryptedBackup.packageInvalid",
  BACKUP_DECRYPT_FAILED: "errors.encryptedBackup.decryptFailed",
} as const;

/** Default Save Dialog filename: opalus-backup-YYYYMMDD-HHmmss.sqlite */
export function defaultBackupFileName(date: Date = new Date()): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  const yyyy = date.getFullYear();
  const mm = pad(date.getMonth() + 1);
  const dd = pad(date.getDate());
  const hh = pad(date.getHours());
  const mi = pad(date.getMinutes());
  const ss = pad(date.getSeconds());
  return `opalus-backup-${yyyy}${mm}${dd}-${hh}${mi}${ss}.sqlite`;
}

/** Default Save Dialog filename for encrypted packages. */
export function defaultEncryptedBackupFileName(date: Date = new Date()): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  const yyyy = date.getFullYear();
  const mm = pad(date.getMonth() + 1);
  const dd = pad(date.getDate());
  const hh = pad(date.getHours());
  const mi = pad(date.getMinutes());
  const ss = pad(date.getSeconds());
  return `opalus-backup-${yyyy}${mm}${dd}-${hh}${mi}${ss}.opbackup`;
}

/**
 * User-facing Backup / Restore errors for Settings.
 *
 * Known data-op codes use fixed localized copy only — never appends
 * `CommandError.message` (paths, temp names, SQLite/IO details).
 * Unknown codes and non-AppError use the safe generic fallback.
 */
export function formatDataOpError(
  error: unknown,
  op: DataOpKind,
  locale: Locale = getLocale(),
): string {
  if (error instanceof AppError) {
    const catalog =
      op === "backup"
        ? BACKUP_ERROR_KEYS
        : op === "encryptedBackup"
          ? ENCRYPTED_BACKUP_ERROR_KEYS
          : RESTORE_ERROR_KEYS;
    const key = catalog[error.code as keyof typeof catalog];
    if (key !== undefined) {
      return t(key, locale);
    }
    return t("errors.generic", locale);
  }
  return t("errors.generic", locale);
}

export function formatRestoreSuccess(
  report: RestoreReport,
  locale: Locale = getLocale(),
): string {
  return t("settings.data.restoreSuccess", locale, {
    applied: report.applied_prefix_len,
    known: report.known_migration_count,
  });
}

export function formatEncryptedBackupSuccess(
  report: EncryptedBackupExportReport,
  locale: Locale = getLocale(),
): string {
  const sizeMb = (report.size_bytes / (1024 * 1024)).toFixed(2);
  return t("settings.data.encrypted.exportSuccess", locale, {
    sizeMb,
    createdAt: report.created_at_utc,
  });
}

/** Whether App should reject leaving Settings during an in-flight restore. */
export function shouldBlockNavigateDuringRestore(
  restoreBusy: boolean,
  targetPage: string,
  activePage: string,
): boolean {
  if (!restoreBusy) {
    return false;
  }
  return targetPage !== activePage;
}
