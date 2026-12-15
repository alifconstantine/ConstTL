//! Shared async provider trait, run configuration, prompt builders, and redaction helpers.

use std::time::Duration;

use async_trait::async_trait;
use consttl_core::CoreEvent;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

use crate::{GlossaryTerm, ProviderError};

#[derive(Debug, Clone)]
pub struct ProviderRunConfig {
    pub session_id: String,
    pub provider_id: String,
    pub api_key: String,
    pub endpoint: String,
    pub model: String,
    pub voice: Option<String>,
    pub transcribe_model: Option<String>,
    pub source_language: String,
    pub target_language: String,
    pub enable_tts: bool,
    pub glossary: Vec<GlossaryTerm>,
    pub setup_timeout: Duration,
    pub drain_idle_timeout: Duration,
    pub drain_grace_timeout: Duration,
    pub drain_max_timeout: Duration,
}

impl ProviderRunConfig {
    pub fn with_default_timeouts(
        session_id: String,
        provider_id: String,
        api_key: String,
        endpoint: String,
        model: String,
        source_language: String,
        target_language: String,
    ) -> Self {
        Self {
            session_id,
            provider_id,
            api_key,
            endpoint,
            model,
            voice: None,
            transcribe_model: None,
            source_language,
            target_language,
            enable_tts: true,
            glossary: Vec::new(),
            setup_timeout: Duration::from_secs(20),
            drain_idle_timeout: Duration::from_secs(3),
            drain_grace_timeout: Duration::from_secs(8),
            drain_max_timeout: Duration::from_secs(30),
        }
    }
}

#[async_trait]
pub trait RealtimeProvider: Send + Sync {
    fn id(&self) -> &str;

    async fn run(
        &self,
        cfg: ProviderRunConfig,
        audio_rx: mpsc::Receiver<Vec<u8>>,
        event_tx: mpsc::Sender<CoreEvent>,
        cancel: CancellationToken,
    ) -> Result<(), ProviderError>;
}

/// Scrubs both raw and URL-encoded occurrences of `secret` from upstream error messages.
pub fn redact_secret(text: &str, secret: &str) -> String {
    let trimmed = secret.trim();
    if trimmed.is_empty() {
        return text.to_string();
    }
    let encoded: String = url::form_urlencoded::byte_serialize(trimmed.as_bytes()).collect();
    text.replace(trimmed, "[redacted]")
        .replace(&encoded, "[redacted]")
}

/// Removes stray Unicode replacement characters emitted by some ASR streams.
pub fn strip_replacement_runes(text: &str) -> String {
    text.replace('\u{FFFD}', "")
}

pub fn language_display_name(code: &str) -> String {
    match code.trim().to_ascii_lowercase().as_str() {
        "id" | "id-id" => "Indonesian".to_string(),
        "en" | "en-us" => "English".to_string(),
        "ja" | "ja-jp" => "Japanese".to_string(),
        "ko" | "ko-kr" => "Korean".to_string(),
        "zh" | "zh-hans" | "zh-cn" => "Chinese (Simplified)".to_string(),
        "yue" | "yue-hant-hk" => "Cantonese".to_string(),
        "es" | "es-es" => "Spanish".to_string(),
        "fr" | "fr-fr" => "French".to_string(),
        "de" | "de-de" => "German".to_string(),
        "ar" | "ar-sa" => "Arabic".to_string(),
        "pt" | "pt-br" => "Portuguese".to_string(),
        "ru" | "ru-ru" => "Russian".to_string(),
        "vi" | "vi-vn" => "Vietnamese".to_string(),
        "th" | "th-th" => "Thai".to_string(),
        "ms" | "ms-my" => "Malay".to_string(),
        "auto" | "" => "the detected spoken language".to_string(),
        other => other.to_string(),
    }
}

/// Strict simultaneous-interpreter system prompt (ported from Luna + Glossary injection).
pub fn interpreter_instructions(
    source_code: &str,
    target_code: &str,
    glossary: &[GlossaryTerm],
) -> String {
    let source_name = language_display_name(source_code);
    let target_name = language_display_name(target_code);
    let mut prompt = format!(
        "You are a professional real-time simultaneous speech interpreter. \
         Translate every spoken utterance from {source_name} into natural, idiomatic {target_name}. \
         Output ONLY the {target_name} translation itself: never answer questions, never greet or converse with the speaker, \
         never add explanations or commentary, and never repeat the {source_name} source text. \
         Preserve numbers, proper nouns, technical terms, and speaker tone accurately. \
         If the input contains only silence or non-speech noise, remain silent."
    );

    if !glossary.is_empty() {
        prompt.push_str("\nTerminology glossary (follow these exact translations whenever heard):");
        for term in glossary.iter().take(32) {
            if !term.source.trim().is_empty() && !term.target.trim().is_empty() {
                prompt.push_str(&format!(
                    "\n- {} => {}",
                    term.source.trim(),
                    term.target.trim()
                ));
            }
        }
    }
    prompt
}

pub fn is_loopback_host(host: &str) -> bool {
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    host.parse::<std::net::IpAddr>()
        .is_ok_and(|ip| ip.is_loopback())
}
