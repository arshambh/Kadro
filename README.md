# Kadro

> **Offline-first, 100% portable multilingual video & audio media studio** powered by **Rust**, **Tauri v2**, **React**, and **`tinyasr`**.

Kadro lets you transcribe speech locally across 75 languages (with priority support for **Persian `fa`**, **English `en`**, and bilingual **`en-fa`**), edit and style subtitles with pixel-accurate RTL/LTR shaping, preview with safe-area guides, and export `.srt` / `.vtt` / `.ass` or burn subtitles directly onto video — **all offline, with zero uploads**.

## Key Features

- **100% Portable Layout (Windows / macOS / Linux):** Everything (`settings.json`, `core/`, `models/`, `fonts/`, `logs/`, `projects/`) lives right beside the executable. Nothing is written to `%APPDATA%`, `~/Library/Application Support`, or `~/.config`.
- **Offline Speech Recognition (`tinyasr`):** Vendored Apache-2.0 `dkaraush/tinyasr` with Silero VAD, `tinylid` auto language detection, `beam=4` full-context decoding, and **Context Biasing** for brand/domain terms.
- **Pixel-Accurate Persian RTL & Multilingual Rendering:** Preserves ZWNJ (`\u200c`), auto-detects per-cue RTL/LTR direction, isolates embedded Latin/number runs, and automatically uses a WebView **PNG + `ffconcat` overlay fallback** whenever FFmpeg lacks `libass`.
- **Custom Fonts:** Bundled **Vazirmatn** (`Regular`, `SemiBold`, `Bold`) plus one-click import/delete for custom `.ttf`, `.otf`, and `.woff2` fonts with live `FontFace` registration and Persian glyph checks.
- **Pro Editing & Styling:**
  - Drag-and-drop media, subtitles (`.srt`, `.vtt`, `.ass`), and fonts
  - FFmpeg-backed audio waveform timeline with click-to-seek and draggable cue edges
  - Split/merge, global time shift, **Find & Replace**, **Undo/Redo**
  - Dual-language subtitles (primary + secondary track)
  - Reels/Shorts/TikTok presets, safe-area guides, and animations (`Active Word Pill`, `Fade`, `Pop`)
  - Named custom style presets and auto-saved projects in `projects/`
- **Batch Queue & Output Controls:** Sequential multi-video processing, quality presets (`Best`, `Good`, `Medium`, `Custom` % / CRF / bitrate), target file-size limit & estimation, and optional hardware encoders (`nvenc`, `qsv`, `amf`, `videotoolbox`).
- **Portable FFmpeg & Auto Updates:** Downloads portable `ffmpeg` / `ffprobe` into `core/` and checks for FFmpeg, Hugging Face model, and `tinyasr` updates after startup with download speed (`MB/s`) and `ETA`.
- **Bilingual UI & Live Logging:** Instant switch between **Persian (RTL)** and **English (LTR)** persisted in `settings.json`, plus a live collapsible `Logs` drawer backed by `logs/tinysub.log`.

## Quick Start (Windows)

1. Run **`install.bat`** to install frontend packages (`pnpm`/`npm`) and fetch Cargo crates.
2. Run **`build.bat`** to build the standalone executable at **`release\Kadro.exe`**.

## Development Commands

```powershell
# Frontend typecheck + build
pnpm.cmd build

# Rust unit tests
cargo test --manifest-path src-tauri/Cargo.toml

# Strict clippy check
cargo clippy --manifest-path src-tauri/Cargo.toml -p kadro --no-deps --all-targets -- -D warnings
```

## Roadmap

See [TODO.md](TODO.md) for the planned **100% client-side Web (WASM)** and **Android** ports, and [AGENTS.md](AGENTS.md) for the full architecture reference.

## License & Notices

Kadro is licensed under **Apache-2.0**. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for third-party attributions (`tinyasr` Apache-2.0, Silero VAD MIT, Vazirmatn SIL OFL 1.1, FFmpeg).
