//! Cross-platform native audio capture, resampling to canonical `16 kHz` mono PCM16 LE,
//! 20 ms frame assembly, and 5-second microphone silence detection.

pub mod capture;
pub mod dsp;

use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use capture::{list_audio_devices, start_mic_capture, MicCaptureHandle};
pub use dsp::{FrameAssembler, LinearDownsampler, MicSilenceDetector, MicTelemetry};

#[derive(Debug, Error)]
pub enum AudioError {
    #[error("no audio input device available")]
    NoInputDevice,
    #[error("audio device `{0}` not found")]
    DeviceNotFound(String),
    #[error("audio backend error: {0}")]
    Backend(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioSourceKind {
    Microphone,
    SystemAudioLoopback,
    AudioOutput,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDeviceInfo {
    pub id: String,
    pub name: String,
    pub kind: AudioSourceKind,
    pub is_default: bool,
}

/// Canonical 16 kHz mono PCM16 LE frame passed into `consttl-providers`.
#[derive(Debug, Clone)]
pub struct CanonicalAudioFrame {
    pub timestamp_ms: i64,
    pub pcm16_le: Vec<u8>,
}
