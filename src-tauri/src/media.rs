use crate::models::{
    FfmpegStatus, MediaInfo, QualityPreset, QualitySettings, RenderMode, SizeEstimate,
    WaveformData,
};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Configures a child process cleanly across platforms (hides console window on Windows, disables ANSI color).
pub fn prepare_command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut cmd = Command::new(program);
    cmd.env("NO_COLOR", "1");
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn exe_name(base: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

fn candidate_binary_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let app_root = crate::paths::resolve_app_root();
    dirs.push(app_root.join("core"));
    dirs.push(app_root);
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        dirs.push(parent.join("core"));
        dirs.push(parent.to_path_buf());
    }
    if let Ok(cwd) = std::env::current_dir() {
        dirs.push(cwd.join("core"));
        if let Some(p) = cwd.parent() {
            dirs.push(p.join("core"));
        }
    }

    #[cfg(windows)]
    {
        dirs.push(PathBuf::from(r"C:\Program Files\Shotcut"));
        dirs.push(PathBuf::from(r"C:\Program Files (x86)\Shotcut"));
        dirs.push(PathBuf::from(r"C:\ffmpeg\bin"));
        dirs.push(PathBuf::from(r"C:\Program Files\ffmpeg\bin"));
        dirs.push(PathBuf::from(r"C:\Program Files\ZD Soft\Screen Recorder\Tools"));
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            let pkgs = PathBuf::from(local).join("Microsoft").join("WinGet").join("Packages");
            if let Ok(read) = std::fs::read_dir(pkgs) {
                for entry in read.flatten() {
                    let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                    if name.contains("ffmpeg") {
                        dirs.push(entry.path());
                        if let Ok(sub) = std::fs::read_dir(entry.path()) {
                            for s in sub.flatten() {
                                dirs.push(s.path().join("bin"));
                            }
                        }
                    }
                }
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        dirs.push(PathBuf::from("/opt/homebrew/bin"));
        dirs.push(PathBuf::from("/usr/local/bin"));
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        dirs.push(PathBuf::from("/usr/local/bin"));
        dirs.push(PathBuf::from("/usr/bin"));
    }

    dirs
}

fn which_in_path(name: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn resolve_tool(
    base: &str,
    custom_path: Option<&str>,
) -> Option<(PathBuf, String)> {
    if let Some(p) = custom_path.map(str::trim).filter(|s| !s.is_empty()) {
        let pb = PathBuf::from(p);
        if pb.is_file() {
            return Some((pb, "custom".to_string()));
        }
    }

    let file = exe_name(base);
    let app_core_bin = crate::paths::resolve_app_root().join("core").join(&file);
    if app_core_bin.is_file() {
        return Some((app_core_bin, "bundled".to_string()));
    }

    if let Some(p) = which_in_path(&file) {
        return Some((p, "PATH".to_string()));
    }

    for dir in candidate_binary_dirs() {
        let candidate = dir.join(&file);
        if candidate.is_file() {
            return Some((candidate, "known_location".to_string()));
        }
    }

    None
}

pub fn check_ffmpeg(custom_ffmpeg: Option<&str>, custom_ffprobe: Option<&str>) -> FfmpegStatus {
    let ffmpeg_found = resolve_tool("ffmpeg", custom_ffmpeg);
    let ffprobe_found = resolve_tool("ffprobe", custom_ffprobe).or_else(|| {
        // Check sibling directory of resolved ffmpeg.
        ffmpeg_found.as_ref().and_then(|(fp, src)| {
            let sibling = fp.parent()?.join(exe_name("ffprobe"));
            sibling.is_file().then(|| (sibling, src.clone()))
        })
    });

    let Some((ffmpeg_path, source)) = ffmpeg_found else {
        return FfmpegStatus {
            found: false,
            ffmpeg_path: None,
            ffprobe_path: ffprobe_found.map(|(p, _)| p.to_string_lossy().to_string()),
            version: None,
            has_libass: false,
            has_drawtext: false,
            has_overlay: false,
            has_libx264: false,
            hw_encoders: vec![],
            source: "missing".to_string(),
        };
    };
    let ffprobe_opt = ffprobe_found;

    let version = prepare_command(&ffmpeg_path)
        .arg("-version")
        .output()
        .ok()
        .and_then(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .next()
                .map(|l| l.trim().to_string())
        });

    let filters_out = prepare_command(&ffmpeg_path)
        .args(["-hide_banner", "-filters"])
        .output()
        .ok()
        .map(|o| format!("{}\n{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
        .unwrap_or_default();

    let has_filter = |name: &str| -> bool {
        filters_out.lines().any(|line| {
            line.split_whitespace().nth(1).is_some_and(|tok| tok == name)
        })
    };

    let has_libass = has_filter("ass") && has_filter("subtitles");
    let has_drawtext = has_filter("drawtext");
    let has_overlay = has_filter("overlay");

    let encoders_out = prepare_command(&ffmpeg_path)
        .args(["-hide_banner", "-encoders"])
        .output()
        .ok()
        .map(|o| format!("{}\n{}", String::from_utf8_lossy(&o.stdout), String::from_utf8_lossy(&o.stderr)))
        .unwrap_or_default();

    let has_encoder = |name: &str| -> bool {
        encoders_out.lines().any(|line| {
            line.split_whitespace().nth(1).is_some_and(|tok| tok == name)
        })
    };

    let has_libx264 = has_encoder("libx264");
    let mut hw_encoders = Vec::new();
    for enc in ["h264_nvenc", "h264_qsv", "h264_amf", "h264_videotoolbox"] {
        if has_encoder(enc) {
            hw_encoders.push(enc.to_string());
        }
    }

    FfmpegStatus {
        found: ffprobe_opt.is_some(),
        ffmpeg_path: Some(ffmpeg_path.to_string_lossy().to_string()),
        ffprobe_path: ffprobe_opt.map(|(p, _)| p.to_string_lossy().to_string()),
        version,
        has_libass,
        has_drawtext,
        has_overlay,
        has_libx264,
        hw_encoders,
        source,
    }
}

fn parse_fraction(s: &str) -> f64 {
    let s = s.trim();
    if let Some((a, b)) = s.split_once('/') {
        let num = a.trim().parse::<f64>().unwrap_or(0.0);
        let den = b.trim().parse::<f64>().unwrap_or(1.0);
        if den > 0.0 && num > 0.0 {
            return num / den;
        }
    }
    s.parse::<f64>().unwrap_or(0.0)
}

/// Parses `ffprobe -print_format json -show_format -show_streams` output into `MediaInfo`.
pub fn parse_ffprobe_json(json_text: &str, file_path: &str) -> Result<MediaInfo, String> {
    let v: Value = serde_json::from_str(json_text)
        .map_err(|e| format!("Failed to parse ffprobe JSON: {e}"))?;

    let streams = v
        .get("streams")
        .and_then(|s| s.as_array())
        .ok_or_else(|| "Missing streams array in ffprobe output".to_string())?;

    let mut video_stream: Option<&Value> = None;
    let mut audio_stream: Option<&Value> = None;

    for st in streams {
        match st.get("codec_type").and_then(|c| c.as_str()) {
            Some("video") if video_stream.is_none() => {
                // Skip attached album art / cover images.
                let attached = st
                    .get("disposition")
                    .and_then(|d| d.get("attached_pic"))
                    .and_then(|a| a.as_i64())
                    .unwrap_or(0);
                if attached == 0 {
                    video_stream = Some(st);
                }
            }
            Some("audio") if audio_stream.is_none() => {
                audio_stream = Some(st);
            }
            _ => {}
        }
    }

    let has_video = video_stream.is_some();
    let has_audio = audio_stream.is_some();

    let (width, height, rotation, display_aspect_ratio, fps, video_codec, pix_fmt) =
        if let Some(vs) = video_stream {
            let w = vs.get("width").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
            let h = vs.get("height").and_then(|x| x.as_u64()).unwrap_or(0) as u32;

            // Rotation may be in tags.rotate OR side_data_list[].rotation.
            let mut rot = vs
                .get("tags")
                .and_then(|t| t.get("rotate"))
                .and_then(|r| {
                    r.as_i64()
                        .or_else(|| r.as_str().and_then(|s| s.parse::<i64>().ok()))
                })
                .unwrap_or(0) as i32;

            if rot == 0
                && let Some(side_data) = vs.get("side_data_list").and_then(|s| s.as_array())
            {
                for sd in side_data {
                    if let Some(r) = sd.get("rotation").and_then(|r| {
                        r.as_i64()
                            .or_else(|| r.as_f64().map(|f| f.round() as i64))
                    }) {
                        rot = r as i32;
                        break;
                    }
                }
            }

            let dar = vs
                .get("display_aspect_ratio")
                .and_then(|x| x.as_str())
                .filter(|s| !s.is_empty() && *s != "N/A")
                .map(|s| s.to_string());

            let fps_avg = vs
                .get("avg_frame_rate")
                .and_then(|x| x.as_str())
                .map(parse_fraction)
                .unwrap_or(0.0);
            let fps_r = vs
                .get("r_frame_rate")
                .and_then(|x| x.as_str())
                .map(parse_fraction)
                .unwrap_or(0.0);
            let fps = if fps_avg > 1.0 && fps_avg <= 240.0 {
                fps_avg
            } else if fps_r > 1.0 && fps_r <= 240.0 {
                fps_r
            } else {
                30.0
            };

            let vc = vs
                .get("codec_name")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string());
            let pf = vs
                .get("pix_fmt")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string());

            (w, h, rot, dar, fps, vc, pf)
        } else {
            (0, 0, 0, None, 0.0, None, None)
        };

    let norm_rot = ((rotation % 360) + 360) % 360;
    let (display_width, display_height) = if norm_rot == 90 || norm_rot == 270 {
        (height, width)
    } else {
        (width, height)
    };

    let audio_codec = audio_stream
        .and_then(|a| a.get("codec_name"))
        .and_then(|x| x.as_str())
        .map(|s| s.to_string());

    let duration_s = v
        .get("format")
        .and_then(|f| f.get("duration"))
        .and_then(|d| d.as_str().and_then(|s| s.parse::<f64>().ok()).or_else(|| d.as_f64()))
        .or_else(|| {
            video_stream
                .or(audio_stream)
                .and_then(|st| st.get("duration"))
                .and_then(|d| d.as_str().and_then(|s| s.parse::<f64>().ok()).or_else(|| d.as_f64()))
        })
        .unwrap_or(0.0);

    let file_name = Path::new(file_path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| file_path.to_string());

    let parse_bps_to_kbps = |val: Option<&Value>| -> Option<u32> {
        let bps = val.and_then(|x| {
            x.as_u64()
                .or_else(|| x.as_str().and_then(|s| s.trim().parse::<u64>().ok()))
                .or_else(|| x.as_f64().map(|f| f.round() as u64))
        })?;
        if bps > 0 {
            Some(((bps as f64 / 1000.0).round() as u32).max(1))
        } else {
            None
        }
    };

    let audio_bitrate_kbps = parse_bps_to_kbps(audio_stream.and_then(|a| a.get("bit_rate")))
        .or_else(|| {
            parse_bps_to_kbps(
                audio_stream
                    .and_then(|a| a.get("tags"))
                    .and_then(|t| t.get("BPS").or_else(|| t.get("BPS-eng"))),
            )
        })
        .or_else(|| {
            if !has_video {
                parse_bps_to_kbps(v.get("format").and_then(|f| f.get("bit_rate")))
            } else {
                None
            }
        });

    let file_size_bytes = v
        .get("format")
        .and_then(|f| f.get("size"))
        .and_then(|s| {
            s.as_u64()
                .or_else(|| s.as_str().and_then(|x| x.trim().parse::<u64>().ok()))
        });

    Ok(MediaInfo {
        path: file_path.to_string(),
        file_name,
        has_video,
        has_audio,
        width,
        height,
        display_width,
        display_height,
        rotation: norm_rot,
        display_aspect_ratio,
        fps,
        duration_ms: (duration_s.max(0.0) * 1000.0).round() as u64,
        video_codec,
        audio_codec,
        pix_fmt,
        file_size_bytes,
        audio_bitrate_kbps,
    })
}

pub fn inspect_media(ffprobe_path: &str, file_path: &str) -> Result<MediaInfo, String> {
    if !Path::new(file_path).is_file() {
        return Err(format!("Media file not found: {file_path}"));
    }

    let output = prepare_command(ffprobe_path)
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
            file_path,
        ])
        .output()
        .map_err(|e| format!("Failed to run ffprobe: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "ffprobe failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut info = parse_ffprobe_json(&stdout, file_path)?;
    if let Ok(meta) = std::fs::metadata(file_path) {
        info.file_size_bytes = Some(meta.len());
    }
    Ok(info)
}

/// Extracts mono 16 kHz raw little-endian f32 PCM samples into `out_pcm_path`.
pub fn extract_audio_16k_f32(
    ffmpeg_path: &str,
    input_path: &str,
    out_pcm_path: &Path,
) -> Result<(), String> {
    let status = prepare_command(ffmpeg_path)
        .args([
            "-y",
            "-i",
            input_path,
            "-vn",
            "-ac",
            "1",
            "-ar",
            "16000",
            "-f",
            "f32le",
            "-acodec",
            "pcm_f32le",
        ])
        .arg(out_pcm_path)
        .output()
        .map_err(|e| format!("Failed to run ffmpeg for audio extraction: {e}"))?;

    if !status.status.success() {
        return Err(format!(
            "Audio extraction failed: {}",
            String::from_utf8_lossy(&status.stderr)
        ));
    }

    Ok(())
}

/// Extracts a single preview frame as a base64-encoded PNG data URL.
pub fn extract_frame_png_data_url(
    ffmpeg_path: &str,
    input_path: &str,
    time_ms: u64,
    max_width: u32,
) -> Result<String, String> {
    let sec = format!("{:.3}", time_ms as f64 / 1000.0);
    let scale = format!("scale='min({max_width},iw)':-2");
    let output = prepare_command(ffmpeg_path)
        .args([
            "-ss",
            &sec,
            "-i",
            input_path,
            "-frames:v",
            "1",
            "-vf",
            &scale,
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "-",
        ])
        .output()
        .map_err(|e| format!("Failed to extract video frame: {e}"))?;

    if !output.status.success() || output.stdout.is_empty() {
        return Err(format!(
            "Frame extraction failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    Ok(format!("data:image/png;base64,{}", BASE64.encode(&output.stdout)))
}

/// Escapes a filesystem path for use inside FFmpeg filtergraph single-quoted arguments
/// (e.g., `ass='<path>':fontsdir='<dir>'`), handling Windows drive colons and backslashes.
pub fn escape_ffmpeg_filter_path(path: &Path) -> String {
    let raw = path.to_string_lossy().replace('\\', "/");
    raw.replace(':', "\\:")
        .replace('\'', "\\'")
        .replace(',', "\\,")
        .replace('[', "\\[")
        .replace(']', "\\]")
}

/// Computes normalized (`0.0..=1.0`) waveform peaks across `bucket_count` evenly spaced buckets.
pub fn compute_waveform_peaks(samples: &[i16], bucket_count: usize) -> Vec<f32> {
    if bucket_count == 0 {
        return Vec::new();
    }
    if samples.is_empty() {
        return vec![0.0; bucket_count];
    }

    let len = samples.len();
    let mut raw_peaks = Vec::with_capacity(bucket_count);
    let mut global_max: u16 = 0;

    for i in 0..bucket_count {
        let start = (i as u128 * len as u128 / bucket_count as u128) as usize;
        let end = (((i + 1) as u128 * len as u128 / bucket_count as u128) as usize)
            .max(start + 1)
            .min(len);
        let mut bucket_max: u16 = 0;
        for &s in &samples[start..end] {
            let abs = s.unsigned_abs();
            if abs > bucket_max {
                bucket_max = abs;
            }
        }
        if bucket_max > global_max {
            global_max = bucket_max;
        }
        raw_peaks.push(bucket_max);
    }

    if global_max == 0 {
        return vec![0.0; bucket_count];
    }

    let denom = global_max as f32;
    raw_peaks
        .into_iter()
        .map(|p| (p as f32 / denom).clamp(0.0, 1.0))
        .collect()
}

/// Extracts mono 4 kHz `s16le` PCM via FFmpeg and reduces it to normalized waveform peaks.
pub fn extract_audio_waveform(
    ffmpeg_path: &Path,
    input_path: &Path,
    duration_ms: u64,
    bucket_count: usize,
) -> Result<WaveformData, String> {
    let output = prepare_command(ffmpeg_path)
        .arg("-i")
        .arg(input_path)
        .args([
            "-vn",
            "-ac",
            "1",
            "-ar",
            "4000",
            "-f",
            "s16le",
            "-acodec",
            "pcm_s16le",
            "-",
        ])
        .output()
        .map_err(|e| format!("Failed to run ffmpeg for waveform extraction: {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "Waveform extraction failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let (chunks, _) = output.stdout.as_chunks::<2>();
    let samples: Vec<i16> = chunks
        .iter()
        .map(|&c| i16::from_le_bytes(c))
        .collect();
    let sample_count = samples.len();
    let peaks = compute_waveform_peaks(&samples, bucket_count);

    Ok(WaveformData {
        duration_ms,
        sample_count,
        peaks,
    })
}

/// Computes target video bitrate (kbps) and `below_audio_floor` flag for a requested file size (MiB).
pub fn compute_bitrate_for_target_size(
    target_size_mb: f64,
    duration_ms: u64,
    audio_bitrate_kbps: u32,
) -> (u32, bool) {
    if duration_ms == 0 {
        return (2500, false);
    }
    if !target_size_mb.is_finite() || target_size_mb <= 0.0 {
        return (150, true);
    }

    let duration_s = (duration_ms as f64 / 1000.0).max(0.1);
    let target_bytes = target_size_mb * 1024.0 * 1024.0;
    // Account for ~5% container/mux overhead.
    let usable_bits = (target_bytes / 1.05) * 8.0;
    let total_kbps = usable_bits / (duration_s * 1000.0);
    let raw_video_kbps = total_kbps - audio_bitrate_kbps as f64;
    let below_audio_floor = raw_video_kbps < 150.0;
    let video_kbps = raw_video_kbps.clamp(150.0, 100_000.0).round() as u32;
    (video_kbps, below_audio_floor)
}

fn estimate_crf_video_kbps(width: u32, height: u32, fps: f64, crf: u8) -> u32 {
    let w = width.max(320) as f64;
    let h = height.max(240) as f64;
    let eff_fps = if fps > 1.0 && fps <= 240.0 { fps } else { 30.0 };
    let base_19_kbps = (w * h * eff_fps * 0.10) / 1000.0;
    let scale = 2.0_f64.powf((19.0 - crf as f64) / 6.0);
    (base_19_kbps * scale).clamp(150.0, 100_000.0).round() as u32
}

/// Estimates rendered output file size and effective bitrates for the selected mode and quality.
#[allow(clippy::too_many_arguments)]
pub fn estimate_output_size(
    duration_ms: u64,
    width: u32,
    height: u32,
    fps: f64,
    quality: &QualitySettings,
    audio_bitrate_kbps: u32,
    source_size_bytes: Option<u64>,
    mode: RenderMode,
) -> SizeEstimate {
    let audio_kbps = if audio_bitrate_kbps > 0 {
        audio_bitrate_kbps
    } else {
        128
    };
    let duration_s = duration_ms as f64 / 1000.0;

    if mode == RenderMode::Softsub
        && let Some(src_bytes) = source_size_bytes.filter(|&s| s > 0)
    {
        let estimated_bytes = src_bytes.saturating_add(16 * 1024);
        let estimated_mb = estimated_bytes as f64 / (1024.0 * 1024.0);
        let total_kbps = if duration_s > 0.0 {
            ((estimated_bytes as f64 * 8.0) / (duration_s * 1000.0)).round() as u32
        } else {
            0
        };
        return SizeEstimate {
            estimated_bytes,
            estimated_mb,
            video_bitrate_kbps: total_kbps.saturating_sub(audio_kbps),
            audio_bitrate_kbps: audio_kbps,
            below_audio_floor: false,
        };
    }

    let (video_bitrate_kbps, below_audio_floor) = match quality.preset {
        QualityPreset::TargetSize => {
            let target_mb = quality.target_size_mb.unwrap_or(50.0);
            compute_bitrate_for_target_size(target_mb, duration_ms, audio_kbps)
        }
        QualityPreset::Best => (estimate_crf_video_kbps(width, height, fps, 16), false),
        QualityPreset::Good => (estimate_crf_video_kbps(width, height, fps, 19), false),
        QualityPreset::Medium => (estimate_crf_video_kbps(width, height, fps, 24), false),
        QualityPreset::Custom => match quality.custom_mode.as_str() {
            "bitrate" => (
                quality.custom_bitrate_kbps.unwrap_or(6000).clamp(150, 100_000),
                false,
            ),
            "crf" => (
                estimate_crf_video_kbps(
                    width,
                    height,
                    fps,
                    quality.custom_crf.unwrap_or(19).clamp(0, 51),
                ),
                false,
            ),
            _ => {
                let pct = quality.custom_percent.clamp(1, 100);
                let crf = (38.0 - (pct as f32 / 100.0) * 24.0).round() as u8;
                (estimate_crf_video_kbps(width, height, fps, crf), false)
            }
        },
    };

    let bytes_per_sec = ((video_bitrate_kbps as f64 + audio_kbps as f64) * 1000.0 / 8.0) * 1.05;
    let estimated_bytes = (bytes_per_sec * duration_s.max(0.0)).round() as u64;
    let estimated_mb = estimated_bytes as f64 / (1024.0 * 1024.0);

    SizeEstimate {
        estimated_bytes,
        estimated_mb,
        video_bitrate_kbps,
        audio_bitrate_kbps: audio_kbps,
        below_audio_floor,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rotated_mobile_video_json() {
        let json = r#"{
            "streams": [
                {
                    "codec_type": "video",
                    "codec_name": "h264",
                    "width": 1920,
                    "height": 1080,
                    "pix_fmt": "yuv420p",
                    "avg_frame_rate": "30/1",
                    "r_frame_rate": "30/1",
                    "side_data_list": [{ "rotation": -90 }]
                },
                {
                    "codec_type": "audio",
                    "codec_name": "aac"
                }
            ],
            "format": { "duration": "12.5" }
        }"#;

        let info = parse_ffprobe_json(json, "C:/videos/reel.mp4").unwrap();
        assert!(info.has_video);
        assert!(info.has_audio);
        assert_eq!(info.width, 1920);
        assert_eq!(info.height, 1080);
        assert_eq!(info.rotation, 270);
        assert_eq!(info.display_width, 1080);
        assert_eq!(info.display_height, 1920);
        assert_eq!(info.duration_ms, 12500);
        assert!((info.fps - 30.0).abs() < 0.01);
    }

    #[test]
    fn parses_audio_only_file() {
        let json = r#"{
            "streams": [
                { "codec_type": "audio", "codec_name": "mp3", "duration": "45.2" }
            ],
            "format": { "duration": "45.2" }
        }"#;
        let info = parse_ffprobe_json(json, "voice.mp3").unwrap();
        assert!(!info.has_video);
        assert!(info.has_audio);
        assert_eq!(info.display_width, 0);
        assert_eq!(info.display_height, 0);
        assert_eq!(info.duration_ms, 45200);
    }

    #[test]
    fn escapes_windows_filter_path() {
        let p = Path::new(r"C:\Users\Arsham\sub's, [1].ass");
        let esc = escape_ffmpeg_filter_path(p);
        assert_eq!(esc, r"C\:/Users/Arsham/sub\'s\, \[1\].ass");
    }

    #[test]
    fn parses_audio_bitrate_and_size_fields() {
        let json = r#"{
            "streams": [
                { "codec_type": "video", "codec_name": "h264", "width": 1280, "height": 720, "avg_frame_rate": "30/1" },
                { "codec_type": "audio", "codec_name": "aac", "bit_rate": "192000" }
            ],
            "format": { "duration": "10.0", "size": "5242880", "bit_rate": "4194304" }
        }"#;
        let info = parse_ffprobe_json(json, "clip.mp4").unwrap();
        assert_eq!(info.audio_bitrate_kbps, Some(192));
        assert_eq!(info.file_size_bytes, Some(5_242_880));

        let audio_only = r#"{
            "streams": [
                { "codec_type": "audio", "codec_name": "mp3" }
            ],
            "format": { "duration": "10.0", "bit_rate": "128000" }
        }"#;
        let audio_info = parse_ffprobe_json(audio_only, "voice.mp3").unwrap();
        assert_eq!(audio_info.audio_bitrate_kbps, Some(128));
    }

    #[test]
    fn compute_waveform_peaks_normalizes_and_handles_edge_cases() {
        assert!(compute_waveform_peaks(&[100, -200], 0).is_empty());
        assert_eq!(compute_waveform_peaks(&[], 4), vec![0.0; 4]);
        assert_eq!(compute_waveform_peaks(&[0, 0, 0, 0], 3), vec![0.0; 3]);

        let peaks = compute_waveform_peaks(&[0, 8000, -16000, 4000, 32000, -1000], 3);
        assert_eq!(peaks.len(), 3);
        assert!((peaks[0] - 0.25).abs() < 1e-4);
        assert!((peaks[1] - 0.50).abs() < 1e-4);
        assert!((peaks[2] - 1.00).abs() < 1e-4);
        assert!(peaks.iter().all(|&p| (0.0..=1.0).contains(&p)));

        // Handles i16::MIN without signed overflow and fewer samples than buckets.
        let min_peaks = compute_waveform_peaks(&[i16::MIN, 0], 4);
        assert_eq!(min_peaks.len(), 4);
        assert!((min_peaks[0] - 1.0).abs() < 1e-4);
    }

    #[test]
    fn compute_bitrate_for_target_size_clamps_and_flags_floor() {
        let (kbps, below_floor) = compute_bitrate_for_target_size(50.0, 60_000, 128);
        assert!(!below_floor);
        assert!((6400..=6700).contains(&kbps));

        // 1 MiB over 10 minutes cannot fit 128 kbps audio + 150 kbps video.
        let (floor_kbps, is_below) = compute_bitrate_for_target_size(1.0, 600_000, 128);
        assert!(is_below);
        assert_eq!(floor_kbps, 150);

        // Huge target size clamps at 100_000 kbps.
        let (max_kbps, is_below_max) = compute_bitrate_for_target_size(5000.0, 1000, 128);
        assert!(!is_below_max);
        assert_eq!(max_kbps, 100_000);
    }

    #[test]
    fn estimate_output_size_covers_softmux_target_and_crf_presets() {
        let soft = estimate_output_size(
            60_000,
            1920,
            1080,
            30.0,
            &QualitySettings::default(),
            128,
            Some(20_000_000),
            RenderMode::Softsub,
        );
        assert_eq!(soft.estimated_bytes, 20_000_000 + 16 * 1024);
        assert!(!soft.below_audio_floor);

        let target = estimate_output_size(
            60_000,
            1920,
            1080,
            30.0,
            &QualitySettings {
                preset: QualityPreset::TargetSize,
                target_size_mb: Some(50.0),
                ..Default::default()
            },
            128,
            None,
            RenderMode::HardsubAuto,
        );
        assert!((target.estimated_mb - 50.0).abs() < 1.0);
        assert!(!target.below_audio_floor);

        let best = estimate_output_size(
            60_000,
            1920,
            1080,
            30.0,
            &QualitySettings {
                preset: QualityPreset::Best,
                ..Default::default()
            },
            128,
            None,
            RenderMode::HardsubAuto,
        );
        let good = estimate_output_size(
            60_000,
            1920,
            1080,
            30.0,
            &QualitySettings {
                preset: QualityPreset::Good,
                ..Default::default()
            },
            128,
            None,
            RenderMode::HardsubAuto,
        );
        let medium = estimate_output_size(
            60_000,
            1920,
            1080,
            30.0,
            &QualitySettings {
                preset: QualityPreset::Medium,
                ..Default::default()
            },
            128,
            None,
            RenderMode::HardsubAuto,
        );
        assert!(best.estimated_bytes > good.estimated_bytes);
        assert!(good.estimated_bytes > medium.estimated_bytes);
    }
}
