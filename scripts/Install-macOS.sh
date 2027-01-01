#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."

echo "=================================================="
echo "  Kadro - Install Dependencies (macOS)"
echo "=================================================="
echo

if ! command -v node >/dev/null 2>&1; then
  echo "[ERROR] Node.js not found. Install it via Homebrew or https://nodejs.org/"
  exit 1
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "[ERROR] Rust / Cargo not found. Install it via https://rustup.rs/"
  exit 1
fi

if ! command -v ffmpeg >/dev/null 2>&1; then
  echo "[INFO] ffmpeg not found. Install it with: brew install ffmpeg"
else
  echo "[OK] ffmpeg found: $(command -v ffmpeg)"
fi

echo "[1/2] Installing frontend packages..."
if command -v pnpm >/dev/null 2>&1; then
  pnpm install
else
  echo "[INFO] pnpm not found, falling back to npm install..."
  npm install
fi

echo
echo "[2/2] Fetching Rust / Cargo crates..."
cargo fetch --manifest-path "src-tauri/Cargo.toml"

echo
echo "[OK] All dependencies installed successfully!"
echo "     Run ./Build-macOS.sh to build Kadro.app."
