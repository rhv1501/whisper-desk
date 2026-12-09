# WhisperDesk Roadmap & Initial Task List (`ROADMAP.md`)

---

## Development Phases

- **Phase 0:** Research, environment validation & PoCs A–D *(In Progress)*
- **Phase 1:** Tauri 2 + React 19 + Rust module & SQLite foundation
- **Phase 2:** Audio subsystem (`AudioManager`, `AudioProcessor`, WAV/device recovery)
- **Phase 3:** Whisper integration (`WhisperEngine`, `ModelManager`, `VADService`)
- **Phase 4:** System-wide integration (GNOME shortcut, floating widget, `TextInsertionProvider`)
- **Phase 5:** Intelligence & personalization (formatting, vocabulary, commands, history, settings)
- **Phase 6:** Testing, privacy audit, benchmarking & Fedora RPM/AppImage/Flatpak release (`v0.1.0`)

---

## Prioritized Initial Task List

| Task ID | Description | Dependencies | Priority | Acceptance Criteria | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **T-001** | Environment audit & technical research | None | P0 | OS, GNOME, PipeWire, Node, disk, and missing deps documented | **Done** |
| **T-002** | Create project structure & foundation docs | T-001 | P0 | All `research/`, `memory/`, `skills/`, `docs/`, `PROJECT.md` created | **Done** |
| **T-003** | Install Rust (`rustup`) & Fedora `-devel` packages | T-001 (User Approval) | P0 | `rustc --version`, `cmake --version`, `clang --version`, `pkg-config` pass | **Done** |
| **T-004** | PoC A: `cpal` + `rubato` 16 kHz mono WAV capture | T-003 | P0 | 5s mic recording produces valid 16 kHz mono WAV on PipeWire | **Done** |
| **T-005** | PoC B: `whisper-rs` offline transcription & benchmark | T-003, T-004 | P0 | PoC A WAV transcribed locally; RTF & RAM logged | **Done** |
| **T-006** | PoC C: GNOME 50 ESM extension + `zbus` shortcut listener | T-003 | P0 | Hotkey triggers Rust listener while external Wayland app focused | **Done** |
| **T-007** | PoC D: Wayland `RemoteDesktop` + `reis` EIS + clipboard paste | T-003 | P0 | Text pasted into focused Wayland app; `restore_token` persists | **Partial** (`RemoteDesktop` `Ctrl+V` & `restore_token` verified; Wayland clipboard write needs realized surface in Tauri) |
| **T-008** | Initialize Tauri 2 + React 19 + TypeScript + Tailwind shell | T-003 | P1 | `cargo tauri dev` launches empty app window cleanly | **Done** |
| **T-009** | Implement App State Machine & typed error/logging layer | T-008 | P1 | All 8 states enforced; concurrent session prevention unit-tested | **Done** |
| **T-010** | Implement SQLite foundation (`sqlx` migrations & `SettingsManager`) | T-008 | P1 | DB created in `$XDG_DATA_HOME/whisperdesk`, migrations pass | **Done** |

