export type UiLanguage = "fa" | "en";

export interface Translations {
  appTitle: string;
  ffmpegOk: string;
  ffmpegMissing: string;
  pngOverlayRtl: string;
  libassBadge: string;
  open: string;
  transcribe: string;
  models: string;
  updates: string;
  logs: string;
  dismiss: string;
  close: string;
  cancel: string;
  preview: string;
  subtitles: string;
  autoWrap: string;
  styleAndExport: string;
  renderVideo: string;
  mode: string;
  hardsubAuto: string;
  hardsubPngRtl: string;
  softsubCopy: string;
  encoder: string;
  softwareX264: string;
  outputQuality: string;
  qualityBest: string;
  qualityGood: string;
  qualityMedium: string;
  qualityCustom: string;
  customModeLabel: string;
  customModePercent: string;
  customModeCrf: string;
  customModeBitrate: string;
  qualityPercentLabel: string;
  crfHintLowerBetter: string;
  bitrateLabel: string;
  renderBtn: string;
  langLabel: string;
  dropTitle: string;
  dropDesc: string;
  browseMedia: string;
  addCue: string;
  noCuesHint: string;
  shiftEarlierTitle: string;
  shiftLaterTitle: string;
  toggleDirTitle: string;
  splitCueTitle: string;
  mergeCueTitle: string;
  deleteCueTitle: string;
  jumpCueTitle: string;
  offsetMsTitle: string;
  stylePreset: string;
  presetReelsPill: string;
  presetClassicOutline: string;
  presetKaraoke: string;
  presetCustom: string;
  typographyDir: string;
  font: string;
  direction: string;
  dirAuto: string;
  dirRtl: string;
  dirLtr: string;
  fontSizeAt1080: string;
  weight: string;
  weightRegular: string;
  weightSemiBold: string;
  weightBold: string;
  colorsAndPill: string;
  textColor: string;
  karaokeAccent: string;
  pillBackground: string;
  pillOpacity: string;
  cornerRadius: string;
  outlineWidth: string;
  positionSafeArea: string;
  verticalPosY: string;
  safeAreaGuide: string;
  safeAreaOff: string;
  dropShadow: string;
  karaokeHighlight: string;
  outputOptions: string;
  forcePngFallback: string;
  rtlMarksSrt: string;
  audioOnlyFile: string;
  duration: string;
  audioOnlyHint: string;
  previewLoading: string;
  grabFrameTitle: string;
  modelManagerTitle: string;
  ffmpegSectionTitle: string;
  ffmpegReady: string;
  ffmpegMissingLabel: string;
  libassAvailable: string;
  pngFallbackActive: string;
  ffmpegNotFoundHint: string;
  customFfmpegPlaceholder: string;
  savePath: string;
  recheck: string;
  downloadPortableFfmpeg: string;
  modelsDirLabel: string;
  filterLanguages: string;
  groupCore: string;
  groupFa: string;
  groupEn: string;
  groupOther: string;
  installed: string;
  download: string;
  deleteBtn: string;
  downloadMiB: string;
  unpackedMiB: string;
  activityLogs: string;
  filterLogs: string;
  autoScroll: string;
  copy: string;
  copied: string;
  clear: string;
  noLogsMatch: string;
  updatesTitle: string;
  updatesBannerTitle: string;
  updatesBannerAction: string;
  checkingUpdates: string;
  allUpToDate: string;
  ffmpegUpdateHeading: string;
  coreDirLabel: string;
  coreInstalled: string;
  coreMissing: string;
  latestLabel: string;
  downloadFfmpegNow: string;
  updateFfmpegNow: string;
  modelsUpdateHeading: string;
  requiredLabel: string;
  updateAvailableLabel: string;
  upToDateLabel: string;
  updateBtn: string;
  tinyasrHeading: string;
  tinyasrCurrent: string;
  tinyasrLatest: string;
  tinyasrRebuildNote: string;
  recheckUpdates: string;
  transcribedMsg: (count: number, lang: string) => string;
  exportedMsg: (fmt: string, path: string) => string;
  renderedMsg: (strategy: string, encoder: string, path: string) => string;
  downloadedMsg: (name: string) => string;
  ffmpegInstalledMsg: (tag: string) => string;
  startingTranscribe: string;
  rasterizingStrips: string;
  restartNow: string;
  tinyasrUpdatedMsg: (tag: string) => string;
  langToggleText: string;

  // Portable Storage & Read-Only Warning
  portableStorageTitle: string;
  folderAppRoot: string;
  folderCore: string;
  folderModels: string;
  folderFonts: string;
  folderLogs: string;
  folderProjects: string;
  openFolder: string;
  openFontsFolder: string;
  openLogsFolder: string;
  openProjectsFolder: string;
  writableStatus: string;
  readOnlyStatus: string;
  readOnlyBanner: string;
  legacyMigratedMsg: (settingsCopied: boolean, modelCount: number) => string;

  // Custom Fonts & Glyph Warning
  addFont: string;
  deleteFont: string;
  bundledFontTag: string;
  customFontTag: string;
  missingPersianGlyphsWarning: string;
  fontImportedMsg: (family: string) => string;
  fontDeletedMsg: (fileName: string) => string;

  // Pre-Transcription Modal
  preTranscribeTitle: string;
  preTranscribeDesc: string;
  downloadAndContinue: string;
  downloadingRequiredFiles: string;

  // Drag & Drop Overlay
  dropOverlayTitle: string;
  dropOverlayDesc: string;
  dropOverlayBatchHint: string;

  // Context Biasing, Find & Replace, Undo / Redo
  contextBiasingLabel: string;
  contextBiasingPlaceholder: string;
  contextBiasingHint: string;
  findReplaceBtn: string;
  findPlaceholder: string;
  replacePlaceholder: string;
  caseSensitive: string;
  matchOfTotal: (current: number, total: number) => string;
  noMatches: string;
  findNext: string;
  replaceOne: string;
  replaceAll: string;
  undoBtn: string;
  redoBtn: string;

  // Subtitle Import, Projects & Custom Style Presets
  importSubtitles: string;
  importedSubtitlesMsg: (count: number, fileName: string) => string;
  projectsBtn: string;
  projectsTitle: string;
  openProject: string;
  deleteProject: string;
  autoSavedBadge: string;
  subtitleOnlyBadge: string;
  noProjectsHint: string;
  cueCountLabel: (count: number) => string;
  customPresetsHeading: string;
  savePresetBtn: string;
  presetNamePlaceholder: string;
  deletePresetTitle: string;

  // Audio Waveform Timeline
  waveformTitle: string;
  extractingWaveform: string;
  waveformZoom: string;
  waveformHint: string;

  // Animations
  animationLabel: string;
  animNone: string;
  animActiveWordPill: string;
  animFade: string;
  animPop: string;

  // Batch Queue
  batchQueueBtn: string;
  batchQueueTitle: string;
  batchAddVideos: string;
  batchOutputFolder: string;
  batchSameAsSource: string;
  batchBrowseFolder: string;
  batchActionMode: string;
  batchActionRender: string;
  batchActionSrt: string;
  batchStart: string;
  batchCancelPending: string;
  batchClearCompleted: string;
  batchEmptyHint: string;
  batchStatusPending: string;
  batchStatusInspecting: string;
  batchStatusTranscribing: string;
  batchStatusRasterizing: string;
  batchStatusRendering: string;
  batchStatusDone: string;
  batchStatusError: string;
  batchStatusCancelled: string;
  batchProgressSummary: (done: number, total: number, failed: number) => string;

  // Output Size Estimation, Target Size, Download Speed & ETA
  estSizeLabel: string;
  qualityTargetSize: string;
  targetSizeLabel: string;
  presetTelegram50: string;
  presetInstagram100: string;
  presetWhatsapp16: string;
  presetCustomMb: string;
  belowAudioFloorWarning: string;
  speedMbpsFormat: (mbps: number) => string;
  etaFormat: (etaText: string) => string;

  // Dual-Language Subtitles
  dualLangHeading: string;
  enableDualLang: string;
  secondaryLineLabel: string;
  secondaryLinePlaceholder: string;
  importSecondaryTrack: string;
  importedSecondaryMsg: (count: number, fileName: string) => string;
  secondaryFont: string;
  secondarySize: string;
  secondaryColor: string;
  secondaryOutline: string;
  secondaryDirection: string;
  dualLangGap: string;
}

const en: Translations = {
  appTitle: "Kadro",
  ffmpegOk: "FFmpeg OK",
  ffmpegMissing: "FFmpeg Missing",
  pngOverlayRtl: "PNG Overlay RTL",
  libassBadge: "libass",
  open: "Open",
  transcribe: "Transcribe",
  models: "Models",
  updates: "Updates",
  logs: "Logs",
  dismiss: "Dismiss",
  close: "Close",
  cancel: "Cancel",
  preview: "Preview",
  subtitles: "Subtitles",
  autoWrap: "Auto-Wrap",
  styleAndExport: "Style & Export",
  renderVideo: "Render Video",
  mode: "Mode",
  hardsubAuto: "Hardsub (Auto)",
  hardsubPngRtl: "Hardsub (PNG RTL)",
  softsubCopy: "Softsub (Fast copy)",
  encoder: "Encoder",
  softwareX264: "Software (libx264)",
  outputQuality: "Output Quality",
  qualityBest: "Best Quality (CRF 16)",
  qualityGood: "Good Quality (CRF 19)",
  qualityMedium: "Medium (CRF 24)",
  qualityCustom: "Custom",
  customModeLabel: "Control",
  customModePercent: "Percent %",
  customModeCrf: "CRF",
  customModeBitrate: "Bitrate",
  qualityPercentLabel: "Quality",
  crfHintLowerBetter: "CRF (lower = sharper)",
  bitrateLabel: "Bitrate (kbps)",
  renderBtn: "Render Subtitled Video",
  langLabel: "Lang",
  dropTitle: "Select a Video or Audio File",
  dropDesc:
    "Supports MP4, MKV, MOV, WebM, AVI, MP3, WAV, M4A, FLAC, and OGG. Everything runs locally on your device.",
  browseMedia: "Browse Media File",
  addCue: "Add Cue",
  noCuesHint: "No subtitles yet. Select a media file and click Transcribe, or add cues manually.",
  shiftEarlierTitle: "Shift all subtitles earlier",
  shiftLaterTitle: "Shift all subtitles later",
  toggleDirTitle: "Toggle RTL / LTR direction for this cue",
  splitCueTitle: "Split cue in half",
  mergeCueTitle: "Merge with next cue",
  deleteCueTitle: "Delete cue",
  jumpCueTitle: "Jump preview to this cue",
  offsetMsTitle: "Offset in milliseconds",
  stylePreset: "Style Preset",
  presetReelsPill: "Reels Pill",
  presetClassicOutline: "Classic Outline",
  presetKaraoke: "Karaoke",
  presetCustom: "Custom",
  typographyDir: "Typography & Direction",
  font: "Font",
  direction: "Direction",
  dirAuto: "Auto (per cue)",
  dirRtl: "Force RTL",
  dirLtr: "Force LTR",
  fontSizeAt1080: "Font Size (at 1080w)",
  weight: "Weight",
  weightRegular: "Regular (400)",
  weightSemiBold: "SemiBold (600)",
  weightBold: "Bold (700)",
  colorsAndPill: "Colors & Pill",
  textColor: "Text Color",
  karaokeAccent: "Karaoke Accent",
  pillBackground: "Pill Background",
  pillOpacity: "Pill Opacity",
  cornerRadius: "Corner Radius",
  outlineWidth: "Outline Width",
  positionSafeArea: "Position & Safe Area",
  verticalPosY: "Vertical Position (Y)",
  safeAreaGuide: "Safe-Area Guide",
  safeAreaOff: "Off",
  dropShadow: "Drop Shadow",
  karaokeHighlight: "Karaoke Word Highlight",
  outputOptions: "Output Options",
  forcePngFallback: "Force PNG Overlay Fallback",
  rtlMarksSrt: "RTL Marks in .SRT Export",
  audioOnlyFile: "Audio-only File",
  duration: "Duration",
  audioOnlyHint: "Export to .SRT, .VTT, or .ASS after transcription.",
  previewLoading: "Preview frame loading...",
  grabFrameTitle: "Grab FFmpeg preview frame at current timestamp",
  modelManagerTitle: "Model Manager & FFmpeg Status",
  ffmpegSectionTitle: "FFmpeg & Rendering Backend",
  ffmpegReady: "FFmpeg Ready",
  ffmpegMissingLabel: "FFmpeg Missing",
  libassAvailable: "libass Available",
  pngFallbackActive: "PNG Overlay Fallback Active",
  ffmpegNotFoundHint:
    "Not found on PATH or standard locations. Download portable FFmpeg below or set a custom path.",
  customFfmpegPlaceholder: "Optional custom path to ffmpeg binary...",
  savePath: "Save Path",
  recheck: "Recheck",
  downloadPortableFfmpeg: "Download FFmpeg into core/",
  modelsDirLabel: "Models dir",
  filterLanguages: "Filter languages...",
  groupCore: "Core Helpers (Required / Recommended)",
  groupFa: "Priority 1 — Persian (fa) & Bilingual (en-fa)",
  groupEn: "Priority 2 — English (en) Packs",
  groupOther: "All Other Languages (75 languages total)",
  installed: "Installed",
  download: "Download",
  deleteBtn: "Delete",
  downloadMiB: "MiB download",
  unpackedMiB: "MiB unpacked",
  activityLogs: "Activity Logs",
  filterLogs: "Filter logs...",
  autoScroll: "Auto-scroll",
  copy: "Copy",
  copied: "Copied",
  clear: "Clear",
  noLogsMatch: "No log entries matching the current filter.",
  updatesTitle: "Update Center — FFmpeg, Models & tinyasr",
  updatesBannerTitle: "Updates or required components are available.",
  updatesBannerAction: "Review & Download",
  checkingUpdates: "Checking for updates...",
  allUpToDate: "Everything is up to date.",
  ffmpegUpdateHeading: "Portable FFmpeg & FFprobe (core/)",
  coreDirLabel: "Folder",
  coreInstalled: "Installed version",
  coreMissing: "Not installed beside the app (core/)",
  latestLabel: "Latest",
  downloadFfmpegNow: "Download FFmpeg & FFprobe",
  updateFfmpegNow: "Update FFmpeg",
  modelsUpdateHeading: "Offline Speech Models",
  requiredLabel: "Required",
  updateAvailableLabel: "Update Available",
  upToDateLabel: "Up to date",
  updateBtn: "Update",
  tinyasrHeading: "tinyasr Speech Engine",
  tinyasrCurrent: "Current commit",
  tinyasrLatest: "Latest commit",
  tinyasrRebuildNote:
    "A newer tinyasr commit is available on GitHub. Since tinyasr is compiled into the Rust binary, update src-tauri/vendor/tinyasr and rebuild to apply it.",
  recheckUpdates: "Check Again",
  transcribedMsg: (count, lang) => `Transcribed ${count} cues (${lang}). Review & edit before rendering.`,
  exportedMsg: (fmt, path) => `Exported ${fmt} to ${path}`,
  renderedMsg: (strategy, encoder, path) => `Rendered (${strategy} / ${encoder}, verified): ${path}`,
  downloadedMsg: (name) => `Downloaded ${name}`,
  ffmpegInstalledMsg: (tag) => `FFmpeg & FFprobe ${tag} installed in core/ folder.`,
  startingTranscribe: "Starting transcription...",
  rasterizingStrips: "Rasterizing subtitle PNG strips (WebView shaping)...",
  restartNow: "Restart Now",
  tinyasrUpdatedMsg: (tag) => `tinyasr (${tag}) updated in core/. Restart Kadro to apply the new engine.`,
  langToggleText: "فارسی",

  portableStorageTitle: "Portable Storage Paths",
  folderAppRoot: "App Root",
  folderCore: "Core (FFmpeg)",
  folderModels: "Models",
  folderFonts: "Fonts",
  folderLogs: "Logs",
  folderProjects: "Projects",
  openFolder: "Open Folder",
  openFontsFolder: "Open Fonts Folder",
  openLogsFolder: "Open Logs Folder",
  openProjectsFolder: "Open Projects Folder",
  writableStatus: "Writable",
  readOnlyStatus: "Read-Only",
  readOnlyBanner:
    "Warning: The application folder is read-only. Settings, models, logs, and projects cannot be saved here. Please move the TinySub folder to a writable location (e.g., Desktop or Documents).",
  legacyMigratedMsg: (settingsCopied, modelCount) =>
    `Migrated legacy data into portable app folder (${settingsCopied ? "settings.json + " : ""}${modelCount} model file(s)).`,

  addFont: "Add Font",
  deleteFont: "Delete Font",
  bundledFontTag: "Bundled",
  customFontTag: "Custom",
  missingPersianGlyphsWarning:
    "This font lacks Persian/Arabic glyphs. Vazirmatn will be used automatically as fallback for Persian text.",
  fontImportedMsg: (family) => `Imported font "${family}" into fonts/ folder.`,
  fontDeletedMsg: (fileName) => `Deleted custom font ${fileName}.`,

  preTranscribeTitle: "Required Speech Models Missing",
  preTranscribeDesc:
    "The following required model files are not installed yet. Download them now to continue transcription:",
  downloadAndContinue: "Download & Continue",
  downloadingRequiredFiles: "Downloading required model files...",

  dropOverlayTitle: "Drop Files Here",
  dropOverlayDesc:
    "Drop a video/audio file (.mp4, .mkv, .mp3...), subtitle (.srt, .vtt, .ass), or custom font (.ttf, .otf, .woff2).",
  dropOverlayBatchHint: "Drop 2 or more videos to add them directly to the Batch Queue.",

  contextBiasingLabel: "Context Terms",
  contextBiasingPlaceholder: "e.g. HelmX, Antigravity, TinySub",
  contextBiasingHint: "Comma-separated names or terms to boost ASR recognition accuracy.",
  findReplaceBtn: "Find & Replace",
  findPlaceholder: "Find...",
  replacePlaceholder: "Replace with...",
  caseSensitive: "Case sensitive",
  matchOfTotal: (current, total) => `Match ${current} of ${total}`,
  noMatches: "0 matches",
  findNext: "Next",
  replaceOne: "Replace",
  replaceAll: "Replace All",
  undoBtn: "Undo",
  redoBtn: "Redo",

  importSubtitles: "Import .SRT/.VTT/.ASS",
  importedSubtitlesMsg: (count, fileName) => `Imported ${count} cues from ${fileName}.`,
  projectsBtn: "Projects",
  projectsTitle: "Saved Projects",
  openProject: "Open",
  deleteProject: "Delete",
  autoSavedBadge: "Auto-saved",
  subtitleOnlyBadge: "Subtitle-only",
  noProjectsHint: "No saved projects yet. Projects auto-save automatically as you edit.",
  cueCountLabel: (count) => `${count} cues`,
  customPresetsHeading: "Custom Style Presets",
  savePresetBtn: "Save Preset",
  presetNamePlaceholder: "Preset name...",
  deletePresetTitle: "Delete custom preset",

  waveformTitle: "Audio Waveform Timeline",
  extractingWaveform: "Extracting waveform...",
  waveformZoom: "Zoom",
  waveformHint: "Click to seek · Drag cue edges to adjust timing",

  animationLabel: "Animation",
  animNone: "None",
  animActiveWordPill: "Active Word Pill",
  animFade: "Fade",
  animPop: "Pop",

  batchQueueBtn: "Batch Queue",
  batchQueueTitle: "Batch Processing Queue",
  batchAddVideos: "Add Videos",
  batchOutputFolder: "Output Folder",
  batchSameAsSource: "Same folder as source",
  batchBrowseFolder: "Choose Folder",
  batchActionMode: "Action",
  batchActionRender: "Transcribe & Burn Video",
  batchActionSrt: "Transcribe & Export .SRT",
  batchStart: "Start Batch",
  batchCancelPending: "Cancel Pending",
  batchClearCompleted: "Clear Completed",
  batchEmptyHint:
    "Add or drop multiple videos here to transcribe and process them sequentially using your active style and quality settings.",
  batchStatusPending: "Pending",
  batchStatusInspecting: "Inspecting",
  batchStatusTranscribing: "Transcribing",
  batchStatusRasterizing: "Rasterizing",
  batchStatusRendering: "Rendering",
  batchStatusDone: "Done",
  batchStatusError: "Error",
  batchStatusCancelled: "Cancelled",
  batchProgressSummary: (done, total, failed) =>
    `${done}/${total} completed${failed > 0 ? ` (${failed} failed)` : ""}`,

  estSizeLabel: "Est. Size",
  qualityTargetSize: "Target Size Limit",
  targetSizeLabel: "Target Size (MB)",
  presetTelegram50: "Telegram 50 MB",
  presetInstagram100: "Instagram 100 MB",
  presetWhatsapp16: "WhatsApp 16 MB",
  presetCustomMb: "Custom MB",
  belowAudioFloorWarning:
    "Target size is below the audio + minimum video bitrate floor; output may exceed target.",
  speedMbpsFormat: (mbps) => `${mbps.toFixed(2)} MB/s`,
  etaFormat: (etaText) => `ETA ${etaText}`,

  dualLangHeading: "Dual-Language Subtitles",
  enableDualLang: "Enable Dual-Language",
  secondaryLineLabel: "Secondary Line",
  secondaryLinePlaceholder: "Secondary language line / translation...",
  importSecondaryTrack: "Import Secondary Track",
  importedSecondaryMsg: (count, fileName) =>
    `Aligned ${count} secondary subtitle cues from ${fileName}.`,
  secondaryFont: "Secondary Font",
  secondarySize: "Secondary Size",
  secondaryColor: "Secondary Color",
  secondaryOutline: "Secondary Outline",
  secondaryDirection: "Secondary Direction",
  dualLangGap: "Line Gap",
};

const fa: Translations = {
  appTitle: "Kadro",
  ffmpegOk: "FFmpeg آماده",
  ffmpegMissing: "FFmpeg یافت نشد",
  pngOverlayRtl: "PNG Overlay فارسی",
  libassBadge: "libass",
  open: "باز کردن فایل",
  transcribe: "تبدیل به زیرنویس",
  models: "مدل‌ها",
  updates: "آپدیت‌ها",
  logs: "لاگ‌ها",
  dismiss: "بستن",
  close: "بستن",
  cancel: "لغو",
  preview: "پیش‌نمایش",
  subtitles: "زیرنویس‌ها",
  autoWrap: "چیدمان خودکار",
  styleAndExport: "استایل و خروجی",
  renderVideo: "رندر ویدیو",
  mode: "حالت خروجی",
  hardsubAuto: "هاردساب (خودکار)",
  hardsubPngRtl: "هاردساب (PNG فارسی)",
  softsubCopy: "سافت‌ساب (سریع، بدون افت)",
  encoder: "انکودر",
  softwareX264: "نرم‌افزاری (libx264)",
  outputQuality: "کیفیت خروجی",
  qualityBest: "بهترین کیفیت (CRF 16)",
  qualityGood: "کیفیت خوب (CRF 19)",
  qualityMedium: "متوسط (CRF 24)",
  qualityCustom: "دلخواه",
  customModeLabel: "روش تنظیم",
  customModePercent: "درصد %",
  customModeCrf: "CRF",
  customModeBitrate: "بیت‌ریت",
  qualityPercentLabel: "درصد کیفیت",
  crfHintLowerBetter: "CRF (کمتر = باکیفیت‌تر)",
  bitrateLabel: "بیت‌ریت (kbps)",
  renderBtn: "رندر ویدیو با زیرنویس",
  langLabel: "زبان",
  dropTitle: "یک فایل ویدیو یا صدا انتخاب کنید",
  dropDesc:
    "پشتیبانی از MP4, MKV, MOV, WebM, AVI, MP3, WAV, M4A, FLAC و OGG. تمام پردازش‌ها به‌صورت آفلاین روی سیستم شما انجام می‌شود.",
  browseMedia: "انتخاب فایل رسانه",
  addCue: "افزودن خط",
  noCuesHint: "هنوز زیرنویسی وجود ندارد. یک فایل انتخاب کنید و «تبدیل به زیرنویس» را بزنید یا دستی اضافه کنید.",
  shiftEarlierTitle: "جلو کشیدن همه زیرنویس‌ها",
  shiftLaterTitle: "عقب بردن همه زیرنویس‌ها",
  toggleDirTitle: "تغییر جهت RTL / LTR برای این خط",
  splitCueTitle: "تقسیم زیرنویس به دو بخش",
  mergeCueTitle: "ادغام با خط بعدی",
  deleteCueTitle: "حذف این خط",
  jumpCueTitle: "پرش پیش‌نمایش به این زمان",
  offsetMsTitle: "جابه‌جایی بر حسب میلی‌ثانیه",
  stylePreset: "پیش‌تنظیم استایل",
  presetReelsPill: "کادر Reels",
  presetClassicOutline: "دورخط کلاسیک",
  presetKaraoke: "کارائوکه",
  presetCustom: "سفارشی",
  typographyDir: "تایپوگرافی و جهت",
  font: "فونت",
  direction: "جهت متن",
  dirAuto: "خودکار (هر خط)",
  dirRtl: "اجبار راست‌به‌چپ",
  dirLtr: "اجبار چپ‌به‌راست",
  fontSizeAt1080: "اندازه فونت (در عرض 1080)",
  weight: "ضخامت فونت",
  weightRegular: "معمولی (400)",
  weightSemiBold: "نیمه‌ضخیم (600)",
  weightBold: "ضخیم (700)",
  colorsAndPill: "رنگ‌ها و کادر",
  textColor: "رنگ متن",
  karaokeAccent: "رنگ هایلایت کارائوکه",
  pillBackground: "رنگ پس‌زمینه کادر",
  pillOpacity: "شفافیت کادر",
  cornerRadius: "گردی گوشه‌ها",
  outlineWidth: "ضخامت دورخط",
  positionSafeArea: "موقعیت و محدوده امن",
  verticalPosY: "موقعیت عمودی (Y)",
  safeAreaGuide: "راهنمای محدوده امن",
  safeAreaOff: "خاموش",
  dropShadow: "سایه زیرنویس",
  karaokeHighlight: "هایلایت کلمه‌به‌کلمه (کارائوکه)",
  outputOptions: "تنظیمات خروجی",
  forcePngFallback: "اجبار استفاده از PNG Overlay",
  rtlMarksSrt: "افزودن علامت RTL در خروجی .SRT",
  audioOnlyFile: "فایل صوتی",
  duration: "مدت زمان",
  audioOnlyHint: "پس از رونویسی می‌توانید خروجی .SRT، .VTT یا .ASS بگیرید.",
  previewLoading: "در حال بارگذاری فریم پیش‌نمایش...",
  grabFrameTitle: "دریافت فریم جدید با FFmpeg در این لحظه",
  modelManagerTitle: "مدیریت مدل‌ها و وضعیت FFmpeg",
  ffmpegSectionTitle: "موتور FFmpeg و رندر ویدیو",
  ffmpegReady: "FFmpeg آماده است",
  ffmpegMissingLabel: "FFmpeg یافت نشد",
  libassAvailable: "libass فعال است",
  pngFallbackActive: "روش PNG Overlay فعال است",
  ffmpegNotFoundHint:
    "در PATH یا مسیرهای رایج پیدا نشد. می‌توانید نسخه پرتابل FFmpeg را مستقیم دانلود کنید یا مسیر دلخواه وارد کنید.",
  customFfmpegPlaceholder: "مسیر دلخواه فایل ffmpeg...",
  savePath: "ذخیره مسیر",
  recheck: "بررسی مجدد",
  downloadPortableFfmpeg: "دانلود FFmpeg کنار برنامه (core/)",
  modelsDirLabel: "پوشه مدل‌ها",
  filterLanguages: "جستجوی زبان...",
  groupCore: "فایل‌های پایه (ضروری / پیشنهادی)",
  groupFa: "اولویت ۱ — فارسی (fa) و دوزبانه (en-fa)",
  groupEn: "اولویت ۲ — بسته‌های انگلیسی (en)",
  groupOther: "سایر زبان‌ها (در مجموع ۷۵ زبان)",
  installed: "نصب‌شده",
  download: "دانلود",
  deleteBtn: "حذف",
  downloadMiB: "مگابایت دانلود",
  unpackedMiB: "مگابایت روی دیسک",
  activityLogs: "لاگ فعالیت‌های برنامه",
  filterLogs: "فیلتر لاگ...",
  autoScroll: "اسکرول خودکار",
  copy: "کپی",
  copied: "کپی شد",
  clear: "پاک‌سازی",
  noLogsMatch: "لاگی مطابق با فیلتر فعلی پیدا نشد.",
  updatesTitle: "مرکز آپدیت — FFmpeg، مدل‌ها و tinyasr",
  updatesBannerTitle: "به‌روزرسانی یا فایل‌های مورد نیاز آماده دانلود هستند.",
  updatesBannerAction: "بررسی و دانلود",
  checkingUpdates: "در حال بررسی آپدیت‌ها...",
  allUpToDate: "همه چیز به‌روز است.",
  ffmpegUpdateHeading: "نسخه پرتابل FFmpeg & FFprobe (پوشه core/)",
  coreDirLabel: "مسیر",
  coreInstalled: "نسخه نصب‌شده",
  coreMissing: "هنوز کنار برنامه (core/) نصب نشده است",
  latestLabel: "آخرین نسخه",
  downloadFfmpegNow: "دانلود FFmpeg و FFprobe",
  updateFfmpegNow: "به‌روزرسانی FFmpeg",
  modelsUpdateHeading: "مدل‌های آفلاین تشخیص گفتار",
  requiredLabel: "ضروری",
  updateAvailableLabel: "نسخه جدید موجود است",
  upToDateLabel: "به‌روز",
  updateBtn: "آپدیت",
  tinyasrHeading: "موتور گفتار tinyasr",
  tinyasrCurrent: "کامیت فعلی",
  tinyasrLatest: "آخرین کامیت",
  tinyasrRebuildNote:
    "نسخه جدیدتری از tinyasr روی GitHub موجود است. چون این موتور داخل باینری Rust کامپایل می‌شود، برای ارتقا باید پوشه src-tauri/vendor/tinyasr به‌روز و برنامه دوباره بیلد شود.",
  recheckUpdates: "بررسی دوباره",
  transcribedMsg: (count, lang) => `${count} خط زیرنویس (${lang}) ساخته شد. قبل از رندر بازبینی کنید.`,
  exportedMsg: (fmt, path) => `خروجی ${fmt} در ${path} ذخیره شد.`,
  renderedMsg: (strategy, encoder, path) => `رندر کامل و تأیید شد (${strategy} / ${encoder}): ${path}`,
  downloadedMsg: (name) => `فایل ${name} با موفقیت دانلود شد.`,
  ffmpegInstalledMsg: (tag) => `FFmpeg & FFprobe نسخه ${tag} در پوشه core/ نصب شد.`,
  startingTranscribe: "در حال شروع تبدیل صدا به زیرنویس...",
  rasterizingStrips: "در حال ساخت تصاویر PNG زیرنویس (رندر دقیق فارسی)...",
  restartNow: "راه‌اندازی مجدد",
  tinyasrUpdatedMsg: (tag) => `فایل tinyasr (${tag}) در پوشه core/ به‌روز شد. برای اعمال نسخه جدید، برنامه را راه‌اندازی مجدد کنید.`,
  langToggleText: "EN",

  portableStorageTitle: "مسیرهای ذخیره‌سازی پرتابل",
  folderAppRoot: "ریشه برنامه",
  folderCore: "هسته (FFmpeg)",
  folderModels: "مدل‌ها",
  folderFonts: "فونت‌ها",
  folderLogs: "لاگ‌ها",
  folderProjects: "پروژه‌ها",
  openFolder: "باز کردن پوشه",
  openFontsFolder: "پوشه فونت‌ها",
  openLogsFolder: "پوشه لاگ‌ها",
  openProjectsFolder: "پوشه پروژه‌ها",
  writableStatus: "قابل نوشتن",
  readOnlyStatus: "فقط خواندنی",
  readOnlyBanner:
    "هشدار: پوشه برنامه فقط خواندنی است. تنظیمات، مدل‌ها، لاگ‌ها و پروژه‌ها در این مسیر ذخیره نمی‌شوند. لطفاً پوشه TinySub را به یک مسیر قابل نوشتن (مانند دسکتاپ یا Documents) منتقل کنید.",
  legacyMigratedMsg: (settingsCopied, modelCount) =>
    `داده‌های قبلی به پوشه پرتابل برنامه منتقل شد (${settingsCopied ? "settings.json + " : ""}${modelCount} فایل مدل).`,

  addFont: "افزودن فونت",
  deleteFont: "حذف فونت",
  bundledFontTag: "پیش‌فرض",
  customFontTag: "سفارشی",
  missingPersianGlyphsWarning:
    "این فونت فاقد حروف فارسی/عربی است. برای متن‌های فارسی به‌صورت خودکار از فونت Vazirmatn به‌عنوان جایگزین استفاده می‌شود.",
  fontImportedMsg: (family) => `فونت «${family}» به پوشه fonts/ اضافه شد.`,
  fontDeletedMsg: (fileName) => `فونت سفارشی ${fileName} حذف شد.`,

  preTranscribeTitle: "مدل‌های گفتار مورد نیاز نصب نیستند",
  preTranscribeDesc:
    "فایل‌های زیر برای شروع تبدیل صدا به زیرنویس لازم هستند. برای ادامه، ابتدا آن‌ها را دانلود کنید:",
  downloadAndContinue: "دانلود و ادامه",
  downloadingRequiredFiles: "در حال دانلود فایل‌های مورد نیاز...",

  dropOverlayTitle: "فایل‌ها را اینجا رها کنید",
  dropOverlayDesc:
    "فایل ویدیو یا صدا (.mp4, .mkv, .mp3...)، فایل زیرنویس (.srt, .vtt, .ass) یا فونت (.ttf, .otf, .woff2).",
  dropOverlayBatchHint: "رها کردن ۲ ویدیو یا بیشتر، آن‌ها را مستقیم به صف پردازش دسته‌ای اضافه می‌کند.",

  contextBiasingLabel: "کلمات کلیدی (Context)",
  contextBiasingPlaceholder: "مثلاً: HelmX, Antigravity, TinySub",
  contextBiasingHint: "نام‌ها یا اصطلاحات تخصصی را با ویرگول جدا کنید تا دقت تشخیص گفتار بالا برود.",
  findReplaceBtn: "جستجو و جایگزینی",
  findPlaceholder: "جستجو...",
  replacePlaceholder: "جایگزینی با...",
  caseSensitive: "حساس به حروف بزرگ/کوچک",
  matchOfTotal: (current, total) => `مورد ${current} از ${total}`,
  noMatches: "بدون نتیجه",
  findNext: "بعدی",
  replaceOne: "جایگزین",
  replaceAll: "جایگزینی همه",
  undoBtn: "بازگشت",
  redoBtn: "انجام مجدد",

  importSubtitles: "ایمپورت .SRT/.VTT/.ASS",
  importedSubtitlesMsg: (count, fileName) => `${count} خط زیرنویس از ${fileName} وارد شد.`,
  projectsBtn: "پروژه‌ها",
  projectsTitle: "پروژه‌های ذخیره‌شده",
  openProject: "باز کردن",
  deleteProject: "حذف",
  autoSavedBadge: "ذخیره خودکار",
  subtitleOnlyBadge: "فقط زیرنویس",
  noProjectsHint: "هنوز پروژه‌ای ذخیره نشده است. پروژه‌ها هنگام ویرایش به‌صورت خودکار ذخیره می‌شوند.",
  cueCountLabel: (count) => `${count} خط`,
  customPresetsHeading: "پیش‌تنظیم‌های سفارشی",
  savePresetBtn: "ذخیره استایل",
  presetNamePlaceholder: "نام پیش‌تنظیم...",
  deletePresetTitle: "حذف پیش‌تنظیم سفارشی",

  waveformTitle: "خط زمان موج صدا",
  extractingWaveform: "در حال استخراج موج صدا...",
  waveformZoom: "بزرگ‌نمایی",
  waveformHint: "کلیک برای پرش · لبه‌های هر خط را برای تغییر زمان بکشید",

  animationLabel: "انیمیشن",
  animNone: "بدون انیمیشن",
  animActiveWordPill: "کادر کلمه فعال",
  animFade: "محو شدن (Fade)",
  animPop: "پرش (Pop)",

  batchQueueBtn: "صف دسته‌ای",
  batchQueueTitle: "صف پردازش دسته‌ای ویدیوها",
  batchAddVideos: "افزودن ویدیوها",
  batchOutputFolder: "پوشه خروجی",
  batchSameAsSource: "کنار فایل اصلی",
  batchBrowseFolder: "انتخاب پوشه",
  batchActionMode: "عملیات",
  batchActionRender: "رونویسی و رندر ویدیو",
  batchActionSrt: "رونویسی و خروجی .SRT",
  batchStart: "شروع صف",
  batchCancelPending: "لغو در انتظارها",
  batchClearCompleted: "پاک‌سازی تکمیل‌شده‌ها",
  batchEmptyHint:
    "چند ویدیو را اضافه کنید یا اینجا بکشید تا با استایل و کیفیت فعلی به‌صورت پیاپی پردازش شوند.",
  batchStatusPending: "در انتظار",
  batchStatusInspecting: "بررسی فایل",
  batchStatusTranscribing: "در حال رونویسی",
  batchStatusRasterizing: "ساخت تصاویر",
  batchStatusRendering: "رندر ویدیو",
  batchStatusDone: "تکمیل شد",
  batchStatusError: "خطا",
  batchStatusCancelled: "لغو شد",
  batchProgressSummary: (done, total, failed) =>
    `${done} از ${total} تکمیل شد${failed > 0 ? ` (${failed} خطا)` : ""}`,

  estSizeLabel: "حجم تخمینی",
  qualityTargetSize: "محدودیت حجم خروجی",
  targetSizeLabel: "حجم هدف (مگابایت)",
  presetTelegram50: "تلگرام 50 MB",
  presetInstagram100: "اینستاگرام 100 MB",
  presetWhatsapp16: "واتساپ 16 MB",
  presetCustomMb: "حجم دلخواه",
  belowAudioFloorWarning:
    "حجم هدف کمتر از حداقل بیت‌ریت صدا و ویدیو است؛ ممکن است فایل خروجی از این حجم بیشتر شود.",
  speedMbpsFormat: (mbps) => `${mbps.toFixed(2)} MB/s`,
  etaFormat: (etaText) => `زمان باقی‌مانده ${etaText}`,

  dualLangHeading: "زیرنویس دوزبانه",
  enableDualLang: "فعال‌سازی زیرنویس دوزبانه",
  secondaryLineLabel: "خط دوم",
  secondaryLinePlaceholder: "متن زبان دوم یا ترجمه...",
  importSecondaryTrack: "ایمپورت فایل زبان دوم",
  importedSecondaryMsg: (count, fileName) =>
    `${count} خط زیرنویس زبان دوم از ${fileName} هم‌تراز شد.`,
  secondaryFont: "فونت خط دوم",
  secondarySize: "اندازه خط دوم",
  secondaryColor: "رنگ خط دوم",
  secondaryOutline: "دورخط خط دوم",
  secondaryDirection: "جهت خط دوم",
  dualLangGap: "فاصله دو خط",
};

export function getTranslations(lang: UiLanguage): Translations {
  return lang === "en" ? en : fa;
}
