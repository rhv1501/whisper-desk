use crate::error::WhisperDeskError;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

const SETTINGS_KEY: &str = "user_settings";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UserSettings {
    pub theme: String,
    pub language: String,
    pub selected_model_id: String,
    pub selected_microphone: Option<String>,
    pub save_history: bool,
    pub auto_paste: bool,
    pub paste_with_shift: bool,
    pub enable_voice_commands: bool,
    pub remove_fillers: bool,
    pub smart_self_correction: bool,
    pub shortcut_mode: String,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            language: "en".into(),
            selected_model_id: "ggml-base.en-q5_1".into(),
            selected_microphone: None,
            save_history: true,
            auto_paste: true,
            paste_with_shift: false,
            enable_voice_commands: true,
            remove_fillers: true,
            smart_self_correction: true,
            shortcut_mode: "toggle".into(),
        }
    }
}

pub struct SettingsManager {
    pool: SqlitePool,
}

impl SettingsManager {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn load(&self) -> Result<UserSettings, WhisperDeskError> {
        let row: Option<(String,)> =
            sqlx::query_as("SELECT value_json FROM settings WHERE key = ?")
                .bind(SETTINGS_KEY)
                .fetch_optional(&self.pool)
                .await?;

        match row {
            Some((json,)) => Ok(serde_json::from_str(&json)?),
            None => {
                let defaults = UserSettings::default();
                self.save(&defaults).await?;
                Ok(defaults)
            }
        }
    }

    pub async fn save(&self, settings: &UserSettings) -> Result<(), WhisperDeskError> {
        let json = serde_json::to_string(settings)?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);

        sqlx::query(
            "INSERT INTO settings (key, value_json, updated_at) VALUES (?, ?, ?)
             ON CONFLICT(key) DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
        )
        .bind(SETTINGS_KEY)
        .bind(json)
        .bind(now)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

