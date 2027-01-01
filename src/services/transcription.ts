import { invokeCommand } from "./tauri";
import type { DictationBackend } from "../preferences/dictationBackendStore";

export type TranscribeAudioResult = {
  text: string;
};

export async function transcribeAudio(input: {
  audioBase64: string;
  mimeType: string;
  language?: string | null;
  backend?: DictationBackend | null;
}): Promise<TranscribeAudioResult> {
  return invokeCommand<TranscribeAudioResult>("transcribe_audio", {
    audioBase64: input.audioBase64,
    mimeType: input.mimeType,
    language: input.language ?? null,
    backend: input.backend ?? "cloud",
  });
}
