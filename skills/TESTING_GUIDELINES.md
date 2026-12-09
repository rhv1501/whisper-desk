# Testing Guidelines (`TESTING_GUIDELINES.md`)

- **Unit Tests:** Test state machine transitions, text formatting (`TextProcessor`), custom vocabulary replacement (`VocabularyManager`), voice command parsing (`CommandEngine`), and SQLite migrations/queries (`HistoryManager`) with in-memory SQLite.
- **Hardware / Audio Tests:** Verify `AudioProcessor` resampling math deterministically with synthetic sine-wave buffers; test real microphone capture on Fedora PipeWire manually/via PoC script.
- **Wayland Verification Rule:** Never mark Wayland global shortcuts or text insertion as verified based on compilation or mocks alone. Test on an actual Fedora GNOME Wayland session across native Wayland apps (GNOME Terminal/Ptyxis, Firefox, LibreOffice, VS Code) and document exact results.

