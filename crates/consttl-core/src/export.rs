//! Bilingual & single-track subtitle exporter (`.srt`, `.vtt` WebVTT, `.txt`).

use serde::{Deserialize, Serialize};

use crate::storage::TranscriptSegment;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleFormat {
    Srt,
    Vtt,
    Txt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleTrackMode {
    Bilingual,
    TargetOnly,
    SourceOnly,
}

/// Export transcript segments to standard `.srt`, `.vtt`, or `.txt`.
pub fn export_subtitles(
    segments: &[TranscriptSegment],
    format: SubtitleFormat,
    track: SubtitleTrackMode,
) -> String {
    let cues: Vec<(i64, i64, String)> = segments
        .iter()
        .filter_map(|seg| {
            let body = format_cue_text(seg, track);
            if body.is_empty() {
                return None;
            }
            let start = seg.start_ms.max(0);
            let end = seg.end_ms.max(start + 500);
            Some((start, end, body))
        })
        .collect();

    match format {
        SubtitleFormat::Srt => {
            let mut out = String::new();
            for (idx, (start, end, body)) in cues.iter().enumerate() {
                if idx > 0 {
                    out.push('\n');
                }
                out.push_str(&format!(
                    "{}\n{} --> {}\n{}\n",
                    idx + 1,
                    format_timestamp(*start, ','),
                    format_timestamp(*end, ','),
                    body
                ));
            }
            out
        }
        SubtitleFormat::Vtt => {
            let mut out = String::from("WEBVTT\n\n");
            for (idx, (start, end, body)) in cues.iter().enumerate() {
                if idx > 0 {
                    out.push('\n');
                }
                out.push_str(&format!(
                    "{} --> {}\n{}\n",
                    format_timestamp(*start, '.'),
                    format_timestamp(*end, '.'),
                    body
                ));
            }
            out
        }
        SubtitleFormat::Txt => cues
            .iter()
            .map(|(start, _, body)| {
                format!(
                    "[{}] {}",
                    format_short_time(*start),
                    body.replace('\n', " | ")
                )
            })
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

fn format_cue_text(seg: &TranscriptSegment, track: SubtitleTrackMode) -> String {
    let src = seg.source_text.trim();
    let tgt = seg.translation_text.trim();
    match track {
        SubtitleTrackMode::SourceOnly => src.to_string(),
        SubtitleTrackMode::TargetOnly => tgt.to_string(),
        SubtitleTrackMode::Bilingual => match (src.is_empty(), tgt.is_empty()) {
            (false, false) => format!("{src}\n{tgt}"),
            (false, true) => src.to_string(),
            (true, false) => tgt.to_string(),
            (true, true) => String::new(),
        },
    }
}

fn format_timestamp(ms: i64, millis_sep: char) -> String {
    let clamped = ms.max(0);
    let hours = clamped / 3_600_000;
    let minutes = (clamped % 3_600_000) / 60_000;
    let seconds = (clamped % 60_000) / 1_000;
    let millis = clamped % 1_000;
    format!("{hours:02}:{minutes:02}:{seconds:02}{millis_sep}{millis:03}")
}

fn format_short_time(ms: i64) -> String {
    let clamped = ms.max(0);
    let minutes = clamped / 60_000;
    let seconds = (clamped % 60_000) / 1_000;
    format!("{minutes:02}:{seconds:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_segments() -> Vec<TranscriptSegment> {
        vec![
            TranscriptSegment {
                id: "seg-1".into(),
                session_id: "s-1".into(),
                seq: 0,
                start_ms: 1_250,
                end_ms: 4_500,
                source_text: "Good morning everyone.".into(),
                target_language: "id".into(),
                translation_text: "Selamat pagi semuanya.".into(),
                speaker_side: None,
            },
            TranscriptSegment {
                id: "seg-2".into(),
                session_id: "s-1".into(),
                seq: 1,
                start_ms: 5_000,
                end_ms: 8_200,
                source_text: "Let's start the meeting.".into(),
                target_language: "id".into(),
                translation_text: "Mari kita mulai rapatnya.".into(),
                speaker_side: None,
            },
        ]
    }

    #[test]
    fn exports_bilingual_srt_and_vtt() {
        let segs = sample_segments();
        let srt = export_subtitles(&segs, SubtitleFormat::Srt, SubtitleTrackMode::Bilingual);
        assert!(srt.contains(
            "1\n00:00:01,250 --> 00:00:04,500\nGood morning everyone.\nSelamat pagi semuanya."
        ));
        assert!(srt.contains(
            "2\n00:00:05,000 --> 00:00:08,200\nLet's start the meeting.\nMari kita mulai rapatnya."
        ));

        let vtt = export_subtitles(&segs, SubtitleFormat::Vtt, SubtitleTrackMode::TargetOnly);
        assert!(vtt.starts_with("WEBVTT\n\n00:00:01.250 --> 00:00:04.500\nSelamat pagi semuanya."));
        assert!(!vtt.contains("Good morning everyone."));
    }
}
