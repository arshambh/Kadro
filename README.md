<div dir="rtl">

# Kadro (کادرو)

**[فارسی](README.md) | [English](README.en.md)**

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
1. اسکریپت **`scripts\Install-Windows.bat`** را اجرا کنید تا پکیج‌های فرانت‌اند (`pnpm`/`npm`) و Crateهای Rust دریافت شوند.
2. اسکریپت **`scripts\Build-Windows.bat`** را اجرا کنید تا فایل اجرایی مستقل در مسیر **`release\Kadro.exe`** ساخته شود.

### macOS
پیش‌نیازها: `Node.js`، `pnpm`، `Rust`، `Xcode Command Line Tools` و `ffmpeg` (مثلاً با Homebrew: `brew install ffmpeg`).
```bash
chmod +x scripts/Install-macOS.sh scripts/Build-macOS.sh
./scripts/Install-macOS.sh
./scripts/Build-macOS.sh
```
خروجی `.app` در مسیر `src-tauri/target/release/bundle/macos/Kadro.app` ساخته می‌شود و فایل‌های پرتابل کنار بسته `.app` ذخیره خواهند شد.

### Linux
پیش‌نیازها: `Node.js`، `pnpm`، `Rust`، `ffmpeg` و کتابخانه‌های توسعه WebKitGTK/Tauri (مثلاً در Ubuntu/Debian):
```bash
sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev ffmpeg
chmod +x scripts/Install-Linux.sh scripts/Build-Linux.sh
./scripts/Install-Linux.sh
./scripts/Build-Linux.sh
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
