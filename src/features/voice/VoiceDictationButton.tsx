import { useEffect } from "react";
import { Icon } from "../../components/Icon";
import { useT } from "../../i18n";
import { AppError } from "../../services/errors";
import {
  useVoiceDictation,
  type VoiceDictationPhase,
} from "./useVoiceDictation";

type VoiceDictationButtonProps = {
  disabled?: boolean;
  className?: string;
  onText: (text: string) => void;
  onErrorMessage?: (message: string | null) => void;
};

function errorMessage(
  phase: VoiceDictationPhase,
  error: unknown,
  t: ReturnType<typeof useT>,
): string | null {
  if (phase === "unsupported") {
    return t("voice.dictation.micUnsupported");
  }
  if (phase !== "error") {
    return null;
  }
  const code = error instanceof AppError ? error.code : "";
  if (code === "LOCAL_WHISPER_NOT_READY") {
    return t("voice.dictation.localNotReady");
  }
  if (code === "TRANSCRIPTION_UNSUPPORTED") {
    return t("voice.dictation.providerUnsupported");
  }
  if (code === "AI_TIMEOUT") {
    return t("voice.dictation.timeout");
  }
  if (code === "AI_HTTP" || code === "AI_PROTOCOL") {
    return t("voice.dictation.providerFailed");
  }
  if (code === "CREDENTIAL_INVALID" || code === "VALIDATION") {
    return t("voice.dictation.providerMissing");
  }
  return t("voice.dictation.failed");
}

export function VoiceDictationButton({
  disabled = false,
  className,
  onText,
  onErrorMessage,
}: VoiceDictationButtonProps) {
  const t = useT();
  const { phase, error, backend, transcriptionSupported, toggle, clearError } =
    useVoiceDictation({
      enabled: !disabled,
      onText,
    });

  const title =
    phase === "recording"
      ? t("voice.dictation.stop")
      : phase === "transcribing"
        ? t("voice.dictation.transcribing")
        : t("voice.dictation.start");

  const unavailableMessage =
    backend === "local"
      ? t("voice.dictation.localNotReady")
      : t("voice.dictation.providerUnsupported");

  const message = errorMessage(phase, error, t);
  const ready = transcriptionSupported;

  useEffect(() => {
    onErrorMessage?.(message);
  }, [message, onErrorMessage]);

  return (
    <button
      type="button"
      className={[
        className,
        phase === "recording" ? "is-recording" : "",
        phase === "transcribing" ? "is-transcribing" : "",
        !ready ? "is-unavailable" : "",
      ]
        .filter(Boolean)
        .join(" ")}
      disabled={disabled || phase === "transcribing" || !ready}
      title={ready ? title : unavailableMessage}
      aria-label={ready ? title : unavailableMessage}
      aria-pressed={phase === "recording"}
      onClick={() => {
        clearError();
        onErrorMessage?.(null);
        toggle();
      }}
    >
      <Icon name="mic" size={16} />
    </button>
  );
}
