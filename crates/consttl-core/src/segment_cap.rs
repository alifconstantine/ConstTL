//! Continuous-audio source segment cap (`MAX_SEGMENT_SECONDS`).
//!
//! Ensures providers that only finalize on silence cannot leave a single live caption
//! segment open indefinitely during continuous speech, streams, or videos.

pub const DEFAULT_MAX_SEGMENT_SECONDS: u32 = 45;
pub const MIN_MAX_SEGMENT_SECONDS: u32 = 10;

#[derive(Debug, Clone)]
pub struct SegmentCap {
    max_ms: i64,
    open_start_ms: Option<i64>,
    committed_prefix: String,
    forced_count: u32,
}

impl SegmentCap {
    /// Create a new segment cap. `0` disables capping; `1..10` is clamped up to `10` seconds.
    pub fn new(max_seconds: u32) -> Option<Self> {
        if max_seconds == 0 {
            return None;
        }
        let effective = max_seconds.max(MIN_MAX_SEGMENT_SECONDS);
        Some(Self {
            max_ms: i64::from(effective) * 1_000,
            open_start_ms: None,
            committed_prefix: String::new(),
            forced_count: 0,
        })
    }

    /// Inspect an incoming `source_update` snapshot and optionally emit a forced split segment.
    pub fn on_update(&mut self, running_text: &str, now_ms: i64) -> Option<(String, String)> {
        let start = *self.open_start_ms.get_or_insert(now_ms);
        if now_ms - start < self.max_ms {
            return None;
        }
        let remaining = running_text
            .strip_prefix(&self.committed_prefix)
            .unwrap_or(running_text)
            .trim_start();
        if remaining.is_empty() {
            return None;
        }
        let split_at = find_clause_boundary(remaining)?;
        let chunk = remaining[..split_at].trim().to_string();
        if chunk.is_empty() {
            return None;
        }
        self.committed_prefix =
            running_text[..running_text.len() - (remaining.len() - split_at)].to_string();
        self.open_start_ms = Some(now_ms);
        self.forced_count += 1;
        Some((format!("cap-{}", self.forced_count), chunk))
    }

    /// Trim an upstream `source_done` to any tail not already emitted by forced splits.
    pub fn on_done(&mut self, final_text: &str) -> Option<String> {
        let tail = final_text
            .strip_prefix(&self.committed_prefix)
            .unwrap_or(final_text)
            .trim()
            .to_string();
        self.open_start_ms = None;
        self.committed_prefix.clear();
        if tail.is_empty() {
            None
        } else {
            Some(tail)
        }
    }
}

fn find_clause_boundary(text: &str) -> Option<usize> {
    let puncts = [
        '.', '!', '?', ',', ';', ':', '。', '！', '？', '，', '、', '；',
    ];
    if let Some((idx, ch)) = text.char_indices().rev().find(|(_, c)| puncts.contains(c)) {
        return Some(idx + ch.len_utf8());
    }
    text.char_indices()
        .rev()
        .find(|(_, c)| c.is_whitespace())
        .map(|(idx, _)| idx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forces_split_at_clause_boundary_and_trims_tail() {
        let mut cap = SegmentCap::new(10).expect("cap enabled");
        assert!(cap.on_update("Hello world, this is a test", 0).is_none());
        let forced = cap.on_update("Hello world, this is a test", 10_500);
        assert_eq!(
            forced,
            Some(("cap-1".to_string(), "Hello world,".to_string()))
        );
        let tail = cap.on_done("Hello world, this is a test");
        assert_eq!(tail, Some("this is a test".to_string()));
    }
}
