# Wayland Compatibility Research (`WAYLAND_COMPATIBILITY.md`)

**Target:** Fedora 44 + GNOME 50 + Wayland (`xdg-desktop-portal-1.22.1`, `xdg-desktop-portal-gnome-50.0`)

---

## 1. Global Keyboard Shortcuts on GNOME Wayland

### Why Tauri's Built-in Global Shortcut Plugin Fails on Wayland
`tauri-plugin-global-shortcut` relies on X11 `XGrabKey` (via `global-hotkey`), which does not work for native Wayland clients when another Wayland window is focused.

### Evaluated Approaches

1. **GNOME Shell Extension + Session D-Bus (Preferred Initial Approach)**
   - Uses GNOME Shell 50 ESM extension (`export default class WhisperDeskExtension extends Extension`).
   - Registers keybindings via `Main.wm.addKeybinding(key, settings, Meta.KeyBindingFlags.IGNORE_AUTOREPEAT, Shell.ActionMode.NORMAL | Shell.ActionMode.OVERVIEW, callback)`.
   - Exposes a minimal D-Bus service (`org.whisperdesk.GnomeBridge` at `/org/whisperdesk/GnomeBridge`) using `Gio.DBusExportedObject.wrapJSObject()`, emitting signals (`ShortcutPressed`, `ShortcutReleased`) to the WhisperDesk Rust daemon via `zbus`.
   - **Pros:** Works reliably on GNOME Wayland, supports push-to-talk & toggle, zero transcription logic in extension, no repeated permission dialogs.
   - **Cons:** Requires user to enable the GNOME Shell extension (we can provide an in-app installer/helper and `gnome-extensions enable`).

2. **XDG `GlobalShortcuts` Portal (`org.freedesktop.portal.GlobalShortcuts`)**
   - Officially supported in GNOME 48+ (including GNOME 50 via `xdg-desktop-portal-gnome`).
   - Accessible from Rust via `ashpd::desktop::global_shortcuts::GlobalShortcuts`.
   - **Pros:** Cross-desktop standard (works on KDE Plasma 6 and GNOME 48+), no extension required.
   - **Cons:** Requires user permission prompt on first bind; push-to-talk key-release semantics and custom shortcut UX vary across portal versions.
   - **Decision:** Implement `ShortcutManager` trait with `GnomeExtensionShortcutProvider` first (most responsive for push-to-talk + toggle on GNOME), and `XdgGlobalShortcutsProvider` as a secondary/cross-DE provider.

---

## 2. System-Wide Text Insertion on Wayland

`xdotool` / `xdo` only works on X11/XWayland windows and **cannot** inject keystrokes into native Wayland apps (GNOME Terminal, Firefox on Wayland, GTK4/libadwaita apps).

### Evaluated Approaches

1. **XDG `RemoteDesktop` Portal (`ashpd`) + EIS / `libei` (`reis`)**
   - Flow: `CreateSession` -> `SelectDevices(DeviceType::KEYBOARD)` with `PersistMode::Application` and `restore_token` -> `Start` -> `ConnectToEIS()` (returns `fd` for `reis` EIS client) or fallback `notify_keyboard_keycode`.
   - **Persistence:** Saving the returned `restore_token` avoids re-prompting the user on subsequent app launches.
   - **Important Limitation:** Typing arbitrary Unicode strings directly via evdev keycodes is layout-dependent and fragile for non-ASCII characters.
   - **Best Pattern:** Write transcribed text to the system clipboard, then send `Ctrl+V` (or `Ctrl+Shift+V` / `Shift+Insert` configurable per app or user preference) via EIS/`RemoteDesktop`.

2. **Clipboard Insertion (`ClipboardProvider`)**
   - **Wayland Clipboard Gotcha:** On Wayland, the clipboard is owned by the client process. Tools like `arboard` with `wayland-data-control` require `wlr-data-control-unstable-v1` or `ext-data-control-v1`, which GNOME Mutter historically does **not** expose by default.
   - **Solution:** Because WhisperDesk is a persistent GTK3/Tauri GUI process, it has an active Wayland client connection and can write to the clipboard directly via **GTK/GDK (`gtk::Clipboard` / `tauri-plugin-clipboard-manager`)** without needing `wlr-data-control`.
   - **Fallback Behavior:** If `RemoteDesktop` portal authorization is declined or unavailable, WhisperDesk copies the transcribed text to the clipboard and notifies the user ("Copied to clipboard — press Ctrl+V to paste").

---

## 3. Floating Recording Widget on Wayland

- Wayland clients cannot arbitrarily position top-level windows using global screen coordinates (`window.set_position(...)` is ignored by Mutter).
- **Mitigation:**
  - The floating indicator can be a compact undecorated, always-on-top Tauri window (`always_on_top: true`, `decorations: false`, `skip_taskbar: true`), OR rendered as a lightweight indicator inside the GNOME Shell extension top bar / OSD layer if needed.
  - We will test Tauri secondary window behavior on GNOME 50 Wayland during PoC 3/4.

