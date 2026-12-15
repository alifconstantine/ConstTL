//! Screen region watcher, frame-delta detector, and real-time subtitle OCR replace contracts.

use serde::{Deserialize, Serialize};

/// Normalized screen capture region (pixels in target display coordinates).
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScreenRegion {
    pub display_id: u32,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OcrWatchConfig {
    pub region: ScreenRegion,
    /// Target polling interval in milliseconds (e.g. 200 ms = 5 FPS).
    pub poll_interval_ms: u32,
    /// Pixel delta threshold (0.0..=1.0) required to trigger OCR re-inference.
    pub frame_diff_threshold: f32,
    /// Render an opaque cover box over original foreign subtitles.
    pub cover_original_subtitles: bool,
}

impl Default for OcrWatchConfig {
    fn default() -> Self {
        Self {
            region: ScreenRegion {
                display_id: 0,
                x: 160,
                y: 820,
                width: 1_600,
                height: 180,
            },
            poll_interval_ms: 200,
            frame_diff_threshold: 0.03,
            cover_original_subtitles: true,
        }
    }
}
