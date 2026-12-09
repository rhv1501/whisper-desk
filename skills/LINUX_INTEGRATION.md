# Linux & Wayland Integration Guidelines (`LINUX_INTEGRATION.md`)

- **No X11 Assumptions:** Never use `xdotool`, `XGrabKey`, or `wtype` as primary mechanisms on GNOME Wayland.
- **XDG Base Directories:** Use `dirs` / `directories` crate (`$XDG_DATA_HOME/whisperdesk`, `$XDG_CONFIG_HOME/whisperdesk`, `$XDG_CACHE_HOME/whisperdesk`). Never hardcode `/home/...` paths.
- **D-Bus & Portals:** All D-Bus and XDG Portal calls (`zbus`, `ashpd`) must be async with explicit timeouts and graceful fallback if a portal is unavailable or denied.
- **GNOME Shell Extension:** Keep `integrations/gnome-extension/` strictly limited to keybinding registration and D-Bus signaling; target GNOME 48–50+ ESM module format.

