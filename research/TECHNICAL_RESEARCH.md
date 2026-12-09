# Technical Research (`TECHNICAL_RESEARCH.md`)

**Date:** 2026-12-09  
**Environment:** Fedora Linux 44 (Workstation Edition), Kernel `7.3.4-200.fc44.x86_64`, GNOME `50.6`, Wayland (`wayland-0`)

---

## 1. Environment Audit Summary

| Component | Status | Observed Version / Details |
| :--- | :--- | :--- |
| **OS** | Verified | Fedora Linux 44 (Workstation Edition) |
| **Desktop** | Verified | GNOME 50 (`gnome-shell-50.6-1.fc44.x86_64`), Wayland (`WAYLAND_DISPLAY=wayland-0`) |
| **Audio Stack** | Verified | `pipewire-1.6.11`, `wireplumber-0.5.19`, `sof-hda-dsp` capture (HDA Analog, DMIC, DMIC16kHz) |
| **Portals** | Verified | `xdg-desktop-portal-1.22.1`, `xdg-desktop-portal-gnome-50.0` |
| **Node.js / Package Managers** | Verified | Node `v22.22.2`, npm `11.1.0`, pnpm `10.13.1` |
| **Rust / Cargo** | **Missing** | `rustc`, `cargo`, `rustup` not installed yet |
| **C/C++ Toolchain** | Partial | `gcc-16.2.1`, `gcc-c++-16.2.1`, `pkgconf-pkg-config-2.5.1` installed; `clang` & `cmake` **missing** |
| **Tauri 2 Dev Deps** | Partial | `gtk3-devel`, `openssl-devel`, `dbus-devel` installed; `webkit2gtk4.1-devel`, `libappindicator-gtk3-devel`, `librsvg2-devel` **missing** |
| **Audio/Input/DB Dev Deps** | **Missing** | `alsa-lib-devel`, `pipewire-devel`, `libei-devel`, `sqlite-devel` not installed |
| **Disk Space** | Verified | `/mnt/data/Whisperdesk`: 203 GB total, 95 GB available (51% used) |

---

## 2. Tauri 2 Requirements on Fedora

Per official Tauri v2 Linux prerequisites, Fedora requires:
```bash
sudo dnf install webkit2gtk4.1-devel openssl-devel curl wget file \
  libappindicator-gtk3-devel librsvg2-devel libxdo-devel
sudo dnf group install "c-development"
```
*Note:* `libxdo-devel` is only needed if building optional X11 fallback support; WhisperDesk must **not** rely on `xdotool`/`libxdo` for Wayland.

### Tauri 2 Architecture Notes
- **Frontend:** React 19 + TypeScript + Vite + Tailwind CSS.
- **IPC:** Tauri Commands (`#[tauri::command]`) for request/response and Tauri Events (`app.emit(...)`) for streaming state updates (audio RMS levels, state machine transitions, download progress).
- **Floating Recording Widget:** Separate Tauri secondary `WebviewWindow` (`decorations: false`, `transparent: true`, `always_on_top: true`, `skip_taskbar: true`). Wayland window positioning caveats apply (see `WAYLAND_COMPATIBILITY.md`).

---

## 3. SQLite & Persistence

- **Recommended Crate:** `sqlx` (with `sqlite` + `runtime-tokio` features) or `rusqlite` (`bundled` feature to avoid system `sqlite-devel` version drift).
- **Recommendation:** `sqlx` with compile-time/runtime migrations in `src-tauri/migrations/`, storing DB in `$XDG_DATA_HOME/whisperdesk/whisperdesk.db`.
- **Settings & Secrets:** Non-sensitive settings in SQLite or TOML (`$XDG_CONFIG_HOME/whisperdesk/config.toml`); portal `restore_token` stored with `0600` file permissions in `$XDG_STATE_HOME/whisperdesk/` or `$XDG_CONFIG_HOME/whisperdesk/`.

