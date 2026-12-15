//! Platform-agnostic audio capture & playback abstractions.
//!
//! Backends implemented in subsequent slices:
//! - Windows: WASAPI Loopback (system audio) + WASAPI mic (`cpal` / `windows-rs`)
//! - macOS: ScreenCaptureKit (system audio) + CoreAudio mic
//! - Linux: PipeWire / PulseAudio monitor + mic

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioSourceKind {
    Microphone,
    SystemAudioLoopback,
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
