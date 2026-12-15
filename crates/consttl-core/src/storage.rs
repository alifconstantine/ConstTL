//! Embedded SQLite + FTS5 history persistence & non-secret provider settings store.
//!
//! Replaces monolithic JSON state files with indexed full-text search, safe concurrent
//! updates, and clean separation between non-secret settings (SQLite) and API keys (OS Keychain).

use std::fs;
use std::path::Path;
use std::sync::Mutex;

use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::events::{EngineMode, TranslationMode};

#[derive(Debug, Error)]
pub enum HistoryError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("session `{0}` not found")]
    NotFound(String),
    #[error("invalid title (must be 1..=120 chars)")]
    InvalidTitle,
    #[error("database lock poisoned")]
    LockPoisoned,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewSessionInput {
    pub title: String,
    pub mode: TranslationMode,
    pub engine: EngineMode,
    pub provider_id: String,
    pub source_language: String,
    pub target_languages: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptSegment {
    pub id: String,
    pub session_id: String,
    pub seq: i64,
    pub start_ms: i64,
    pub end_ms: i64,
    pub source_text: String,
    pub target_language: String,
    pub translation_text: String,
    pub speaker_side: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistorySessionSummary {
    pub id: String,
    pub title: String,
    pub mode: TranslationMode,
    pub engine: EngineMode,
    pub provider_id: String,
    pub source_language: String,
    pub target_languages: Vec<String>,
    pub duration_ms: i64,
    pub created_at: String,
    pub segment_count: i64,
    pub preview_source: String,
    pub preview_translation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistorySessionDetail {
    pub summary: HistorySessionSummary,
    pub segments: Vec<TranscriptSegment>,
    pub input_wav_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistorySearchHit {
    pub session_id: String,
    pub session_title: String,
    pub segment_id: String,
    pub start_ms: i64,
    pub source_text: String,
    pub translation_text: String,
}

pub struct HistoryStore {
    conn: Mutex<Connection>,
}

impl HistoryStore {
    /// Open or create a persistent SQLite database at `db_path`.
    pub fn open(db_path: impl AsRef<Path>) -> Result<Self, HistoryError> {
        if let Some(parent) = db_path.as_ref().parent() {
            fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(db_path)?;
        Self::init(conn)
    }

    /// Open an in-memory SQLite database (for automated tests).
    pub fn open_in_memory() -> Result<Self, HistoryError> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self, HistoryError> {
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS sessions (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                mode TEXT NOT NULL,
                engine TEXT NOT NULL,
                provider_id TEXT NOT NULL,
                source_language TEXT NOT NULL,
                target_languages_json TEXT NOT NULL,
                duration_ms INTEGER NOT NULL DEFAULT 0,
                input_wav_path TEXT,
                created_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS segments (
                rowid INTEGER PRIMARY KEY AUTOINCREMENT,
                id TEXT NOT NULL UNIQUE,
                session_id TEXT NOT NULL REFERENCES sessions(id) ON DELETE CASCADE,
                seq INTEGER NOT NULL,
                start_ms INTEGER NOT NULL,
                end_ms INTEGER NOT NULL,
                source_text TEXT NOT NULL,
                target_language TEXT NOT NULL,
                translation_text TEXT NOT NULL,
                speaker_side TEXT
            );

            CREATE INDEX IF NOT EXISTS idx_segments_session_seq
                ON segments(session_id, seq);

            CREATE VIRTUAL TABLE IF NOT EXISTS segments_fts USING fts5(
                source_text,
                translation_text,
                content='segments',
                content_rowid='rowid'
            );

            CREATE TRIGGER IF NOT EXISTS segments_ai AFTER INSERT ON segments BEGIN
                INSERT INTO segments_fts(rowid, source_text, translation_text)
                VALUES (new.rowid, new.source_text, new.translation_text);
            END;

            CREATE TRIGGER IF NOT EXISTS segments_ad AFTER DELETE ON segments BEGIN
                INSERT INTO segments_fts(segments_fts, rowid, source_text, translation_text)
                VALUES ('delete', old.rowid, old.source_text, old.translation_text);
            END;

            CREATE TABLE IF NOT EXISTS provider_settings (
                provider_id TEXT PRIMARY KEY,
                settings_json TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );
            "#,
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn create_session(
        &self,
        input: NewSessionInput,
    ) -> Result<HistorySessionSummary, HistoryError> {
        let id = format!("cs-{}", Uuid::new_v4().simple());
        let created_at = Utc::now().to_rfc3339();
        let title = if input.title.trim().is_empty() {
            "Live Interpreting Session".to_string()
        } else {
            input.title.trim().to_string()
        };
        let mode_json = serde_json::to_string(&input.mode)?;
        let engine_json = serde_json::to_string(&input.engine)?;
        let targets_json = serde_json::to_string(&input.target_languages)?;

        let conn = self.conn.lock().map_err(|_| HistoryError::LockPoisoned)?;
        conn.execute(
            "INSERT INTO sessions (id, title, mode, engine, provider_id, source_language, target_languages_json, duration_ms, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8)",
            params![
                id,
                title,
                mode_json,
                engine_json,
                input.provider_id,
                input.source_language,
                targets_json,
                created_at
            ],
        )?;

        Ok(HistorySessionSummary {
            id,
            title,
            mode: input.mode,
            engine: input.engine,
            provider_id: input.provider_id,
            source_language: input.source_language,
            target_languages: input.target_languages,
            duration_ms: 0,
            created_at,
            segment_count: 0,
            preview_source: String::new(),
            preview_translation: String::new(),
        })
    }

    pub fn append_segment(&self, seg: &TranscriptSegment) -> Result<(), HistoryError> {
        let conn = self.conn.lock().map_err(|_| HistoryError::LockPoisoned)?;
        conn.execute(
            "INSERT INTO segments (id, session_id, seq, start_ms, end_ms, source_text, target_language, translation_text, speaker_side)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                seg.id,
                seg.session_id,
                seg.seq,
                seg.start_ms,
                seg.end_ms,
                seg.source_text,
                seg.target_language,
                seg.translation_text,
                seg.speaker_side
            ],
        )?;
        conn.execute(
            "UPDATE sessions SET duration_ms = MAX(duration_ms, ?1) WHERE id = ?2",
            params![seg.end_ms, seg.session_id],
        )?;
        Ok(())
    }

    pub fn set_input_wav_path(&self, session_id: &str, path: &str) -> Result<(), HistoryError> {
        let conn = self.conn.lock().map_err(|_| HistoryError::LockPoisoned)?;
        conn.execute(
            "UPDATE sessions SET input_wav_path = ?1 WHERE id = ?2",
            params![path, session_id],
        )?;
        Ok(())
    }

    pub fn list_sessions(&self, limit: usize) -> Result<Vec<HistorySessionSummary>, HistoryError> {
        let conn = self.conn.lock().map_err(|_| HistoryError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "SELECT
                s.id, s.title, s.mode, s.engine, s.provider_id, s.source_language,
                s.target_languages_json, s.duration_ms, s.created_at,
                (SELECT COUNT(*) FROM segments g WHERE g.session_id = s.id) AS seg_count,
                COALESCE((SELECT g.source_text FROM segments g WHERE g.session_id = s.id ORDER BY g.seq ASC LIMIT 1), '') AS prev_src,
                COALESCE((SELECT g.translation_text FROM segments g WHERE g.session_id = s.id ORDER BY g.seq ASC LIMIT 1), '') AS prev_tgt
             FROM sessions s
             ORDER BY s.created_at DESC
             LIMIT ?1",
        )?;

        let rows = stmt.query_map(params![limit as i64], |row| {
            let mode_raw: String = row.get(2)?;
            let engine_raw: String = row.get(3)?;
            let targets_raw: String = row.get(6)?;
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                mode_raw,
                engine_raw,
                row.get::<_, String>(4)?,
                row.get::<_, String>(5)?,
                targets_raw,
                row.get::<_, i64>(7)?,
                row.get::<_, String>(8)?,
                row.get::<_, i64>(9)?,
                row.get::<_, String>(10)?,
                row.get::<_, String>(11)?,
            ))
        })?;

        let mut out = Vec::new();
        for r in rows {
            let (
                id,
                title,
                mode_raw,
                engine_raw,
                provider_id,
                source_language,
                targets_raw,
                duration_ms,
                created_at,
                segment_count,
                preview_source,
                preview_translation,
            ) = r?;
            out.push(HistorySessionSummary {
                id,
                title,
                mode: serde_json::from_str(&mode_raw)?,
                engine: serde_json::from_str(&engine_raw)?,
                provider_id,
                source_language,
                target_languages: serde_json::from_str(&targets_raw)?,
                duration_ms,
                created_at,
                segment_count,
                preview_source,
                preview_translation,
            });
        }
        Ok(out)
    }

    pub fn get_session_detail(
        &self,
        session_id: &str,
    ) -> Result<HistorySessionDetail, HistoryError> {
        let conn = self.conn.lock().map_err(|_| HistoryError::LockPoisoned)?;
        let header = conn
            .query_row(
                "SELECT id, title, mode, engine, provider_id, source_language, target_languages_json, duration_ms, created_at, input_wav_path
                 FROM sessions WHERE id = ?1",
                params![session_id],
                |row| {
                    Ok((
                        row.get::<_, String>(0)?,
                        row.get::<_, String>(1)?,
                        row.get::<_, String>(2)?,
                        row.get::<_, String>(3)?,
                        row.get::<_, String>(4)?,
                        row.get::<_, String>(5)?,
                        row.get::<_, String>(6)?,
                        row.get::<_, i64>(7)?,
                        row.get::<_, String>(8)?,
                        row.get::<_, Option<String>>(9)?,
                    ))
                },
            )
            .optional()?
            .ok_or_else(|| HistoryError::NotFound(session_id.to_string()))?;

        let mut seg_stmt = conn.prepare(
            "SELECT id, session_id, seq, start_ms, end_ms, source_text, target_language, translation_text, speaker_side
             FROM segments WHERE session_id = ?1 ORDER BY seq ASC",
        )?;
        let segments: Vec<TranscriptSegment> = seg_stmt
            .query_map(params![session_id], |row| {
                Ok(TranscriptSegment {
                    id: row.get(0)?,
                    session_id: row.get(1)?,
                    seq: row.get(2)?,
                    start_ms: row.get(3)?,
                    end_ms: row.get(4)?,
                    source_text: row.get(5)?,
                    target_language: row.get(6)?,
                    translation_text: row.get(7)?,
                    speaker_side: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let preview_source = segments
            .first()
            .map(|s| s.source_text.clone())
            .unwrap_or_default();
        let preview_translation = segments
            .first()
            .map(|s| s.translation_text.clone())
            .unwrap_or_default();

        Ok(HistorySessionDetail {
            summary: HistorySessionSummary {
                id: header.0,
                title: header.1,
                mode: serde_json::from_str(&header.2)?,
                engine: serde_json::from_str(&header.3)?,
                provider_id: header.4,
                source_language: header.5,
                target_languages: serde_json::from_str(&header.6)?,
                duration_ms: header.7,
                created_at: header.8,
                segment_count: segments.len() as i64,
                preview_source,
                preview_translation,
            },
            segments,
            input_wav_path: header.9,
        })
    }

    /// Full-text keyword search across all saved source & translated captions (FTS5).
    pub fn search_segments(
        &self,
        raw_query: &str,
        limit: usize,
    ) -> Result<Vec<HistorySearchHit>, HistoryError> {
        let cleaned: Vec<String> = raw_query
            .split_whitespace()
            .filter_map(|w| {
                let safe: String = w
                    .chars()
                    .filter(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if safe.is_empty() {
                    None
                } else {
                    Some(format!("\"{safe}\"*"))
                }
            })
            .collect();
        if cleaned.is_empty() {
            return Ok(Vec::new());
        }
        let fts_query = cleaned.join(" AND ");

        let conn = self.conn.lock().map_err(|_| HistoryError::LockPoisoned)?;
        let mut stmt = conn.prepare(
            "SELECT g.session_id, s.title, g.id, g.start_ms, g.source_text, g.translation_text
             FROM segments_fts f
             JOIN segments g ON g.rowid = f.rowid
             JOIN sessions s ON s.id = g.session_id
             WHERE segments_fts MATCH ?1
             ORDER BY rank
             LIMIT ?2",
        )?;
        let hits = stmt
            .query_map(params![fts_query, limit as i64], |row| {
                Ok(HistorySearchHit {
                    session_id: row.get(0)?,
                    session_title: row.get(1)?,
                    segment_id: row.get(2)?,
                    start_ms: row.get(3)?,
                    source_text: row.get(4)?,
                    translation_text: row.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(hits)
    }

    pub fn rename_session(&self, session_id: &str, new_title: &str) -> Result<(), HistoryError> {
        let trimmed = new_title.trim();
        if trimmed.is_empty() || trimmed.chars().count() > 120 {
            return Err(HistoryError::InvalidTitle);
        }
        let conn = self.conn.lock().map_err(|_| HistoryError::LockPoisoned)?;
        let affected = conn.execute(
            "UPDATE sessions SET title = ?1 WHERE id = ?2",
            params![trimmed, session_id],
        )?;
        if affected == 0 {
            return Err(HistoryError::NotFound(session_id.to_string()));
        }
        Ok(())
    }

    pub fn delete_session(&self, session_id: &str) -> Result<(), HistoryError> {
        let conn = self.conn.lock().map_err(|_| HistoryError::LockPoisoned)?;
        let affected = conn.execute("DELETE FROM sessions WHERE id = ?1", params![session_id])?;
        if affected == 0 {
            return Err(HistoryError::NotFound(session_id.to_string()));
        }
        Ok(())
    }

    pub fn save_provider_settings_json(
        &self,
        provider_id: &str,
        settings_json: &str,
    ) -> Result<(), HistoryError> {
        let now = Utc::now().to_rfc3339();
        let conn = self.conn.lock().map_err(|_| HistoryError::LockPoisoned)?;
        conn.execute(
            "INSERT INTO provider_settings (provider_id, settings_json, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(provider_id) DO UPDATE SET settings_json = excluded.settings_json, updated_at = excluded.updated_at",
            params![provider_id, settings_json, now],
        )?;
        Ok(())
    }

    pub fn load_provider_settings_json(
        &self,
        provider_id: &str,
    ) -> Result<Option<String>, HistoryError> {
        let conn = self.conn.lock().map_err(|_| HistoryError::LockPoisoned)?;
        let val = conn
            .query_row(
                "SELECT settings_json FROM provider_settings WHERE provider_id = ?1",
                params![provider_id],
                |row| row.get::<_, String>(0),
            )
            .optional()?;
        Ok(val)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqlite_crud_and_fts5_search() {
        let db = HistoryStore::open_in_memory().unwrap();
        let session = db
            .create_session(NewSessionInput {
                title: "Product Sync".into(),
                mode: TranslationMode::Voice,
                engine: EngineMode::Byok,
                provider_id: "gemini".into(),
                source_language: "en".into(),
                target_languages: vec!["id".into()],
            })
            .unwrap();

        db.append_segment(&TranscriptSegment {
            id: "seg-1".into(),
            session_id: session.id.clone(),
            seq: 0,
            start_ms: 1_000,
            end_ms: 3_500,
            source_text: "Simultaneous interpreting is live.".into(),
            target_language: "id".into(),
            translation_text: "Penerjemahan simultan sudah aktif.".into(),
            speaker_side: None,
        })
        .unwrap();

        let hits = db.search_segments("simultan", 10).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].start_ms, 1_000);

        db.rename_session(&session.id, "Weekly Standup").unwrap();
        let detail = db.get_session_detail(&session.id).unwrap();
        assert_eq!(detail.summary.title, "Weekly Standup");
        assert_eq!(detail.segments.len(), 1);

        db.delete_session(&session.id).unwrap();
        assert!(db.list_sessions(10).unwrap().is_empty());
    }
}
