# WhisperDesk Architecture (`ARCHITECTURE.md`)

---

## 1. High-Level System Overview

```text
+-------------------------------------------------------------------+
|                        Frontend (Tauri 2)                         |
|  Main Window (React 19 + TS + Tailwind)   | Floating Widget       |
+-------------------------------------------+-----------------------+
                     | Commands & Events (IPC)
+-------------------------------------------------------------------+
|                     Application Coordinator                       |
|  State Machine: INITIALIZING -> IDLE -> RECORDING -> PROCESSING   |
|                 -> INSERTING -> IDLE (or PAUSED/CANCELLED/ERROR)  |
+-------------------------------------------------------------------+
   |              |               |                |              |
   v              v               v                v              v
AudioManager   WhisperEngine   TextProcessor   HistoryManager  ShortcutManager
AudioProcessor VADService      VocabularyMgr   SettingsManager TextInsertionProvider
               ModelManager    CommandEngine   NotificationMgr
                                                       |
                              +------------------------+------------------------+
                              v                                                 v
                 GNOME Shell Extension (D-Bus)                    XDG RemoteDesktop + EIS / Clipboard
```

---

## 2. Proof-of-Concept Plans (Phase 0 -> Phase 1 Gate)

Before integrating into the full Tauri application, each high-risk subsystem is validated independently:

### PoC A — Microphone Capture & 16 kHz WAV Recording (`scripts/poc-audio`)
- **Goal:** Enumerate PipeWire/ALSA input devices via `cpal`, capture 5 seconds from default mic, downmix to mono, resample to 16 kHz `f32`/`i16` via `rubato`, and write `output.wav` via `hound`.
- **Dependencies:** `cpal`, `rubato`, `hound`, `crossbeam-channel`; system: `alsa-lib-devel`, `pipewire-devel`.
- **Limitations:** Sandbox lacks PipeWire/D-Bus sockets; must run in active user session.
- **Verification Criteria:** `output.wav` is 16,000 Hz, 1 channel, 16-bit PCM, and plays back clearly with `aplay` / `pw-play` without xruns or clipping.

### PoC B — Local Whisper Transcription (`scripts/poc-whisper`)
- **Goal:** Compile `whisper-rs` (`whisper.cpp`), load `ggml-base.en-q5_0.bin` (or `ggml-tiny.en.bin`), transcribe `output.wav` from PoC A, and log inference time and RSS memory.
- **Dependencies:** `whisper-rs`, `hound`; system: `cmake`, `clang`, `gcc-c++`.
- **Limitations:** Initial build compiles `whisper.cpp` C++ sources (1–2 min). CPU-only in PoC B.
- **Verification Criteria:** Accurate text output from `output.wav`, RTF (Real-Time Factor) < 0.5x on host CPU, clean model unload.

### PoC C — GNOME 50 Global Shortcut Registration (`integrations/gnome-extension` + `scripts/poc-shortcut`)
- **Goal:** Minimal GNOME 50 ESM extension registering `<Super><Alt>d` (or `<Ctrl><Super>d`) via `Main.wm.addKeybinding` and emitting D-Bus signal `org.whisperdesk.GnomeBridge.ShortcutTriggered` consumed by a Rust `zbus` listener.
- **Dependencies:** `zbus`, `tokio`; system: `gnome-shell` 50, `glib-compile-schemas`.
- **Limitations:** Requires enabling the extension in GNOME Shell (`gnome-extensions enable`).
- **Verification Criteria:** Pressing the shortcut while Firefox or GNOME Terminal is focused logs the D-Bus event in the Rust listener within < 20 ms.

### PoC D — Wayland Text Insertion (`scripts/poc-insert`)
- **Goal:** Test two mechanisms on GNOME 50 Wayland:
  1. Clipboard write via GTK3 (`gtk::Clipboard`) or Tauri clipboard plugin.
  2. `ashpd` `RemoteDesktop` (`CreateSession` -> `SelectDevices(KEYBOARD)` with `PersistMode::Application` -> `Start` -> `ConnectToEIS`) + `reis` to send `Ctrl+V` into a focused Wayland app, persisting `restore_token`.
- **Dependencies:** `ashpd`, `reis`, `gtk` (or Tauri test), `tokio`; system: `libei-devel`, `xdg-desktop-portal-gnome`.
- **Limitations:** `wlr-data-control` is absent on GNOME Mutter; first `RemoteDesktop` run shows a system authorization dialog.
- **Verification Criteria:** Text appears in focused GNOME Text Editor and Firefox; second run reuses `restore_token` without showing the authorization dialog.

