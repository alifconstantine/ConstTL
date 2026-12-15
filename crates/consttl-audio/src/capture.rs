//! Native cross-platform microphone enumeration & capture via `cpal`
//! (Windows WASAPI, macOS CoreAudio, Linux ALSA/PipeWire).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::SampleFormat;
use tokio::sync::mpsc;

use crate::dsp::{FrameAssembler, LinearDownsampler, MicSilenceDetector, MicTelemetry};
use crate::{AudioDeviceInfo, AudioError, AudioSourceKind};

/// Enumerate available OS microphones and output speakers.
pub fn list_audio_devices() -> Result<Vec<AudioDeviceInfo>, AudioError> {
    let host = cpal::default_host();
    let default_in = host
        .default_input_device()
        .and_then(|d| d.name().ok())
        .unwrap_or_default();
    let default_out = host
        .default_output_device()
        .and_then(|d| d.name().ok())
        .unwrap_or_default();

    let mut out = Vec::new();
    if let Ok(inputs) = host.input_devices() {
        for (idx, dev) in inputs.enumerate() {
            if let Ok(name) = dev.name() {
                out.push(AudioDeviceInfo {
                    id: format!("in:{idx}:{name}"),
                    is_default: !default_in.is_empty() && name == default_in,
                    name,
                    kind: AudioSourceKind::Microphone,
                });
            }
        }
    }
    if let Ok(outputs) = host.output_devices() {
        for (idx, dev) in outputs.enumerate() {
            if let Ok(name) = dev.name() {
                out.push(AudioDeviceInfo {
                    id: format!("out:{idx}:{name}"),
                    is_default: !default_out.is_empty() && name == default_out,
                    name,
                    kind: AudioSourceKind::AudioOutput,
                });
            }
        }
    }
    Ok(out)
}

/// Active microphone capture handle. Dropping or calling `stop()` cleanly closes the OS audio stream.
pub struct MicCaptureHandle {
    stop_flag: Arc<AtomicBool>,
    join_handle: Option<JoinHandle<()>>,
}

impl MicCaptureHandle {
    pub fn stop(mut self) {
        self.stop_inner();
    }

    fn stop_inner(&mut self) {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(handle) = self.join_handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for MicCaptureHandle {
    fn drop(&mut self) {
        self.stop_inner();
    }
}

/// Open a native OS microphone stream on a dedicated audio thread and push canonical
/// `16 kHz` mono PCM16 LE 20 ms (`640`-byte) frames to `pcm_tx`.
pub fn start_mic_capture(
    device_id: Option<String>,
    pcm_tx: mpsc::Sender<Vec<u8>>,
    level_tx: Option<mpsc::Sender<MicTelemetry>>,
) -> Result<MicCaptureHandle, AudioError> {
    let stop_flag = Arc::new(AtomicBool::new(false));
    let thread_stop = Arc::clone(&stop_flag);
    let (init_tx, init_rx) = std::sync::mpsc::channel::<Result<(), AudioError>>();

    let join_handle = thread::Builder::new()
        .name("consttl-mic-capture".into())
        .spawn(move || {
            let result = run_mic_thread(device_id, pcm_tx, level_tx, thread_stop, init_tx);
            if let Err(err) = result {
                eprintln!("consttl-audio mic thread ended: {err}");
            }
        })
        .map_err(|e| AudioError::Backend(e.to_string()))?;

    match init_rx.recv() {
        Ok(Ok(())) => Ok(MicCaptureHandle {
            stop_flag,
            join_handle: Some(join_handle),
        }),
        Ok(Err(e)) => {
            let _ = join_handle.join();
            Err(e)
        }
        Err(_) => {
            let _ = join_handle.join();
            Err(AudioError::Backend(
                "mic capture thread terminated during init".into(),
            ))
        }
    }
}

fn run_mic_thread(
    device_id: Option<String>,
    pcm_tx: mpsc::Sender<Vec<u8>>,
    level_tx: Option<mpsc::Sender<MicTelemetry>>,
    stop_flag: Arc<AtomicBool>,
    init_tx: std::sync::mpsc::Sender<Result<(), AudioError>>,
) -> Result<(), AudioError> {
    let host = cpal::default_host();
    let device = match device_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(wanted) => {
            let target_name = wanted.splitn(3, ':').nth(2).unwrap_or(wanted);
            host.input_devices()
                .map_err(|e| AudioError::Backend(e.to_string()))?
                .find(|d| d.name().ok().as_deref() == Some(target_name))
                .ok_or_else(|| AudioError::DeviceNotFound(wanted.to_string()))?
        }
        None => host
            .default_input_device()
            .ok_or(AudioError::NoInputDevice)?,
    };

    let config = device
        .default_input_config()
        .map_err(|e| AudioError::Backend(e.to_string()))?;
    let sample_rate = config.sample_rate().0;
    let channels = config.channels();
    let sample_format = config.sample_format();
    let stream_cfg: cpal::StreamConfig = config.into();

    let mut downsampler = LinearDownsampler::new(sample_rate, channels);
    let mut assembler = FrameAssembler::new();
    let mut detector = MicSilenceDetector::new();
    let mut frame_counter: u32 = 0;

    let mut push_f32 = move |samples: &[f32]| {
        let mono = downsampler.process_f32(samples);
        for frame in assembler.push(&mono) {
            let telemetry = detector.observe_frame(&frame);
            let _ = pcm_tx.try_send(frame);
            frame_counter = frame_counter.wrapping_add(1);
            // Emit UI mic level telemetry every ~100 ms (5 x 20 ms frames) to keep IPC light.
            if frame_counter.is_multiple_of(5) {
                if let Some(ref ltx) = level_tx {
                    let _ = ltx.try_send(telemetry);
                }
            }
        }
    };

    let err_fn = |err: cpal::StreamError| {
        eprintln!("consttl-audio stream error: {err}");
    };

    let stream = match sample_format {
        SampleFormat::F32 => device.build_input_stream(
            &stream_cfg,
            move |data: &[f32], _| push_f32(data),
            err_fn,
            None,
        ),
        SampleFormat::I16 => device.build_input_stream(
            &stream_cfg,
            move |data: &[i16], _| {
                let f: Vec<f32> = data.iter().map(|&s| f32::from(s) / 32768.0).collect();
                push_f32(&f);
            },
            err_fn,
            None,
        ),
        SampleFormat::U16 => device.build_input_stream(
            &stream_cfg,
            move |data: &[u16], _| {
                let f: Vec<f32> = data
                    .iter()
                    .map(|&s| (f32::from(s) - 32768.0) / 32768.0)
                    .collect();
                push_f32(&f);
            },
            err_fn,
            None,
        ),
        other => {
            let err = AudioError::Backend(format!("unsupported sample format: {other:?}"));
            let _ = init_tx.send(Err(AudioError::Backend(err.to_string())));
            return Err(err);
        }
    }
    .map_err(|e| {
        let err = AudioError::Backend(e.to_string());
        let _ = init_tx.send(Err(AudioError::Backend(err.to_string())));
        err
    })?;

    if let Err(e) = stream.play() {
        let err = AudioError::Backend(e.to_string());
        let _ = init_tx.send(Err(AudioError::Backend(err.to_string())));
        return Err(err);
    }

    let _ = init_tx.send(Ok(()));

    while !stop_flag.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(25));
    }
    drop(stream);
    Ok(())
}
