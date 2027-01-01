import { useCallback, useEffect, useRef, useState } from "react";
import { getLocale } from "../../i18n";
import {
  getDictationBackend,
  subscribeDictationBackend,
  type DictationBackend,
} from "../../preferences/dictationBackendStore";
import { listAiProviderConfigs } from "../../services/aiProviders";
import { AppError } from "../../services/errors";
import {
  getLocalWhisperStatus,
  subscribeLocalWhisperChanged,
} from "../../services/localWhisper";
import { transcribeAudio } from "../../services/transcription";
import { startPcmWavCapture, type PcmSession } from "./pcmWav";

export type VoiceDictationPhase =
  | "idle"
  | "recording"
  | "transcribing"
  | "unsupported"
  | "error";

const MAX_RECORD_MS = 60_000;

function languageHintFromLocale(): string {
  const locale = getLocale();
  return locale.startsWith("zh") ? "zh" : "en";
}

function blobToBase64(blob: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () => reject(new Error("failed to read audio"));
    reader.onload = () => {
      const result = reader.result;
      if (typeof result !== "string") {
        reject(new Error("failed to encode audio"));
        return;
      }
      const comma = result.indexOf(",");
      resolve(comma >= 0 ? result.slice(comma + 1) : result);
    };
    reader.readAsDataURL(blob);
  });
}

export function joinDictationText(previous: string, next: string): string {
  const a = previous.trimEnd();
  const b = next.trim();
  if (!b) {
    return previous;
  }
  if (!a) {
    return b;
  }
  const needsSpace =
    !/[\u3400-\u9fff]$/.test(a) && !/^[\u3400-\u9fff]/.test(b);
  return needsSpace ? `${a} ${b}` : `${a}${b}`;
}

export function useVoiceDictation(options?: {
  enabled?: boolean;
  onText?: (text: string) => void;
}) {
  const enabled = options?.enabled ?? true;
  const onTextRef = useRef(options?.onText);
  onTextRef.current = options?.onText;

  const [phase, setPhase] = useState<VoiceDictationPhase>("idle");
  const [error, setError] = useState<unknown>(null);
  const [backend, setBackend] = useState<DictationBackend>(() =>
    getDictationBackend(),
  );
  const [transcriptionSupported, setTranscriptionSupported] = useState(false);

  const pcmSessionRef = useRef<PcmSession | null>(null);
  const streamRef = useRef<MediaStream | null>(null);
  const stopTimerRef = useRef<number | null>(null);
  const backendRef = useRef(backend);
  backendRef.current = backend;
  const queueRef = useRef<Promise<void>>(Promise.resolve());
  const pendingRef = useRef(0);
  const stoppingRef = useRef(false);
  const startingRef = useRef(false);
  const cancelStartRef = useRef(false);

  const cleanupStream = useCallback(() => {
    if (stopTimerRef.current != null) {
      window.clearTimeout(stopTimerRef.current);
      stopTimerRef.current = null;
    }
    pcmSessionRef.current?.abort();
    pcmSessionRef.current = null;
    streamRef.current?.getTracks().forEach((track) => track.stop());
    streamRef.current = null;
  }, []);

  useEffect(() => subscribeDictationBackend(setBackend), []);

  useEffect(() => {
    let cancelled = false;
    const refresh = () => {
      if (backend === "local") {
        void getLocalWhisperStatus()
          .then((status) => {
            if (!cancelled) {
              setTranscriptionSupported(status.ready);
            }
          })
          .catch(() => {
            if (!cancelled) {
              setTranscriptionSupported(false);
            }
          });
        return;
      }
      void listAiProviderConfigs()
        .then((configs) => {
          if (cancelled) {
            return;
          }
          setTranscriptionSupported(
            configs.some(
              (config) =>
                config.enabled &&
                config.supports_transcription &&
                config.has_credential,
            ),
          );
        })
        .catch(() => {
          if (!cancelled) {
            setTranscriptionSupported(false);
          }
        });
    };
    refresh();

    const onVisible = () => {
      if (document.visibilityState === "visible") {
        refresh();
      }
    };
    window.addEventListener("focus", refresh);
    document.addEventListener("visibilitychange", onVisible);
    // Agent stays mounted across Settings; poll cloud readiness lightly.
    const timer =
      backend === "cloud"
        ? window.setInterval(refresh, 4_000)
        : undefined;

    const unsubscribe =
      backend === "local" ? subscribeLocalWhisperChanged(refresh) : () => {};
    return () => {
      cancelled = true;
      unsubscribe();
      window.removeEventListener("focus", refresh);
      document.removeEventListener("visibilitychange", onVisible);
      if (timer != null) {
        window.clearInterval(timer);
      }
    };
  }, [backend]);

  useEffect(() => () => cleanupStream(), [cleanupStream]);

  const enqueueSegment = useCallback(
    (blob: Blob, activeBackend: DictationBackend) => {
      if (blob.size === 0) {
        return;
      }
      pendingRef.current += 1;
      queueRef.current = queueRef.current
        .then(async () => {
          try {
            const audioBase64 = await blobToBase64(blob);
            const result = await transcribeAudio({
              audioBase64,
              mimeType: blob.type || "audio/wav",
              language: languageHintFromLocale(),
              backend: activeBackend,
            });
            const text = result.text.trim();
            if (text) {
              onTextRef.current?.(text);
            }
          } catch (err) {
            if (stoppingRef.current) {
              throw err;
            }
            console.warn("live dictation segment failed", err);
          } finally {
            pendingRef.current = Math.max(0, pendingRef.current - 1);
          }
        })
        .catch((err) => {
          setError(err);
          setPhase("error");
          cleanupStream();
        });
    },
    [cleanupStream],
  );

  const stopRecording = useCallback(() => {
    if (stoppingRef.current) {
      return;
    }
    // Cancel while getUserMedia / AudioContext is still starting.
    if (startingRef.current && !pcmSessionRef.current) {
      cancelStartRef.current = true;
      cleanupStream();
      setPhase("idle");
      return;
    }
    const session = pcmSessionRef.current;
    if (!session) {
      return;
    }
    stoppingRef.current = true;
    const activeBackend = backendRef.current;
    void (async () => {
      try {
        const trailing = await session.stop();
        pcmSessionRef.current = null;
        streamRef.current?.getTracks().forEach((track) => track.stop());
        streamRef.current = null;
        if (stopTimerRef.current != null) {
          window.clearTimeout(stopTimerRef.current);
          stopTimerRef.current = null;
        }
        if (trailing && trailing.size > 0) {
          enqueueSegment(trailing, activeBackend);
        }
        setPhase("transcribing");
        await queueRef.current;
        setPhase((current) => (current === "error" ? current : "idle"));
      } catch (err) {
        cleanupStream();
        setError(err);
        setPhase("error");
      } finally {
        stoppingRef.current = false;
      }
    })();
  }, [cleanupStream, enqueueSegment]);

  const startRecording = useCallback(async () => {
    if (!enabled || phase === "recording" || phase === "transcribing") {
      return;
    }
    if (
      typeof navigator === "undefined" ||
      !navigator.mediaDevices?.getUserMedia
    ) {
      setPhase("unsupported");
      setError(new AppError("VALIDATION", "microphone unavailable"));
      return;
    }
    if (!transcriptionSupported) {
      setPhase("error");
      setError(
        new AppError(
          backend === "local"
            ? "LOCAL_WHISPER_NOT_READY"
            : "TRANSCRIPTION_UNSUPPORTED",
          "transcription unsupported",
        ),
      );
      return;
    }

    setError(null);
    setPhase("recording");
    stoppingRef.current = false;
    cancelStartRef.current = false;
    startingRef.current = true;
    queueRef.current = Promise.resolve();
    pendingRef.current = 0;
    const activeBackend = backend;
    try {
      const stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      if (cancelStartRef.current) {
        stream.getTracks().forEach((track) => track.stop());
        startingRef.current = false;
        cancelStartRef.current = false;
        setPhase("idle");
        return;
      }
      streamRef.current = stream;
      const session = await startPcmWavCapture(stream, {
        onSegment: (wav) => {
          enqueueSegment(wav, activeBackend);
        },
      });
      if (cancelStartRef.current) {
        session.abort();
        stream.getTracks().forEach((track) => track.stop());
        streamRef.current = null;
        startingRef.current = false;
        cancelStartRef.current = false;
        setPhase("idle");
        return;
      }
      pcmSessionRef.current = session;
      startingRef.current = false;
      stopTimerRef.current = window.setTimeout(() => {
        stopRecording();
      }, MAX_RECORD_MS);
    } catch (err) {
      startingRef.current = false;
      cancelStartRef.current = false;
      cleanupStream();
      setError(err);
      setPhase("error");
    }
  }, [
    backend,
    cleanupStream,
    enabled,
    enqueueSegment,
    phase,
    stopRecording,
    transcriptionSupported,
  ]);

  const toggle = useCallback(() => {
    if (phase === "recording") {
      stopRecording();
      return;
    }
    void startRecording();
  }, [phase, startRecording, stopRecording]);

  const clearError = useCallback(() => {
    setError(null);
    if (phase === "error" || phase === "unsupported") {
      setPhase("idle");
    }
  }, [phase]);

  return {
    phase,
    error,
    backend,
    transcriptionSupported,
    isBusy: phase === "recording" || phase === "transcribing",
    toggle,
    stopRecording,
    clearError,
  };
}
