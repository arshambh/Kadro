# Kadro (کادرو)

<div dir="rtl">

> **استودیوی آفلاین و ۱۰۰٪ پرتابل ویدیو و صدا** ساخته شده با **Rust**، **Tauri v2**، **React** و **`tinyasr`**.

**کادرو (Kadro)** به شما امکان می‌دهد گفتار را به‌صورت کاملاً محلی در **۷۵ زبان** (با اولویت **فارسی `fa`**، **انگلیسی `en`** و دوزبانه **`en-fa`**) به متن تبدیل کنید، زیرنویس‌ها را با دقت کامل **RTL و نیم‌فاصله** ویرایش و استایل‌دهی کنید، با راهنمای محدوده امن (`Reels` / `Shorts` / `TikTok`) پیش‌نمایش ببینید و خروجی `.srt` / `.vtt` / `.ass` بگیرید یا مستقیم روی ویدیو حک کنید — **کاملاً آفلاین و بدون هیچ‌گونه آپلود.**

## امکانات کلیدی

- **ساختار ۱۰۰٪ پرتابل در تمام سیستم‌عامل‌ها (Windows / macOS / Linux):** تمام فایل‌ها (`settings.json`، `core/`، `models/`، `fonts/`، `logs/` و `projects/`) دقیقاً کنار فایل اجرایی نگهداری می‌شوند و هیچ چیزی در `%APPDATA%`، `~/Library/Application Support` یا `~/.config` ذخیره نمی‌شود.
- **تشخیص گفتار آفلاین (`tinyasr`):** نسخه vendored شده `dkaraush/tinyasr` (لایسنس `Apache-2.0`) به همراه `Silero VAD`، تشخیص خودکار زبان با `tinylid`، دیکد دو‌مرحله‌ای `beam=4` و **Context Biasing** برای برندها و اصطلاحات تخصصی.
- **رندر بی‌نقص فارسی / RTL:** حفظ نیم‌فاصله (`\u200c`)، تشخیص خودکار جهت هر خط (`RTL`/`LTR`)، ایزوله‌سازی کلمات انگلیسی و اعداد، و استفاده خودکار از روش جایگزین **PNG + `ffconcat` overlay** در صورتی که `FFmpeg` فاقد `libass` باشد.
- **فونت دلخواه:** فونت داخلی **Vazirmatn** (`Regular`، `SemiBold`، `Bold`) به‌همراه قابلیت افزودن/حذف فونت‌های دلخواه `.ttf`، `.otf` و `.woff2` با ثبت لحظه‌ای `FontFace` و بررسی پوشش گلیف‌های فارسی.
- **ویرایشگر و استایل‌دهی حرفه‌ای:**
  - Drag & Drop بومی برای رسانه، زیرنویس (`.srt` / `.vtt` / `.ass`) و فونت
  - تایم‌لاین موج صدا (FFmpeg) با کلیک برای پرش و کشیدن لبه‌های زمان‌بندی
  - تقسیم/ادغام، شیفت زمانی، **جستجو و جایگزینی (Find & Replace)** و **Undo/Redo**
  - پشتیبانی از **زیرنویس دوزبانه** (خط اصلی + خط دوم با استایل مستقل)
  - پیش‌تنظیم‌های Reels/Shorts/TikTok، راهنمای محدوده امن و انیمیشن‌های `Active Word Pill`، `Fade` و `Pop`
  - ذخیره پیش‌تنظیم‌های استایل دلخواه و ذخیره خودکار پروژه‌ها در `projects/`
- **صف دسته‌ای و کنترل کیفیت خروجی:** پردازش متوالی چند ویدیو، حالت‌های کیفیت (`بهترین`، `خوب`، `متوسط`، `دلخواه` بر اساس درصد/CRF/بیت‌ریت)، تخمین حجم فایل و محدودیت حجم هدف، و پشتیبانی از انکودرهای سخت‌افزاری (`nvenc`، `qsv`، `amf`، `videotoolbox`).
- **FFmpeg پرتابل و بررسی آپدیت:** دانلود خودکار `ffmpeg` و `ffprobe` در `core/` (ویندوز) و بررسی آپدیت FFmpeg، مدل‌های Hugging Face و `tinyasr` با نمایش سرعت دانلود (`MB/s`) و `ETA`.
- **رابط کاربری دوزبانه و لاگ زنده:** جابه‌جایی فوری بین **فارسی (RTL)** و **انگلیسی (LTR)** با ذخیره دائمی در `settings.json`، به‌همراه پنل زنده `Logs` متصل به `logs/tinysub.log`.

## شروع سریع (تمام سیستم‌عامل‌ها)

### Windows
1. اسکریپت **`Install-Windows.bat`** را اجرا کنید تا پکیج‌های فرانت‌اند (`pnpm`/`npm`) و Crateهای Rust دریافت شوند.
2. اسکریپت **`Build-Windows.bat`** را اجرا کنید تا فایل اجرایی مستقل در مسیر **`release\Kadro.exe`** ساخته شود.

### macOS
پیش‌نیازها: `Node.js`، `pnpm`، `Rust`، `Xcode Command Line Tools` و `ffmpeg` (مثلاً با Homebrew: `brew install ffmpeg`).
```bash
chmod +x Install-macOS.sh Build-macOS.sh
./Install-macOS.sh
./Build-macOS.sh
```
خروجی `.app` در مسیر `src-tauri/target/release/bundle/macos/Kadro.app` ساخته می‌شود و فایل‌های پرتابل کنار بسته `.app` ذخیره خواهند شد.

### Linux
پیش‌نیازها: `Node.js`، `pnpm`، `Rust`، `ffmpeg` و کتابخانه‌های توسعه WebKitGTK/Tauri (مثلاً در Ubuntu/Debian):
```bash
sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev ffmpeg
chmod +x Install-Linux.sh Build-Linux.sh
./Install-Linux.sh
./Build-Linux.sh
```
فایل اجرایی در مسیر `src-tauri/target/release/kadro` (و بسته‌ها در `src-tauri/target/release/bundle/`) ساخته می‌شود.

## دستورات توسعه

```powershell
# بررسی TypeScript و بیلد فرانت‌اند
pnpm.cmd build

# اجرای تست‌های واحد Rust
cargo test --manifest-path src-tauri/Cargo.toml

# بررسی سخت‌گیرانه clippy
cargo clippy --manifest-path src-tauri/Cargo.toml -p kadro --no-deps --all-targets -- -D warnings
```

## لایسنس و منابع شخص ثالث

پروژه **Kadro** با لایسنس **Apache-2.0** منتشر شده است. برای مشاهده جزئیات مجوزهای شخص ثالث (`tinyasr` Apache-2.0، Silero VAD MIT، فونت Vazirmatn SIL OFL 1.1 و FFmpeg) فایل [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) را ببینید.

</div>

---

# Kadro (English)

> **Offline-first, 100% portable multilingual video & audio media studio** powered by **Rust**, **Tauri v2**, **React**, and **`tinyasr`**.

Kadro lets you transcribe speech locally across 75 languages (with priority support for **Persian `fa`**, **English `en`**, and bilingual **`en-fa`**), edit and style subtitles with pixel-accurate RTL/LTR shaping, preview with safe-area guides, and export `.srt` / `.vtt` / `.ass` or burn subtitles directly onto video — **all offline, with zero uploads**.

## Key Features

- **100% Portable Layout (Windows / macOS / Linux):** Everything (`settings.json`, `core/`, `models/`, `fonts/`, `logs/`, `projects/`) lives right beside the executable. Nothing is written to `%APPDATA%`, `~/Library/Application Support`, or `~/.config`.
- **Offline Speech Recognition (`tinyasr`):** Vendored Apache-2.0 `dkaraush/tinyasr` with Silero VAD, `tinylid` auto language detection, `beam=4` full-context decoding, and **Context Biasing** for brand/domain terms.
- **Pixel-Accurate Persian RTL & Multilingual Rendering:** Preserves ZWNJ (`\u200c`), auto-detects per-cue RTL/LTR direction, isolates embedded Latin/number runs, and automatically uses a WebView **PNG + `ffconcat` overlay fallback** whenever FFmpeg lacks `libass`.
- **Custom Fonts:** Bundled **Vazirmatn** (`Regular`, `SemiBold`, `Bold`) plus one-click import/delete for custom `.ttf`, `.otf`, and `.woff2` fonts with live `FontFace` registration and Persian glyph checks.
- **Pro Editing & Styling:**
  - Native drag-and-drop for media, subtitles (`.srt`, `.vtt`, `.ass`), and fonts
  - FFmpeg-backed audio waveform timeline with click-to-seek and draggable cue edges
  - Split/merge, global time shift, **Find & Replace**, **Undo/Redo**
  - Dual-language subtitles (primary + secondary track)
  - Reels/Shorts/TikTok presets, safe-area guides, and animations (`Active Word Pill`, `Fade`, `Pop`)
  - Named custom style presets and auto-saved projects in `projects/`
- **Batch Queue & Output Controls:** Sequential multi-video processing, quality presets (`Best`, `Good`, `Medium`, `Custom` % / CRF / bitrate), target file-size limit & estimation, and optional hardware encoders (`nvenc`, `qsv`, `amf`, `videotoolbox`).
- **Portable FFmpeg & Auto Updates:** Downloads portable `ffmpeg` / `ffprobe` into `core/` (Windows) and checks for FFmpeg, Hugging Face model, and `tinyasr` updates after startup with download speed (`MB/s`) and `ETA`.
- **Bilingual UI & Live Logging:** Instant switch between **Persian (RTL)** and **English (LTR)** persisted in `settings.json`, plus a live collapsible `Logs` drawer backed by `logs/tinysub.log`.

## Quick Start (All Operating Systems)

### Windows
1. Run **`Install-Windows.bat`** to install frontend packages (`pnpm`/`npm`) and fetch Cargo crates.
2. Run **`Build-Windows.bat`** to build the standalone executable at **`release\Kadro.exe`**.

### macOS
Prerequisites: `Node.js`, `pnpm`, `Rust`, `Xcode Command Line Tools`, and `ffmpeg` (e.g. `brew install ffmpeg`).
```bash
chmod +x Install-macOS.sh Build-macOS.sh
./Install-macOS.sh
./Build-macOS.sh
```
The app bundle is generated at `src-tauri/target/release/bundle/macos/Kadro.app`, and portable data lives right beside the `.app` bundle.

### Linux
Prerequisites: `Node.js`, `pnpm`, `Rust`, `ffmpeg`, and WebKitGTK/Tauri dev packages (Ubuntu/Debian example):
```bash
sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev ffmpeg
chmod +x Install-Linux.sh Build-Linux.sh
./Install-Linux.sh
./Build-Linux.sh
```
The binary is built at `src-tauri/target/release/kadro` (and installers under `src-tauri/target/release/bundle/`).

## Development Commands

```powershell
# Frontend typecheck + build
pnpm.cmd build

# Rust unit tests
cargo test --manifest-path src-tauri/Cargo.toml

# Strict clippy check
cargo clippy --manifest-path src-tauri/Cargo.toml -p kadro --no-deps --all-targets -- -D warnings
```

## License & Notices

Kadro is licensed under **Apache-2.0**. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for third-party attributions (`tinyasr` Apache-2.0, Silero VAD MIT, Vazirmatn SIL OFL 1.1, FFmpeg).
