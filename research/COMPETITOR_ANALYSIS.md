# Competitor & Ecosystem Analysis (`COMPETITOR_ANALYSIS.md`)

---

## 1. Existing Linux Voice Typing Tools

| Project | Stack | Wayland Support | Strengths | Gaps / Lessons for WhisperDesk |
| :--- | :--- | :--- | :--- | :--- |
| **nerd-dictation** | Python + Vosk + `xdotool`/`ydotool`/`wtype` | Partial (needs `ydotool` daemon or `wtype`) | Simple CLI workflow, lightweight | Requires `ydotool` root/uinput permissions on GNOME Wayland; `wtype` fails on Mutter; Vosk accuracy trails Whisper |
| **WhisperWriter** | Python + PyQt + `faster-whisper` + `pyautogui`/`xdotool` | Poor on GNOME Wayland | Clean GUI, VAD-based continuous mode | `xdotool`/`pynput` break on GNOME Wayland; heavy Python runtime |
| **Speech Note (dsnote)** | C++ / Qt + `whisper.cpp` / Vosk / Coqui | Partial (XDG/clipboard) | Rich multi-engine offline support | Large Flatpak footprint, not focused on lightweight GNOME global shortcut dictation |
| **Handy / CarelessWhisper** | Rust + Tauri + `whisper-rs` | Evolving | Modern Tauri + Rust stack, fast local Whisper | GNOME 50 Wayland global shortcut + EIS insertion UX still needs native GNOME polish |

---

## 2. Key Takeaways for WhisperDesk

1. **Avoid `ydotool` / `/dev/uinput`:** Requiring users to configure udev rules and root `ydotoold` daemons hurts UX and security. Use XDG `RemoteDesktop` + `libei`/EIS with `restore_token` + clipboard fallback instead.
2. **Avoid `wtype`:** GNOME Mutter does not implement `zwp_virtual_keyboard_manager_v1`.
3. **GNOME-first shortcut UX:** A tiny GNOME Shell extension (or `GlobalShortcuts` portal on GNOME 48+) gives native, zero-hack hotkeys.
4. **Prevent Whisper hallucinations:** Silence trimming (VAD) + `no_speech_thold` + `suppress_blank` are essential so silent accidental triggers don't type phantom text.

