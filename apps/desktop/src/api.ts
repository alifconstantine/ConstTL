import type {
  AudioDeviceInfo,
  CoreEvent,
  ExportResult,
  HistorySearchHit,
  HistorySessionDetail,
  HistorySessionSummary,
  ProviderDescriptor,
  SaveProviderConfigInput,
  StartLiveSessionInput,
  SubtitleFormat,
  SubtitleTrackMode,
  WorkspaceBootstrap,
} from "@consttl/ui/types";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

const PREVIEW_BOOTSTRAP: WorkspaceBootstrap = {
  appName: "constTL",
  version: "0.1.0",
  requiresLogin: false,
  languages: [
    { code: "id", bcp47: "id-ID", name: "Indonesian", nativeName: "Bahasa Indonesia" },
    { code: "en", bcp47: "en-US", name: "English", nativeName: "English" },
    { code: "ja", bcp47: "ja-JP", name: "Japanese", nativeName: "日本語" },
    { code: "ko", bcp47: "ko-KR", name: "Korean", nativeName: "한국어" },
    { code: "zh", bcp47: "zh-Hans", name: "Chinese (Simplified)", nativeName: "简体中文" },
    { code: "es", bcp47: "es-ES", name: "Spanish", nativeName: "Español" },
    { code: "fr", bcp47: "fr-FR", name: "French", nativeName: "Français" },
    { code: "de", bcp47: "de-DE", name: "German", nativeName: "Deutsch" },
  ],
  providers: [
    {
      id: "gemini",
      displayName: "Google Gemini",
      brandIcon: "gemini",
      engine: "byok",
      role: "realtime_s2st",
      description: "Gemini Live API — direct 16 kHz speech-to-speech interpreting with Auto-LID & voice replication.",
      defaultEndpoint: "wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent",
      defaultModel: "gemini-4-live-translate",
      defaultVoice: null,
      requiresApiKey: true,
      supportsS2st: true,
      supportsAutoLid: true,
      supportsHotwords: true,
      configured: false,
      maskedKeyPreview: null,
      settings: { glossary: [] },
    },
    {
      id: "openai",
      displayName: "OpenAI",
      brandIcon: "openai",
      engine: "byok",
      role: "realtime_s2st",
      description: "OpenAI Realtime API — low-latency S2ST (`gpt-realtime`) with parallel source transcription & server VAD.",
      defaultEndpoint: "wss://api.openai.com/v1/realtime",
      defaultModel: "gpt-realtime",
      defaultVoice: "alloy",
      requiresApiKey: true,
      supportsS2st: true,
      supportsAutoLid: true,
      supportsHotwords: true,
      configured: false,
      maskedKeyPreview: null,
      settings: { glossary: [] },
    },
    {
      id: "grok",
      displayName: "xAI Grok",
      brandIcon: "grok",
      engine: "byok",
      role: "realtime_s2st",
      description: "xAI Grok Realtime Voice Agent & fast Grok LLM translation with OpenAI-compatible realtime framing.",
      defaultEndpoint: "wss://api.x.ai/v1/realtime",
      defaultModel: "grok-3-fast",
      defaultVoice: "ara",
      requiresApiKey: true,
      supportsS2st: true,
      supportsAutoLid: true,
      supportsHotwords: true,
      configured: false,
      maskedKeyPreview: null,
      settings: { glossary: [] },
    },
    {
      id: "deepgram",
      displayName: "Deepgram",
      brandIcon: "deepgram",
      engine: "byok",
      role: "speech_asr_tts",
      description: "Nova-3 streaming ASR (multilingual + Indonesian) & Aura-2 ultra-low-latency TTS.",
      defaultEndpoint: "wss://api.deepgram.com/v1/listen",
      defaultModel: "nova-3",
      defaultVoice: "aura-2-thalia-en",
      requiresApiKey: true,
      supportsS2st: false,
      supportsAutoLid: true,
      supportsHotwords: true,
      configured: false,
      maskedKeyPreview: null,
      settings: { glossary: [] },
    },
    {
      id: "openrouter",
      displayName: "OpenRouter",
      brandIcon: "openrouter",
      engine: "byok",
      role: "text_translation",
      description: "Unified gateway to 200+ LLMs for low-cost streaming MT, OCR subtitle translation & meeting notes.",
      defaultEndpoint: "https://openrouter.ai/api/v1",
      defaultModel: "google/gemini-2.5-flash",
      defaultVoice: null,
      requiresApiKey: true,
      supportsS2st: false,
      supportsAutoLid: true,
      supportsHotwords: true,
      configured: false,
      maskedKeyPreview: null,
      settings: { glossary: [] },
    },
    {
      id: "elevenlabs",
      displayName: "ElevenLabs",
      brandIcon: "elevenlabs",
      engine: "byok",
      role: "voice_tts_asr",
      description: "Flash v2.5 streaming TTS (75 ms latency, 32 languages incl. Indonesian) & Scribe ASR.",
      defaultEndpoint: "wss://api.elevenlabs.io/v1/text-to-speech",
      defaultModel: "eleven_flash_v2_5",
      defaultVoice: "JBFqnCBsd6RMkjVDRZzb",
      requiresApiKey: true,
      supportsS2st: false,
      supportsAutoLid: true,
      supportsHotwords: false,
      configured: false,
      maskedKeyPreview: null,
      settings: { glossary: [] },
    },
    {
      id: "custom",
      displayName: "Custom Provider",
      brandIcon: "custom",
      engine: "byok",
      role: "custom_compatible",
      description: "Bring any Azure OpenAI, self-hosted vLLM/Ollama, or OpenAI-compatible Realtime/Chat endpoint.",
      defaultEndpoint: "https://api.example.com/v1",
      defaultModel: "custom-model",
      defaultVoice: null,
      requiresApiKey: true,
      supportsS2st: true,
      supportsAutoLid: true,
      supportsHotwords: true,
      configured: false,
      maskedKeyPreview: null,
      settings: { protocol: "openai_realtime", glossary: [] },
    },
  ],
  modelPacks: [
    {
      id: "pack-lite",
      tier: "lite",
      name: "Lite Pack",
      summary: "Fast CPU & Mobile friendly (~380 MB)",
      approxSizeMb: 380,
      minRamGb: 4,
      components: ["silero-vad-v5", "whisper-tiny", "nmt-lite", "piper-tts", "paddleocr-mobile"],
      installed: false,
    },
    {
      id: "pack-balanced",
      tier: "balanced",
      name: "Balanced Pack",
      summary: "Recommended for most laptops (~1.55 GB)",
      approxSizeMb: 1550,
      minRamGb: 8,
      components: ["silero-vad-v5", "sensevoice-small", "qwen2.5-1.5b", "kokoro-82m", "paddleocr-v4"],
      installed: false,
    },
    {
      id: "pack-pro",
      tier: "pro",
      name: "Pro Pack",
      summary: "GPU accelerated highest accuracy (~3.9 GB)",
      approxSizeMb: 3900,
      minRamGb: 16,
      components: ["silero-vad-v5", "whisper-large-v3-turbo", "qwen2.5-3b", "kokoro-hq", "paddleocr-server"],
      installed: false,
    },
  ],
  recommendedPack: "balanced",
};

export async function getWorkspaceBootstrap(): Promise<WorkspaceBootstrap> {
  if (!isTauriRuntime()) return PREVIEW_BOOTSTRAP;
  return tauriInvoke<WorkspaceBootstrap>("get_workspace_bootstrap");
}

export async function saveProviderConfig(
  input: SaveProviderConfigInput
): Promise<ProviderDescriptor> {
  if (!isTauriRuntime()) {
    const existing = PREVIEW_BOOTSTRAP.providers.find((p) => p.id === input.providerId);
    if (!existing) throw new Error(`Unknown provider: ${input.providerId}`);
    const hasKey = Boolean(input.apiKey?.trim()) || existing.configured;
    const raw = input.apiKey?.trim();
    const preview =
      raw && raw.length > 8
        ? `${raw.slice(0, 4)}••••${raw.slice(-4)}`
        : raw
          ? "••••••••"
          : existing.maskedKeyPreview;
    return { ...existing, configured: hasKey, maskedKeyPreview: preview, settings: input.settings };
  }
  return tauriInvoke<ProviderDescriptor>("save_provider_config", { input });
}

export async function clearProviderKey(providerId: string): Promise<ProviderDescriptor> {
  if (!isTauriRuntime()) {
    const existing = PREVIEW_BOOTSTRAP.providers.find((p) => p.id === providerId);
    if (!existing) throw new Error(`Unknown provider: ${providerId}`);
    return { ...existing, configured: false, maskedKeyPreview: null };
  }
  return tauriInvoke<ProviderDescriptor>("clear_provider_key", { providerId });
}

export async function listHistory(limit = 50): Promise<HistorySessionSummary[]> {
  if (!isTauriRuntime()) return [];
  return tauriInvoke<HistorySessionSummary[]>("list_history", { limit });
}

export async function searchHistory(query: string, limit = 50): Promise<HistorySearchHit[]> {
  if (!isTauriRuntime()) return [];
  return tauriInvoke<HistorySearchHit[]>("search_history", { query, limit });
}

export async function getHistoryDetail(sessionId: string): Promise<HistorySessionDetail> {
  return tauriInvoke<HistorySessionDetail>("get_history_detail", { sessionId });
}

export async function renameHistory(sessionId: string, title: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await tauriInvoke<void>("rename_history", { sessionId, title });
}

export async function deleteHistory(sessionId: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await tauriInvoke<void>("delete_history", { sessionId });
}

export async function exportHistorySubtitles(
  sessionId: string,
  format: SubtitleFormat,
  track: SubtitleTrackMode
): Promise<ExportResult> {
  return tauriInvoke<ExportResult>("export_history_subtitles", { sessionId, format, track });
}

export async function startLiveSession(input: StartLiveSessionInput): Promise<string> {
  if (!isTauriRuntime()) {
    throw new Error("Live interpreting requires the native Tauri Desktop runtime (`pnpm desktop:tauri`).");
  }
  return tauriInvoke<string>("start_live_session", { input });
}

export async function pushLiveAudioChunk(pcmBase64: string): Promise<void> {
  if (!isTauriRuntime()) return;
  await tauriInvoke<void>("push_live_audio_chunk", { pcmBase64 });
}

export async function streamLiveWav(wavBase64: string, realtimePace = true): Promise<void> {
  if (!isTauriRuntime()) {
    throw new Error("WAV live streaming requires the native Tauri Desktop runtime.");
  }
  await tauriInvoke<void>("stream_live_wav", { wavBase64, realtimePace });
}

export async function stopLiveSession(): Promise<void> {
  if (!isTauriRuntime()) return;
  await tauriInvoke<void>("stop_live_session");
}

export async function cancelLiveSession(): Promise<void> {
  if (!isTauriRuntime()) return;
  await tauriInvoke<void>("cancel_live_session");
}

export async function listAudioDevices(): Promise<AudioDeviceInfo[]> {
  if (!isTauriRuntime()) {
    return [
      {
        id: "default-mic",
        name: "Default System Microphone",
        kind: "microphone",
        isDefault: true,
      },
    ];
  }
  return tauriInvoke<AudioDeviceInfo[]>("list_audio_devices");
}

export async function readSessionAudioBase64(
  sessionId: string,
  kind: string
): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  return tauriInvoke<string | null>("read_session_audio_base64", { sessionId, kind });
}

export async function subscribeCoreEvents(
  handler: (event: CoreEvent) => void
): Promise<() => void> {
  if (!isTauriRuntime()) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  const unlisten = await listen<CoreEvent>("consttl://event", (ev) => {
    handler(ev.payload);
  });
  return unlisten;
}
