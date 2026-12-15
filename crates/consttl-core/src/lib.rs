//! Core contracts, canonical audio utilities, segment capping, OS keyring secrets,
//! SQLite + FTS5 history store, WAV archiving, and SRT/WebVTT/TXT subtitle export.

pub mod audio;
pub mod events;
pub mod export;
pub mod languages;
pub mod secrets;
pub mod segment_cap;
pub mod storage;
pub mod wav;

pub use audio::{
    LinearResampler16To24, CANONICAL_CHANNELS, CANONICAL_FRAME_BYTES, CANONICAL_FRAME_MS,
    CANONICAL_FRAME_SAMPLES, CANONICAL_SAMPLE_RATE, STOP_FLUSH_SILENCE_MS,
};
pub use events::{CoreEvent, EngineMode, SessionConfig, SessionState, TranslationMode};
pub use export::{export_subtitles, SubtitleFormat, SubtitleTrackMode};
pub use languages::{supported_languages, LanguageSpec};
pub use secrets::{mask_api_key, InMemorySecretStore, OsKeyringStore, SecretError, SecretStore};
pub use segment_cap::{SegmentCap, DEFAULT_MAX_SEGMENT_SECONDS, MIN_MAX_SEGMENT_SECONDS};
pub use storage::{
    HistoryError, HistorySearchHit, HistorySessionDetail, HistorySessionSummary, HistoryStore,
    NewSessionInput, TranscriptSegment,
};
pub use wav::{
    encode_pcm16_wav, parse_pcm16_wav, write_pcm16_wav_file, ParsedWav, WavError,
    MAX_AUDIO_ARCHIVE_BYTES,
};
