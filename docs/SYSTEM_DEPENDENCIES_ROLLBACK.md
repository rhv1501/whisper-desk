# System Dependencies Rollback & Uninstall Guide

**Purpose:** This file records every system-level package and toolchain installed specifically for WhisperDesk development on **Fedora 44**, so you can cleanly reverse all installations in the future.

---

## 1. Pre-Existing Packages (DO NOT REMOVE)

These packages were already present on your system before WhisperDesk setup (`2026-12-09`):
- `gcc-16.2.1-3.fc44.x86_64`
- `gcc-c++-16.2.1-3.fc44.x86_64`
- `pkgconf-pkg-config-2.5.1-1.fc44.x86_64`
- `gtk3-devel-3.24.52-2.fc44.x86_64`
- `openssl-devel-3.5.9-1.fc44.x86_64`
- `dbus-devel-1.16.4-2.fc44.x86_64`
- `git-2.56.1-1.fc44.x86_64`
- `curl-8.18.0-14.fc44.x86_64`
- Node.js `v22.22.2`, npm `11.1.0`, pnpm `10.13.1`

---

## 2. Installed Fedora RPM Packages

### How They Were Installed
```bash
sudo dnf install -y clang cmake webkit2gtk4.1-devel libappindicator-gtk3-devel librsvg2-devel alsa-lib-devel pipewire-devel libei-devel sqlite-devel
```

### Verified Installed Versions
- `clang-22.1.8-4.fc44.x86_64`
- `cmake-4.3.0-1.fc44.x86_64`
- `webkit2gtk4.1-devel-2.54.3-2.fc44.x86_64`
- `libappindicator-gtk3-devel-12.10.1-10.fc44.x86_64`
- `librsvg2-devel-2.62.4-1.fc44.x86_64`
- `alsa-lib-devel-1.2.16.1-1.fc44.x86_64`
- `pipewire-devel-1.6.12-1.fc44.x86_64`
- `libei-devel-1.6.0-2.fc44.x86_64`
- `sqlite-devel-3.51.2-3.fc44.x86_64`

### To Remove Only These Packages (and Unused Transitive Dependencies)
```bash
sudo dnf remove clang cmake webkit2gtk4.1-devel libappindicator-gtk3-devel librsvg2-devel alsa-lib-devel pipewire-devel libei-devel sqlite-devel
```
*(In DNF 5 on Fedora, `dnf remove` automatically cleans up unused leaf dependencies, or you can run `sudo dnf autoremove` after reviewing the list.)*

You can also inspect the exact transaction via:
```bash
dnf history list
```
and undo a specific transaction ID `<ID>` with:
```bash
sudo dnf history undo <ID>
```

---

## 3. Installed Rust Toolchain (`rustup`)

### How It Was Installed
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
```

Installed into user space (`$HOME/.cargo` and `$HOME/.rustup`):
- `rustup`
- `rustc 1.100.1 (20ddd0171 2026-11-25)`
- `cargo 1.100.1 (3acc79c0c 2026-11-05)`
- `clippy`, `rustfmt`

### To Completely Uninstall Rust & Cargo
```bash
rustup self uninstall -y
```
This removes `~/.rustup`, `~/.cargo`, and the `PATH` entries added to `~/.bashrc` / `~/.profile` / `~/.zshrc`.

---

## 4. Automated Uninstall Script

Run the helper script in this repository:
```bash
bash scripts/uninstall-system-deps.sh
```

