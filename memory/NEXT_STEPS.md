# Next Steps (`NEXT_STEPS.md`)

**Current Milestone:** WhisperDesk v0.1.0 Complete — Post-v0.1.0 Enhancements

1. **Install & Test RPM on Fedora 44 (Optional):** `sudo dnf install /mnt/data/Whisperdesk/src-tauri/target/release/bundle/rpm/WhisperDesk-0.1.0-1.x86_64.rpm`
2. **Future v0.2.0 Roadmap:**
   - Add `XdgGlobalShortcutsProvider` (`ashpd`) alongside GNOME Shell extension for KDE Plasma 6 & other Wayland compositors.
   - Add Silero VAD (`ort` / `whisper-rs` built-in `WhisperVad`) for noisy environments.
   - Add Push-to-Talk key-release support in the GNOME Shell extension.
   - Add `eis` (`reis`) direct input backend and per-application paste rules (auto `Ctrl+Shift+V` for terminals).
