import { invokeCommand } from "./tauri";

export type AppDataInfo = {
  app_data_dir: string;
  database_path: string;
};

export function getAppDataInfo(): Promise<AppDataInfo> {
  return invokeCommand<AppDataInfo>("get_app_data_info");
}

export function openAppDataDir(): Promise<void> {
  return invokeCommand<void>("open_app_data_dir");
}

/** Opens the fixed public Releases Issues “new issue” page in the system browser. */
export function openFeedbackUrl(): Promise<void> {
  return invokeCommand<void>("open_feedback_url");
}
