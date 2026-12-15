//! Multi-target real-time `SessionOrchestrator`:
//! - Fans out canonical `16 kHz` mono PCM16 LE audio to 1..=3 concurrent target language workers.
//! - Applies `SegmentCap` (`MAX_SEGMENT_SECONDS`, default 45s) & strips stray `\u{FFFD}` runes.
//! - Injects `1.2 s` trailing zero-PCM silence on graceful Stop so final words are never clipped.
//! - Archives `input.wav` and `output-<lang>.wav` (64 MiB cap) and saves finalized segments to SQLite.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use consttl_core::{
    parse_pcm16_wav, write_pcm16_wav_file, CoreEvent, HistoryStore, NewSessionInput, SegmentCap,
    SessionConfig, SessionState, TranscriptSegment, CANONICAL_FRAME_BYTES, CANONICAL_FRAME_MS,
    CANONICAL_SAMPLE_RATE, MAX_AUDIO_ARCHIVE_BYTES, STOP_FLUSH_SILENCE_MS,
};
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

use crate::trait_api::{strip_replacement_runes, ProviderRunConfig, RealtimeProvider};
use crate::{validate_session_config, ProviderError};

/// `16 kHz` mono PCM16 = `32 bytes / ms`.
const INPUT_BYTES_PER_MS: i64 = 32;

pub struct OrchestratorSessionHandle {
    pub session_id: String,
    audio_tx: mpsc::Sender<Vec<u8>>,
    cancel: CancellationToken,
    done_rx: tokio::sync::oneshot::Receiver<Result<(), ProviderError>>,
}

impl OrchestratorSessionHandle {
    /// Clone the canonical PCM16 audio sender for background capture tasks.
    pub fn audio_sender(&self) -> mpsc::Sender<Vec<u8>> {
        self.audio_tx.clone()
    }

    /// Push a canonical `16 kHz` mono PCM16 LE frame into the live session.
    pub async fn push_audio(&self, pcm16_le: Vec<u8>) -> Result<(), ProviderError> {
        self.audio_tx
            .send(pcm16_le)
            .await
            .map_err(|_| ProviderError::Transport("session audio channel closed".into()))
    }

    /// Gracefully stop the session: injects `1.2 s` trailing zero-PCM silence, closes input,
    /// drains all target workers, persists WAV + SQLite history, and waits for completion.
    pub async fn stop(self) -> Result<(), ProviderError> {
        let silence_frames = (STOP_FLUSH_SILENCE_MS / CANONICAL_FRAME_MS) as usize;
        let zero_frame = vec![0u8; CANONICAL_FRAME_BYTES];
        for _ in 0..silence_frames {
            if self.audio_tx.send(zero_frame.clone()).await.is_err() {
                break;
            }
        }
        drop(self.audio_tx);
        self.done_rx
            .await
            .unwrap_or_else(|_| Err(ProviderError::Transport("orchestrator task dropped".into())))
    }

    /// Stream an uncompressed `16 kHz` mono PCM16 WAV buffer into this active session.
    /// Set `realtime_pace = true` for realistic 1.0x playback cadence or `false` for fast tests.
    pub async fn stream_wav_bytes(
        &self,
        wav_bytes: &[u8],
        realtime_pace: bool,
    ) -> Result<(), ProviderError> {
        let parsed = parse_pcm16_wav(wav_bytes)
            .map_err(|e| ProviderError::Transport(format!("invalid WAV input: {e}")))?;
        if parsed.sample_rate != CANONICAL_SAMPLE_RATE || parsed.channels != 1 {
            return Err(ProviderError::Transport(format!(
                "WAV input must be 16 kHz mono PCM16 (got {} Hz, {} ch)",
                parsed.sample_rate, parsed.channels
            )));
        }
        for chunk in parsed.pcm16_le.chunks(CANONICAL_FRAME_BYTES) {
            self.push_audio(chunk.to_vec()).await?;
            if realtime_pace {
                tokio::time::sleep(Duration::from_millis(u64::from(CANONICAL_FRAME_MS))).await;
            }
        }
        Ok(())
    }

    /// Immediately abort the session without waiting for drain.
    pub fn cancel(&self) {
        self.cancel.cancel();
    }
}

pub struct StartOrchestratorArgs {
    pub session_cfg: SessionConfig,
    pub base_run_cfg: ProviderRunConfig,
    pub provider: Arc<dyn RealtimeProvider>,
    pub event_sink: mpsc::Sender<CoreEvent>,
    pub history: Option<Arc<HistoryStore>>,
    pub audio_archive_dir: Option<PathBuf>,
    pub session_title: Option<String>,
}

/// Spawn a live multi-target interpreting session orchestrator.
pub fn start_orchestrator(
    args: StartOrchestratorArgs,
) -> Result<OrchestratorSessionHandle, ProviderError> {
    validate_session_config(&args.session_cfg)?;

    let history_session_id = if let Some(ref db) = args.history {
        let created = db
            .create_session(NewSessionInput {
                title: args
                    .session_title
                    .clone()
                    .unwrap_or_else(|| format!("{} Interpreting", args.session_cfg.provider_id)),
                mode: args.session_cfg.mode,
                engine: args.session_cfg.engine,
                provider_id: args.session_cfg.provider_id.clone(),
                source_language: args.session_cfg.source_language.clone(),
                target_languages: args.session_cfg.target_languages.clone(),
            })
            .map_err(|e| ProviderError::Transport(e.to_string()))?;
        created.id
    } else if !args.session_cfg.session_id.trim().is_empty() {
        args.session_cfg.session_id.clone()
    } else {
        format!("cs-{}", Uuid::new_v4().simple())
    };

    let (audio_tx, mut audio_rx) = mpsc::channel::<Vec<u8>>(128);
    let cancel = CancellationToken::new();
    let (done_tx, done_rx) = tokio::sync::oneshot::channel();

    let session_id_clone = history_session_id.clone();
    let cancel_clone = cancel.clone();

    tokio::spawn(async move {
        let result =
            run_orchestrator_loop(session_id_clone, args, &mut audio_rx, cancel_clone).await;
        let _ = done_tx.send(result);
    });

    Ok(OrchestratorSessionHandle {
        session_id: history_session_id,
        audio_tx,
        cancel,
        done_rx,
    })
}

async fn run_orchestrator_loop(
    session_id: String,
    args: StartOrchestratorArgs,
    audio_rx: &mut mpsc::Receiver<Vec<u8>>,
    cancel: CancellationToken,
) -> Result<(), ProviderError> {
    let input_bytes = Arc::new(AtomicI64::new(0));
    let (worker_event_tx, mut worker_event_rx) = mpsc::channel::<CoreEvent>(256);

    let mut worker_inputs: Vec<mpsc::Sender<Vec<u8>>> = Vec::new();
    let mut workers: JoinSet<(String, Result<(), ProviderError>)> = JoinSet::new();

    for (idx, target_lang) in args.session_cfg.target_languages.iter().enumerate() {
        let (w_audio_tx, w_audio_rx) = mpsc::channel::<Vec<u8>>(64);
        worker_inputs.push(w_audio_tx);

        let mut run_cfg = args.base_run_cfg.clone();
        run_cfg.session_id = session_id.clone();
        run_cfg.target_language = target_lang.clone();

        let provider = Arc::clone(&args.provider);
        let w_cancel = cancel.child_token();
        let (local_tx, mut local_rx) = mpsc::channel::<CoreEvent>(64);
        let shared_out_tx = worker_event_tx.clone();
        let bytes_clock = Arc::clone(&input_bytes);
        let max_seg_secs = args.session_cfg.max_segment_seconds;
        let is_primary_source = idx == 0;
        let lang_owned = target_lang.clone();

        workers.spawn(async move {
            let run_future = provider.run(run_cfg, w_audio_rx, local_tx, w_cancel);
            let forward_future = async move {
                let mut seg_cap = SegmentCap::new(max_seg_secs);
                while let Some(mut ev) = local_rx.recv().await {
                    let now_ms = bytes_clock.load(Ordering::Relaxed) / INPUT_BYTES_PER_MS;
                    match &mut ev {
                        CoreEvent::SourceUpdate {
                            segment_id, text, ..
                        } => {
                            if !is_primary_source {
                                continue;
                            }
                            *text = strip_replacement_runes(text);
                            if let Some(ref mut cap) = seg_cap {
                                if let Some((forced_id, chunk)) = cap.on_update(text, now_ms) {
                                    let _ = shared_out_tx
                                        .send(CoreEvent::SourceDone {
                                            segment_id: forced_id,
                                            text: chunk,
                                            start_ms: Some((now_ms - 1_000).max(0)),
                                            end_ms: Some(now_ms),
                                        })
                                        .await;
                                }
                            }
                            let _ = shared_out_tx
                                .send(CoreEvent::SourceUpdate {
                                    segment_id: segment_id.clone(),
                                    text: text.clone(),
                                    start_ms: None,
                                    end_ms: Some(now_ms),
                                })
                                .await;
                        }
                        CoreEvent::SourceDone {
                            segment_id, text, ..
                        } => {
                            if !is_primary_source {
                                continue;
                            }
                            let cleaned = strip_replacement_runes(text);
                            let final_txt = if let Some(ref mut cap) = seg_cap {
                                cap.on_done(&cleaned)
                            } else {
                                Some(cleaned)
                            };
                            if let Some(t) = final_txt.filter(|s| !s.trim().is_empty()) {
                                let _ = shared_out_tx
                                    .send(CoreEvent::SourceDone {
                                        segment_id: segment_id.clone(),
                                        text: t,
                                        start_ms: Some((now_ms - 1_500).max(0)),
                                        end_ms: Some(now_ms),
                                    })
                                    .await;
                            }
                        }
                        CoreEvent::State {
                            state: SessionState::Finished,
                        } => {
                            // Suppress per-worker finished; orchestrator emits authoritative Finished.
                        }
                        _ => {
                            let _ = shared_out_tx.send(ev).await;
                        }
                    }
                }
            };

            let (run_res, ()) = tokio::join!(run_future, forward_future);
            (lang_owned, run_res)
        });
    }
    drop(worker_event_tx);

    // Fan-out incoming PCM16 audio and archive `input.wav`.
    let input_archive = Arc::new(tokio::sync::Mutex::new(Vec::<u8>::new()));
    let fanout_archive = Arc::clone(&input_archive);
    let fanout_bytes = Arc::clone(&input_bytes);
    let fanout_cancel = cancel.clone();

    let fanout_task = async move {
        while let Some(chunk) = tokio::select! {
            _ = fanout_cancel.cancelled() => None,
            c = audio_rx.recv() => c,
        } {
            if chunk.is_empty() {
                continue;
            }
            fanout_bytes.fetch_add(chunk.len() as i64, Ordering::Relaxed);
            {
                let mut buf = fanout_archive.lock().await;
                if buf.len() + chunk.len() <= MAX_AUDIO_ARCHIVE_BYTES {
                    buf.extend_from_slice(&chunk);
                }
            }
            for tx in &worker_inputs {
                let _ = tx.send(chunk.clone()).await;
            }
        }
        drop(worker_inputs);
    };

    let output_archives = Arc::new(tokio::sync::Mutex::new(
        HashMap::<String, (u32, Vec<u8>)>::new(),
    ));
    let collector_archives = Arc::clone(&output_archives);
    let collector_history = args.history.clone();
    let collector_session_id = session_id.clone();
    let collector_sink = args.event_sink.clone();
    let collector_clock = Arc::clone(&input_bytes);

    let collector_task = async move {
        let mut last_source_text = String::new();
        let mut last_source_start_ms: i64 = 0;
        let mut seg_seq: i64 = 0;
        let mut output_rates: HashMap<String, u32> = HashMap::new();

        while let Some(ev) = worker_event_rx.recv().await {
            let now_ms = collector_clock.load(Ordering::Relaxed) / INPUT_BYTES_PER_MS;
            match &ev {
                CoreEvent::AudioConfig {
                    target_language,
                    sample_rate,
                    ..
                } => {
                    output_rates.insert(target_language.clone(), *sample_rate);
                }
                CoreEvent::AudioChunk {
                    target_language,
                    pcm_base64,
                    ..
                } => {
                    if let Ok(pcm) = BASE64.decode(pcm_base64) {
                        let rate = *output_rates.get(target_language).unwrap_or(&24_000);
                        let mut map = collector_archives.lock().await;
                        let entry = map
                            .entry(target_language.clone())
                            .or_insert_with(|| (rate, Vec::new()));
                        if entry.1.len() + pcm.len() <= MAX_AUDIO_ARCHIVE_BYTES {
                            entry.1.extend_from_slice(&pcm);
                        }
                    }
                }
                CoreEvent::SourceDone { text, start_ms, .. } => {
                    last_source_text = text.clone();
                    last_source_start_ms = start_ms.unwrap_or(now_ms);
                }
                CoreEvent::TranslationDone {
                    segment_id,
                    target_language,
                    text,
                } => {
                    if let Some(ref db) = collector_history {
                        let _ = db.append_segment(&TranscriptSegment {
                            id: format!("{segment_id}-{target_language}-{seg_seq}"),
                            session_id: collector_session_id.clone(),
                            seq: seg_seq,
                            start_ms: last_source_start_ms.min(now_ms),
                            end_ms: now_ms.max(last_source_start_ms + 500),
                            source_text: last_source_text.clone(),
                            target_language: target_language.clone(),
                            translation_text: text.clone(),
                            speaker_side: None,
                        });
                        seg_seq += 1;
                    }
                }
                _ => {}
            }
            let _ = collector_sink.send(ev).await;
        }
    };

    tokio::join!(fanout_task, collector_task);

    let mut failed_targets = 0usize;
    let total_targets = args.session_cfg.target_languages.len();
    let mut last_err: Option<ProviderError> = None;

    while let Some(joined) = workers.join_next().await {
        match joined {
            Ok((lang, Err(err))) => {
                failed_targets += 1;
                let _ = args
                    .event_sink
                    .send(CoreEvent::Error {
                        code: format!("provider_{lang}_error"),
                        message: err.to_string(),
                    })
                    .await;
                last_err = Some(err);
            }
            Err(join_err) => {
                failed_targets += 1;
                last_err = Some(ProviderError::Transport(join_err.to_string()));
            }
            Ok((_, Ok(()))) => {}
        }
    }

    // Persist WAV archives if directory configured.
    if let Some(ref base_dir) = args.audio_archive_dir {
        let session_dir = base_dir.join(&session_id);
        let in_buf = input_archive.lock().await;
        if !in_buf.is_empty() {
            let input_path = session_dir.join("input.wav");
            if write_pcm16_wav_file(&input_path, &in_buf, CANONICAL_SAMPLE_RATE, 1).is_ok() {
                if let Some(ref db) = args.history {
                    let _ = db.set_input_wav_path(&session_id, &input_path.to_string_lossy());
                }
            }
        }
        let out_map = output_archives.lock().await;
        for (lang, (rate, pcm)) in out_map.iter() {
            if !pcm.is_empty() {
                let out_path = session_dir.join(format!("output-{lang}.wav"));
                let _ = write_pcm16_wav_file(&out_path, pcm, *rate, 1);
            }
        }
    }

    if failed_targets == total_targets {
        let _ = args
            .event_sink
            .send(CoreEvent::State {
                state: SessionState::Error,
            })
            .await;
        return Err(
            last_err.unwrap_or_else(|| ProviderError::Transport("all targets failed".into()))
        );
    }

    let _ = args
        .event_sink
        .send(CoreEvent::State {
            state: SessionState::Finished,
        })
        .await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;
    use consttl_core::{encode_pcm16_wav, EngineMode, TranslationMode};

    struct TestEchoProvider;

    #[async_trait]
    impl RealtimeProvider for TestEchoProvider {
        fn id(&self) -> &str {
            "test-echo"
        }

        async fn run(
            &self,
            cfg: ProviderRunConfig,
            mut audio_rx: mpsc::Receiver<Vec<u8>>,
            event_tx: mpsc::Sender<CoreEvent>,
            _cancel: CancellationToken,
        ) -> Result<(), ProviderError> {
            let mut total_bytes = 0usize;
            while let Some(chunk) = audio_rx.recv().await {
                total_bytes += chunk.len();
            }
            assert!(
                total_bytes >= 38_400,
                "expected 1.2s trailing silence flush"
            );
            let _ = event_tx
                .send(CoreEvent::SourceDone {
                    segment_id: "seg-1".into(),
                    text: "Hello\u{FFFD} world".into(),
                    start_ms: Some(0),
                    end_ms: Some(1_000),
                })
                .await;
            let _ = event_tx
                .send(CoreEvent::TranslationDone {
                    segment_id: "seg-1".into(),
                    target_language: cfg.target_language.clone(),
                    text: format!("[{}] Halo dunia", cfg.target_language),
                })
                .await;
            Ok(())
        }
    }

    #[tokio::test]
    async fn orchestrator_fans_out_multi_target_flushes_silence_and_persists_sqlite() {
        let db = Arc::new(HistoryStore::open_in_memory().unwrap());
        let (event_tx, mut event_rx) = mpsc::channel(64);

        let handle = start_orchestrator(StartOrchestratorArgs {
            session_cfg: SessionConfig {
                session_id: String::new(),
                mode: TranslationMode::Voice,
                engine: EngineMode::Byok,
                provider_id: "gemini".into(),
                source_language: "en".into(),
                target_languages: vec!["id".into(), "ja".into()],
                enable_tts: false,
                tts_voice: None,
                max_segment_seconds: 45,
            },
            base_run_cfg: ProviderRunConfig::with_default_timeouts(
                String::new(),
                "gemini".into(),
                "test-key".into(),
                "ws://127.0.0.1:1".into(),
                "gemini-4-live-translate".into(),
                "en".into(),
                "id".into(),
            ),
            provider: Arc::new(TestEchoProvider),
            event_sink: event_tx,
            history: Some(Arc::clone(&db)),
            audio_archive_dir: None,
            session_title: Some("Multi-Target Test".into()),
        })
        .unwrap();

        let session_id = handle.session_id.clone();
        let wav = encode_pcm16_wav(&vec![0u8; 1_280], 16_000, 1).unwrap();
        handle.stream_wav_bytes(&wav, false).await.unwrap();
        handle.stop().await.unwrap();

        let mut translations = Vec::new();
        while let Some(ev) = event_rx.recv().await {
            match ev {
                CoreEvent::SourceDone { text, .. } => assert_eq!(text, "Hello world"),
                CoreEvent::TranslationDone {
                    target_language,
                    text,
                    ..
                } => translations.push((target_language, text)),
                _ => {}
            }
        }
        assert_eq!(translations.len(), 2);

        let detail = db.get_session_detail(&session_id).unwrap();
        assert_eq!(detail.summary.title, "Multi-Target Test");
        assert_eq!(detail.segments.len(), 2);
    }
}
