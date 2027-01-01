# Project Guidelines & Architecture (`AGENTS.md`)

> Authoritative reference for AI coding agents working on **Kadro** (`c:\VsProject\Kadro`). Describes the actual implemented architecture, 100% portable layout, verified `tinyasr` integration, bilingual RTL/LTR rendering rules, IPC surface, and verification standards.

---

## 1. Project Overview & Goals
- **Purpose:** Cross-platform, offline-first, **100% portable** desktop subtitle studio powered by Rust + Tauri v2 + React.
  - Accepts video or audio files (file dialog or native Tauri v2 drag-and-drop).
  - Transcribes speech locally via vendored **`dkaraush/tinyasr`** (75 languages; priority: **1) Persian `fa`, 2) English `en`, 3) all other languages**).
  - Imports/exports **`.srt`**, **`.vtt`**, and **`.ass`** subtitles (including **dual-language** primary + secondary tracks).
  - Supports **custom fonts** (`.ttf`, `.otf`, `.woff2`), **saved style presets**, **Context Biasing**, **Find & Replace**, **Undo/Redo**, **audio waveform timeline** with draggable cue edges, **Reels/Shorts/TikTok animations** (`Active Word Pill`, `Fade`, `Pop`), **auto-saved projects**, **Batch Queue**, **output quality presets / target size-limit**, and **portable FFmpeg & FFprobe** with startup update checks.
- **Primary Stack:**
  - **Backend / Core:** **Rust** (`edition = "2024"`, `license = "Apache-2.0"`)
  - **Desktop Shell:** **Tauri v2** (`tauri 2`, `tauri-plugin-dialog`, `tauri-plugin-fs`, `protocol-asset`)
  - **Frontend:** **React 18 + TypeScript 5 + Vite 6 + `lucide-react`** (package manager: `pnpm`)
  - **ASR Engine:** Vendored [`dkaraush/tinyasr`](https://github.com/dkaraush/tinyasr) in `src-tauri/vendor/tinyasr` (pinned commit `c2e03f26442ab2e4b9e14c3919a85eede2f86d84`, **zero external dependencies**, **`Apache-2.0`**)
  - **Media Processing:** Portable `ffmpeg` / `ffprobe` in `<app_root>/core/` (auto-downloaded from `GyanD/codexffmpeg` on Windows) with fallback to `PATH` and known OS locations (e.g., Shotcut, WinGet, Homebrew)
  - **Typography:** Bundled **Vazirmatn** (`Regular`, `SemiBold`, `Bold`, SIL OFL 1.1) in `assets/fonts/` and `public/fonts/`, seeded into `<app_root>/fonts/` + user-added custom fonts

---

## 2. 100% Portable Layout (All Operating Systems)
All runtime data lives **beside the executable** via `src-tauri/src/paths.rs`. Nothing is written to `%APPDATA%`, `~/Library/Application Support`, or `~/.config`:

```text
<app_root>/
  Kadro.exe (or Kadro / Kadro.app parent dir on macOS)
  settings.json       # UI language, style, quality, presets, migration flag
  core/               # portable ffmpeg, ffprobe, version.txt
  models/             # uncompressed .tzf, silero_vad.onnx, tinylid.bin, tinypar.tpar, manifest.json
  fonts/              # seeded Vazirmatn + user-imported .ttf/.otf/.woff2 fonts
  logs/               # tinysub.log (append-only, also streamed to UI LogPanel)
  projects/           # auto-saved project JSON files (path-traversal guarded)
```

- **Cross-platform `<app_root>` resolution:**
  - **Windows / Linux:** `std::env::current_exe().parent()`.
  - **macOS:** If running inside `TinySub.app/Contents/MacOS/`, resolves to the parent directory of the `.app` bundle (`../../../`).
- **One-time legacy migration:** When `!settings.legacy_migrated && writable`, copies existing models and `settings.json` from legacy OS app-data dirs without overwriting files already present in `<app_root>`.
- **Read-only guard:** Checks directory writability on startup; if read-only (e.g., `C:\Program Files`), logs a bilingual warning and notifies the user to move the app to a writable folder.

---

## 3. Repository Layout

```text
c:\VsProject\Kadro/
  AGENTS.md                       # This document
  THIRD_PARTY_NOTICES.md          # Verified licenses (Apache-2.0, MIT, OFL-1.1, FFmpeg)
  install.bat                     # Installs frontend packages (pnpm/npm) & fetches Cargo crates
  build.bat                       # Builds standalone release\TinySub.exe (supports NO_PAUSE=1)
  package.json / pnpm-lock.yaml
  tsconfig.json / vite.config.ts / index.html
  assets/fonts/                   # Vazirmatn-Regular.ttf, SemiBold, Bold
  public/fonts/                   # Served by Vite for @font-face
  src/
    main.tsx / styles.css / App.tsx
    i18n/translations.ts          # Complete bilingual dictionary (fa RTL / en LTR)
    types/subtitle.ts             # Shared TS types matching Rust serde camelCase structs
    utils/fontRegistry.ts         # Dynamic FontFace registration & Persian glyph checks
    components/
      DropZone.tsx                # Click & drag-and-drop media selector
      PreviewPlayer.tsx           # Video player + live CSS/animation overlay + safe-area guides
      WaveformTimeline.tsx        # FFmpeg-backed waveform with click-to-seek & draggable cue edges
      SubtitleEditor.tsx          # Cue editor: RTL/LTR, split/merge, shift, Find/Replace, Undo/Redo, dual-lang
      StyleControls.tsx           # Presets, custom fonts, animations, colors, pill, Y offset
      OverlayRasterizer.ts        # Hidden WebView Canvas/SVG -> RGBA PNG strip renderer
      ModelManager.tsx            # Model packs, portable FFmpeg status & download, custom path
      UpdateModal.tsx             # Startup update center (FFmpeg, HuggingFace models, tinyasr commit)
      PreTranscribeModal.tsx      # Auto-download prompt for missing silero_vad.onnx / language pack
      ProjectsModal.tsx           # Browse/load/delete auto-saved projects
      BatchQueueModal.tsx         # Multi-video sequential transcribe/render queue
      LogPanel.tsx                # Live collapsible log drawer (filter, search, copy, clear)
      ProgressBar.tsx             # Stage progress (Extract/Transcribe/Render/Download/ETA/Speed) + Cancel
  src-tauri/
    Cargo.toml / Cargo.lock / build.rs / tauri.conf.json
    capabilities/default.json
    icons/
    vendor/tinyasr/               # Vendored Apache-2.0 tinyasr (rev c2e03f26...)
    src/
      main.rs / lib.rs            # Tauri bootstrap, portable paths init, migration, IPC registration
      paths.rs                    # PortablePaths, cross-platform root resolution, migration, font seeding
      models.rs                   # All serde data contracts, quality presets, model catalog
      commands.rs                 # Tauri IPC handlers & background worker orchestration
      asr.rs                      # tinyasr wrapper, tinylid auto-detect, beam=4, Context Biasing
      subtitle.rs                 # Pure segmenter, ZWNJ/bidi, SRT/VTT/ASS import & export, dual-lang merge
      media.rs                    # FFmpeg/FFprobe discovery, inspection, 16kHz PCM, waveform, size estimate
      renderer.rs                 # Softsub, libass hardsub, PNG+ffconcat fallback, quality & target size
      downloader.rs               # HF primary + GitHub mirror downloads, gzip unpack, manifest, speed/ETA
      updater.rs                  # FFmpeg release, HF model OID, and tinyasr HEAD commit update checks
      fonts.rs                    # Custom .ttf/.otf/.woff2 import/delete/list & SFNT Persian glyph check
      projects.rs                 # Atomic auto-save/list/load/delete with traversal protection
      batch.rs                    # Sequential multi-video batch queue manager
      logger.rs                   # Ring buffer + append-only tinysub.log + live app-log events
  release/                        # Gitignored output of build.bat (TinySub.exe + assets/fonts/)
```

---

## 4. Verified `tinyasr` Integration & Downloads
- **Pinned Revision:** `c2e03f26442ab2e4b9e14c3919a85eede2f86d84` (vendored in `src-tauri/vendor/tinyasr`).
- **License (Verified):** **`Apache-2.0`** (both library and `TelegramMessenger/TinyASR` model weights). Silero VAD is **MIT**; Vazirmatn is **SIL OFL 1.1**.
- **Audio Contract:** Mono **`16_000 Hz`** **`f32le`** PCM in `[-1, 1]`.
- **Uncompressed Runtime Files:** `tinyasr` expects uncompressed `.tzf`, `silero_vad.onnx`, `tinylid.bin`, and optional `tinypar.tpar`. `downloader.rs` streams `.gz` archives and decompresses atomically via `flate2`.
- **Model Download Mirrors (in order):**
  1. `https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/<file>`
  2. `https://github.com/dkaraush/tinyasr/raw/HEAD/models/<file>`
- **Key Features Used:** `Models::load_file`, `Models::set_threads`, `Models::set_para_file`, `Transcription::new(&models, lang, beam)` (`beam = 4`), `Transcription::set_context_phrases`, `lid::Model::detect` (`tinylid`).

---

## 5. Key Engineering Conventions
- **Bilingual UI:** Every visible UI string must be added to both `en` and `fa` in `src/i18n/translations.ts`. Switching UI language updates `document.documentElement.lang` and `dir` (`rtl` / `ltr`) immediately and persists in `settings.json` (`uiLanguage`) plus `localStorage` for flash-free startup.
- **RTL & Persian Typography:** Always preserve ZWNJ (`\u{200c}`), auto-detect cue direction per cue, isolate embedded Latin/number runs with `<bdi dir="ltr" style="unicode-bidi:isolate">`, and keep technical logs/paths/timecodes `direction: ltr`.
- **Child Process Hygiene:** Always pass args via `Command::new(...).args([...])` (never shell strings). On Windows, `media::prepare_command` applies `CREATE_NO_WINDOW` (`0x0800_0000`) and `NO_COLOR=1`.
- **Hardsub Guarantee:** Prefer `libass` when compiled into the resolved `ffmpeg` (`core/` portable build includes it); otherwise automatically use the WebView **PNG + `ffconcat` overlay** fallback so Persian joining/RTL stays pixel-accurate everywhere. Never overwrite the input video.
- **Error Logging:** Route all backend/frontend lifecycle events and failures through `AppLogger` (`app-log` Tauri event + `<app_root>/logs/tinysub.log`).

---

## 6. Build, Test & Verification Commands
On Windows PowerShell, use **`pnpm.cmd`** (not `pnpm`) to avoid `.ps1` execution policy blocks.

```powershell
# Frontend typecheck + production bundle
pnpm.cmd build

# Rust unit tests (43 tests)
cargo test --manifest-path src-tauri/Cargo.toml

# Strict clippy check (must stay 0 warnings / 0 errors on tiny-sub)
cargo clippy --manifest-path src-tauri/Cargo.toml -p kadro --no-deps --all-targets -- -D warnings

# Final standalone Windows release build -> release\TinySub.exe
$env:NO_PAUSE='1'; cmd.exe /c build.bat
```

- **Note:** `src-tauri/vendor/tinyasr/src/model.rs` emits 1 upstream `dead_code` warning (`LangInfo::code0`). Do not edit vendored upstream code just to silence it; keep `-p tiny-sub --no-deps` clean at `0 warnings / 0 errors`.
- **Build Hygiene:** During multi-step feature work, run `pnpm.cmd build`, `cargo test`, and `cargo clippy` iteratively, and run `build.bat` once at the end.

---

## 7. Git Hygiene
- Never commit or push without asking the user first.
- Keep `node_modules/`, `dist/`, `target/`, `src-tauri/target/`, `release/`, `core/`, `models/`, `logs/`, `projects/`, and sample media files ignored (`.gitignore`).
