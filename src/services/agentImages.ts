import { invokeCommand } from "./tauri";

export type StagedAgentImageView = {
  id: string;
  mime: string;
  byte_size: number;
  label: string;
};

export type StagedAgentImagePayload = {
  id: string;
  mime: string;
  label: string;
  data_base64: string;
};

export const MAX_AGENT_STAGED_IMAGES = 3;

export function agentStageImage(input: {
  dataBase64: string;
  mime: string;
  label?: string;
}): Promise<StagedAgentImageView> {
  return invokeCommand<StagedAgentImageView>("agent_stage_image", {
    dataBase64: input.dataBase64,
    mime: input.mime,
    label: input.label ?? null,
  });
}

export function agentStageImageFromPath(
  path: string,
): Promise<StagedAgentImageView> {
  return invokeCommand<StagedAgentImageView>("agent_stage_image_from_path", {
    path,
  });
}

export function agentGetStagedImage(
  id: string,
): Promise<StagedAgentImagePayload> {
  return invokeCommand<StagedAgentImagePayload>("agent_get_staged_image", {
    id,
  });
}

export function agentDiscardStagedImage(id: string): Promise<void> {
  return invokeCommand<void>("agent_discard_staged_image", { id });
}

export function exportBase64ImageToPath(input: {
  destinationPath: string;
  dataBase64: string;
}): Promise<void> {
  return invokeCommand<void>("export_base64_image_to_path", {
    destinationPath: input.destinationPath,
    dataBase64: input.dataBase64,
  });
}

export function journalImageDataUrl(image: {
  mime: string;
  data_base64: string;
}): string {
  return `data:${image.mime};base64,${image.data_base64}`;
}
