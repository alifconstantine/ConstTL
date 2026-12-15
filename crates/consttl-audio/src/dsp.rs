//! Pure-Rust DSP utilities: arbitrary-rate mono downsampling to 16 kHz,
//! strict 20 ms (`640`-byte) frame assembly, and 5-second silence detection.

use consttl_core::{CANONICAL_FRAME_MS, CANONICAL_FRAME_SAMPLES, CANONICAL_SAMPLE_RATE};

/// Silence threshold in dBFS below which a 20 ms frame counts as silent.
pub const SILENCE_THRESHOLD_DBFS: f32 = -50.0;
/// Duration of continuous silence before raising a user-facing mic warning (matching Luna PR #88).
pub const SILENCE_WARNING_AFTER_MS: u32 = 5_000;

#[derive(Debug, Clone, Copy)]
pub struct MicTelemetry {
    pub rms_dbfs: f32,
    /// Normalized 0.0..=1.0 meter level for UI waveform bars.
    pub level: f32,
    pub silence_warning: bool,
}

/// Stateful multi-channel -> mono mixdown and arbitrary-rate -> 16 kHz linear resampler.
#[derive(Debug, Clone)]
pub struct LinearDownsampler {
    src_rate: f64,
    dst_rate: f64,
    channels: usize,
    phase: f64,
    prev_sample: f32,
    initialized: bool,
}

impl LinearDownsampler {
    pub fn new(src_rate: u32, channels: u16) -> Self {
        Self {
            src_rate: f64::from(src_rate.max(8_000)),
            dst_rate: f64::from(CANONICAL_SAMPLE_RATE),
            channels: usize::from(channels.max(1)),
            phase: 0.0,
            prev_sample: 0.0,
            initialized: false,
        }
    }

    /// Process interleaved `f32` samples (`-1.0..=1.0`) and return resampled `16 kHz` mono `i16` samples.
    pub fn process_f32(&mut self, interleaved: &[f32]) -> Vec<i16> {
        if interleaved.is_empty() {
            return Vec::new();
        }
        let frame_count = interleaved.len() / self.channels;
        if frame_count == 0 {
            return Vec::new();
        }
        let step = self.src_rate / self.dst_rate;
        let est_out = ((frame_count as f64) / step).ceil() as usize + 2;
        let mut out = Vec::with_capacity(est_out);

        let mut mono = Vec::with_capacity(frame_count);
        for frame in interleaved.chunks_exact(self.channels) {
            let sum: f32 = frame.iter().copied().sum();
            mono.push((sum / self.channels as f32).clamp(-1.0, 1.0));
        }

        if !self.initialized {
            self.prev_sample = mono[0];
            self.initialized = true;
        }

        if (self.src_rate - self.dst_rate).abs() < 1.0 {
            for s in mono {
                out.push(f32_to_i16(s));
            }
            return out;
        }

        while self.phase < mono.len() as f64 {
            let idx = self.phase.floor() as isize;
            let frac = (self.phase - self.phase.floor()) as f32;
            let s0 = if idx <= 0 {
                self.prev_sample
            } else {
                mono[(idx - 1) as usize]
            };
            let s1 = mono[(idx.max(0) as usize).min(mono.len() - 1)];
            let interp = s0 + (s1 - s0) * frac;
            out.push(f32_to_i16(interp));
            self.phase += step;
        }
        self.phase -= mono.len() as f64;
        self.prev_sample = *mono.last().unwrap_or(&self.prev_sample);
        out
    }
}

#[inline]
fn f32_to_i16(s: f32) -> i16 {
    let clamped = s.clamp(-1.0, 1.0);
    if clamped < 0.0 {
        (clamped * 32768.0).round().clamp(-32768.0, 32767.0) as i16
    } else {
        (clamped * 32767.0).round().clamp(-32768.0, 32767.0) as i16
    }
}

/// Buffers mono 16 kHz `i16` samples and emits exact 20 ms (`320` samples / `640` bytes) PCM16 LE frames.
#[derive(Debug, Default)]
pub struct FrameAssembler {
    buf: Vec<i16>,
}

impl FrameAssembler {
    pub fn new() -> Self {
        Self {
            buf: Vec::with_capacity(CANONICAL_FRAME_SAMPLES * 2),
        }
    }

    pub fn push(&mut self, samples: &[i16]) -> Vec<Vec<u8>> {
        self.buf.extend_from_slice(samples);
        let mut frames = Vec::new();
        while self.buf.len() >= CANONICAL_FRAME_SAMPLES {
            let mut bytes = Vec::with_capacity(CANONICAL_FRAME_SAMPLES * 2);
            for s in self.buf.drain(..CANONICAL_FRAME_SAMPLES) {
                bytes.extend_from_slice(&s.to_le_bytes());
            }
            frames.push(bytes);
        }
        frames
    }
}

/// Tracks frame RMS loudness and triggers a warning after 5 seconds of continuous mic silence.
#[derive(Debug, Default)]
pub struct MicSilenceDetector {
    silent_ms: u32,
}

impl MicSilenceDetector {
    pub fn new() -> Self {
        Self::default()
    }

    /// Analyze one 20 ms PCM16 LE frame and return live telemetry + silence warning state.
    pub fn observe_frame(&mut self, pcm16_le: &[u8]) -> MicTelemetry {
        let mut sum_sq = 0.0f64;
        let mut count = 0usize;
        for pair in pcm16_le.as_chunks::<2>().0 {
            let s = f64::from(i16::from_le_bytes(*pair)) / 32768.0;
            sum_sq += s * s;
            count += 1;
        }
        let rms = if count > 0 {
            (sum_sq / count as f64).sqrt() as f32
        } else {
            0.0
        };
        let rms_dbfs = if rms > 1e-6 {
            20.0 * rms.log10()
        } else {
            -96.0
        };

        if rms_dbfs < SILENCE_THRESHOLD_DBFS {
            self.silent_ms = self.silent_ms.saturating_add(CANONICAL_FRAME_MS);
        } else {
            self.silent_ms = 0;
        }

        // Map -60 dBFS..0 dBFS onto 0.0..=1.0 for smooth UI waveform display.
        let level = ((rms_dbfs + 60.0) / 60.0).clamp(0.0, 1.0);
        MicTelemetry {
            rms_dbfs,
            level,
            silence_warning: self.silent_ms >= SILENCE_WARNING_AFTER_MS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downsamples_48khz_stereo_to_16khz_mono_canonical_frames() {
        let mut ds = LinearDownsampler::new(48_000, 2);
        let mut asm = FrameAssembler::new();
        // 40ms @ 48kHz stereo = 1920 stereo frames = 3840 f32 samples -> 640 mono 16kHz samples = 2 frames
        let input = vec![0.25f32; 48_000 / 25 * 2];
        let mono = ds.process_f32(&input);
        let frames = asm.push(&mono);
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].len(), 640);
    }

    #[test]
    fn silence_detector_warns_after_5_seconds_and_resets_on_speech() {
        let mut det = MicSilenceDetector::new();
        let silent = vec![0u8; 640];
        for i in 0..249 {
            let t = det.observe_frame(&silent);
            assert!(!t.silence_warning, "unexpected warning at frame {i}");
        }
        let t250 = det.observe_frame(&silent);
        assert!(t250.silence_warning, "expected silence warning at 5.0s");

        // Audible speech resets silence warning immediately
        let mut loud = Vec::with_capacity(640);
        for _ in 0..320 {
            loud.extend_from_slice(&8000i16.to_le_bytes());
        }
        let t_speech = det.observe_frame(&loud);
        assert!(!t_speech.silence_warning);
        assert!(t_speech.level > 0.5);
    }
}
