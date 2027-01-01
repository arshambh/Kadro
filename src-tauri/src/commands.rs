use crate::asr::{TranscribeParams, transcribe_pcm_file};
use crate::batch::BatchQueue;
use crate::downloader::{delete_model_pack, download_model_pack, list_models};
use crate::fonts::{
    delete_font_file, font_family_supports_persian, import_font_file, list_fonts_in_dir,
    read_font_as_base64,
};
use crate::logger::{AppLogger, LogEntry};
use crate::media::{
    check_ffmpeg, estimate_output_size, extract_audio_16k_f32, extract_audio_waveform,
    extract_frame_png_data_url, inspect_media,
};
use crate::models::{
    AppPathsInfo, AppSettings, BatchActionMode, BatchItemState, BatchQueueItem, ExportFormat,
    FfmpegStatus, FontInfo, MediaInfo, MigrationReport, ModelPackInfo, ProgressEvent,
    ProjectState, ProjectSummary, QualitySettings, RenderMode, RenderRequest, RenderResult,
    SegmentConfig, SizeEstimate, SubtitleCue, SubtitleStyle, TextDir, TranscribeRequest,
    TranscribeResult, UpdateCheckResult, WaveformData,
};
use crate::paths::{PortablePaths, open_folder_native};
use crate::projects::{
    delete_project_by_id, list_projects_in_dir, load_project_by_id, save_project_atomic,
};
use crate::renderer::render_subtitles;
use crate::subtitle::{
    merge_secondary_track, parse_subtitle_file_content, segment_words, to_ass_with_font_support,
    to_srt, to_vtt,
};
use crate::updater::{
    check_all_updates, download_and_install_ffmpeg, download_and_install_tinyasr_lib,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, State};

pub struct AppState {
    pub paths: PortablePaths,
    pub writable: bool,
    pub migration_report: MigrationReport,
    pub batch_queue: Mutex<BatchQueue>,
    pub cancel_flag: Arc<AtomicBool>,
    pub logger: AppLogger,
}

impl AppState {
    pub fn new(
        paths: PortablePaths,
        writable: bool,
        migration_report: MigrationReport,
        logger: AppLogger,
    ) -> Self {
        Self {
            paths,
            writable,
            migration_report,
            batch_queue: Mutex::new(BatchQueue::new()),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            logger,
        }
    }
}

pub fn load_settings_from_path(path: &Path) -> AppSettings {
    let Ok(text) = fs::read_to_string(path) else {
        return AppSettings::default();
    };
    serde_json::from_str(&text).unwrap_or_default()
}

pub fn save_settings_to_path(path: &Path, settings: &AppSettings) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|e| format!("Failed to create settings directory: {e}"))?;
    }
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {e}"))?;
    fs::write(&tmp, json.as_bytes()).map_err(|e| format!("Failed to write temp settings: {e}"))?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("Failed to atomically save settings: {e}"));
    }
    Ok(())
}

fn make_temp_job_dir(prefix: &str) -> Result<PathBuf, String> {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("tinysub_{prefix}_{nanos}"));
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create temp dir: {e}"))?;
    Ok(dir)
}

fn emit_progress(app: &AppHandle, event: ProgressEvent) {
    let _ = app.emit("job-progress", event);
}

fn read_text_utf8_lossy(path: &Path) -> Result<String, String> {
    let bytes =
        fs::read(path).map_err(|e| format!("Failed to read file {}: {e}", path.display()))?;
    Ok(match String::from_utf8(bytes) {
        Ok(s) => s,
        Err(e) => String::from_utf8_lossy(e.as_bytes()).into_owned(),
    })
}

#[tauri::command]
pub fn get_logs(state: State<'_, AppState>) -> Vec<LogEntry> {
    state.logger.get_all()
}

#[tauri::command]
pub fn clear_logs(state: State<'_, AppState>) {
    state.logger.clear();
    state.logger.info("log", "Logs cleared", None);
}

#[tauri::command]
pub fn get_log_file_path(state: State<'_, AppState>) -> Option<String> {
    state.logger.log_file_path()
}

#[tauri::command]
pub fn append_client_log(
    state: State<'_, AppState>,
    level: String,
    scope: String,
    message: String,
    detail: Option<String>,
) {
    state.logger.log(&level, &scope, message, detail);
}

#[tauri::command]
pub fn get_app_paths(state: State<'_, AppState>) -> AppPathsInfo {
    state
        .paths
        .to_info(state.writable, state.migration_report.clone())
}

#[tauri::command]
pub fn open_folder_in_explorer(state: State<'_, AppState>, kind: String) -> Result<(), String> {
    let target = match kind.trim().to_ascii_lowercase().as_str() {
        "app_root" => &state.paths.app_root,
        "core" => &state.paths.core_dir,
        "models" => &state.paths.models_dir,
        "fonts" => &state.paths.fonts_dir,
        "logs" => &state.paths.logs_dir,
        "projects" => &state.paths.projects_dir,
        _ => return Err(format!("Unknown portable folder kind: {kind}")),
    };
    open_folder_native(target)
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> AppSettings {
    let mut settings = load_settings_from_path(&state.paths.settings_file);
    settings.models_dir = None;
    settings
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: AppSettings) -> Result<(), String> {
    if !state.writable {
        return Err(format!(
            "Application folder is read-only ({}); cannot save settings.",
            state.paths.app_root.display()
        ));
    }
    let mut sanitized = settings;
    sanitized.legacy_migrated = true;
    sanitized.models_dir = None;

    save_settings_to_path(&state.paths.settings_file, &sanitized)?;
    state.logger.info(
        "settings",
        "Settings saved",
        Some(format!(
            "ui_lang={} lang={} pack={} force_png={} presets={} phrases={}",
            sanitized.ui_language,
            sanitized.preferred_language,
            sanitized.preferred_pack,
            sanitized.force_png_overlay,
            sanitized.custom_style_presets.len(),
            sanitized.context_phrases.len()
        )),
    );
    Ok(())
}

#[tauri::command]
pub fn get_core_dir_path(state: State<'_, AppState>) -> String {
    state.paths.core_dir.to_string_lossy().to_string()
}

#[tauri::command]
pub async fn check_for_updates(state: State<'_, AppState>) -> Result<UpdateCheckResult, String> {
    let models_dir = state.paths.models_dir.clone();
    let core_dir = state.paths.core_dir.clone();
    let logger = state.logger.clone();

    tauri::async_runtime::spawn_blocking(move || {
        Ok(check_all_updates(&models_dir, &core_dir, &logger))
    })
    .await
    .map_err(|e| format!("Update check worker panicked: {e}"))?
}

#[tauri::command]
pub async fn download_ffmpeg_bundle(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let core_dir = state.paths.core_dir.clone();
    let cancel = state.cancel_flag.clone();
    let logger = state.logger.clone();
    cancel.store(false, Ordering::Relaxed);
    let app_clone = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        download_and_install_ffmpeg(&core_dir, &cancel, &logger, |ev| {
            emit_progress(&app_clone, ev)
        })
    })
    .await
    .map_err(|e| format!("FFmpeg download worker panicked: {e}"))?
}

#[tauri::command]
pub fn restart_app(app: AppHandle) {
    app.restart();
}

#[tauri::command]
pub async fn download_tinyasr_bundle(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<String, String> {
    let core_dir = state.paths.core_dir.clone();
    let cancel = state.cancel_flag.clone();
    let logger = state.logger.clone();
    cancel.store(false, Ordering::Relaxed);
    let app_clone = app.clone();

    tauri::async_runtime::spawn_blocking(move || {
        download_and_install_tinyasr_lib(&core_dir, &cancel, &logger, |ev| {
            emit_progress(&app_clone, ev)
        })
    })
    .await
    .map_err(|e| format!("tinyasr download worker panicked: {e}"))?
}

#[tauri::command]
pub fn check_ffmpeg_status(state: State<'_, AppState>) -> FfmpegStatus {
    let settings = load_settings_from_path(&state.paths.settings_file);
    let status = check_ffmpeg(
        settings.custom_ffmpeg_path.as_deref(),
        settings.custom_ffprobe_path.as_deref(),
    );
    if status.found {
        state.logger.info(
            "ffmpeg",
            format!(
                "FFmpeg ready ({}, libass={}, overlay={}, hw={:?})",
                status.source, status.has_libass, status.has_overlay, status.hw_encoders
            ),
            status.ffmpeg_path.clone(),
        );
    } else {
        state.logger.warn(
            "ffmpeg",
            "FFmpeg or FFprobe not found",
            status.ffmpeg_path.clone(),
        );
    }
    status
}

#[tauri::command]
pub fn inspect_media_file(
    state: State<'_, AppState>,
    file_path: String,
) -> Result<MediaInfo, String> {
    state
        .logger
        .info("media", "Inspecting media file", Some(file_path.clone()));
    let settings = load_settings_from_path(&state.paths.settings_file);
    let status = check_ffmpeg(
        settings.custom_ffmpeg_path.as_deref(),
        settings.custom_ffprobe_path.as_deref(),
    );
    let ffprobe = status.ffprobe_path.ok_or_else(|| {
        let msg = "FFprobe not found. Configure FFmpeg path in Settings/Models.".to_string();
        state.logger.error("media", &msg, None);
        msg
    })?;
    let info = inspect_media(&ffprobe, &file_path).inspect_err(|e| {
        state
            .logger
            .error("media", "ffprobe inspection failed", Some(e.clone()));
    })?;
    if !info.has_audio {
        let msg = "Selected file has no audio stream to transcribe.".to_string();
        state.logger.warn("media", &msg, Some(file_path));
        return Err(msg);
    }
    state.logger.info(
        "media",
        format!(
            "Loaded {} ({}x{}, rot={}, {:.1}fps, {}ms, video={}, audio={})",
            info.file_name,
            info.display_width,
            info.display_height,
            info.rotation,
            info.fps,
            info.duration_ms,
            info.has_video,
            info.has_audio
        ),
        Some(file_path),
    );
    Ok(info)
}

#[tauri::command]
pub fn extract_preview_frame(
    state: State<'_, AppState>,
    file_path: String,
    time_ms: u64,
) -> Result<String, String> {
    let settings = load_settings_from_path(&state.paths.settings_file);
    let status = check_ffmpeg(
        settings.custom_ffmpeg_path.as_deref(),
        settings.custom_ffprobe_path.as_deref(),
    );
    let ffmpeg = status
        .ffmpeg_path
        .ok_or_else(|| "FFmpeg not found".to_string())?;
    let res = extract_frame_png_data_url(&ffmpeg, &file_path, time_ms, 960);
    match &res {
        Ok(_) => state.logger.info(
            "preview",
            format!("Extracted preview frame at {time_ms}ms"),
            Some(file_path),
        ),
        Err(e) => state.logger.warn(
            "preview",
            format!("Preview frame extraction failed at {time_ms}ms"),
            Some(e.clone()),
        ),
    }
    res
}

#[tauri::command]
pub fn list_model_packs(state: State<'_, AppState>) -> Result<Vec<ModelPackInfo>, String> {
    Ok(list_models(&state.paths.models_dir))
}

#[tauri::command]
pub fn get_models_dir_path(state: State<'_, AppState>) -> Result<String, String> {
    if state.writable {
        let _ = fs::create_dir_all(&state.paths.models_dir);
    }
    Ok(state.paths.models_dir.to_string_lossy().to_string())
}

#[tauri::command]
pub async fn download_model(
    app: AppHandle,
    state: State<'_, AppState>,
    file_name: String,
) -> Result<ModelPackInfo, String> {
    let dir = state.paths.models_dir.clone();
    let cancel = state.cancel_flag.clone();
    let logger = state.logger.clone();
    cancel.store(false, Ordering::Relaxed);
    let app_clone = app.clone();

    logger.info(
        "download",
        format!("Starting download for {file_name}"),
        Some(format!("target_dir={}", dir.display())),
    );

    tauri::async_runtime::spawn_blocking(move || {
        download_model_pack(&dir, &file_name, &cancel, &logger, |ev| {
            emit_progress(&app_clone, ev)
        })
    })
    .await
    .map_err(|e| format!("Download worker panicked: {e}"))?
}

#[tauri::command]
pub fn delete_model(state: State<'_, AppState>, file_name: String) -> Result<(), String> {
    delete_model_pack(&state.paths.models_dir, &file_name).inspect_err(|e| {
        state
            .logger
            .error("download", format!("Failed to delete {file_name}"), Some(e.clone()));
    })?;
    state
        .logger
        .info("download", format!("Deleted model pack {file_name}"), None);
    Ok(())
}

#[tauri::command]
pub fn list_fonts(state: State<'_, AppState>) -> Result<Vec<FontInfo>, String> {
    Ok(list_fonts_in_dir(&state.paths.fonts_dir))
}

#[tauri::command]
pub fn import_font(state: State<'_, AppState>, source_path: String) -> Result<FontInfo, String> {
    let info = import_font_file(&state.paths.fonts_dir, Path::new(&source_path)).inspect_err(
        |e| {
            state
                .logger
                .error("fonts", "Failed to import font", Some(e.clone()));
        },
    )?;
    state.logger.info(
        "fonts",
        format!(
            "Imported font '{}' ({}, persian={})",
            info.family, info.file_name, info.supports_persian_arabic
        ),
        Some(info.file_path.clone()),
    );
    Ok(info)
}

#[tauri::command]
pub fn delete_font(state: State<'_, AppState>, file_name: String) -> Result<(), String> {
    delete_font_file(&state.paths.fonts_dir, &file_name).inspect_err(|e| {
        state
            .logger
            .error("fonts", format!("Failed to delete font {file_name}"), Some(e.clone()));
    })?;
    state
        .logger
        .info("fonts", format!("Deleted custom font {file_name}"), None);
    Ok(())
}

#[tauri::command]
pub fn read_font_base64(state: State<'_, AppState>, file_name: String) -> Result<String, String> {
    read_font_as_base64(&state.paths.fonts_dir, &file_name)
}

#[tauri::command]
pub fn import_subtitle_file(
    state: State<'_, AppState>,
    file_path: String,
    direction: Option<TextDir>,
) -> Result<Vec<SubtitleCue>, String> {
    let path = Path::new(&file_path);
    let content = read_text_utf8_lossy(path)?;
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let cues = parse_subtitle_file_content(&content, ext, direction.unwrap_or(TextDir::Auto))
        .inspect_err(|e| {
            state
                .logger
                .error("subtitle", "Failed to import subtitle file", Some(e.clone()));
        })?;
    state.logger.info(
        "subtitle",
        format!("Imported {} subtitle cues (.{ext})", cues.len()),
        Some(file_path),
    );
    Ok(cues)
}

#[tauri::command]
pub fn import_secondary_subtitle_file(
    state: State<'_, AppState>,
    file_path: String,
    mut primary_cues: Vec<SubtitleCue>,
    direction: Option<TextDir>,
) -> Result<Vec<SubtitleCue>, String> {
    let path = Path::new(&file_path);
    let content = read_text_utf8_lossy(path)?;
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let dir_override = direction.unwrap_or(TextDir::Auto);
    let secondary = parse_subtitle_file_content(&content, ext, dir_override).inspect_err(|e| {
        state.logger.error(
            "subtitle",
            "Failed to import secondary subtitle file",
            Some(e.clone()),
        );
    })?;
    merge_secondary_track(&mut primary_cues, &secondary, dir_override);
    let matched = primary_cues
        .iter()
        .filter(|c| {
            c.secondary_text
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty())
        })
        .count();
    state.logger.info(
        "subtitle",
        format!(
            "Merged secondary track ({} cues -> {matched}/{} matched)",
            secondary.len(),
            primary_cues.len()
        ),
        Some(file_path),
    );
    Ok(primary_cues)
}

#[tauri::command]
pub fn save_project(
    state: State<'_, AppState>,
    project: ProjectState,
) -> Result<ProjectSummary, String> {
    save_project_atomic(&state.paths.projects_dir, &project).inspect_err(|e| {
        state
            .logger
            .error("projects", "Failed to save project", Some(e.clone()));
    })
}

#[tauri::command]
pub fn list_projects(state: State<'_, AppState>) -> Result<Vec<ProjectSummary>, String> {
    list_projects_in_dir(&state.paths.projects_dir)
}

#[tauri::command]
pub fn load_project(state: State<'_, AppState>, id: String) -> Result<ProjectState, String> {
    let proj = load_project_by_id(&state.paths.projects_dir, &id)?;
    state.logger.info(
        "projects",
        format!("Loaded project '{}' ({} cues)", proj.name, proj.cues.len()),
        Some(proj.id.clone()),
    );
    Ok(proj)
}

#[tauri::command]
pub fn delete_project(state: State<'_, AppState>, id: String) -> Result<(), String> {
    delete_project_by_id(&state.paths.projects_dir, &id)?;
    state
        .logger
        .info("projects", format!("Deleted project {id}"), None);
    Ok(())
}

#[tauri::command]
pub async fn extract_waveform(
    _app: AppHandle,
    state: State<'_, AppState>,
    file_path: String,
    buckets: Option<usize>,
) -> Result<WaveformData, String> {
    let settings = load_settings_from_path(&state.paths.settings_file);
    let status = check_ffmpeg(
        settings.custom_ffmpeg_path.as_deref(),
        settings.custom_ffprobe_path.as_deref(),
    );
    let ffmpeg = status
        .ffmpeg_path
        .ok_or_else(|| "FFmpeg not found".to_string())?;
    let ffprobe = status.ffprobe_path;
    let bucket_count = buckets.unwrap_or(1000).clamp(16, 10_000);
    let logger = state.logger.clone();

    tauri::async_runtime::spawn_blocking(move || {
        let duration_ms = ffprobe
            .as_deref()
            .and_then(|probe| inspect_media(probe, &file_path).ok())
            .map_or(0, |info| info.duration_ms);

        let mut data = extract_audio_waveform(
            Path::new(&ffmpeg),
            Path::new(&file_path),
            duration_ms,
            bucket_count,
        )
        .inspect_err(|e| {
            logger.warn("waveform", "Waveform extraction failed", Some(e.clone()));
        })?;

        if data.duration_ms == 0 && data.sample_count > 0 {
            data.duration_ms = ((data.sample_count as f64 / 4000.0) * 1000.0).round() as u64;
        }
        Ok(data)
    })
    .await
    .map_err(|e| format!("Waveform worker panicked: {e}"))?
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn estimate_render_size(
    duration_ms: u64,
    width: u32,
    height: u32,
    fps: f64,
    quality: QualitySettings,
    audio_bitrate_kbps: Option<u32>,
    source_size_bytes: Option<u64>,
    mode: RenderMode,
) -> SizeEstimate {
    estimate_output_size(
        duration_ms,
        width,
        height,
        fps,
        &quality,
        audio_bitrate_kbps.unwrap_or(128),
        source_size_bytes,
        mode,
    )
}

#[tauri::command]
pub fn batch_add_items(
    state: State<'_, AppState>,
    paths: Vec<String>,
    output_dir: Option<String>,
    action: BatchActionMode,
) -> Result<Vec<BatchQueueItem>, String> {
    let mut queue = state
        .batch_queue
        .lock()
        .map_err(|_| "Batch queue lock poisoned".to_string())?;
    let out_dir_path = output_dir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(PathBuf::from);
    let added = queue.enqueue(paths, out_dir_path.as_deref(), action);
    state.logger.info(
        "batch",
        format!("Enqueued {} batch item(s) ({action:?})", added.len()),
        None,
    );
    Ok(queue.items())
}

#[tauri::command]
pub fn batch_get_queue(state: State<'_, AppState>) -> Vec<BatchQueueItem> {
    state
        .batch_queue
        .lock()
        .map(|q| q.items())
        .unwrap_or_default()
}

#[tauri::command]
pub fn batch_update_item_status(
    state: State<'_, AppState>,
    id: String,
    status: BatchItemState,
    progress_pct: f32,
    message: Option<String>,
    error: Option<String>,
) -> Vec<BatchQueueItem> {
    let Ok(mut queue) = state.batch_queue.lock() else {
        return Vec::new();
    };
    queue.update_status(&id, status, progress_pct, message, error);
    queue.items()
}

#[tauri::command]
pub fn batch_remove_item(state: State<'_, AppState>, id: String) -> Vec<BatchQueueItem> {
    let Ok(mut queue) = state.batch_queue.lock() else {
        return Vec::new();
    };
    queue.remove(&id);
    queue.items()
}

#[tauri::command]
pub fn batch_clear_completed(state: State<'_, AppState>) -> Vec<BatchQueueItem> {
    let Ok(mut queue) = state.batch_queue.lock() else {
        return Vec::new();
    };
    queue.clear_completed();
    queue.items()
}

#[tauri::command]
pub fn batch_cancel_pending(state: State<'_, AppState>) -> Vec<BatchQueueItem> {
    state.cancel_flag.store(true, Ordering::Relaxed);
    let Ok(mut queue) = state.batch_queue.lock() else {
        return Vec::new();
    };
    queue.cancel_remaining();
    state
        .logger
        .warn("batch", "Cancelled pending batch queue items", None);
    queue.items()
}

#[tauri::command]
pub fn cancel_active_job(state: State<'_, AppState>) {
    state.cancel_flag.store(true, Ordering::Relaxed);
    state
        .logger
        .warn("job", "Cancellation requested by user", None);
}

#[tauri::command]
pub async fn transcribe_media(
    app: AppHandle,
    state: State<'_, AppState>,
    request: TranscribeRequest,
) -> Result<TranscribeResult, String> {
    let settings = load_settings_from_path(&state.paths.settings_file);
    let models_dir = state.paths.models_dir.clone();
    let status = check_ffmpeg(
        settings.custom_ffmpeg_path.as_deref(),
        settings.custom_ffprobe_path.as_deref(),
    );
    let ffmpeg = status
        .ffmpeg_path
        .ok_or_else(|| "FFmpeg not found".to_string())?;
    let ffprobe = status
        .ffprobe_path
        .ok_or_else(|| "FFprobe not found".to_string())?;

    let info = inspect_media(&ffprobe, &request.input_path)?;
    if !info.has_audio {
        return Err("Selected file has no audio stream.".to_string());
    }

    let cancel = state.cancel_flag.clone();
    let logger = state.logger.clone();
    cancel.store(false, Ordering::Relaxed);
    let app_clone = app.clone();
    let threads = settings.threads;

    let pack_local_name = request
        .pack_file
        .strip_suffix(".gz")
        .unwrap_or(&request.pack_file)
        .to_string();

    logger.info(
        "asr",
        format!(
            "Starting transcription: lang={} pack={} beam={} context_phrases={}",
            request.language,
            pack_local_name,
            request.beam.unwrap_or(tinyasr::DEFAULT_BEAM),
            request.context_phrases.len()
        ),
        Some(request.input_path.clone()),
    );

    tauri::async_runtime::spawn_blocking(move || {
        let temp_dir = make_temp_job_dir("asr")?;
        let pcm_path = temp_dir.join("audio_16k.f32le");

        emit_progress(
            &app_clone,
            ProgressEvent::simple(
                "extract",
                25.0,
                "Extracting 16 kHz mono audio...",
                Some(info.file_name.clone()),
            ),
        );
        logger.info(
            "extract",
            "Extracting 16 kHz mono PCM (f32le)",
            Some(info.file_name.clone()),
        );

        let extract_res = extract_audio_16k_f32(&ffmpeg, &request.input_path, &pcm_path);
        if let Err(e) = extract_res {
            logger.error("extract", "Audio extraction failed", Some(e.clone()));
            let _ = fs::remove_dir_all(&temp_dir);
            return Err(e);
        }

        emit_progress(
            &app_clone,
            ProgressEvent::simple("extract", 100.0, "Audio extracted", None),
        );
        logger.info("extract", "Audio extraction complete", None);

        let params = TranscribeParams {
            pcm_path: &pcm_path,
            models_dir: &models_dir,
            pack_local_name: &pack_local_name,
            requested_lang: &request.language,
            beam: request.beam.unwrap_or(tinyasr::DEFAULT_BEAM),
            threads,
            segment_config: &request.segment_config,
            context_phrases: &request.context_phrases,
            context_score: request.context_score,
        };
        let res = transcribe_pcm_file(&params, &cancel, |ev| emit_progress(&app_clone, ev));

        match &res {
            Ok(r) => logger.info(
                "asr",
                format!(
                    "Transcription finished: {} cues, {} words, detected={}",
                    r.cues.len(),
                    r.raw_words.len(),
                    r.detected_language
                ),
                r.language_confidence
                    .map(|c| format!("confidence={:.1}%", c * 100.0)),
            ),
            Err(e) => logger.error("asr", "Transcription failed", Some(e.clone())),
        }

        let _ = fs::remove_dir_all(&temp_dir);
        res
    })
    .await
    .map_err(|e| format!("Transcription worker panicked: {e}"))?
}

#[tauri::command]
pub fn resegment_words(
    state: State<'_, AppState>,
    words: Vec<crate::models::WordTiming>,
    config: SegmentConfig,
    lang: String,
) -> Vec<SubtitleCue> {
    let cues = segment_words(&words, &config, &lang);
    state.logger.info(
        "subtitle",
        format!(
            "Re-segmented {} words into {} cues ({lang})",
            words.len(),
            cues.len()
        ),
        None,
    );
    cues
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn export_subtitle_file(
    state: State<'_, AppState>,
    path: String,
    format: ExportFormat,
    cues: Vec<SubtitleCue>,
    style: SubtitleStyle,
    video_width: u32,
    video_height: u32,
    rtl_marks_in_srt: bool,
) -> Result<(), String> {
    let content = match format {
        ExportFormat::Srt => to_srt(&cues, rtl_marks_in_srt),
        ExportFormat::Vtt => to_vtt(&cues),
        ExportFormat::Ass => {
            let primary_ok = font_family_supports_persian(&state.paths.fonts_dir, &style.font_family);
            let secondary_ok = style.dual_lang.as_ref().is_none_or(|d| {
                font_family_supports_persian(&state.paths.fonts_dir, &d.secondary_style.font_family)
            });
            to_ass_with_font_support(
                &cues,
                &style,
                video_width.max(320),
                video_height.max(240),
                primary_ok,
                secondary_ok,
            )
        }
    };
    let target = Path::new(&path);
    if let Some(parent) = target.parent() {
        let _ = fs::create_dir_all(parent);
    }
    fs::write(target, content.as_bytes()).map_err(|e| {
        let msg = format!("Failed to write subtitle file: {e}");
        state.logger.error("export", &msg, Some(path.clone()));
        msg
    })?;
    state.logger.info(
        "export",
        format!("Exported {:?} ({} cues)", format, cues.len()),
        Some(path),
    );
    Ok(())
}

#[tauri::command]
pub async fn render_video_subtitles(
    app: AppHandle,
    state: State<'_, AppState>,
    mut request: RenderRequest,
) -> Result<RenderResult, String> {
    let settings = load_settings_from_path(&state.paths.settings_file);
    let ffmpeg_status = check_ffmpeg(
        settings.custom_ffmpeg_path.as_deref(),
        settings.custom_ffprobe_path.as_deref(),
    );
    let fonts_dir = state.paths.fonts_dir.clone();

    if request.primary_font_supports_persian.is_none() {
        request.primary_font_supports_persian = Some(font_family_supports_persian(
            &fonts_dir,
            &request.style.font_family,
        ));
    }
    if request.secondary_font_supports_persian.is_none() {
        let sec_ok = request.style.dual_lang.as_ref().is_none_or(|d| {
            font_family_supports_persian(&fonts_dir, &d.secondary_style.font_family)
        });
        request.secondary_font_supports_persian = Some(sec_ok);
    }

    let cancel = state.cancel_flag.clone();
    let logger = state.logger.clone();
    cancel.store(false, Ordering::Relaxed);
    let app_clone = app.clone();

    logger.info(
        "render",
        format!(
            "Starting render: mode={:?} quality={:?} cues={} strips={} hw={:?}",
            request.mode,
            request.quality.as_ref().map(|q| q.preset),
            request.cues.len(),
            request.strips.as_ref().map_or(0, |s| s.len()),
            request.hw_encoder
        ),
        Some(request.input_path.clone()),
    );

    tauri::async_runtime::spawn_blocking(move || {
        let temp_dir = make_temp_job_dir("render")?;
        let res = render_subtitles(
            &ffmpeg_status,
            Some(fonts_dir.as_path()),
            &temp_dir,
            &request,
            &cancel,
            |ev| emit_progress(&app_clone, ev),
        );
        match &res {
            Ok(r) => logger.info(
                "render",
                format!(
                    "Render complete: strategy={} encoder={} verified={}",
                    r.strategy_used, r.encoder_used, r.verified
                ),
                Some(r.output_path.clone()),
            ),
            Err(e) => logger.error("render", "Render failed", Some(e.clone())),
        }
        let _ = fs::remove_dir_all(&temp_dir);
        res
    })
    .await
    .map_err(|e| format!("Render worker panicked: {e}"))?
}
