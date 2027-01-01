# نقشه راه توسعه چندپلتفرمی Kadro (`TODO.md`)

این سند مسیر دقیق و مرحله‌به‌مرحله برای اجرای **TinySub** روی:
1. **وب‌سایت ۱۰۰٪ سمت کاربر (Zero-Upload / Client-Side WASM)**
2. **اندروید (در کنار نسخه دسکتاپ Windows / macOS / Linux)**
3. **بهبودهای مشترک عملکرد، کیفیت و تجربه کاربری**

را بدون آسیب زدن به نسخه پرتابل فعلی (`release\Kadro.exe`) مشخص می‌کند.

---

## فاز ۰ — جداسازی لایه پلتفرم (پیش‌نیاز مشترک وب و اندروید)

هدف: فرانت‌اند React بتواند بدون وابستگی مستقیم به `invoke(...)` روی دسکتاپ، اندروید و وب اجرا شود.

- [ ] **ایجاد لایه آداپتور واحد در فرانت‌اند:** `src/platform/backend.ts`
  - تعریف اینترفیس `TinySubBackend`:
    - `getSettings()` / `saveSettings()`
    - `inspectMedia(fileOrPath)`
    - `extractWaveform(fileOrPath)`
    - `transcribe(input, options, onProgress)`
    - `renderVideo(input, cues, style, quality, onProgress)`
    - `listModels()` / `downloadModel()` / `deleteModel()`
    - `listFonts()` / `importFont()` / `deleteFont()`
    - `saveProject()` / `listProjects()` / `loadProject()` / `deleteProject()`
    - `exportSubtitle()` / `importSubtitle()`
    - `log()` / `getLogs()` / `clearLogs()`
- [ ] **پیاده‌سازی دسکتاپ:** `src/platform/tauriBackend.ts`
  - انتقال تمام فراخوانی‌های فعلی `invoke(...)` از `src/App.tsx` به این فایل (بدون تغییر رفتار نسخه دسکتاپ).
- [ ] **انتخاب خودکار آداپتور در `src/platform/index.ts`:**
  - اگر `window.__TAURI_INTERNALS__` موجود بود ← `tauriBackend`
  - در غیر این صورت ← `webBackend`
- [ ] **پشتیبان‌گیری از وضعیت فعلی و پاس شدن چک‌ها:**
  - `pnpm.cmd build`
  - `cargo test --manifest-path src-tauri/Cargo.toml`
  - `cargo clippy --manifest-path src-tauri/Cargo.toml -p kadro --no-deps --all-targets -- -D warnings`

---

## فاز ۱ — نسخه وب ۱۰۰٪ کلاینت‌ساید (بدون آپلود ویدیو)

هدف: کاربر وارد سایت شود، ویدیو را از سیستم خود انتخاب کند و تمام مراحل (استخراج صدا، تشخیص گفتار، ویرایش، پیش‌نمایش و خروجی زیرنویس/ویدیو) داخل مرورگر انجام شود.

### ۱.۱. راه‌اندازی سرویس‌دهی WASM و هدرهای امنیتی
- [ ] ایجاد پوشه `public/wasm/` و کپی فایل‌های رسمی `tinyasr` از مخزن `dkaraush/tinyasr/web/`:
  - `tinyasr-mt-relaxed.wasm` (سریع‌ترین: چندتردی + Relaxed SIMD)
  - `tinyasr-mt.wasm` (چندتردی استاندارد)
  - `tinyasr-relaxed.wasm` (تک‌تردی + Relaxed SIMD)
  - `tinyasr.wasm` (fallback سازگار با همه مرورگرها)
- [ ] تنظیم هدرهای **`COOP` / `COEP`** روی سرور توسعه (`vite.config.ts`) و هاست نهایی (Cloudflare Pages / Nginx / Vercel):
  ```text
  Cross-Origin-Opener-Policy: same-origin
  Cross-Origin-Embedder-Policy: require-corp
  ```
- [ ] تشخیص خودکار قابلیت مرورگر در شروع (`SharedArrayBuffer` برای چندتردی + تست پشتیبانی WASM Relaxed SIMD).

### ۱.۲. ذخیره‌سازی محلی مدل‌ها و تنظیمات در مرورگر
- [ ] ایجاد `src/platform/webStorage.ts` با **OPFS (Origin Private File System)** و fallback به **IndexedDB**:
  - ذخیره فایل‌های بازشده مدل: `fa.tzf`، `en-fa.tzf`، `silero_vad.onnx`، `tinylid.bin`، `tinypar.tpar` و `manifest.json`.
  - ذخیره فونت‌های دلخواه کاربر (`.ttf` / `.otf` / `.woff2`) و بارگذاری با `FontFace`.
  - ذخیره `settings.json` و `projects/*.json` در `localStorage` / `IndexedDB`.
- [ ] نمایش میزان فضای مصرف‌شده و دکمه پاک‌سازی کش مدل‌ها در `ModelManager`.

### ۱.۳. موتور `tinyasr` روی Web Worker
- [ ] ایجاد `src/workers/asrWorker.ts`:
  - بارگذاری WASM متناسب با مرورگر کاربر داخل Worker (تا رابط کاربری هیچ‌وقت قفل نشود).
  - دریافت بافر صدای `Float32Array` (`16_000 Hz mono`).
  - اجرای `tinylid` در حالت `Auto`، سپس `Transcription` با `beam = 4` و `Context Biasing`.
  - ارسال رویداد پیشرفت (`0..100%`) و پشتیبانی از لغو (`AbortController` / `worker.terminate()`).
- [ ] پیاده‌سازی قطعه‌بندی زیرنویس (معادل `subtitle.rs`) در TypeScript (`src/utils/subtitleWeb.ts`) یا کامپایل بخش pure از `subtitle.rs` به WASM (`wasm-bindgen`).

### ۱.۴. پردازش صدا و ویدیو بدون سرور
- [ ] **استخراج صدای `16 kHz mono f32`:**
  - روش اول (فوق‌سریع و بدون دانلود اضافه): `AudioContext` + `OfflineAudioContext` بومی مرورگر (`decodeAudioData` → resample به `16000`).
  - روش جایگزین (برای فرمت‌های غیرپشتیبانی‌شده مثل MKV/AVI): `ffmpeg.wasm`.
- [ ] **موج صدا (`WaveformTimeline`):** محاسبه peakها مستقیم از `Float32Array` استخراج‌شده در مرورگر.
- [ ] **خروجی زیرنویس (`.srt` / `.vtt` / `.ass`):** تولید مستقیم در حافظه و دانلود با `Blob` + `URL.createObjectURL`.
- [ ] **رندر ویدیوی هاردساب بدون آپلود:**
  - استفاده از `OverlayRasterizer.ts` موجود برای ساخت استریپ‌های PNG شفاف با چسبیدگی کامل حروف فارسی و RTL.
  - ترکیب با ویدیو از طریق **`ffmpeg.wasm`** (`@ffmpeg/ffmpeg` با `overlay` و `libx264`).
  - ارائه هشدار واضح برای ویدیوهای طولانی / 4K در مرورگر (پیشنهاد استفاده از نسخه دسکتاپ `Kadro.exe`).
- [ ] **ایجاد `src/platform/webBackend.ts`** و اتصال تمام بخش‌های بالا به اینترفیس `TinySubBackend`.

### ۱.۵. بهینه‌سازی PWA و کار آفلاین
- [ ] افزودن `manifest.webmanifest` و **Service Worker** (کش کردن `index.html`، JS/CSS، فونت‌های `Vazirmatn` و فایل‌های WASM).
- [ ] امکان نصب سایت روی دسکتاپ و موبایل به‌عنوان **PWA** و کار کاملاً آفلاین پس از یک‌بار دانلود مدل.

---

## فاز ۲ — پورت اندروید (در کنار نسخه دسکتاپ)

هدف: ساخت فایل `APK` / `AAB` با همان کد پایه Tauri v2 و React، بدون شکستن حالت پرتابل دسکتاپ.

### ۲.۱. آماده‌سازی مسیرها و شرط‌های سیستم‌عامل در Rust
- [ ] به‌روزرسانی `src-tauri/src/paths.rs`:
  - `#[cfg(not(target_os = "android"))]`: حفظ دقیق ساختار ۱۰۰٪ پرتابل کنار فایل اجرایی (`<app_root>/`).
  - `#[cfg(target_os = "android")]`: استفاده از `app.path().app_data_dir()` (چون سیستم فایل APK فقط‌خواندنی است).
- [ ] مخفی‌سازی یا جایگزینی قابلیت‌های مختص دسکتاپ روی اندروید:
  - `open_folder_in_explorer` → غیرفعال روی اندروید یا جایگزین با `Share` Intent.
  - دانلود `GyanD/codexffmpeg` مخصوص Windows → غیرفعال روی اندروید.

### ۲.۲. آداپتور رسانه اندروید (جایگزین `ffmpeg.exe`)
- [ ] تعریف trait `MediaBackend` در Rust (`inspect`, `extract_audio_16k`, `extract_waveform`, `render_subtitles`).
- [ ] انتخاب پیاده‌سازی اندروید (یکی از دو روش):
  - **روش پیشنهادی (حجم کم + سریع):** نوشتن یک پلاگین کوچک Kotlin در Tauri v2 با `MediaExtractor` + `MediaCodec` + `MediaMuxer` برای استخراج صدای `16kHz` و ترکیب استریپ‌های PNG.
  - **روش سازگار با FFmpeg:** قرار دادن کتابخانه کامپایل‌شده `ffmpeg` برای `arm64-v8a` داخل پروژه اندروید (حجم APK حدود ۳۰–۵۰ مگابایت بیشتر می‌شود).
- [ ] اتصال ذخیره خروجی ویدیو و زیرنویس به **Android MediaStore / Storage Access Framework (SAF)** و منوی اشتراک‌گذاری (`Share`).

### ۲.۳. راه‌اندازی پروژه اندروید Tauri v2
- [ ] نصب Android Studio، Android SDK و NDK روی سیستم توسعه.
- [ ] افزودن هدف Rust:
  ```powershell
  rustup target add aarch64-linux-android armv7-linux-androideabi
  ```
- [ ] ایجاد اسکلت اندروید:
  ```powershell
  pnpm.cmd tauri android init
  ```
- [ ] تست اجرا و ساخت APK:
  ```powershell
  pnpm.cmd tauri android dev
  pnpm.cmd tauri android build
  ```

---

## فاز ۳ — رابط کاربری واکنش‌گرا (Responsive) برای موبایل و وب

- [ ] افزودن breakpoint برای عرض کمتر از `900px` در `src/styles.css`:
  - تبدیل چیدمان ۳ ستونه دسکتاپ به **تب‌های پایین صفحه**: `پیش‌نمایش` | `زیرنویس` | `استایل` | `مدل‌ها`
- [ ] بزرگ‌تر کردن ناحیه لمسی دکمه‌ها و اسلایدرها برای صفحات لمسی.
- [ ] بهبود نمایش `WaveformTimeline` با پشتیبانی از رویدادهای لمسی (`PointerEvent` / `touch-action: none`).
- [ ] نمایش نشانگر **حالت اجرا** (دسکتاپ پرتابل / وب آفلاین / اندروید) در پنجره تنظیمات و لاگ‌ها.

---

## فاز ۴ — بهبودهای پیشنهادی برای کل پروژه

- [ ] **سرعت و کیفیت بیلد:**
  - تغییر `bundle.identifier` در `src-tauri/tauri.conf.json` از `com.tinysub.app` به `com.tinysub.studio` برای رفع هشدار macOS.
  - افزودن یک پروفایل `release-fast` در `Cargo.toml` برای تست‌های سریع و نگه داشتن `release` اصلی فقط برای بیلد نهایی.
- [ ] **بهبود موتور `tinyasr` و مدل‌ها:**
  - اضافه کردن دکمه **دانلود خودکار نسخه دوزبانه `en-fa.tzf.gz`** برای ویدیوهای فارسی-انگلیسی.
  - اضافه کردن تست بنچمارک زمان رونویسی (`RTF`) و ثبت در `LogPanel`.
  - نمایش هشدار و پیشنهاد انتقال در صورت قرارگیری فایل در پوشه‌های کند یا محدود از نظر دسترسی.
- [ ] **بهبود تست و CI:**
  - افزودن یک GitHub Actions workflow (`.github/workflows/ci.yml`) برای اجرای خودکار `pnpm build`، `cargo test` و `cargo clippy -- -D warnings` روی Windows/Linux/macOS.
  - افزودن تست‌های واحد فرانت‌اند (`vitest`) برای `OverlayRasterizer`، `fontRegistry` و آداپتورهای وب.
- [ ] **حریم خصوصی و امنیت:**
  - نمایش واضح پیام «تمام پردازش‌ها روی دستگاه شما انجام می‌شود؛ هیچ ویدیویی آپلود نمی‌شود» در نسخه وب.
  - اضافه کردن `SHA-256` verification اختیاری برای فایل‌های مدل دانلودشده با استفاده از فیلد `lfs.oid` برگشتی از Hugging Face API.
- [ ] **امکانات تولید محتوای حرفه‌ای:**
  - تولید **توضیحات / کپشن و خلاصه متن** (TXT / Markdown) از روی زیرنویس‌ها.
  - خروجی **زمان‌بندی‌شده چپترهای یوتیوب** (با تشخیص مکث‌های طولانی).
  - پشتیبانی از **قفل کردن نسبت تصویر** (`9:16` / `16:9` / `1:1`) با برش یا پس‌زمینه بلور هنگام رندر.

---

## ترتیب پیشنهادی اجرا

1. **فاز ۰** (جداسازی `src/platform/backend.ts` بدون تغییر رفتار دسکتاپ)
2. **فاز ۳** (طراحی Responsive موبایل — هم‌زمان هم برای وب و هم اندروید مفید است)
3. **فاز ۱** (راه‌اندازی نسخه وب ۱۰۰٪ کلاینت‌ساید با `tinyasr.wasm` + `OPFS` + `ffmpeg.wasm`)
4. **فاز ۲** (پورت اندروید با `tauri android init`)
5. **فاز ۴** (بهبودهای تکمیلی، CI و تست‌های خودکار)
