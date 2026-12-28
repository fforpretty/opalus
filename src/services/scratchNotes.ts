import type { ScratchNote } from "../types/scratch";
import { invokeCommand } from "./tauri";

export function listScratchNotes(): Promise<ScratchNote[]> {
  return invokeCommand<ScratchNote[]>("list_scratch_notes");
}

export function createScratchNote(input?: {
  title?: string;
  body?: string;
}): Promise<ScratchNote> {
  return invokeCommand<ScratchNote>("create_scratch_note", {
    title: input?.title ?? null,
    body: input?.body ?? null,
  });
}

export function updateScratchNote(input: {
  id: string;
  title: string;
  body: string;
}): Promise<ScratchNote> {
  return invokeCommand<ScratchNote>("update_scratch_note", {
    id: input.id,
    title: input.title,
    body: input.body,
  });
}

export function deleteScratchNote(id: string): Promise<void> {
  return invokeCommand<void>("delete_scratch_note", { id });
}
