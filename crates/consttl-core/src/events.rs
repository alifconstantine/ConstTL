//! Unified event stream and session configuration contracts.

use serde::{Deserialize, Serialize};

/// Event contract version shared by Desktop Tauri, Mobile Flutter FFI, and Server WebSocket.
pub const EVENT_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TranslationMode {
    /// Live microphone solo interpreting (up to 3 simultaneous target languages).
    Voice,
    /// Background system/app audio capture -> floating subtitles.
    BackgroundAudio,
    /// Screen region watcher -> fast OCR -> real-time subtitle replacement overlay.
    ScreenOcr,
    /// Any-to-any face-to-face turn-taking with Auto-LID.
    Conversation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineMode {
    /// User-supplied cloud provider API keys stored in OS secure storage.
    Byok,
    /// Fully on-device ONNX/GGML models downloaded via Model Manager.
    Local,
    /// Mix-and-match stages (e.g., Local ASR + Cloud MT + Local TTS).
    Hybrid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionState {
    Idle,
    Connecting,
    Running,
    Draining,
    Finished,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionConfig {
    pub session_id: String,
    pub mode: TranslationMode,
    pub engine: EngineMode,
    pub provider_id: String,
    /// ISO / BCP-47 code or `"auto"` for Auto-LID.
    pub source_language: String,
    /// Up to 3 simultaneous target languages.
    pub target_languages: Vec<String>,
    pub enable_tts: bool,
    pub tts_voice: Option<String>,
    /// Maximum unfinalized source segment length in seconds (`0` disables; default `45`).
    pub max_segment_seconds: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OcrOverlayItem {
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub source_text: String,
    pub translated_text: String,
}

/// Normalized realtime event emitted by every provider (BYOK, Local, Hybrid, OCR).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CoreEvent {
    SourceUpdate {
        #[serde(rename = "segmentId")]
        segment_id: String,
        text: String,
        #[serde(rename = "startMs", skip_serializing_if = "Option::is_none")]
        start_ms: Option<i64>,
        #[serde(rename = "endMs", skip_serializing_if = "Option::is_none")]
        end_ms: Option<i64>,
    },
    SourceDone {
        #[serde(rename = "segmentId")]
        segment_id: String,
        text: String,
        #[serde(rename = "startMs", skip_serializing_if = "Option::is_none")]
        start_ms: Option<i64>,
        #[serde(rename = "endMs", skip_serializing_if = "Option::is_none")]
        end_ms: Option<i64>,
    },
    TranslationUpdate {
        #[serde(rename = "segmentId")]
        segment_id: String,
        #[serde(rename = "targetLanguage")]
        target_language: String,
        text: String,
    },
    TranslationDone {
        #[serde(rename = "segmentId")]
        segment_id: String,
        #[serde(rename = "targetLanguage")]
        target_language: String,
        text: String,
    },
    AudioConfig {
        #[serde(rename = "targetLanguage")]
        target_language: String,
        #[serde(rename = "sampleRate")]
        sample_rate: u32,
        channels: u16,
    },
    AudioChunk {
        #[serde(rename = "segmentId")]
        segment_id: String,
        #[serde(rename = "targetLanguage")]
        target_language: String,
        /// Base64-encoded PCM16 LE samples for cross-boundary transport (FFI/IPC/WS).
        #[serde(rename = "pcmBase64")]
        pcm_base64: String,
        #[serde(rename = "durationMs")]
        duration_ms: f32,
    },
    OcrFrame {
        #[serde(rename = "frameTimestampMs")]
        frame_timestamp_ms: i64,
        items: Vec<OcrOverlayItem>,
    },
    MicLevel {
        #[serde(rename = "rmsDbfs")]
        rms_dbfs: f32,
        level: f32,
        #[serde(rename = "silenceWarning")]
        silence_warning: bool,
    },
    State {
        state: SessionState,
    },
    Error {
        code: String,
        message: String,
    },
}
