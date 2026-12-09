use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum WhisperDeskError {
    #[error("Invalid state transition from {from} on action '{action}'")]
    InvalidStateTransition { from: String, action: String },

    #[error("A recording session is already active ({0})")]
    ConcurrentSession(String),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("Migration error: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Filesystem error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Platform directory unavailable")]
    DirectoriesUnavailable,

    #[error("Audio error: {0}")]
    Audio(String),

    #[error("Model error: {0}")]
    Model(String),

    #[error("Transcription error: {0}")]
    Transcription(String),
}

impl Serialize for WhisperDeskError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

