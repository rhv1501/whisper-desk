# Known Issues & Technical Risks (`KNOWN_ISSUES.md`)

---

| ID | Area | Issue / Risk | Mitigation / Status |
| :--- | :--- | :--- | :--- |
| **KI-001** | Environment | Rust/Cargo and C++/Tauri `-devel` packages are not yet installed on the host. | User approval required to install `rustup` and `dnf` dev packages before compiling PoCs. |
| **KI-002** | Wayland Clipboard | GNOME Mutter does not expose `wlr-data-control-unstable-v1`, so `arboard` with `wayland-data-control` may fail on GNOME. | Use Tauri/GTK3 Wayland client clipboard directly from the persistent WhisperDesk process. Verify in PoC D. |
| **KI-003** | Wayland Windowing | Wayland clients cannot set arbitrary global `(x, y)` coordinates for the floating recording widget. | Test Tauri secondary window placement/sizing on GNOME 50 Wayland; consider GNOME Shell extension OSD/panel indicator if needed. |
| **KI-004** | Terminal Paste | Terminal emulators (e.g., GNOME Terminal, Ptyxis, Alacritty) use `Ctrl+Shift+V` instead of `Ctrl+V` for paste. | Make paste shortcut configurable per-rule or via user setting; investigate active window app-id detection via GNOME extension if needed. |
| **KI-005** | Whisper Hallucination | Whisper models output phantom phrases ("Thank you.", "you") on pure silence. | Implement silence trimming in `VADService` and configure `no_speech_thold` / `suppress_blank`. |
| **KI-006** | Wayland Clipboard Selection | Calling `gtk::Clipboard::set_text` from a headless CLI with no realized `gtk::Window`/`wl_surface` did not update the Wayland clipboard selection. | **Resolved:** Writing via `tauri-plugin-clipboard-manager` from the Tauri GUI process + hiding the floating widget 50ms before `Ctrl+V` works reliably on GNOME 50 Wayland. |

