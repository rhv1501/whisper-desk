# Rust Engineering Guidelines (`RUST_GUIDELINES.md`)

- **Error Handling:** Use `thiserror` for typed domain errors in library/service modules and `anyhow` only in binaries/PoCs. Never `.unwrap()` or `.expect()` in production paths where an error can occur (audio device disconnect, D-Bus timeout, DB error).
- **Concurrency:** Never block the Tauri main/UI thread or Tokio async executors with CPU-heavy Whisper inference (`tokio::task::spawn_blocking` or dedicated worker thread). Never allocate or lock mutexes inside CPAL audio callbacks.
- **Modularity:** Keep `WhisperEngine` and `AudioProcessor` completely free of `tauri`, `zbus`, `ashpd`, or `gtk` imports.
- **Security & Privacy:** Never log transcribed text, audio sample data, or `restore_token` values at `info`/`warn`/`error` levels.
- **Safety:** Avoid `unsafe` unless required for FFI and explicitly justified in comments.

