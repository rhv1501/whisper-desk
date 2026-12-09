use crate::error::WhisperDeskError;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, Sample, SampleFormat, StreamConfig};
use crossbeam_channel::{bounded, Receiver, Sender};
use directories::ProjectDirs;
use hound::{SampleFormat as HoundFormat, WavSpec, WavWriter};
use rubato::{
    Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction,
};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;
use uuid::Uuid;

pub const TARGET_SAMPLE_RATE: usize = 16_000;
const RESAMPLER_CHUNK_SIZE: usize = 1024;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDeviceInfo {
    pub id: String,
    pub name: String,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordedAudioSummary {
    pub session_id: String,
    pub wav_path: String,
    pub sample_count: usize,
    pub duration_ms: u64,
    pub rms: f32,
}

pub struct RecordedAudio {
    pub session_id: Uuid,
    pub samples_16k: Vec<f32>,
    pub wav_path: PathBuf,
    pub duration_ms: u64,
    pub rms: f32,
}

impl RecordedAudio {
    pub fn summary(&self) -> RecordedAudioSummary {
        RecordedAudioSummary {
            session_id: self.session_id.to_string(),
            wav_path: self.wav_path.display().to_string(),
            sample_count: self.samples_16k.len(),
            duration_ms: self.duration_ms,
            rms: self.rms,
        }
    }
}

pub struct AudioProcessor;

impl AudioProcessor {
    pub fn downmix_to_mono<T: Sample>(data: &[T], channels: usize) -> Vec<f32>
    where
        f32: FromSample<T>,
    {
        let ch = channels.max(1);
        if ch == 1 {
            return data.iter().map(|&s| f32::from_sample(s)).collect();
        }
        let mut mono = Vec::with_capacity(data.len() / ch);
        for frame in data.chunks_exact(ch) {
            let sum: f32 = frame.iter().map(|&s| f32::from_sample(s)).sum();
            mono.push(sum / ch as f32);
        }
        mono
    }

    pub fn compute_rms(samples: &[f32]) -> f32 {
        if samples.is_empty() {
            return 0.0;
        }
        let sum_sq: f32 = samples.iter().map(|s| s * s).sum();
        (sum_sq / samples.len() as f32).sqrt()
    }

    pub fn resample_to_16k(samples: &[f32], input_rate: usize) -> Result<Vec<f32>, WhisperDeskError> {
        if input_rate == TARGET_SAMPLE_RATE || samples.is_empty() {
            return Ok(samples.to_vec());
        }
        let mut resampler = StreamingResampler::new(input_rate)?;
        let mut out = resampler.push(samples)?;
        out.extend_from_slice(&resampler.flush()?);
        Ok(out)
    }

    pub fn write_wav_16k_mono(path: &Path, samples_16k: &[f32]) -> Result<(), WhisperDeskError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let spec = WavSpec {
            channels: 1,
            sample_rate: TARGET_SAMPLE_RATE as u32,
            bits_per_sample: 16,
            sample_format: HoundFormat::Int,
        };
        let mut writer = WavWriter::create(path, spec)
            .map_err(|e| WhisperDeskError::Audio(format!("WAV create failed: {e}")))?;
        for &sample in samples_16k {
            let clamped = sample.clamp(-1.0, 1.0);
            writer
                .write_sample((clamped * i16::MAX as f32) as i16)
                .map_err(|e| WhisperDeskError::Audio(format!("WAV write failed: {e}")))?;
        }
        writer
            .finalize()
            .map_err(|e| WhisperDeskError::Audio(format!("WAV finalize failed: {e}")))?;
        Ok(())
    }
}

pub struct StreamingResampler {
    inner: Option<SincFixedIn<f32>>,
    pending: Vec<f32>,
}

impl StreamingResampler {
    pub fn new(input_rate: usize) -> Result<Self, WhisperDeskError> {
        if input_rate == TARGET_SAMPLE_RATE {
            return Ok(Self {
                inner: None,
                pending: Vec::new(),
            });
        }
        let params = SincInterpolationParameters {
            sinc_len: 128,
            f_cutoff: 0.95,
            interpolation: SincInterpolationType::Linear,
            oversampling_factor: 128,
            window: WindowFunction::BlackmanHarris2,
        };
        let resampler = SincFixedIn::<f32>::new(
            TARGET_SAMPLE_RATE as f64 / input_rate as f64,
            1.1,
            params,
            RESAMPLER_CHUNK_SIZE,
            1,
        )
        .map_err(|e| WhisperDeskError::Audio(format!("Resampler init failed: {e}")))?;

        Ok(Self {
            inner: Some(resampler),
            pending: Vec::with_capacity(RESAMPLER_CHUNK_SIZE * 2),
        })
    }

    pub fn push(&mut self, mono_samples: &[f32]) -> Result<Vec<f32>, WhisperDeskError> {
        let Some(ref mut resampler) = self.inner else {
            return Ok(mono_samples.to_vec());
        };
        self.pending.extend_from_slice(mono_samples);
        let mut out = Vec::new();
        while self.pending.len() >= RESAMPLER_CHUNK_SIZE {
            let block: Vec<f32> = self.pending.drain(..RESAMPLER_CHUNK_SIZE).collect();
            let resampled = resampler
                .process(&[block], None)
                .map_err(|e| WhisperDeskError::Audio(format!("Resample failed: {e}")))?;
            out.extend_from_slice(&resampled[0]);
        }
        Ok(out)
    }

    pub fn flush(&mut self) -> Result<Vec<f32>, WhisperDeskError> {
        let Some(ref mut resampler) = self.inner else {
            return Ok(Vec::new());
        };
        if self.pending.is_empty() {
            return Ok(Vec::new());
        }
        let remainder = self.pending.len();
        self.pending.resize(RESAMPLER_CHUNK_SIZE, 0.0);
        let block: Vec<f32> = std::mem::take(&mut self.pending);
        let resampled = resampler
            .process(&[block], None)
            .map_err(|e| WhisperDeskError::Audio(format!("Resample flush failed: {e}")))?;
        let ratio = resampled[0].len() as f64 / RESAMPLER_CHUNK_SIZE as f64;
        let valid_len = ((remainder as f64) * ratio).round() as usize;
        Ok(resampled[0][..valid_len.min(resampled[0].len())].to_vec())
    }
}

pub struct ActiveCapture {
    session_id: Uuid,
    stop_tx: Sender<()>,
    stream_thread: JoinHandle<Result<(), WhisperDeskError>>,
    worker_thread: JoinHandle<Result<Vec<f32>, WhisperDeskError>>,
    running: Arc<AtomicBool>,
}

impl ActiveCapture {
    pub fn stop(self) -> Result<RecordedAudio, WhisperDeskError> {
        let _ = self.stop_tx.send(());
        let _ = self.stream_thread.join();
        self.running.store(false, Ordering::Relaxed);

        let samples_16k = self
            .worker_thread
            .join()
            .map_err(|_| WhisperDeskError::Audio("Audio worker thread panicked".into()))??;

        let dirs = ProjectDirs::from("org", "whisperdesk", "WhisperDesk")
            .ok_or(WhisperDeskError::DirectoriesUnavailable)?;
        let wav_path = dirs
            .cache_dir()
            .join("recordings")
            .join(format!("{}.wav", self.session_id));

        AudioProcessor::write_wav_16k_mono(&wav_path, &samples_16k)?;

        let duration_ms = ((samples_16k.len() as f64 / TARGET_SAMPLE_RATE as f64) * 1000.0) as u64;
        let rms = AudioProcessor::compute_rms(&samples_16k);

        Ok(RecordedAudio {
            session_id: self.session_id,
            samples_16k,
            wav_path,
            duration_ms,
            rms,
        })
    }
}

pub struct AudioManager;

impl AudioManager {
    pub fn list_input_devices() -> Result<Vec<AudioDeviceInfo>, WhisperDeskError> {
        let host = cpal::default_host();
        let default_name = host
            .default_input_device()
            .and_then(|d| d.name().ok());

        let devices = host
            .input_devices()
            .map_err(|e| WhisperDeskError::Audio(format!("Failed to enumerate devices: {e}")))?;

        let mut list = Vec::new();
        for dev in devices {
            let name = dev.name().unwrap_or_else(|_| "Unknown Input".into());
            let is_default = default_name.as_deref() == Some(name.as_str());
            list.push(AudioDeviceInfo {
                id: name.clone(),
                name,
                is_default,
            });
        }
        Ok(list)
    }

    pub fn start_capture(
        session_id: Uuid,
        preferred_device: Option<String>,
        on_level: Arc<dyn Fn(f32) + Send + Sync>,
        on_error: Arc<dyn Fn(String) + Send + Sync>,
    ) -> Result<ActiveCapture, WhisperDeskError> {
        let (tx, rx): (Sender<Vec<f32>>, Receiver<Vec<f32>>) = bounded(256);
        let (stop_tx, stop_rx) = bounded::<()>(1);
        let (ready_tx, ready_rx) = bounded::<Result<usize, WhisperDeskError>>(1);
        let running = Arc::new(AtomicBool::new(true));
        let running_worker = Arc::clone(&running);

        let stream_thread = std::thread::spawn(move || -> Result<(), WhisperDeskError> {
            let host = cpal::default_host();
            let device = match preferred_device.as_deref() {
                Some(target) => host
                    .input_devices()
                    .map_err(|e| WhisperDeskError::Audio(e.to_string()))?
                    .find(|d| d.name().ok().as_deref() == Some(target))
                    .or_else(|| host.default_input_device()),
                None => host.default_input_device(),
            }
            .ok_or_else(|| WhisperDeskError::Audio("No input microphone available".into()))?;

            let supported = device
                .default_input_config()
                .map_err(|e| WhisperDeskError::Audio(format!("Input config error: {e}")))?;
            let input_rate = supported.sample_rate().0 as usize;
            let channels = supported.channels() as usize;
            let sample_format = supported.sample_format();
            let config: StreamConfig = supported.into();

            let err_cb = Arc::clone(&on_error);
            let err_fn = move |err: cpal::StreamError| {
                err_cb(format!("Audio stream error: {err}"));
            };

            let stream_res = match sample_format {
                SampleFormat::F32 => {
                    let tx_c = tx.clone();
                    device.build_input_stream(
                        &config,
                        move |data: &[f32], _| {
                            let _ = tx_c.try_send(AudioProcessor::downmix_to_mono(data, channels));
                        },
                        err_fn,
                        None,
                    )
                }
                SampleFormat::I16 => {
                    let tx_c = tx.clone();
                    device.build_input_stream(
                        &config,
                        move |data: &[i16], _| {
                            let _ = tx_c.try_send(AudioProcessor::downmix_to_mono(data, channels));
                        },
                        err_fn,
                        None,
                    )
                }
                SampleFormat::U16 => {
                    let tx_c = tx.clone();
                    device.build_input_stream(
                        &config,
                        move |data: &[u16], _| {
                            let _ = tx_c.try_send(AudioProcessor::downmix_to_mono(data, channels));
                        },
                        err_fn,
                        None,
                    )
                }
                other => {
                    let _ = ready_tx.send(Err(WhisperDeskError::Audio(format!(
                        "Unsupported sample format: {other:?}"
                    ))));
                    return Ok(());
                }
            };

            let stream = match stream_res {
                Ok(s) => s,
                Err(e) => {
                    let _ = ready_tx.send(Err(WhisperDeskError::Audio(format!(
                        "Failed to build input stream: {e}"
                    ))));
                    return Ok(());
                }
            };

            if let Err(e) = stream.play() {
                let _ = ready_tx.send(Err(WhisperDeskError::Audio(format!(
                    "Failed to start audio stream: {e}"
                ))));
                return Ok(());
            }

            let _ = ready_tx.send(Ok(input_rate));
            let _ = stop_rx.recv();
            drop(stream);
            Ok(())
        });

        let input_rate = ready_rx
            .recv()
            .map_err(|_| WhisperDeskError::Audio("Audio thread terminated during startup".into()))??;

        let worker_thread = std::thread::spawn(move || -> Result<Vec<f32>, WhisperDeskError> {
            let mut resampler = StreamingResampler::new(input_rate)?;
            let mut samples_16k = Vec::with_capacity(TARGET_SAMPLE_RATE * 10);

            while running_worker.load(Ordering::Relaxed) || !rx.is_empty() {
                if let Ok(mono) = rx.recv_timeout(Duration::from_millis(30)) {
                    let rms = AudioProcessor::compute_rms(&mono);
                    on_level(rms);
                    let resampled = resampler.push(&mono)?;
                    samples_16k.extend_from_slice(&resampled);
                }
            }
            samples_16k.extend_from_slice(&resampler.flush()?);
            Ok(samples_16k)
        });

        Ok(ActiveCapture {
            session_id,
            stop_tx,
            stream_thread,
            worker_thread,
            running,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downmixes_stereo_to_mono() {
        let stereo = vec![0.5_f32, -0.5, 0.8, 0.2];
        let mono = AudioProcessor::downmix_to_mono(&stereo, 2);
        assert_eq!(mono.len(), 2);
        assert!((mono[0] - 0.0).abs() < 1e-6);
        assert!((mono[1] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn resamples_48k_sine_to_16k() {
        let duration_secs = 0.5;
        let in_rate = 48_000;
        let n_in = (in_rate as f64 * duration_secs) as usize;
        let input: Vec<f32> = (0..n_in)
            .map(|i| (2.0 * std::f32::consts::PI * 440.0 * (i as f32 / in_rate as f32)).sin())
            .collect();

        let output = AudioProcessor::resample_to_16k(&input, in_rate).unwrap();
        let expected_len = (TARGET_SAMPLE_RATE as f64 * duration_secs) as usize;
        assert!((output.len() as isize - expected_len as isize).abs() < 200);
        assert!(AudioProcessor::compute_rms(&output) > 0.5);
    }
}
