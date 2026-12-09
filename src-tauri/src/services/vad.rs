//! Voice Activity Detection (`VADService`) for silence trimming.

use crate::services::audio::TARGET_SAMPLE_RATE;

pub trait VadService: Send + Sync {
    fn trim_silence(&self, samples_16k: &[f32]) -> Vec<f32>;
}

pub struct EnergyVadService {
    rms_threshold: f32,
    frame_samples: usize,
    padding_samples: usize,
}

impl Default for EnergyVadService {
    fn default() -> Self {
        Self {
            rms_threshold: 0.008,
            frame_samples: TARGET_SAMPLE_RATE / 50, // 20 ms frames (320 samples)
            padding_samples: TARGET_SAMPLE_RATE / 5, // 200 ms padding
        }
    }
}

impl VadService for EnergyVadService {
    fn trim_silence(&self, samples_16k: &[f32]) -> Vec<f32> {
        if samples_16k.len() <= self.frame_samples {
            return samples_16k.to_vec();
        }

        let mut first_active: Option<usize> = None;
        let mut last_active: Option<usize> = None;

        for (idx, chunk) in samples_16k.chunks(self.frame_samples).enumerate() {
            let rms = (chunk.iter().map(|s| s * s).sum::<f32>() / chunk.len() as f32).sqrt();
            if rms >= self.rms_threshold {
                let start = idx * self.frame_samples;
                let end = (start + chunk.len()).min(samples_16k.len());
                if first_active.is_none() {
                    first_active = Some(start);
                }
                last_active = Some(end);
            }
        }

        let (Some(start), Some(end)) = (first_active, last_active) else {
            return Vec::new();
        };

        let padded_start = start.saturating_sub(self.padding_samples);
        let padded_end = (end + self.padding_samples).min(samples_16k.len());
        samples_16k[padded_start..padded_end].to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_leading_and_trailing_silence() {
        let vad = EnergyVadService::default();
        let mut audio = vec![0.0_f32; 16_000]; // 1s silence
        audio.extend(vec![0.1_f32; 8_000]); // 0.5s speech
        audio.extend(vec![0.0_f32; 16_000]); // 1s silence

        let trimmed = vad.trim_silence(&audio);
        assert!(trimmed.len() < audio.len());
        assert!(trimmed.len() >= 8_000);
    }

    #[test]
    fn returns_empty_for_pure_silence() {
        let vad = EnergyVadService::default();
        let silence = vec![0.0_f32; 16_000];
        assert!(vad.trim_silence(&silence).is_empty());
    }
}
