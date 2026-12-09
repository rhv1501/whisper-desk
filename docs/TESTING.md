# Testing & Privacy Audit (`TESTING.md`)

---

## 1. Automated Tests & Linting (Verified 2026-12-09)
- **`cargo test`:** 11 passed, 0 failed (`StateMachine`, `AudioProcessor` downmix & 48 kHz -> 16 kHz resampling, `EnergyVadService`, `TextProcessor`, `CommandEngine`, `VocabularyManager`).
- **`cargo clippy --all-targets -- -D warnings`:** 0 warnings, 0 errors.
- **`pnpm build` (`tsc && vite build`):** Passed cleanly.

## 2. Privacy Audit (Verified 2026-12-09)
- Audited all `tracing::` statements in `src-tauri/src/`: zero dictated text, audio samples, or `restore_token` values are logged.
- `remote_desktop_token` is written with `0600` Unix permissions in `$XDG_STATE_HOME/whisperdesk/`.
- Zero cloud APIs or telemetry; all transcription runs locally via `whisper.cpp`.

## 3. Fedora 44 GNOME 50 Wayland Verification Matrix
- [x] Microphone enumeration & 16 kHz mono WAV capture (`sof-hda-dsp` / PipeWire)
- [x] Offline transcription with `whisper-rs 0.16` (`ggml-base.en-q5_1.bin`)
- [x] Global shortcut `<Super><Alt>d` via GNOME Shell 50 extension (`whisperdesk@whisperdesk.org`)
- [x] Floating recording indicator widget (`always_on_top`, `focus: false`)
- [x] Wayland clipboard + `RemoteDesktop` `Ctrl+V` auto-paste into external apps
- [x] RPM bundle built (`WhisperDesk-0.1.0-1.x86_64.rpm`, 10.18 MiB)
