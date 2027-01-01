#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

echo "=================================================="
echo "  Kadro - Build Linux Binary & Packages"
echo "=================================================="
echo

if [ ! -d "node_modules" ]; then
  echo "[ERROR] node_modules not found. Please run ./Install-Linux.sh first."
  exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "[ERROR] Rust / Cargo not found. Install Rust via https://rustup.rs/"
  exit 1
fi

if command -v pnpm >/dev/null 2>&1; then
  pnpm tauri build
else
  npm run tauri build
fi

echo
echo "=================================================="
echo "  [OK] Build completed!"
echo "  Binary  : src-tauri/target/release/kadro"
echo "  Packages: src-tauri/target/release/bundle/"
echo "=================================================="
