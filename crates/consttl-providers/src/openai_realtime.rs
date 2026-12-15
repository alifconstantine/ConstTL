//! OpenAI Realtime API adapter — also powers xAI Grok Realtime (`wss://api.x.ai/v1/realtime`)
//! and Custom OpenAI-Compatible Realtime endpoints.
//!
//! Architecture ported from Luna-Translator's verified `providers/openai/adapter.go`:
//! - Stateful `16 kHz -> 24 kHz` continuous PCM16 upsampling via `LinearResampler16To24`.
//! - Sends `session.update` with `server_vad` (`interrupt_response: false`), parallel source
//!   transcription (`gpt-4o-mini-transcribe`), and strict interpreter instructions + Glossary terms.
//! - On stop: commits remaining audio if `>= 100 ms` (`2400` samples @ 24 kHz) and awaits `response.done`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use consttl_core::{CoreEvent, LinearResampler16To24, SessionState};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::sync::{mpsc, Notify};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::Message;
use tokio_util::sync::CancellationToken;
use url::Url;

use crate::trait_api::{
    interpreter_instructions, redact_secret, ProviderRunConfig, RealtimeProvider,
};
use crate::ProviderError;

pub const OPENAI_REALTIME_SAMPLE_RATE: u32 = 24_000;
const MIN_COMMIT_SAMPLES: usize = OPENAI_REALTIME_SAMPLE_RATE as usize / 10; // 100 ms

#[derive(Debug, Clone)]
pub struct OpenAiRealtimeProvider {
    provider_id: String,
}

impl OpenAiRealtimeProvider {
    pub fn new(provider_id: impl Into<String>) -> Self {
        Self {
            provider_id: provider_id.into(),
        }
    }
}

fn build_endpoint(raw: &str, model: &str) -> Result<String, ProviderError> {
    let mut parsed = Url::parse(raw.trim())
        .map_err(|_| ProviderError::Transport("invalid Realtime WebSocket URL".into()))?;
    if parsed.scheme() != "wss" && parsed.scheme() != "ws" {
        return Err(ProviderError::Transport(
            "Realtime endpoint must use wss:// or ws://".into(),
        ));
    }
    let has_model = parsed.query_pairs().any(|(k, _)| k == "model");
    if !has_model && !model.trim().is_empty() {
        parsed.query_pairs_mut().append_pair("model", model.trim());
    }
    Ok(parsed.to_string())
}

fn build_session_update(cfg: &ProviderRunConfig) -> Value {
    let transcribe_model = cfg
        .transcribe_model
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("gpt-4o-mini-transcribe");

    let mut transcription = json!({ "model": transcribe_model });
    if !cfg.source_language.trim().is_empty() && cfg.source_language != "auto" {
        transcription["language"] = json!(cfg.source_language.trim());
    }

    let input_audio = json!({
        "format": { "type": "audio/pcm", "rate": OPENAI_REALTIME_SAMPLE_RATE },
        "transcription": transcription,
        "turn_detection": {
            "type": "server_vad",
            "threshold": 0.5,
            "prefix_padding_ms": 300,
            "silence_duration_ms": 500,
            "create_response": true,
            "interrupt_response": false,
        }
    });

    let mut audio_cfg = json!({ "input": input_audio });
    let modalities = if cfg.enable_tts {
        let voice = cfg
            .voice
            .as_deref()
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .unwrap_or("alloy");
        audio_cfg["output"] = json!({
            "format": { "type": "audio/pcm", "rate": OPENAI_REALTIME_SAMPLE_RATE },
            "voice": voice,
        });
        vec!["audio"]
    } else {
        vec!["text"]
    };

    json!({
        "type": "session.update",
        "session": {
            "type": "realtime",
            "output_modalities": modalities,
            "instructions": interpreter_instructions(
                &cfg.source_language,
                &cfg.target_language,
                &cfg.glossary
            ),
            "audio": audio_cfg,
        }
    })
}

fn bytes_to_i16(bytes: &[u8]) -> Vec<i16> {
    bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&c| i16::from_le_bytes(c))
        .collect()
}

fn i16_to_bytes(samples: &[i16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(samples.len() * 2);
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

#[derive(Default)]
struct OpenAiState {
    server_committed: AtomicBool,
    response_active: AtomicBool,
    notify: Notify,
}

#[async_trait]
impl RealtimeProvider for OpenAiRealtimeProvider {
    fn id(&self) -> &str {
        &self.provider_id
    }

    async fn run(
        &self,
        cfg: ProviderRunConfig,
        mut audio_rx: mpsc::Receiver<Vec<u8>>,
        event_tx: mpsc::Sender<CoreEvent>,
        cancel: CancellationToken,
    ) -> Result<(), ProviderError> {
        if cfg.api_key.trim().is_empty() {
            return Err(ProviderError::NotConfigured(self.provider_id.clone()));
        }

        let endpoint = build_endpoint(&cfg.endpoint, &cfg.model)?;
        let mut req = endpoint
            .into_client_request()
            .map_err(|e| ProviderError::Transport(e.to_string()))?;
        let auth_val = HeaderValue::from_str(&format!("Bearer {}", cfg.api_key.trim()))
            .map_err(|_| ProviderError::Transport("invalid API key characters".into()))?;
        req.headers_mut().insert("Authorization", auth_val);

        let (ws_stream, _) = tokio_tungstenite::connect_async(req)
            .await
            .map_err(|e| ProviderError::Transport(redact_secret(&e.to_string(), &cfg.api_key)))?;
        let (mut ws_sink, mut ws_source) = ws_stream.split();

        let update = build_session_update(&cfg);
        ws_sink
            .send(Message::Text(update.to_string().into()))
            .await
            .map_err(|e| ProviderError::Transport(redact_secret(&e.to_string(), &cfg.api_key)))?;

        let _ = event_tx
            .send(CoreEvent::State {
                state: SessionState::Running,
            })
            .await;

        if cfg.enable_tts {
            let _ = event_tx
                .send(CoreEvent::AudioConfig {
                    target_language: cfg.target_language.clone(),
                    sample_rate: OPENAI_REALTIME_SAMPLE_RATE,
                    channels: 1,
                })
                .await;
        }

        let state = Arc::new(OpenAiState::default());
        let reader_state = Arc::clone(&state);
        let reader_tx = event_tx.clone();
        let target_lang = cfg.target_language.clone();
        let enable_tts = cfg.enable_tts;
        let provider_tag = self.provider_id.clone();
        let api_key_for_redact = cfg.api_key.clone();
        let reader_cancel = cancel.clone();

        let reader_handle = tokio::spawn(async move {
            let mut src_seq: u64 = 1;
            let mut tgt_seq: u64 = 1;
            let mut src_buf = String::new();
            let mut tgt_buf = String::new();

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
                let text = match msg {
                    Message::Text(t) => t.to_string(),
                    Message::Close(_) => break,
                    _ => continue,
                };
                let Ok(payload) = serde_json::from_str::<Value>(&text) else {
                    continue;
                };
                let ev_type = payload.get("type").and_then(Value::as_str).unwrap_or("");

                match ev_type {
                    "input_audio_buffer.committed" => {
                        reader_state.server_committed.store(true, Ordering::SeqCst);
                    }
                    "response.created" => {
                        reader_state.response_active.store(true, Ordering::SeqCst);
                    }
                    "response.done" => {
                        reader_state.response_active.store(false, Ordering::SeqCst);
                        reader_state.notify.notify_waiters();
                    }
                    "conversation.item.input_audio_transcription.delta" => {
                        if let Some(delta) = payload.get("delta").and_then(Value::as_str) {
                            src_buf.push_str(delta);
                            let _ = reader_tx
                                .send(CoreEvent::SourceUpdate {
                                    segment_id: format!("{provider_tag}-s{src_seq}"),
                                    text: src_buf.clone(),
                                    start_ms: None,
                                    end_ms: None,
                                })
                                .await;
                        }
                    }
                    "conversation.item.input_audio_transcription.completed" => {
                        let transcript = payload
                            .get("transcript")
                            .and_then(Value::as_str)
                            .unwrap_or(&src_buf)
                            .trim()
                            .to_string();
                        if !transcript.is_empty() {
                            let _ = reader_tx
                                .send(CoreEvent::SourceDone {
                                    segment_id: format!("{provider_tag}-s{src_seq}"),
                                    text: transcript,
                                    start_ms: None,
                                    end_ms: None,
                                })
                                .await;
                            src_seq += 1;
                        }
                        src_buf.clear();
                    }
                    "response.output_audio_transcript.delta"
                    | "response.audio_transcript.delta"
                    | "response.text.delta" => {
                        if let Some(delta) = payload.get("delta").and_then(Value::as_str) {
                            tgt_buf.push_str(delta);
                            let _ = reader_tx
                                .send(CoreEvent::TranslationUpdate {
                                    segment_id: format!("{provider_tag}-t{tgt_seq}"),
                                    target_language: target_lang.clone(),
                                    text: tgt_buf.clone(),
                                })
                                .await;
                        }
                    }
                    "response.output_audio_transcript.done"
                    | "response.audio_transcript.done"
                    | "response.text.done" => {
                        let final_txt = payload
                            .get("transcript")
                            .or_else(|| payload.get("text"))
                            .and_then(Value::as_str)
                            .unwrap_or(&tgt_buf)
                            .trim()
                            .to_string();
                        if !final_txt.is_empty() {
                            let _ = reader_tx
                                .send(CoreEvent::TranslationDone {
                                    segment_id: format!("{provider_tag}-t{tgt_seq}"),
                                    target_language: target_lang.clone(),
                                    text: final_txt,
                                })
                                .await;
                            tgt_seq += 1;
                        }
                        tgt_buf.clear();
                    }
                    "response.output_audio.delta" | "response.audio.delta" if enable_tts => {
                        if let Some(b64) = payload.get("delta").and_then(Value::as_str) {
                            if !b64.is_empty() {
                                let approx_bytes = (b64.len() * 3) / 4;
                                let duration_ms = (approx_bytes as f32)
                                    / ((OPENAI_REALTIME_SAMPLE_RATE as f32 * 2.0) / 1000.0);
                                let _ = reader_tx
                                    .send(CoreEvent::AudioChunk {
                                        segment_id: format!("{provider_tag}-t{tgt_seq}"),
                                        target_language: target_lang.clone(),
                                        pcm_base64: b64.to_string(),
                                        duration_ms,
                                    })
                                    .await;
                            }
                        }
                    }
                    "error" => {
                        let msg = payload
                            .get("error")
                            .and_then(|e| e.get("message"))
                            .and_then(Value::as_str)
                            .unwrap_or("upstream realtime error");
                        let _ = reader_tx
                            .send(CoreEvent::Error {
                                code: "provider_error".into(),
                                message: redact_secret(msg, &api_key_for_redact),
                            })
                            .await;
                        reader_state.response_active.store(false, Ordering::SeqCst);
                        reader_state.notify.notify_waiters();
                    }
                    _ => {}
                }
            }
            Ok(())
        });

        let mut resampler = LinearResampler16To24::new();
        let mut uncommitted_samples: usize = 0;

        loop {
            let chunk = tokio::select! {
                _ = cancel.cancelled() => break,
                chunk = audio_rx.recv() => chunk,
            };
            let Some(pcm16) = chunk else {
                // Graceful stop: flush resampler, commit uncommitted audio if >= 100ms, drain response.
                let _ = event_tx
                    .send(CoreEvent::State {
                        state: SessionState::Draining,
                    })
                    .await;
                let tail = resampler.flush();
                if !tail.is_empty() {
                    let tail_bytes = i16_to_bytes(&tail);
                    let msg = json!({
                        "type": "input_audio_buffer.append",
                        "audio": BASE64.encode(&tail_bytes),
                    });
                    let _ = ws_sink.send(Message::Text(msg.to_string().into())).await;
                    uncommitted_samples += tail.len();
                }

                if state.server_committed.swap(false, Ordering::SeqCst) {
                    uncommitted_samples = 0;
                }
                if uncommitted_samples >= MIN_COMMIT_SAMPLES {
                    let _ = ws_sink
                        .send(Message::Text(
                            json!({"type": "input_audio_buffer.commit"})
                                .to_string()
                                .into(),
                        ))
                        .await;
                    if !state.response_active.load(Ordering::SeqCst) {
                        state.response_active.store(true, Ordering::SeqCst);
                        let _ = ws_sink
                            .send(Message::Text(
                                json!({"type": "response.create"}).to_string().into(),
                            ))
                            .await;
                    }
                }

                let deadline = tokio::time::Instant::now() + cfg.drain_max_timeout;
                while state.response_active.load(Ordering::SeqCst) {
                    tokio::select! {
                        _ = cancel.cancelled() => break,
                        _ = tokio::time::sleep_until(deadline) => break,
                        _ = state.notify.notified() => {}
                    }
                }
                break;
            };

            if pcm16.is_empty() {
                continue;
            }
            if !pcm16.len().is_multiple_of(2) {
                return Err(ProviderError::Transport(
                    "invalid PCM16 frame: odd byte length".into(),
                ));
            }
            let samples16 = bytes_to_i16(&pcm16);
            let samples24 = resampler.process(&samples16);
            if samples24.is_empty() {
                continue;
            }
            let bytes24 = i16_to_bytes(&samples24);
            let append = json!({
                "type": "input_audio_buffer.append",
                "audio": BASE64.encode(&bytes24),
            });
            ws_sink
                .send(Message::Text(append.to_string().into()))
                .await
                .map_err(|e| {
                    ProviderError::Transport(redact_secret(&e.to_string(), &cfg.api_key))
                })?;

            uncommitted_samples += samples24.len();
            if state.server_committed.swap(false, Ordering::SeqCst) {
                uncommitted_samples = 0;
            }
        }

        let _ = ws_sink.close().await;
        cancel.cancel();
        let reader_res = reader_handle
            .await
            .map_err(|e| ProviderError::Transport(e.to_string()))?;
        reader_res?;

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
    use crate::GlossaryTerm;
    use std::time::Duration;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn openai_and_grok_realtime_adapter_resamples_and_commits_cleanly() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();

            let update = ws.next().await.unwrap().unwrap();
            let ujson: Value = serde_json::from_str(update.to_text().unwrap()).unwrap();
            assert_eq!(ujson["type"], "session.update");
            assert!(ujson["session"]["instructions"]
                .as_str()
                .unwrap()
                .contains("constTL => constTL"));

            // Receive 160ms of 16kHz PCM -> 24kHz resampled buffer
            let append = ws.next().await.unwrap().unwrap();
            let ajson: Value = serde_json::from_str(append.to_text().unwrap()).unwrap();
            assert_eq!(ajson["type"], "input_audio_buffer.append");

            // Expect commit + response.create on stop
            let commit = ws.next().await.unwrap().unwrap();
            assert_eq!(
                serde_json::from_str::<Value>(commit.to_text().unwrap()).unwrap()["type"],
                "input_audio_buffer.commit"
            );
            let create = ws.next().await.unwrap().unwrap();
            assert_eq!(
                serde_json::from_str::<Value>(create.to_text().unwrap()).unwrap()["type"],
                "response.create"
            );

            for ev in [
                json!({"type": "response.created"}),
                json!({"type": "conversation.item.input_audio_transcription.completed", "transcript": "Good afternoon"}),
                json!({"type": "response.output_audio_transcript.done", "transcript": "Selamat siang"}),
                json!({"type": "response.output_audio.delta", "delta": BASE64.encode([0u8; 480])}),
                json!({"type": "response.done"}),
            ] {
                ws.send(Message::Text(ev.to_string().into())).await.unwrap();
            }
            let _ = ws.close(None).await;
        });

        let mut cfg = ProviderRunConfig::with_default_timeouts(
            "s-grok".into(),
            "grok".into(),
            "xai-test-key".into(),
            format!("ws://{addr}"),
            "grok-3-fast".into(),
            "en".into(),
            "id".into(),
        );
        cfg.glossary = vec![GlossaryTerm {
            source: "constTL".into(),
            target: "constTL".into(),
        }];
        cfg.drain_max_timeout = Duration::from_secs(5);

        let (audio_tx, audio_rx) = mpsc::channel(8);
        let (event_tx, mut event_rx) = mpsc::channel(32);
        let cancel = CancellationToken::new();

        let provider = OpenAiRealtimeProvider::new("grok");
        let run_handle =
            tokio::spawn(async move { provider.run(cfg, audio_rx, event_tx, cancel).await });

        // Send 150ms of 16kHz PCM16 (4800 bytes -> >= 100ms @ 24kHz)
        audio_tx.send(vec![0u8; 4_800]).await.unwrap();
        drop(audio_tx);

        let mut saw_src = false;
        let mut saw_tgt = false;
        let mut saw_aud = false;
        while let Some(ev) = event_rx.recv().await {
            match ev {
                CoreEvent::SourceDone { text, .. } if text == "Good afternoon" => saw_src = true,
                CoreEvent::TranslationDone { text, .. } if text == "Selamat siang" => {
                    saw_tgt = true
                }
                CoreEvent::AudioChunk { .. } => saw_aud = true,
                _ => {}
            }
        }

        run_handle.await.unwrap().unwrap();
        server.await.unwrap();
        assert!(saw_src && saw_tgt && saw_aud);
    }
}
