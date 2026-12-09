CREATE TABLE IF NOT EXISTS transcriptions (
    id TEXT PRIMARY KEY,
    created_at INTEGER NOT NULL,
    duration_ms INTEGER NOT NULL,
    language TEXT,
    model_id TEXT NOT NULL,
    raw_text TEXT NOT NULL,
    formatted_text TEXT NOT NULL,
    inserted INTEGER NOT NULL DEFAULT 0,
    insertion_method TEXT NOT NULL DEFAULT 'none'
);

CREATE TABLE IF NOT EXISTS vocabulary_entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    spoken_form TEXT NOT NULL UNIQUE,
    replacement TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);

