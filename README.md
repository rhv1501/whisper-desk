# WhisperDesk

**Privacy-first, offline-capable, system-wide voice typing for Linux.**

WhisperDesk lets you dictate text into any Linux desktop application using a global keyboard shortcut. Speech is captured via PipeWire, transcribed locally with `whisper.cpp`, formatted, and inserted into your focused window.

> **Current Status:** Phase 0 — Research, environment validation, and proof-of-concept planning on Fedora 44 (GNOME 50 / Wayland).

---

## Key Features (Planned for v0.1.0)

- **100% Local & Offline:** Powered by `whisper.cpp` GGML models; zero cloud dependencies.
- **Wayland-Native Architecture:** Designed from the ground up for GNOME on Wayland using D-Bus, XDG Desktop Portals (`RemoteDesktop` / `GlobalShortcuts`), and `libei`/EIS.
- **PipeWire Audio Pipeline:** Low-latency capture with `cpal` and high-quality 16 kHz mono resampling via `rubato`.
- **Floating Recording Indicator:** Minimal, unobtrusive status widget.
- **Custom Vocabulary & Voice Commands:** Improve domain accuracy and formatting.
- **Privacy Controls:** Local SQLite history with full delete/disable options.

---

## Project Structure

- `PROJECT.md` — Master requirements and acceptance criteria
- `research/` — Technical, Wayland, audio, Whisper, and competitor research
- `memory/` — Project memory, ADRs, development log, known issues, next steps
- `skills/` — Engineering workflows and coding/testing standards
- `docs/` — Architecture, roadmap, database schema, testing, and packaging docs
- `src/` — React 19 + TypeScript + Tailwind frontend (Tauri 2)
- `src-tauri/` — Rust backend services and Tauri integration
- `integrations/` — GNOME Shell extension and desktop integration assets
- `tests/` — Integration and end-to-end test suites
- `scripts/` — Build, PoC, and developer helper scripts
- `packaging/` — RPM, Flatpak, and AppImage packaging definitions

---

## License

TBD (Open-source license to be finalized before v0.1.0 release).

