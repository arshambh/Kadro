use crate::logger::AppLogger;
use crate::models::{ModelPackInfo, ProgressEvent, builtin_model_catalog};
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Computes download speed in MiB/s (`MB/s` display) and estimated remaining seconds.
/// Safe on zero/non-finite elapsed time or zero total bytes.
pub fn compute_speed_and_eta(
    downloaded_bytes: u64,
    total_bytes: u64,
    elapsed_secs: f64,
) -> (Option<f64>, Option<u64>) {
    if !elapsed_secs.is_finite() || elapsed_secs <= 0.001 || downloaded_bytes == 0 {
        return (None, None);
    }
    let bytes_per_sec = downloaded_bytes as f64 / elapsed_secs;
    if !bytes_per_sec.is_finite() || bytes_per_sec <= 0.0 {
        return (None, None);
    }
    let speed_mbps = bytes_per_sec / (1024.0 * 1024.0);
    let eta_seconds = if total_bytes > downloaded_bytes {
        let remaining = (total_bytes - downloaded_bytes) as f64;
        Some((remaining / bytes_per_sec).ceil().max(0.0) as u64)
    } else if total_bytes > 0 {
        Some(0)
    } else {
        None
    };
    (Some(speed_mbps), eta_seconds)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelManifestEntry {
    pub oid: String,
    pub size_bytes: Option<u64>,
}

const MANIFEST_FILE: &str = "manifest.json";

pub fn read_model_manifest(models_dir: &Path) -> HashMap<String, ModelManifestEntry> {
    fs::read_to_string(models_dir.join(MANIFEST_FILE))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn write_model_manifest(
    models_dir: &Path,
    manifest: &HashMap<String, ModelManifestEntry>,
) -> Result<(), String> {
    let path = models_dir.join(MANIFEST_FILE);
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(manifest)
        .map_err(|e| format!("Failed serializing manifest: {e}"))?;
    fs::write(&tmp, json.as_bytes()).map_err(|e| format!("Failed writing temp manifest: {e}"))?;
    fs::rename(&tmp, &path).map_err(|e| format!("Failed saving manifest: {e}"))
}

fn fetch_remote_model_oid(file_name: &str) -> Option<String> {
    let url = "https://huggingface.co/api/models/TelegramMessenger/TinyASR/tree/main/models";
    let resp = ureq::get(url)
        .header("User-Agent", "TinySub/0.1")
        .call()
        .ok()?;
    let body = resp.into_body().read_to_string().ok()?;
    let val: serde_json::Value = serde_json::from_str(&body).ok()?;
    for item in val.as_array()? {
        let p = item.get("path")?.as_str()?;
        if p.ends_with(file_name) {
            return item
                .get("lfs")
                .and_then(|l| l.get("oid"))
                .and_then(|v| v.as_str())
                .or_else(|| item.get("oid").and_then(|v| v.as_str()))
                .map(|s| s.to_string());
        }
    }
    None
}

const MODEL_MIRRORS: &[&str] = &[
    "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models",
    "https://github.com/dkaraush/tinyasr/raw/HEAD/models",
];

/// Returns candidate download URLs for a model archive (primary Hugging Face + GitHub mirror).
pub fn model_download_urls(file_name: &str) -> Vec<String> {
    MODEL_MIRRORS
        .iter()
        .map(|base| format!("{base}/{file_name}"))
        .collect()
}

/// Lists all known `tinyasr` model packs with their local installation status.
pub fn list_models(models_dir: &Path) -> Vec<ModelPackInfo> {
    let mut catalog = builtin_model_catalog();
    for item in &mut catalog {
        let local_path = models_dir.join(&item.local_name);
        if let Ok(meta) = fs::metadata(&local_path)
            && meta.is_file()
            && meta.len() > 0
        {
            item.installed = true;
            item.size_bytes = Some(meta.len());
        }
    }
    catalog
}

/// Downloads a `.gz` model pack from Hugging Face (with GitHub mirror fallback) and atomically
/// decompresses it into `models_dir`.
pub fn download_model_pack<F>(
    models_dir: &Path,
    file_name: &str,
    cancel_flag: &Arc<AtomicBool>,
    logger: &AppLogger,
    mut on_progress: F,
) -> Result<ModelPackInfo, String>
where
    F: FnMut(ProgressEvent),
{
    let catalog = builtin_model_catalog();
    let mut entry = catalog
        .into_iter()
        .find(|m| m.file_name == file_name)
        .ok_or_else(|| format!("Unknown model pack: {file_name}"))?;

    fs::create_dir_all(models_dir)
        .map_err(|e| format!("Failed to create models directory: {e}"))?;

    let urls = model_download_urls(file_name);
    let gz_tmp_path = models_dir.join(format!("{file_name}.download.tmp"));
    let out_tmp_path = models_dir.join(format!("{}.unpack.tmp", entry.local_name));
    let final_path = models_dir.join(&entry.local_name);

    let mut last_err = String::new();
    let mut response_opt = None;
    let mut used_url = String::new();

    for (idx, url) in urls.iter().enumerate() {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err("Cancelled".to_string());
        }
        logger.info(
            "download",
            format!("Requesting {file_name} (mirror {}/{})", idx + 1, urls.len()),
            Some(url.clone()),
        );
        on_progress(ProgressEvent::simple(
            "download",
            0.0,
            format!("Downloading {}...", entry.display_name),
            Some(url.clone()),
        ));

        match ureq::get(url).call() {
            Ok(resp) => {
                logger.info(
                    "download",
                    format!("Connected to mirror {} for {file_name}", idx + 1),
                    Some(format!("status={} url={url}", resp.status())),
                );
                used_url = url.clone();
                response_opt = Some(resp);
                break;
            }
            Err(e) => {
                let err_msg = format!("Mirror {} failed for {file_name}: {e}", idx + 1);
                logger.warn("download", &err_msg, Some(url.clone()));
                last_err = format!("{e} (url: {url})");
            }
        }
    }

    let Some(response) = response_opt else {
        let final_err = format!("Download failed for {file_name}: {last_err}");
        logger.error("download", &final_err, None);
        return Err(final_err);
    };

    let total_bytes: u64 = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or((entry.approx_mb * 1024.0 * 1024.0) as u64);

    logger.info(
        "download",
        format!(
            "Streaming {file_name} (~{:.1} MiB)",
            total_bytes as f64 / (1024.0 * 1024.0)
        ),
        Some(used_url),
    );

    let mut reader = response.into_body().into_reader();
    let mut out_gz = File::create(&gz_tmp_path)
        .map_err(|e| format!("Failed to create temp download file: {e}"))?;

    let mut buf = vec![0u8; 64 * 1024];
    let mut downloaded = 0u64;
    let download_started = Instant::now();
    let mut last_emit: Option<Instant> = None;

    loop {
        if cancel_flag.load(Ordering::Relaxed) {
            let _ = fs::remove_file(&gz_tmp_path);
            logger.warn("download", format!("Download cancelled: {file_name}"), None);
            return Err("Cancelled".to_string());
        }
        let n = reader.read(&mut buf).map_err(|e| {
            let _ = fs::remove_file(&gz_tmp_path);
            let msg = format!("Download stream error for {file_name}: {e}");
            logger.error("download", &msg, None);
            msg
        })?;
        if n == 0 {
            break;
        }
        out_gz
            .write_all(&buf[..n])
            .map_err(|e| format!("Failed writing temp download file: {e}"))?;
        downloaded += n as u64;
        let now = Instant::now();
        let should_emit = last_emit
            .is_none_or(|t| now.duration_since(t) >= Duration::from_millis(150))
            || (total_bytes > 0 && downloaded >= total_bytes);
        if should_emit {
            last_emit = Some(now);
            let pct = if total_bytes > 0 {
                (downloaded as f32 / total_bytes as f32 * 85.0).clamp(0.0, 85.0)
            } else {
                40.0
            };
            let elapsed = now.duration_since(download_started).as_secs_f64();
            let (speed_mbps, eta_seconds) = compute_speed_and_eta(downloaded, total_bytes, elapsed);
            on_progress(ProgressEvent {
                stage: "download".to_string(),
                percent: pct,
                message: format!("Downloading {}...", entry.display_name),
                detail: Some(format!(
                    "{:.1} / {:.1} MiB",
                    downloaded as f64 / (1024.0 * 1024.0),
                    total_bytes as f64 / (1024.0 * 1024.0)
                )),
                speed_mbps,
                eta_seconds,
            });
        }
    }
    drop(out_gz);

    logger.info(
        "download",
        format!(
            "Downloaded {file_name} ({:.1} MiB); extracting to {}",
            downloaded as f64 / (1024.0 * 1024.0),
            entry.local_name
        ),
        None,
    );

    on_progress(ProgressEvent::simple(
        "download",
        88.0,
        format!("Extracting {}...", entry.local_name),
        None,
    ));

    let gz_file = File::open(&gz_tmp_path)
        .map_err(|e| format!("Failed to open downloaded archive: {e}"))?;
    let mut decoder = GzDecoder::new(gz_file);
    let mut out_file = File::create(&out_tmp_path)
        .map_err(|e| format!("Failed to create extracted model file: {e}"))?;
    io::copy(&mut decoder, &mut out_file).map_err(|e| {
        let _ = fs::remove_file(&gz_tmp_path);
        let _ = fs::remove_file(&out_tmp_path);
        let msg = format!("Failed to decompress {file_name}: {e}");
        logger.error("download", &msg, None);
        msg
    })?;
    out_file
        .flush()
        .map_err(|e| format!("Failed to flush extracted model file: {e}"))?;
    drop(out_file);
    let _ = fs::remove_file(&gz_tmp_path);

    if final_path.exists() {
        let _ = fs::remove_file(&final_path);
    }
    fs::rename(&out_tmp_path, &final_path)
        .map_err(|e| format!("Failed to move extracted model into place: {e}"))?;

    let size_bytes = fs::metadata(&final_path).ok().map(|m| m.len());
    entry.installed = true;
    entry.size_bytes = size_bytes;

    // Persist remote OID in manifest.json so startup checks can detect exact model updates.
    if let Some(oid) = fetch_remote_model_oid(file_name) {
        let mut manifest = read_model_manifest(models_dir);
        manifest.insert(
            file_name.to_string(),
            ModelManifestEntry { oid, size_bytes },
        );
        let _ = write_model_manifest(models_dir, &manifest);
    }

    logger.info(
        "download",
        format!("Model ready: {}", entry.local_name),
        size_bytes.map(|b| format!("{:.1} MiB at {}", b as f64 / (1024.0 * 1024.0), final_path.display())),
    );

    on_progress(ProgressEvent::simple(
        "download",
        100.0,
        format!("{} is ready", entry.display_name),
        size_bytes.map(|b| format!("{:.1} MiB unpacked", b as f64 / (1024.0 * 1024.0))),
    ));

    Ok(entry)
}

pub fn delete_model_pack(models_dir: &Path, file_name: &str) -> Result<(), String> {
    let catalog = builtin_model_catalog();
    let entry = catalog
        .into_iter()
        .find(|m| m.file_name == file_name || m.local_name == file_name)
        .ok_or_else(|| format!("Unknown model pack: {file_name}"))?;

    let path = models_dir.join(&entry.local_name);
    if path.exists() {
        fs::remove_file(&path).map_err(|e| format!("Failed to delete {}: {e}", entry.local_name))?;
    }
    let mut manifest = read_model_manifest(models_dir);
    if manifest.remove(&entry.file_name).is_some() {
        let _ = write_model_manifest(models_dir, &manifest);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_urls_include_models_subdir_and_mirror() {
        let urls = model_download_urls("fa.tzf.gz");
        assert_eq!(
            urls[0],
            "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models/fa.tzf.gz"
        );
        assert_eq!(
            urls[1],
            "https://github.com/dkaraush/tinyasr/raw/HEAD/models/fa.tzf.gz"
        );
    }

    #[test]
    fn compute_speed_and_eta_handles_normal_and_edge_cases() {
        // Zero / invalid elapsed or zero downloaded
        assert_eq!(compute_speed_and_eta(0, 10_000_000, 1.0), (None, None));
        assert_eq!(compute_speed_and_eta(1_048_576, 10_000_000, 0.0), (None, None));
        assert_eq!(compute_speed_and_eta(1_048_576, 10_000_000, -2.0), (None, None));
        assert_eq!(compute_speed_and_eta(1_048_576, 10_000_000, f64::NAN), (None, None));

        // Unknown total size -> speed known, ETA None
        let (speed, eta) = compute_speed_and_eta(4 * 1024 * 1024, 0, 2.0);
        assert!((speed.unwrap() - 2.0).abs() < 1e-6);
        assert_eq!(eta, None);

        // Normal progress: 10 MiB of 30 MiB in 2.0s => 5.0 MiB/s, 4s remaining
        let (speed, eta) = compute_speed_and_eta(10 * 1024 * 1024, 30 * 1024 * 1024, 2.0);
        assert!((speed.unwrap() - 5.0).abs() < 1e-6);
        assert_eq!(eta, Some(4));

        // Completed download => ETA 0
        let (speed, eta) = compute_speed_and_eta(10 * 1024 * 1024, 10 * 1024 * 1024, 2.0);
        assert!((speed.unwrap() - 5.0).abs() < 1e-6);
        assert_eq!(eta, Some(0));
    }
}
