export type TranslationMode =
  | "voice"
  | "background_audio"
  | "screen_ocr"
  | "conversation";

export type EngineMode = "byok" | "local" | "hybrid";

export type ProviderRole =
  | "realtime_s2st"
  | "speech_asr_tts"
  | "text_translation"
  | "voice_tts_asr"
  | "custom_compatible"
  | "local_embedded"
  | "hybrid_mix";

export type ModelPackTier = "lite" | "balanced" | "pro";

export type SubtitleFormat = "srt" | "vtt" | "txt";
export type SubtitleTrackMode = "bilingual" | "target_only" | "source_only";

export interface LanguageSpec {
  code: string;
  bcp47: string;
  name: string;
  nativeName: string;
}

export interface GlossaryTerm {
  source: string;
  target: string;
}

export interface ProviderUserSettings {
  endpoint?: string | null;
  model?: string | null;
  voice?: string | null;
  transcribeModel?: string | null;
  protocol?: string | null;
  glossary: GlossaryTerm[];
}

export interface ProviderDescriptor {
  id: string;
  displayName: string;
  brandIcon: string;
  engine: EngineMode;
  role: ProviderRole;
  description: string;
  defaultEndpoint: string;
  defaultModel: string;
  defaultVoice?: string | null;
  requiresApiKey: boolean;
  supportsS2st: boolean;
  supportsAutoLid: boolean;
  supportsHotwords: boolean;
  configured: boolean;
  maskedKeyPreview?: string | null;
  settings: ProviderUserSettings;
}

export interface SaveProviderConfigInput {
  providerId: string;
  apiKey?: string | null;
  settings: ProviderUserSettings;
}

export interface ModelPackSpec {
  id: string;
  tier: ModelPackTier;
  name: string;
  summary: string;
  approxSizeMb: number;
  minRamGb: number;
  components: string[];
  installed: boolean;
}

export interface WorkspaceBootstrap {
  appName: string;
  version: string;
  requiresLogin: boolean;
  languages: LanguageSpec[];
  providers: ProviderDescriptor[];
  modelPacks: ModelPackSpec[];
  recommendedPack: ModelPackTier;
}

export interface HistorySessionSummary {
  id: string;
  title: string;
  mode: TranslationMode;
  engine: EngineMode;
  providerId: string;
  sourceLanguage: string;
  targetLanguages: string[];
  durationMs: number;
  createdAt: string;
  segmentCount: number;
  previewSource: string;
  previewTranslation: string;
}

export interface TranscriptSegment {
  id: string;
  sessionId: string;
  seq: number;
  startMs: number;
  endMs: number;
  sourceText: string;
  targetLanguage: string;
  translationText: string;
  speakerSide?: string | null;
}

export interface HistorySessionDetail {
  summary: HistorySessionSummary;
  segments: TranscriptSegment[];
  inputWavPath?: string | null;
}

export interface HistorySearchHit {
  sessionId: string;
  sessionTitle: string;
  segmentId: string;
  startMs: number;
  sourceText: string;
  translationText: string;
}

export type SessionState =
  | "idle"
  | "connecting"
  | "running"
  | "draining"
  | "finished"
  | "error";

export interface AudioDeviceInfo {
  id: string;
  name: string;
  kind: "microphone" | "system_audio_loopback" | "audio_output";
  isDefault: boolean;
}

export interface StartLiveSessionInput {
  providerId: string;
  mode: TranslationMode;
  sourceLanguage: string;
  targetLanguages: string[];
  enableTts: boolean;
  sessionTitle?: string | null;
  deviceId?: string | null;
  useMicrophone?: boolean;
}

export type CoreEvent =
  | { type: "source_update"; segmentId: string; text: string; startMs?: number; endMs?: number }
  | { type: "source_done"; segmentId: string; text: string; startMs?: number; endMs?: number }
  | { type: "translation_update"; segmentId: string; targetLanguage: string; text: string }
  | { type: "translation_done"; segmentId: string; targetLanguage: string; text: string }
  | { type: "audio_config"; targetLanguage: string; sampleRate: number; channels: number }
  | {
      type: "audio_chunk";
      segmentId: string;
      targetLanguage: string;
      pcmBase64: string;
      durationMs: number;
    }
  | { type: "mic_level"; rmsDbfs: number; level: number; silenceWarning: boolean }
  | { type: "state"; state: SessionState }
  | { type: "error"; code: string; message: string };

export interface ExportResult {
  filename: string;
  mimeType: string;
  content: string;
}
