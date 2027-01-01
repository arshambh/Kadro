use crate::models::FontInfo;
use base64::Engine as _;
use std::fs;
use std::path::{Component, Path};

pub const BUNDLED_FONT_FILES: &[&str] = &[
    "Vazirmatn-Regular.ttf",
    "Vazirmatn-SemiBold.ttf",
    "Vazirmatn-Bold.ttf",
];

/// Core Persian/Arabic letters required to render Persian subtitles cleanly.
const PERSIAN_CODEPOINTS: &[u32] = &[
    0x0627, // ا Alef
    0x0628, // ب Be
    0x067E, // پ Pe
    0x0686, // چ Che
    0x0698, // ژ Zhe
    0x06AF, // گ Gaf
    0x06A9, // ک Keheh
    0x06CC, // ی Farsi Yeh
];

/// MacRoman lookup table for bytes 0x80..=0xFF.
const MAC_ROMAN_HIGH: [char; 128] = [
    '\u{00C4}', '\u{00C5}', '\u{00C7}', '\u{00C9}', '\u{00D1}', '\u{00D6}', '\u{00DC}', '\u{00E1}',
    '\u{00E0}', '\u{00E2}', '\u{00E4}', '\u{00E3}', '\u{00E5}', '\u{00E7}', '\u{00E9}', '\u{00E8}',
    '\u{00EA}', '\u{00EB}', '\u{00ED}', '\u{00EC}', '\u{00EE}', '\u{00EF}', '\u{00F1}', '\u{00F3}',
    '\u{00F2}', '\u{00F4}', '\u{00F6}', '\u{00F5}', '\u{00FA}', '\u{00F9}', '\u{00FB}', '\u{00FC}',
    '\u{2020}', '\u{00B0}', '\u{00A2}', '\u{00A3}', '\u{00A7}', '\u{2022}', '\u{00B6}', '\u{00DF}',
    '\u{00AE}', '\u{00A9}', '\u{2122}', '\u{00B4}', '\u{00A8}', '\u{2260}', '\u{00C6}', '\u{00D8}',
    '\u{221E}', '\u{00B1}', '\u{2264}', '\u{2265}', '\u{00A5}', '\u{00B5}', '\u{2202}', '\u{2211}',
    '\u{220F}', '\u{03C0}', '\u{222B}', '\u{00AA}', '\u{00BA}', '\u{03A9}', '\u{00E6}', '\u{00F8}',
    '\u{00BF}', '\u{00A1}', '\u{00AC}', '\u{221A}', '\u{0192}', '\u{2248}', '\u{2206}', '\u{00AB}',
    '\u{00BB}', '\u{2026}', '\u{00A0}', '\u{00C0}', '\u{00C3}', '\u{00D5}', '\u{0152}', '\u{0153}',
    '\u{2013}', '\u{2014}', '\u{201C}', '\u{201D}', '\u{2018}', '\u{2019}', '\u{00F7}', '\u{25CA}',
    '\u{00FF}', '\u{0178}', '\u{2044}', '\u{20AC}', '\u{2039}', '\u{203A}', '\u{FB01}', '\u{FB02}',
    '\u{2021}', '\u{00B7}', '\u{201A}', '\u{201E}', '\u{2030}', '\u{00C2}', '\u{00CA}', '\u{00C1}',
    '\u{00CB}', '\u{00C8}', '\u{00CD}', '\u{00CE}', '\u{00CF}', '\u{00CC}', '\u{00D3}', '\u{00D4}',
    '\u{F8FF}', '\u{00D2}', '\u{00DA}', '\u{00DB}', '\u{00D9}', '\u{0131}', '\u{02C6}', '\u{02DC}',
    '\u{00AF}', '\u{02D8}', '\u{02D9}', '\u{02DA}', '\u{00B8}', '\u{02DD}', '\u{02DB}', '\u{02C7}',
];

#[inline]
fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset.checked_add(2)?)?;
    Some(u16::from_be_bytes([slice[0], slice[1]]))
}

#[inline]
fn read_i16(bytes: &[u8], offset: usize) -> Option<i16> {
    read_u16(bytes, offset).map(|v| v as i16)
}

#[inline]
fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn font_format_from_ext(ext: &str) -> Option<&'static str> {
    match ext.to_ascii_lowercase().as_str() {
        "ttf" => Some("truetype"),
        "otf" => Some("opentype"),
        "woff2" => Some("woff2"),
        _ => None,
    }
}

pub fn is_bundled_font_file(file_name: &str) -> bool {
    BUNDLED_FONT_FILES
        .iter()
        .any(|&bundled| bundled.eq_ignore_ascii_case(file_name))
        || file_name.to_ascii_lowercase().starts_with("vazirmatn-")
}

fn validate_direct_font_filename(file_name: &str) -> Result<(), String> {
    if file_name.is_empty()
        || file_name == "."
        || file_name == ".."
        || file_name.contains('/')
        || file_name.contains('\\')
        || file_name.contains("..")
        || file_name.contains('\0')
        || file_name.contains(':')
    {
        return Err(format!("Invalid font file name: {file_name}"));
    }

    let mut components = Path::new(file_name).components();
    match (components.next(), components.next()) {
        (Some(Component::Normal(_)), None) => Ok(()),
        _ => Err(format!("Invalid font file name: {file_name}")),
    }
}

fn sanitize_font_filename(raw_name: &str) -> Result<String, String> {
    validate_direct_font_filename(raw_name)?;

    let path = Path::new(raw_name);
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_ascii_lowercase())
        .filter(|e| font_format_from_ext(e).is_some())
        .ok_or_else(|| format!("Unsupported font file extension: {raw_name}"))?;

    let raw_stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .trim();

    let mut clean_stem = String::with_capacity(raw_stem.len());
    for ch in raw_stem.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' || ch == '.' || ch == ' ' {
            clean_stem.push(ch);
        } else if !ch.is_control() {
            clean_stem.push('_');
        }
    }

    let trimmed = clean_stem.trim_matches(|c: char| c == ' ' || c == '.');
    if trimmed.is_empty() || trimmed.contains("..") {
        return Err(format!("Invalid font file name: {raw_name}"));
    }

    Ok(format!("{trimmed}.{ext}"))
}

fn derive_family_from_filename(file_name: &str) -> String {
    let stem = Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(file_name);

    let lower = stem.to_ascii_lowercase();
    let suffixes = [
        "-extrabold",
        "_extrabold",
        "-semibold",
        "_semibold",
        "-demibold",
        "_demibold",
        "-regular",
        "_regular",
        "-medium",
        "_medium",
        "-light",
        "_light",
        "-black",
        "_black",
        "-heavy",
        "_heavy",
        "-bold",
        "_bold",
        "-italic",
        "_italic",
    ];

    let mut stripped = stem;
    for suffix in suffixes {
        if lower.ends_with(suffix) && stem.len() > suffix.len() {
            stripped = &stem[..stem.len() - suffix.len()];
            break;
        }
    }

    let cleaned = stripped
        .replace(['_', '-'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");

    if cleaned.is_empty() {
        stem.to_string()
    } else {
        cleaned
    }
}

fn infer_weight_from_filename(file_name: &str) -> Option<u16> {
    let lower = Path::new(file_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(file_name)
        .to_ascii_lowercase();

    if lower.contains("semibold")
        || lower.contains("semi-bold")
        || lower.contains("semi_bold")
        || lower.contains("demibold")
        || lower.contains("medium")
    {
        Some(600)
    } else if lower.contains("bold") || lower.contains("black") || lower.contains("heavy") {
        Some(700)
    } else {
        None
    }
}

fn decode_utf16_be(bytes: &[u8]) -> Option<String> {
    if bytes.len() < 2 || !bytes.len().is_multiple_of(2) {
        return None;
    }
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&[hi, lo]| u16::from_be_bytes([hi, lo]))
        .collect();
    let decoded = String::from_utf16_lossy(&units);
    let cleaned = decoded.trim_matches(|c: char| c == '\0' || c.is_whitespace());
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.to_string())
    }
}

fn decode_mac_roman(bytes: &[u8]) -> Option<String> {
    let mut out = String::with_capacity(bytes.len());
    for &b in bytes {
        if b == 0 {
            continue;
        }
        if b < 0x80 {
            out.push(b as char);
        } else {
            out.push(MAC_ROMAN_HIGH[(b - 0x80) as usize]);
        }
    }
    let cleaned = out.trim();
    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.to_string())
    }
}

#[derive(Debug)]
struct SfntMetadata {
    family: Option<String>,
    weight: Option<u16>,
    supports_persian_arabic: bool,
}

fn find_sfnt_tables(bytes: &[u8]) -> Option<Vec<([u8; 4], &[u8])>> {
    if bytes.len() < 12 {
        return None;
    }

    // Handle TTC (TrueType Collection) header by jumping to the first font offset if valid.
    let font_start = if &bytes[0..4] == b"ttcf" {
        let num_fonts = read_u32(bytes, 8)?;
        if num_fonts == 0 {
            return None;
        }
        let first_offset = read_u32(bytes, 12)? as usize;
        if first_offset.checked_add(12)? > bytes.len() {
            return None;
        }
        first_offset
    } else {
        0
    };

    let sfnt = bytes.get(font_start..)?;
    if sfnt.len() < 12 {
        return None;
    }

    let version = &sfnt[0..4];
    let valid_sfnt = version == [0x00, 0x01, 0x00, 0x00]
        || version == b"OTTO"
        || version == b"true"
        || version == b"typ1";
    if !valid_sfnt {
        return None;
    }

    let num_tables = read_u16(sfnt, 4)? as usize;
    let dir_end = 12usize.checked_add(num_tables.checked_mul(16)?)?;
    if dir_end > sfnt.len() {
        return None;
    }

    let mut tables = Vec::with_capacity(num_tables);
    for i in 0..num_tables {
        let rec_off = 12 + i * 16;
        let tag = [
            sfnt[rec_off],
            sfnt[rec_off + 1],
            sfnt[rec_off + 2],
            sfnt[rec_off + 3],
        ];
        let offset = read_u32(sfnt, rec_off + 8)? as usize;
        let length = read_u32(sfnt, rec_off + 12)? as usize;
        let end = offset.checked_add(length)?;
        if end <= bytes.len() {
            tables.push((tag, &bytes[offset..end]));
        }
    }

    Some(tables)
}

fn parse_name_table_family(name_table: &[u8]) -> Option<String> {
    if name_table.len() < 6 {
        return None;
    }

    let count = read_u16(name_table, 2)? as usize;
    let string_offset = read_u16(name_table, 4)? as usize;
    if string_offset > name_table.len() {
        return None;
    }

    let records_end = 6usize.checked_add(count.checked_mul(12)?)?;
    let max_records = if records_end <= name_table.len() {
        count
    } else {
        (name_table.len().saturating_sub(6)) / 12
    };

    // Rank candidates:
    // NameID 16 preferred over NameID 1.
    // Within each NameID: Platform 3 English (0x0409) > Platform 3/0 UTF-16BE > Platform 1 MacRoman.
    let mut best_priority: u8 = u8::MAX;
    let mut best_name: Option<String> = None;

    for i in 0..max_records {
        let off = 6 + i * 12;
        let platform_id = read_u16(name_table, off)?;
        let encoding_id = read_u16(name_table, off + 2)?;
        let language_id = read_u16(name_table, off + 4)?;
        let name_id = read_u16(name_table, off + 6)?;
        let length = read_u16(name_table, off + 8)? as usize;
        let str_rel = read_u16(name_table, off + 10)? as usize;

        if name_id != 16 && name_id != 1 {
            continue;
        }

        let str_start = match string_offset.checked_add(str_rel) {
            Some(v) => v,
            None => continue,
        };
        let str_end = match str_start.checked_add(length) {
            Some(v) if v <= name_table.len() => v,
            _ => continue,
        };

        let raw = &name_table[str_start..str_end];
        let (decoded, platform_rank) = match platform_id {
            3 => {
                // Windows UTF-16BE (encoding 0/1/10)
                let text = decode_utf16_be(raw);
                let rank = if language_id == 0x0409 { 0 } else { 1 };
                (text, rank)
            }
            0 => {
                // Unicode UTF-16BE
                let text = decode_utf16_be(raw);
                (text, 2)
            }
            1 if encoding_id == 0 => {
                // Macintosh Roman
                let text = decode_mac_roman(raw);
                (text, if language_id == 0 { 3 } else { 4 })
            }
            1 => (decode_mac_roman(raw), 5),
            _ => (None, 9),
        };

        if let Some(name) = decoded {
            let name_id_rank = if name_id == 16 { 0 } else { 10 };
            let priority = name_id_rank + platform_rank;
            if priority < best_priority {
                best_priority = priority;
                best_name = Some(name);
                if priority == 0 {
                    break;
                }
            }
        }
    }

    best_name
}

fn parse_os2_weight(os2_table: &[u8]) -> Option<u16> {
    let weight = read_u16(os2_table, 4)?;
    if (100..=950).contains(&weight) {
        Some(weight)
    } else {
        None
    }
}

fn cmap_format4_has_codepoint(subtable: &[u8], cp: u32) -> bool {
    if cp > 0xFFFF || subtable.len() < 16 {
        return false;
    }
    let seg_count_x2 = match read_u16(subtable, 6) {
        Some(v) if v >= 2 && v % 2 == 0 => v as usize,
        _ => return false,
    };
    let seg_count = seg_count_x2 / 2;

    let end_codes_off = 14usize;
    let start_codes_off = match end_codes_off
        .checked_add(seg_count_x2)
        .and_then(|v| v.checked_add(2))
    {
        Some(v) => v,
        None => return false,
    };
    let id_delta_off = match start_codes_off.checked_add(seg_count_x2) {
        Some(v) => v,
        None => return false,
    };
    let id_range_off = match id_delta_off.checked_add(seg_count_x2) {
        Some(v) => v,
        None => return false,
    };
    let arrays_end = match id_range_off.checked_add(seg_count_x2) {
        Some(v) => v,
        None => return false,
    };
    if arrays_end > subtable.len() {
        return false;
    }

    let target = cp as u16;
    for i in 0..seg_count {
        let idx_off = i * 2;
        let Some(end_code) = read_u16(subtable, end_codes_off + idx_off) else {
            return false;
        };
        let Some(start_code) = read_u16(subtable, start_codes_off + idx_off) else {
            return false;
        };
        if start_code == 0xFFFF && end_code == 0xFFFF {
            break;
        }
        if target < start_code || target > end_code {
            continue;
        }

        let Some(id_delta) = read_i16(subtable, id_delta_off + idx_off) else {
            return false;
        };
        let range_pos = id_range_off + idx_off;
        let Some(id_range_offset) = read_u16(subtable, range_pos) else {
            return false;
        };

        if id_range_offset == 0 {
            let glyph_id = target.wrapping_add(id_delta as u16);
            return glyph_id != 0;
        }

        let glyph_byte_off = match range_pos
            .checked_add(id_range_offset as usize)
            .and_then(|v| v.checked_add(((target - start_code) as usize) * 2))
        {
            Some(v) => v,
            None => return false,
        };
        let Some(raw_glyph) = read_u16(subtable, glyph_byte_off) else {
            return false;
        };
        if raw_glyph == 0 {
            return false;
        }
        let glyph_id = raw_glyph.wrapping_add(id_delta as u16);
        return glyph_id != 0;
    }

    false
}

fn cmap_format12_has_codepoint(subtable: &[u8], cp: u32) -> bool {
    if subtable.len() < 16 {
        return false;
    }
    let Some(num_groups_raw) = read_u32(subtable, 12) else {
        return false;
    };
    let max_possible_groups = (subtable.len() - 16) / 12;
    let num_groups = (num_groups_raw as usize).min(max_possible_groups);

    // Groups in format 12 are sorted by startCharCode; binary search safely.
    let mut lo = 0usize;
    let mut hi = num_groups;
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        let off = 16 + mid * 12;
        let (Some(start), Some(end), Some(start_glyph)) = (
            read_u32(subtable, off),
            read_u32(subtable, off + 4),
            read_u32(subtable, off + 8),
        ) else {
            return false;
        };

        if cp < start {
            hi = mid;
        } else if cp > end {
            lo = mid + 1;
        } else {
            let glyph_id = start_glyph.saturating_add(cp - start);
            return glyph_id != 0;
        }
    }

    false
}

fn parse_cmap_supports_persian(cmap_table: &[u8]) -> bool {
    if cmap_table.len() < 4 {
        return false;
    }
    let Some(num_tables) = read_u16(cmap_table, 2) else {
        return false;
    };
    let max_records = (cmap_table.len().saturating_sub(4)) / 8;
    let count = (num_tables as usize).min(max_records);

    let mut covered = [false; PERSIAN_CODEPOINTS.len()];

    for i in 0..count {
        let rec_off = 4 + i * 8;
        let (Some(platform_id), Some(encoding_id), Some(subtable_off_u32)) = (
            read_u16(cmap_table, rec_off),
            read_u16(cmap_table, rec_off + 2),
            read_u32(cmap_table, rec_off + 4),
        ) else {
            continue;
        };

        // Only inspect Unicode-indexed subtables (Platform 0 Unicode, or Platform 3 Windows Unicode BMP/UCS-4).
        let is_unicode_subtable =
            platform_id == 0 || (platform_id == 3 && (encoding_id == 1 || encoding_id == 10));
        if !is_unicode_subtable {
            continue;
        }

        let subtable_off = subtable_off_u32 as usize;
        if subtable_off >= cmap_table.len() {
            continue;
        }
        let subtable = &cmap_table[subtable_off..];
        let Some(format) = read_u16(subtable, 0) else {
            continue;
        };

        match format {
            4 => {
                for (idx, &cp) in PERSIAN_CODEPOINTS.iter().enumerate() {
                    if !covered[idx] && cmap_format4_has_codepoint(subtable, cp) {
                        covered[idx] = true;
                    }
                }
            }
            12 => {
                for (idx, &cp) in PERSIAN_CODEPOINTS.iter().enumerate() {
                    if !covered[idx] && cmap_format12_has_codepoint(subtable, cp) {
                        covered[idx] = true;
                    }
                }
            }
            _ => {}
        }

        if covered.iter().all(|&c| c) {
            return true;
        }
    }

    covered.iter().all(|&c| c)
}

fn parse_sfnt_metadata(bytes: &[u8]) -> SfntMetadata {
    let Some(tables) = find_sfnt_tables(bytes) else {
        return SfntMetadata {
            family: None,
            weight: None,
            supports_persian_arabic: false,
        };
    };

    let mut family = None;
    let mut weight = None;
    let mut supports_persian_arabic = false;

    for (tag, data) in tables {
        match &tag {
            b"name" if family.is_none() => {
                family = parse_name_table_family(data);
            }
            b"OS/2" if weight.is_none() => {
                weight = parse_os2_weight(data);
            }
            b"cmap" if !supports_persian_arabic => {
                supports_persian_arabic = parse_cmap_supports_persian(data);
            }
            _ => {}
        }
    }

    SfntMetadata {
        family,
        weight,
        supports_persian_arabic,
    }
}

fn build_font_info(path: &Path) -> Result<FontInfo, String> {
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("Invalid font path: {}", path.display()))?
        .to_string();

    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let format = font_format_from_ext(&ext)
        .ok_or_else(|| format!("Unsupported font extension: {file_name}"))?
        .to_string();

    let meta = fs::metadata(path)
        .map_err(|e| format!("Failed to read metadata for {}: {e}", path.display()))?;
    let size_bytes = meta.len();

    let bundled = is_bundled_font_file(&file_name);
    let fallback_family = derive_family_from_filename(&file_name);
    let filename_weight = infer_weight_from_filename(&file_name);

    let (family, weight, supports_persian_arabic) = if format == "woff2" {
        (fallback_family, filename_weight.unwrap_or(400), false)
    } else {
        let bytes = fs::read(path)
            .map_err(|e| format!("Failed to read font {}: {e}", path.display()))?;
        let sfnt = parse_sfnt_metadata(&bytes);
        (
            sfnt.family.unwrap_or(fallback_family),
            filename_weight.or(sfnt.weight).unwrap_or(400),
            sfnt.supports_persian_arabic,
        )
    };

    Ok(FontInfo {
        family,
        file_name,
        file_path: path.to_string_lossy().to_string(),
        format,
        weight,
        bundled,
        supports_persian_arabic,
        size_bytes,
    })
}

pub fn list_fonts_in_dir(fonts_dir: &Path) -> Vec<FontInfo> {
    let Ok(entries) = fs::read_dir(fonts_dir) else {
        return Vec::new();
    };

    let mut fonts = Vec::new();
    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        if font_format_from_ext(ext).is_none() {
            continue;
        }
        if let Ok(info) = build_font_info(&path) {
            fonts.push(info);
        }
    }

    fonts.sort_by(|a, b| {
        b.bundled
            .cmp(&a.bundled)
            .then_with(|| a.family.to_lowercase().cmp(&b.family.to_lowercase()))
            .then_with(|| a.weight.cmp(&b.weight))
            .then_with(|| a.file_name.to_lowercase().cmp(&b.file_name.to_lowercase()))
    });

    fonts
}

pub fn import_font_file(fonts_dir: &Path, source_path: &Path) -> Result<FontInfo, String> {
    if source_path
        .components()
        .any(|c| matches!(c, Component::ParentDir))
    {
        return Err("Font source path must not contain traversal segments".to_string());
    }

    if !source_path.is_file() {
        return Err(format!(
            "Font file does not exist: {}",
            source_path.display()
        ));
    }

    let raw_name = source_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("Invalid font file name: {}", source_path.display()))?;
    let clean_name = sanitize_font_filename(raw_name)?;

    fs::create_dir_all(fonts_dir)
        .map_err(|e| format!("Failed to create fonts directory {}: {e}", fonts_dir.display()))?;

    let dst = fonts_dir.join(&clean_name);
    let same_file = match (fs::canonicalize(source_path), fs::canonicalize(&dst)) {
        (Ok(a), Ok(b)) => a == b,
        _ => source_path == dst,
    };

    if !same_file {
        fs::copy(source_path, &dst).map_err(|e| {
            format!(
                "Failed to copy font {} to {}: {e}",
                source_path.display(),
                dst.display()
            )
        })?;
    }

    build_font_info(&dst)
}

pub fn delete_font_file(fonts_dir: &Path, file_name: &str) -> Result<(), String> {
    validate_direct_font_filename(file_name)?;

    if is_bundled_font_file(file_name) {
        return Err(format!("Cannot delete bundled font: {file_name}"));
    }

    let target = fonts_dir.join(file_name);
    if !target.is_file() {
        return Err(format!("Font not found: {file_name}"));
    }

    fs::remove_file(&target)
        .map_err(|e| format!("Failed to delete font {file_name}: {e}"))
}

pub fn read_font_as_base64(fonts_dir: &Path, file_name: &str) -> Result<String, String> {
    validate_direct_font_filename(file_name)?;

    let ext = Path::new(file_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    if font_format_from_ext(ext).is_none() {
        return Err(format!("Unsupported font file: {file_name}"));
    }

    let target = fonts_dir.join(file_name);
    if !target.is_file() {
        return Err(format!("Font file not found: {file_name}"));
    }

    if let (Ok(canon_dir), Ok(canon_target)) =
        (fs::canonicalize(fonts_dir), fs::canonicalize(&target))
        && canon_target.parent() != Some(canon_dir.as_path())
    {
        return Err(format!("Font path escapes fonts directory: {file_name}"));
    }

    let bytes =
        fs::read(&target).map_err(|e| format!("Failed to read font {file_name}: {e}"))?;
    Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
}

pub fn font_family_supports_persian(fonts_dir: &Path, family: &str) -> bool {
    let trimmed = family.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("Vazirmatn") {
        return true;
    }

    let fonts = list_fonts_in_dir(fonts_dir);
    let matches: Vec<&FontInfo> = fonts
        .iter()
        .filter(|f| f.family.eq_ignore_ascii_case(trimmed))
        .collect();

    if matches.is_empty() {
        // Unknown system fonts are assumed capable unless explicitly inspected in fonts_dir.
        return true;
    }

    matches.iter().any(|f| f.supports_persian_arabic)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn make_temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!(
            "tinysub_fonts_test_{label}_{}_{}",
            std::process::id(),
            nanos
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    /// Build a minimal valid SFNT TrueType font binary with `name`, `OS/2`, and `cmap` (format 4 or 12).
    fn build_synthetic_sfnt(
        family: &str,
        weight: u16,
        ranges: &[(u32, u32)],
        use_format12: bool,
    ) -> Vec<u8> {
        let mut name_utf16 = Vec::with_capacity(family.len() * 2);
        for unit in family.encode_utf16() {
            name_utf16.extend_from_slice(&unit.to_be_bytes());
        }
        // `name` table: 1 record (NameID 1, Platform 3, Encoding 1, Lang 0x0409)
        let mut name_table = Vec::new();
        name_table.extend_from_slice(&0u16.to_be_bytes()); // format
        name_table.extend_from_slice(&1u16.to_be_bytes()); // count
        name_table.extend_from_slice(&18u16.to_be_bytes()); // stringOffset = 6 + 12
        name_table.extend_from_slice(&3u16.to_be_bytes()); // platformID = 3
        name_table.extend_from_slice(&1u16.to_be_bytes()); // encodingID = 1
        name_table.extend_from_slice(&0x0409u16.to_be_bytes()); // languageID
        name_table.extend_from_slice(&1u16.to_be_bytes()); // nameID = 1
        name_table.extend_from_slice(&(name_utf16.len() as u16).to_be_bytes());
        name_table.extend_from_slice(&0u16.to_be_bytes()); // offset
        name_table.extend_from_slice(&name_utf16);

        // `OS/2` table (at least 6 bytes for usWeightClass at offset 4)
        let mut os2_table = vec![0u8; 8];
        os2_table[4..6].copy_from_slice(&weight.to_be_bytes());

        // `cmap` table
        let mut subtable = Vec::new();
        if use_format12 {
            subtable.extend_from_slice(&12u16.to_be_bytes()); // format 12
            subtable.extend_from_slice(&0u16.to_be_bytes()); // reserved
            let len = 16 + ranges.len() * 12;
            subtable.extend_from_slice(&(len as u32).to_be_bytes());
            subtable.extend_from_slice(&0u32.to_be_bytes()); // language
            subtable.extend_from_slice(&(ranges.len() as u32).to_be_bytes());
            for (idx, &(start, end)) in ranges.iter().enumerate() {
                subtable.extend_from_slice(&start.to_be_bytes());
                subtable.extend_from_slice(&end.to_be_bytes());
                subtable.extend_from_slice(&((idx as u32) + 1).to_be_bytes());
            }
        } else {
            let seg_count = ranges.len() + 1; // + sentinel
            let seg_count_x2 = (seg_count * 2) as u16;
            let len = 16 + seg_count * 8;
            subtable.extend_from_slice(&4u16.to_be_bytes()); // format 4
            subtable.extend_from_slice(&(len as u16).to_be_bytes());
            subtable.extend_from_slice(&0u16.to_be_bytes()); // language
            subtable.extend_from_slice(&seg_count_x2.to_be_bytes());
            subtable.extend_from_slice(&0u16.to_be_bytes()); // searchRange
            subtable.extend_from_slice(&0u16.to_be_bytes()); // entrySelector
            subtable.extend_from_slice(&0u16.to_be_bytes()); // rangeShift
            // endCode
            for &(_, end) in ranges {
                subtable.extend_from_slice(&(end as u16).to_be_bytes());
            }
            subtable.extend_from_slice(&0xFFFFu16.to_be_bytes());
            subtable.extend_from_slice(&0u16.to_be_bytes()); // reservedPad
            // startCode
            for &(start, _) in ranges {
                subtable.extend_from_slice(&(start as u16).to_be_bytes());
            }
            subtable.extend_from_slice(&0xFFFFu16.to_be_bytes());
            // idDelta: map start -> glyph >= 1
            for &(start, _) in ranges {
                let delta = (1i32 - start as i32) as i16;
                subtable.extend_from_slice(&delta.to_be_bytes());
            }
            subtable.extend_from_slice(&1i16.to_be_bytes());
            // idRangeOffset (all 0)
            for _ in 0..seg_count {
                subtable.extend_from_slice(&0u16.to_be_bytes());
            }
        }

        let mut cmap_table = Vec::new();
        cmap_table.extend_from_slice(&0u16.to_be_bytes()); // version
        cmap_table.extend_from_slice(&1u16.to_be_bytes()); // numTables
        cmap_table.extend_from_slice(&3u16.to_be_bytes()); // platformID = 3
        cmap_table.extend_from_slice(&(if use_format12 { 10u16 } else { 1u16 }).to_be_bytes());
        cmap_table.extend_from_slice(&12u32.to_be_bytes()); // subtable offset = 4 + 8
        cmap_table.extend_from_slice(&subtable);

        let tables: [([u8; 4], Vec<u8>); 3] = [
            (*b"OS/2", os2_table),
            (*b"cmap", cmap_table),
            (*b"name", name_table),
        ];

        let header_size = 12 + tables.len() * 16;
        let mut out = Vec::new();
        out.extend_from_slice(&0x0001_0000u32.to_be_bytes()); // sfntVersion
        out.extend_from_slice(&(tables.len() as u16).to_be_bytes());
        out.extend_from_slice(&0u16.to_be_bytes());
        out.extend_from_slice(&0u16.to_be_bytes());
        out.extend_from_slice(&0u16.to_be_bytes());

        let mut next_offset = header_size;
        for (tag, data) in &tables {
            out.extend_from_slice(tag);
            out.extend_from_slice(&0u32.to_be_bytes()); // checksum
            out.extend_from_slice(&(next_offset as u32).to_be_bytes());
            out.extend_from_slice(&(data.len() as u32).to_be_bytes());
            next_offset += data.len();
        }
        for (_, data) in &tables {
            out.extend_from_slice(data);
        }
        out
    }

    #[test]
    fn parses_real_bundled_vazirmatn_sfnt() {
        let manifest_asset = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("assets")
            .join("fonts")
            .join("Vazirmatn-Regular.ttf");
        let font_path = if manifest_asset.is_file() {
            manifest_asset
        } else if let Some(dir) = std::env::var_os("TINYSUB_TEST_ASSETS_FONTS_DIR") {
            PathBuf::from(dir).join("Vazirmatn-Regular.ttf")
        } else {
            manifest_asset
        };
        assert!(
            font_path.is_file(),
            "Expected bundled font at {}",
            font_path.display()
        );

        let info = build_font_info(&font_path).expect("parse Vazirmatn-Regular.ttf");
        assert_eq!(info.family, "Vazirmatn");
        assert_eq!(info.format, "truetype");
        assert_eq!(info.weight, 400);
        assert!(info.bundled);
        assert!(info.supports_persian_arabic);
    }

    #[test]
    fn synthetic_sfnt_persian_coverage_and_malformed_safety() {
        // Latin-only font (format 4) -> supports_persian_arabic == false
        let latin_only = build_synthetic_sfnt("Latin Test", 600, &[(0x0041, 0x005A)], false);
        let parsed_latin = parse_sfnt_metadata(&latin_only);
        assert_eq!(parsed_latin.family.as_deref(), Some("Latin Test"));
        assert_eq!(parsed_latin.weight, Some(600));
        assert!(!parsed_latin.supports_persian_arabic);

        // Persian-capable font (format 12) -> supports_persian_arabic == true
        let persian_f12 = build_synthetic_sfnt("Persian F12", 700, &[(0x0600, 0x06FF)], true);
        let parsed_persian = parse_sfnt_metadata(&persian_f12);
        assert_eq!(parsed_persian.family.as_deref(), Some("Persian F12"));
        assert_eq!(parsed_persian.weight, Some(700));
        assert!(parsed_persian.supports_persian_arabic);

        // Truncated/corrupt bytes must never panic
        for len in 0..latin_only.len().min(64) {
            let _ = parse_sfnt_metadata(&latin_only[..len]);
        }
        let _ = parse_sfnt_metadata(b"not a valid font at all");
    }

    #[test]
    fn import_list_read_delete_and_persian_lookup() {
        let base = make_temp_dir("ops");
        let fonts_dir = base.join("fonts");
        let src_dir = base.join("src");
        fs::create_dir_all(&fonts_dir).unwrap();
        fs::create_dir_all(&src_dir).unwrap();

        // Seed bundled Vazirmatn
        let manifest_asset = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("assets")
            .join("fonts")
            .join("Vazirmatn-Regular.ttf");
        let bundled_src = if manifest_asset.is_file() {
            manifest_asset
        } else if let Some(dir) = std::env::var_os("TINYSUB_TEST_ASSETS_FONTS_DIR") {
            PathBuf::from(dir).join("Vazirmatn-Regular.ttf")
        } else {
            manifest_asset
        };
        fs::copy(&bundled_src, fonts_dir.join("Vazirmatn-Regular.ttf")).unwrap();

        // Create custom TTF (Latin-only), OTF (Persian-capable), and WOFF2
        let latin_ttf = src_dir.join("MyCustom-Bold.ttf");
        fs::write(
            &latin_ttf,
            build_synthetic_sfnt("My Custom", 700, &[(0x0041, 0x007A)], false),
        )
        .unwrap();

        let persian_otf = src_dir.join("Lalezar-Regular.otf");
        fs::write(
            &persian_otf,
            build_synthetic_sfnt("Lalezar", 400, &[(0x0600, 0x06FF)], false),
        )
        .unwrap();

        let woff2 = src_dir.join("Inter_SemiBold.woff2");
        fs::write(&woff2, b"wOF2dummybytes").unwrap();

        let imported_ttf = import_font_file(&fonts_dir, &latin_ttf).expect("import ttf");
        assert_eq!(imported_ttf.family, "My Custom");
        assert_eq!(imported_ttf.format, "truetype");
        assert_eq!(imported_ttf.weight, 700);
        assert!(!imported_ttf.bundled);
        assert!(!imported_ttf.supports_persian_arabic);

        let imported_otf = import_font_file(&fonts_dir, &persian_otf).expect("import otf");
        assert_eq!(imported_otf.family, "Lalezar");
        assert_eq!(imported_otf.format, "opentype");
        assert!(imported_otf.supports_persian_arabic);

        let imported_woff2 = import_font_file(&fonts_dir, &woff2).expect("import woff2");
        assert_eq!(imported_woff2.family, "Inter");
        assert_eq!(imported_woff2.format, "woff2");
        assert_eq!(imported_woff2.weight, 600);
        assert!(!imported_woff2.supports_persian_arabic);

        // Reject bad extension and path traversal
        let bad_ext = src_dir.join("bad.txt");
        fs::write(&bad_ext, b"hello").unwrap();
        assert!(import_font_file(&fonts_dir, &bad_ext).is_err());
        assert!(import_font_file(&fonts_dir, Path::new("../outside.ttf")).is_err());

        // Listing returns bundled + custom fonts
        let list = list_fonts_in_dir(&fonts_dir);
        assert_eq!(list.len(), 4);
        assert!(list[0].bundled);
        assert_eq!(list[0].file_name, "Vazirmatn-Regular.ttf");

        // Base64 read & traversal check
        let b64 = read_font_as_base64(&fonts_dir, "Inter_SemiBold.woff2").expect("read base64");
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(b64)
            .unwrap();
        assert_eq!(decoded, b"wOF2dummybytes");
        assert!(read_font_as_base64(&fonts_dir, "../bad.ttf").is_err());
        assert!(read_font_as_base64(&fonts_dir, "sub/font.ttf").is_err());

        // Persian support lookup
        assert!(font_family_supports_persian(&fonts_dir, "Vazirmatn"));
        assert!(font_family_supports_persian(&fonts_dir, "vazirmatn"));
        assert!(font_family_supports_persian(&fonts_dir, "Lalezar"));
        assert!(!font_family_supports_persian(&fonts_dir, "My Custom"));
        assert!(!font_family_supports_persian(&fonts_dir, "Inter"));
        assert!(font_family_supports_persian(&fonts_dir, "Arial")); // unknown system font

        // Block bundled Vazirmatn deletion, allow user font deletion
        assert!(delete_font_file(&fonts_dir, "Vazirmatn-Regular.ttf").is_err());
        assert!(delete_font_file(&fonts_dir, "../MyCustom-Bold.ttf").is_err());
        assert!(delete_font_file(&fonts_dir, "MyCustom-Bold.ttf").is_ok());
        assert!(!fonts_dir.join("MyCustom-Bold.ttf").exists());

        let _ = fs::remove_dir_all(&base);
    }
}
