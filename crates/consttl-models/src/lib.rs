//! Local "Download & Play" Model Manager manifest, preset packs, and hardware recommendation engine.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelPackTier {
    Lite,
    Balanced,
    Pro,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelPackSpec {
    pub id: String,
    pub tier: ModelPackTier,
    pub name: String,
    pub summary: String,
    pub approx_size_mb: u32,
    pub min_ram_gb: u16,
    pub components: Vec<String>,
    pub installed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareProfile {
    pub total_ram_gb: u16,
    pub has_discrete_gpu: bool,
    pub is_mobile: bool,
}

/// Recommend the best local Download & Play pack for the user's current hardware.
pub fn recommend_pack_tier(hw: &HardwareProfile) -> ModelPackTier {
    if hw.is_mobile || hw.total_ram_gb < 8 {
        ModelPackTier::Lite
    } else if hw.has_discrete_gpu && hw.total_ram_gb >= 16 {
        ModelPackTier::Pro
    } else {
        ModelPackTier::Balanced
    }
}

/// Built-in preset packs for the "Download & Play" Model Manager UI.
pub fn default_model_packs() -> Vec<ModelPackSpec> {
    vec![
        ModelPackSpec {
            id: "pack-lite".to_string(),
            tier: ModelPackTier::Lite,
            name: "Lite Pack".to_string(),
            summary: "Fast CPU & Mobile friendly (Silero VAD + Whisper Tiny/Base + Lightweight NMT + Piper TTS + Fast OCR)".to_string(),
            approx_size_mb: 380,
            min_ram_gb: 4,
            components: vec![
                "silero-vad-v5.onnx".into(),
                "sherpa-onnx-whisper-tiny".into(),
                "nmt-lite-onnx".into(),
                "piper-tts-id-en".into(),
                "paddleocr-mobile-v4".into(),
            ],
            installed: false,
        },
        ModelPackSpec {
            id: "pack-balanced".to_string(),
            tier: ModelPackTier::Balanced,
            name: "Balanced Pack".to_string(),
            summary: "Recommended for most laptops (Silero VAD + SenseVoice/Whisper Small + Qwen2.5 1.5B GGUF + Kokoro/Piper TTS + PaddleOCR)".to_string(),
            approx_size_mb: 1_550,
            min_ram_gb: 8,
            components: vec![
                "silero-vad-v5.onnx".into(),
                "sherpa-onnx-sensevoice-small".into(),
                "qwen2.5-1.5b-instruct-q4_k_m.gguf".into(),
                "kokoro-82m-onnx".into(),
                "piper-tts-id".into(),
                "paddleocr-v4".into(),
            ],
            installed: false,
        },
        ModelPackSpec {
            id: "pack-pro".to_string(),
            tier: ModelPackTier::Pro,
            name: "Pro Pack".to_string(),
            summary: "Highest accuracy for GPU desktops (Silero VAD + Whisper Large-v3-Turbo + Gemma/Qwen 3B-4B GGUF + Kokoro HQ + High-Res OCR)".to_string(),
            approx_size_mb: 3_900,
            min_ram_gb: 16,
            components: vec![
                "silero-vad-v5.onnx".into(),
                "whisper-large-v3-turbo-q5.bin".into(),
                "qwen2.5-3b-instruct-q4_k_m.gguf".into(),
                "kokoro-82m-fp16.onnx".into(),
                "paddleocr-server-v4".into(),
            ],
            installed: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recommends_lite_on_mobile_and_pro_on_gpu_desktop() {
        assert_eq!(
            recommend_pack_tier(&HardwareProfile {
                total_ram_gb: 8,
                has_discrete_gpu: false,
                is_mobile: true
            }),
            ModelPackTier::Lite
        );
        assert_eq!(
            recommend_pack_tier(&HardwareProfile {
                total_ram_gb: 32,
                has_discrete_gpu: true,
                is_mobile: false
            }),
            ModelPackTier::Pro
        );
    }
}
