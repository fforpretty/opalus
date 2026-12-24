export type ManualUpdateCheckResult =
  | "available"
  | "none"
  | "busy"
  | "error"
  | "unavailable";

type ManualCheckFn = () => Promise<ManualUpdateCheckResult>;

let manualCheck: ManualCheckFn | null = null;

export function registerManualUpdateCheck(fn: ManualCheckFn): () => void {
  manualCheck = fn;
  return () => {
    if (manualCheck === fn) {
      manualCheck = null;
    }
  };
}

export async function requestManualUpdateCheck(): Promise<ManualUpdateCheckResult> {
  if (!manualCheck) {
    return "unavailable";
  }
  return manualCheck();
}
