#!/usr/bin/env bash
set -euo pipefail

echo "=== WhisperDesk System Dependency Uninstaller ==="
echo "This will remove ONLY the packages installed for WhisperDesk (excluding pre-existing gcc, gtk3-devel, openssl-devel, dbus-devel, git, curl)."
echo ""

PACKAGES=(
  clang
  cmake
  webkit2gtk4.1-devel
  libappindicator-gtk3-devel
  librsvg2-devel
  alsa-lib-devel
  pipewire-devel
  libei-devel
  sqlite-devel
)

echo "1. Removing Fedora RPM packages: ${PACKAGES[*]}"
sudo dnf remove -y "${PACKAGES[@]}"

if command -v rustup >/dev/null 2>&1; then
  echo "2. Uninstalling Rustup, Cargo, and Rustc..."
  rustup self uninstall -y
else
  echo "2. rustup not found; skipping."
fi

echo "=== Rollback complete ==="

