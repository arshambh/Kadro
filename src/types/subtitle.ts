export type TextDir = "auto" | "rtl" | "ltr";
export type CueDir = "rtl" | "ltr";
export type SegmentPreset = "reels" | "landscape" | "custom";
export type StylePresetId = "reels_pill" | "classic_outline" | "karaoke_highlight" | "custom";
export type ExportFormat = "srt" | "vtt" | "ass";
export type RenderMode = "softsub" | "hardsub_auto" | "hardsub_png_overlay" | "hardsub_libass";
export type SafeAreaGuide = "none" | "reels" | "shorts" | "tiktok";
export type QualityPreset = "best" | "good" | "medium" | "custom" | "target_size";
export type CustomQualityMode = "percent" | "crf" | "bitrate";
export type PortableFolderKind = "app_root" | "core" | "models" | "fonts" | "logs" | "projects";
export type SubtitleAnimation = "none" | "active_word_pill" | "fade" | "pop";
export type BatchItemState =
  | "pending"
  | "inspecting"
  | "transcribing"
  | "rasterizing"
  | "rendering"
  | "done"
  | "error"
  | "cancelled";
export type BatchActionMode = "transcribe_and_render" | "transcribe_and_srt";

export interface MigrationReport {
  settingsCopied: boolean;
  modelsCopied: string[];
  skippedExisting: string[];
  errors: string[];
}

export interface AppPathsInfo {
  appRoot: string;
  settingsFile: string;
  coreDir: string;
  modelsDir: string;
  fontsDir: string;
  logsDir: string;
  projectsDir: string;
  writable: boolean;
  migrationReport: MigrationReport;
}

export interface FontInfo {
  family: string;
  fileName: string;
  filePath: string;
  format: "truetype" | "opentype" | "woff2" | string;
  weight: number;
  bundled: boolean;
  supportsPersianArabic: boolean;
  sizeBytes: number;
}

export interface QualitySettings {
  preset: QualityPreset;
  customPercent: number;
  customMode: CustomQualityMode;
  customCrf: number | null;
  customBitrateKbps: number | null;
  targetSizeMb?: number | null;
}

export interface SizeEstimate {
  estimatedBytes: number;
  estimatedMb: number;
  videoBitrateKbps: number;
  audioBitrateKbps: number;
  belowAudioFloor: boolean;
}

export function createDefaultQuality(): QualitySettings {
  return {
    preset: "good",
    customPercent: 80,
    customMode: "percent",
    customCrf: 19,
    customBitrateKbps: 6000,
    targetSizeMb: 50,
  };
}

export interface WordTiming {
  text: string;
  startMs: number;
  endMs: number;
  join: boolean;
}

export interface SubtitleCue {
  index: number;
  startMs: number;
  endMs: number;
  text: string;
  words: WordTiming[];
  dir: CueDir;
  secondaryText?: string | null;
  secondaryDir?: CueDir | null;
}

export interface SegmentConfig {
  preset: SegmentPreset;
  maxChars: number;
  maxLines: number;
  minDurationMs: number;
  maxDurationMs: number;
  pauseSplitMs: number;
  direction: TextDir;
}

export interface SecondarySubtitleStyle {
  fontFamily: string;
  fontSize: number;
  fontWeight: number;
  textColor: string;
  outlineWidth: number;
  outlineColor: string;
  direction: TextDir;
}

export function createDefaultSecondaryStyle(): SecondarySubtitleStyle {
  return {
    fontFamily: "Inter",
    fontSize: 34,
    fontWeight: 600,
    textColor: "#E2E8F0",
    outlineWidth: 2,
    outlineColor: "#000000",
    direction: "auto",
  };
}

export interface DualLangSettings {
  enabled: boolean;
  secondaryStyle: SecondarySubtitleStyle;
  gapPx: number;
}

export function createDefaultDualLang(): DualLangSettings {
  return {
    enabled: false,
    secondaryStyle: createDefaultSecondaryStyle(),
    gapPx: 6,
  };
}

export interface SubtitleStyle {
  preset: StylePresetId;
  fontFamily: string;
  fontSize: number;
  lineHeight: number;
  fontWeight: number;
  textColor: string;
  highlightColor: string;
  bgColor: string;
  bgOpacity: number;
  borderRadius: number;
  paddingX: number;
  paddingY: number;
  maxWidthPct: number;
  outlineWidth: number;
  outlineColor: string;
  shadowEnabled: boolean;
  yPercent: number;
  karaokeEnabled: boolean;
  direction: TextDir;
  animation?: SubtitleAnimation;
  dualLang?: DualLangSettings | null;
}

export interface NamedStylePreset {
  id: string;
  name: string;
  style: SubtitleStyle;
}

export interface MediaInfo {
  path: string;
  fileName: string;
  hasVideo: boolean;
  hasAudio: boolean;
  width: number;
  height: number;
  displayWidth: number;
  displayHeight: number;
  rotation: number;
  displayAspectRatio: string | null;
  fps: number;
  durationMs: number;
  videoCodec: string | null;
  audioCodec: string | null;
  pixFmt: string | null;
  fileSizeBytes?: number | null;
  audioBitrateKbps?: number | null;
}

export interface FfmpegStatus {
  found: boolean;
  ffmpegPath: string | null;
  ffprobePath: string | null;
  version: string | null;
  hasLibass: boolean;
  hasDrawtext: boolean;
  hasOverlay: boolean;
  hasLibx264: boolean;
  hwEncoders: string[];
  source: string;
}

export interface OverlayStripInput {
  fileName: string;
  pngBase64: string;
  startMs: number;
  endMs: number;
}

export interface RenderRequest {
  inputPath: string;
  outputPath: string | null;
  mode: RenderMode;
  cues: SubtitleCue[];
  style: SubtitleStyle;
  hwEncoder: string | null;
  quality: QualitySettings | null;
  stripHeight: number | null;
  strips: OverlayStripInput[] | null;
  blankStripBase64: string | null;
  rtlMarksInSrt: boolean;
  primaryFontSupportsPersian?: boolean | null;
  secondaryFontSupportsPersian?: boolean | null;
}

export interface RenderResult {
  outputPath: string;
  strategyUsed: string;
  encoderUsed: string;
  durationMs: number;
  verified: boolean;
}

export interface TranscribeRequest {
  inputPath: string;
  language: string;
  packFile: string;
  beam: number | null;
  segmentConfig: SegmentConfig;
  contextPhrases?: string[];
  contextScore?: number | null;
}

export interface TranscribeResult {
  detectedLanguage: string;
  languageConfidence: number | null;
  cues: SubtitleCue[];
  rawWords: WordTiming[];
  durationMs: number;
}

export interface ProgressEvent {
  stage: string;
  percent: number;
  message: string;
  detail: string | null;
  speedMbps?: number | null;
  etaSeconds?: number | null;
}

export interface ProjectState {
  id: string;
  name: string;
  mediaPath: string | null;
  mediaFileName: string | null;
  detectedLanguage: string | null;
  updatedAtMs: number;
  cues: SubtitleCue[];
  rawWords: WordTiming[];
  style: SubtitleStyle;
  quality: QualitySettings;
  contextPhrases?: string[];
}

export interface ProjectSummary {
  id: string;
  name: string;
  mediaPath: string | null;
  mediaFileName: string | null;
  cueCount: number;
  updatedAtMs: number;
}

export interface WaveformData {
  durationMs: number;
  sampleCount: number;
  peaks: number[];
}

export interface BatchQueueItem {
  id: string;
  inputPath: string;
  fileName: string;
  outputPath: string | null;
  action: BatchActionMode;
  status: BatchItemState;
  progressPct: number;
  message: string | null;
  error: string | null;
}

export interface LogEntry {
  id: number;
  timestamp: string;
  level: "INFO" | "WARN" | "ERROR" | "DEBUG" | string;
  scope: string;
  message: string;
  detail: string | null;
}

export interface AppSettings {
  uiLanguage: "fa" | "en";
  customFfmpegPath: string | null;
  customFfprobePath: string | null;
  modelsDir: string | null;
  preferredLanguage: string;
  preferredPack: string;
  defaultStyle: SubtitleStyle;
  defaultSegment: SegmentConfig;
  defaultQuality?: QualitySettings;
  useHwEncoder: string | null;
  forcePngOverlay: boolean;
  rtlMarksInSrt: boolean;
  threads: number;
  customStylePresets?: NamedStylePreset[];
  contextPhrases?: string[];
  legacyMigrated?: boolean;
}

export interface FfmpegUpdateInfo {
  installedInCore: boolean;
  installedTag: string | null;
  latestTag: string | null;
  downloadUrl: string | null;
  downloadSizeBytes: number | null;
  updateAvailable: boolean;
  needsDownload: boolean;
  coreDir: string;
  error: string | null;
}

export interface ModelUpdateInfo {
  fileName: string;
  localName: string;
  displayName: string;
  installed: boolean;
  required: boolean;
  updateAvailable: boolean;
  installedOid: string | null;
  latestOid: string | null;
  remoteSizeBytes: number | null;
}

export interface TinyAsrUpdateInfo {
  currentCommit: string;
  latestCommit: string | null;
  latestDate: string | null;
  latestMessage: string | null;
  updateAvailable: boolean;
  repoUrl: string;
  error: string | null;
}

export interface UpdateCheckResult {
  checkedAtMs: number;
  ffmpeg: FfmpegUpdateInfo;
  models: ModelUpdateInfo[];
  tinyasr: TinyAsrUpdateInfo;
  hasAnyAction: boolean;
}

export interface ModelPackInfo {
  fileName: string;
  localName: string;
  displayName: string;
  languages: string[];
  approxMb: number;
  priority: number;
  kind: "asr" | "vad" | "lid" | "para";
  installed: boolean;
  sizeBytes: number | null;
}

export function createStylePreset(preset: StylePresetId, isVertical: boolean): SubtitleStyle {
  if (preset === "classic_outline") {
    return {
      preset,
      fontFamily: "Vazirmatn",
      fontSize: 48,
      lineHeight: 64,
      fontWeight: 700,
      textColor: "#FFFFFF",
      highlightColor: "#38BDF8",
      bgColor: "#000000",
      bgOpacity: 0,
      borderRadius: 0,
      paddingX: 16,
      paddingY: 8,
      maxWidthPct: 89,
      outlineWidth: 3.5,
      outlineColor: "#000000",
      shadowEnabled: true,
      yPercent: isVertical ? 80 : 86,
      karaokeEnabled: false,
      direction: "auto",
      animation: "none",
      dualLang: null,
    };
  }
  if (preset === "karaoke_highlight") {
    return {
      preset,
      fontFamily: "Vazirmatn",
      fontSize: 48,
      lineHeight: 66,
      fontWeight: 700,
      textColor: "#FFFFFF",
      highlightColor: "#FACC15",
      bgColor: "#0C0E12",
      bgOpacity: 0.65,
      borderRadius: 18,
      paddingX: 28,
      paddingY: 12,
      maxWidthPct: 89,
      outlineWidth: 2,
      outlineColor: "#000000",
      shadowEnabled: true,
      yPercent: isVertical ? 78 : 86,
      karaokeEnabled: true,
      direction: "auto",
      animation: "none",
      dualLang: null,
    };
  }
  return {
    preset: preset === "custom" ? "custom" : "reels_pill",
    fontFamily: "Vazirmatn",
    fontSize: 46,
    lineHeight: 64,
    fontWeight: 700,
    textColor: "#FFFFFF",
    highlightColor: "#FACC15",
    bgColor: "#0C0E12",
    bgOpacity: 0.78,
    borderRadius: 20,
    paddingX: 32,
    paddingY: 13,
    maxWidthPct: 89,
    outlineWidth: 0,
    outlineColor: "#000000",
    shadowEnabled: true,
    yPercent: isVertical ? 80 : 86,
    karaokeEnabled: false,
    direction: "auto",
    animation: "none",
    dualLang: null,
  };
}

export function detectDirectionClient(text: string, overrideDir: TextDir): CueDir {
  if (overrideDir === "rtl" || overrideDir === "ltr") return overrideDir;
  let rtl = 0;
  let ltr = 0;
  for (const ch of text) {
    const code = ch.codePointAt(0) ?? 0;
    if (
      (code >= 0x0590 && code <= 0x05ff) ||
      (code >= 0x0600 && code <= 0x06ff) ||
      (code >= 0x0750 && code <= 0x077f) ||
      (code >= 0x08a0 && code <= 0x08ff) ||
      (code >= 0xfb50 && code <= 0xfdff) ||
      (code >= 0xfe70 && code <= 0xfeff)
    ) {
      rtl++;
    } else if (
      (code >= 0x0041 && code <= 0x005a) ||
      (code >= 0x0061 && code <= 0x007a) ||
      (code >= 0x00c0 && code <= 0x02af) ||
      (code >= 0x0400 && code <= 0x052f) ||
      (code >= 0x4e00 && code <= 0x9fff)
    ) {
      ltr++;
    }
  }
  return rtl >= ltr && rtl > 0 ? "rtl" : "ltr";
}

export function formatTimecode(ms: number): string {
  const safe = Math.max(0, Math.round(ms));
  const totalS = Math.floor(safe / 1000);
  const millis = safe % 1000;
  const s = totalS % 60;
  const totalM = Math.floor(totalS / 60);
  const m = totalM % 60;
  const h = Math.floor(totalM / 60);
  return `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}.${String(millis).padStart(3, "0")}`;
}

export function parseTimecode(str: string): number | null {
  const cleaned = str.trim().replace(",", ".");
  const match = cleaned.match(/^(?:(\d+):)?(\d{1,2}):(\d{1,2})(?:\.(\d{1,3}))?$/);
  if (!match) {
    const asSec = Number(cleaned);
    return Number.isFinite(asSec) && asSec >= 0 ? Math.round(asSec * 1000) : null;
  }
  const h = Number(match[1] ?? "0");
  const m = Number(match[2] ?? "0");
  const s = Number(match[3] ?? "0");
  const msStr = (match[4] ?? "0").padEnd(3, "0");
  const ms = Number(msStr);
  return ((h * 3600 + m * 60 + s) * 1000) + ms;
}

export interface LanguageOption {
  code: string;
  label: string;
  packFile: string;
}

export const LANGUAGE_OPTIONS: LanguageOption[] = [
  { code: "fa", label: "Persian (فارسی) — Dedicated", packFile: "fa.tzf.gz" },
  { code: "auto", label: "Auto (English / Persian bilingual)", packFile: "en-fa.tzf.gz" },
  { code: "en", label: "English (en) — Bilingual w/ fa", packFile: "en-fa.tzf.gz" },
  { code: "en", label: "English (en) — EN/RU/UK pack", packFile: "en-ru-uk.tzf.gz" },
  { code: "ar", label: "Arabic (العربية)", packFile: "ar.tzf.gz" },
  { code: "zh", label: "Chinese (中文)", packFile: "zh.tzf.gz" },
  { code: "fr", label: "French (Français)", packFile: "fr-de.tzf.gz" },
  { code: "de", label: "German (Deutsch)", packFile: "fr-de.tzf.gz" },
  { code: "he", label: "Hebrew (עברית)", packFile: "he.tzf.gz" },
  { code: "hi", label: "Hindi (हिन्दी)", packFile: "hi-mr-ur.tzf.gz" },
  { code: "it", label: "Italian (Italiano)", packFile: "en-es-it-pt.tzf.gz" },
  { code: "ja", label: "Japanese (日本語)", packFile: "ja.tzf.gz" },
  { code: "ko", label: "Korean (한국어)", packFile: "ko.tzf.gz" },
  { code: "ku", label: "Kurdish (کوردی)", packFile: "ku.tzf.gz" },
  { code: "pt", label: "Portuguese (Português)", packFile: "en-es-it-pt.tzf.gz" },
  { code: "ru", label: "Russian (Русский)", packFile: "en-ru-uk.tzf.gz" },
  { code: "es", label: "Spanish (Español)", packFile: "en-es-it-pt.tzf.gz" },
  { code: "tr", label: "Turkish (Türkçe)", packFile: "tr-az.tzf.gz" },
  { code: "uk", label: "Ukrainian (Українська)", packFile: "en-ru-uk.tzf.gz" },
  { code: "ur", label: "Urdu (اردو)", packFile: "hi-mr-ur.tzf.gz" },
  { code: "uz", label: "Uzbek (Oʻzbek)", packFile: "uz.tzf.gz" },
  { code: "vi", label: "Vietnamese (Tiếng Việt)", packFile: "vi.tzf.gz" },
];
