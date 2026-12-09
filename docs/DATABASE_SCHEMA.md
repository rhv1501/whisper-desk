# Database Schema (`DATABASE_SCHEMA.md`)

**Engine:** SQLite (via `sqlx`), stored at `$XDG_DATA_HOME/whisperdesk/whisperdesk.db`.

---

## Planned Tables (v1 Migration)

### `transcriptions`
| Column | Type | Notes |
| :--- | :--- | :--- |
| `id` | `TEXT PRIMARY KEY` | UUID v4 matching `SessionId` |
| `created_at` | `INTEGER NOT NULL` | Unix epoch milliseconds |
| `duration_ms` | `INTEGER NOT NULL` | Audio duration |
| `language` | `TEXT` | Detected or selected ISO code |
| `model_id` | `TEXT NOT NULL` | Model used for inference |
| `raw_text` | `TEXT NOT NULL` | Direct Whisper output |
| `formatted_text` | `TEXT NOT NULL` | Post-processed output |
| `inserted` | `INTEGER NOT NULL` | `0` or `1` |
| `insertion_method` | `TEXT NOT NULL` | `eis_paste`, `clipboard`, `none` |

### `vocabulary_entries`
| Column | Type | Notes |
| :--- | :--- | :--- |
| `id` | `INTEGER PRIMARY KEY AUTOINCREMENT` | |
| `spoken_form` | `TEXT NOT NULL UNIQUE` | Case-insensitive match or hint |
| `replacement` | `TEXT NOT NULL` | Target word/phrase |
| `enabled` | `INTEGER NOT NULL DEFAULT 1` | `0` or `1` |
| `created_at` | `INTEGER NOT NULL` | |

### `settings`
| Column | Type | Notes |
| :--- | :--- | :--- |
| `key` | `TEXT PRIMARY KEY` | Setting identifier |
| `value_json` | `TEXT NOT NULL` | JSON-encoded value |
| `updated_at` | `INTEGER NOT NULL` | |

