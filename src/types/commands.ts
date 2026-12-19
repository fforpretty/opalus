export type PingResponse = {
  ok: boolean;
  message: string;
};

export type DbHealthResponse = {
  ok: boolean;
  db_path: string;
  written_value: string;
  read_value: string;
};

/** Successful restore outcome from `restore_database` (no internal paths). */
export type RestoreReport = {
  applied_prefix_len: number;
  known_migration_count: number;
};

/** Successful encrypted backup export (`export_encrypted_backup`). */
export type EncryptedBackupExportReport = {
  backup_id: string;
  created_at_utc: string;
  size_bytes: number;
  schema_migration_head: string;
  format_version: number;
};

/** Successful encrypted backup import + restore (`import_encrypted_backup`). */
export type EncryptedBackupImportReport = {
  backup_id: string;
  created_at_utc: string;
  schema_migration_head: string;
  format_version: number;
  restore: RestoreReport;
};
