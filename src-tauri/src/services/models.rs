use crate::error::WhisperDeskError;
use directories::ProjectDirs;
use futures_util::StreamExt;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelInfo {
    pub id: String,
    pub name: String,
    pub filename: String,
    pub url: String,
    pub size_mb: u32,
    pub multilingual: bool,
    pub description: String,
    pub downloaded: bool,
    pub file_path: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelDownloadProgress {
    pub model_id: String,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub percent: u8,
}

struct CatalogEntry {
    id: &'static str,
    name: &'static str,
    filename: &'static str,
    size_mb: u32,
    multilingual: bool,
    description: &'static str,
}

const CATALOG: &[CatalogEntry] = &[
    CatalogEntry {
        id: "ggml-tiny.en-q5_1",
        name: "Tiny (English, q5_1)",
        filename: "ggml-tiny.en-q5_1.bin",
        size_mb: 32,
        multilingual: false,
        description: "Ultra-fast for low-resource machines and quick testing.",
    },
    CatalogEntry {
        id: "ggml-base.en-q5_1",
        name: "Base (English, q5_1)",
        filename: "ggml-base.en-q5_1.bin",
        size_mb: 57,
        multilingual: false,
        description: "Fast English dictation with low memory footprint.",
    },
    CatalogEntry {
        id: "ggml-base-q5_1",
        name: "Base (Multilingual, q5_1)",
        filename: "ggml-base-q5_1.bin",
        size_mb: 60,
        multilingual: true,
        description: "Fast multilingual dictation across 99 languages.",
    },
    CatalogEntry {
        id: "ggml-small.en-q5_1",
        name: "Small (English, q5_1)",
        filename: "ggml-small.en-q5_1.bin",
        size_mb: 190,
        multilingual: false,
        description: "Recommended CPU balance of accuracy and speed for English.",
    },
    CatalogEntry {
        id: "ggml-small-q5_1",
        name: "Small (Multilingual, q5_1)",
        filename: "ggml-small-q5_1.bin",
        size_mb: 190,
        multilingual: true,
        description: "Balanced accuracy and speed for multilingual dictation.",
    },
    CatalogEntry {
        id: "ggml-large-v3-turbo-q5_0",
        name: "Large v3 Turbo (Multilingual, q5_0)",
        filename: "ggml-large-v3-turbo-q5_0.bin",
        size_mb: 574,
        multilingual: true,
        description: "Highest accuracy distilled model for powerful CPUs.",
    },
];

pub struct ModelManager;

impl ModelManager {
    pub fn models_dir() -> Result<PathBuf, WhisperDeskError> {
        let dirs = ProjectDirs::from("org", "whisperdesk", "WhisperDesk")
            .ok_or(WhisperDeskError::DirectoriesUnavailable)?;
        let dir = dirs.data_dir().join("models");
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    fn legacy_cache_dir() -> Option<PathBuf> {
        ProjectDirs::from("org", "whisperdesk", "WhisperDesk")
            .map(|d| d.cache_dir().join("models"))
    }

    pub fn resolve_model_path(model_id: &str) -> Result<Option<PathBuf>, WhisperDeskError> {
        let entry = CATALOG
            .iter()
            .find(|e| e.id == model_id)
            .ok_or_else(|| WhisperDeskError::Model(format!("Unknown model id: {model_id}")))?;

        let primary = Self::models_dir()?.join(entry.filename);
        if primary.is_file() {
            return Ok(Some(primary));
        }

        if let Some(cache_dir) = Self::legacy_cache_dir() {
            let cached = cache_dir.join(entry.filename);
            if cached.is_file() {
                return Ok(Some(cached));
            }
        }

        Ok(None)
    }

    pub fn list_models() -> Result<Vec<ModelInfo>, WhisperDeskError> {
        let mut out = Vec::with_capacity(CATALOG.len());
        for entry in CATALOG {
            let resolved = Self::resolve_model_path(entry.id)?;
            out.push(ModelInfo {
                id: entry.id.to_string(),
                name: entry.name.to_string(),
                filename: entry.filename.to_string(),
                url: format!(
                    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{}",
                    entry.filename
                ),
                size_mb: entry.size_mb,
                multilingual: entry.multilingual,
                description: entry.description.to_string(),
                downloaded: resolved.is_some(),
                file_path: resolved.map(|p| p.display().to_string()),
            });
        }
        Ok(out)
    }

    pub async fn download_model<F>(
        model_id: &str,
        on_progress: F,
    ) -> Result<(PathBuf, String), WhisperDeskError>
    where
        F: Fn(ModelDownloadProgress) + Send + Sync,
    {
        let entry = CATALOG
            .iter()
            .find(|e| e.id == model_id)
            .ok_or_else(|| WhisperDeskError::Model(format!("Unknown model id: {model_id}")))?;

        let url = format!(
            "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/{}",
            entry.filename
        );
        let target_path = Self::models_dir()?.join(entry.filename);
        let part_path = Self::models_dir()?.join(format!("{}.part", entry.filename));

        let client = reqwest::Client::builder()
            .user_agent("WhisperDesk/0.1.0")
            .build()
            .map_err(|e| WhisperDeskError::Model(format!("HTTP client error: {e}")))?;

        let resp = client
            .get(&url)
            .send()
            .await
            .map_err(|e| WhisperDeskError::Model(format!("Download request failed: {e}")))?;

        if !resp.status().is_success() {
            return Err(WhisperDeskError::Model(format!(
                "Download failed with HTTP {}",
                resp.status()
            )));
        }

        let total_bytes = resp.content_length().unwrap_or(0);
        let mut file = std::fs::File::create(&part_path)?;
        let mut hasher = Sha256::new();
        let mut downloaded_bytes: u64 = 0;
        let mut last_percent: u8 = 255;

        let mut stream = resp.bytes_stream();
        while let Some(chunk_res) = stream.next().await {
            let chunk = chunk_res
                .map_err(|e| WhisperDeskError::Model(format!("Stream read error: {e}")))?;
            file.write_all(&chunk)?;
            hasher.update(&chunk);
            downloaded_bytes += chunk.len() as u64;

            let percent = (downloaded_bytes * 100)
                .checked_div(total_bytes)
                .map_or(0, |p| p.min(100) as u8);
            if percent != last_percent {
                last_percent = percent;
                on_progress(ModelDownloadProgress {
                    model_id: model_id.to_string(),
                    downloaded_bytes,
                    total_bytes,
                    percent,
                });
            }
        }
        file.flush()?;
        drop(file);

        // Verify GGML magic header ("ggml" little-endian: 0x67676d6c -> "lmgg" in bytes)
        let header = std::fs::read(&part_path)
            .map(|b| b.into_iter().take(4).collect::<Vec<u8>>())
            .unwrap_or_default();
        if header != b"lmgg" && header != b"ggml" {
            let _ = std::fs::remove_file(&part_path);
            return Err(WhisperDeskError::Model(
                "Downloaded file is not a valid GGML model binary".into(),
            ));
        }

        std::fs::rename(&part_path, &target_path)?;
        let sha256 = hex::encode(hasher.finalize());
        tracing::info!(
            "Downloaded model {} ({} bytes, sha256={})",
            model_id,
            downloaded_bytes,
            sha256
        );
        Ok((target_path, sha256))
    }

    pub fn delete_model(model_id: &str) -> Result<(), WhisperDeskError> {
        if let Some(path) = Self::resolve_model_path(model_id)? {
            std::fs::remove_file(path)?;
        }
        Ok(())
    }
}
