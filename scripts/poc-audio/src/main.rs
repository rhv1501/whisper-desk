use anyhow::{Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Sample, SampleFormat, StreamConfig};
use crossbeam_channel::bounded;
use hound::{SampleFormat as HoundFormat, WavSpec, WavWriter};
use rubato::{
    Resampler, SincFixedIn, SincInterpolationParameters, SincInterpolationType, WindowFunction,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

const TARGET_SAMPLE_RATE: usize = 16_000;
const RECORD_SECONDS: u64 = 5;

fn push_interleaved_f32<T: Sample>(data: &[T], channels: usize, tx: &crossbeam_channel::Sender<Vec<f32>>)
where
    f32: cpal::FromSample<T>,
{
    let mut mono = Vec::with_capacity(data.len() / channels.max(1));
    for frame in data.chunks_exact(channels.max(1)) {
        let sum: f32 = frame.iter().map(|&s| f32::from_sample(s)).sum();
        mono.push(sum / channels.max(1) as f32);
    }
    let _ = tx.try_send(mono);
}

fn main() -> Result<()> {
    let out_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "poc_output.wav".to_string());

    let host = cpal::default_host();
    println!("CPAL Host: {}", host.id().name());

    if let Ok(devices) = host.input_devices() {
        println!("Available input devices:");
        for (idx, dev) in devices.enumerate() {
            let name = dev.name().unwrap_or_else(|_| "<unknown>".to_string());
            println!("  [{}] {}", idx, name);
        }
    }

    let device = host
        .default_input_device()
        .context("No default input device found")?;
    let device_name = device.name().unwrap_or_else(|_| "<unknown>".to_string());
    let supported_config = device
        .default_input_config()
        .context("Failed to query default input config")?;

    let input_rate = supported_config.sample_rate().0 as usize;
    let channels = supported_config.channels() as usize;
    let sample_format = supported_config.sample_format();

    println!(
        "Using device: {} ({} Hz, {} ch, {:?})",
        device_name, input_rate, channels, sample_format
    );

    let config: StreamConfig = supported_config.into();
    let (tx, rx) = bounded::<Vec<f32>>(256);
    let running = Arc::new(AtomicBool::new(true));
    let running_worker = Arc::clone(&running);

    let err_fn = |err| eprintln!("CPAL stream error: {}", err);

    let stream = match sample_format {
        SampleFormat::F32 => {
            let tx_c = tx.clone();
            device.build_input_stream(
                &config,
                move |data: &[f32], _| push_interleaved_f32(data, channels, &tx_c),
                err_fn,
                None,
            )?
        }
        SampleFormat::I16 => {
            let tx_c = tx.clone();
            device.build_input_stream(
                &config,
                move |data: &[i16], _| push_interleaved_f32(data, channels, &tx_c),
                err_fn,
                None,
            )?
        }
        SampleFormat::U16 => {
            let tx_c = tx.clone();
            device.build_input_stream(
                &config,
                move |data: &[u16], _| push_interleaved_f32(data, channels, &tx_c),
                err_fn,
                None,
            )?
        }
        other => anyhow::bail!("Unsupported sample format: {:?}", other),
    };

    let worker = std::thread::spawn(move || -> Result<Vec<f32>> {
        let mut collected_16k: Vec<f32> = Vec::with_capacity(TARGET_SAMPLE_RATE * (RECORD_SECONDS as usize + 1));

        if input_rate == TARGET_SAMPLE_RATE {
            while running_worker.load(Ordering::Relaxed) || !rx.is_empty() {
                if let Ok(chunk) = rx.recv_timeout(Duration::from_millis(50)) {
                    collected_16k.extend_from_slice(&chunk);
                }
            }
            return Ok(collected_16k);
        }

        let chunk_size = 1024;
        let params = SincInterpolationParameters {
            sinc_len: 128,
            f_cutoff: 0.95,
            interpolation: SincInterpolationType::Linear,
            oversampling_factor: 128,
            window: WindowFunction::BlackmanHarris2,
        };
        let mut resampler = SincFixedIn::<f32>::new(
            TARGET_SAMPLE_RATE as f64 / input_rate as f64,
            1.1,
            params,
            chunk_size,
            1,
        )?;

        let mut pending = Vec::<f32>::with_capacity(chunk_size * 2);
        while running_worker.load(Ordering::Relaxed) || !rx.is_empty() {
            if let Ok(chunk) = rx.recv_timeout(Duration::from_millis(50)) {
                pending.extend_from_slice(&chunk);
                while pending.len() >= chunk_size {
                    let block: Vec<f32> = pending.drain(..chunk_size).collect();
                    let out = resampler.process(&[block], None)?;
                    collected_16k.extend_from_slice(&out[0]);
                }
            }
        }
        Ok(collected_16k)
    });

    println!("Recording for {} seconds... Speak into your microphone.", RECORD_SECONDS);
    stream.play()?;
    std::thread::sleep(Duration::from_secs(RECORD_SECONDS));
    drop(stream);
    running.store(false, Ordering::Relaxed);

    let samples = worker.join().expect("Worker thread panicked")?;
    let duration_sec = samples.len() as f64 / TARGET_SAMPLE_RATE as f64;
    let rms = if samples.is_empty() {
        0.0
    } else {
        (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
    };

    let spec = WavSpec {
        channels: 1,
        sample_rate: TARGET_SAMPLE_RATE as u32,
        bits_per_sample: 16,
        sample_format: HoundFormat::Int,
    };
    let mut writer = WavWriter::create(&out_path, spec)?;
    for &sample in &samples {
        let clamped = sample.clamp(-1.0, 1.0);
        writer.write_sample((clamped * i16::MAX as f32) as i16)?;
    }
    writer.finalize()?;

    println!(
        "Saved {} ({} samples, {:.2}s, RMS={:.4})",
        out_path,
        samples.len(),
        duration_sec,
        rms
    );
    Ok(())
}

