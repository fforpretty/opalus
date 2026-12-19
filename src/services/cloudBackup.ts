import { invokeCommand } from "./tauri";

export type CloudBackupStatus = {
  account_signed_in: boolean;
  google_configured: boolean;
  google_connected: boolean;
  google_account_email: string | null;
  keyring_available: boolean;
};

export type CloudRemoteBackup = {
  id: string;
  name: string;
  size_bytes: number;
  created_at_utc: string;
  backup_id: string;
};

export type CreateCloudBackupReport = {
  remote: CloudRemoteBackup;
  local_backup_id: string;
  created_at_utc: string;
  size_bytes: number;
};

export type RestoreCloudBackupReport = {
  remote: CloudRemoteBackup;
  restore: {
    applied_prefix_len: number;
    known_migration_count: number;
  };
  format_version: number;
  schema_migration_head: string;
};

export type CloudBackupProgress = {
  phase: string;
  done_bytes: number;
  total_bytes: number;
  active: boolean;
  message: string;
};

export function cloudBackupStatus(): Promise<CloudBackupStatus> {
  return invokeCommand<CloudBackupStatus>("cloud_backup_status");
}

export function cloudBackupConnectGoogle(): Promise<CloudBackupStatus> {
  return invokeCommand<CloudBackupStatus>("cloud_backup_connect_google");
}

export function cloudBackupDisconnectGoogle(): Promise<CloudBackupStatus> {
  return invokeCommand<CloudBackupStatus>("cloud_backup_disconnect_google");
}

export function cloudBackupList(): Promise<CloudRemoteBackup[]> {
  return invokeCommand<CloudRemoteBackup[]>("cloud_backup_list");
}

export function cloudBackupCreate(
  password: string,
): Promise<CreateCloudBackupReport> {
  return invokeCommand<CreateCloudBackupReport>("cloud_backup_create", {
    password,
  });
}

export function cloudBackupDelete(remoteId: string): Promise<void> {
  return invokeCommand<void>("cloud_backup_delete", { remoteId });
}

export function cloudBackupRestore(
  remoteId: string,
  password: string,
): Promise<RestoreCloudBackupReport> {
  return invokeCommand<RestoreCloudBackupReport>("cloud_backup_restore", {
    remoteId,
    password,
  });
}

export function cloudBackupProgress(): Promise<CloudBackupProgress> {
  return invokeCommand<CloudBackupProgress>("cloud_backup_progress");
}

export function cloudBackupCancel(): Promise<void> {
  return invokeCommand<void>("cloud_backup_cancel");
}
