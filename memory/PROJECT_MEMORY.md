# Project Memory (`PROJECT_MEMORY.md`)

**Last Updated:** 2026-12-09  
**Current Phase:** v0.1.0 Released (All Phases 0–6 Complete)  

---

## Verified Environment Facts
- **OS:** Fedora Linux 44 (Workstation Edition), kernel `7.3.4-200.fc44.x86_64`
- **Desktop:** GNOME `50.6-1.fc44`, Wayland (`WAYLAND_DISPLAY=wayland-0`, `XDG_SESSION_TYPE=wayland`)
- **Audio:** `pipewire-1.6.11`, `wireplumber-0.5.19`, `sof-hda-dsp` capture devices (HDA Analog, DMIC, DMIC16kHz)
- **Portals:** `xdg-desktop-portal-1.22.1`, `xdg-desktop-portal-gnome-50.0`
- **Rust:** `rustc 1.100.1`, `cargo 1.100.1` (installed via `rustup` into `~/.cargo` and `~/.rustup`; rollback documented in `docs/SYSTEM_DEPENDENCIES_ROLLBACK.md`)
- **System Dev Deps:** `clang 22.1.8`, `cmake 4.3.0`, `webkit2gtk4.1-devel 2.54.3`, `libappindicator-gtk3-devel 12.10.1`, `librsvg2-devel 2.62.4`, `alsa-lib-devel 1.2.16.1`, `pipewire-devel 1.6.12`, `libei-devel 1.6.0`, `sqlite-devel 3.51.2`
- **Node.js:** `v22.22.2`, npm `11.1.0`, pnpm `10.13.1`
- **Disk Space:** 95 GB free on `/mnt/data/Whisperdesk` (`/dev/nvme0n1p4`)

## Active Blockers / Missing Prerequisites
1. **Sandbox note:** Commands inside the agent sandbox cannot access the user D-Bus session bus or PipeWire socket (`wpctl status` requires running outside sandbox or in user terminal).

## Core Architectural Decisions (Locked)
- **Frontend:** Tauri 2 + React 19 + TypeScript + Vite + Tailwind CSS.
- **Backend:** Rust + Tokio + SQLite (`sqlx`).
- **Speech:** `whisper-rs` (`whisper.cpp`) with GGML models (`small-q5_1` recommended default).
- **Audio:** `cpal` + `rubato` (16 kHz mono `f32` PCM).
- **Shortcuts (GNOME Wayland):** Minimal GNOME Shell 50 ESM extension + D-Bus (`zbus`), behind `ShortcutManager` trait; `XdgGlobalShortcutsProvider` (`ashpd`) planned as secondary provider.
- **Text Insertion (Wayland):** `TextInsertionProvider` trait with `ClipboardProvider` (GTK/Tauri clipboard) + `WaylandRemoteDesktopProvider` (`ashpd` `RemoteDesktop` with `restore_token` + `reis` EIS `Ctrl+V` paste).

