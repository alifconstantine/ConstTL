//! Canonical 16 kHz mono PCM16 LE audio constants and stateful resamplers.

/// Canonical input sample rate across all clients (Desktop, Mobile, Web).
pub const CANONICAL_SAMPLE_RATE: u32 = 16_000;
/// Canonical channel count (mono).
pub const CANONICAL_CHANNELS: u16 = 1;
/// Canonical frame duration in milliseconds.
pub const CANONICAL_FRAME_MS: u32 = 20;
/// Canonical samples per 20 ms frame (`16_000 * 0.02 = 320`).
pub const CANONICAL_FRAME_SAMPLES: usize = 320;
/// Canonical bytes per 20 ms PCM16 LE frame (`320 * 2 = 640`).
pub const CANONICAL_FRAME_BYTES: usize = CANONICAL_FRAME_SAMPLES * 2;
/// Trailing silence flushed on session stop so providers finish final utterances cleanly.
pub const STOP_FLUSH_SILENCE_MS: u32 = 1_200;

/// Stateful continuous 16 kHz -> 24 kHz (exact 3:2) linear interpolator for PCM16 samples.
///
/// Preserves the trailing sample across arbitrary chunk boundaries (including odd lengths)
/// so streaming providers such as OpenAI Realtime receive click-free 24 kHz PCM16 audio.
#[derive(Debug, Default, Clone)]
pub struct LinearResampler16To24 {
    has_pending: bool,
    pending_sample: i16,
}

impl LinearResampler16To24 {
    pub fn new() -> Self {
        Self::default()
    }

    /// Upsample a slice of 16 kHz PCM16 samples into 24 kHz PCM16 samples.
    pub fn process(&mut self, input: &[i16]) -> Vec<i16> {
        if input.is_empty() {
            return Vec::new();
        }
        let mut out = Vec::with_capacity((input.len() * 3) / 2 + 2);
        let mut idx = 0;

        if self.has_pending {
            let s0 = self.pending_sample;
            let s1 = input[0];
            Self::emit_pair(s0, s1, &mut out);
            self.has_pending = false;
            idx = 1;
        }

        while idx + 1 < input.len() {
            Self::emit_pair(input[idx], input[idx + 1], &mut out);
            idx += 2;
        }

        if idx < input.len() {
            self.pending_sample = input[idx];
            self.has_pending = true;
        }

        out
    }

    /// Flush any leftover odd sample at end-of-stream.
    pub fn flush(&mut self) -> Vec<i16> {
        if !self.has_pending {
            return Vec::new();
        }
        self.has_pending = false;
        let s = self.pending_sample;
        vec![s, s]
    }

    #[inline]
    fn emit_pair(s0: i16, s1: i16, out: &mut Vec<i16>) {
        let a = i32::from(s0);
        let b = i32::from(s1);
        let mid1 = (a + 2 * b) / 3;
        // Exact 3:2 spacing for input pair [s0, s1] at t=0.0, 1.0 -> output at t=0.0, 0.667, 1.333
        // Approximated cleanly with linear interpolation between s0 and s1:
        let first = s0;
        let second = mid1.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
        let third = s1;
        out.push(first);
        out.push(second);
        out.push(third);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resampler_handles_odd_chunk_boundaries() {
        let mut r = LinearResampler16To24::new();
        let a = r.process(&[0, 300, 600]);
        let b = r.process(&[900]);
        assert_eq!(a.len(), 3);
        assert_eq!(b.len(), 3);
        assert_eq!(r.flush().len(), 0);
    }
}
