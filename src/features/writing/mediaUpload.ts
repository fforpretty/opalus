import type { Ctx } from "@milkdown/kit/ctx";
import type { Fragment, Node, Schema } from "@milkdown/kit/prose/model";
import type { Uploader } from "@milkdown/kit/plugin/upload";
import {
  fileToBase64,
  getMediaAsset,
  importMediaAsset,
  importMediaAssetFromPath,
  mediaUri,
  parseMediaUri,
  payloadToObjectUrl,
  type MediaAssetSummary,
} from "../../services/mediaAssets";

const ALLOWED_MIME = new Set([
  "image/png",
  "image/jpeg",
  "image/jpg",
  "image/webp",
  "image/gif",
]);

const blobUrlCache = new Map<string, string>();

export function isAllowedImageFile(file: File): boolean {
  if (file.type && ALLOWED_MIME.has(file.type.toLowerCase())) {
    return true;
  }
  const name = file.name.toLowerCase();
  return (
    name.endsWith(".png") ||
    name.endsWith(".jpg") ||
    name.endsWith(".jpeg") ||
    name.endsWith(".webp") ||
    name.endsWith(".gif")
  );
}

export async function uploadImageFile(
  projectId: string,
  file: File,
): Promise<string> {
  if (!isAllowedImageFile(file)) {
    throw new Error("unsupported image type");
  }
  const mime = file.type || "image/png";
  const dataBase64 = await fileToBase64(file);
  const summary = await importMediaAsset({
    projectId,
    dataBase64,
    mime,
  });
  return mediaUri(summary.id);
}

export async function uploadImagePath(
  projectId: string,
  path: string,
): Promise<{ src: string; alt: string; summary: MediaAssetSummary }> {
  const summary = await importMediaAssetFromPath({ projectId, path });
  const base =
    path
      .replace(/\\/g, "/")
      .split("/")
      .pop()
      ?.replace(/\.[^.]+$/, "") || "image";
  return { src: mediaUri(summary.id), alt: base, summary };
}

export async function resolveMediaDomUrl(
  projectId: string,
  url: string,
): Promise<string> {
  const id = parseMediaUri(url);
  if (!id) {
    return url;
  }
  const cacheKey = `${projectId}:${id}`;
  const cached = blobUrlCache.get(cacheKey);
  if (cached) {
    return cached;
  }
  const payload = await getMediaAsset({ projectId, id });
  const objectUrl = payloadToObjectUrl(payload);
  blobUrlCache.set(cacheKey, objectUrl);
  return objectUrl;
}

export function revokeMediaBlobCacheForProject(projectId: string): void {
  const prefix = `${projectId}:`;
  for (const [key, objectUrl] of blobUrlCache) {
    if (key.startsWith(prefix)) {
      URL.revokeObjectURL(objectUrl);
      blobUrlCache.delete(key);
    }
  }
}

export function createVirelaiUploader(projectId: string): Uploader {
  return async (
    files: FileList,
    schema: Schema,
    _ctx: Ctx,
    _insertPos: number,
  ): Promise<Fragment | Node | Node[]> => {
    const nodes: Node[] = [];
    const imageBlock = schema.nodes["image-block"];
    const image = schema.nodes.image;
    for (const file of Array.from(files)) {
      if (!isAllowedImageFile(file)) {
        continue;
      }
      const src = await uploadImageFile(projectId, file);
      const alt = file.name.replace(/\.[^.]+$/, "") || "image";
      if (imageBlock) {
        nodes.push(
          imageBlock.create({
            src,
            alt,
            caption: "",
            ratio: 1,
          }),
        );
      } else if (image) {
        nodes.push(image.create({ src, alt, title: null }));
      }
    }
    return nodes;
  };
}
