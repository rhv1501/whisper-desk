use crate::error::WhisperDeskError;
use directories::ProjectDirs;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::SqlitePool;
use std::str::FromStr;

pub async fn init_db() -> Result<SqlitePool, WhisperDeskError> {
    let dirs = ProjectDirs::from("org", "whisperdesk", "WhisperDesk")
        .ok_or(WhisperDeskError::DirectoriesUnavailable)?;

    let data_dir = dirs.data_dir();
    std::fs::create_dir_all(data_dir)?;

    let db_path = data_dir.join("whisperdesk.db");
    let db_url = format!("sqlite://{}?mode=rwc", db_path.display());

    let options = SqliteConnectOptions::from_str(&db_url)?
        .create_if_missing(true)
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    tracing::info!("SQLite database initialized at {}", db_path.display());
    Ok(pool)
}

