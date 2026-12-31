import { invokeCommand } from "./tauri";

export const MEDIA_URI_SCHEME = "virelai-media://";

export type MediaAssetSummary = {
  id: string;
  project_id: string;
  mime: string;
  byte_size: number;
  sha256: string;
};

export type MediaAssetPayload = {
  id: string;
  project_id: string;
  mime: string;
  byte_size: number;
  data_base64: string;
};

export function mediaUri(id: string): string {
  return `${MEDIA_URI_SCHEME}${id}`;
}

export function parseMediaUri(src: string): string | null {
  const trimmed = src.trim();
  if (!trimmed.startsWith(MEDIA_URI_SCHEME)) {
    return null;
  }
  const id = trimmed.slice(MEDIA_URI_SCHEME.length);
  return id.length > 0 ? id : null;
}

export function importMediaAsset(input: {
  projectId: string;
  dataBase64: string;
  mime: string;
}): Promise<MediaAssetSummary> {
  return invokeCommand<MediaAssetSummary>("import_media_asset_cmd", {
    projectId: input.projectId,
    dataBase64: input.dataBase64,
    mime: input.mime,
  });
}

export function importMediaAssetFromPath(input: {
  projectId: string;
  path: string;
}): Promise<MediaAssetSummary> {
  return invokeCommand<MediaAssetSummary>("import_media_asset_from_path_cmd", {
    projectId: input.projectId,
    path: input.path,
  });
}

export function getMediaAsset(input: {
  projectId: string;
  id: string;
}): Promise<MediaAssetPayload> {
  return invokeCommand<MediaAssetPayload>("get_media_asset_cmd", {
    projectId: input.projectId,
    id: input.id,
  });
}

export function getMediaAssetSummary(input: {
  projectId: string;
  id: string;
}): Promise<MediaAssetSummary> {
  return invokeCommand<MediaAssetSummary>("get_media_asset_summary_cmd", {
    projectId: input.projectId,
    id: input.id,
  });
}

export function exportMediaAssetToPath(input: {
  projectId: string;
  id: string;
  destinationPath: string;
}): Promise<void> {
  return invokeCommand<void>("export_media_asset_to_path_cmd", {
    projectId: input.projectId,
    id: input.id,
    destinationPath: input.destinationPath,
  });
}

export function mimeToImageExtension(mime: string): string {
  switch (mime.trim().toLowerCase()) {
    case "image/jpeg":
    case "image/jpg":
      return "jpg";
    case "image/webp":
      return "webp";
    case "image/gif":
      return "gif";
    default:
      return "png";
  }
}

export function fileToBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () => reject(new Error("failed to read image file"));
    reader.onload = () => {
      const result = reader.result;
      if (typeof result !== "string") {
        reject(new Error("failed to read image file"));
        return;
      }
      const comma = result.indexOf(",");
      resolve(comma >= 0 ? result.slice(comma + 1) : result);
    };
    reader.readAsDataURL(file);
  });
}

export function payloadToObjectUrl(payload: MediaAssetPayload): string {
  const binary = atob(payload.data_base64);
  const bytes = new Uint8Array(binary.length);
  for (let i = 0; i < binary.length; i += 1) {
    bytes[i] = binary.charCodeAt(i);
  }
  const blob = new Blob([bytes], { type: payload.mime });
  return URL.createObjectURL(blob);
}
