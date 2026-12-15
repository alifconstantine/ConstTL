//! Modular BYOK streaming pipeline adapters:
//! - Deepgram Nova-3 streaming ASR (`wss://api.deepgram.com/v1/listen`)
//! - OpenRouter & Custom OpenAI-compatible Chat MT (`POST /chat/completions`)
//! - ElevenLabs Flash v2.5 streaming TTS (`POST /v1/text-to-speech/{voice}?output_format=pcm_24000`)

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use consttl_core::{CoreEvent, SessionState};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;
use tokio_util::sync::CancellationToken;
use url::Url;

use crate::trait_api::{
    interpreter_instructions, redact_secret, ProviderRunConfig, RealtimeProvider,
};
use crate::{GlossaryTerm, ProviderError};

pub const ELEVENLABS_OUTPUT_SAMPLE_RATE: u32 = 24_000;

#[derive(Debug, Clone, Copy)]
pub struct ChatTranslateRequest<'a> {
    pub endpoint_base: &'a str,
    pub api_key: &'a str,
    pub model: &'a str,
    pub source_lang: &'a str,
    pub target_lang: &'a str,
    pub glossary: &'a [GlossaryTerm],
    pub text: &'a str,
}

/// Translate a single finalized utterance using OpenRouter or any OpenAI-compatible `/chat/completions` API.
pub async fn translate_via_openai_chat(
    client: &reqwest::Client,
    req: ChatTranslateRequest<'_>,
) -> Result<String, ProviderError> {
    if req.api_key.trim().is_empty() {
        return Err(ProviderError::NotConfigured("chat_mt".into()));
    }
    let url = if req
        .endpoint_base
        .trim_end_matches('/')
        .ends_with("/chat/completions")
    {
        req.endpoint_base.trim().to_string()
    } else {
        format!(
            "{}/chat/completions",
            req.endpoint_base.trim_end_matches('/')
        )
    };

    let body = json!({
        "model": req.model.trim(),
        "temperature": 0.1,
        "messages": [
            { "role": "system", "content": interpreter_instructions(req.source_lang, req.target_lang, req.glossary) },
            { "role": "user", "content": req.text }
        ]
    });

    let resp = client
        .post(&url)
        .bearer_auth(req.api_key.trim())
        .header("HTTP-Referer", "https://github.com/alifconstantine/ConstTL")
        .header("X-Title", "constTL")
        .json(&body)
        .send()
        .await
        .map_err(|e| ProviderError::Transport(redact_secret(&e.to_string(), req.api_key)))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body_txt = resp.text().await.unwrap_or_default();
        return Err(ProviderError::Transport(format!(
            "MT HTTP {status}: {}",
            redact_secret(&body_txt, req.api_key)
        )));
    }

    let parsed: Value = resp
        .json()
        .await
        .map_err(|e| ProviderError::Transport(e.to_string()))?;
    let content = parsed["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string();
    Ok(content)
}

/// Synthesize translated text into raw 24 kHz mono PCM16 LE via ElevenLabs Flash v2.5.
pub async fn synthesize_via_elevenlabs(
    client: &reqwest::Client,
    endpoint_base: &str,
    api_key: &str,
    voice_id: &str,
    model_id: &str,
    text: &str,
) -> Result<Vec<u8>, ProviderError> {
    if api_key.trim().is_empty() {
        return Err(ProviderError::NotConfigured("elevenlabs".into()));
    }
    let http_base = endpoint_base
        .trim()
        .replace("wss://", "https://")
        .replace("ws://", "http://");
    let voice = if voice_id.trim().is_empty() {
        "JBFqnCBsd6RMkjVDRZzb"
    } else {
        voice_id.trim()
    };
    let url = format!(
        "{}/{voice}?output_format=pcm_24000",
        http_base.trim_end_matches('/')
    );
    let body = json!({
        "text": text,
        "model_id": if model_id.trim().is_empty() { "eleven_flash_v2_5" } else { model_id.trim() },
    });

    let resp = client
        .post(&url)
        .header("xi-api-key", api_key.trim())
        .json(&body)
        .send()
        .await
        .map_err(|e| ProviderError::Transport(redact_secret(&e.to_string(), api_key)))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body_txt = resp.text().await.unwrap_or_default();
        return Err(ProviderError::Transport(format!(
            "ElevenLabs HTTP {status}: {}",
            redact_secret(&body_txt, api_key)
        )));
    }
    let bytes = resp
        .bytes()
        .await
        .map_err(|e| ProviderError::Transport(e.to_string()))?;
    Ok(bytes.to_vec())
}

/// Deepgram Nova-3 streaming ASR provider (can run standalone for source captions or paired with MT + TTS).
#[derive(Debug, Clone, Default)]
pub struct DeepgramAsrProvider {
    /// Optional downstream MT config (e.g. OpenRouter or Custom Chat).
    pub mt_endpoint: Option<String>,
    pub mt_api_key: Option<String>,
    pub mt_model: Option<String>,
    /// Optional downstream TTS config (e.g. ElevenLabs).
    pub tts_endpoint: Option<String>,
    pub tts_api_key: Option<String>,
    pub tts_voice: Option<String>,
    pub tts_model: Option<String>,
}

fn build_deepgram_ws_url(cfg: &ProviderRunConfig) -> Result<String, ProviderError> {
    let mut parsed = Url::parse(cfg.endpoint.trim())
        .map_err(|_| ProviderError::Transport("invalid Deepgram WebSocket URL".into()))?;
    let model = if cfg.model.trim().is_empty() {
        "nova-3"
    } else {
        cfg.model.trim()
    };
    {
        let mut pairs = parsed.query_pairs_mut();
        pairs.append_pair("model", model);
        pairs.append_pair("encoding", "linear16");
        pairs.append_pair("sample_rate", "16000");
        pairs.append_pair("channels", "1");
        pairs.append_pair("interim_results", "true");
        pairs.append_pair("smart_format", "true");
        if cfg.source_language == "auto" || cfg.source_language.trim().is_empty() {
            pairs.append_pair("detect_language", "true");
        } else {
            pairs.append_pair("language", cfg.source_language.trim());
        }
    }
    Ok(parsed.to_string())
}

#[async_trait]
impl RealtimeProvider for DeepgramAsrProvider {
    fn id(&self) -> &str {
        "deepgram"
    }

    async fn run(
        &self,
        cfg: ProviderRunConfig,
        mut audio_rx: mpsc::Receiver<Vec<u8>>,
        event_tx: mpsc::Sender<CoreEvent>,
        cancel: CancellationToken,
    ) -> Result<(), ProviderError> {
        if cfg.api_key.trim().is_empty() {
            return Err(ProviderError::NotConfigured("deepgram".into()));
        }

        let ws_url = build_deepgram_ws_url(&cfg)?;
        let mut req = ws_url
            .into_client_request()
            .map_err(|e| ProviderError::Transport(e.to_string()))?;
        let auth_val = HeaderValue::from_str(&format!("Token {}", cfg.api_key.trim()))
            .map_err(|_| ProviderError::Transport("invalid Deepgram API key".into()))?;
        req.headers_mut().insert("Authorization", auth_val);

        let (ws_stream, _) = tokio_tungstenite::connect_async(req)
            .await
            .map_err(|e| ProviderError::Transport(redact_secret(&e.to_string(), &cfg.api_key)))?;
        let (mut ws_sink, mut ws_source) = ws_stream.split();

        let _ = event_tx
            .send(CoreEvent::State {
                state: SessionState::Running,
            })
            .await;

        let http_client = reqwest::Client::new();
        let mt_cfg = self.mt_endpoint.clone().zip(self.mt_api_key.clone());
        let mt_model = self
            .mt_model
            .clone()
            .unwrap_or_else(|| "google/gemini-2.5-flash".to_string());
        let tts_cfg = self.tts_endpoint.clone().zip(self.tts_api_key.clone());
        let tts_voice = self.tts_voice.clone().unwrap_or_default();
        let tts_model = self
            .tts_model
            .clone()
            .unwrap_or_else(|| "eleven_flash_v2_5".to_string());

        let reader_tx = event_tx.clone();
        let reader_cancel = cancel.clone();
        let source_lang = cfg.source_language.clone();
        let target_lang = cfg.target_language.clone();
        let glossary = cfg.glossary.clone();
        let enable_tts = cfg.enable_tts;
        let api_key_for_redact = cfg.api_key.clone();

        let reader_handle = tokio::spawn(async move {
            let mut seg_seq: u64 = 1;
            let mut audio_cfg_sent = false;

            loop {
                let next_msg = tokio::select! {
                    _ = reader_cancel.cancelled() => break,
                    msg = ws_source.next() => msg,
                };
                let Some(msg) = next_msg else { break };
                let msg = match msg {
                    Ok(m) => m,
                    Err(e) => {
                        return Err(ProviderError::Transport(redact_secret(
                            &e.to_string(),
                            &api_key_for_redact,
                        )));
                    }
                };
                let Message::Text(text) = msg else {
                    if matches!(msg, Message::Close(_)) {
                        break;
                    }
                    continue;
                };
                let Ok(payload) = serde_json::from_str::<Value>(&text) else {
                    continue;
                };
                let transcript = payload["channel"]["alternatives"][0]["transcript"]
                    .as_str()
                    .unwrap_or_default()
                    .trim();
                if transcript.is_empty() {
                    continue;
                }
                let is_final = payload["is_final"].as_bool().unwrap_or(false);
                let seg_id = format!("dg-s{seg_seq}");

                if !is_final {
                    let _ = reader_tx
                        .send(CoreEvent::SourceUpdate {
                            segment_id: seg_id,
                            text: transcript.to_string(),
                            start_ms: None,
                            end_ms: None,
                        })
                        .await;
                    continue;
                }

                let _ = reader_tx
                    .send(CoreEvent::SourceDone {
                        segment_id: seg_id.clone(),
                        text: transcript.to_string(),
                        start_ms: None,
                        end_ms: None,
                    })
                    .await;

                if let Some((ref mt_ep, ref mt_key)) = mt_cfg {
                    match translate_via_openai_chat(
                        &http_client,
                        ChatTranslateRequest {
                            endpoint_base: mt_ep,
                            api_key: mt_key,
                            model: &mt_model,
                            source_lang: &source_lang,
                            target_lang: &target_lang,
                            glossary: &glossary,
                            text: transcript,
                        },
                    )
                    .await
                    {
                        Ok(translated) if !translated.is_empty() => {
                            let _ = reader_tx
                                .send(CoreEvent::TranslationDone {
                                    segment_id: seg_id.clone(),
                                    target_language: target_lang.clone(),
                                    text: translated.clone(),
                                })
                                .await;

                            if enable_tts {
                                if let Some((ref tts_ep, ref tts_key)) = tts_cfg {
                                    if let Ok(pcm) = synthesize_via_elevenlabs(
                                        &http_client,
                                        tts_ep,
                                        tts_key,
                                        &tts_voice,
                                        &tts_model,
                                        &translated,
                                    )
                                    .await
                                    {
                                        if !pcm.is_empty() {
                                            if !audio_cfg_sent {
                                                audio_cfg_sent = true;
                                                let _ = reader_tx
                                                    .send(CoreEvent::AudioConfig {
                                                        target_language: target_lang.clone(),
                                                        sample_rate: ELEVENLABS_OUTPUT_SAMPLE_RATE,
                                                        channels: 1,
                                                    })
                                                    .await;
                                            }
                                            let duration_ms = (pcm.len() as f32)
                                                / ((ELEVENLABS_OUTPUT_SAMPLE_RATE as f32 * 2.0)
                                                    / 1000.0);
                                            let _ = reader_tx
                                                .send(CoreEvent::AudioChunk {
                                                    segment_id: seg_id.clone(),
                                                    target_language: target_lang.clone(),
                                                    pcm_base64: BASE64.encode(&pcm),
                                                    duration_ms,
                                                })
                                                .await;
                                        }
                                    }
                                }
                            }
                        }
                        Ok(_) => {}
                        Err(err) => {
                            let _ = reader_tx
                                .send(CoreEvent::Error {
                                    code: "mt_error".into(),
                                    message: err.to_string(),
                                })
                                .await;
                        }
                    }
                }
                seg_seq += 1;
            }
            Ok(())
        });

        while let Some(pcm) = tokio::select! {
            _ = cancel.cancelled() => None,
            chunk = audio_rx.recv() => chunk,
        } {
            if pcm.is_empty() {
                continue;
            }
            ws_sink
                .send(Message::Binary(pcm.into()))
                .await
                .map_err(|e| {
                    ProviderError::Transport(redact_secret(&e.to_string(), &cfg.api_key))
                })?;
        }

        let _ = event_tx
            .send(CoreEvent::State {
                state: SessionState::Draining,
            })
            .await;
        let _ = ws_sink
            .send(Message::Text(
                json!({"type": "CloseStream"}).to_string().into(),
            ))
            .await;
        let _ = ws_sink.close().await;

        let _ = tokio::time::timeout(cfg.drain_idle_timeout, reader_handle).await;
        let _ = event_tx
            .send(CoreEvent::State {
                state: SessionState::Finished,
            })
            .await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn deepgram_asr_adapter_streams_binary_pcm_and_emits_transcripts() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();

            let bin = ws.next().await.unwrap().unwrap();
            assert!(matches!(bin, Message::Binary(_)));

            let reply = json!({
                "is_final": true,
                "channel": { "alternatives": [{ "transcript": "Testing Deepgram Nova" }] }
            });
            ws.send(Message::Text(reply.to_string().into()))
                .await
                .unwrap();

            let close_msg = ws.next().await.unwrap().unwrap();
            assert_eq!(
                serde_json::from_str::<Value>(close_msg.to_text().unwrap()).unwrap()["type"],
                "CloseStream"
            );
            let _ = ws.close(None).await;
        });

        let mut cfg = ProviderRunConfig::with_default_timeouts(
            "s-dg".into(),
            "deepgram".into(),
            "dg-test-key".into(),
            format!("ws://{addr}/v1/listen"),
            "nova-3".into(),
            "en".into(),
            "id".into(),
        );
        cfg.drain_idle_timeout = Duration::from_millis(200);

        let (audio_tx, audio_rx) = mpsc::channel(8);
        let (event_tx, mut event_rx) = mpsc::channel(16);
        let cancel = CancellationToken::new();

        let provider = DeepgramAsrProvider::default();
        let handle =
            tokio::spawn(async move { provider.run(cfg, audio_rx, event_tx, cancel).await });

        audio_tx.send(vec![0u8; 640]).await.unwrap();
        drop(audio_tx);

        let mut saw_src = false;
        while let Some(ev) = event_rx.recv().await {
            if let CoreEvent::SourceDone { text, .. } = ev {
                if text == "Testing Deepgram Nova" {
                    saw_src = true;
                }
            }
        }
        handle.await.unwrap().unwrap();
        server.await.unwrap();
        assert!(saw_src);
    }
}
