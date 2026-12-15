//! Provider traits, BYOK 7-provider catalog (with thesvg.org brand icon slugs),
//! real-time streaming adapters (Gemini Live, OpenAI/Grok/Custom Realtime, Deepgram/OpenRouter/ElevenLabs),
//! and multi-target `SessionOrchestrator`.

pub mod gemini;
pub mod openai_realtime;
pub mod orchestrator;
pub mod pipeline;
pub mod trait_api;

use std::sync::Arc;

use consttl_core::{EngineMode, SessionConfig};
use serde::{Deserialize, Serialize};
use thiserror::Error;

pub use gemini::GeminiLiveProvider;
pub use openai_realtime::OpenAiRealtimeProvider;
pub use orchestrator::{start_orchestrator, OrchestratorSessionHandle, StartOrchestratorArgs};
pub use pipeline::{
    synthesize_via_elevenlabs, translate_via_openai_chat, ChatTranslateRequest, DeepgramAsrProvider,
};
pub use trait_api::{
    interpreter_instructions, redact_secret, strip_replacement_runes, ProviderRunConfig,
    RealtimeProvider,
};

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("provider `{0}` is not configured (missing API key or local model)")]
    NotConfigured(String),
    #[error("unsupported language `{0}` for provider `{1}`")]
    UnsupportedLanguage(String, String),
    #[error("upstream connection error: {0}")]
    Transport(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderRole {
    /// End-to-end Realtime Speech-to-Speech (ASR + MT + TTS in one stream).
    RealtimeS2st,
    /// Streaming Speech-to-Text (ASR) and/or TTS.
    SpeechAsrTts,
    /// Multi-LLM Text Translation (MT) & Post-Session Notes.
    TextTranslation,
    /// Streaming Low-Latency TTS & Scribe ASR.
    VoiceTtsAsr,
    /// User-configured OpenAI-compatible Realtime / Chat / Audio endpoint.
    CustomCompatible,
    /// On-device ONNX / GGML local pipeline.
    LocalEmbedded,
    /// Mix-and-match stages across Local & Cloud providers.
    HybridMix,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GlossaryTerm {
    pub source: String,
    pub target: String,
}

/// Non-secret provider settings persisted in SQLite (API keys live strictly in OS Keychain).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderUserSettings {
    pub endpoint: Option<String>,
    pub model: Option<String>,
    pub voice: Option<String>,
    pub transcribe_model: Option<String>,
    /// Used by `custom` provider: `"openai_realtime" | "openai_chat" | "openai_audio"`.
    pub protocol: Option<String>,
    pub glossary: Vec<GlossaryTerm>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderDescriptor {
    pub id: String,
    pub display_name: String,
    /// Matches SVG asset basename under `assets/providers/<brandIcon>.svg` (from thesvg.org).
    pub brand_icon: String,
    pub engine: EngineMode,
    pub role: ProviderRole,
    pub description: String,
    pub default_endpoint: String,
    pub default_model: String,
    pub default_voice: Option<String>,
    pub requires_api_key: bool,
    pub supports_s2st: bool,
    pub supports_auto_lid: bool,
    pub supports_hotwords: bool,
    pub configured: bool,
    pub masked_key_preview: Option<String>,
    pub settings: ProviderUserSettings,
}

/// Resolve the live streaming `RealtimeProvider` implementation for a BYOK provider ID.
pub fn resolve_realtime_provider(
    provider_id: &str,
    mt_pair: Option<(String, String, String)>,
    tts_pair: Option<(String, String, String, String)>,
) -> Result<Arc<dyn RealtimeProvider>, ProviderError> {
    match provider_id {
        "gemini" => Ok(Arc::new(GeminiLiveProvider)),
        "openai" => Ok(Arc::new(OpenAiRealtimeProvider::new("openai"))),
        "grok" => Ok(Arc::new(OpenAiRealtimeProvider::new("grok"))),
        "custom" => Ok(Arc::new(OpenAiRealtimeProvider::new("custom"))),
        "deepgram" => {
            let mut dg = DeepgramAsrProvider::default();
            if let Some((ep, key, model)) = mt_pair {
                dg.mt_endpoint = Some(ep);
                dg.mt_api_key = Some(key);
                dg.mt_model = Some(model);
            }
            if let Some((ep, key, voice, model)) = tts_pair {
                dg.tts_endpoint = Some(ep);
                dg.tts_api_key = Some(key);
                dg.tts_voice = Some(voice);
                dg.tts_model = Some(model);
            }
            Ok(Arc::new(dg))
        }
        other => Err(ProviderError::NotConfigured(format!(
            "{other} requires a realtime S2ST or ASR pipeline provider"
        ))),
    }
}

/// Returns the built-in catalog of supported providers:
/// - BYOK Cloud: Google Gemini, OpenAI, xAI Grok, Deepgram, OpenRouter, ElevenLabs, Custom Provider
/// - Local "Download & Play" (ONNX/GGML) & Hybrid Mix & Match
///
/// Note: Intentionally excludes Groq and user-facing Demo/Simulation mode.
pub fn builtin_provider_catalog() -> Vec<ProviderDescriptor> {
    vec![
        ProviderDescriptor {
            id: "gemini".to_string(),
            display_name: "Google Gemini".to_string(),
            brand_icon: "gemini".to_string(),
            engine: EngineMode::Byok,
            role: ProviderRole::RealtimeS2st,
            description: "Gemini Live API — direct 16 kHz speech-to-speech interpreting with Auto-LID & voice replication.".to_string(),
            default_endpoint: "wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent".to_string(),
            default_model: "gemini-4-live-translate".to_string(),
            default_voice: None,
            requires_api_key: true,
            supports_s2st: true,
            supports_auto_lid: true,
            supports_hotwords: true,
            configured: false,
            masked_key_preview: None,
            settings: ProviderUserSettings::default(),
        },
        ProviderDescriptor {
            id: "openai".to_string(),
            display_name: "OpenAI".to_string(),
            brand_icon: "openai".to_string(),
            engine: EngineMode::Byok,
            role: ProviderRole::RealtimeS2st,
            description: "OpenAI Realtime API — low-latency S2ST (`gpt-realtime`) with parallel source transcription & server VAD.".to_string(),
            default_endpoint: "wss://api.openai.com/v1/realtime".to_string(),
            default_model: "gpt-realtime".to_string(),
            default_voice: Some("alloy".to_string()),
            requires_api_key: true,
            supports_s2st: true,
            supports_auto_lid: true,
            supports_hotwords: true,
            configured: false,
            masked_key_preview: None,
            settings: ProviderUserSettings::default(),
        },
        ProviderDescriptor {
            id: "grok".to_string(),
            display_name: "xAI Grok".to_string(),
            brand_icon: "grok".to_string(),
            engine: EngineMode::Byok,
            role: ProviderRole::RealtimeS2st,
            description: "xAI Grok Realtime Voice Agent & fast Grok LLM translation with OpenAI-compatible realtime framing.".to_string(),
            default_endpoint: "wss://api.x.ai/v1/realtime".to_string(),
            default_model: "grok-3-fast".to_string(),
            default_voice: Some("ara".to_string()),
            requires_api_key: true,
            supports_s2st: true,
            supports_auto_lid: true,
            supports_hotwords: true,
            configured: false,
            masked_key_preview: None,
            settings: ProviderUserSettings::default(),
        },
        ProviderDescriptor {
            id: "deepgram".to_string(),
            display_name: "Deepgram".to_string(),
            brand_icon: "deepgram".to_string(),
            engine: EngineMode::Byok,
            role: ProviderRole::SpeechAsrTts,
            description: "Nova-3 streaming ASR (multilingual + Indonesian) & Aura-2 ultra-low-latency TTS for modular/hybrid pipelines.".to_string(),
            default_endpoint: "wss://api.deepgram.com/v1/listen".to_string(),
            default_model: "nova-3".to_string(),
            default_voice: Some("aura-2-thalia-en".to_string()),
            requires_api_key: true,
            supports_s2st: false,
            supports_auto_lid: true,
            supports_hotwords: true,
            configured: false,
            masked_key_preview: None,
            settings: ProviderUserSettings::default(),
        },
        ProviderDescriptor {
            id: "openrouter".to_string(),
            display_name: "OpenRouter".to_string(),
            brand_icon: "openrouter".to_string(),
            engine: EngineMode::Byok,
            role: ProviderRole::TextTranslation,
            description: "Unified gateway to 200+ LLMs for low-cost streaming MT, OCR subtitle translation, and AI meeting notes.".to_string(),
            default_endpoint: "https://openrouter.ai/api/v1".to_string(),
            default_model: "google/gemini-2.5-flash".to_string(),
            default_voice: None,
            requires_api_key: true,
            supports_s2st: false,
            supports_auto_lid: true,
            supports_hotwords: true,
            configured: false,
            masked_key_preview: None,
            settings: ProviderUserSettings::default(),
        },
        ProviderDescriptor {
            id: "elevenlabs".to_string(),
            display_name: "ElevenLabs".to_string(),
            brand_icon: "elevenlabs".to_string(),
            engine: EngineMode::Byok,
            role: ProviderRole::VoiceTtsAsr,
            description: "Flash v2.5 streaming TTS (75 ms latency, 32 languages incl. Indonesian) & Scribe ASR.".to_string(),
            default_endpoint: "wss://api.elevenlabs.io/v1/text-to-speech".to_string(),
            default_model: "eleven_flash_v2_5".to_string(),
            default_voice: Some("JBFqnCBsd6RMkjVDRZzb".to_string()),
            requires_api_key: true,
            supports_s2st: false,
            supports_auto_lid: true,
            supports_hotwords: false,
            configured: false,
            masked_key_preview: None,
            settings: ProviderUserSettings::default(),
        },
        ProviderDescriptor {
            id: "custom".to_string(),
            display_name: "Custom Provider".to_string(),
            brand_icon: "custom".to_string(),
            engine: EngineMode::Byok,
            role: ProviderRole::CustomCompatible,
            description: "Bring any Azure OpenAI, self-hosted vLLM/Ollama, or OpenAI-compatible Realtime/Chat endpoint.".to_string(),
            default_endpoint: "https://api.example.com/v1".to_string(),
            default_model: "custom-model".to_string(),
            default_voice: None,
            requires_api_key: true,
            supports_s2st: true,
            supports_auto_lid: true,
            supports_hotwords: true,
            configured: false,
            masked_key_preview: None,
            settings: ProviderUserSettings {
                protocol: Some("openai_realtime".to_string()),
                ..ProviderUserSettings::default()
            },
        },
        ProviderDescriptor {
            id: "local".to_string(),
            display_name: "Local Download & Play".to_string(),
            brand_icon: "custom".to_string(),
            engine: EngineMode::Local,
            role: ProviderRole::LocalEmbedded,
            description: "100% offline embedded ONNX/GGML pipeline (Silero VAD + Sherpa/Whisper + Local NMT + Kokoro/Piper).".to_string(),
            default_endpoint: "local://embedded".to_string(),
            default_model: "pack-balanced".to_string(),
            default_voice: Some("kokoro-default".to_string()),
            requires_api_key: false,
            supports_s2st: true,
            supports_auto_lid: true,
            supports_hotwords: true,
            configured: false,
            masked_key_preview: None,
            settings: ProviderUserSettings::default(),
        },
        ProviderDescriptor {
            id: "hybrid".to_string(),
            display_name: "Hybrid Mix & Match".to_string(),
            brand_icon: "custom".to_string(),
            engine: EngineMode::Hybrid,
            role: ProviderRole::HybridMix,
            description: "Combine Local ASR/TTS with any BYOK Cloud MT provider (e.g. Local ASR + OpenRouter + ElevenLabs).".to_string(),
            default_endpoint: "hybrid://pipeline".to_string(),
            default_model: "custom-mix".to_string(),
            default_voice: None,
            requires_api_key: false,
            supports_s2st: true,
            supports_auto_lid: true,
            supports_hotwords: true,
            configured: false,
            masked_key_preview: None,
            settings: ProviderUserSettings::default(),
        },
    ]
}

/// Validates a requested session configuration before opening a live stream.
pub fn validate_session_config(cfg: &SessionConfig) -> Result<(), ProviderError> {
    if cfg.target_languages.is_empty() || cfg.target_languages.len() > 3 {
        return Err(ProviderError::UnsupportedLanguage(
            format!(
                "{} target languages (must be 1..=3)",
                cfg.target_languages.len()
            ),
            cfg.provider_id.clone(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_includes_all_requested_byok_providers_and_excludes_groq_and_demo() {
        let ids: Vec<String> = builtin_provider_catalog()
            .into_iter()
            .map(|p| p.id)
            .collect();
        for required in [
            "gemini",
            "openai",
            "grok",
            "deepgram",
            "openrouter",
            "elevenlabs",
            "custom",
        ] {
            assert!(ids.contains(&required.to_string()), "missing {required}");
        }
        assert!(!ids.contains(&"groq".to_string()));
        assert!(!ids.contains(&"demo".to_string()));
    }
}
