# Distribution & Packaging (`DISTRIBUTION.md`)

---

## Target Formats

1. **Fedora RPM (`.rpm`):** Primary target via `cargo-tauri` bundler (`tauri.conf.json` -> `bundle.targets: ["rpm"]`), declaring runtime dependencies (`webkit2gtk4.1`, `pipewire`, `xdg-desktop-portal-gnome`).
2. **AppImage (`.AppImage`):** Secondary portable Linux bundle.
3. **GNOME Shell Extension:** Bundled in `integrations/gnome-extension/` and installable from WhisperDesk Settings into `~/.local/share/gnome-shell/extensions/whisperdesk@whisperdesk.org/`.
4. **Flatpak (Future):** Requires `--socket=wayland`, `--device=all` (or PipeWire portal), and `RemoteDesktop` + `GlobalShortcuts` portal permissions.

