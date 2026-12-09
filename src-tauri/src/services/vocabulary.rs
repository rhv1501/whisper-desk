//! Custom vocabulary replacement rules (`VocabularyManager`).

use crate::error::WhisperDeskError;
use serde::Serialize;
use sqlx::SqlitePool;

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct VocabularyEntry {
    pub id: i64,
    pub spoken_form: String,
    pub replacement: String,
    pub enabled: bool,
    pub created_at: i64,
}

pub struct VocabularyManager {
    pool: SqlitePool,
}

impl VocabularyManager {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self) -> Result<Vec<VocabularyEntry>, WhisperDeskError> {
        let entries = sqlx::query_as::<_, VocabularyEntry>(
            "SELECT id, spoken_form, replacement, enabled, created_at FROM vocabulary_entries ORDER BY id DESC",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(entries)
    }

    pub async fn add(
        &self,
        spoken_form: &str,
        replacement: &str,
    ) -> Result<VocabularyEntry, WhisperDeskError> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);

        let entry = sqlx::query_as::<_, VocabularyEntry>(
            "INSERT INTO vocabulary_entries (spoken_form, replacement, enabled, created_at)
             VALUES (?, ?, 1, ?)
             ON CONFLICT(spoken_form) DO UPDATE SET replacement = excluded.replacement, enabled = 1
             RETURNING id, spoken_form, replacement, enabled, created_at",
        )
        .bind(spoken_form.trim())
        .bind(replacement.trim())
        .bind(now)
        .fetch_one(&self.pool)
        .await?;

        Ok(entry)
    }

    pub async fn set_enabled(&self, id: i64, enabled: bool) -> Result<(), WhisperDeskError> {
        sqlx::query("UPDATE vocabulary_entries SET enabled = ? WHERE id = ?")
            .bind(enabled)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn delete(&self, id: i64) -> Result<(), WhisperDeskError> {
        sqlx::query("DELETE FROM vocabulary_entries WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub fn apply_rules(text: &str, entries: &[VocabularyEntry]) -> String {
        let mut result = text.to_string();
        for entry in entries.iter().filter(|e| e.enabled && !e.spoken_form.is_empty()) {
            result = replace_word_case_insensitive(&result, &entry.spoken_form, &entry.replacement);
        }
        result
    }
}

fn replace_word_case_insensitive(text: &str, needle: &str, replacement: &str) -> String {
    let lower_text = text.to_lowercase();
    let lower_needle = needle.to_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;

    while let Some(pos) = lower_text[i..].find(&lower_needle) {
        let abs_start = i + pos;
        let abs_end = abs_start + lower_needle.len();

        let left_ok = abs_start == 0
            || !text[..abs_start]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric());
        let right_ok = abs_end == text.len()
            || !text[abs_end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric());

        if left_ok && right_ok {
            out.push_str(&text[i..abs_start]);
            out.push_str(replacement);
            i = abs_end;
        } else {
            out.push_str(&text[i..abs_end]);
            i = abs_end;
        }
    }
    out.push_str(&text[i..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_case_insensitive_whole_word_replacement() {
        let rules = vec![VocabularyEntry {
            id: 1,
            spoken_form: "whisper desk".into(),
            replacement: "WhisperDesk".into(),
            enabled: true,
            created_at: 0,
        }];
        assert_eq!(
            VocabularyManager::apply_rules("Using whisper desk on Fedora", &rules),
            "Using WhisperDesk on Fedora"
        );
    }
}
