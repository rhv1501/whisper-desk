# Architecture Decision Records (`ARCHITECTURE_DECISIONS.md`)

---

## ADR-001: Tauri 2 + Rust Backend + React 19 Frontend
- **Status:** Accepted
- **Context:** Need a lightweight, low-RAM background desktop app with native Rust access to `whisper.cpp`, PipeWire, D-Bus, and XDG Portals, plus a modern UI and floating recording widget.
- **Decision:** Use Tauri 2 (`webkit2gtk4.1`) with React 19, TypeScript, Vite, and Tailwind CSS.
- **Consequences:** Low memory footprint compared to Electron; requires `webkit2gtk4.1-devel` and `libappindicator-gtk3-devel` on Fedora.

## ADR-002: GNOME Shell Extension + D-Bus for Initial Global Shortcuts
- **Status:** Accepted
- **Context:** `XGrabKey` / `tauri-plugin-global-shortcut` fails on GNOME Wayland. `org.freedesktop.portal.GlobalShortcuts` landed in GNOME 48+, but push-to-talk key-release semantics and custom UX are more controllable via a minimal GNOME Shell extension.
- **Decision:** Build a minimal GNOME Shell 50 ESM extension (`integrations/gnome-extension/`) that binds keys via `Main.wm.addKeybinding` and emits D-Bus signals (`org.whisperdesk.GnomeBridge`). Abstract behind `ShortcutManager` so `XdgGlobalShortcutsProvider` can be added cleanly.
- **Consequences:** Zero transcription logic in JS; requires user to enable the extension on GNOME.

## ADR-003: Clipboard + XDG RemoteDesktop/EIS Paste for Wayland Text Insertion
- **Status:** Accepted
- **Context:** `xdotool` and `wtype` do not work on GNOME Mutter Wayland. Typing arbitrary Unicode via evdev keycodes is layout-dependent and fragile.
- **Decision:** Implement `TextInsertionProvider` trait. Write text to the clipboard via the persistent Tauri/GTK Wayland client (avoiding `wlr-data-control`, which GNOME lacks), then trigger `Ctrl+V` (or `Ctrl+Shift+V`) via `ashpd` `RemoteDesktop` + `reis` (EIS) using `PersistMode::Application` and a saved `restore_token`. Provide `ClipboardProvider` as automatic fallback.
- **Consequences:** Reliable Unicode insertion across all apps; first-time user authorization required once for `RemoteDesktop`.

## ADR-004: Local `whisper.cpp` via `whisper-rs` + `rubato` 16 kHz Resampling
- **Status:** Accepted
- **Context:** Speech recognition must be 100% offline after model download.
- **Decision:** Use `whisper-rs` (`whisper.cpp`) with GGML models (recommending `ggml-small-q5_1` as default) and `cpal` + `rubato` resampling on a dedicated non-RT thread.
- **Consequences:** Requires `cmake` and `clang` at build time; zero runtime cloud dependencies.

