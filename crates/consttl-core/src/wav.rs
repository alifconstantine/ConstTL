//! PCM16 LE WAV archiving with memory guardrails (`64 MiB` cap per audio track).

use std::fs;
use std::path::Path;

use thiserror::Error;

/// Maximum archived PCM bytes per track (matching Luna Translator's 64 MiB guardrail).
pub const MAX_AUDIO_ARCHIVE_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum WavError {
    #[error("PCM16 payload must have an even byte length, got {0}")]
    OddByteLength(usize),
    #[error("audio archive exceeds 64 MiB guardrail ({0} bytes)")]
    SizeLimitExceeded(usize),
    #[error("invalid sample rate ({0}) or channels ({1})")]
    InvalidFormat(u32, u16),
    #[error("failed to write WAV file: {0}")]
    Io(#[from] std::io::Error),
}

/// Wrap raw signed 16-bit little-endian PCM bytes in a standard RIFF/WAVE header.
pub fn encode_pcm16_wav(
    pcm16_le: &[u8],
    sample_rate: u32,
    channels: u16,
) -> Result<Vec<u8>, WavError> {
    if sample_rate == 0 || channels == 0 {
        return Err(WavError::InvalidFormat(sample_rate, channels));
    }
    if !pcm16_le.len().is_multiple_of(2) {
        return Err(WavError::OddByteLength(pcm16_le.len()));
    }
    if pcm16_le.len() > MAX_AUDIO_ARCHIVE_BYTES {
        return Err(WavError::SizeLimitExceeded(pcm16_le.len()));
    }

    let data_len = pcm16_le.len() as u32;
    let riff_chunk_size = 36u32.saturating_add(data_len);
    let byte_rate = sample_rate * u32::from(channels) * 2;
    let block_align = channels * 2;

    let mut out = Vec::with_capacity(44 + pcm16_le.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_chunk_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM fmt chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // AudioFormat = 1 (PCM)
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes()); // BitsPerSample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.extend_from_slice(pcm16_le);
    Ok(out)
}

/// Write raw PCM16 LE samples to disk as a valid `.wav` file, creating parent dirs automatically.
pub fn write_pcm16_wav_file(
    path: impl AsRef<Path>,
    pcm16_le: &[u8],
    sample_rate: u32,
    channels: u16,
) -> Result<(), WavError> {
    let bytes = encode_pcm16_wav(pcm16_le, sample_rate, channels)?;
    if let Some(parent) = path.as_ref().parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_valid_riff_wave_header() {
        let pcm = vec![0u8; 640]; // 20ms @ 16kHz mono
        let wav = encode_pcm16_wav(&pcm, 16_000, 1).unwrap();
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(wav.len(), 44 + 640);
    }

    #[test]
    fn rejects_odd_pcm_bytes() {
        assert!(matches!(
            encode_pcm16_wav(&[1, 2, 3], 16_000, 1),
            Err(WavError::OddByteLength(3))
        ));
    }
}
