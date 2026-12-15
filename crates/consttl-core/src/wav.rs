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
    #[error("invalid WAV file: {0}")]
    InvalidWav(String),
}

#[derive(Debug, Clone)]
pub struct ParsedWav {
    pub sample_rate: u32,
    pub channels: u16,
    pub pcm16_le: Vec<u8>,
}

/// Parse an uncompressed PCM16 LE WAV buffer and return sample rate, channels, and raw PCM data.
pub fn parse_pcm16_wav(bytes: &[u8]) -> Result<ParsedWav, WavError> {
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(WavError::InvalidWav("missing RIFF/WAVE header".into()));
    }
    let mut offset = 12usize;
    let mut sample_rate = None;
    let mut channels = None;
    let mut bits_per_sample = None;
    let mut audio_format = None;
    let mut pcm_data: Option<Vec<u8>> = None;

    while offset + 8 <= bytes.len() {
        let id = &bytes[offset..offset + 4];
        let size = u32::from_le_bytes(
            bytes[offset + 4..offset + 8]
                .try_into()
                .map_err(|_| WavError::InvalidWav("truncated chunk size".into()))?,
        ) as usize;
        offset += 8;
        if offset + size > bytes.len() {
            return Err(WavError::InvalidWav("chunk exceeds file size".into()));
        }
        if id == b"fmt " && size >= 16 {
            audio_format = Some(u16::from_le_bytes([bytes[offset], bytes[offset + 1]]));
            channels = Some(u16::from_le_bytes([bytes[offset + 2], bytes[offset + 3]]));
            sample_rate = Some(u32::from_le_bytes([
                bytes[offset + 4],
                bytes[offset + 5],
                bytes[offset + 6],
                bytes[offset + 7],
            ]));
            bits_per_sample = Some(u16::from_le_bytes([bytes[offset + 14], bytes[offset + 15]]));
        } else if id == b"data" {
            pcm_data = Some(bytes[offset..offset + size].to_vec());
        }
        offset += size + (size % 2);
    }

    if audio_format != Some(1) || bits_per_sample != Some(16) {
        return Err(WavError::InvalidWav(
            "only uncompressed 16-bit PCM WAV is supported".into(),
        ));
    }
    let pcm16_le = pcm_data.ok_or_else(|| WavError::InvalidWav("missing data chunk".into()))?;
    if !pcm16_le.len().is_multiple_of(2) {
        return Err(WavError::OddByteLength(pcm16_le.len()));
    }
    Ok(ParsedWav {
        sample_rate: sample_rate.unwrap_or(16_000),
        channels: channels.unwrap_or(1),
        pcm16_le,
    })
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
