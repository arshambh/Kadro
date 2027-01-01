use crate::models::{ProgressEvent, SegmentConfig, TranscribeResult, WordTiming};
use crate::subtitle::segment_words;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Reads raw little-endian f32 mono 16 kHz PCM samples from a file created by FFmpeg.
fn read_pcm_f32le(path: &Path) -> Result<Vec<f32>, String> {
    let mut file = File::open(path).map_err(|e| format!("Failed to open PCM audio: {e}"))?;
    let meta = file.metadata().map_err(|e| format!("Failed to stat PCM audio: {e}"))?;
    let byte_len = meta.len() as usize;
    let mut buf = vec![0u8; byte_len];
    file.read_exact(&mut buf)
        .map_err(|e| format!("Failed to read PCM audio: {e}"))?;

    let mut samples = Vec::with_capacity(byte_len / 4);
    for chunk in buf.as_chunks::<4>().0 {
        samples.push(f32::from_le_bytes(*chunk));
    }
    Ok(samples)
}

pub struct TranscribeParams<'a> {
    pub pcm_path: &'a Path,
    pub models_dir: &'a Path,
    pub pack_local_name: &'a str,
    pub requested_lang: &'a str,
    pub beam: usize,
    pub threads: usize,
    pub segment_config: &'a SegmentConfig,
    pub context_phrases: &'a [String],
    pub context_score: Option<f32>,
}

fn prepare_context_phrases(phrases: &[String]) -> Vec<&str> {
    phrases
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect()
}

/// Runs local offline transcription with `tinyasr` (second-pass full-context `beam=4` decoding).
pub fn transcribe_pcm_file<F>(
    params: &TranscribeParams<'_>,
    cancel_flag: &Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<TranscribeResult, String>
where
    F: FnMut(ProgressEvent),
{
    let TranscribeParams {
        pcm_path,
        models_dir,
        pack_local_name,
        requested_lang,
        beam,
        threads,
        segment_config,
        context_phrases,
        context_score,
    } = *params;
    if cancel_flag.load(Ordering::Relaxed) {
        return Err("Cancelled".to_string());
    }

    let asr_path = models_dir.join(pack_local_name);
    let vad_path = models_dir.join("silero_vad.onnx");
    let lid_path = models_dir.join("tinylid.bin");
    let para_path = models_dir.join("tinypar.tpar");

    if !asr_path.is_file() {
        return Err(format!(
            "Model pack '{}' is not installed. Download it from Model Manager first.",
            pack_local_name
        ));
    }
    if !vad_path.is_file() {
        return Err(
            "Silero VAD (silero_vad.onnx) is not installed. Download it from Model Manager first."
                .to_string(),
        );
    }

    on_progress(ProgressEvent::simple(
        "transcribe",
        5.0,
        "Loading speech model...",
        Some(pack_local_name.to_string()),
    ));

    let pcm = read_pcm_f32le(pcm_path)?;
    if pcm.is_empty() {
        return Err("Extracted audio is empty".to_string());
    }
    let duration_ms = ((pcm.len() as f64 / tinyasr::SAMPLE_RATE as f64) * 1000.0).round() as u64;

    if cancel_flag.load(Ordering::Relaxed) {
        return Err("Cancelled".to_string());
    }

    let mut models = tinyasr::Models::load_file(&asr_path, &vad_path)
        .map_err(|e| format!("Failed to load tinyasr model: {e}"))?;

    let effective_threads = if threads == 0 {
        std::thread::available_parallelism()
            .map(|n| n.get().clamp(1, 8))
            .unwrap_or(2)
    } else {
        threads.clamp(1, 16)
    };
    models.set_threads(effective_threads);

    if para_path.is_file() {
        let _ = models.set_para_file(Some(&para_path));
    }

    let model_langs: Vec<String> = models.langs().into_iter().map(|s| s.to_string()).collect();
    if model_langs.is_empty() {
        return Err("Loaded tinyasr model contains no languages".to_string());
    }

    // Choose target language (explicit or auto-detected via tinylid).
    let (chosen_lang, confidence) = if requested_lang.eq_ignore_ascii_case("auto") {
        if model_langs.len() == 1 {
            (model_langs[0].clone(), Some(1.0))
        } else if lid_path.is_file() {
            on_progress(ProgressEvent::simple(
                "transcribe",
                10.0,
                "Detecting spoken language (tinylid)...",
                None,
            ));
            let mut lid = tinyasr::lid::Model::from_file(&lid_path)
                .map_err(|e| format!("Failed to load tinylid: {e}"))?;
            if let Ok(vad_bytes) = std::fs::read(&vad_path) {
                let _ = lid.set_vad(&vad_bytes);
            }
            let candidates: Vec<&str> = model_langs.iter().map(|s| s.as_str()).collect();
            match lid.detect(&pcm, &candidates) {
                Some((lang, p)) => (lang, Some(p)),
                None => (model_langs[0].clone(), None),
            }
        } else {
            (model_langs[0].clone(), None)
        }
    } else {
        (requested_lang.to_string(), None)
    };

    on_progress(ProgressEvent::simple(
        "transcribe",
        15.0,
        format!("Transcribing ({chosen_lang}, beam={beam})..."),
        confidence.map(|c| format!("confidence {:.0}%", c * 100.0)),
    ));

    let mut tx = tinyasr::Transcription::new(&models, &chosen_lang, beam.max(1))
        .map_err(|e| format!("Failed to initialize transcription for '{chosen_lang}': {e}"))?;

    let phrase_refs = prepare_context_phrases(context_phrases);
    if !phrase_refs.is_empty() {
        tx.set_context_phrases(
            &phrase_refs,
            context_score.unwrap_or(tinyasr::DEFAULT_CONTEXT_SCORE),
        );
    }

    // Feed audio in 10-second chunks so progress remains responsive for long files.
    let feed_chunk_len = (tinyasr::SAMPLE_RATE as usize) * 10;
    let total_samples = pcm.len();
    let total_secs = (total_samples as f32 / tinyasr::SAMPLE_RATE as f32).max(0.1);
    let mut raw_words: Vec<WordTiming> = Vec::new();

    for chunk in pcm.chunks(feed_chunk_len) {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err("Cancelled".to_string());
        }
        tx.push(chunk);
        while let Some(words) = tx.next() {
            if cancel_flag.load(Ordering::Relaxed) {
                return Err("Cancelled".to_string());
            }
            append_words(&mut raw_words, words);
            let pos = tx.position();
            let pct = 15.0 + (pos / total_secs).clamp(0.0, 1.0) * 80.0;
            on_progress(ProgressEvent::simple(
                "transcribe",
                pct,
                format!("Transcribing ({chosen_lang})..."),
                Some(format!("{pos:.1}s / {total_secs:.1}s")),
            ));
        }
    }

    tx.finish();
    while let Some(words) = tx.next() {
        if cancel_flag.load(Ordering::Relaxed) {
            return Err("Cancelled".to_string());
        }
        append_words(&mut raw_words, words);
        let pos = tx.position();
        let pct = 15.0 + (pos / total_secs).clamp(0.0, 1.0) * 82.0;
        on_progress(ProgressEvent::simple(
            "transcribe",
            pct,
            format!("Finalizing transcription ({chosen_lang})..."),
            Some(format!("{pos:.1}s / {total_secs:.1}s")),
        ));
    }

    let cues = segment_words(&raw_words, segment_config, &chosen_lang);

    on_progress(ProgressEvent::simple(
        "transcribe",
        100.0,
        format!("Transcription complete: {} cues", cues.len()),
        Some(chosen_lang.clone()),
    ));

    Ok(TranscribeResult {
        detected_language: chosen_lang,
        language_confidence: confidence,
        cues,
        raw_words,
        duration_ms,
    })
}

fn append_words(out: &mut Vec<WordTiming>, words: Vec<tinyasr::Word>) {
    for w in words {
        let start_ms = (w.start.max(0.0) * 1000.0).round() as u64;
        let end_ms = (w.end.max(w.start.max(0.0)) * 1000.0).round() as u64;
        out.push(WordTiming {
            text: w.text,
            start_ms,
            end_ms,
            join: w.join,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prepare_context_phrases_trims_and_filters_empty() {
        let raw = vec![
            "  TinySub  ".to_string(),
            "".to_string(),
            "   \t\n ".to_string(),
            "آنتی\u{200c}گراویتی".to_string(),
        ];
        let prepared = prepare_context_phrases(&raw);
        assert_eq!(prepared, vec!["TinySub", "آنتی\u{200c}گراویتی"]);
    }
}
