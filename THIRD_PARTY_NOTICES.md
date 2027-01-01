# Third-Party Notices

This application (**Kadro**) integrates and relies on the following third-party software, models, and fonts.

## 1. `tinyasr` (Speech Recognition Engine & `tinylid` Language ID)
- **Source:** https://github.com/dkaraush/tinyasr
- **Pinned Revision:** `c2e03f26442ab2e4b9e14c3919a85eede2f86d84`
- **License:** Apache License 2.0
- **Note:** While older specifications referenced GPL-3.0, the verified `Cargo.toml`, `LICENSE`, and `README.md` of `dkaraush/tinyasr` at the pinned revision state **Apache-2.0** for both the Rust library and the distributed model files in `TelegramMessenger/TinyASR`.
- **Training Dataset Attribution:** TinyASR models were trained primarily on [YODAS v3](https://huggingface.co/datasets/espnet/yodas3) (ESPnet, CC BY 3.0). The Uzbek model was trained in collaboration with [kotib.ai](https://kotib.ai/).

## 2. Silero VAD (Voice Activity Detection)
- **Source:** https://github.com/snakers4/silero-vad
- **License:** MIT License

## 3. Vazirmatn Font Family
- **Source:** https://github.com/rastikerdar/vazirmatn
- **Files:** `assets/fonts/Vazirmatn-Regular.ttf`, `assets/fonts/Vazirmatn-SemiBold.ttf`, `assets/fonts/Vazirmatn-Bold.ttf`
- **License:** SIL Open Font License 1.1 (OFL-1.1)

## 4. FFmpeg / FFprobe
- **Source:** https://ffmpeg.org/
- **License:** LGPL v2.1+ or GPL v2+/v3+ depending on the build configuration installed on the user's system (e.g., builds including `libx264` or `libass` are typically GPL). TinySub invokes external `ffmpeg` / `ffprobe` binaries via subprocesses rather than linking them statically.

## 5. Tauri v2, React, Vite & Rust Crates
- **Tauri v2:** Apache-2.0 OR MIT
- **React / Vite / TypeScript:** MIT / Apache-2.0
- **Rust crates** (`serde`, `serde_json`, `flate2`, `ureq`, `base64`, `thiserror`, `uuid`, `directories`, etc.): MIT OR Apache-2.0 (see individual crate licenses in `Cargo.lock`).
