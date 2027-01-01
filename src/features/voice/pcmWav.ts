/** Capture mic PCM as 16 kHz mono WAV, with silence-based speech segments. */

export const TARGET_SAMPLE_RATE = 16_000;

const SPEECH_RMS = 0.018;
const SILENCE_MS = 700;
const MIN_SPEECH_MS = 400;
const MAX_SEGMENT_MS = 7_000;

function writeString(view: DataView, offset: number, value: string): void {
  for (let i = 0; i < value.length; i += 1) {
    view.setUint8(offset + i, value.charCodeAt(i));
  }
}

export function encodeWavMono16(samples: Float32Array, sampleRate: number): Blob {
  const buffer = new ArrayBuffer(44 + samples.length * 2);
  const view = new DataView(buffer);
  writeString(view, 0, "RIFF");
  view.setUint32(4, 36 + samples.length * 2, true);
  writeString(view, 8, "WAVE");
  writeString(view, 12, "fmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true);
  view.setUint16(22, 1, true);
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * 2, true);
  view.setUint16(32, 2, true);
  view.setUint16(34, 16, true);
  writeString(view, 36, "data");
  view.setUint32(40, samples.length * 2, true);

  let offset = 44;
  for (let i = 0; i < samples.length; i += 1) {
    const s = Math.max(-1, Math.min(1, samples[i] ?? 0));
    view.setInt16(offset, s < 0 ? s * 0x8000 : s * 0x7fff, true);
    offset += 2;
  }
  return new Blob([buffer], { type: "audio/wav" });
}

function downsample(
  input: Float32Array,
  inputRate: number,
  outputRate: number,
): Float32Array {
  if (inputRate === outputRate) {
    return input;
  }
  if (inputRate <= 0 || outputRate <= 0 || input.length === 0) {
    return new Float32Array(0);
  }
  const ratio = inputRate / outputRate;
  const outLength = Math.max(1, Math.floor(input.length / ratio));
  const output = new Float32Array(outLength);
  for (let i = 0; i < outLength; i += 1) {
    const start = Math.floor(i * ratio);
    const end = Math.min(input.length, Math.floor((i + 1) * ratio));
    let sum = 0;
    let count = 0;
    for (let j = start; j < end; j += 1) {
      sum += input[j] ?? 0;
      count += 1;
    }
    output[i] = count > 0 ? sum / count : (input[start] ?? 0);
  }
  return output;
}

function rms(samples: Float32Array): number {
  if (samples.length === 0) {
    return 0;
  }
  let sum = 0;
  for (let i = 0; i < samples.length; i += 1) {
    const v = samples[i] ?? 0;
    sum += v * v;
  }
  return Math.sqrt(sum / samples.length);
}

function concatFloat32(chunks: Float32Array[]): Float32Array {
  const total = chunks.reduce((sum, chunk) => sum + chunk.length, 0);
  const merged = new Float32Array(total);
  let offset = 0;
  for (const chunk of chunks) {
    merged.set(chunk, offset);
    offset += chunk.length;
  }
  return merged;
}

export type PcmSession = {
  /** Force-flush remaining speech and tear down; returns trailing WAV if any. */
  stop: () => Promise<Blob | null>;
  abort: () => void;
};

export type PcmCaptureOptions = {
  /** Fired when a speech phrase ends (pause) or hits max length. */
  onSegment?: (wav: Blob) => void;
};

/** Live PCM capture with pause-based segments for incremental dictation. */
export async function startPcmWavCapture(
  stream: MediaStream,
  options?: PcmCaptureOptions,
): Promise<PcmSession> {
  const AudioCtx =
    window.AudioContext ||
    (window as unknown as { webkitAudioContext?: typeof AudioContext })
      .webkitAudioContext;
  if (!AudioCtx) {
    throw new Error("AudioContext unavailable");
  }
  const context = new AudioCtx();
  // After await getUserMedia the user-gesture may be gone; resume explicitly.
  if (context.state === "suspended") {
    await context.resume().catch(() => undefined);
  }
  const source = context.createMediaStreamSource(stream);
  const processor = context.createScriptProcessor(4096, 1, 1);
  const onSegment = options?.onSegment;

  let stopped = false;
  let speechChunks: Float32Array[] = [];
  let speechStartedAt: number | null = null;
  let lastLoudAt: number | null = null;

  const emitSegment = (force: boolean): Blob | null => {
    if (speechChunks.length === 0) {
      return null;
    }
    const now = performance.now();
    const speechMs =
      speechStartedAt == null ? 0 : now - speechStartedAt;
    if (!force && speechMs < MIN_SPEECH_MS) {
      speechChunks = [];
      speechStartedAt = null;
      lastLoudAt = null;
      return null;
    }
    const atCaptureRate = concatFloat32(speechChunks);
    speechChunks = [];
    speechStartedAt = null;
    lastLoudAt = null;
    const resampled = downsample(
      atCaptureRate,
      context.sampleRate,
      TARGET_SAMPLE_RATE,
    );
    if (resampled.length < TARGET_SAMPLE_RATE * 0.2) {
      return null;
    }
    return encodeWavMono16(resampled, TARGET_SAMPLE_RATE);
  };

  processor.onaudioprocess = (event) => {
    if (stopped) {
      return;
    }
    const input = event.inputBuffer.getChannelData(0);
    const frame = new Float32Array(input);
    const level = rms(frame);
    const now = performance.now();
    const frameMs = (frame.length / context.sampleRate) * 1000;

    if (level >= SPEECH_RMS) {
      if (speechStartedAt == null) {
        speechStartedAt = now;
      }
      lastLoudAt = now;
      speechChunks.push(frame);
      const speechMs = now - speechStartedAt;
      if (speechMs >= MAX_SEGMENT_MS) {
        const wav = emitSegment(true);
        if (wav) {
          onSegment?.(wav);
        }
      }
      return;
    }

    if (speechStartedAt == null || lastLoudAt == null) {
      return;
    }
    speechChunks.push(frame);
    if (now - lastLoudAt >= SILENCE_MS) {
      // Drop the trailing silence frames (~SILENCE_MS) before emit.
      const silenceFrames = Math.ceil(
        (SILENCE_MS / 1000) * context.sampleRate / frame.length,
      );
      if (silenceFrames > 0 && speechChunks.length > silenceFrames) {
        speechChunks = speechChunks.slice(0, -silenceFrames);
      }
      const wav = emitSegment(false);
      if (wav) {
        onSegment?.(wav);
      } else {
        speechChunks = [];
        speechStartedAt = null;
        lastLoudAt = null;
      }
      void frameMs;
    }
  };

  const mute = context.createGain();
  mute.gain.value = 0;
  source.connect(processor);
  processor.connect(mute);
  mute.connect(context.destination);

  const teardown = async () => {
    try {
      processor.disconnect();
      source.disconnect();
      mute.disconnect();
    } catch {
      // ignore
    }
    await context.close().catch(() => undefined);
  };

  const abort = () => {
    stopped = true;
    speechChunks = [];
    void teardown();
  };

  const stop = async () => {
    if (stopped) {
      return null;
    }
    stopped = true;
    const wav = emitSegment(true);
    await teardown();
    return wav;
  };

  return { stop, abort };
}
