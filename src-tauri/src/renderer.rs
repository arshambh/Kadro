use crate::media::{escape_ffmpeg_filter_path, inspect_media, prepare_command};
use crate::models::{
    FfmpegStatus, MediaInfo, OverlayStripInput, ProgressEvent, QualityPreset, QualitySettings,
    RenderMode, RenderRequest, RenderResult,
};
use crate::subtitle::{to_ass_with_font_support, to_srt};
use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Computes a safe non-overwriting output path (`<dir>/<stem>_sub.mp4`, auto-incremented if taken).
pub fn safe_output_path(input_path: &str, requested: Option<&str>, extension: &str) -> PathBuf {
    if let Some(req) = requested.map(str::trim).filter(|s| !s.is_empty()) {
        let p = PathBuf::from(req);
        if p != Path::new(input_path) {
            return p;
        }
    }

    let src = Path::new(input_path);
    let parent = src.parent().unwrap_or_else(|| Path::new("."));
    let stem = src
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "output".to_string());

    let first = parent.join(format!("{stem}_sub.{extension}"));
    if !first.exists() {
        return first;
    }

    for i in 2..1000 {
        let candidate = parent.join(format!("{stem}_sub_{i}.{extension}"));
        if !candidate.exists() {
            return candidate;
        }
    }

    parent.join(format!("{stem}_sub_new.{extension}"))
}

/// Builds an FFmpeg concat demuxer script (`subs.ffconcat`) covering leading gaps, active cues,
/// mid gaps, and a mandatory trailing blank frame repeated once per FFmpeg concat spec.
/// Always uses forward slashes, UTF-8 without BOM, and invariant decimal formatting.
pub fn build_ffconcat_script(
    strips_dir: &Path,
    blank_file: &str,
    strips: &[(String, u64, u64)],
    total_duration_ms: u64,
) -> String {
    let fmt_path = |file: &str| -> String {
        strips_dir
            .join(file)
            .to_string_lossy()
            .replace('\\', "/")
            .replace('\'', "'\\''")
    };

    let mut out = String::from("ffconcat version 1.0\n");
    let mut cursor_ms = 0u64;

    let mut sorted: Vec<(String, u64, u64)> = strips
        .iter()
        .filter(|(_, s, e)| *e > *s)
        .cloned()
        .collect();
    sorted.sort_by_key(|(_, s, _)| *s);

    for (file, start_ms, end_ms) in sorted {
        let start = start_ms.max(cursor_ms);
        if end_ms <= start {
            continue;
        }
        if start > cursor_ms {
            let gap_s = (start - cursor_ms) as f64 / 1000.0;
            out.push_str(&format!(
                "file '{}'\nduration {gap_s:.3}\n",
                fmt_path(blank_file)
            ));
        }
        let dur_s = (end_ms - start) as f64 / 1000.0;
        out.push_str(&format!("file '{}'\nduration {dur_s:.3}\n", fmt_path(&file)));
        cursor_ms = end_ms;
    }

    if total_duration_ms > cursor_ms {
        let tail_s = (total_duration_ms - cursor_ms) as f64 / 1000.0;
        out.push_str(&format!(
            "file '{}'\nduration {tail_s:.3}\n",
            fmt_path(blank_file)
        ));
    }

    // Per FFmpeg concat demuxer spec, repeat the final entry without duration so the previous
    // duration is honored cleanly.
    out.push_str(&format!("file '{}'\n", fmt_path(blank_file)));
    out
}

fn decode_png_data(input: &str) -> Result<Vec<u8>, String> {
    let payload = input
        .split_once("base64,")
        .map(|(_, b)| b)
        .unwrap_or(input);
    BASE64
        .decode(payload.trim())
        .map_err(|e| format!("Invalid base64 PNG strip data: {e}"))
}

struct FfmpegJob<'a> {
    ffmpeg_path: &'a str,
    args: &'a [String],
    total_duration_ms: u64,
    output_path: &'a Path,
    stage: &'a str,
    label: &'a str,
}

/// Runs an FFmpeg command while streaming progress via `-progress pipe:1` and supporting cancellation.
fn run_ffmpeg_with_progress<F>(
    job: &FfmpegJob<'_>,
    cancel_flag: &Arc<AtomicBool>,
    on_progress: &mut F,
) -> Result<(), String>
where
    F: FnMut(ProgressEvent),
{
    let FfmpegJob {
        ffmpeg_path,
        args,
        total_duration_ms,
        output_path,
        stage,
        label,
    } = *job;
    let mut cmd = prepare_command(ffmpeg_path);
    cmd.args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to spawn ffmpeg: {e}"))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    // Drain stderr on a helper thread so FFmpeg never blocks on a full pipe.
    let stderr_handle = std::thread::spawn(move || {
        let mut collected = String::new();
        if let Some(err) = stderr {
            let reader = BufReader::new(err);
            for line in reader.lines().map_while(Result::ok) {
                if collected.len() < 16_000 {
                    collected.push_str(&line);
                    collected.push('\n');
                }
            }
        }
        collected
    });

    if let Some(out) = stdout {
        let reader = BufReader::new(out);
        for line in reader.lines().map_while(Result::ok) {
            if cancel_flag.load(Ordering::Relaxed) {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_file(output_path);
                return Err("Cancelled".to_string());
            }
            if let Some(val) = line.strip_prefix("out_time_us=").or_else(|| line.strip_prefix("out_time_ms="))
                && let Ok(us) = val.trim().parse::<u64>()
            {
                let cur_ms = us / 1000;
                if total_duration_ms > 0 {
                    let pct = (cur_ms as f32 / total_duration_ms as f32 * 100.0).clamp(0.0, 99.0);
                    on_progress(ProgressEvent::simple(
                        stage,
                        pct,
                        label,
                        Some(format!(
                            "{:.1}s / {:.1}s",
                            cur_ms as f64 / 1000.0,
                            total_duration_ms as f64 / 1000.0
                        )),
                    ));
                }
            }
        }
    }

    let status = child
        .wait()
        .map_err(|e| format!("Failed waiting for ffmpeg: {e}"))?;
    let stderr_text = stderr_handle.join().unwrap_or_default();

    if cancel_flag.load(Ordering::Relaxed) {
        let _ = std::fs::remove_file(output_path);
        return Err("Cancelled".to_string());
    }

    if !status.success() {
        let _ = std::fs::remove_file(output_path);
        return Err(format!("FFmpeg failed (code {:?}): {stderr_text}", status.code()));
    }

    Ok(())
}

/// Verifies that the rendered output contains expected video/audio streams and matching duration.
fn verify_output(
    ffprobe_path: &str,
    input_info: &MediaInfo,
    output_path: &Path,
) -> Result<bool, String> {
    let out_str = output_path.to_string_lossy();
    let out_info = inspect_media(ffprobe_path, &out_str)?;
    if input_info.has_video && !out_info.has_video {
        return Err("Verification failed: output video stream is missing".to_string());
    }
    if input_info.has_audio && !out_info.has_audio {
        return Err("Verification failed: output audio stream is missing".to_string());
    }
    let diff = input_info.duration_ms.abs_diff(out_info.duration_ms);
    if input_info.duration_ms > 1000 && diff > 750 {
        return Err(format!(
            "Verification failed: duration mismatch (input {}ms, output {}ms)",
            input_info.duration_ms, out_info.duration_ms
        ));
    }
    Ok(true)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedQuality {
    pub crf: u8,
    pub x264_preset: &'static str,
    pub nvenc_preset: &'static str,
    pub bitrate_kbps: Option<u32>,
    pub label: String,
}

/// Resolves user-selected quality preset / custom settings into concrete encoder parameters.
pub fn resolve_quality_params(q: &QualitySettings) -> ResolvedQuality {
    resolve_quality_params_for_duration(q, 0, 128)
}

/// Resolves quality settings with media duration & audio bitrate context (supporting `TargetSize`).
pub fn resolve_quality_params_for_duration(
    q: &QualitySettings,
    duration_ms: u64,
    audio_bitrate_kbps: u32,
) -> ResolvedQuality {
    match q.preset {
        QualityPreset::TargetSize => {
            let target_mb = q.target_size_mb.unwrap_or(50.0).max(0.5);
            let (kbps, below_floor) = crate::media::compute_bitrate_for_target_size(
                target_mb,
                duration_ms,
                audio_bitrate_kbps,
            );
            ResolvedQuality {
                crf: 21,
                x264_preset: "fast",
                nvenc_preset: "p4",
                bitrate_kbps: Some(kbps),
                label: if below_floor {
                    format!("target {target_mb:.1} MB ({kbps} kbps, min floor)")
                } else {
                    format!("target {target_mb:.1} MB ({kbps} kbps)")
                },
            }
        }
        QualityPreset::Best => ResolvedQuality {
            crf: 16,
            x264_preset: "slow",
            nvenc_preset: "p5",
            bitrate_kbps: None,
            label: "best (crf=16, slow)".to_string(),
        },
        QualityPreset::Good => ResolvedQuality {
            crf: 19,
            x264_preset: "fast",
            nvenc_preset: "p4",
            bitrate_kbps: None,
            label: "good (crf=19, fast)".to_string(),
        },
        QualityPreset::Medium => ResolvedQuality {
            crf: 24,
            x264_preset: "faster",
            nvenc_preset: "p3",
            bitrate_kbps: None,
            label: "medium (crf=24, faster)".to_string(),
        },
        QualityPreset::Custom => match q.custom_mode.as_str() {
            "bitrate" => {
                let kbps = q.custom_bitrate_kbps.unwrap_or(6000).clamp(300, 100_000);
                ResolvedQuality {
                    crf: 19,
                    x264_preset: "fast",
                    nvenc_preset: "p4",
                    bitrate_kbps: Some(kbps),
                    label: format!("custom ({kbps} kbps)"),
                }
            }
            "crf" => {
                let crf = q.custom_crf.unwrap_or(19).clamp(0, 51);
                let preset = if crf <= 16 {
                    "slow"
                } else if crf <= 22 {
                    "fast"
                } else {
                    "faster"
                };
                ResolvedQuality {
                    crf,
                    x264_preset: preset,
                    nvenc_preset: if crf <= 16 { "p5" } else { "p4" },
                    bitrate_kbps: None,
                    label: format!("custom (crf={crf})"),
                }
            }
            _ => {
                // Percent mode: 100% -> CRF 14 (near lossless), 50% -> CRF 26, 1% -> CRF 38
                let pct = q.custom_percent.clamp(1, 100);
                let crf = (38.0 - (pct as f32 / 100.0) * 24.0).round() as u8;
                let preset = if pct >= 85 {
                    "slow"
                } else if pct >= 60 {
                    "fast"
                } else {
                    "faster"
                };
                ResolvedQuality {
                    crf,
                    x264_preset: preset,
                    nvenc_preset: if pct >= 85 { "p5" } else { "p4" },
                    bitrate_kbps: None,
                    label: format!("custom ({pct}%, crf={crf})"),
                }
            }
        },
    }
}

fn build_encoder_args(encoder: &str, quality: &ResolvedQuality) -> Vec<String> {
    if let Some(kbps) = quality.bitrate_kbps {
        let maxrate = (kbps as f64 * 1.5).round() as u32;
        let bufsize = kbps.saturating_mul(2);
        let codec = match encoder {
            "h264_nvenc" | "h264_qsv" | "h264_amf" | "h264_videotoolbox" => encoder,
            _ => "libx264",
        };
        let mut args = vec!["-c:v".into(), codec.into()];
        if codec == "libx264" {
            args.extend(["-preset".into(), quality.x264_preset.into()]);
        } else if codec == "h264_nvenc" {
            args.extend(["-preset".into(), quality.nvenc_preset.into()]);
        }
        args.extend([
            "-b:v".into(), format!("{kbps}k"),
            "-maxrate".into(), format!("{maxrate}k"),
            "-bufsize".into(), format!("{bufsize}k"),
            "-pix_fmt".into(), "yuv420p".into(),
        ]);
        return args;
    }

    match encoder {
        "h264_nvenc" => vec![
            "-c:v".into(), "h264_nvenc".into(),
            "-preset".into(), quality.nvenc_preset.into(),
            "-cq".into(), quality.crf.saturating_add(1).to_string(),
            "-pix_fmt".into(), "yuv420p".into(),
        ],
        "h264_qsv" => vec![
            "-c:v".into(), "h264_qsv".into(),
            "-global_quality".into(), quality.crf.saturating_add(1).to_string(),
            "-pix_fmt".into(), "yuv420p".into(),
        ],
        "h264_amf" => vec![
            "-c:v".into(), "h264_amf".into(),
            "-rc".into(), "cqp".into(),
            "-qp_i".into(), quality.crf.to_string(),
            "-qp_p".into(), quality.crf.to_string(),
            "-pix_fmt".into(), "yuv420p".into(),
        ],
        "h264_videotoolbox" => {
            let qv = (100u8).saturating_sub(quality.crf.saturating_mul(2)).clamp(20, 95);
            vec![
                "-c:v".into(), "h264_videotoolbox".into(),
                "-q:v".into(), qv.to_string(),
                "-pix_fmt".into(), "yuv420p".into(),
            ]
        }
        _ => vec![
            "-c:v".into(), "libx264".into(),
            "-preset".into(), quality.x264_preset.into(),
            "-crf".into(), quality.crf.to_string(),
            "-pix_fmt".into(), "yuv420p".into(),
        ],
    }
}

/// Renders softsubs or hardsubs (auto-selecting `libass` or guaranteed PNG+`ffconcat` overlay).
pub fn render_subtitles<F>(
    ffmpeg_status: &FfmpegStatus,
    fonts_dir: Option<&Path>,
    temp_dir: &Path,
    request: &RenderRequest,
    cancel_flag: &Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<RenderResult, String>
where
    F: FnMut(ProgressEvent),
{
    let ffmpeg = ffmpeg_status
        .ffmpeg_path
        .as_deref()
        .ok_or_else(|| "FFmpeg is not available".to_string())?;
    let ffprobe = ffmpeg_status
        .ffprobe_path
        .as_deref()
        .ok_or_else(|| "FFprobe is not available".to_string())?;

    let input_info = inspect_media(ffprobe, &request.input_path)?;
    if !input_info.has_video {
        return Err("Subtitle video rendering requires a file with a video stream".to_string());
    }

    let out_ext = request
        .output_path
        .as_deref()
        .and_then(|p| Path::new(p).extension())
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .filter(|e| matches!(e.as_str(), "mp4" | "mkv" | "mov"))
        .unwrap_or_else(|| "mp4".to_string());

    let output_path = safe_output_path(&request.input_path, request.output_path.as_deref(), &out_ext);
    let output_str = output_path.to_string_lossy().to_string();

    std::fs::create_dir_all(temp_dir)
        .map_err(|e| format!("Failed to create render temp dir: {e}"))?;

    // Mode A: Softsub (lossless stream copy).
    if request.mode == RenderMode::Softsub {
        let srt_path = temp_dir.join("softsub.srt");
        let srt = to_srt(&request.cues, request.rtl_marks_in_srt);
        std::fs::write(&srt_path, srt.as_bytes())
            .map_err(|e| format!("Failed to write temp SRT: {e}"))?;

        let sub_codec = if out_ext == "mkv" { "srt" } else { "mov_text" };
        let args = vec![
            "-y".into(),
            "-i".into(), request.input_path.clone(),
            "-i".into(), srt_path.to_string_lossy().to_string(),
            "-map".into(), "0:v".into(),
            "-map".into(), "0:a?".into(),
            "-map".into(), "1:0".into(),
            "-c".into(), "copy".into(),
            "-c:s".into(), sub_codec.into(),
            "-progress".into(), "pipe:1".into(),
            output_str.clone(),
        ];

        run_ffmpeg_with_progress(
            &FfmpegJob {
                ffmpeg_path: ffmpeg,
                args: &args,
                total_duration_ms: input_info.duration_ms,
                output_path: &output_path,
                stage: "mux",
                label: "Muxing soft subtitles...",
            },
            cancel_flag,
            &mut on_progress,
        )?;
        let _ = std::fs::remove_file(&srt_path);
        let verified = verify_output(ffprobe, &input_info, &output_path)?;
        on_progress(ProgressEvent::simple(
            "mux",
            100.0,
            "Softsub mux completed",
            Some(output_str.clone()),
        ));
        return Ok(RenderResult {
            output_path: output_str,
            strategy_used: "softsub".to_string(),
            encoder_used: "copy".to_string(),
            duration_ms: input_info.duration_ms,
            verified,
        });
    }

    // Decide hardsub strategy.
    let use_libass = match request.mode {
        RenderMode::HardsubLibass => ffmpeg_status.has_libass,
        RenderMode::HardsubPngOverlay => false,
        RenderMode::HardsubAuto => {
            // If strips are provided (guaranteed identical RTL), prefer libass only if explicitly supported
            // and no PNG strips were forced.
            ffmpeg_status.has_libass && request.strips.as_ref().is_none_or(|s| s.is_empty())
        }
        RenderMode::Softsub => false,
    };

    let quality_settings = request.quality.clone().unwrap_or_default();
    let resolved_quality = resolve_quality_params_for_duration(
        &quality_settings,
        input_info.duration_ms,
        input_info.audio_bitrate_kbps.unwrap_or(128),
    );
    let default_fonts_dir = crate::paths::resolve_app_root().join("fonts");
    let effective_fonts_dir = fonts_dir.or(Some(default_fonts_dir.as_path()));

    let preferred_encoder = request
        .hw_encoder
        .as_deref()
        .filter(|enc| ffmpeg_status.hw_encoders.iter().any(|h| h == enc))
        .unwrap_or("libx264")
        .to_string();

    let (strategy_used, encoder_used) = if use_libass {
        let ass_path = temp_dir.join("render.ass");
        let ass = to_ass_with_font_support(
            &request.cues,
            &request.style,
            input_info.display_width.max(320),
            input_info.display_height.max(240),
            request.primary_font_supports_persian.unwrap_or(true),
            request.secondary_font_supports_persian.unwrap_or(true),
        );
        std::fs::write(&ass_path, ass.as_bytes())
            .map_err(|e| format!("Failed to write temp ASS file: {e}"))?;

        let esc_ass = escape_ffmpeg_filter_path(&ass_path);
        let vf = if let Some(fd) = effective_fonts_dir.filter(|d| d.is_dir()) {
            format!("ass='{esc_ass}':fontsdir='{}'", escape_ffmpeg_filter_path(fd))
        } else {
            format!("ass='{esc_ass}'")
        };

        let used_enc = try_render_with_fallback(
            ffmpeg,
            &preferred_encoder,
            &output_path,
            input_info.duration_ms,
            cancel_flag,
            &mut on_progress,
            |enc| {
                let mut a = vec![
                    "-y".into(),
                    "-i".into(), request.input_path.clone(),
                    "-vf".into(), vf.clone(),
                ];
                a.extend(build_encoder_args(enc, &resolved_quality));
                a.extend([
                    "-c:a".into(), "copy".into(),
                    "-movflags".into(), "+faststart".into(),
                    "-progress".into(), "pipe:1".into(),
                    output_str.clone(),
                ]);
                a
            },
        )?;
        let _ = std::fs::remove_file(&ass_path);
        ("libass".to_string(), used_enc)
    } else {
        // Strategy 2: Mandatory Cross-Platform PNG + ffconcat overlay fallback.
        let strips: &[OverlayStripInput] = request
            .strips
            .as_deref()
            .ok_or_else(|| "PNG overlay strips are required when libass is unavailable".to_string())?;
        let blank_b64 = request
            .blank_strip_base64
            .as_deref()
            .ok_or_else(|| "Blank transparent PNG strip is required for overlay fallback".to_string())?;

        let blank_name = "sub_000.png";
        let blank_bytes = decode_png_data(blank_b64)?;
        std::fs::write(temp_dir.join(blank_name), &blank_bytes)
            .map_err(|e| format!("Failed to write blank PNG strip: {e}"))?;

        let mut timeline: Vec<(String, u64, u64)> = Vec::with_capacity(strips.len());
        for s in strips {
            let bytes = decode_png_data(&s.png_base64)?;
            let safe_name = Path::new(&s.file_name)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "sub.png".to_string());
            std::fs::write(temp_dir.join(&safe_name), &bytes)
                .map_err(|e| format!("Failed to write strip PNG {safe_name}: {e}"))?;
            timeline.push((safe_name, s.start_ms, s.end_ms));
        }

        let ffconcat_path = temp_dir.join("subs.ffconcat");
        let ffconcat_text = build_ffconcat_script(
            temp_dir,
            blank_name,
            &timeline,
            input_info.duration_ms,
        );
        std::fs::write(&ffconcat_path, ffconcat_text.as_bytes())
            .map_err(|e| format!("Failed to write subs.ffconcat: {e}"))?;

        let vh = input_info.display_height.max(240);
        let strip_h = request.strip_height.unwrap_or((vh as f32 * 0.22).round() as u32).min(vh);
        let center_y = (vh as f32 * request.style.y_percent.clamp(5.0, 96.0) / 100.0).round() as i32;
        let overlay_y = (center_y - (strip_h as i32 / 2)).clamp(0, vh.saturating_sub(strip_h) as i32);
        let fps = if input_info.fps > 1.0 && input_info.fps <= 120.0 {
            input_info.fps
        } else {
            30.0
        };

        let filter_complex = format!(
            "[1:v]fps={fps:.3},format=rgba[sub];[0:v][sub]overlay=0:{overlay_y}:eof_action=pass[v]"
        );

        let used_enc = try_render_with_fallback(
            ffmpeg,
            &preferred_encoder,
            &output_path,
            input_info.duration_ms,
            cancel_flag,
            &mut on_progress,
            |enc| {
                let mut a = vec![
                    "-y".into(),
                    "-i".into(), request.input_path.clone(),
                    "-f".into(), "concat".into(),
                    "-safe".into(), "0".into(),
                    "-i".into(), ffconcat_path.to_string_lossy().to_string(),
                    "-filter_complex".into(), filter_complex.clone(),
                    "-map".into(), "[v]".into(),
                    "-map".into(), "0:a?".into(),
                ];
                a.extend(build_encoder_args(enc, &resolved_quality));
                a.extend([
                    "-c:a".into(), "copy".into(),
                    "-movflags".into(), "+faststart".into(),
                    "-progress".into(), "pipe:1".into(),
                    output_str.clone(),
                ]);
                a
            },
        )?;

        ("png_overlay".to_string(), used_enc)
    };

    let verified = verify_output(ffprobe, &input_info, &output_path)?;
    on_progress(ProgressEvent::simple(
        "render",
        100.0,
        "Render completed and verified",
        Some(format!("{strategy_used} / {encoder_used} / {}", resolved_quality.label)),
    ));

    Ok(RenderResult {
        output_path: output_str,
        strategy_used,
        encoder_used: format!("{encoder_used} [{}]", resolved_quality.label),
        duration_ms: input_info.duration_ms,
        verified,
    })
}

fn try_render_with_fallback<F, B>(
    ffmpeg: &str,
    preferred_encoder: &str,
    output_path: &Path,
    total_duration_ms: u64,
    cancel_flag: &Arc<AtomicBool>,
    on_progress: &mut F,
    build_args: B,
) -> Result<String, String>
where
    F: FnMut(ProgressEvent),
    B: Fn(&str) -> Vec<String>,
{
    let args = build_args(preferred_encoder);
    let label = format!("Rendering video ({preferred_encoder})...");
    match run_ffmpeg_with_progress(
        &FfmpegJob {
            ffmpeg_path: ffmpeg,
            args: &args,
            total_duration_ms,
            output_path,
            stage: "render",
            label: &label,
        },
        cancel_flag,
        on_progress,
    ) {
        Ok(()) => Ok(preferred_encoder.to_string()),
        Err(e) if preferred_encoder != "libx264" && e != "Cancelled" => {
            on_progress(ProgressEvent::simple(
                "render",
                0.0,
                format!("{preferred_encoder} failed, falling back to libx264..."),
                Some(e),
            ));
            let fallback_args = build_args("libx264");
            run_ffmpeg_with_progress(
                &FfmpegJob {
                    ffmpeg_path: ffmpeg,
                    args: &fallback_args,
                    total_duration_ms,
                    output_path,
                    stage: "render",
                    label: "Rendering video (libx264)...",
                },
                cancel_flag,
                on_progress,
            )?;
            Ok("libx264".to_string())
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_ffconcat_timeline_without_bom() {
        let dir = Path::new(r"C:\Temp\strips");
        let strips = vec![
            ("sub_001.png".to_string(), 1000, 2500),
            ("sub_002.png".to_string(), 3000, 4200),
        ];
        let script = build_ffconcat_script(dir, "sub_000.png", &strips, 6000);
        assert!(!script.starts_with('\u{feff}'));
        assert!(script.starts_with("ffconcat version 1.0\n"));
        // Leading gap: 1.000s
        assert!(script.contains("file 'C:/Temp/strips/sub_000.png'\nduration 1.000\n"));
        // Cue 1: 1.500s
        assert!(script.contains("file 'C:/Temp/strips/sub_001.png'\nduration 1.500\n"));
        // Mid gap: 0.500s
        assert!(script.contains("file 'C:/Temp/strips/sub_000.png'\nduration 0.500\n"));
        // Cue 2: 1.200s
        assert!(script.contains("file 'C:/Temp/strips/sub_002.png'\nduration 1.200\n"));
        // Trailing gap: 1.800s
        assert!(script.contains("file 'C:/Temp/strips/sub_000.png'\nduration 1.800\n"));
        // Repeated trailing blank line with no duration
        assert!(script.ends_with("file 'C:/Temp/strips/sub_000.png'\n"));
    }

    #[test]
    fn skips_backslashes_and_handles_no_leading_gap() {
        let dir = Path::new("/tmp/tinysub");
        let strips = vec![("sub_001.png".to_string(), 0, 2000)];
        let script = build_ffconcat_script(dir, "sub_000.png", &strips, 2000);
        assert!(!script.contains('\\'));
        assert!(script.contains("file '/tmp/tinysub/sub_001.png'\nduration 2.000\n"));
        assert!(script.ends_with("file '/tmp/tinysub/sub_000.png'\n"));
    }

    #[test]
    fn resolves_quality_presets_and_custom_modes() {
        let best = resolve_quality_params(&QualitySettings {
            preset: QualityPreset::Best,
            ..Default::default()
        });
        assert_eq!(best.crf, 16);
        assert_eq!(best.x264_preset, "slow");

        let medium = resolve_quality_params(&QualitySettings {
            preset: QualityPreset::Medium,
            ..Default::default()
        });
        assert_eq!(medium.crf, 24);

        let custom_pct = resolve_quality_params(&QualitySettings {
            preset: QualityPreset::Custom,
            custom_mode: "percent".into(),
            custom_percent: 100,
            ..Default::default()
        });
        assert_eq!(custom_pct.crf, 14);

        let custom_br = resolve_quality_params(&QualitySettings {
            preset: QualityPreset::Custom,
            custom_mode: "bitrate".into(),
            custom_bitrate_kbps: Some(4500),
            ..Default::default()
        });
        assert_eq!(custom_br.bitrate_kbps, Some(4500));
        let args = build_encoder_args("libx264", &custom_br);
        assert!(args.contains(&"4500k".to_string()));
    }

    #[test]
    fn resolves_target_size_quality_for_duration() {
        let q = QualitySettings {
            preset: QualityPreset::TargetSize,
            target_size_mb: Some(50.0),
            ..Default::default()
        };
        let resolved = resolve_quality_params_for_duration(&q, 60_000, 128);
        let kbps = resolved.bitrate_kbps.expect("bitrate_kbps should be set");
        assert!((6400..=6700).contains(&kbps));
        assert!(resolved.label.contains("target 50.0 MB"));

        let args = build_encoder_args("libx264", &resolved);
        assert!(args.contains(&format!("{kbps}k")));

        // Below audio floor triggers min floor clamp at 150 kbps.
        let tiny = QualitySettings {
            preset: QualityPreset::TargetSize,
            target_size_mb: Some(1.0),
            ..Default::default()
        };
        let resolved_tiny = resolve_quality_params_for_duration(&tiny, 600_000, 128);
        assert_eq!(resolved_tiny.bitrate_kbps, Some(150));
        assert!(resolved_tiny.label.contains("min floor"));
    }
}
