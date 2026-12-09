# WhisperDesk — Master Project Specification (`PROJECT.md`)

**Status:** Phase 0 — Research & Environment Validation  
**Primary Target:** Fedora Linux (Workstation 44) + GNOME (50) + Wayland  
**Future Targets:** Ubuntu, Debian, Arch Linux, openSUSE | GNOME, KDE Plasma | Wayland & X11  

---

## 1. Vision & Core Principles

WhisperDesk is a production-quality, privacy-first, offline-capable, system-wide voice typing application for Linux.

Users press a configurable global keyboard shortcut, speak, see a compact floating recording indicator, stop recording, and have their speech locally transcribed, formatted, and inserted into the currently focused desktop application.

### Core Principles
1. **Local-first architecture:** All speech recognition and audio processing run locally after model download.
2. **Privacy by default:** No mandatory cloud APIs, telemetry, or external audio/text transmission.
3. **Lightweight background operation:** Minimal idle CPU/RAM footprint; models load on demand or stay resident per user preference.
4. **Native Linux integration:** Built specifically for modern Linux stacks (PipeWire, D-Bus, XDG Desktop Portals, GNOME Shell).
5. **Modular architecture:** Transcription, audio capture, text processing, storage, desktop integration, and UI are decoupled behind clean interfaces.
6. **Reliable text insertion:** Authorized automatic insertion via Wayland portals/EIS where available, with a deterministic clipboard fallback.

---

## 2. Technology Stack

| Layer | Technology |
| :--- | :--- |
| **Frontend** | React 19, TypeScript, Vite, Tailwind CSS, Tauri 2 |
| **Backend** | Rust, Tauri 2 commands & events, Tokio, SQLite (`sqlx`) |
| **Speech Recognition** | `whisper.cpp` (`whisper-rs`), GGML Whisper models (including quantized `q5_0`/`q5_1`), Silero VAD |
| **Audio** | CPAL (PipeWire/ALSA), `rubato` resampling to 16 kHz mono PCM |
| **Linux Integration** | D-Bus (`zbus`), XDG Desktop Portals (`ashpd`), GNOME Shell extension (ESM), EIS/`libei` (`reis`), GTK/Tauri clipboard, `notify-rust` / XDG notifications |

---

## 3. Architectural Services & State Machine

### Independent Services
- `AudioManager`: Device enumeration, selection, stream lifecycle, error/disconnect recovery.
- `AudioProcessor`: Format conversion, downmixing to mono, resampling to 16 kHz PCM, WAV export.
- `VADService`: Voice Activity Detection (Silero VAD) for silence trimming / chunking.
- `WhisperEngine`: Local `whisper.cpp` inference wrapper (desktop-agnostic).
- `ModelManager`: Model catalog, on-demand HTTP download, SHA-256 checksum verification, disk management.
- `TranscriptionManager`: Coordinates session audio -> VAD -> Whisper -> formatted text.
- `TextProcessor`: Punctuation preservation, spacing, capitalization, basic formatting.
- `VocabularyManager`: Custom user words/phrases and replacement rules.
- `CommandEngine`: Optional voice commands (e.g., "new line", "scratch that").
- `ShortcutManager`: Global hotkey abstraction (GNOME Shell D-Bus / XDG GlobalShortcuts).
- `TextInsertionProvider`: Trait abstracting insertion backends (`ClipboardProvider`, `WaylandRemoteDesktopProvider`, `GnomeProvider`, `X11Provider`, `FutureKdeProvider`).
- `HistoryManager`: SQLite-backed transcription history and search.
- `SettingsManager`: Persistent user configuration and privacy controls.
- `NotificationManager`: Native Linux desktop notifications.

### Application State Machine
Explicit states:
- `INITIALIZING`
- `IDLE`
- `RECORDING`
- `PAUSED`
- `PROCESSING`
- `INSERTING`
- `CANCELLED`
- `ERROR`

Rules:
- Every recording session has a unique `SessionId` (UUID v4).
- Concurrent recording sessions and duplicate text insertions are strictly prevented.

---

## 4. MVP Requirements (v0.1.0)

1. Local speech recognition (offline after model download).
2. Microphone selection & persistence.
3. Toggle recording & Push-to-talk modes.
4. System-wide global keyboard shortcut (GNOME Wayland).
5. Compact floating recording indicator widget.
6. Automatic punctuation preservation.
7. Reliable clipboard insertion + authorized automatic paste/typing where supported.
8. Language selection & auto-detection.
9. Basic transcription history (with privacy controls / clear / disable).
10. Basic custom vocabulary.
11. Explicit error handling & recovery.
12. Light & dark themes, keyboard-first navigation.

### Explicit Non-Goals for MVP
- Cloud synchronization or accounts.
- Subscription/licensing systems.
- Mandatory LLM/AI rewriting.
- Enterprise multi-tenant features.

---

## 5. Acceptance Criteria

- Works end-to-end on Fedora Linux 44 + GNOME 50 + Wayland offline.
- Global shortcut reliably triggers recording while other apps (Firefox, GNOME Terminal, LibreOffice, VS Code) are focused.
- Automatic text insertion or clipboard fallback succeeds without duplicating text or losing focus.
- Consecutive dictations, app restarts, and audio device disconnects recover cleanly.
- No sensitive dictated text or tokens logged in standard production logs.

