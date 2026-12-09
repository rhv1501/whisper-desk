//! Session transcription pipeline coordinator (`TranscriptionManager`).

use crate::error::WhisperDeskError;
use crate::services::audio::RecordedAudio;
use crate::services::models::ModelManager;
use crate::services::vad::{EnergyVadService, VadService};
use crate::services::whisper::WhisperEngine;
use serde::Serialize;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptionSummary {
    pub session_id: String,
    pub wav_path: String,
    pub duration_ms: u64,
    pub inference_ms: u64,
    pub model_id: String,
    pub language: String,
    pub text: String,
}

pub struct TranscriptionManager {
    engine: Arc<Mutex<WhisperEngine>>,
    vad: EnergyVadService,
}

impl Default for TranscriptionManager {
    fn default() -> Self {
        Self::new()
    }
}

impl TranscriptionManager {
    pub fn new() -> Self {
        Self {
            engine: Arc::new(Mutex::new(WhisperEngine::new())),
            vad: EnergyVadService::default(),
        }
    }

    pub async fn unload_model(&self) {
        let mut engine = self.engine.lock().await;
        engine.unload();
    }

    pub async fn transcribe_recording(
        &self,
        recorded: &RecordedAudio,
        model_id: &str,
        language: &str,
    ) -> Result<TranscriptionSummary, WhisperDeskError> {
        let model_path = ModelManager::resolve_model_path(model_id)?.ok_or_else(|| {
            WhisperDeskError::Model(format!(
                "Model '{model_id}' is not downloaded. Open the Models tab to download it."
            ))
        })?;

        let trimmed = self.vad.trim_silence(&recorded.samples_16k);
        if trimmed.is_empty() {
            return Ok(TranscriptionSummary {
                session_id: recorded.session_id.to_string(),
                wav_path: recorded.wav_path.display().to_string(),
                duration_ms: recorded.duration_ms,
                inference_ms: 0,
                model_id: model_id.to_string(),
                language: language.to_string(),
                text: String::new(),
            });
        }

        let engine = Arc::clone(&self.engine);
        let lang = language.to_string();
        let output = tokio::task::spawn_blocking(move || {
            let mut guard = engine.blocking_lock();
            guard.transcribe(&model_path, &trimmed, Some(lang.as_str()))
        })
        .await
        .map_err(|e| WhisperDeskError::Transcription(format!("Transcription task failed: {e}")))??;

        Ok(TranscriptionSummary {
            session_id: recorded.session_id.to_string(),
            wav_path: recorded.wav_path.display().to_string(),
            duration_ms: recorded.duration_ms,
            inference_ms: output.inference_ms,
            model_id: model_id.to_string(),
            language: language.to_string(),
            text: output.text,
        })
    }
}
