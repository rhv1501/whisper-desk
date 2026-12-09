use anyhow::{Context, Result};
use hound::WavReader;
use std::time::Instant;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

fn read_vm_rss_mb() -> Option<f64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            let kb: f64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb / 1024.0);
        }
    }
    None
}

fn load_wav_16k_mono(path: &str) -> Result<Vec<f32>> {
    let mut reader = WavReader::open(path).with_context(|| format!("Failed to open {}", path))?;
    let spec = reader.spec();
    anyhow::ensure!(
        spec.sample_rate == 16_000 && spec.channels == 1,
        "Expected 16 kHz mono WAV, got {} Hz, {} ch",
        spec.sample_rate,
        spec.channels
    );

    let samples: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Int => reader
            .samples::<i16>()
            .map(|s| s.map(|v| v as f32 / i16::MAX as f32))
            .collect::<std::result::Result<Vec<_>, _>>()?,
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .collect::<std::result::Result<Vec<_>, _>>()?,
    };
    Ok(samples)
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: poc-whisper <model.bin> <audio_16k_mono.wav> [language]");
        std::process::exit(1);
    }
    let model_path = &args[1];
    let wav_path = &args[2];
    let language = args.get(3).map(|s| s.as_str()).unwrap_or("en");

    let audio = load_wav_16k_mono(wav_path)?;
    let audio_secs = audio.len() as f64 / 16_000.0;
    println!("Loaded audio: {:.2}s ({} samples)", audio_secs, audio.len());

    let t_load = Instant::now();
    let ctx = WhisperContext::new_with_params(model_path, WhisperContextParameters::default())
        .context("Failed to load Whisper GGML model")?;
    println!(
        "Model loaded in {:.2}s (RSS: {:.1} MB)",
        t_load.elapsed().as_secs_f64(),
        read_vm_rss_mb().unwrap_or(0.0)
    );

    let mut state = ctx.create_state().context("Failed to create Whisper state")?;
    let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
    params.set_language(Some(language));
    params.set_print_special(false);
    params.set_print_progress(false);
    params.set_print_realtime(false);
    params.set_print_timestamps(false);

    let t_infer = Instant::now();
    state.full(params, &audio).context("Whisper inference failed")?;
    let infer_secs = t_infer.elapsed().as_secs_f64();

    let num_segments = state.full_n_segments();
    println!("\n--- Transcription ({} segments) ---", num_segments);
    for i in 0..num_segments {
        if let Some(segment) = state.get_segment(i) {
            print!("{}", segment.to_str_lossy()?);
        }
    }
    println!("\n-----------------------------------");
    println!(
        "Inference time: {:.2}s | RTF: {:.3}x | Peak RSS: {:.1} MB",
        infer_secs,
        if audio_secs > 0.0 { infer_secs / audio_secs } else { 0.0 },
        read_vm_rss_mb().unwrap_or(0.0)
    );
    Ok(())
}

