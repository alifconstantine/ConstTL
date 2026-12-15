//! Shared Rust runtime facade exposed to Tauri Desktop commands and Flutter Mobile (`flutter_rust_bridge`).

use std::path::Path;
use std::sync::Arc;

use consttl_core::{
    export_subtitles, supported_languages, HistoryError, HistorySearchHit, HistorySessionDetail,
    HistorySessionSummary, HistoryStore, InMemorySecretStore, LanguageSpec, OsKeyringStore,
    SecretError, SecretStore, SubtitleFormat, SubtitleTrackMode,
};
use consttl_models::{
    default_model_packs, recommend_pack_tier, HardwareProfile, ModelPackSpec, ModelPackTier,
};
use consttl_providers::{builtin_provider_catalog, ProviderDescriptor, ProviderUserSettings};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RuntimeError {
    #[error("history store error: {0}")]
    History(#[from] HistoryError),
    #[error("secure storage error: {0}")]
    Secret(#[from] SecretError),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("unknown provider `{0}`")]
    UnknownProvider(String),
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
pub struct ExportResult {
    pub filename: String,
    pub mime_type: String,
    pub content: String,
}

/// Stateful local-first application runtime shared between Desktop Tauri and Mobile Flutter.
pub struct AppRuntime {
    history: HistoryStore,
    secrets: Arc<dyn SecretStore>,
}

impl AppRuntime {
    /// Open persistent SQLite DB + OS-native keyring (Windows Credential Manager / macOS Keychain / Linux Secret Service).
    pub fn open(data_dir: impl AsRef<Path>) -> Result<Self, RuntimeError> {
        let db_path = data_dir.as_ref().join("consttl.db");
        let history = HistoryStore::open(db_path)?;
        Ok(Self {
            history,
            secrets: Arc::new(OsKeyringStore),
        })
    }

    /// Create an isolated in-memory runtime for automated tests.
    pub fn in_memory() -> Result<Self, RuntimeError> {
        Ok(Self {
            history: HistoryStore::open_in_memory()?,
            secrets: Arc::new(InMemorySecretStore::default()),
        })
    }

    pub fn history(&self) -> &HistoryStore {
        &self.history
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
    use consttl_core::{EngineMode, NewSessionInput, TranscriptSegment, TranslationMode};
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
