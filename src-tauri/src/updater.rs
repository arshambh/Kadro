use crate::downloader::read_model_manifest;
use crate::logger::AppLogger;
use crate::media::prepare_command;
use crate::models::{
    FfmpegUpdateInfo, ModelUpdateInfo, ProgressEvent, TinyAsrUpdateInfo, UpdateCheckResult,
    builtin_model_catalog,
};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const PINNED_TINYASR_COMMIT: &str = "c2e03f26442ab2e4b9e14c3919a85eede2f86d84";
const TINYASR_REPO_URL: &str = "https://github.com/dkaraush/tinyasr";
const FFMPEG_RELEASE_API: &str = "https://api.github.com/repos/GyanD/codexffmpeg/releases/latest";
const KADRO_RELEASES_API: &str = "https://api.github.com/repos/arshambh/Kadro/releases?per_page=10";
const TINYASR_COMMIT_API: &str = "https://api.github.com/repos/dkaraush/tinyasr/commits?path=src&per_page=1";
const HF_MODELS_TREE_API: &str =
    "https://huggingface.co/api/models/TelegramMessenger/TinyASR/tree/main/models";

/// Returns the portable `core/` directory right beside the application root.
pub fn bundled_core_dir() -> PathBuf {
    crate::paths::resolve_app_root().join("core")
}

pub fn compute_speed_and_eta(
    downloaded_bytes: u64,
    total_bytes: u64,
    elapsed_secs: f64,
) -> (Option<f64>, Option<u64>) {
    if elapsed_secs <= 0.05 || downloaded_bytes == 0 {
        return (None, None);
    }
    let bytes_per_sec = downloaded_bytes as f64 / elapsed_secs;
    if !bytes_per_sec.is_finite() || bytes_per_sec <= 0.0 {
        return (None, None);
    }
    let speed_mbps = bytes_per_sec / (1024.0 * 1024.0);
    let eta_seconds = if total_bytes > downloaded_bytes {
        Some(((total_bytes - downloaded_bytes) as f64 / bytes_per_sec).ceil() as u64)
    } else if total_bytes > 0 {
        Some(0)
    } else {
        None
    };
    (Some(speed_mbps), eta_seconds)
}

fn exe_name(base: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

pub fn read_installed_ffmpeg_tag(core_dir: &Path) -> Option<String> {
    fs::read_to_string(core_dir.join("version.txt"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn http_agent(timeout_secs: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(timeout_secs)))
        .build()
        .into()
}

fn fetch_json(url: &str, timeout_secs: u64) -> Result<Value, String> {
    let agent = http_agent(timeout_secs);
    let resp = agent
        .get(url)
        .header("User-Agent", "TinySub/0.1")
        .header("Accept", "application/json")
        .call()
        .map_err(|e| format!("HTTP request failed: {e}"))?;
    let body = resp
        .into_body()
        .read_to_string()
        .map_err(|e| format!("Failed reading response body: {e}"))?;
    serde_json::from_str(&body).map_err(|e| format!("Failed parsing JSON: {e}"))
}

fn parse_ffmpeg_release(val: &Value) -> (Option<String>, Option<String>, Option<u64>) {
    let tag = val
        .get("tag_name")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string());

    let mut url: Option<String> = None;
    let mut size: Option<u64> = None;

    if let Some(assets) = val.get("assets").and_then(|v| v.as_array()) {
        // Prefer essentials_build.zip on Windows (smaller, includes libx264, libass, overlay, HW encoders).
        for asset in assets {
            let name = asset
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if name.ends_with("essentials_build.zip") {
                url = asset
                    .get("browser_download_url")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                size = asset.get("size").and_then(|v| v.as_u64());
                break;
            }
        }
    }
    (tag, url, size)
}

fn check_ffmpeg_update(core_dir: &Path, logger: &AppLogger) -> FfmpegUpdateInfo {
    let ffmpeg_bin = core_dir.join(exe_name("ffmpeg"));
    let ffprobe_bin = core_dir.join(exe_name("ffprobe"));
    let installed_in_core = ffmpeg_bin.is_file() && ffprobe_bin.is_file();
    let installed_tag = if installed_in_core {
        read_installed_ffmpeg_tag(core_dir)
    } else {
        None
    };

    let (latest_tag, download_url, download_size_bytes, error) = if cfg!(windows) {
        match fetch_json(FFMPEG_RELEASE_API, 12) {
            Ok(json) => {
                let (t, u, s) = parse_ffmpeg_release(&json);
                (t, u, s, None)
            }
            Err(e) => {
                logger.warn("updater", "FFmpeg release check failed", Some(e.clone()));
                (None, None, None, Some(e))
            }
        }
    } else {
        (None, None, None, None)
    };

    let update_available = match (&installed_tag, &latest_tag) {
        (Some(cur), Some(lat)) => installed_in_core && cur != lat,
        _ => false,
    };

    let needs_download = cfg!(windows) && !installed_in_core && download_url.is_some();

    logger.info(
        "updater",
        format!(
            "FFmpeg check: core_installed={installed_in_core} installed={installed_tag:?} latest={latest_tag:?} update={update_available}"
        ),
        Some(core_dir.display().to_string()),
    );

    FfmpegUpdateInfo {
        installed_in_core,
        installed_tag,
        latest_tag,
        download_url,
        download_size_bytes,
        update_available,
        needs_download,
        core_dir: core_dir.to_string_lossy().to_string(),
        error,
    }
}

fn check_tinyasr_update(logger: &AppLogger) -> TinyAsrUpdateInfo {
    match fetch_json(TINYASR_COMMIT_API, 12) {
        Ok(raw_json) => {
            let json = raw_json
                .as_array()
                .and_then(|arr| arr.first())
                .unwrap_or(&raw_json);
            let latest_commit = json
                .get("sha")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let latest_date = json
                .get("commit")
                .and_then(|c| c.get("committer"))
                .and_then(|c| c.get("date"))
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            let latest_message = json
                .get("commit")
                .and_then(|c| c.get("message"))
                .and_then(|v| v.as_str())
                .and_then(|s| s.lines().next())
                .map(|s| s.to_string());
            let update_available = latest_commit
                .as_deref()
                .is_some_and(|sha| sha != PINNED_TINYASR_COMMIT);

            logger.info(
                "updater",
                format!(
                    "tinyasr check: current={} latest={} update={update_available}",
                    &PINNED_TINYASR_COMMIT[..7],
                    latest_commit
                        .as_deref()
                        .map(|s| &s[..s.len().min(7)])
                        .unwrap_or("?")
                ),
                latest_message.clone(),
            );

            TinyAsrUpdateInfo {
                current_commit: PINNED_TINYASR_COMMIT.to_string(),
                latest_commit,
                latest_date,
                latest_message,
                update_available,
                repo_url: TINYASR_REPO_URL.to_string(),
                error: None,
            }
        }
        Err(e) => {
            logger.warn("updater", "tinyasr commit check failed", Some(e.clone()));
            TinyAsrUpdateInfo {
                current_commit: PINNED_TINYASR_COMMIT.to_string(),
                latest_commit: None,
                latest_date: None,
                latest_message: None,
                update_available: false,
                repo_url: TINYASR_REPO_URL.to_string(),
                error: Some(e),
            }
        }
    }
}

fn check_models_update(models_dir: &Path, logger: &AppLogger) -> Vec<ModelUpdateInfo> {
    let manifest = read_model_manifest(models_dir);
    let mut remote_map: HashMap<String, (String, Option<u64>)> = HashMap::new();

    match fetch_json(HF_MODELS_TREE_API, 12) {
        Ok(Value::Array(items)) => {
            for item in items {
                let Some(path) = item.get("path").and_then(|v| v.as_str()) else {
                    continue;
                };
                let file_name = path.rsplit('/').next().unwrap_or(path).to_string();
                let oid = item
                    .get("lfs")
                    .and_then(|l| l.get("oid"))
                    .and_then(|v| v.as_str())
                    .or_else(|| item.get("oid").and_then(|v| v.as_str()))
                    .map(|s| s.to_string());
                let size = item
                    .get("lfs")
                    .and_then(|l| l.get("size"))
                    .and_then(|v| v.as_u64())
                    .or_else(|| item.get("size").and_then(|v| v.as_u64()));
                if let Some(id) = oid {
                    remote_map.insert(file_name, (id, size));
                }
            }
            logger.info(
                "updater",
                format!("Checked {} remote model entries from Hugging Face", remote_map.len()),
                None,
            );
        }
        Ok(_) => {
            logger.warn("updater", "Unexpected response format from Hugging Face models API", None);
        }
        Err(e) => {
            logger.warn("updater", "Hugging Face model update check failed", Some(e));
        }
    }

    let mut out = Vec::new();
    for entry in builtin_model_catalog() {
        let local_path = models_dir.join(&entry.local_name);
        let installed = local_path.is_file()
            && fs::metadata(&local_path).is_ok_and(|m| m.len() > 0);
        let required = entry.kind == "vad";
        let installed_oid = manifest
            .get(&entry.file_name)
            .map(|m| m.oid.clone());
        let remote = remote_map.get(&entry.file_name);
        let latest_oid = remote.map(|(oid, _)| oid.clone());
        let remote_size_bytes = remote.and_then(|(_, sz)| *sz);

        // Only flag an update when we have BOTH a recorded installed OID and a different remote OID.
        let update_available = match (&installed_oid, &latest_oid) {
            (Some(cur), Some(lat)) => installed && cur != lat,
            _ => false,
        };

        if required || installed || update_available {
            out.push(ModelUpdateInfo {
                file_name: entry.file_name,
                local_name: entry.local_name,
                display_name: entry.display_name,
                installed,
                required,
                update_available,
                installed_oid,
                latest_oid,
                remote_size_bytes,
            });
        }
    }
    out
}

pub fn check_all_updates(models_dir: &Path, core_dir: &Path, logger: &AppLogger) -> UpdateCheckResult {
    logger.info("updater", "Checking for FFmpeg, model, and tinyasr updates...", None);
    let ffmpeg = check_ffmpeg_update(core_dir, logger);
    let models = check_models_update(models_dir, logger);
    let tinyasr = check_tinyasr_update(logger);

    let has_any_action = ffmpeg.needs_download
        || ffmpeg.update_available
        || tinyasr.update_available
        || models.iter().any(|m| (m.required && !m.installed) || m.update_available);

    let checked_at_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);

    logger.info(
        "updater",
        format!("Update check finished (has_any_action={has_any_action})"),
        None,
    );

    UpdateCheckResult {
        checked_at_ms,
        ffmpeg,
        models,
        tinyasr,
        has_any_action,
    }
}

fn find_file_recursive(root: &Path, target_name: &str) -> Option<PathBuf> {
    let entries = fs::read_dir(root).ok()?;
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file()
            && p.file_name()
                .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(target_name))
        {
            return Some(p);
        } else if p.is_dir()
            && let Some(found) = find_file_recursive(&p, target_name)
        {
            return Some(found);
        }
    }
    None
}

/// Downloads the latest portable Windows FFmpeg & FFprobe build from GyanD/codexffmpeg and
/// extracts `ffmpeg.exe` + `ffprobe.exe` directly into `<exe_dir>/core/`.
pub fn download_and_install_ffmpeg<F>(
    core_dir: &Path,
    cancel_flag: &Arc<AtomicBool>,
    logger: &AppLogger,
    mut on_progress: F,
) -> Result<String, String>
where
    F: FnMut(ProgressEvent),
{
    if !cfg!(windows) {
        return Err(
            "Automatic portable FFmpeg download is currently Windows-only. Install ffmpeg via Homebrew or your package manager."
                .to_string(),
        );
    }

    fs::create_dir_all(core_dir)
        .map_err(|e| format!("Failed to create core directory {}: {e}", core_dir.display()))?;

    on_progress(ProgressEvent::simple(
        "ffmpeg",
        2.0,
        "Fetching latest FFmpeg release info...",
        None,
    ));

    let release_json = fetch_json(FFMPEG_RELEASE_API, 20)?;
    let (tag_opt, url_opt, size_opt) = parse_ffmpeg_release(&release_json);
    let tag = tag_opt.unwrap_or_else(|| "latest".to_string());
    let url = url_opt
        .ok_or_else(|| "No essentials_build.zip asset found in FFmpeg release".to_string())?;

    logger.info(
        "ffmpeg",
        format!("Downloading FFmpeg {tag} into {}", core_dir.display()),
        Some(url.clone()),
    );

    let temp_root = std::env::temp_dir().join(format!(
        "tinysub_ffmpeg_{}",
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    fs::create_dir_all(&temp_root)
        .map_err(|e| format!("Failed to create temp folder for FFmpeg download: {e}"))?;
    let zip_path = temp_root.join("ffmpeg.zip");
    let extract_dir = temp_root.join("extracted");

    let agent = http_agent(600);
    let resp = agent
        .get(&url)
        .header("User-Agent", "TinySub/0.1")
        .call()
        .map_err(|e| {
            let _ = fs::remove_dir_all(&temp_root);
            format!("FFmpeg download failed: {e}")
        })?;

    let total_bytes = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .or(size_opt)
        .unwrap_or(120 * 1024 * 1024);

    let mut reader = resp.into_body().into_reader();
    let mut out = File::create(&zip_path)
        .map_err(|e| {
            let _ = fs::remove_dir_all(&temp_root);
            format!("Failed to create temp FFmpeg zip: {e}")
        })?;

    let mut buf = vec![0u8; 64 * 1024];
    let mut downloaded = 0u64;
    let start_time = Instant::now();
    let mut last_emit = Instant::now()
        .checked_sub(Duration::from_millis(200))
        .unwrap_or(start_time);

    loop {
        if cancel_flag.load(Ordering::Relaxed) {
            drop(out);
            let _ = fs::remove_dir_all(&temp_root);
            logger.warn("ffmpeg", "FFmpeg download cancelled", None);
            return Err("Cancelled".to_string());
        }
        let n = reader.read(&mut buf).map_err(|e| {
            let _ = fs::remove_dir_all(&temp_root);
            format!("FFmpeg download stream error: {e}")
        })?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n]).map_err(|e| {
            let _ = fs::remove_dir_all(&temp_root);
            format!("Failed writing FFmpeg zip: {e}")
        })?;
        downloaded += n as u64;
        if last_emit.elapsed() >= Duration::from_millis(150) || downloaded >= total_bytes {
            let elapsed_secs = start_time.elapsed().as_secs_f64();
            let (speed_mbps, eta_seconds) =
                compute_speed_and_eta(downloaded, total_bytes, elapsed_secs);
            let pct = (downloaded as f32 / total_bytes.max(1) as f32 * 80.0).clamp(2.0, 80.0);
            on_progress(ProgressEvent {
                stage: "ffmpeg".to_string(),
                percent: pct,
                message: format!("Downloading FFmpeg {tag}..."),
                detail: Some(format!(
                    "{:.1} / {:.1} MiB",
                    downloaded as f64 / (1024.0 * 1024.0),
                    total_bytes as f64 / (1024.0 * 1024.0)
                )),
                speed_mbps,
                eta_seconds,
            });
            last_emit = Instant::now();
        }
    }
    out.flush().map_err(|e| format!("Flush error: {e}"))?;
    drop(out);

    on_progress(ProgressEvent::simple(
        "ffmpeg",
        84.0,
        "Extracting ffmpeg.exe & ffprobe.exe...",
        None,
    ));
    logger.info(
        "ffmpeg",
        format!(
            "Downloaded FFmpeg archive ({:.1} MiB), extracting...",
            downloaded as f64 / (1024.0 * 1024.0)
        ),
        None,
    );

    fs::create_dir_all(&extract_dir)
        .map_err(|e| format!("Failed creating extract dir: {e}"))?;

    // Extract using built-in PowerShell Expand-Archive (Windows 10/11), zero extra crates needed.
    let ps_script = format!(
        "Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force",
        zip_path.to_string_lossy().replace('\'', "''"),
        extract_dir.to_string_lossy().replace('\'', "''")
    );
    let unzip = prepare_command("powershell")
        .args(["-NoProfile", "-Command", &ps_script])
        .output()
        .map_err(|e| {
            let _ = fs::remove_dir_all(&temp_root);
            format!("Failed to launch PowerShell Expand-Archive: {e}")
        })?;

    if !unzip.status.success() {
        let stderr = String::from_utf8_lossy(&unzip.stderr).to_string();
        let _ = fs::remove_dir_all(&temp_root);
        return Err(format!("Failed to extract FFmpeg archive: {stderr}"));
    }

    let src_ffmpeg = find_file_recursive(&extract_dir, "ffmpeg.exe")
        .ok_or_else(|| {
            let _ = fs::remove_dir_all(&temp_root);
            "ffmpeg.exe not found inside downloaded archive".to_string()
        })?;
    let src_ffprobe = find_file_recursive(&extract_dir, "ffprobe.exe")
        .ok_or_else(|| {
            let _ = fs::remove_dir_all(&temp_root);
            "ffprobe.exe not found inside downloaded archive".to_string()
        })?;

    let dst_ffmpeg = core_dir.join("ffmpeg.exe");
    let dst_ffprobe = core_dir.join("ffprobe.exe");

    // Copy + replace atomically (move may fail across drives on Windows).
    let tmp_ffmpeg = core_dir.join("ffmpeg.exe.new");
    let tmp_ffprobe = core_dir.join("ffprobe.exe.new");
    fs::copy(&src_ffmpeg, &tmp_ffmpeg)
        .map_err(|e| format!("Failed copying ffmpeg.exe to core/: {e}"))?;
    fs::copy(&src_ffprobe, &tmp_ffprobe)
        .map_err(|e| format!("Failed copying ffprobe.exe to core/: {e}"))?;

    if dst_ffmpeg.exists() {
        let _ = fs::remove_file(&dst_ffmpeg);
    }
    if dst_ffprobe.exists() {
        let _ = fs::remove_file(&dst_ffprobe);
    }
    fs::rename(&tmp_ffmpeg, &dst_ffmpeg)
        .map_err(|e| format!("Failed finalizing ffmpeg.exe: {e}"))?;
    fs::rename(&tmp_ffprobe, &dst_ffprobe)
        .map_err(|e| format!("Failed finalizing ffprobe.exe: {e}"))?;

    fs::write(core_dir.join("version.txt"), format!("{tag}\n").as_bytes())
        .map_err(|e| format!("Failed writing core/version.txt: {e}"))?;

    let _ = fs::remove_dir_all(&temp_root);

    logger.info(
        "ffmpeg",
        format!("Installed portable FFmpeg {tag} in {}", core_dir.display()),
        Some(dst_ffmpeg.display().to_string()),
    );
    on_progress(ProgressEvent::simple(
        "ffmpeg",
        100.0,
        format!("FFmpeg {tag} installed in core/"),
        Some(core_dir.display().to_string()),
    ));

    Ok(tag)
}

fn tinyasr_asset_and_filename() -> (&'static str, &'static str) {
    if cfg!(target_os = "windows") {
        ("tinyasr-windows-x64.dll", "tinyasr.dll")
    } else if cfg!(target_os = "macos") {
        ("tinyasr-macos-arm64.dylib", "libtinyasr.dylib")
    } else {
        ("tinyasr-linux-x64.so", "libtinyasr.so")
    }
}

/// Downloads the latest pre-built `tinyasr` shared library from Kadro's GitHub Releases
/// (`tinyasr-*` tags built by `.github/workflows/build-tinyasr.yml`) directly into `core/`
/// without requiring any compilation on the user's machine.
pub fn download_and_install_tinyasr_lib<F>(
    core_dir: &Path,
    cancel_flag: &Arc<AtomicBool>,
    logger: &AppLogger,
    mut on_progress: F,
) -> Result<String, String>
where
    F: FnMut(ProgressEvent),
{
    let (asset_name, local_name) = tinyasr_asset_and_filename();
    fs::create_dir_all(core_dir)
        .map_err(|e| format!("Failed to create core directory {}: {e}", core_dir.display()))?;

    on_progress(ProgressEvent {
        stage: "tinyasr".to_string(),
        percent: 5.0,
        message: "Checking pre-built tinyasr releases...".to_string(),
        detail: Some(asset_name.to_string()),
        speed_mbps: None,
        eta_seconds: None,
    });

    let releases = fetch_json(KADRO_RELEASES_API, 15)?;
    let list = releases
        .as_array()
        .ok_or_else(|| "Unexpected GitHub releases response".to_string())?;

    let mut found: Option<(String, String, u64)> = None;
    for rel in list {
        let tag = rel.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
        if !tag.starts_with("tinyasr-") {
            continue;
        }
        if let Some(assets) = rel.get("assets").and_then(|v| v.as_array()) {
            for asset in assets {
                let name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("");
                if name.eq_ignore_ascii_case(asset_name)
                    && let Some(url) = asset.get("browser_download_url").and_then(|v| v.as_str())
                {
                    let sz = asset.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
                    found = Some((tag.to_string(), url.to_string(), sz));
                    break;
                }
            }
        }
        if found.is_some() {
            break;
        }
    }

    let (tag, url, size_hint) = found.ok_or_else(|| {
        format!("No pre-built {asset_name} release found yet. Run the GitHub Actions workflow 'Build tinyasr Shared Library' first.")
    })?;

    logger.info(
        "tinyasr",
        format!("Downloading pre-built {asset_name} ({tag}) into {}", core_dir.display()),
        Some(url.clone()),
    );

    let agent = http_agent(120);
    let resp = agent
        .get(&url)
        .header("User-Agent", "Kadro/0.1")
        .call()
        .map_err(|e| format!("Failed downloading {asset_name}: {e}"))?;

    let total_bytes = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(size_hint);

    let tmp_path = core_dir.join(format!("{local_name}.new"));
    let dst_path = core_dir.join(local_name);
    let mut reader = resp.into_body().into_reader();
    let mut out = File::create(&tmp_path)
        .map_err(|e| format!("Failed creating temp file {}: {e}", tmp_path.display()))?;

    let mut buf = vec![0u8; 64 * 1024];
    let mut downloaded = 0u64;
    let started = std::time::Instant::now();

    loop {
        if cancel_flag.load(Ordering::Relaxed) {
            drop(out);
            let _ = fs::remove_file(&tmp_path);
            return Err("Cancelled".to_string());
        }
        let n = reader.read(&mut buf).map_err(|e| {
            let _ = fs::remove_file(&tmp_path);
            format!("Stream error downloading {asset_name}: {e}")
        })?;
        if n == 0 {
            break;
        }
        out.write_all(&buf[..n])
            .map_err(|e| format!("Write error for {local_name}: {e}"))?;
        downloaded += n as u64;
        let (speed_mbps, eta_seconds) =
            compute_speed_and_eta(downloaded, total_bytes, started.elapsed().as_secs_f64());
        let pct = if total_bytes > 0 {
            (downloaded as f32 / total_bytes as f32 * 95.0).clamp(5.0, 95.0)
        } else {
            50.0
        };
        on_progress(ProgressEvent {
            stage: "tinyasr".to_string(),
            percent: pct,
            message: format!("Downloading {local_name} ({tag})..."),
            detail: Some(format!("{:.2} MiB", downloaded as f64 / (1024.0 * 1024.0))),
            speed_mbps,
            eta_seconds,
        });
    }
    out.flush().map_err(|e| format!("Flush error: {e}"))?;
    drop(out);

    if dst_path.exists() {
        let _ = fs::remove_file(&dst_path);
    }
    fs::rename(&tmp_path, &dst_path)
        .map_err(|e| format!("Failed moving {local_name} into core/: {e}"))?;
    fs::write(core_dir.join("tinyasr_version.txt"), format!("{tag}\n").as_bytes())
        .map_err(|e| format!("Failed writing core/tinyasr_version.txt: {e}"))?;

    logger.info(
        "tinyasr",
        format!("Installed pre-built {local_name} ({tag}) in {}", core_dir.display()),
        Some(dst_path.display().to_string()),
    );
    on_progress(ProgressEvent {
        stage: "tinyasr".to_string(),
        percent: 100.0,
        message: format!("{local_name} ({tag}) installed in core/"),
        detail: Some(dst_path.display().to_string()),
        speed_mbps: None,
        eta_seconds: Some(0),
    });

    Ok(tag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gyand_release_essentials_zip() {
        let json: Value = serde_json::from_str(
            r#"{
                "tag_name": "9.1",
                "assets": [
                    { "name": "ffmpeg-9.1-essentials_build.7z", "browser_download_url": "https://example/a.7z", "size": 1 },
                    { "name": "ffmpeg-9.1-essentials_build.zip", "browser_download_url": "https://example/a.zip", "size": 119467219 }
                ]
            }"#,
        )
        .unwrap();
        let (tag, url, size) = parse_ffmpeg_release(&json);
        assert_eq!(tag.as_deref(), Some("9.1"));
        assert_eq!(url.as_deref(), Some("https://example/a.zip"));
        assert_eq!(size, Some(119467219));
    }

    #[test]
    fn computes_speed_and_eta_safely() {
        assert_eq!(compute_speed_and_eta(0, 1000, 1.0), (None, None));
        assert_eq!(compute_speed_and_eta(1024, 2048, 0.01), (None, None));

        let (speed, eta) = compute_speed_and_eta(10 * 1024 * 1024, 30 * 1024 * 1024, 2.0);
        let speed_val = speed.expect("speed");
        assert!((speed_val - 5.0).abs() < 0.01);
        assert_eq!(eta, Some(4));
    }
}
