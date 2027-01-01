#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

echo "=================================================="
echo "  Kadro - Build macOS App Bundle"
echo "=================================================="
echo

if [ ! -d "node_modules" ]; then
  echo "[ERROR] node_modules not found. Please run ./Install-macOS.sh first."
  exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "[ERROR] Rust / Cargo not found. Install it via https://rustup.rs/"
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
echo "  App bundle: src-tauri/target/release/bundle/macos/Kadro.app"
echo "  Note: Kadro stores portable data beside Kadro.app."
echo "=================================================="
