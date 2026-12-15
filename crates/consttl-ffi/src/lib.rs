//! Shared Rust runtime facade exposed to Tauri Desktop commands and Flutter Mobile (`flutter_rust_bridge`).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use consttl_audio::{
    list_audio_devices, start_mic_capture, AudioDeviceInfo, AudioError, MicCaptureHandle,
    MicTelemetry,
};
use consttl_core::{
    export_subtitles, supported_languages, CoreEvent, EngineMode, HistoryError, HistorySearchHit,
    HistorySessionDetail, HistorySessionSummary, HistoryStore, InMemorySecretStore, LanguageSpec,
    OsKeyringStore, SecretError, SecretStore, SessionConfig, SubtitleFormat, SubtitleTrackMode,
    TranslationMode, DEFAULT_MAX_SEGMENT_SECONDS,
};
use consttl_models::{
    default_model_packs, recommend_pack_tier, HardwareProfile, ModelPackSpec, ModelPackTier,
};
use consttl_providers::{
    builtin_provider_catalog, resolve_realtime_provider, start_orchestrator,
    OrchestratorSessionHandle, ProviderDescriptor, ProviderError, ProviderRunConfig,
    ProviderUserSettings, StartOrchestratorArgs,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use tokio::sync::{mpsc, Mutex};

#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error("history store error: {0}")]
    History(#[from] HistoryError),
    #[error("secure storage error: {0}")]
    Secret(#[from] SecretError),
    #[error("provider error: {0}")]
    Provider(#[from] ProviderError),
    #[error("audio capture error: {0}")]
    Audio(#[from] AudioError),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unknown provider `{0}`")]
    UnknownProvider(String),
    #[error("a live session is already active")]
    SessionAlreadyActive,
    #[error("no active live session")]
    NoActiveSession,
    #[error("invalid base64 audio frame")]
    InvalidBase64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceBootstrap {
    pub app_name: String,
    pub version: String,
    pub requires_login: bool,
    pub languages: Vec<LanguageSpec>,
    pub providers: Vec<ProviderDescriptor>,
    pub model_packs: Vec<ModelPackSpec>,
    pub recommended_pack: ModelPackTier,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveProviderConfigInput {
    pub provider_id: String,
    /// When `Some(non_empty)`, writes API key to OS Keychain. Never persisted in SQLite.
    pub api_key: Option<String>,
    pub settings: ProviderUserSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartLiveSessionInput {
    pub provider_id: String,
    pub mode: TranslationMode,
    pub source_language: String,
    pub target_languages: Vec<String>,
    pub enable_tts: bool,
    pub session_title: Option<String>,
    /// Optional OS microphone device ID; when `use_microphone` is true, native capture starts automatically.
    pub device_id: Option<String>,
    #[serde(default)]
    pub use_microphone: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub filename: String,
    pub mime_type: String,
    pub content: String,
}

struct ActiveLiveSession {
    orchestrator: OrchestratorSessionHandle,
    mic: Option<MicCaptureHandle>,
    forwarder: Option<tokio::task::JoinHandle<()>>,
}

/// Stateful local-first application runtime shared between Desktop Tauri and Mobile Flutter.
pub struct AppRuntime {
    history: Arc<HistoryStore>,
    secrets: Arc<dyn SecretStore>,
    audio_archive_dir: Option<PathBuf>,
    active_session: Mutex<Option<ActiveLiveSession>>,
}

impl AppRuntime {
    /// Open persistent SQLite DB + OS-native keyring (Windows Credential Manager / macOS Keychain / Linux Secret Service).
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Self, RuntimeError> {
        let dir = data_dir.as_ref();
        let db_path = dir.join("consttl.db");
        let history = Arc::new(HistoryStore::open(db_path)?);
        Ok(Self {
            history,
            secrets: Arc::new(OsKeyringStore),
            audio_archive_dir: Some(dir.join("audio")),
            active_session: Mutex::new(None),
        })
    }

    /// Create an isolated in-memory runtime for automated tests.
    pub fn in_memory() -> Result<Self, RuntimeError> {
        Ok(Self {
            history: Arc::new(HistoryStore::open_in_memory()?),
            secrets: Arc::new(InMemorySecretStore::default()),
            audio_archive_dir: None,
            active_session: Mutex::new(None),
        })
    }

    pub fn history(&self) -> &HistoryStore {
        self.history.as_ref()
    }

    pub fn secrets(&self) -> &dyn SecretStore {
        self.secrets.as_ref()
    }

    /// Build zero-login workspace bootstrap hydrated with live Keychain status & saved settings.
    pub fn bootstrap(&self, hw: HardwareProfile) -> Result<WorkspaceBootstrap, RuntimeError> {
        let providers = self.list_providers()?;
        Ok(WorkspaceBootstrap {
            app_name: "constTL".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            requires_login: false,
            languages: supported_languages(),
            providers,
            model_packs: default_model_packs(),
            recommended_pack: recommend_pack_tier(&hw),
        })
    }

    pub fn list_providers(&self) -> Result<Vec<ProviderDescriptor>, RuntimeError> {
        let mut catalog = builtin_provider_catalog();
        for p in &mut catalog {
            if let Some(raw_json) = self.history.load_provider_settings_json(&p.id)? {
                if let Ok(parsed) = serde_json::from_str::<ProviderUserSettings>(&raw_json) {
                    p.settings = parsed;
                }
            }
            if p.requires_api_key {
                let key_name = secret_key_name(&p.id);
                let preview = self.secrets.masked_preview(&key_name).unwrap_or(None);
                p.configured = preview.is_some();
                p.masked_key_preview = preview;
            }
        }
        Ok(catalog)
    }

    pub fn save_provider_config(
        &self,
        input: SaveProviderConfigInput,
    ) -> Result<ProviderDescriptor, RuntimeError> {
        if !builtin_provider_catalog()
            .iter()
            .any(|p| p.id == input.provider_id)
        {
            return Err(RuntimeError::UnknownProvider(input.provider_id));
        }
        if let Some(ref key) = input.api_key {
            let trimmed = key.trim();
            if !trimmed.is_empty() {
                self.secrets
                    .set_secret(&secret_key_name(&input.provider_id), trimmed)?;
            }
        }
        let settings_json = serde_json::to_string(&input.settings)?;
        self.history
            .save_provider_settings_json(&input.provider_id, &settings_json)?;

        self.list_providers()?
            .into_iter()
            .find(|p| p.id == input.provider_id)
            .ok_or(RuntimeError::UnknownProvider(input.provider_id))
    }

    pub fn clear_provider_key(
        &self,
        provider_id: &str,
    ) -> Result<ProviderDescriptor, RuntimeError> {
        if !builtin_provider_catalog()
            .iter()
            .any(|p| p.id == provider_id)
        {
            return Err(RuntimeError::UnknownProvider(provider_id.to_string()));
        }
        self.secrets.delete_secret(&secret_key_name(provider_id))?;
        self.list_providers()?
            .into_iter()
            .find(|p| p.id == provider_id)
            .ok_or_else(|| RuntimeError::UnknownProvider(provider_id.to_string()))
    }

    /// Start a live BYOK interpreting session streaming normalized `CoreEvent`s to `event_sink`.
    pub async fn start_live_session(
        &self,
        input: StartLiveSessionInput,
        event_sink: mpsc::Sender<CoreEvent>,
    ) -> Result<String, RuntimeError> {
        let mut active_guard = self.active_session.lock().await;
        if active_guard.is_some() {
            return Err(RuntimeError::SessionAlreadyActive);
        }

        let providers = self.list_providers()?;
        let desc = providers
            .iter()
            .find(|p| p.id == input.provider_id)
            .cloned()
            .ok_or_else(|| RuntimeError::UnknownProvider(input.provider_id.clone()))?;

        let api_key = self
            .secrets
            .get_secret(&secret_key_name(&desc.id))?
            .unwrap_or_default();
        if desc.requires_api_key && api_key.trim().is_empty() {
            return Err(RuntimeError::Provider(ProviderError::NotConfigured(
                desc.display_name,
            )));
        }

        // Optional downstream MT (OpenRouter) & TTS (ElevenLabs) when using Deepgram ASR.
        let mt_pair = if desc.id == "deepgram" {
            providers
                .iter()
                .find(|p| p.id == "openrouter")
                .and_then(|or| {
                    let key = self
                        .secrets
                        .get_secret(&secret_key_name("openrouter"))
                        .ok()
                        .flatten()?;
                    Some((
                        or.settings
                            .endpoint
                            .clone()
                            .unwrap_or_else(|| or.default_endpoint.clone()),
                        key,
                        or.settings
                            .model
                            .clone()
                            .unwrap_or_else(|| or.default_model.clone()),
                    ))
                })
        } else {
            None
        };
        let tts_pair = if desc.id == "deepgram" && input.enable_tts {
            providers
                .iter()
                .find(|p| p.id == "elevenlabs")
                .and_then(|el| {
                    let key = self
                        .secrets
                        .get_secret(&secret_key_name("elevenlabs"))
                        .ok()
                        .flatten()?;
                    Some((
                        el.settings
                            .endpoint
                            .clone()
                            .unwrap_or_else(|| el.default_endpoint.clone()),
                        key,
                        el.settings
                            .voice
                            .clone()
                            .or_else(|| el.default_voice.clone())
                            .unwrap_or_default(),
                        el.settings
                            .model
                            .clone()
                            .unwrap_or_else(|| el.default_model.clone()),
                    ))
                })
        } else {
            None
        };

        let provider = resolve_realtime_provider(&desc.id, mt_pair, tts_pair)?;
        let endpoint = desc
            .settings
            .endpoint
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(desc.default_endpoint);
        let model = desc
            .settings
            .model
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(desc.default_model);

        let mut base_run_cfg = ProviderRunConfig::with_default_timeouts(
            String::new(),
            desc.id.clone(),
            api_key,
            endpoint,
            model,
            input.source_language.clone(),
            input
                .target_languages
                .first()
                .cloned()
                .unwrap_or_else(|| "id".into()),
        );
        base_run_cfg.voice = desc.settings.voice.clone().or(desc.default_voice);
        base_run_cfg.transcribe_model = desc.settings.transcribe_model.clone();
        base_run_cfg.enable_tts = input.enable_tts;
        base_run_cfg.glossary = desc.settings.glossary.clone();

        let use_mic = input.use_microphone;
        let device_id = input.device_id.clone();

        let handle = start_orchestrator(StartOrchestratorArgs {
            session_cfg: SessionConfig {
                session_id: String::new(),
                mode: input.mode,
                engine: EngineMode::Byok,
                provider_id: desc.id,
                source_language: input.source_language,
                target_languages: input.target_languages,
                enable_tts: input.enable_tts,
                tts_voice: base_run_cfg.voice.clone(),
                max_segment_seconds: DEFAULT_MAX_SEGMENT_SECONDS,
            },
            base_run_cfg,
            provider,
            event_sink: event_sink.clone(),
            history: Some(Arc::clone(&self.history)),
            audio_archive_dir: self.audio_archive_dir.clone(),
            session_title: input.session_title,
        })?;

        let session_id = handle.session_id.clone();

        let (mic, forwarder) = if use_mic {
            let (pcm_tx, mut pcm_rx) = mpsc::channel::<Vec<u8>>(128);
            let (level_tx, mut level_rx) = mpsc::channel::<MicTelemetry>(32);
            let mic_handle = start_mic_capture(device_id, pcm_tx, Some(level_tx))?;
            let audio_sink = handle.audio_sender();
            let ev_sink = event_sink;
            let fwd = tokio::spawn(async move {
                loop {
                    tokio::select! {
                        pcm = pcm_rx.recv() => {
                            let Some(frame) = pcm else { break };
                            if audio_sink.send(frame).await.is_err() {
                                break;
                            }
                        }
                        lvl = level_rx.recv() => {
                            if let Some(t) = lvl {
                                let _ = ev_sink.try_send(CoreEvent::MicLevel {
                                    rms_dbfs: t.rms_dbfs,
                                    level: t.level,
                                    silence_warning: t.silence_warning,
                                });
                            }
                        }
                    }
                }
            });
            (Some(mic_handle), Some(fwd))
        } else {
            (None, None)
        };

        *active_guard = Some(ActiveLiveSession {
            orchestrator: handle,
            mic,
            forwarder,
        });
        Ok(session_id)
    }

    pub fn list_audio_devices(&self) -> Result<Vec<AudioDeviceInfo>, RuntimeError> {
        Ok(list_audio_devices()?)
    }

    /// Read an archived session WAV track (`"input"` or `"output-<lang>"`) as Base64 for replay/seek.
    pub fn read_session_audio_base64(
        &self,
        session_id: &str,
        kind: &str,
    ) -> Result<Option<String>, RuntimeError> {
        let valid_kind = kind == "input"
            || (kind.starts_with("output-")
                && kind.len() <= 16
                && kind[7..]
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-'));
        let valid_id = session_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !valid_kind || !valid_id {
            return Ok(None);
        }
        let Some(ref dir) = self.audio_archive_dir else {
            return Ok(None);
        };
        let path = dir.join(session_id).join(format!("{kind}.wav"));
        match std::fs::read(&path) {
            Ok(bytes) => Ok(Some(BASE64.encode(bytes))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(RuntimeError::History(HistoryError::Io(e))),
        }
    }

    pub async fn push_live_audio_base64(&self, pcm_base64: &str) -> Result<(), RuntimeError> {
        let bytes = BASE64
            .decode(pcm_base64.trim())
            .map_err(|_| RuntimeError::InvalidBase64)?;
        let guard = self.active_session.lock().await;
        let active = guard.as_ref().ok_or(RuntimeError::NoActiveSession)?;
        active.orchestrator.push_audio(bytes).await?;
        Ok(())
    }

    /// Stream an uncompressed 16 kHz mono PCM16 WAV file into the active live session.
    pub async fn stream_live_wav(
        &self,
        wav_bytes: &[u8],
        realtime_pace: bool,
    ) -> Result<(), RuntimeError> {
        let guard = self.active_session.lock().await;
        let active = guard.as_ref().ok_or(RuntimeError::NoActiveSession)?;
        active
            .orchestrator
            .stream_wav_bytes(wav_bytes, realtime_pace)
            .await?;
        Ok(())
    }

    /// Gracefully stop the active live session (stops mic first, then flushes 1.2s trailing silence & persists history).
    pub async fn stop_live_session(&self) -> Result<(), RuntimeError> {
        let mut active = {
            let mut guard = self.active_session.lock().await;
            guard.take().ok_or(RuntimeError::NoActiveSession)?
        };
        if let Some(mic) = active.mic.take() {
            tokio::task::spawn_blocking(move || mic.stop()).await.ok();
        }
        if let Some(fwd) = active.forwarder.take() {
            let _ = fwd.await;
        }
        active.orchestrator.stop().await?;
        Ok(())
    }

    /// Immediately cancel the active live session.
    pub async fn cancel_live_session(&self) -> Result<(), RuntimeError> {
        let mut guard = self.active_session.lock().await;
        if let Some(mut active) = guard.take() {
            if let Some(mic) = active.mic.take() {
                tokio::task::spawn_blocking(move || mic.stop()).await.ok();
            }
            if let Some(fwd) = active.forwarder.take() {
                fwd.abort();
            }
            active.orchestrator.cancel();
        }
        Ok(())
    }

    pub fn list_history(&self, limit: usize) -> Result<Vec<HistorySessionSummary>, RuntimeError> {
        Ok(self.history.list_sessions(limit)?)
    }

    pub fn search_history(
        &self,
        query: &str,
        limit: usize,
    ) -> Result<Vec<HistorySearchHit>, RuntimeError> {
        Ok(self.history.search_segments(query, limit)?)
    }

    pub fn get_history_detail(
        &self,
        session_id: &str,
    ) -> Result<HistorySessionDetail, RuntimeError> {
        Ok(self.history.get_session_detail(session_id)?)
    }

    pub fn rename_history(&self, session_id: &str, title: &str) -> Result<(), RuntimeError> {
        Ok(self.history.rename_session(session_id, title)?)
    }

    pub fn delete_history(&self, session_id: &str) -> Result<(), RuntimeError> {
        Ok(self.history.delete_session(session_id)?)
    }

    pub fn export_history_subtitles(
        &self,
        session_id: &str,
        format: SubtitleFormat,
        track: SubtitleTrackMode,
    ) -> Result<ExportResult, RuntimeError> {
        let detail = self.history.get_session_detail(session_id)?;
        let content = export_subtitles(&detail.segments, format, track);
        let safe_slug: String = detail
            .summary
            .title
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .take(40)
            .collect();
        let slug = safe_slug.trim_matches('-');
        let base = if slug.is_empty() { session_id } else { slug };
        let (ext, mime) = match format {
            SubtitleFormat::Srt => ("srt", "application/x-subrip; charset=utf-8"),
            SubtitleFormat::Vtt => ("vtt", "text/vtt; charset=utf-8"),
            SubtitleFormat::Txt => ("txt", "text/plain; charset=utf-8"),
        };
        Ok(ExportResult {
            filename: format!("{base}.{ext}"),
            mime_type: mime.to_string(),
            content,
        })
    }
}

fn secret_key_name(provider_id: &str) -> String {
    format!("byok.{provider_id}.api_key")
}

/// Stateless bootstrap helper (kept for quick unit tests without persistent storage).
pub fn workspace_bootstrap(hw: HardwareProfile) -> WorkspaceBootstrap {
    WorkspaceBootstrap {
        app_name: "constTL".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        requires_login: false,
        languages: supported_languages(),
        providers: builtin_provider_catalog(),
        model_packs: default_model_packs(),
        recommended_pack: recommend_pack_tier(&hw),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use consttl_core::{NewSessionInput, TranscriptSegment};
    use consttl_providers::GlossaryTerm;

    #[test]
    fn runtime_saves_masked_provider_key_and_exports_history() {
        let rt = AppRuntime::in_memory().unwrap();
        let saved = rt
            .save_provider_config(SaveProviderConfigInput {
                provider_id: "grok".into(),
                api_key: Some("xai-1234567890abcdef".into()),
                settings: ProviderUserSettings {
                    model: Some("grok-3-fast".into()),
                    glossary: vec![GlossaryTerm {
                        source: "constTL".into(),
                        target: "constTL".into(),
                    }],
                    ..ProviderUserSettings::default()
                },
            })
            .unwrap();
        assert!(saved.configured);
        assert_eq!(saved.masked_key_preview.as_deref(), Some("xai-••••cdef"));
        assert_eq!(saved.settings.model.as_deref(), Some("grok-3-fast"));

        let sess = rt
            .history()
            .create_session(NewSessionInput {
                title: "Keynote Demo".into(),
                mode: TranslationMode::Voice,
                engine: EngineMode::Byok,
                provider_id: "grok".into(),
                source_language: "en".into(),
                target_languages: vec!["id".into()],
            })
            .unwrap();
        rt.history()
            .append_segment(&TranscriptSegment {
                id: "s1".into(),
                session_id: sess.id.clone(),
                seq: 0,
                start_ms: 0,
                end_ms: 2_000,
                source_text: "Hello Indonesia".into(),
                target_language: "id".into(),
                translation_text: "Halo Indonesia".into(),
                speaker_side: None,
            })
            .unwrap();

        let exported = rt
            .export_history_subtitles(&sess.id, SubtitleFormat::Srt, SubtitleTrackMode::Bilingual)
            .unwrap();
        assert_eq!(exported.filename, "Keynote-Demo.srt");
        assert!(exported.content.contains("Halo Indonesia"));

        let cleared = rt.clear_provider_key("grok").unwrap();
        assert!(!cleared.configured);
        assert_eq!(cleared.masked_key_preview, None);
    }
}
