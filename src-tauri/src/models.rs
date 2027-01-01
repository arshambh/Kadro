use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextDir {
    #[default]
    Auto,
    Rtl,
    Ltr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CueDir {
    Rtl,
    Ltr,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordTiming {
    pub text: String,
    pub start_ms: u64,
    pub end_ms: u64,
    #[serde(default)]
    pub join: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationReport {
    pub settings_copied: bool,
    pub models_copied: Vec<String>,
    pub skipped_existing: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPathsInfo {
    pub app_root: String,
    pub settings_file: String,
    pub core_dir: String,
    pub models_dir: String,
    pub fonts_dir: String,
    pub logs_dir: String,
    pub projects_dir: String,
    pub writable: bool,
    pub migration_report: MigrationReport,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FontInfo {
    pub family: String,
    pub file_name: String,
    pub file_path: String,
    pub format: String, // "truetype" | "opentype" | "woff2"
    pub weight: u16,    // 400 | 600 | 700
    pub bundled: bool,  // true for Vazirmatn-*.ttf
    pub supports_persian_arabic: bool,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleCue {
    pub index: usize,
    pub start_ms: u64,
    pub end_ms: u64,
    pub text: String,
    pub words: Vec<WordTiming>,
    pub dir: CueDir,
    #[serde(default)]
    pub secondary_text: Option<String>,
    #[serde(default)]
    pub secondary_dir: Option<CueDir>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentPreset {
    #[default]
    Reels,
    Landscape,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SegmentConfig {
    pub preset: SegmentPreset,
    pub max_chars: usize,
    pub max_lines: usize,
    pub min_duration_ms: u64,
    pub max_duration_ms: u64,
    pub pause_split_ms: u64,
    pub direction: TextDir,
}

impl SegmentConfig {
    pub fn for_preset(preset: SegmentPreset, is_cjk: bool) -> Self {
        match preset {
            SegmentPreset::Reels => Self {
                preset,
                max_chars: if is_cjk { 16 } else { 32 },
                max_lines: 2,
                min_duration_ms: 700,
                max_duration_ms: 2800,
                pause_split_ms: 350,
                direction: TextDir::Auto,
            },
            SegmentPreset::Landscape | SegmentPreset::Custom => Self {
                preset,
                max_chars: if is_cjk { 24 } else { 48 },
                max_lines: 2,
                min_duration_ms: 1000,
                max_duration_ms: 5000,
                pause_split_ms: 400,
                direction: TextDir::Auto,
            },
        }
    }
}

impl Default for SegmentConfig {
    fn default() -> Self {
        Self::for_preset(SegmentPreset::Reels, false)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StylePresetId {
    #[default]
    ReelsPill,
    ClassicOutline,
    KaraokeHighlight,
    Custom,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubtitleAnimation {
    #[default]
    None,
    ActiveWordPill,
    Fade,
    Pop,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecondarySubtitleStyle {
    pub font_family: String,
    pub font_size: f32,
    pub font_weight: u16,
    pub text_color: String,
    pub outline_width: f32,
    pub outline_color: String,
    pub direction: TextDir,
}

impl Default for SecondarySubtitleStyle {
    fn default() -> Self {
        Self {
            font_family: "Inter".to_string(),
            font_size: 34.0,
            font_weight: 600,
            text_color: "#E2E8F0".to_string(),
            outline_width: 2.0,
            outline_color: "#000000".to_string(),
            direction: TextDir::Auto,
        }
    }
}

fn default_dual_gap() -> f32 {
    6.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DualLangSettings {
    pub enabled: bool,
    #[serde(default)]
    pub secondary_style: SecondarySubtitleStyle,
    #[serde(default = "default_dual_gap")]
    pub gap_px: f32,
}

impl Default for DualLangSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            secondary_style: SecondarySubtitleStyle::default(),
            gap_px: default_dual_gap(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubtitleStyle {
    pub preset: StylePresetId,
    pub font_family: String,
    pub font_size: f32,
    pub line_height: f32,
    pub font_weight: u16,
    pub text_color: String,
    pub highlight_color: String,
    pub bg_color: String,
    pub bg_opacity: f32,
    pub border_radius: f32,
    pub padding_x: f32,
    pub padding_y: f32,
    pub max_width_pct: f32,
    pub outline_width: f32,
    pub outline_color: String,
    pub shadow_enabled: bool,
    pub y_percent: f32,
    pub karaoke_enabled: bool,
    pub direction: TextDir,
    #[serde(default)]
    pub animation: SubtitleAnimation,
    #[serde(default)]
    pub dual_lang: Option<DualLangSettings>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NamedStylePreset {
    pub id: String,
    pub name: String,
    pub style: SubtitleStyle,
}

impl SubtitleStyle {
    pub fn reels_pill(is_vertical: bool) -> Self {
        Self {
            preset: StylePresetId::ReelsPill,
            font_family: "Vazirmatn".to_string(),
            font_size: 46.0,
            line_height: 64.0,
            font_weight: 700,
            text_color: "#FFFFFF".to_string(),
            highlight_color: "#FACC15".to_string(),
            bg_color: "#0C0E12".to_string(),
            bg_opacity: 0.78,
            border_radius: 20.0,
            padding_x: 32.0,
            padding_y: 13.0,
            max_width_pct: 89.0,
            outline_width: 0.0,
            outline_color: "#000000".to_string(),
            shadow_enabled: true,
            y_percent: if is_vertical { 80.0 } else { 86.0 },
            karaoke_enabled: false,
            direction: TextDir::Auto,
            animation: SubtitleAnimation::None,
            dual_lang: None,
        }
    }

    pub fn classic_outline(is_vertical: bool) -> Self {
        Self {
            preset: StylePresetId::ClassicOutline,
            font_family: "Vazirmatn".to_string(),
            font_size: 48.0,
            line_height: 64.0,
            font_weight: 700,
            text_color: "#FFFFFF".to_string(),
            highlight_color: "#38BDF8".to_string(),
            bg_color: "#000000".to_string(),
            bg_opacity: 0.0,
            border_radius: 0.0,
            padding_x: 16.0,
            padding_y: 8.0,
            max_width_pct: 89.0,
            outline_width: 3.5,
            outline_color: "#000000".to_string(),
            shadow_enabled: true,
            y_percent: if is_vertical { 80.0 } else { 86.0 },
            karaoke_enabled: false,
            direction: TextDir::Auto,
            animation: SubtitleAnimation::None,
            dual_lang: None,
        }
    }

    pub fn karaoke_highlight(is_vertical: bool) -> Self {
        Self {
            preset: StylePresetId::KaraokeHighlight,
            font_family: "Vazirmatn".to_string(),
            font_size: 48.0,
            line_height: 66.0,
            font_weight: 700,
            text_color: "#FFFFFF".to_string(),
            highlight_color: "#FACC15".to_string(),
            bg_color: "#0C0E12".to_string(),
            bg_opacity: 0.65,
            border_radius: 18.0,
            padding_x: 28.0,
            padding_y: 12.0,
            max_width_pct: 89.0,
            outline_width: 2.0,
            outline_color: "#000000".to_string(),
            shadow_enabled: true,
            y_percent: if is_vertical { 78.0 } else { 86.0 },
            karaoke_enabled: true,
            direction: TextDir::Auto,
            animation: SubtitleAnimation::None,
            dual_lang: None,
        }
    }
}

impl Default for SubtitleStyle {
    fn default() -> Self {
        Self::reels_pill(true)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    pub path: String,
    pub file_name: String,
    pub has_video: bool,
    pub has_audio: bool,
    pub width: u32,
    pub height: u32,
    pub display_width: u32,
    pub display_height: u32,
    pub rotation: i32,
    pub display_aspect_ratio: Option<String>,
    pub fps: f64,
    pub duration_ms: u64,
    pub video_codec: Option<String>,
    pub audio_codec: Option<String>,
    pub pix_fmt: Option<String>,
    #[serde(default)]
    pub file_size_bytes: Option<u64>,
    #[serde(default)]
    pub audio_bitrate_kbps: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegStatus {
    pub found: bool,
    pub ffmpeg_path: Option<String>,
    pub ffprobe_path: Option<String>,
    pub version: Option<String>,
    pub has_libass: bool,
    pub has_drawtext: bool,
    pub has_overlay: bool,
    pub has_libx264: bool,
    pub hw_encoders: Vec<String>,
    pub source: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ExportFormat {
    Srt,
    Vtt,
    Ass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RenderMode {
    Softsub,
    HardsubAuto,
    HardsubPngOverlay,
    HardsubLibass,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayStripInput {
    pub file_name: String,
    pub png_base64: String,
    pub start_ms: u64,
    pub end_ms: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QualityPreset {
    Best,
    #[default]
    Good,
    Medium,
    Custom,
    TargetSize,
}

fn default_custom_quality_mode() -> String {
    "percent".to_string()
}

fn default_custom_percent() -> u8 {
    80
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QualitySettings {
    #[serde(default)]
    pub preset: QualityPreset,
    #[serde(default = "default_custom_percent")]
    pub custom_percent: u8,
    #[serde(default = "default_custom_quality_mode")]
    pub custom_mode: String, // "percent" | "crf" | "bitrate"
    pub custom_crf: Option<u8>,
    pub custom_bitrate_kbps: Option<u32>,
    #[serde(default)]
    pub target_size_mb: Option<f64>,
}

impl Default for QualitySettings {
    fn default() -> Self {
        Self {
            preset: QualityPreset::Good,
            custom_percent: 80,
            custom_mode: "percent".to_string(),
            custom_crf: Some(19),
            custom_bitrate_kbps: Some(6000),
            target_size_mb: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SizeEstimate {
    pub estimated_bytes: u64,
    pub estimated_mb: f64,
    pub video_bitrate_kbps: u32,
    pub audio_bitrate_kbps: u32,
    #[serde(default)]
    pub below_audio_floor: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderRequest {
    pub input_path: String,
    pub output_path: Option<String>,
    pub mode: RenderMode,
    pub cues: Vec<SubtitleCue>,
    pub style: SubtitleStyle,
    pub hw_encoder: Option<String>,
    #[serde(default)]
    pub quality: Option<QualitySettings>,
    pub strip_height: Option<u32>,
    pub strips: Option<Vec<OverlayStripInput>>,
    pub blank_strip_base64: Option<String>,
    pub rtl_marks_in_srt: bool,
    #[serde(default)]
    pub primary_font_supports_persian: Option<bool>,
    #[serde(default)]
    pub secondary_font_supports_persian: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderResult {
    pub output_path: String,
    pub strategy_used: String,
    pub encoder_used: String,
    pub duration_ms: u64,
    pub verified: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscribeRequest {
    pub input_path: String,
    pub language: String,
    pub pack_file: String,
    pub beam: Option<usize>,
    pub segment_config: SegmentConfig,
    #[serde(default)]
    pub context_phrases: Vec<String>,
    #[serde(default)]
    pub context_score: Option<f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TranscribeResult {
    pub detected_language: String,
    pub language_confidence: Option<f32>,
    pub cues: Vec<SubtitleCue>,
    pub raw_words: Vec<WordTiming>,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressEvent {
    pub stage: String,
    pub percent: f32,
    pub message: String,
    pub detail: Option<String>,
    #[serde(default)]
    pub speed_mbps: Option<f64>,
    #[serde(default)]
    pub eta_seconds: Option<u64>,
}

impl ProgressEvent {
    pub fn simple(
        stage: impl Into<String>,
        percent: f32,
        message: impl Into<String>,
        detail: Option<String>,
    ) -> Self {
        Self {
            stage: stage.into(),
            percent,
            message: message.into(),
            detail,
            speed_mbps: None,
            eta_seconds: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectState {
    pub id: String,
    pub name: String,
    pub media_path: Option<String>,
    pub media_file_name: Option<String>,
    pub detected_language: Option<String>,
    pub updated_at_ms: u64,
    pub cues: Vec<SubtitleCue>,
    pub raw_words: Vec<WordTiming>,
    pub style: SubtitleStyle,
    pub quality: QualitySettings,
    #[serde(default)]
    pub context_phrases: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSummary {
    pub id: String,
    pub name: String,
    pub media_path: Option<String>,
    pub media_file_name: Option<String>,
    pub cue_count: usize,
    pub updated_at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WaveformData {
    pub duration_ms: u64,
    pub sample_count: usize,
    pub peaks: Vec<f32>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatchItemState {
    #[default]
    Pending,
    Inspecting,
    Transcribing,
    Rasterizing,
    Rendering,
    Done,
    Error,
    Cancelled,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BatchActionMode {
    #[default]
    TranscribeAndRender,
    TranscribeAndSrt,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchQueueItem {
    pub id: String,
    pub input_path: String,
    pub file_name: String,
    pub output_path: Option<String>,
    pub action: BatchActionMode,
    pub status: BatchItemState,
    pub progress_pct: f32,
    pub message: Option<String>,
    pub error: Option<String>,
}

fn default_ui_language() -> String {
    "fa".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    #[serde(default = "default_ui_language")]
    pub ui_language: String,
    pub custom_ffmpeg_path: Option<String>,
    pub custom_ffprobe_path: Option<String>,
    pub models_dir: Option<String>,
    pub preferred_language: String,
    pub preferred_pack: String,
    pub default_style: SubtitleStyle,
    pub default_segment: SegmentConfig,
    #[serde(default)]
    pub default_quality: QualitySettings,
    pub use_hw_encoder: Option<String>,
    pub force_png_overlay: bool,
    pub rtl_marks_in_srt: bool,
    pub threads: usize,
    #[serde(default)]
    pub custom_style_presets: Vec<NamedStylePreset>,
    #[serde(default)]
    pub context_phrases: Vec<String>,
    #[serde(default)]
    pub legacy_migrated: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            ui_language: default_ui_language(),
            custom_ffmpeg_path: None,
            custom_ffprobe_path: None,
            models_dir: None,
            preferred_language: "fa".to_string(),
            preferred_pack: "fa.tzf.gz".to_string(),
            default_style: SubtitleStyle::default(),
            default_segment: SegmentConfig::default(),
            default_quality: QualitySettings::default(),
            use_hw_encoder: None,
            force_png_overlay: false,
            rtl_marks_in_srt: false,
            threads: 0, // 0 = auto detect CPU cores
            custom_style_presets: Vec::new(),
            context_phrases: Vec::new(),
            legacy_migrated: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FfmpegUpdateInfo {
    pub installed_in_core: bool,
    pub installed_tag: Option<String>,
    pub latest_tag: Option<String>,
    pub download_url: Option<String>,
    pub download_size_bytes: Option<u64>,
    pub update_available: bool,
    pub needs_download: bool,
    pub core_dir: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelUpdateInfo {
    pub file_name: String,
    pub local_name: String,
    pub display_name: String,
    pub installed: bool,
    pub required: bool,
    pub update_available: bool,
    pub installed_oid: Option<String>,
    pub latest_oid: Option<String>,
    pub remote_size_bytes: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TinyAsrUpdateInfo {
    pub current_commit: String,
    pub latest_commit: Option<String>,
    pub latest_date: Option<String>,
    pub latest_message: Option<String>,
    pub update_available: bool,
    pub repo_url: String,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub checked_at_ms: u64,
    pub ffmpeg: FfmpegUpdateInfo,
    pub models: Vec<ModelUpdateInfo>,
    pub tinyasr: TinyAsrUpdateInfo,
    pub has_any_action: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelPackInfo {
    pub file_name: String,
    pub local_name: String,
    pub display_name: String,
    pub languages: Vec<String>,
    pub approx_mb: f32,
    pub priority: u8,
    pub kind: String, // "asr" | "vad" | "lid" | "para"
    pub installed: bool,
    pub size_bytes: Option<u64>,
}

pub fn builtin_model_catalog() -> Vec<ModelPackInfo> {
    type CatalogRow = (&'static str, &'static str, &'static str, &'static [&'static str], f32, u8, &'static str);
    let entries: &[CatalogRow] = &[
        // Helper models
        ("silero_vad.onnx.gz", "silero_vad.onnx", "Silero VAD (Required)", &[], 1.2, 0, "vad"),
        ("tinylid.bin.gz", "tinylid.bin", "TinyLID (Auto Language Detection)", &[], 4.4, 0, "lid"),
        ("tinypar.tpar.gz", "tinypar.tpar", "TinyPar (Smart Paragraphs)", &[], 0.7, 0, "para"),
        // Priority 1: Persian
        ("fa.tzf.gz", "fa.tzf", "Persian (فارسی) — Dedicated", &["fa"], 34.2, 1, "asr"),
        // Priority 1/2 bilingual: English + Persian
        ("en-fa.tzf.gz", "en-fa.tzf", "English + Persian (بilingual)", &["en", "fa"], 30.1, 1, "asr"),
        // Priority 2: English + Slavic
        ("en-ru-uk.tzf.gz", "en-ru-uk.tzf", "English / Russian / Ukrainian", &["en", "ru", "uk"], 31.9, 2, "asr"),
        // Priority 2: English + Romance
        ("en-es-it-pt.tzf.gz", "en-es-it-pt.tzf", "English / Spanish / Italian / Portuguese", &["en", "es", "it", "pt"], 30.7, 2, "asr"),
        // Other languages (priority 3)
        ("ar.tzf.gz", "ar.tzf", "Arabic (العربية)", &["ar"], 29.8, 3, "asr"),
        ("fr-de.tzf.gz", "fr-de.tzf", "French / German", &["fr", "de"], 30.8, 3, "asr"),
        ("tr-az.tzf.gz", "tr-az.tzf", "Turkish / Azerbaijani", &["tr", "az"], 29.9, 3, "asr"),
        ("zh.tzf.gz", "zh.tzf", "Chinese (Simplified & Traditional)", &["zh"], 35.5, 3, "asr"),
        ("yue.tzf.gz", "yue.tzf", "Cantonese (粵語)", &["yue"], 37.9, 3, "asr"),
        ("ja.tzf.gz", "ja.tzf", "Japanese (日本語)", &["ja"], 37.0, 3, "asr"),
        ("ko.tzf.gz", "ko.tzf", "Korean (한국어)", &["ko"], 36.0, 3, "asr"),
        ("hi-mr-ur.tzf.gz", "hi-mr-ur.tzf", "Hindi / Marathi / Urdu", &["hi", "mr", "ur"], 30.4, 3, "asr"),
        ("nl-sv-no-da-is-af.tzf.gz", "nl-sv-no-da-is-af.tzf", "Dutch / Swedish / Norwegian / Danish / Icelandic / Afrikaans", &["nl", "sv", "no", "da", "is", "af"], 36.5, 3, "asr"),
        ("pl-cs-sk.tzf.gz", "pl-cs-sk.tzf", "Polish / Czech / Slovak", &["pl", "cs", "sk"], 30.3, 3, "asr"),
        ("bg-sr-hr-bs-sl-mk.tzf.gz", "bg-sr-hr-bs-sl-mk.tzf", "South Slavic (BG/SR/HR/BS/SL/MK)", &["bg", "sr", "hr", "bs", "sl", "mk"], 35.1, 3, "asr"),
        ("hu-fi-et.tzf.gz", "hu-fi-et.tzf", "Hungarian / Finnish / Estonian", &["hu", "fi", "et"], 36.0, 3, "asr"),
        ("ro-sq.tzf.gz", "ro-sq.tzf", "Romanian / Albanian", &["ro", "sq"], 35.1, 3, "asr"),
        ("el.tzf.gz", "el.tzf", "Greek (Ελληνικά)", &["el"], 34.2, 3, "asr"),
        ("he.tzf.gz", "he.tzf", "Hebrew (עברית)", &["he"], 36.0, 3, "asr"),
        ("vi.tzf.gz", "vi.tzf", "Vietnamese (Tiếng Việt)", &["vi"], 35.1, 3, "asr"),
        ("id-ms.tzf.gz", "id-ms.tzf", "Indonesian / Malay", &["id", "ms"], 29.9, 3, "asr"),
        ("th-lo.tzf.gz", "th-lo.tzf", "Thai / Lao", &["th", "lo"], 35.1, 3, "asr"),
        ("bn.tzf.gz", "bn.tzf", "Bengali (বাংলা)", &["bn"], 34.2, 3, "asr"),
        ("gu-bn-pa-si-or-as.tzf.gz", "gu-bn-pa-si-or-as.tzf", "Indic (GU/BN/PA/SI/OR/AS)", &["gu", "bn", "pa", "si", "or", "as"], 36.5, 3, "asr"),
        ("ta-te-kn-ml.tzf.gz", "ta-te-kn-ml.tzf", "Dravidian (TA/TE/KN/ML)", &["ta", "te", "kn", "ml"], 37.0, 3, "asr"),
        ("uz.tzf.gz", "uz.tzf", "Uzbek (Latin & Cyrillic)", &["uz"], 32.6, 3, "asr"),
        ("kk-ky.tzf.gz", "kk-ky.tzf", "Kazakh / Kyrgyz", &["kk", "ky"], 36.0, 3, "asr"),
        ("ku.tzf.gz", "ku.tzf", "Kurdish (Kurmanji & Sorani)", &["ku"], 35.1, 3, "asr"),
        ("tg.tzf.gz", "tg.tzf", "Tajik (Тоҷикӣ)", &["tg"], 35.0, 3, "asr"),
        ("tk.tzf.gz", "tk.tzf", "Turkmen", &["tk"], 35.1, 3, "asr"),
        ("tt-ba.tzf.gz", "tt-ba.tzf", "Tatar / Bashkir", &["tt", "ba"], 36.0, 3, "asr"),
        ("ka-hy.tzf.gz", "ka-hy.tzf", "Georgian / Armenian", &["ka", "hy"], 35.1, 3, "asr"),
        ("be.tzf.gz", "be.tzf", "Belarusian", &["be"], 35.1, 3, "asr"),
        ("lt-lv.tzf.gz", "lt-lv.tzf", "Lithuanian / Latvian", &["lt", "lv"], 35.1, 3, "asr"),
        ("am.tzf.gz", "am.tzf", "Amharic", &["am"], 35.0, 3, "asr"),
        ("my.tzf.gz", "my.tzf", "Burmese", &["my"], 34.2, 3, "asr"),
        ("en-km.tzf.gz", "en-km.tzf", "English / Khmer", &["en", "km"], 28.7, 3, "asr"),
        ("mn.tzf.gz", "mn.tzf", "Mongolian", &["mn"], 35.0, 3, "asr"),
    ];

    entries
        .iter()
        .map(|(file_name, local_name, display_name, languages, approx_mb, priority, kind)| {
            ModelPackInfo {
                file_name: (*file_name).to_string(),
                local_name: (*local_name).to_string(),
                display_name: (*display_name).to_string(),
                languages: languages.iter().map(|s| (*s).to_string()).collect(),
                approx_mb: *approx_mb,
                priority: *priority,
                kind: (*kind).to_string(),
                installed: false,
                size_bytes: None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_settings_json_deserializes_with_defaults() {
        let legacy_json = r##"{
            "customFfmpegPath": null,
            "customFfprobePath": null,
            "modelsDir": "C:\\Users\\Test\\AppData\\Roaming\\com.tinysub.app\\models",
            "preferredLanguage": "fa",
            "preferredPack": "fa.tzf.gz",
            "defaultStyle": {
                "preset": "reels_pill",
                "fontFamily": "Vazirmatn",
                "fontSize": 46.0,
                "lineHeight": 64.0,
                "fontWeight": 700,
                "textColor": "#FFFFFF",
                "highlightColor": "#FACC15",
                "bgColor": "#0C0E12",
                "bgOpacity": 0.78,
                "borderRadius": 20.0,
                "paddingX": 32.0,
                "paddingY": 13.0,
                "maxWidthPct": 89.0,
                "outlineWidth": 0.0,
                "outlineColor": "#000000",
                "shadowEnabled": true,
                "yPercent": 80.0,
                "karaokeEnabled": false,
                "direction": "auto"
            },
            "defaultSegment": {
                "preset": "reels",
                "maxChars": 32,
                "maxLines": 2,
                "minDurationMs": 700,
                "maxDurationMs": 2800,
                "pauseSplitMs": 350,
                "direction": "auto"
            },
            "useHwEncoder": null,
            "forcePngOverlay": false,
            "rtlMarksInSrt": false,
            "threads": 4
        }"##;

        let parsed: AppSettings =
            serde_json::from_str(legacy_json).expect("deserialize legacy settings.json");
        assert_eq!(parsed.ui_language, "fa");
        assert_eq!(parsed.default_style.animation, SubtitleAnimation::None);
        assert!(parsed.default_style.dual_lang.is_none());
        assert_eq!(parsed.default_quality.preset, QualityPreset::Good);
        assert!(parsed.default_quality.target_size_mb.is_none());
        assert!(parsed.custom_style_presets.is_empty());
        assert!(parsed.context_phrases.is_empty());
        assert!(!parsed.legacy_migrated);
    }

    #[test]
    fn round_trip_new_contracts() {
        let mut style = SubtitleStyle::reels_pill(true);
        style.animation = SubtitleAnimation::ActiveWordPill;
        style.dual_lang = Some(DualLangSettings {
            enabled: true,
            secondary_style: SecondarySubtitleStyle::default(),
            gap_px: 8.0,
        });

        let preset = NamedStylePreset {
            id: "preset-1".to_string(),
            name: "Reels Dual".to_string(),
            style: style.clone(),
        };
        let json = serde_json::to_string(&preset).expect("serialize preset");
        assert!(json.contains("\"active_word_pill\""));
        let back: NamedStylePreset = serde_json::from_str(&json).expect("deserialize preset");
        assert_eq!(back.id, "preset-1");
        assert_eq!(back.style.animation, SubtitleAnimation::ActiveWordPill);
        let dual = back.style.dual_lang.expect("dual_lang present");
        assert!(dual.enabled);
        assert_eq!(dual.gap_px, 8.0);
        assert_eq!(dual.secondary_style.font_family, "Inter");

        let batch_item = BatchQueueItem {
            id: "b-1".to_string(),
            input_path: "/tmp/video.mp4".to_string(),
            file_name: "video.mp4".to_string(),
            output_path: Some("/tmp/video_sub.mp4".to_string()),
            action: BatchActionMode::TranscribeAndRender,
            status: BatchItemState::Transcribing,
            progress_pct: 42.5,
            message: Some("Working".to_string()),
            error: None,
        };
        let batch_json = serde_json::to_string(&batch_item).expect("serialize batch item");
        assert!(batch_json.contains("\"transcribe_and_render\""));
        assert!(batch_json.contains("\"transcribing\""));
        let batch_back: BatchQueueItem =
            serde_json::from_str(&batch_json).expect("deserialize batch item");
        assert_eq!(batch_back.status, BatchItemState::Transcribing);
        assert_eq!(batch_back.action, BatchActionMode::TranscribeAndRender);

        let evt = ProgressEvent::simple("download", 50.0, "halfway", None);
        assert!(evt.speed_mbps.is_none());
        assert!(evt.eta_seconds.is_none());
    }
}
