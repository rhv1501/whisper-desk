//! Transcription history persistence (`HistoryManager`).

use crate::error::WhisperDeskError;
use serde::Serialize;
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct TranscriptionRecord {
    pub id: String,
    pub created_at: i64,
    pub duration_ms: i64,
    pub language: Option<String>,
    pub model_id: String,
    pub raw_text: String,
    pub formatted_text: String,
    pub inserted: bool,
    pub insertion_method: String,
}

pub struct NewTranscriptionRecord<'a> {
    pub id: &'a str,
    pub duration_ms: i64,
    pub language: &'a str,
    pub model_id: &'a str,
    pub raw_text: &'a str,
    pub formatted_text: &'a str,
    pub inserted: bool,
    pub insertion_method: &'a str,
}

pub struct HistoryManager {
    pool: SqlitePool,
}

impl HistoryManager {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn record(&self, entry: NewTranscriptionRecord<'_>) -> Result<(), WhisperDeskError> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);

        sqlx::query(
            "INSERT INTO transcriptions (id, created_at, duration_ms, language, model_id, raw_text, formatted_text, inserted, insertion_method)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(entry.id)
        .bind(now)
        .bind(entry.duration_ms)
        .bind(entry.language)
        .bind(entry.model_id)
        .bind(entry.raw_text)
        .bind(entry.formatted_text)
        .bind(entry.inserted)
        .bind(entry.insertion_method)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn list(&self, limit: i64) -> Result<Vec<TranscriptionRecord>, WhisperDeskError> {
        let rows = sqlx::query_as::<_, TranscriptionRecord>(
            "SELECT id, created_at, duration_ms, language, model_id, raw_text, formatted_text, inserted, insertion_method
             FROM transcriptions ORDER BY created_at DESC LIMIT ?",
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    pub async fn delete_entry(&self, id: &str) -> Result<(), WhisperDeskError> {
        sqlx::query("DELETE FROM transcriptions WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn clear_all(&self) -> Result<(), WhisperDeskError> {
        sqlx::query("DELETE FROM transcriptions")
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
