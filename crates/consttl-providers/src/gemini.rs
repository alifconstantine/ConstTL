//! Google Gemini Live API (`BidiGenerateContent`) real-time speech-to-speech adapter.
//!
//! Architecture ported from Luna-Translator's verified `providers/gemini/adapter.go`:
//! - Direct 16 kHz mono PCM16 LE streaming (`audio/pcm;rate=16000`, zero resampling).
//! - Waits for `setupComplete` before forwarding any audio.
//! - Uses `translationConfig` (`targetLanguageCode`, `echoTargetLanguage: false`) + optional preset voice.
//! - Emits `AudioConfig(24000, 1)`, `SourceUpdate/Done`, `TranslationUpdate/Done`, and `AudioChunk`.
//! - Sends `realtimeInput.audioStreamEnd: true` on stop and performs a bounded drain.
//! - Strictly redacts API keys from all error surfaces and enforces `wss://` outside loopback.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use consttl_core::{CoreEvent, SessionState};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::sync::{mpsc, Notify};
use tokio_tungstenite::tungstenite::Message;
use tokio_util::sync::CancellationToken;
use url::Url;

use crate::trait_api::{is_loopback_host, redact_secret, ProviderRunConfig, RealtimeProvider};
use crate::ProviderError;

pub const GEMINI_OUTPUT_SAMPLE_RATE: u32 = 24_000;
const INPUT_MIME_TYPE: &str = "audio/pcm;rate=16000";

#[derive(Debug, Default)]
pub struct GeminiLiveProvider;

fn map_bcp47(code: &str) -> String {
    match code.trim().to_ascii_lowercase().as_str() {
        "zh" => "zh-Hans".to_string(),
        "pt" => "pt-BR".to_string(),
        "id" => "id-ID".to_string(),
        "" => "en".to_string(),
        other => other.to_string(),
    }
}

fn build_endpoint(raw_endpoint: &str, api_key: &str) -> Result<String, ProviderError> {
    let mut parsed = Url::parse(raw_endpoint.trim())
        .map_err(|_| ProviderError::Transport("invalid Gemini Live endpoint URL".into()))?;
    match parsed.scheme() {
        "wss" => {}
        "ws" => {
            let host = parsed.host_str().unwrap_or_default();
            if !is_loopback_host(host) {
                return Err(ProviderError::Transport(
                    "ws:// Gemini Live endpoint is only allowed for loopback hosts".into(),
                ));
            }
        }
        _ => {
            return Err(ProviderError::Transport(
                "Gemini Live endpoint must use wss://".into(),
            ));
        }
    }
    parsed.query_pairs_mut().append_pair("key", api_key.trim());
    Ok(parsed.to_string())
}

fn build_setup_payload(cfg: &ProviderRunConfig) -> Value {
    let model = cfg.model.trim().trim_start_matches("models/");
    let model_name = if model.is_empty() {
        "gemini-4-live-translate"
    } else {
        model
    };

    let mut generation = json!({
        "responseModalities": if cfg.enable_tts { vec!["AUDIO"] } else { vec!["TEXT"] },
        "translationConfig": {
            "targetLanguageCode": map_bcp47(&cfg.target_language),
            "echoTargetLanguage": false,
        }
    });

    if let Some(voice) = cfg
        .voice
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
    {
        generation["speechConfig"] = json!({
            "voiceConfig": {
                "prebuiltVoiceConfig": { "voiceName": voice }
            }
        });
    }

    json!({
        "setup": {
            "model": format!("models/{model_name}"),
            "generationConfig": generation,
            "inputAudioTranscription": {},
            "outputAudioTranscription": {},
        }
    })
}

#[derive(Default)]
struct GeminiStreamState {
    setup_complete: AtomicBool,
    setup_notify: Notify,
    pending_turn: AtomicBool,
    awaiting_response: AtomicBool,
    activity_notify: Notify,
}

#[async_trait]
impl RealtimeProvider for GeminiLiveProvider {
    fn id(&self) -> &str {
        "gemini"
    }

    async fn run(
        &self,
        cfg: ProviderRunConfig,
        mut audio_rx: mpsc::Receiver<Vec<u8>>,
        event_tx: mpsc::Sender<CoreEvent>,
        cancel: CancellationToken,
    ) -> Result<(), ProviderError> {
        if cfg.api_key.trim().is_empty() {
            return Err(ProviderError::NotConfigured("gemini".into()));
        }

        let endpoint = build_endpoint(&cfg.endpoint, &cfg.api_key)?;
        let (ws_stream, _) = tokio_tungstenite::connect_async(&endpoint)
            .await
            .map_err(|e| ProviderError::Transport(redact_secret(&e.to_string(), &cfg.api_key)))?;

        let (mut ws_sink, mut ws_source) = ws_stream.split();

        let setup = build_setup_payload(&cfg);
        ws_sink
            .send(Message::Text(setup.to_string().into()))
            .await
            .map_err(|e| ProviderError::Transport(redact_secret(&e.to_string(), &cfg.api_key)))?;

        let _ = event_tx
            .send(CoreEvent::State {
                state: SessionState::Connecting,
            })
            .await;

        let state = Arc::new(GeminiStreamState::default());
        let reader_state = Arc::clone(&state);
        let reader_tx = event_tx.clone();
        let target_lang = cfg.target_language.clone();
        let enable_tts = cfg.enable_tts;
        let api_key_for_redact = cfg.api_key.clone();
        let reader_cancel = cancel.clone();

        let reader_handle = tokio::spawn(async move {
            let mut turn_idx: u64 = 1;
            let mut source_buf = String::new();
            let mut trans_buf = String::new();
            let mut audio_cfg_sent = false;

            loop {
                let next_msg = tokio::select! {
                    _ = reader_cancel.cancelled() => break,
                    msg = ws_source.next() => msg,
                };
                let Some(msg) = next_msg else {
                    break;
                };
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
                    Message::Binary(b) => String::from_utf8_lossy(&b).to_string(),
                    Message::Close(_) => break,
                    Message::Ping(_) | Message::Pong(_) | Message::Frame(_) => continue,
                };

                let Ok(payload) = serde_json::from_str::<Value>(&text) else {
                    continue;
                };

                if payload.get("setupComplete").is_some() {
                    reader_state.setup_complete.store(true, Ordering::SeqCst);
                    reader_state.setup_notify.notify_waiters();
                    let _ = reader_tx
                        .send(CoreEvent::State {
                            state: SessionState::Running,
                        })
                        .await;
                    continue;
                }

                let Some(sc) = payload.get("serverContent") else {
                    continue;
                };

                reader_state
                    .awaiting_response
                    .store(false, Ordering::SeqCst);
                reader_state.activity_notify.notify_waiters();

                let seg_id = format!("gemini-t{turn_idx}");

                if let Some(in_txt) = sc
                    .get("inputTranscription")
                    .and_then(|v| v.get("text"))
                    .and_then(Value::as_str)
                {
                    if !in_txt.is_empty() {
                        source_buf.push_str(in_txt);
                        let _ = reader_tx
                            .send(CoreEvent::SourceUpdate {
                                segment_id: seg_id.clone(),
                                text: source_buf.clone(),
                                start_ms: None,
                                end_ms: None,
                            })
                            .await;
                    }
                }

                if let Some(out_txt) = sc
                    .get("outputTranscription")
                    .and_then(|v| v.get("text"))
                    .and_then(Value::as_str)
                {
                    if !out_txt.is_empty() {
                        reader_state.pending_turn.store(true, Ordering::SeqCst);
                        trans_buf.push_str(out_txt);
                        let _ = reader_tx
                            .send(CoreEvent::TranslationUpdate {
                                segment_id: seg_id.clone(),
                                target_language: target_lang.clone(),
                                text: trans_buf.clone(),
                            })
                            .await;
                    }
                }

                if let Some(parts) = sc
                    .get("modelTurn")
                    .and_then(|v| v.get("parts"))
                    .and_then(Value::as_array)
                {
                    for part in parts {
                        if let Some(t) = part.get("text").and_then(Value::as_str) {
                            if !t.is_empty() {
                                reader_state.pending_turn.store(true, Ordering::SeqCst);
                                trans_buf.push_str(t);
                                let _ = reader_tx
                                    .send(CoreEvent::TranslationUpdate {
                                        segment_id: seg_id.clone(),
                                        target_language: target_lang.clone(),
                                        text: trans_buf.clone(),
                                    })
                                    .await;
                            }
                        }
                        if enable_tts {
                            if let Some(inline) = part.get("inlineData") {
                                if let Some(b64) = inline.get("data").and_then(Value::as_str) {
                                    if !b64.is_empty() {
                                        if !audio_cfg_sent {
                                            audio_cfg_sent = true;
                                            let _ = reader_tx
                                                .send(CoreEvent::AudioConfig {
                                                    target_language: target_lang.clone(),
                                                    sample_rate: GEMINI_OUTPUT_SAMPLE_RATE,
                                                    channels: 1,
                                                })
                                                .await;
                                        }
                                        let approx_bytes = (b64.len() * 3) / 4;
                                        let duration_ms = (approx_bytes as f32)
                                            / ((GEMINI_OUTPUT_SAMPLE_RATE as f32 * 2.0) / 1000.0);
                                        let _ = reader_tx
                                            .send(CoreEvent::AudioChunk {
                                                segment_id: seg_id.clone(),
                                                target_language: target_lang.clone(),
                                                pcm_base64: b64.to_string(),
                                                duration_ms,
                                            })
                                            .await;
                                    }
                                }
                            }
                        }
                    }
                }

                let turn_complete = sc
                    .get("turnComplete")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let interrupted = sc
                    .get("interrupted")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);

                if turn_complete || interrupted {
                    if !source_buf.trim().is_empty() {
                        let _ = reader_tx
                            .send(CoreEvent::SourceDone {
                                segment_id: seg_id.clone(),
                                text: source_buf.trim().to_string(),
                                start_ms: None,
                                end_ms: None,
                            })
                            .await;
                        source_buf.clear();
                    }
                    if !trans_buf.trim().is_empty() {
                        let _ = reader_tx
                            .send(CoreEvent::TranslationDone {
                                segment_id: seg_id.clone(),
                                target_language: target_lang.clone(),
                                text: trans_buf.trim().to_string(),
                            })
                            .await;
                        trans_buf.clear();
                    }
                    reader_state.pending_turn.store(false, Ordering::SeqCst);
                    turn_idx += 1;
                }
            }

            // Flush any trailing drafts before exit.
            let seg_id = format!("gemini-t{turn_idx}");
            if !source_buf.trim().is_empty() {
                let _ = reader_tx
                    .send(CoreEvent::SourceDone {
                        segment_id: seg_id.clone(),
                        text: source_buf.trim().to_string(),
                        start_ms: None,
                        end_ms: None,
                    })
                    .await;
            }
            if !trans_buf.trim().is_empty() {
                let _ = reader_tx
                    .send(CoreEvent::TranslationDone {
                        segment_id: seg_id,
                        target_language: target_lang,
                        text: trans_buf.trim().to_string(),
                    })
                    .await;
            }
            Ok(())
        });

        // Gate: audio MUST NOT be sent before setupComplete arrives.
        if !state.setup_complete.load(Ordering::SeqCst) {
            tokio::select! {
                _ = cancel.cancelled() => {
                    let _ = ws_sink.close().await;
                    return Ok(());
                }
                _ = tokio::time::sleep(cfg.setup_timeout) => {
                    let _ = ws_sink.close().await;
                    return Err(ProviderError::Transport("Gemini Live setup timed out".into()));
                }
                _ = state.setup_notify.notified() => {}
            }
        }

        // Stream 16 kHz PCM16 chunks directly until audio_rx closes.
        loop {
            let chunk = tokio::select! {
                _ = cancel.cancelled() => break,
                chunk = audio_rx.recv() => chunk,
            };
            let Some(pcm) = chunk else {
                // Graceful stop: signal audioStreamEnd and drain.
                let _ = event_tx
                    .send(CoreEvent::State {
                        state: SessionState::Draining,
                    })
                    .await;
                let end_msg = json!({ "realtimeInput": { "audioStreamEnd": true } });
                let _ = ws_sink
                    .send(Message::Text(end_msg.to_string().into()))
                    .await;

                let max_deadline = tokio::time::Instant::now() + cfg.drain_max_timeout;
                loop {
                    let window = if state.awaiting_response.load(Ordering::SeqCst)
                        && !state.pending_turn.load(Ordering::SeqCst)
                    {
                        cfg.drain_idle_timeout.max(cfg.drain_grace_timeout)
                    } else {
                        cfg.drain_idle_timeout
                    };
                    tokio::select! {
                        _ = cancel.cancelled() => break,
                        _ = tokio::time::sleep_until(max_deadline) => break,
                        _ = tokio::time::sleep(window) => {
                            if !state.pending_turn.load(Ordering::SeqCst) {
                                break;
                            }
                        }
                        _ = state.activity_notify.notified() => continue,
                    }
                }
                break;
            };
            if pcm.is_empty() {
                continue;
            }
            if !pcm.len().is_multiple_of(2) {
                return Err(ProviderError::Transport(
                    "invalid PCM16 frame: odd byte length".into(),
                ));
            }
            state.awaiting_response.store(true, Ordering::SeqCst);
            let frame = json!({
                "realtimeInput": {
                    "audio": {
                        "mimeType": INPUT_MIME_TYPE,
                        "data": BASE64.encode(&pcm),
                    }
                }
            });
            ws_sink
                .send(Message::Text(frame.to_string().into()))
                .await
                .map_err(|e| {
                    ProviderError::Transport(redact_secret(&e.to_string(), &cfg.api_key))
                })?;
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
    use std::time::Duration;
    use tokio::net::TcpListener;

    #[tokio::test]
    async fn gemini_live_adapter_handles_setup_audio_and_drain() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
            // 1. Expect setup message
            let first = ws.next().await.unwrap().unwrap();
            let setup_json: Value = serde_json::from_str(first.to_text().unwrap()).unwrap();
            assert_eq!(
                setup_json["setup"]["generationConfig"]["translationConfig"]["targetLanguageCode"],
                "id-ID"
            );
            ws.send(Message::Text(
                json!({"setupComplete": {}}).to_string().into(),
            ))
            .await
            .unwrap();

            // 2. Receive audio chunk, reply with transcription + translation + audio
            let audio_msg = ws.next().await.unwrap().unwrap();
            let audio_json: Value = serde_json::from_str(audio_msg.to_text().unwrap()).unwrap();
            assert_eq!(
                audio_json["realtimeInput"]["audio"]["mimeType"],
                INPUT_MIME_TYPE
            );

            let reply = json!({
                "serverContent": {
                    "inputTranscription": { "text": "Hello world" },
                    "outputTranscription": { "text": "Halo dunia" },
                    "modelTurn": {
                        "parts": [{ "inlineData": { "mimeType": "audio/pcm;rate=24000", "data": BASE64.encode([0u8; 480]) } }]
                    },
                    "turnComplete": true
                }
            });
            ws.send(Message::Text(reply.to_string().into()))
                .await
                .unwrap();

            // 3. Receive audioStreamEnd
            let end_msg = ws.next().await.unwrap().unwrap();
            let end_json: Value = serde_json::from_str(end_msg.to_text().unwrap()).unwrap();
            assert_eq!(end_json["realtimeInput"]["audioStreamEnd"], true);
            let _ = ws.close(None).await;
        });

        let mut cfg = ProviderRunConfig::with_default_timeouts(
            "s-gemini".into(),
            "gemini".into(),
            "secret-test-key".into(),
            format!("ws://{addr}"),
            "gemini-4-live-translate".into(),
            "en".into(),
            "id".into(),
        );
        cfg.drain_idle_timeout = Duration::from_millis(80);
        cfg.drain_grace_timeout = Duration::from_millis(120);

        let (audio_tx, audio_rx) = mpsc::channel(8);
        let (event_tx, mut event_rx) = mpsc::channel(32);
        let cancel = CancellationToken::new();

        let provider = GeminiLiveProvider;
        let run_handle =
            tokio::spawn(async move { provider.run(cfg, audio_rx, event_tx, cancel).await });

        audio_tx.send(vec![0u8; 640]).await.unwrap();
        drop(audio_tx);

        let mut saw_translation = false;
        let mut saw_audio = false;
        while let Some(ev) = event_rx.recv().await {
            match ev {
                CoreEvent::TranslationDone { text, .. } if text == "Halo dunia" => {
                    saw_translation = true;
                }
                CoreEvent::AudioChunk { .. } => saw_audio = true,
                _ => {}
            }
        }

        run_handle.await.unwrap().unwrap();
        server.await.unwrap();
        assert!(saw_translation);
        assert!(saw_audio);
    }

    #[test]
    fn rejects_cleartext_ws_for_non_loopback_hosts() {
        let err = build_endpoint("ws://example.com/live", "key").unwrap_err();
        assert!(err.to_string().contains("loopback"));
    }
}
