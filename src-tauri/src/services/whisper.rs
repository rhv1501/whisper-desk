//! Local `whisper.cpp` inference engine (`WhisperEngine`), decoupled from desktop integration.

use crate::error::WhisperDeskError;
use std::path::{Path, PathBuf};
use std::time::Instant;
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

#[derive(Debug, Clone)]
pub struct WhisperOutput {
    pub text: String,
    pub inference_ms: u64,
}

struct LoadedModel {
    path: PathBuf,
    context: WhisperContext,
}

pub struct WhisperEngine {
    loaded: Option<LoadedModel>,
}

impl Default for WhisperEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl WhisperEngine {
    pub fn new() -> Self {
        Self { loaded: None }
    }

    pub fn unload(&mut self) {
        self.loaded = None;
    }

    pub fn transcribe(
        &mut self,
        model_path: &Path,
        samples_16k: &[f32],
        language: Option<&str>,
    ) -> Result<WhisperOutput, WhisperDeskError> {
        if samples_16k.is_empty() {
            return Ok(WhisperOutput {
                text: String::new(),
                inference_ms: 0,
            });
        }

        let needs_reload = self
            .loaded
            .as_ref()
            .map(|m| m.path != model_path)
            .unwrap_or(true);

        if needs_reload {
            let path_str = model_path
                .to_str()
                .ok_or_else(|| WhisperDeskError::Model("Invalid UTF-8 model path".into()))?;
            let ctx = WhisperContext::new_with_params(path_str, WhisperContextParameters::default())
                .map_err(|e| WhisperDeskError::Model(format!("Failed to load model: {e}")))?;
            self.loaded = Some(LoadedModel {
                path: model_path.to_path_buf(),
                context: ctx,
            });
        }

        let ctx = &self
            .loaded
            .as_ref()
            .ok_or_else(|| WhisperDeskError::Transcription("Model not loaded".into()))?
            .context;

        let mut state = ctx
            .create_state()
            .map_err(|e| WhisperDeskError::Transcription(format!("State init failed: {e}")))?;

        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        match language {
            Some("auto") | None => params.set_language(None),
            Some(lang) => params.set_language(Some(lang)),
        }
        params.set_print_special(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_suppress_blank(true);
        params.set_no_speech_thold(0.6);

        let started = Instant::now();
        state
            .full(params, samples_16k)
            .map_err(|e| WhisperDeskError::Transcription(format!("Inference failed: {e}")))?;
        let inference_ms = started.elapsed().as_millis() as u64;

        let n_segments = state.full_n_segments();
        let mut text = String::new();
        for i in 0..n_segments {
            if let Some(seg) = state.get_segment(i) {
                let piece = seg
                    .to_str_lossy()
                    .map_err(|e| WhisperDeskError::Transcription(format!("Segment decode: {e}")))?;
                text.push_str(&piece);
            }
        }

        Ok(WhisperOutput {
            text: text.trim().to_string(),
            inference_ms,
        })
    }
}
