import type {
  EncryptedBackupExportReport,
  EncryptedBackupImportReport,
} from "../types/commands";
import { invokeCommand } from "./tauri";

/** Export an encrypted `.opbackup` package to a user-chosen path. */
export function exportEncryptedBackup(
  destinationPath: string,
  password: string,
): Promise<EncryptedBackupExportReport> {
  return invokeCommand<EncryptedBackupExportReport>("export_encrypted_backup", {
    destinationPath,
    password,
  });
}

/** Check that the password authenticates a package without restoring. */
export function verifyEncryptedBackupPassword(
  packagePath: string,
  password: string,
): Promise<void> {
  return invokeCommand<void>("verify_encrypted_backup_password", {
    packagePath,
    password,
  });
}

/** Import an encrypted `.opbackup` and restore via the existing restore path. */
export function importEncryptedBackup(
  packagePath: string,
  password: string,
): Promise<EncryptedBackupImportReport> {
  return invokeCommand<EncryptedBackupImportReport>("import_encrypted_backup", {
    packagePath,
    password,
  });
}
