use crate::models::{
    CueDir, SegmentConfig, SubtitleAnimation, SubtitleCue, SubtitleStyle, TextDir, WordTiming,
};

/// Returns true if the language code is typically written without spaces between words.
pub fn is_cjk_lang(lang: &str) -> bool {
    let base = lang.split(['-', '_']).next().unwrap_or("").to_ascii_lowercase();
    matches!(base.as_str(), "zh" | "ja" | "yue" | "km" | "th" | "lo" | "my")
}

/// Checks if a character belongs to a strong RTL script (Arabic, Persian, Hebrew, Urdu, etc.).
pub fn is_rtl_char(c: char) -> bool {
    let code = c as u32;
    matches!(
        code,
        0x0590..=0x05FF   // Hebrew
        | 0x0600..=0x06FF // Arabic / Persian / Urdu
        | 0x0700..=0x074F // Syriac
        | 0x0750..=0x077F // Arabic Supplement
        | 0x0780..=0x07BF // Thaana
        | 0x08A0..=0x08FF // Arabic Extended-A
        | 0xFB50..=0xFDFF // Arabic Presentation Forms-A
        | 0xFE70..=0xFEFF // Arabic Presentation Forms-B
    )
}

/// Checks if a character belongs to a strong LTR script (Latin, Cyrillic, Greek, etc.).
pub fn is_ltr_char(c: char) -> bool {
    let code = c as u32;
    matches!(
        code,
        0x0041..=0x005A   // ASCII A-Z
        | 0x0061..=0x007A // ASCII a-z
        | 0x00C0..=0x02AF // Latin Extended
        | 0x0370..=0x03FF // Greek
        | 0x0400..=0x052F // Cyrillic
        | 0x0900..=0x0DFF // Indic
        | 0x0E00..=0x0E7F // Thai
        | 0x10A0..=0x10FF // Georgian
        | 0x1100..=0x11FF // Hangul Jamo
        | 0x3040..=0x30FF // Hiragana / Katakana
        | 0x4E00..=0x9FFF // CJK Unified
        | 0xAC00..=0xD7AF // Hangul Syllables
    )
}

/// Auto-detects paragraph/cue direction from strong directional characters.
/// Never strips or alters ZWNJ (`\u{200c}`).
pub fn detect_cue_dir(text: &str, override_dir: TextDir) -> CueDir {
    match override_dir {
        TextDir::Rtl => return CueDir::Rtl,
        TextDir::Ltr => return CueDir::Ltr,
        TextDir::Auto => {}
    }

    let mut rtl_count = 0usize;
    let mut ltr_count = 0usize;
    let mut first_strong: Option<CueDir> = None;

    for ch in text.chars() {
        if is_rtl_char(ch) {
            rtl_count += 1;
            if first_strong.is_none() {
                first_strong = Some(CueDir::Rtl);
            }
        } else if is_ltr_char(ch) {
            ltr_count += 1;
            if first_strong.is_none() {
                first_strong = Some(CueDir::Ltr);
            }
        }
    }

    if rtl_count == 0 && ltr_count == 0 {
        return CueDir::Ltr;
    }
    if rtl_count > ltr_count {
        CueDir::Rtl
    } else if ltr_count > rtl_count {
        CueDir::Ltr
    } else {
        first_strong.unwrap_or(CueDir::Ltr)
    }
}

fn is_sentence_end_punct(text: &str) -> bool {
    let trimmed = text.trim_end();
    if trimmed.is_empty() {
        return false;
    }
    let last = trimmed.chars().last().unwrap_or('\0');
    matches!(last, '.' | '?' | '!' | '؟' | '。' | '！' | '？' | '…')
}

fn is_clause_end_punct(text: &str) -> bool {
    let trimmed = text.trim_end();
    if trimmed.is_empty() {
        return false;
    }
    let last = trimmed.chars().last().unwrap_or('\0');
    matches!(last, ',' | ';' | '،' | '؛' | '，' | '、' | '；' | ':')
}

/// Joins word timings into display text while preserving ZWNJ (`\u{200c}`) and respecting `join`.
pub fn join_words(words: &[WordTiming], is_cjk: bool) -> String {
    let mut out = String::new();
    for (i, w) in words.iter().enumerate() {
        let t = w.text.trim();
        if t.is_empty() {
            continue;
        }
        if i > 0 && !out.is_empty() && !w.join && !is_cjk {
            // Do not insert a space before standalone closing punctuation.
            let first = t.chars().next().unwrap_or('\0');
            if !matches!(first, '.' | ',' | '?' | '!' | '،' | '؛' | '؟' | ':' | ';') {
                out.push(' ');
            }
        }
        out.push_str(t);
    }
    out
}

/// Visible character count ignoring zero-width joiners/non-joiners for fair line-length checks.
fn visual_char_len(s: &str) -> usize {
    s.chars()
        .filter(|&c| !matches!(c, '\u{200c}' | '\u{200d}' | '\u{200e}' | '\u{200f}'))
        .count()
}

/// Splits a slice of words into balanced wrapped lines respecting `max_chars` and `max_lines`.
pub fn wrap_cue_text(text: &str, max_chars: usize, max_lines: usize, is_cjk: bool) -> String {
    if max_lines <= 1 || visual_char_len(text) <= max_chars {
        return text.to_string();
    }

    if is_cjk {
        let chars: Vec<char> = text.chars().collect();
        let target = chars.len().div_ceil(max_lines.max(1)).max(1);
        let mut lines = Vec::new();
        let mut idx = 0;
        while idx < chars.len() {
            let remaining_lines = max_lines.saturating_sub(lines.len());
            if remaining_lines <= 1 {
                lines.push(chars[idx..].iter().collect::<String>());
                break;
            }
            let end = (idx + target).min(chars.len());
            lines.push(chars[idx..end].iter().collect::<String>());
            idx = end;
        }
        return lines.join("\n");
    }

    let tokens: Vec<&str> = text.split(' ').filter(|s| !s.is_empty()).collect();
    if tokens.len() <= 1 {
        return text.to_string();
    }

    // For 2 lines, choose the split point minimizing line-length imbalance.
    if max_lines == 2 {
        let mut best_split = 1;
        let mut best_score = usize::MAX;
        for split in 1..tokens.len() {
            let l1 = tokens[..split].join(" ");
            let l2 = tokens[split..].join(" ");
            let len1 = visual_char_len(&l1);
            let len2 = visual_char_len(&l2);
            let overflow = len1.saturating_sub(max_chars) + len2.saturating_sub(max_chars);
            let diff = len1.abs_diff(len2);
            let score = overflow * 100 + diff;
            if score < best_score {
                best_score = score;
                best_split = split;
            }
        }
        return format!(
            "{}\n{}",
            tokens[..best_split].join(" "),
            tokens[best_split..].join(" ")
        );
    }

    // Greedy wrapping for 3+ lines.
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for tok in tokens {
        let next_len = if current.is_empty() {
            visual_char_len(tok)
        } else {
            visual_char_len(&current) + 1 + visual_char_len(tok)
        };
        if !current.is_empty() && next_len > max_chars && lines.len() + 1 < max_lines {
            lines.push(current);
            current = tok.to_string();
        } else {
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(tok);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines.join("\n")
}

/// Converts raw word timings into readable, strictly monotonic, non-overlapping `SubtitleCue` entries.
pub fn segment_words(
    words: &[WordTiming],
    config: &SegmentConfig,
    lang: &str,
) -> Vec<SubtitleCue> {
    let cleaned: Vec<WordTiming> = words
        .iter()
        .filter(|w| !w.text.trim().is_empty())
        .cloned()
        .collect();
    if cleaned.is_empty() {
        return Vec::new();
    }

    let is_cjk = is_cjk_lang(lang);
    let max_cue_chars = config.max_chars.max(8) * config.max_lines.max(1);
    let mut raw_groups: Vec<Vec<WordTiming>> = Vec::new();
    let mut current: Vec<WordTiming> = Vec::new();

    for (i, w) in cleaned.iter().enumerate() {
        if !current.is_empty() {
            let prev = current.last().unwrap();
            let gap = w.start_ms.saturating_sub(prev.end_ms);
            let group_start = current.first().unwrap().start_ms;
            let projected_dur = w.end_ms.saturating_sub(group_start);

            let mut candidate = current.clone();
            candidate.push(w.clone());
            let projected_text = join_words(&candidate, is_cjk);
            let projected_len = visual_char_len(&projected_text);
            let cur_dur = prev.end_ms.saturating_sub(group_start);

            let hard_split = projected_len > max_cue_chars
                || projected_dur > config.max_duration_ms
                || gap > config.pause_split_ms
                || is_sentence_end_punct(&prev.text);

            let soft_clause_split =
                is_clause_end_punct(&prev.text) && cur_dur >= config.min_duration_ms;

            if hard_split || soft_clause_split {
                raw_groups.push(std::mem::take(&mut current));
            }
        }

        current.push(w.clone());

        // If a single token ends a sentence and it's the last token, flush naturally after loop.
        if i + 1 == cleaned.len() && !current.is_empty() {
            raw_groups.push(std::mem::take(&mut current));
        }
    }

    if !current.is_empty() {
        raw_groups.push(current);
    }

    // Build SubtitleCue objects with monotonic, non-overlapping timestamps.
    let mut cues: Vec<SubtitleCue> = Vec::with_capacity(raw_groups.len());
    let mut prev_end_ms = 0u64;

    for (idx, group) in raw_groups.into_iter().enumerate() {
        let mut start_ms = group.first().map(|w| w.start_ms).unwrap_or(0);
        let mut end_ms = group.last().map(|w| w.end_ms).unwrap_or(start_ms + 500);

        if start_ms < prev_end_ms {
            start_ms = prev_end_ms;
        }
        if end_ms <= start_ms {
            end_ms = start_ms + 300;
        }
        if end_ms.saturating_sub(start_ms) < config.min_duration_ms {
            end_ms = start_ms + config.min_duration_ms;
        }

        let joined = join_words(&group, is_cjk);
        let wrapped = wrap_cue_text(&joined, config.max_chars.max(8), config.max_lines.max(1), is_cjk);
        let dir = detect_cue_dir(&wrapped, config.direction);

        cues.push(SubtitleCue {
            index: idx + 1,
            start_ms,
            end_ms,
            text: wrapped,
            words: group,
            dir,
            secondary_text: None,
            secondary_dir: None,
        });
        prev_end_ms = end_ms;
    }

    // Ensure extending min_duration never caused an overlap with the next cue's original start.
    ensure_monotonic_non_overlapping(&mut cues);
    cues
}

/// Ensures `cue[i].end_ms > cue[i].start_ms` and `cue[i].end_ms <= cue[i+1].start_ms`.
pub fn ensure_monotonic_non_overlapping(cues: &mut [SubtitleCue]) {
    let mut last_end = 0u64;
    for i in 0..cues.len() {
        cues[i].index = i + 1;
        if cues[i].start_ms < last_end {
            cues[i].start_ms = last_end;
        }
        if i + 1 < cues.len() && cues[i].end_ms > cues[i + 1].start_ms {
            if cues[i + 1].start_ms > cues[i].start_ms {
                cues[i].end_ms = cues[i + 1].start_ms;
            } else {
                let target_end = cues[i].start_ms + 100;
                cues[i].end_ms = target_end;
                cues[i + 1].start_ms = target_end;
            }
        }
        if cues[i].end_ms <= cues[i].start_ms {
            cues[i].end_ms = cues[i].start_ms + 100;
        }
        last_end = cues[i].end_ms;
    }
}

pub fn format_srt_time(ms: u64) -> String {
    let total_s = ms / 1000;
    let millis = ms % 1000;
    let s = total_s % 60;
    let total_m = total_s / 60;
    let m = total_m % 60;
    let h = total_m / 60;
    format!("{h:02}:{m:02}:{s:02},{millis:03}")
}

pub fn format_vtt_time(ms: u64) -> String {
    let total_s = ms / 1000;
    let millis = ms % 1000;
    let s = total_s % 60;
    let total_m = total_s / 60;
    let m = total_m % 60;
    let h = total_m / 60;
    format!("{h:02}:{m:02}:{s:02}.{millis:03}")
}

pub fn format_ass_time(ms: u64) -> String {
    let cs = ms / 10;
    let centis = cs % 100;
    let total_s = cs / 100;
    let s = total_s % 60;
    let total_m = total_s / 60;
    let m = total_m % 60;
    let h = total_m / 60;
    format!("{h}:{m:02}:{s:02}.{centis:02}")
}

/// Formats cues as UTF-8 SRT (without BOM). Optionally wraps RTL lines with Unicode RLE/PDF marks.
/// Emits `secondary_text` below primary text when present.
pub fn to_srt(cues: &[SubtitleCue], add_rtl_marks: bool) -> String {
    let mut out = String::new();
    for (i, cue) in cues.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&format!(
            "{}\n{} --> {}\n",
            i + 1,
            format_srt_time(cue.start_ms),
            format_srt_time(cue.end_ms)
        ));
        for line in cue.text.lines() {
            if add_rtl_marks && cue.dir == CueDir::Rtl {
                out.push('\u{202B}');
                out.push_str(line);
                out.push('\u{202C}');
            } else {
                out.push_str(line);
            }
            out.push('\n');
        }
        if let Some(sec) = cue
            .secondary_text
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let sec_dir = cue
                .secondary_dir
                .unwrap_or_else(|| detect_cue_dir(sec, TextDir::Auto));
            for line in sec.lines() {
                if add_rtl_marks && sec_dir == CueDir::Rtl {
                    out.push('\u{202B}');
                    out.push_str(line);
                    out.push('\u{202C}');
                } else {
                    out.push_str(line);
                }
                out.push('\n');
            }
        }
    }
    out
}

/// Formats cues as UTF-8 WebVTT, emitting `secondary_text` below primary text when present.
pub fn to_vtt(cues: &[SubtitleCue]) -> String {
    let mut out = String::from("WEBVTT\n\n");
    for (i, cue) in cues.iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n",
            i + 1,
            format_vtt_time(cue.start_ms),
            format_vtt_time(cue.end_ms),
            cue.text
        ));
        if let Some(sec) = cue
            .secondary_text
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            out.push_str(sec);
            out.push('\n');
        }
        out.push('\n');
    }
    out
}

fn contains_persian_arabic(s: &str) -> bool {
    s.chars().any(|c| matches!(c as u32, 0x0600..=0x06FF))
}

/// Converts CSS hex color (`#RRGGBB`) and opacity (`0.0..=1.0`) to ASS `&HAABBGGRR`.
/// In ASS, alpha `00` is fully opaque and `FF` is fully transparent.
pub fn hex_to_ass_color(hex: &str, opacity: f32) -> String {
    let h = hex.trim().trim_start_matches('#');
    let (r, g, b) = if h.len() >= 6 {
        (
            u8::from_str_radix(&h[0..2], 16).unwrap_or(255),
            u8::from_str_radix(&h[2..4], 16).unwrap_or(255),
            u8::from_str_radix(&h[4..6], 16).unwrap_or(255),
        )
    } else {
        (255, 255, 255)
    };
    let clamped = opacity.clamp(0.0, 1.0);
    let alpha = ((1.0 - clamped) * 255.0).round() as u8;
    format!("&H{alpha:02X}{b:02X}{g:02X}{r:02X}")
}

fn escape_ass_text(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('{', "\\{")
        .replace('}', "\\}")
        .replace("\r\n", "\\N")
        .replace('\n', "\\N")
}

/// Formats cues as UTF-8 ASS with explicit `PlayResX`/`PlayResY`, `Vazirmatn`, and optional `\kf` karaoke tags.
pub fn to_ass(
    cues: &[SubtitleCue],
    style: &SubtitleStyle,
    play_res_x: u32,
    play_res_y: u32,
) -> String {
    to_ass_with_font_support(cues, style, play_res_x, play_res_y, true, true)
}

/// Formats cues as UTF-8 ASS with dual-language styles, animations (`Fade`/`Pop`/`ActiveWordPill`),
/// and automatic `"Vazirmatn"` fallback when active fonts lack Persian/Arabic glyphs.
pub fn to_ass_with_font_support(
    cues: &[SubtitleCue],
    style: &SubtitleStyle,
    play_res_x: u32,
    play_res_y: u32,
    primary_persian_ok: bool,
    secondary_persian_ok: bool,
) -> String {
    let scale = (play_res_x as f32 / 1080.0).max(0.4);
    let font_size = (style.font_size * scale).round() as u32;
    let bold = if style.font_weight >= 600 { -1 } else { 0 };
    let primary = hex_to_ass_color(&style.text_color, 1.0);
    let secondary = hex_to_ass_color(&style.highlight_color, 1.0);

    let (border_style, outline, back_colour, outline_colour) = if style.bg_opacity > 0.05 {
        let bg = hex_to_ass_color(&style.bg_color, style.bg_opacity);
        (3, (style.padding_y * scale * 0.6).max(2.0), bg.clone(), bg)
    } else {
        (
            1,
            (style.outline_width * scale).max(0.0),
            hex_to_ass_color("#000000", if style.shadow_enabled { 0.55 } else { 0.0 }),
            hex_to_ass_color(&style.outline_color, 1.0),
        )
    };

    let shadow = if style.shadow_enabled && style.bg_opacity <= 0.05 {
        (2.0 * scale).max(1.0)
    } else {
        0.0
    };
    let margin_v = ((100.0 - style.y_percent.clamp(5.0, 96.0)) / 100.0 * play_res_y as f32)
        .round() as u32;
    let margin_lr = ((100.0 - style.max_width_pct.clamp(30.0, 98.0)) / 200.0 * play_res_x as f32)
        .round() as u32;

    let primary_has_persian = cues.iter().any(|c| contains_persian_arabic(&c.text));
    let primary_font = if !primary_persian_ok && primary_has_persian {
        "Vazirmatn"
    } else {
        style.font_family.as_str()
    };

    let dual_cfg = style.dual_lang.as_ref().filter(|d| d.enabled);

    let mut out = String::new();
    out.push_str("[Script Info]\n");
    out.push_str("Title: TinySub Generated Subtitles\n");
    out.push_str("ScriptType: v4.00+\n");
    out.push_str("WrapStyle: 0\n");
    out.push_str("ScaledBorderAndShadow: yes\n");
    out.push_str(&format!("PlayResX: {play_res_x}\n"));
    out.push_str(&format!("PlayResY: {play_res_y}\n\n"));

    out.push_str("[V4+ Styles]\n");
    out.push_str("Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\n");
    out.push_str(&format!(
        "Style: Default,{primary_font},{font_size},{primary},{secondary},{outline_colour},{back_colour},{bold},0,0,0,100,100,0,0,{border_style},{outline:.1},{shadow:.1},2,{margin_lr},{margin_lr},{margin_v},1\n"
    ));

    if let Some(dual) = dual_cfg {
        let sec_style = &dual.secondary_style;
        let secondary_has_persian = cues.iter().any(|c| {
            c.secondary_text
                .as_deref()
                .is_some_and(contains_persian_arabic)
        });
        let secondary_font = if !secondary_persian_ok && secondary_has_persian {
            "Vazirmatn"
        } else {
            sec_style.font_family.as_str()
        };
        let sec_font_size = (sec_style.font_size * scale).round() as u32;
        let sec_bold = if sec_style.font_weight >= 600 { -1 } else { 0 };
        let sec_primary = hex_to_ass_color(&sec_style.text_color, 1.0);
        let sec_outline = (sec_style.outline_width * scale).max(0.0);
        let sec_outline_colour = hex_to_ass_color(&sec_style.outline_color, 1.0);
        let sec_back_colour =
            hex_to_ass_color("#000000", if style.shadow_enabled { 0.55 } else { 0.0 });
        let sec_shadow = if style.shadow_enabled {
            (2.0 * scale).max(1.0)
        } else {
            0.0
        };
        out.push_str(&format!(
            "Style: Secondary,{secondary_font},{sec_font_size},{sec_primary},{sec_primary},{sec_outline_colour},{sec_back_colour},{sec_bold},0,0,0,100,100,0,0,1,{sec_outline:.1},{sec_shadow:.1},2,{margin_lr},{margin_lr},{margin_v},1\n"
        ));
    }

    out.push('\n');
    out.push_str("[Events]\n");
    out.push_str("Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\n");

    let anim_prefix = match style.animation {
        SubtitleAnimation::Fade => "{\\fad(150,150)}",
        SubtitleAnimation::Pop => {
            "{\\fscx85\\fscy85\\t(0,120,\\fscx105\\fscy105)\\t(120,200,\\fscx100\\fscy100)}"
        }
        SubtitleAnimation::None | SubtitleAnimation::ActiveWordPill => "",
    };

    for cue in cues {
        let start = format_ass_time(cue.start_ms);
        let end = format_ass_time(cue.end_ms);
        let use_karaoke = (style.karaoke_enabled
            || style.animation == SubtitleAnimation::ActiveWordPill)
            && !cue.words.is_empty();
        let body = if use_karaoke {
            let mut k = String::new();
            for (wi, w) in cue.words.iter().enumerate() {
                let dur_cs = ((w.end_ms.saturating_sub(w.start_ms)) / 10).max(1);
                if wi > 0 && !w.join {
                    k.push(' ');
                }
                k.push_str(&format!("{{\\kf{dur_cs}}}{}", escape_ass_text(w.text.trim())));
            }
            k
        } else {
            escape_ass_text(&cue.text)
        };
        let wrapped = if cue.dir == CueDir::Rtl {
            format!("{anim_prefix}\u{202B}{body}\u{202C}")
        } else {
            format!("{anim_prefix}{body}")
        };

        let sec_opt = dual_cfg.and_then(|dual| {
            cue.secondary_text
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| (dual, s))
        });

        if let Some((dual, sec_text)) = sec_opt {
            let sec_lines = sec_text.lines().count().max(1) as f32;
            let sec_height = (dual.secondary_style.font_size * scale * 1.3 * sec_lines).round() as u32;
            let gap_scaled = (dual.gap_px * scale).round() as u32;
            let elevated_margin_v = margin_v + sec_height + gap_scaled;
            out.push_str(&format!(
                "Dialogue: 0,{start},{end},Default,,0,0,{elevated_margin_v},,{wrapped}\n"
            ));

            let sec_dir = cue
                .secondary_dir
                .unwrap_or_else(|| detect_cue_dir(sec_text, dual.secondary_style.direction));
            let sec_escaped = escape_ass_text(sec_text);
            let sec_wrapped = if sec_dir == CueDir::Rtl {
                format!("{anim_prefix}\u{202B}{sec_escaped}\u{202C}")
            } else {
                format!("{anim_prefix}{sec_escaped}")
            };
            out.push_str(&format!(
                "Dialogue: 0,{start},{end},Secondary,,0,0,{margin_v},,{sec_wrapped}\n"
            ));
        } else {
            out.push_str(&format!(
                "Dialogue: 0,{start},{end},Default,,0,0,0,,{wrapped}\n"
            ));
        }
    }

    out
}

fn normalize_subtitle_input(content: &str) -> String {
    content
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n")
}

fn parse_timestamp_ms(raw: &str) -> Option<u64> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    let (hms_part, frac_part) = match s.rsplit_once(['.', ',']) {
        Some((a, b)) => (a, Some(b)),
        None => (s, None),
    };
    let parts: Vec<&str> = hms_part.split(':').collect();
    let (hours, minutes, seconds) = match parts.as_slice() {
        [m, sec] => (
            0u64,
            m.trim().parse::<u64>().ok()?,
            sec.trim().parse::<u64>().ok()?,
        ),
        [h, m, sec] => (
            h.trim().parse::<u64>().ok()?,
            m.trim().parse::<u64>().ok()?,
            sec.trim().parse::<u64>().ok()?,
        ),
        _ => return None,
    };
    let millis = if let Some(frac) = frac_part {
        let digits: String = frac.chars().take_while(|c| c.is_ascii_digit()).collect();
        match digits.len() {
            0 => 0u64,
            1 => digits.parse::<u64>().ok()? * 100,
            2 => digits.parse::<u64>().ok()? * 10,
            _ => digits[..3].parse::<u64>().ok()?,
        }
    } else {
        0u64
    };
    Some(((hours * 3600 + minutes * 60 + seconds) * 1000) + millis)
}

fn decode_basic_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lrm;", "\u{200e}")
        .replace("&rlm;", "\u{200f}")
}

fn clean_html_vtt_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut idx = 0;
    let bytes = raw.as_bytes();
    while idx < bytes.len() {
        let rest = &raw[idx..];
        if let Some(after_lt) = rest.strip_prefix('<') {
            if let Some(next_ch) = after_lt.chars().next()
                && (next_ch.is_ascii_alphabetic() || next_ch == '/' || next_ch.is_ascii_digit())
                && let Some(rel_end) = rest.find('>')
                && !rest[..rel_end].contains('\n')
            {
                idx += rel_end + 1;
                continue;
            }
        } else if rest.starts_with("{\\")
            && let Some(rel_end) = rest.find('}')
            && !rest[..rel_end].contains('\n')
        {
            idx += rel_end + 1;
            continue;
        }
        let ch = rest.chars().next().unwrap();
        out.push(ch);
        idx += ch.len_utf8();
    }
    let decoded = decode_basic_entities(&out);
    decoded
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

fn clean_ass_text(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    let mut in_override = false;
    while let Some(c) = chars.next() {
        if in_override {
            if c == '}' {
                in_override = false;
            }
            continue;
        }
        if c == '{' {
            in_override = true;
            continue;
        }
        if c == '\\' {
            match chars.peek().copied() {
                Some('N') | Some('n') => {
                    chars.next();
                    out.push('\n');
                    continue;
                }
                Some('h') => {
                    chars.next();
                    out.push(' ');
                    continue;
                }
                Some('{') => {
                    chars.next();
                    out.push('{');
                    continue;
                }
                Some('}') => {
                    chars.next();
                    out.push('}');
                    continue;
                }
                Some('\\') => {
                    chars.next();
                    out.push('\\');
                    continue;
                }
                _ => {}
            }
        }
        out.push(c);
    }
    out.lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

fn split_blank_line_blocks(normalized: &str) -> Vec<Vec<&str>> {
    let mut blocks = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in normalized.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line);
        }
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    blocks
}

fn parse_timing_line(line: &str) -> Option<(u64, u64)> {
    let (left, right) = line.split_once("-->")?;
    let start_ms = parse_timestamp_ms(left.trim())?;
    let end_token = right.split_whitespace().next()?;
    let end_ms = parse_timestamp_ms(end_token)?;
    Some((start_ms, if end_ms > start_ms { end_ms } else { start_ms + 100 }))
}

/// Parses `.srt`, `.vtt`, or `.ass`/`.ssa` subtitle content into `SubtitleCue` entries.
pub fn parse_subtitle_file_content(
    content: &str,
    ext: &str,
    override_dir: TextDir,
) -> Result<Vec<SubtitleCue>, String> {
    let normalized_ext = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    match normalized_ext.as_str() {
        "srt" => parse_srt(content, override_dir),
        "vtt" => parse_vtt(content, override_dir),
        "ass" | "ssa" => parse_ass(content, override_dir),
        _ => Err(format!("Unsupported subtitle format: {ext}")),
    }
}

/// Parses UTF-8 SubRip (`.srt`) content (BOM-safe, CRLF-safe, preserves ZWNJ).
pub fn parse_srt(content: &str, override_dir: TextDir) -> Result<Vec<SubtitleCue>, String> {
    let norm = normalize_subtitle_input(content);
    let blocks = split_blank_line_blocks(&norm);
    let mut cues = Vec::new();

    for block in blocks {
        let Some(timing_idx) = block.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        let Some((start_ms, end_ms)) = parse_timing_line(block[timing_idx]) else {
            continue;
        };
        let raw_text = block[timing_idx + 1..].join("\n");
        let text = clean_html_vtt_text(&raw_text);
        if text.is_empty() {
            continue;
        }
        let dir = detect_cue_dir(&text, override_dir);
        cues.push(SubtitleCue {
            index: cues.len() + 1,
            start_ms,
            end_ms,
            text,
            words: Vec::new(),
            dir,
            secondary_text: None,
            secondary_dir: None,
        });
    }

    cues.sort_by_key(|c| (c.start_ms, c.end_ms));
    for (i, c) in cues.iter_mut().enumerate() {
        c.index = i + 1;
    }
    Ok(cues)
}

fn is_vtt_meta_block(first_line: &str) -> bool {
    let t = first_line.trim_start();
    t == "NOTE"
        || t.starts_with("NOTE ")
        || t.starts_with("NOTE\t")
        || t == "STYLE"
        || t.starts_with("STYLE ")
        || t.starts_with("STYLE\t")
        || t == "REGION"
        || t.starts_with("REGION ")
        || t.starts_with("REGION\t")
}

/// Parses UTF-8 WebVTT (`.vtt`) content (skips header/NOTE/STYLE/REGION blocks, supports MM:SS.mmm & HH:MM:SS.mmm).
pub fn parse_vtt(content: &str, override_dir: TextDir) -> Result<Vec<SubtitleCue>, String> {
    let norm = normalize_subtitle_input(content);
    let blocks = split_blank_line_blocks(&norm);
    if blocks.is_empty() || !blocks[0][0].trim_start().starts_with("WEBVTT") {
        return Err("Invalid WebVTT file: missing WEBVTT header".to_string());
    }

    let mut cues = Vec::new();
    for block in blocks.into_iter().skip(1) {
        if is_vtt_meta_block(block[0]) {
            continue;
        }
        let Some(timing_idx) = block.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        let Some((start_ms, end_ms)) = parse_timing_line(block[timing_idx]) else {
            continue;
        };
        let raw_text = block[timing_idx + 1..].join("\n");
        let text = clean_html_vtt_text(&raw_text);
        if text.is_empty() {
            continue;
        }
        let dir = detect_cue_dir(&text, override_dir);
        cues.push(SubtitleCue {
            index: cues.len() + 1,
            start_ms,
            end_ms,
            text,
            words: Vec::new(),
            dir,
            secondary_text: None,
            secondary_dir: None,
        });
    }

    cues.sort_by_key(|c| (c.start_ms, c.end_ms));
    for (i, c) in cues.iter_mut().enumerate() {
        c.index = i + 1;
    }
    Ok(cues)
}

/// Parses UTF-8 SubStation Alpha (`.ass`/`.ssa`) `[Events]` dynamically using `Format:` column indices.
pub fn parse_ass(content: &str, override_dir: TextDir) -> Result<Vec<SubtitleCue>, String> {
    let norm = normalize_subtitle_input(content);
    let mut in_events = false;
    let mut start_idx = 1usize;
    let mut end_idx = 2usize;
    let mut text_idx = 9usize;
    let mut col_count = 10usize;
    let mut cues = Vec::new();

    for raw_line in norm.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_events = line.eq_ignore_ascii_case("[events]");
            continue;
        }
        if !in_events {
            continue;
        }
        if let Some(rest) = line
            .strip_prefix("Format:")
            .or_else(|| line.strip_prefix("format:"))
        {
            let fields: Vec<String> = rest
                .split(',')
                .map(|f| f.trim().to_ascii_lowercase())
                .collect();
            if !fields.is_empty() {
                col_count = fields.len();
                if let Some(i) = fields.iter().position(|f| f == "start") {
                    start_idx = i;
                }
                if let Some(i) = fields.iter().position(|f| f == "end") {
                    end_idx = i;
                }
                if let Some(i) = fields.iter().position(|f| f == "text") {
                    text_idx = i;
                }
            }
            continue;
        }

        let Some(rest) = line
            .strip_prefix("Dialogue:")
            .or_else(|| line.strip_prefix("dialogue:"))
        else {
            continue;
        };
        let rest = rest.trim_start();
        let parts: Vec<&str> = if text_idx + 1 == col_count {
            rest.splitn(col_count, ',').collect()
        } else {
            rest.split(',').collect()
        };
        let needed = start_idx.max(end_idx).max(text_idx);
        if parts.len() <= needed {
            continue;
        }
        let Some(start_ms) = parse_timestamp_ms(parts[start_idx]) else {
            continue;
        };
        let Some(raw_end_ms) = parse_timestamp_ms(parts[end_idx]) else {
            continue;
        };
        let end_ms = if raw_end_ms > start_ms {
            raw_end_ms
        } else {
            start_ms + 100
        };
        let text = clean_ass_text(parts[text_idx]);
        if text.is_empty() {
            continue;
        }
        let dir = detect_cue_dir(&text, override_dir);
        cues.push(SubtitleCue {
            index: cues.len() + 1,
            start_ms,
            end_ms,
            text,
            words: Vec::new(),
            dir,
            secondary_text: None,
            secondary_dir: None,
        });
    }

    cues.sort_by_key(|c| (c.start_ms, c.end_ms));
    for (i, c) in cues.iter_mut().enumerate() {
        c.index = i + 1;
    }
    Ok(cues)
}

/// Aligns each primary cue to the best overlapping secondary cue (or nearest within 500ms),
/// populating `secondary_text` and `secondary_dir`.
pub fn merge_secondary_track(
    primary: &mut [SubtitleCue],
    secondary: &[SubtitleCue],
    dir_override: TextDir,
) {
    const MAX_GAP_MS: u64 = 500;

    for p in primary.iter_mut() {
        p.secondary_text = None;
        p.secondary_dir = None;

        let p_mid = (p.start_ms + p.end_ms) / 2;
        let mut best_overlap: Option<(u64, u64, usize)> = None; // (overlap, neg_mid_diff, idx)
        let mut best_near: Option<(u64, u64, usize)> = None; // (gap, mid_diff, idx)

        for (idx, s) in secondary.iter().enumerate() {
            if s.text.trim().is_empty() {
                continue;
            }
            let overlap = p.end_ms.min(s.end_ms).saturating_sub(p.start_ms.max(s.start_ms));
            let s_mid = (s.start_ms + s.end_ms) / 2;
            let mid_diff = p_mid.abs_diff(s_mid);

            if overlap > 0 {
                let replace = match best_overlap {
                    None => true,
                    Some((bo, bdiff, _)) => overlap > bo || (overlap == bo && mid_diff < bdiff),
                };
                if replace {
                    best_overlap = Some((overlap, mid_diff, idx));
                }
            } else {
                let gap = if s.end_ms < p.start_ms {
                    p.start_ms - s.end_ms
                } else {
                    s.start_ms.saturating_sub(p.end_ms)
                };
                if gap <= MAX_GAP_MS {
                    let replace = match best_near {
                        None => true,
                        Some((bg, bdiff, _)) => gap < bg || (gap == bg && mid_diff < bdiff),
                    };
                    if replace {
                        best_near = Some((gap, mid_diff, idx));
                    }
                }
            }
        }

        let matched_idx = best_overlap.map(|(_, _, i)| i).or_else(|| best_near.map(|(_, _, i)| i));
        if let Some(idx) = matched_idx {
            let text = secondary[idx].text.trim().to_string();
            p.secondary_dir = Some(detect_cue_dir(&text, dir_override));
            p.secondary_text = Some(text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::SegmentPreset;

    fn word(text: &str, start_ms: u64, end_ms: u64) -> WordTiming {
        WordTiming {
            text: text.to_string(),
            start_ms,
            end_ms,
            join: false,
        }
    }

    #[test]
    fn preserves_zwnj_and_detects_rtl() {
        let text = "می\u{200c}دونستید نرم\u{200c}افزار آنتی\u{200c}گراویتی عالیه؟";
        assert_eq!(detect_cue_dir(text, TextDir::Auto), CueDir::Rtl);
        let words = vec![
            word("می\u{200c}دونستید", 0, 500),
            word("نرم\u{200c}افزار", 520, 1000),
            word("آنتی\u{200c}گراویتی", 1020, 1700),
        ];
        let cues = segment_words(&words, &SegmentConfig::for_preset(SegmentPreset::Reels, false), "fa");
        assert!(!cues.is_empty());
        let joined: String = cues.iter().map(|c| c.text.as_str()).collect::<Vec<_>>().join(" ");
        assert!(joined.contains("می\u{200c}دونستید"));
        assert!(joined.contains("نرم\u{200c}افزار"));
        assert!(joined.contains("آنتی\u{200c}گراویتی"));
        assert_eq!(cues[0].dir, CueDir::Rtl);
    }

    #[test]
    fn mixed_persian_english_direction() {
        let fa_dominant = "سلام دوستان به TinySub خوش اومدید";
        let en_dominant = "Welcome to TinySub نسخه جدید";
        assert_eq!(detect_cue_dir(fa_dominant, TextDir::Auto), CueDir::Rtl);
        assert_eq!(detect_cue_dir(en_dominant, TextDir::Auto), CueDir::Ltr);
        assert_eq!(detect_cue_dir(fa_dominant, TextDir::Ltr), CueDir::Ltr);
        assert_eq!(detect_cue_dir(en_dominant, TextDir::Rtl), CueDir::Rtl);
    }

    #[test]
    fn splits_on_pause_and_punctuation_monotonic() {
        let words = vec![
            word("Hello", 0, 400),
            word("world.", 420, 800),
            word("Second", 1500, 1900),
            word("line", 1920, 2200),
        ];
        let cfg = SegmentConfig::for_preset(SegmentPreset::Reels, false);
        let cues = segment_words(&words, &cfg, "en");
        assert_eq!(cues.len(), 2);
        assert!(cues[0].end_ms <= cues[1].start_ms);
        assert_eq!(cues[0].dir, CueDir::Ltr);
        assert!(cues[0].text.contains("Hello world."));
        assert!(cues[1].text.contains("Second line"));
    }

    #[test]
    fn cjk_no_space_joining_and_wrapping() {
        let words = vec![
            WordTiming { text: "你".into(), start_ms: 0, end_ms: 200, join: true },
            WordTiming { text: "好".into(), start_ms: 200, end_ms: 400, join: true },
            WordTiming { text: "世".into(), start_ms: 400, end_ms: 600, join: true },
            WordTiming { text: "界".into(), start_ms: 600, end_ms: 800, join: true },
            WordTiming { text: "。".into(), start_ms: 800, end_ms: 900, join: true },
        ];
        let cfg = SegmentConfig::for_preset(SegmentPreset::Reels, true);
        let cues = segment_words(&words, &cfg, "zh");
        assert_eq!(cues.len(), 1);
        assert_eq!(cues[0].text, "你好世界。");
    }

    #[test]
    fn handles_zero_and_overlapping_edge_cases() {
        let mut cues = vec![
            SubtitleCue {
                index: 1,
                start_ms: 500,
                end_ms: 500,
                text: "a".into(),
                words: vec![],
                dir: CueDir::Ltr,
                secondary_text: None,
                secondary_dir: None,
            },
            SubtitleCue {
                index: 2,
                start_ms: 400,
                end_ms: 600,
                text: "b".into(),
                words: vec![],
                dir: CueDir::Ltr,
                secondary_text: None,
                secondary_dir: None,
            },
        ];
        ensure_monotonic_non_overlapping(&mut cues);
        assert!(cues[0].end_ms > cues[0].start_ms);
        assert!(cues[0].end_ms <= cues[1].start_ms);
        assert!(cues[1].end_ms > cues[1].start_ms);
    }

    #[test]
    fn formats_srt_vtt_ass_without_bom() {
        let cues = vec![SubtitleCue {
            index: 1,
            start_ms: 1234,
            end_ms: 3456,
            text: "سلام، دنیا!".into(),
            words: vec![word("سلام،", 1234, 2100), word("دنیا!", 2150, 3456)],
            dir: CueDir::Rtl,
            secondary_text: None,
            secondary_dir: None,
        }];
        let srt = to_srt(&cues, false);
        assert!(!srt.starts_with('\u{feff}'));
        assert!(srt.contains("00:00:01,234 --> 00:00:03,456"));
        assert!(srt.contains("سلام، دنیا!"));

        let srt_rtl = to_srt(&cues, true);
        assert!(srt_rtl.contains('\u{202B}'));

        let vtt = to_vtt(&cues);
        assert!(vtt.starts_with("WEBVTT\n\n"));
        assert!(vtt.contains("00:00:01.234 --> 00:00:03.456"));

        let style = SubtitleStyle::karaoke_highlight(true);
        let ass = to_ass(&cues, &style, 1080, 1920);
        assert!(ass.contains("PlayResX: 1080"));
        assert!(ass.contains("PlayResY: 1920"));
        assert!(ass.contains("Vazirmatn"));
        assert!(ass.contains("\\kf"));
    }

    #[test]
    fn parses_srt_with_bom_crlf_html_tags_and_zwnj() {
        let srt = "\u{feff}1\r\n00:00:01,200 --> 00:00:03,450\r\n<i>سلام\u{200c}علیکم</i> <b>دوستان</b>\r\n\r\n2\r\n00:00:04.000 --> 00:00:05.500\r\n{\\an8}Hello world\r\n";
        let cues = parse_subtitle_file_content(srt, ".srt", TextDir::Auto).unwrap();
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].start_ms, 1200);
        assert_eq!(cues[0].end_ms, 3450);
        assert_eq!(cues[0].text, "سلام\u{200c}علیکم دوستان");
        assert_eq!(cues[0].dir, CueDir::Rtl);
        assert_eq!(cues[0].secondary_text, None);
        assert_eq!(cues[1].text, "Hello world");
        assert_eq!(cues[1].dir, CueDir::Ltr);
    }

    #[test]
    fn parses_vtt_skipping_notes_styles_and_short_timestamps() {
        let vtt = "\u{feff}WEBVTT\nKind: captions\nLanguage: en\n\nNOTE This is a comment\nwith two lines\n\nSTYLE\n::cue { color: yellow; }\n\nREGION\nid:top\n\n00:05.250 --> 00:08.500 align:start\n<v Speaker>First <c.highlight>line</c>\n\n01:02:03.100 --> 01:02:05.900\nمی\u{200c}روم\n";
        let cues = parse_subtitle_file_content(vtt, "vtt", TextDir::Auto).unwrap();
        assert_eq!(cues.len(), 2);
        assert_eq!(cues[0].start_ms, 5250);
        assert_eq!(cues[0].end_ms, 8500);
        assert_eq!(cues[0].text, "First line");
        assert_eq!(cues[0].dir, CueDir::Ltr);
        assert_eq!(cues[1].start_ms, 3723100);
        assert_eq!(cues[1].end_ms, 3725900);
        assert_eq!(cues[1].text, "می\u{200c}روم");
        assert_eq!(cues[1].dir, CueDir::Rtl);
    }

    #[test]
    fn parses_ass_with_dynamic_format_overrides_and_commas() {
        let ass = "\u{feff}[Script Info]\r\nTitle: Test\r\n\r\n[Events]\r\nFormat: Start, End, Style, Text\r\nDialogue: 0:00:01.05,0:00:03.50,Default,{\\pos(540,900)}سلام, دنیا\\Nمی\u{200c}بینمت\r\n";
        let cues = parse_subtitle_file_content(ass, "ass", TextDir::Auto).unwrap();
        assert_eq!(cues.len(), 1);
        assert_eq!(cues[0].start_ms, 1050);
        assert_eq!(cues[0].end_ms, 3500);
        assert_eq!(cues[0].text, "سلام, دنیا\nمی\u{200c}بینمت");
        assert_eq!(cues[0].dir, CueDir::Rtl);
    }

    #[test]
    fn merges_secondary_track_by_overlap_and_nearest_within_500ms() {
        let mut primary = vec![
            SubtitleCue {
                index: 1,
                start_ms: 1000,
                end_ms: 3000,
                text: "سلام".into(),
                words: vec![],
                dir: CueDir::Rtl,
                secondary_text: None,
                secondary_dir: None,
            },
            SubtitleCue {
                index: 2,
                start_ms: 5000,
                end_ms: 6000,
                text: "خداحافظ".into(),
                words: vec![],
                dir: CueDir::Rtl,
                secondary_text: None,
                secondary_dir: None,
            },
            SubtitleCue {
                index: 3,
                start_ms: 10000,
                end_ms: 11000,
                text: "تنها".into(),
                words: vec![],
                dir: CueDir::Rtl,
                secondary_text: None,
                secondary_dir: None,
            },
        ];
        let secondary = vec![
            SubtitleCue {
                index: 1,
                start_ms: 900,
                end_ms: 1200,
                text: "Short".into(),
                words: vec![],
                dir: CueDir::Ltr,
                secondary_text: None,
                secondary_dir: None,
            },
            SubtitleCue {
                index: 2,
                start_ms: 1300,
                end_ms: 2900,
                text: "Hello".into(),
                words: vec![],
                dir: CueDir::Ltr,
                secondary_text: None,
                secondary_dir: None,
            },
            SubtitleCue {
                index: 3,
                start_ms: 6350,
                end_ms: 7000,
                text: "Goodbye".into(),
                words: vec![],
                dir: CueDir::Ltr,
                secondary_text: None,
                secondary_dir: None,
            },
            SubtitleCue {
                index: 4,
                start_ms: 12000,
                end_ms: 13000,
                text: "Too far".into(),
                words: vec![],
                dir: CueDir::Ltr,
                secondary_text: None,
                secondary_dir: None,
            },
        ];

        merge_secondary_track(&mut primary, &secondary, TextDir::Auto);
        assert_eq!(primary[0].secondary_text.as_deref(), Some("Hello"));
        assert_eq!(primary[0].secondary_dir, Some(CueDir::Ltr));
        assert_eq!(primary[1].secondary_text.as_deref(), Some("Goodbye"));
        assert_eq!(primary[1].secondary_dir, Some(CueDir::Ltr));
        assert_eq!(primary[2].secondary_text, None);
    }

    #[test]
    fn exports_dual_lang_srt_vtt_and_ass_with_animations_and_persian_fallback() {
        use crate::models::{DualLangSettings, SecondarySubtitleStyle};

        let cues = vec![SubtitleCue {
            index: 1,
            start_ms: 1000,
            end_ms: 3000,
            text: "سلام دنیا".into(),
            words: vec![word("سلام", 1000, 1900), word("دنیا", 1950, 3000)],
            dir: CueDir::Rtl,
            secondary_text: Some("Hello world".into()),
            secondary_dir: Some(CueDir::Ltr),
        }];

        let srt = to_srt(&cues, true);
        assert!(srt.contains("\u{202B}سلام دنیا\u{202C}\nHello world\n"));

        let vtt = to_vtt(&cues);
        assert!(vtt.contains("سلام دنیا\nHello world\n\n"));

        // Dual-lang + Fade + Persian fallback when primary font lacks Persian glyphs
        let mut style = SubtitleStyle::classic_outline(true);
        style.font_family = "Inter".into();
        style.animation = SubtitleAnimation::Fade;
        style.dual_lang = Some(DualLangSettings {
            enabled: true,
            secondary_style: SecondarySubtitleStyle::default(),
            gap_px: 8.0,
        });
        let ass_fade = to_ass_with_font_support(&cues, &style, 1080, 1920, false, true);
        assert!(ass_fade.contains("Style: Default,Vazirmatn,"));
        assert!(ass_fade.contains("Style: Secondary,Inter,"));
        assert!(ass_fade.contains("{\\fad(150,150)}"));
        assert!(ass_fade.contains("Dialogue: 0,0:00:01.00,0:00:03.00,Default,"));
        assert!(ass_fade.contains("Dialogue: 0,0:00:01.00,0:00:03.00,Secondary,"));

        // Pop animation
        style.animation = SubtitleAnimation::Pop;
        let ass_pop = to_ass_with_font_support(&cues, &style, 1080, 1920, true, true);
        assert!(ass_pop.contains("Style: Default,Inter,"));
        assert!(ass_pop.contains("{\\fscx85\\fscy85\\t(0,120,\\fscx105\\fscy105)\\t(120,200,\\fscx100\\fscy100)}"));

        // ActiveWordPill -> \kf tags
        style.animation = SubtitleAnimation::ActiveWordPill;
        let ass_pill = to_ass_with_font_support(&cues, &style, 1080, 1920, true, true);
        assert!(ass_pill.contains("\\kf90"));
        assert!(ass_pill.contains("\\kf105"));
    }
}
