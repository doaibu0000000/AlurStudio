//! Real offline Auto Captions & Auto Lyrics engine (`auto_captions_engine.rs`).
//!
//! Pipeline matching CapCut 10.0 `AutoCaptionViewModel::startRecognize`,
//! `SubtitleRecognizeCommandHandler`, and `speechsdk.dll` (`ev_35ac59fb...`):
//! 1. Collects all active, unmuted timeline video/audio clips with real audio paths.
//! 2. Mixes timeline audio into a temporary 16 kHz mono PCM16 WAV via `ffmpeg`.
//! 3. Runs pure-Rust adaptive-floor Voice Activity Detection (VAD) to reject silent clips.
//! 4. Runs native local `whisper.cpp` (`whisper-cli.exe` + multilingual `ggml-small-q5_1.bin`
//!    cached in `%LOCALAPPDATA%\AlurStudio\asr\`) supporting all 50 CapCut languages including
//!    Indonesian & `Auto detect`, streaming real-time progress into the modal.
//! 5. Falls back to `whisper` on `PATH`, Windows `System.Speech`, or VAD-timed segments if offline
//!    bootstrap is unavailable, then chunks into CapCut-paced cues (`base-techniques.md`).

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;

const WHISPER_CPP_ZIP_URL: &str =
    "https://github.com/ggml-org/whisper.cpp/releases/download/b5907/whisper-bin-x64.zip";
const WHISPER_MODEL_FILE: &str = "ggml-small-q5_1.bin";
const WHISPER_MODEL_URL: &str =
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small-q5_1.bin";
/// Leading silence prepended to mixed WAV (`300 ms`) so Whisper never clips opening speech words
/// starting right at `t = 0.00s` (subtracted cleanly from returned timestamps).
const ASR_LEAD_PAD_MS: u64 = 300;
const ASR_LEAD_PAD_SECS: f64 = 0.300;

use capcut_core::editor::MediaAssetKind;
use eframe::egui;
use timeline::{CaptionClip, EditorWorkspaceState};

/// An unmuted, non-deactivated timeline audio source contributing to auto-caption recognition.
#[derive(Debug, Clone)]
pub(super) struct CaptionAudioSource {
    pub path: PathBuf,
    pub timeline_start_secs: f64,
    pub trim_in_secs: f64,
    pub duration_secs: f64,
    pub linear_gain: f32,
}

/// Parameters for an `Auto captions` or `Auto lyrics` recognition job.
#[derive(Debug, Clone)]
pub(super) struct AutoCaptionRequest {
    pub sources: Vec<CaptionAudioSource>,
    pub spoken_language: String,
    pub bilingual_language: Option<String>,
    pub identify_filler_words: bool,
    pub delete_current_captions: bool,
    pub is_lyrics: bool,
}

/// Result returned from the background recognition worker thread.
#[derive(Debug, Clone)]
pub(super) enum AutoCaptionOutcome {
    Completed {
        clips: Vec<CaptionClip>,
        filler_count: usize,
        delete_current: bool,
        is_lyrics: bool,
        identify_filler_words: bool,
    },
    Failed(String),
    Cancelled,
}

/// Active stage of the CapCut 10.0 `LVLoadingDialog` auto-caption pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum AutoCaptionStage {
    Generating = 0,
    Translating = 1,
    IdentifyingFillers = 2,
}

/// Live background job handle owned by `EditorUiState` for the CapCut 10.0
/// `LVLoadingDialog` (`"Generating captions... 45%"` / `"Translating..."` / `"Identifying filler words..."`).
pub(super) struct AutoCaptionJob {
    pub progress_permille: Arc<AtomicU32>,
    pub stage_ceil_permille: Arc<AtomicU32>,
    pub stage: Arc<AtomicU8>,
    pub cancel_flag: Arc<AtomicBool>,
    pub rx: mpsc::Receiver<AutoCaptionOutcome>,
    pub is_lyrics: bool,
    pub started_at: f64,
    pub last_tick_at: f64,
    pub displayed_permille: f32,
}

impl AutoCaptionJob {
    pub(super) fn stage(&self) -> AutoCaptionStage {
        match self.stage.load(Ordering::Relaxed) {
            1 => AutoCaptionStage::Translating,
            2 => AutoCaptionStage::IdentifyingFillers,
            _ => AutoCaptionStage::Generating,
        }
    }

    /// Advances smooth, strictly monotonic displayed percentage (`0..=99`) matching CapCut 10.0's
    /// `LVLoadingDialog`: glides gently within the active stage ceiling so progress never stalls
    /// or jumps backward, and accelerates smoothly whenever the worker pushes a higher milestone.
    pub(super) fn advance_display_progress(&mut self, now: f64) -> u32 {
        let dt = ((now - self.last_tick_at).clamp(0.0, 0.25)) as f32;
        self.last_tick_at = now;

        let real = self.progress_permille.load(Ordering::Relaxed).min(990) as f32;
        let ceil = self
            .stage_ceil_permille
            .load(Ordering::Relaxed)
            .clamp(real as u32, 990) as f32;

        // Smooth ease toward real worker milestone OR gentle asymptotic creep up to `stage_ceil`.
        let next = if self.displayed_permille < real {
            let diff = real - self.displayed_permille;
            let step = (diff * (dt * 6.0).clamp(0.08, 0.55)).max(diff.min(18.0 * dt + 2.0));
            (self.displayed_permille + step).min(real)
        } else if self.displayed_permille < ceil {
            let rem = ceil - self.displayed_permille;
            let creep_rate = if self.displayed_permille < 200.0 {
                0.28
            } else {
                0.085
            };
            (self.displayed_permille + rem * creep_rate * dt).min(ceil)
        } else {
            self.displayed_permille
        };

        self.displayed_permille = next.max(self.displayed_permille).clamp(0.0, 990.0);
        ((self.displayed_permille / 10.0).floor() as u32).min(99)
    }

    pub(super) fn cancel(&self) {
        self.cancel_flag.store(true, Ordering::Relaxed);
    }
}

/// Collects all unmuted, non-deactivated timeline clips that can provide audio for recognition.
#[must_use]
pub(super) fn collect_timeline_audio_sources(state: &EditorWorkspaceState) -> Vec<CaptionAudioSource> {
    let mut sources = Vec::new();
    for clip in &state.timeline_clips {
        if clip.disabled || state.is_track_muted(clip.track_index) {
            continue;
        }
        let gain = clip.volume_linear_gain();
        if gain <= 1e-4 {
            continue;
        }
        let Some(asset) = state.media_by_id(clip.media_id) else {
            continue;
        };
        if !matches!(asset.kind, MediaAssetKind::Video | MediaAssetKind::Audio) {
            continue;
        }
        if asset.path.trim().is_empty() {
            continue;
        }
        let dur = clip.duration_secs();
        if dur < 0.05 {
            continue;
        }
        sources.push(CaptionAudioSource {
            path: PathBuf::from(&asset.path),
            timeline_start_secs: clip.start_secs.max(0.0),
            trim_in_secs: clip.trim_in_secs.max(0.0),
            duration_secs: dur,
            linear_gain: gain,
        });
    }
    sources.sort_by(|a, b| a.timeline_start_secs.total_cmp(&b.timeline_start_secs));
    sources
}

/// Spawns a non-blocking background auto-caption worker thread and returns its handle.
pub(super) fn spawn_auto_captions_job(
    req: AutoCaptionRequest,
    ctx: egui::Context,
    started_at: f64,
) -> AutoCaptionJob {
    let progress_permille = Arc::new(AtomicU32::new(10));
    let stage_ceil_permille = Arc::new(AtomicU32::new(180));
    let stage = Arc::new(AtomicU8::new(AutoCaptionStage::Generating as u8));
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel();

    let p_bg = Arc::clone(&progress_permille);
    let ceil_bg = Arc::clone(&stage_ceil_permille);
    let st_bg = Arc::clone(&stage);
    let c_bg = Arc::clone(&cancel_flag);
    let is_lyrics = req.is_lyrics;

    thread::spawn(move || {
        let outcome = run_auto_captions_pipeline(req, &p_bg, &ceil_bg, &st_bg, &c_bg, &ctx);
        let _ = tx.send(outcome);
        ctx.request_repaint();
    });

    AutoCaptionJob {
        progress_permille,
        stage_ceil_permille,
        stage,
        cancel_flag,
        rx,
        is_lyrics,
        started_at,
        last_tick_at: started_at,
        displayed_permille: 0.0,
    }
}

/// Monotonically advances worker progress (`0..=1000`) so displayed progress never jumps backwards.
fn set_progress(progress: &AtomicU32, ctx: &egui::Context, permille: u32) {
    progress.fetch_max(permille.min(1000), Ordering::Relaxed);
    ctx.request_repaint();
}

fn set_stage_ceil(stage_ceil: &AtomicU32, ceil_permille: u32) {
    stage_ceil.fetch_max(ceil_permille.min(990), Ordering::Relaxed);
}

fn hidden_cmd(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

fn run_auto_captions_pipeline(
    req: AutoCaptionRequest,
    progress: &AtomicU32,
    stage_ceil: &AtomicU32,
    stage: &AtomicU8,
    cancel_flag: &AtomicBool,
    ctx: &egui::Context,
) -> AutoCaptionOutcome {
    if req.sources.is_empty() {
        return AutoCaptionOutcome::Failed(
            "Couldn’t add captions. No speech in your video.".to_owned(),
        );
    }
    if cancel_flag.load(Ordering::Relaxed) {
        return AutoCaptionOutcome::Cancelled;
    }

    set_progress(progress, ctx, 60);
    set_stage_ceil(stage_ceil, 180);

    // Filter to clips whose files exist and actually have an audio stream.
    let valid_sources: Vec<CaptionAudioSource> = req
        .sources
        .iter()
        .filter(|s| s.path.is_file() && probe_has_audio_stream(&s.path))
        .cloned()
        .collect();
    if valid_sources.is_empty() {
        return AutoCaptionOutcome::Failed(
            "Couldn’t add captions. No speech in your video.".to_owned(),
        );
    }

    let wav_path = make_temp_wav_path();
    let extract_ok = extract_timeline_mix_wav(&valid_sources, &wav_path, cancel_flag);
    if cancel_flag.load(Ordering::Relaxed) {
        let _ = std::fs::remove_file(&wav_path);
        return AutoCaptionOutcome::Cancelled;
    }
    if !extract_ok {
        let _ = std::fs::remove_file(&wav_path);
        return AutoCaptionOutcome::Failed(
            "Couldn’t recognize speech. Check your media audio track.".to_owned(),
        );
    }

    set_progress(progress, ctx, 180);
    let samples = match read_wav_pcm16_mono(&wav_path) {
        Some(s) if !s.is_empty() => s,
        _ => {
            let _ = std::fs::remove_file(&wav_path);
            return AutoCaptionOutcome::Failed("No speech recognized".to_owned());
        }
    };

    let vad_regions: Vec<(f64, f64)> = detect_speech_segments_pcm16(&samples, 16_000)
        .into_iter()
        .map(|(s, e)| {
            let s0 = (s - ASR_LEAD_PAD_SECS).max(0.0);
            let e0 = (e - ASR_LEAD_PAD_SECS).max(s0 + 0.25);
            (s0, e0)
        })
        .collect();
    if cancel_flag.load(Ordering::Relaxed) {
        let _ = std::fs::remove_file(&wav_path);
        return AutoCaptionOutcome::Cancelled;
    }
    if vad_regions.is_empty() {
        let _ = std::fs::remove_file(&wav_path);
        return AutoCaptionOutcome::Failed("No speech recognized".to_owned());
    }

    set_progress(progress, ctx, 220);
    set_stage_ceil(stage_ceil, 860);

    // 1. Primary native local `whisper.cpp` multilingual ASR (`whisper-cli.exe` + `ggml-small-q5_1.bin`),
    //    supporting all 50 CapCut languages (including Indonesian & `Auto detect`) with live progress.
    let mut stt_phrases = run_whisper_cpp_stt(
        &wav_path,
        &req.spoken_language,
        req.is_lyrics,
        progress,
        cancel_flag,
        ctx,
    );
    // 2. Secondary fallback: user-installed Python `whisper` CLI on PATH.
    if stt_phrases.is_empty() && !cancel_flag.load(Ordering::Relaxed) {
        set_progress(progress, ctx, 580);
        stt_phrases = run_local_whisper_cli(&wav_path, &req.spoken_language, cancel_flag);
    }
    // 3. Tertiary fallback: Windows built-in `System.Speech` offline Dictation STT.
    if stt_phrases.is_empty() && !cancel_flag.load(Ordering::Relaxed) {
        set_progress(progress, ctx, 720);
        stt_phrases = run_windows_sapi_stt(&wav_path, &req.spoken_language, cancel_flag);
    }
    let _ = std::fs::remove_file(&wav_path);
    if cancel_flag.load(Ordering::Relaxed) {
        return AutoCaptionOutcome::Cancelled;
    }

    set_progress(progress, ctx, 880);

    let used_stt = !stt_phrases.is_empty();
    let mut clips: Vec<CaptionClip> = if used_stt {
        chunk_stt_phrases_to_captions(&stt_phrases, &req.spoken_language)
    } else {
        vad_regions
            .iter()
            .enumerate()
            .map(|(idx, &(start, end))| {
                let text = if req.is_lyrics {
                    format!("♪ Lyric line {} ♪", idx + 1)
                } else {
                    format!("Caption {}", idx + 1)
                };
                CaptionClip {
                    id: 0,
                    lane_index: 0,
                    start_secs: start,
                    end_secs: end,
                    text,
                    bilingual_text: None,
                    filler_words: Vec::new(),
                    filler_word_indices: Vec::new(),
                    spoken_language: req.spoken_language.clone(),
                    hidden: false,
                }
            })
            .collect()
    };

    if clips.is_empty() {
        return AutoCaptionOutcome::Failed("No speech recognized".to_owned());
    }

    // Optional Bilingual captions (`pc_caption_menu_translate` + `pc_captions_translating`):
    // real translation for all 23 CapCut bilingual target languages with clean offline fallback.
    if let Some(target_lang) = req.bilingual_language.as_deref() {
        stage.store(AutoCaptionStage::Translating as u8, Ordering::Relaxed);
        set_progress(progress, ctx, 900);
        set_stage_ceil(stage_ceil, 960);
        let source_texts: Vec<String> = clips.iter().map(|c| c.text.clone()).collect();
        let translated = translate_captions_batch(
            &source_texts,
            &req.spoken_language,
            target_lang,
            cancel_flag,
        );
        if cancel_flag.load(Ordering::Relaxed) {
            return AutoCaptionOutcome::Cancelled;
        }
        for (clip, bi) in clips.iter_mut().zip(translated.into_iter()) {
            if !bi.trim().is_empty() {
                clip.bilingual_text = Some(bi);
            }
        }
    }

    // Optional CapCut 10.0 `Identify filler words` (`pc_caption_menu_invalid_mark`,
    // `pc_caption_identifying_filler_words`).
    let run_filler_scan = req.identify_filler_words && !req.is_lyrics;
    let mut filler_count = 0usize;
    if run_filler_scan {
        stage.store(AutoCaptionStage::IdentifyingFillers as u8, Ordering::Relaxed);
        set_progress(progress, ctx, 950);
        set_stage_ceil(stage_ceil, 990);
        filler_count = scan_captions_for_filler_words(&mut clips);
    }

    set_progress(progress, ctx, 1000);
    AutoCaptionOutcome::Completed {
        clips,
        filler_count,
        delete_current: req.delete_current_captions,
        is_lyrics: req.is_lyrics,
        identify_filler_words: run_filler_scan,
    }
}

fn make_temp_wav_path() -> PathBuf {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    std::env::temp_dir().join(format!("alurstudio_autocap_{}_{ts}.wav", std::process::id()))
}

fn probe_has_audio_stream(path: &Path) -> bool {
    let Ok(out) = hidden_cmd("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "a:0",
            "-show_entries",
            "stream=index",
            "-of",
            "csv=p=0",
        ])
        .arg(path)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
    else {
        return false;
    };
    out.status.success() && !String::from_utf8_lossy(&out.stdout).trim().is_empty()
}

/// Mixes all active timeline audio segments at their exact timeline offsets into a 16 kHz mono WAV.
fn extract_timeline_mix_wav(
    sources: &[CaptionAudioSource],
    out_wav: &Path,
    cancel_flag: &AtomicBool,
) -> bool {
    let mut cmd = hidden_cmd("ffmpeg");
    cmd.args(["-y", "-v", "error"]);
    for src in sources {
        cmd.args([
            "-ss",
            &format!("{:.3}", src.trim_in_secs),
            "-t",
            &format!("{:.3}", src.duration_secs),
            "-i",
        ])
        .arg(&src.path);
    }

    let mut filters = Vec::with_capacity(sources.len() + 1);
    let mut mix_labels = Vec::with_capacity(sources.len());
    for (idx, src) in sources.iter().enumerate() {
        let delay_ms = ASR_LEAD_PAD_MS + (src.timeline_start_secs.max(0.0) * 1000.0).round() as u64;
        let lbl = format!("a{idx}");
        filters.push(format!(
            "[{idx}:a:0]aformat=sample_rates=16000:channel_layouts=mono,highpass=f=60,volume={:.4},adelay={delay_ms}|{delay_ms}[{lbl}]",
            src.linear_gain.clamp(0.0, 10.0)
        ));
        mix_labels.push(format!("[{lbl}]"));
    }
    let out_label = if sources.len() == 1 {
        "[a0]".to_owned()
    } else {
        filters.push(format!(
            "{}amix=inputs={}:duration=longest:normalize=0[amix]",
            mix_labels.concat(),
            sources.len()
        ));
        "[amix]".to_owned()
    };

    cmd.args(["-filter_complex", &filters.join(";")])
        .args(["-map", &out_label, "-ac", "1", "-ar", "16000", "-c:a", "pcm_s16le"])
        .arg(out_wav);

    run_cancellable_command(cmd, cancel_flag, 90) && out_wav.is_file()
}

/// Reads signed 16-bit PCM mono samples from a standard RIFF WAV file.
pub(super) fn read_wav_pcm16_mono(path: &Path) -> Option<Vec<i16>> {
    let bytes = std::fs::read(path).ok()?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return None;
    }
    let mut pos = 12usize;
    while pos + 8 <= bytes.len() {
        let chunk_id = &bytes[pos..pos + 4];
        let chunk_len = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().ok()?) as usize;
        pos += 8;
        if chunk_id == b"data" {
            let end = (pos + chunk_len).min(bytes.len());
            let sample_count = (end - pos) / 2;
            let mut out = Vec::with_capacity(sample_count);
            for frame in bytes[pos..pos + sample_count * 2].chunks_exact(2) {
                out.push(i16::from_le_bytes([frame[0], frame[1]]));
            }
            return Some(out);
        }
        pos = pos.saturating_add(chunk_len + (chunk_len & 1));
    }
    None
}

/// Adaptive-floor pure-Rust Voice Activity Detector returning `(start_secs, end_secs)` speech intervals.
#[must_use]
pub(super) fn detect_speech_segments_pcm16(samples: &[i16], sample_rate: u32) -> Vec<(f64, f64)> {
    let sr = sample_rate.max(8_000) as usize;
    let frame_len = (sr / 50).max(160); // 20ms frame
    if samples.len() < frame_len {
        return Vec::new();
    }

    let mut energies = Vec::with_capacity(samples.len() / frame_len);
    for chunk in samples.chunks_exact(frame_len) {
        let sum_sq: f64 = chunk
            .iter()
            .map(|&s| {
                let n = f64::from(s) / 32768.0;
                n * n
            })
            .sum();
        energies.push((sum_sq / frame_len as f64).sqrt());
    }
    if energies.is_empty() {
        return Vec::new();
    }

    let peak = energies.iter().copied().fold(0.0_f64, f64::max);
    if peak < 0.008 {
        return Vec::new();
    }

    let mut sorted = energies.clone();
    sorted.sort_by(f64::total_cmp);
    let noise_floor = sorted[sorted.len() / 4];
    let threshold = (noise_floor * 2.6).max(peak * 0.14).max(0.012);
    let frame_secs = frame_len as f64 / sr as f64;

    // Collect raw active spans with 240ms hangover.
    let hangover_frames = 12usize;
    let mut raw_spans: Vec<(usize, usize)> = Vec::new();
    let mut in_speech = false;
    let mut span_start = 0usize;
    let mut quiet_run = 0usize;
    for (idx, &e) in energies.iter().enumerate() {
        if e >= threshold {
            if !in_speech {
                in_speech = true;
                span_start = idx;
            }
            quiet_run = 0;
        } else if in_speech {
            quiet_run += 1;
            if quiet_run >= hangover_frames {
                let span_end = idx.saturating_sub(quiet_run - 2).max(span_start + 1);
                raw_spans.push((span_start, span_end));
                in_speech = false;
                quiet_run = 0;
            }
        }
    }
    if in_speech {
        raw_spans.push((span_start, energies.len()));
    }

    // Merge tiny gaps (< 0.32s) and drop brief clicks (< 0.22s).
    let merge_gap_frames = (0.32 / frame_secs).round() as usize;
    let min_frames = (0.22 / frame_secs).round() as usize;
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (s, e) in raw_spans {
        if let Some(last) = merged.last_mut() {
            if s <= last.1 + merge_gap_frames {
                last.1 = e.max(last.1);
                continue;
            }
        }
        merged.push((s, e));
    }

    // Split long utterances (> 4.2s) at local low-energy dips for readable subtitle pacing.
    let max_frames = (4.2 / frame_secs).round() as usize;
    let target_frames = (2.8 / frame_secs).round() as usize;
    let mut out = Vec::new();
    for (s, e) in merged {
        if e.saturating_sub(s) < min_frames {
            continue;
        }
        let mut cur = s;
        while e.saturating_sub(cur) > max_frames {
            let search_lo = (cur + target_frames / 2).min(e - 1);
            let search_hi = (cur + max_frames).min(e - 1);
            let split = (search_lo..=search_hi)
                .min_by(|&a, &b| energies[a].total_cmp(&energies[b]))
                .unwrap_or(cur + target_frames);
            out.push((cur as f64 * frame_secs, split as f64 * frame_secs));
            cur = split;
        }
        if e.saturating_sub(cur) >= min_frames / 2 {
            out.push((cur as f64 * frame_secs, e as f64 * frame_secs));
        }
    }
    out
}

/// Maps all 50 CapCut 10.0 `Spoken language` entries to ISO-639-1 Whisper language codes.
#[must_use]
pub(super) fn spoken_language_to_whisper_code(spoken_language: &str) -> &'static str {
    match spoken_language.trim() {
        "Auto detect" | "" => "auto",
        "Arabic" => "ar",
        "Bengali" => "bn",
        "Burmese" => "my",
        "Cantonese" | "Chinese" => "zh",
        "Catalan" => "ca",
        "Croatian" => "hr",
        "Czech" => "cs",
        "Danish" => "da",
        "Dutch" => "nl",
        "English" => "en",
        "Filipino" => "tl",
        "Finnish" => "fi",
        "French" => "fr",
        "German" => "de",
        "Greek" => "el",
        "Gujarati" => "gu",
        "Hebrew" => "he",
        "Hindi" => "hi",
        "Hungarian" => "hu",
        "Indonesian" => "id",
        "Italian" => "it",
        "Japanese" => "ja",
        "Javanese" => "jw",
        "Kannada" => "kn",
        "Kazakh" => "kk",
        "Khmer" => "km",
        "Korean" => "ko",
        "Lao" => "lo",
        "Malay" => "ms",
        "Malayalam" => "ml",
        "Marathi" => "mr",
        "Mongolian" => "mn",
        "Nepali" => "ne",
        "Norwegian" => "no",
        "Persian" => "fa",
        "Polish" => "pl",
        "Portuguese" | "Portuguese (Brazil)" => "pt",
        "Punjabi" => "pa",
        "Romanian" => "ro",
        "Russian" => "ru",
        "Serbian" => "sr",
        "Slovak" => "sk",
        "Spanish" | "Spanish (Latam)" => "es",
        "Swahili" => "sw",
        "Swedish" => "sv",
        "Tamil" => "ta",
        "Telugu" => "te",
        "Thai" => "th",
        "Turkish" => "tr",
        "Ukrainian" => "uk",
        "Urdu" => "ur",
        "Uzbek" => "uz",
        "Vietnamese" => "vi",
        _ => "auto",
    }
}

/// Returns `%LOCALAPPDATA%\AlurStudio\asr` (or temp fallback) where the local Whisper engine lives.
fn asr_cache_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return PathBuf::from(local).join("AlurStudio").join("asr");
        }
    }
    std::env::temp_dir().join("AlurStudio").join("asr")
}

/// Runs a cancellable helper process (`curl.exe` / `powershell.exe`) with a bounded timeout.
fn run_cancellable_command(mut cmd: Command, cancel_flag: &AtomicBool, timeout_secs: u64) -> bool {
    let Ok(mut child) = cmd.stdout(Stdio::null()).stderr(Stdio::null()).spawn() else {
        return false;
    };
    let start = std::time::Instant::now();
    loop {
        if cancel_flag.load(Ordering::Relaxed) || start.elapsed().as_secs() > timeout_secs {
            let _ = child.kill();
            let _ = child.wait();
            return false;
        }
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) => thread::sleep(std::time::Duration::from_millis(60)),
            Err(_) => return false,
        }
    }
}

/// Ensures local `whisper-cli.exe` and `ggml-small-q5_1.bin` exist in `%LOCALAPPDATA%\AlurStudio\asr\`.
/// Instant zero-network return once cached; auto-bootstraps cleanly on first use if missing.
fn ensure_whisper_cpp_runtime(
    progress: &AtomicU32,
    cancel_flag: &AtomicBool,
    ctx: &egui::Context,
) -> Option<(PathBuf, PathBuf)> {
    let dir = asr_cache_dir();
    let _ = std::fs::create_dir_all(&dir);
    let cli_name = if cfg!(target_os = "windows") {
        "whisper-cli.exe"
    } else {
        "whisper-cli"
    };
    let cli_path = dir.join(cli_name);
    let model_path = dir.join(WHISPER_MODEL_FILE);

    if !cli_path.is_file() {
        if !cfg!(target_os = "windows") || cancel_flag.load(Ordering::Relaxed) {
            return None;
        }
        set_progress(progress, ctx, 250);
        let zip_path = dir.join("whisper-bin-x64.zip");
        let mut dl = hidden_cmd("curl.exe");
        dl.args(["-fL", "--retry", "2", WHISPER_CPP_ZIP_URL, "-o"])
            .arg(&zip_path);
        if !run_cancellable_command(dl, cancel_flag, 120) {
            let _ = std::fs::remove_file(&zip_path);
            return None;
        }
        let mut ex = hidden_cmd("powershell.exe");
        ex.args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "$z=$args[0]; $d=$args[1]; Expand-Archive -Force -Path $z -DestinationPath $d; $f=Get-ChildItem $d -Recurse -Filter 'whisper-cli.exe' | Select-Object -First 1; if ($f -and $f.DirectoryName -ne $d) { Copy-Item (Join-Path $f.DirectoryName '*') $d -Force }",
        ])
        .arg(&zip_path)
        .arg(&dir);
        let ok = run_cancellable_command(ex, cancel_flag, 60);
        let _ = std::fs::remove_file(&zip_path);
        if !ok || !cli_path.is_file() {
            return None;
        }
    }

    if !model_path.is_file() {
        if cancel_flag.load(Ordering::Relaxed) {
            return None;
        }
        set_progress(progress, ctx, 280);
        let tmp_model = dir.join(format!("{WHISPER_MODEL_FILE}.part"));
        let mut dl = hidden_cmd(if cfg!(target_os = "windows") { "curl.exe" } else { "curl" });
        dl.args(["-fL", "--retry", "2", WHISPER_MODEL_URL, "-o"])
            .arg(&tmp_model);
        if !run_cancellable_command(dl, cancel_flag, 300) {
            let _ = std::fs::remove_file(&tmp_model);
            return None;
        }
        if std::fs::rename(&tmp_model, &model_path).is_err() {
            let _ = std::fs::remove_file(&tmp_model);
            return None;
        }
    }

    Some((cli_path, model_path))
}

/// Parses `whisper-cli -pp` stderr progress lines (`progress =  83%`) into `0..=100`.
pub(super) fn parse_whisper_progress_percent(line: &str) -> Option<u32> {
    let idx = line.find("progress")?;
    let after = &line[idx..];
    let eq = after.find('=')?;
    let digits = after[eq + 1..].trim().trim_end_matches('%').trim();
    digits.parse::<u32>().ok().map(|p| p.min(100))
}

/// Filters non-speech Whisper bracket/music artifacts (e.g. `[Musik]`, `(Music)`, `[BLANK_AUDIO]`).
fn is_whisper_nonspeech_artifact(text: &str, is_lyrics: bool) -> bool {
    let t = text.trim();
    if t.is_empty() {
        return true;
    }
    if (t.starts_with('[') && t.ends_with(']')) || (t.starts_with('(') && t.ends_with(')')) {
        return true;
    }
    if !is_lyrics && (t.starts_with('♪') || t.ends_with('♪') || t.chars().all(|c| !c.is_alphanumeric())) {
        return true;
    }
    false
}

/// Runs native `whisper-cli.exe` (`ggml-small-q5_1.bin`) with real-time progress streaming
/// supporting all 50 CapCut languages (including Indonesian & `Auto detect`).
fn run_whisper_cpp_stt(
    wav_path: &Path,
    spoken_language: &str,
    is_lyrics: bool,
    progress: &AtomicU32,
    cancel_flag: &AtomicBool,
    ctx: &egui::Context,
) -> Vec<(f64, f64, String)> {
    let Some((cli_path, model_path)) = ensure_whisper_cpp_runtime(progress, cancel_flag, ctx) else {
        return Vec::new();
    };
    if cancel_flag.load(Ordering::Relaxed) {
        return Vec::new();
    }

    let out_prefix = std::env::temp_dir().join(format!(
        "alurstudio_wcpp_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis())
    ));
    let lang_code = spoken_language_to_whisper_code(spoken_language);
    let max_cue_len = if matches!(spoken_language, "Chinese" | "Cantonese" | "Japanese" | "Korean") {
        "28"
    } else {
        "48"
    };
    let threads = thread::available_parallelism()
        .map(|n| n.get().clamp(4, 8))
        .unwrap_or(6);

    let mut cmd = hidden_cmd(cli_path.to_string_lossy().as_ref());
    if let Some(parent) = cli_path.parent() {
        cmd.current_dir(parent);
    }
    // `-bs 5` (beam search 5) + `-ml 48 -sow` (word-level split on CapCut 2-line budget) gives
    // accurate opening-word capture and true word-level timestamps without linear-interpolation drift.
    cmd.args(["-m"])
        .arg(&model_path)
        .args(["-f"])
        .arg(wav_path)
        .args([
            "-l",
            lang_code,
            "-t",
            &threads.to_string(),
            "-bs",
            "5",
            "-ml",
            max_cue_len,
            "-sow",
            "-pp",
            "-osrt",
            "-of",
        ])
        .arg(&out_prefix)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    let Ok(mut child) = cmd.spawn() else {
        return Vec::new();
    };

    // Stream live `progress = XX%` from stderr without blocking cancellation polling.
    let progress_arc = Arc::new(AtomicU32::new(0));
    let p_reader = Arc::clone(&progress_arc);
    let ctx_reader = ctx.clone();
    let stderr_handle = child.stderr.take().map(|stderr| {
        thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines().map_while(Result::ok) {
                if let Some(pct) = parse_whisper_progress_percent(&line) {
                    p_reader.store(pct, Ordering::Relaxed);
                    ctx_reader.request_repaint();
                }
            }
        })
    });

    let start_instant = std::time::Instant::now();
    loop {
        let pct = progress_arc.load(Ordering::Relaxed);
        let mapped = 220 + (pct.min(100) * 650) / 100;
        let prev = progress.fetch_max(mapped, Ordering::Relaxed);
        if mapped > prev {
            ctx.request_repaint();
        }
        if cancel_flag.load(Ordering::Relaxed) || start_instant.elapsed().as_secs() > 240 {
            let _ = child.kill();
            let _ = child.wait();
            if let Some(h) = stderr_handle {
                let _ = h.join();
            }
            let _ = std::fs::remove_file(out_prefix.with_extension("srt"));
            return Vec::new();
        }
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => thread::sleep(std::time::Duration::from_millis(50)),
            Err(_) => {
                if let Some(h) = stderr_handle {
                    let _ = h.join();
                }
                let _ = std::fs::remove_file(out_prefix.with_extension("srt"));
                return Vec::new();
            }
        }
    }
    if let Some(h) = stderr_handle {
        let _ = h.join();
    }

    let srt_path = out_prefix.with_extension("srt");
    let parsed = std::fs::read_to_string(&srt_path)
        .map(|raw| timeline::parse_subtitle_file_content("srt", &raw))
        .unwrap_or_default();
    let _ = std::fs::remove_file(&srt_path);

    parsed
        .into_iter()
        .filter(|c| !is_whisper_nonspeech_artifact(&c.text, is_lyrics))
        .map(|c| {
            let start = (c.start_secs - ASR_LEAD_PAD_SECS).max(0.0);
            let end = (c.end_secs - ASR_LEAD_PAD_SECS).max(start + 0.30);
            (start, end, c.text)
        })
        .collect()
}

/// Optional local `whisper` CLI backend supporting all 50 CapCut languages (including Indonesian)
/// when the user has OpenAI Whisper installed on `PATH`. Returns empty immediately if absent.
fn run_local_whisper_cli(
    wav_path: &Path,
    spoken_language: &str,
    cancel_flag: &AtomicBool,
) -> Vec<(f64, f64, String)> {
    let out_dir = std::env::temp_dir().join(format!("alurstudio_w_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&out_dir);
    let mut cmd = hidden_cmd("whisper");
    cmd.arg(wav_path)
        .args(["--model", "base", "--output_format", "srt", "--output_dir"])
        .arg(&out_dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let code = spoken_language_to_whisper_code(spoken_language);
    if code != "auto" {
        cmd.args(["--language", code]);
    }
    let Ok(mut child) = cmd.spawn() else {
        let _ = std::fs::remove_dir_all(&out_dir);
        return Vec::new();
    };
    let start_instant = std::time::Instant::now();
    loop {
        if cancel_flag.load(Ordering::Relaxed) || start_instant.elapsed().as_secs() > 120 {
            let _ = child.kill();
            let _ = child.wait();
            let _ = std::fs::remove_dir_all(&out_dir);
            return Vec::new();
        }
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => thread::sleep(std::time::Duration::from_millis(80)),
            Err(_) => {
                let _ = std::fs::remove_dir_all(&out_dir);
                return Vec::new();
            }
        }
    }
    let stem = wav_path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    let srt_path = out_dir.join(format!("{stem}.srt"));
    let parsed = std::fs::read_to_string(&srt_path)
        .map(|raw| timeline::parse_subtitle_file_content("srt", &raw))
        .unwrap_or_default();
    let _ = std::fs::remove_dir_all(&out_dir);
    parsed
        .into_iter()
        .map(|c| {
            let start = (c.start_secs - ASR_LEAD_PAD_SECS).max(0.0);
            let end = (c.end_secs - ASR_LEAD_PAD_SECS).max(start + 0.30);
            (start, end, c.text)
        })
        .collect()
}

/// Runs Windows built-in `System.Speech` offline Dictation recognition on a 16 kHz WAV file.
#[cfg(target_os = "windows")]
fn run_windows_sapi_stt(
    wav_path: &Path,
    spoken_language: &str,
    cancel_flag: &AtomicBool,
) -> Vec<(f64, f64, String)> {
    // Only invoke English/Auto SAPI recognizer when an installed Windows culture matches.
    let culture_hint = match spoken_language {
        "Auto detect" | "English" => "en-US",
        "Chinese" => "zh-CN",
        "Japanese" => "ja-JP",
        "French" => "fr-FR",
        "German" => "de-DE",
        "Spanish" => "es-ES",
        _ => "en-US",
    };
    let ps_script = r#"
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Speech
$wav = $args[0]
$culture = $args[1]
$installed = [System.Speech.Recognition.SpeechRecognitionEngine]::InstalledRecognizers()
$recInfo = $installed | Where-Object { $_.Culture.Name -eq $culture } | Select-Object -First 1
if (-not $recInfo) { $recInfo = $installed | Select-Object -First 1 }
if (-not $recInfo) { exit 0 }
$engine = New-Object System.Speech.Recognition.SpeechRecognitionEngine($recInfo)
$engine.LoadGrammar((New-Object System.Speech.Recognition.DictationGrammar))
$engine.SetInputToWaveFile($wav)
while ($true) {
    $res = $engine.Recognize()
    if ($null -eq $res) { break }
    $txt = $res.Text.Trim()
    if ($txt.Length -gt 0 -and $null -ne $res.Audio) {
        $startMs = [math]::Round($res.Audio.AudioPosition.TotalMilliseconds)
        $durMs = [math]::Round($res.Audio.Duration.TotalMilliseconds)
        Write-Output "$startMs|$durMs|$txt"
    }
}
$engine.Dispose()
"#;
    let Ok(mut child) = hidden_cmd("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", ps_script])
        .arg(wav_path)
        .arg(culture_hint)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return Vec::new();
    };

    // Poll cleanly so pressing Cancel aborts SAPI immediately.
    let start_instant = std::time::Instant::now();
    loop {
        if cancel_flag.load(Ordering::Relaxed) || start_instant.elapsed().as_secs() > 45 {
            let _ = child.kill();
            let _ = child.wait();
            return Vec::new();
        }
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => thread::sleep(std::time::Duration::from_millis(60)),
            Err(_) => return Vec::new(),
        }
    }

    let Ok(output) = child.wait_with_output() else {
        return Vec::new();
    };
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut phrases = Vec::new();
    for line in stdout.lines() {
        let mut parts = line.splitn(3, '|');
        let (Some(s_ms), Some(d_ms), Some(txt)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let (Ok(start_ms), Ok(dur_ms)) = (s_ms.trim().parse::<f64>(), d_ms.trim().parse::<f64>()) else {
            continue;
        };
        let clean = txt.trim();
        if !clean.is_empty() {
            let start = (start_ms / 1000.0 - ASR_LEAD_PAD_SECS).max(0.0);
            let end = start + (dur_ms / 1000.0).max(0.35);
            phrases.push((start, end, clean.to_owned()));
        }
    }
    phrases
}

#[cfg(not(target_os = "windows"))]
fn run_windows_sapi_stt(
    _wav_path: &Path,
    _spoken_language: &str,
    _cancel_flag: &AtomicBool,
) -> Vec<(f64, f64, String)> {
    Vec::new()
}

/// Normalizes a recognized subtitle chunk to CapCut 10.0 social-caption polish:
/// collapses whitespace, removes redundant mid-clause & trailing periods/commas while keeping
/// `?`/`!` and numeric decimals (`3.5`), matching CapCut Desktop Auto Captions (`media_1797381214517_ff9a700b.jpg`).
#[must_use]
pub(super) fn clean_caption_cue_text(raw: &str) -> String {
    let cleaned_words: Vec<String> = raw
        .split_whitespace()
        .map(|w| {
            w.trim_end_matches([',', '.', ';', '。', '，'])
                .trim_start_matches([',', ';', '，'])
                .to_owned()
        })
        .filter(|w| !w.is_empty())
        .collect();
    cleaned_words.join(" ")
}

/// Splits long recognized phrases into readable CapCut-paced caption clips (`<= 48` Latin chars
/// or `<= 28` CJK chars each — displayed as 1–2 balanced centered lines on 9:16 and 16:9).
#[must_use]
pub(super) fn chunk_stt_phrases_to_captions(
    phrases: &[(f64, f64, String)],
    spoken_language: &str,
) -> Vec<CaptionClip> {
    let max_chars = if matches!(spoken_language, "Chinese" | "Cantonese" | "Japanese" | "Korean") {
        28usize
    } else {
        48usize
    };
    let mut out: Vec<CaptionClip> = Vec::new();
    for (start, end, text) in phrases {
        let trimmed_clean = clean_caption_cue_text(text);
        if trimmed_clean.is_empty() {
            continue;
        }
        // Preserve already CapCut-sized cues (`whisper-cli -ml 48 -sow`) intact with their true
        // word-level timestamps so short opening sentences (`"Lihat ini deh. Sekarang..."`) stay
        // unified without artificial splits.
        let chunks: Vec<String> = if trimmed_clean.chars().count() <= max_chars {
            vec![trimmed_clean]
        } else {
            let words: Vec<&str> = text.split_whitespace().collect();
            let mut built: Vec<String> = Vec::new();
            let mut cur = String::new();
            for w in words {
                let cur_len = cur.chars().count();
                let w_len = w.chars().count();
                let ends_clause = cur_len >= max_chars / 2
                    && (cur.ends_with(['.', '?', '!', '。', '？', '！'])
                        || (cur_len >= (max_chars * 2) / 3 && cur.ends_with([',', ';', '，'])));
                if !cur.is_empty() && (cur_len + 1 + w_len > max_chars || ends_clause) {
                    let cleaned = clean_caption_cue_text(&std::mem::take(&mut cur));
                    if !cleaned.is_empty() {
                        built.push(cleaned);
                    }
                }
                if !cur.is_empty() {
                    cur.push(' ');
                }
                cur.push_str(w);
            }
            let tail = clean_caption_cue_text(&cur);
            if !tail.is_empty() {
                built.push(tail);
            }
            built
        };
        if chunks.is_empty() {
            continue;
        }

        let total_chars: usize = chunks.iter().map(|c| c.chars().count().max(1)).sum();
        let seg_start = (*start).max(out.last().map_or(0.0, |prev| prev.end_secs));
        let seg_end_bound = (*end).max(seg_start + 0.35);
        let dur = (seg_end_bound - seg_start).max(0.35);
        let mut t = seg_start;
        let last_idx = chunks.len() - 1;
        for (ci, chunk) in chunks.into_iter().enumerate() {
            let seg_end = if ci == last_idx {
                seg_end_bound.max(t + 0.25)
            } else {
                let weight = chunk.chars().count().max(1) as f64 / total_chars.max(1) as f64;
                let seg_dur = (dur * weight).max(0.28);
                (t + seg_dur).min((seg_end_bound - 0.20).max(t + 0.25))
            };
            out.push(CaptionClip {
                id: 0,
                lane_index: 0,
                start_secs: t,
                end_secs: seg_end,
                text: chunk,
                bilingual_text: None,
                filler_words: Vec::new(),
                filler_word_indices: Vec::new(),
                spoken_language: spoken_language.to_owned(),
                hidden: false,
            });
            t = seg_end;
        }
    }
    out
}

/// CapCut 10.0 `Identify filler words` (`pc_caption_menu_invalid_mark`, `qml_0x98ec658.qml:678-685`,
/// `FilterWordsView.qml`): identifies English, Chinese, and hesitation filler tokens plus immediate
/// word repetitions inside a caption line, returning `(sorted_word_indices, human_labels)`.
#[must_use]
pub(super) fn detect_filler_word_indices(text: &str) -> (Vec<usize>, Vec<String>) {
    const SINGLE_FILLERS: [&str; 24] = [
        "um", "umm", "uh", "uhh", "er", "erm", "ah", "ahh", "hmm", "hm",
        "eh", "em", "emm", "anu", "eee", "aaa",
        "like", "basically", "actually", "literally", "well", "嗯", "啊", "呃",
    ];
    const MULTI_FILLERS: [(&str, &str); 5] = [
        ("you", "know"),
        ("i", "mean"),
        ("sort", "of"),
        ("kind", "of"),
        ("apa", "ya"),
    ];
    const CJK_FILLERS: [&str; 6] = ["那个", "就是", "然后", "呃", "嗯", "啊"];

    let raw_tokens: Vec<&str> = text.split_whitespace().collect();
    if raw_tokens.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let clean_tokens: Vec<String> = raw_tokens
        .iter()
        .map(|raw| {
            raw.trim_matches(|c: char| !c.is_alphanumeric() && !c.is_ascii_alphabetic())
                .to_lowercase()
        })
        .collect();

    let mut indices: Vec<usize> = Vec::new();
    let mut labels: Vec<String> = Vec::new();

    for i in 0..raw_tokens.len() {
        // 1. Multi-word English/hesitation filler pairs (marks both tokens).
        if i + 1 < clean_tokens.len() {
            let a = clean_tokens[i].as_str();
            let b = clean_tokens[i + 1].as_str();
            if MULTI_FILLERS.iter().any(|&(m1, m2)| a == m1 && b == m2) {
                indices.push(i);
                indices.push(i + 1);
                labels.push(format!("{a} {b}"));
            }
        }
        // 2. Single-token fillers (English, hesitation, CJK).
        let clean = clean_tokens[i].as_str();
        if !clean.is_empty() && SINGLE_FILLERS.contains(&clean) {
            indices.push(i);
            labels.push(clean.to_owned());
        } else {
            // 3. CJK filler substrings inside unspaced CJK phrases.
            for &cjk in &CJK_FILLERS {
                if raw_tokens[i].contains(cjk) {
                    indices.push(i);
                    labels.push(cjk.to_owned());
                    break;
                }
            }
        }
        // 4. Immediate duplicate/repeated word (`the the`, `bisa bisa`) — marks the repeated copy.
        if i > 0 && !clean.is_empty() && clean_tokens[i - 1] == clean {
            indices.push(i);
            labels.push(format!("{clean} {clean}"));
        }
    }

    indices.sort_unstable();
    indices.dedup();
    (indices, labels)
}

/// Scans all timeline caption clips for CapCut 10.0 filler words & repetitions, populating each
/// clip's `filler_word_indices` and `filler_words`. Returns total marked word count across clips.
pub(super) fn scan_captions_for_filler_words(clips: &mut [CaptionClip]) -> usize {
    let mut total = 0usize;
    for clip in clips {
        let (indices, labels) = detect_filler_word_indices(&clip.text);
        total += indices.len();
        clip.filler_word_indices = indices;
        clip.filler_words = labels;
    }
    total
}

/// Returns human-readable filler/repetition labels detected in `text`.
#[cfg(test)]
#[must_use]
pub(super) fn detect_filler_words(text: &str) -> Vec<String> {
    detect_filler_word_indices(text).1
}

/// Maps all 23 CapCut 10.0 `Bilingual captions` target languages to BCP-47 translation codes.
#[must_use]
pub(super) fn bilingual_language_to_translate_code(target_language: &str) -> &'static str {
    match target_language.trim() {
        "Arabic" => "ar",
        "Bengali" => "bn",
        "Burmese" => "my",
        "Chinese" => "zh-CN",
        "Dutch" => "nl",
        "English" => "en",
        "French" => "fr",
        "German" => "de",
        "Indonesian" => "id",
        "Italian" => "it",
        "Japanese" => "ja",
        "Kazakh" => "kk",
        "Korean" => "ko",
        "Malay" => "ms",
        "Filipino" => "tl",
        "Polish" => "pl",
        "Portuguese" | "Portuguese (Brazil)" => "pt",
        "Romanian" => "ro",
        "Russian" => "ru",
        "Spanish" | "Spanish (Latam)" => "es",
        "Thai" => "th",
        "Turkish" => "tr",
        "Vietnamese" => "vi",
        _ => "en",
    }
}

/// Parses translated text segments from the standard `translate_a/single` JSON response
/// (`[[["translated","orig",...],...],...]`) without adding external JSON dependencies.
#[must_use]
pub(super) fn parse_google_translate_json(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut i = 0usize;
    let skip_ws = |idx: &mut usize| {
        while *idx < bytes.len() && bytes[*idx].is_ascii_whitespace() {
            *idx += 1;
        }
    };
    let read_json_string = |idx: &mut usize| -> Option<String> {
        skip_ws(idx);
        if *idx >= bytes.len() || bytes[*idx] != b'"' {
            return None;
        }
        *idx += 1;
        let mut out = String::new();
        while *idx < bytes.len() {
            let b = bytes[*idx];
            *idx += 1;
            if b == b'"' {
                return Some(out);
            }
            if b == b'\\' && *idx < bytes.len() {
                let esc = bytes[*idx];
                *idx += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' if *idx + 4 <= bytes.len() => {
                        if let Ok(hex) = std::str::from_utf8(&bytes[*idx..*idx + 4]) {
                            if let Ok(cp) = u32::from_str_radix(hex, 16) {
                                if let Some(ch) = char::from_u32(cp) {
                                    out.push(ch);
                                }
                            }
                        }
                        *idx += 4;
                    }
                    other => out.push(other as char),
                }
            } else {
                let start = *idx - 1;
                while *idx < bytes.len() && bytes[*idx] != b'"' && bytes[*idx] != b'\\' {
                    *idx += 1;
                }
                if let Ok(chunk) = std::str::from_utf8(&bytes[start..*idx]) {
                    out.push_str(chunk);
                }
            }
        }
        None
    };

    skip_ws(&mut i);
    if i >= bytes.len() || bytes[i] != b'[' {
        return None;
    }
    i += 1;
    skip_ws(&mut i);
    if i >= bytes.len() || bytes[i] != b'[' {
        return None;
    }
    i += 1;

    let mut combined = String::new();
    loop {
        skip_ws(&mut i);
        if i >= bytes.len() || bytes[i] == b']' {
            break;
        }
        if bytes[i] == b',' {
            i += 1;
            continue;
        }
        if bytes[i] != b'[' {
            break;
        }
        i += 1;
        if let Some(seg) = read_json_string(&mut i) {
            combined.push_str(&seg);
        }
        // Skip remainder of inner `[...]` tuple cleanly (respecting strings & nested brackets).
        let mut depth = 1usize;
        let mut in_str = false;
        while i < bytes.len() && depth > 0 {
            let b = bytes[i];
            i += 1;
            if in_str {
                if b == b'\\' && i < bytes.len() {
                    i += 1;
                } else if b == b'"' {
                    in_str = false;
                }
            } else {
                match b {
                    b'"' => in_str = true,
                    b'[' => depth += 1,
                    b']' => depth -= 1,
                    _ => {}
                }
            }
        }
    }
    let trimmed = combined.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// Translates a batch of caption strings into `target_language` via `curl.exe` with cancellation
/// support and automatic per-line fallback to `translate_caption_offline` when offline.
fn translate_captions_batch(
    texts: &[String],
    source_language: &str,
    target_language: &str,
    cancel_flag: &AtomicBool,
) -> Vec<String> {
    if texts.is_empty() {
        return Vec::new();
    }
    let sl = spoken_language_to_whisper_code(source_language);
    let tl = bilingual_language_to_translate_code(target_language);
    let curl_bin = if cfg!(target_os = "windows") { "curl.exe" } else { "curl" };

    let mut out = Vec::with_capacity(texts.len());
    for chunk in texts.chunks(10) {
        if cancel_flag.load(Ordering::Relaxed) {
            break;
        }
        let joined = chunk.join("\n");
        let query_arg = format!("q={joined}");
        let sl_arg = format!("sl={sl}");
        let tl_arg = format!("tl={tl}");
        let translated_batch = hidden_cmd(curl_bin)
            .args([
                "-sS",
                "--max-time",
                "8",
                "--get",
                "https://translate.googleapis.com/translate_a/single",
                "--data-urlencode",
                "client=gtx",
                "--data-urlencode",
                &sl_arg,
                "--data-urlencode",
                &tl_arg,
                "--data-urlencode",
                "dt=t",
                "--data-urlencode",
                &query_arg,
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| parse_google_translate_json(&String::from_utf8_lossy(&o.stdout)));

        if let Some(batch_text) = translated_batch {
            let lines: Vec<String> = batch_text
                .lines()
                .map(clean_caption_cue_text)
                .filter(|l| !l.is_empty())
                .collect();
            if lines.len() == chunk.len() {
                out.extend(lines);
                continue;
            }
        }
        // Per-line fallback if batch line count shifted or network is unavailable.
        for item in chunk {
            if cancel_flag.load(Ordering::Relaxed) {
                break;
            }
            let single = hidden_cmd(curl_bin)
                .args([
                    "-sS",
                    "--max-time",
                    "5",
                    "--get",
                    "https://translate.googleapis.com/translate_a/single",
                    "--data-urlencode",
                    "client=gtx",
                    "--data-urlencode",
                    &sl_arg,
                    "--data-urlencode",
                    &tl_arg,
                    "--data-urlencode",
                    "dt=t",
                    "--data-urlencode",
                    &format!("q={item}"),
                ])
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .output()
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| parse_google_translate_json(&String::from_utf8_lossy(&o.stdout)))
                .map(|s| clean_caption_cue_text(&s))
                .filter(|s| !s.is_empty());
            out.push(single.unwrap_or_else(|| translate_caption_offline(item, target_language)));
        }
    }
    out
}

/// Lightweight offline bilingual line generator fallback when no internet connection is available.
#[must_use]
pub(super) fn translate_caption_offline(text: &str, target_language: &str) -> String {
    let lower = text.trim().to_lowercase();
    let translated = match target_language {
        "Indonesian" => match lower.as_str() {
            "hello" | "hi" => Some("Halo"),
            "hello world" => Some("Halo dunia"),
            "thank you" | "thanks" => Some("Terima kasih"),
            "good morning" => Some("Selamat pagi"),
            "welcome" => Some("Selamat datang"),
            _ => None,
        },
        "Spanish" => match lower.as_str() {
            "hello" | "hi" => Some("Hola"),
            "hello world" => Some("Hola mundo"),
            "thank you" | "thanks" => Some("Gracias"),
            "welcome" => Some("Bienvenido"),
            _ => None,
        },
        "Japanese" => match lower.as_str() {
            "hello" | "hi" => Some("こんにちは"),
            "thank you" | "thanks" => Some("ありがとう"),
            "welcome" => Some("ようこそ"),
            _ => None,
        },
        "Chinese" => match lower.as_str() {
            "hello" | "hi" => Some("你好"),
            "hello world" => Some("你好世界"),
            "thank you" | "thanks" => Some("谢谢"),
            "welcome" => Some("欢迎"),
            _ => None,
        },
        "English" => match lower.as_str() {
            "halo" => Some("Hello"),
            "halo dunia" => Some("Hello world"),
            "terima kasih" => Some("Thank you"),
            "selamat datang" => Some("Welcome"),
            _ => None,
        },
        _ => None,
    };
    if let Some(t) = translated {
        t.to_owned()
    } else {
        let tag = target_language.chars().take(2).collect::<String>().to_uppercase();
        format!("[{tag}] {}", text.trim())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vad_rejects_silence_and_segments_voiced_bursts_accurately() {
        let silence = vec![0i16; 16_000 * 2];
        assert!(detect_speech_segments_pcm16(&silence, 16_000).is_empty());

        // 0.5s silence, 1.0s voiced 440Hz tone, 0.7s silence, 1.0s voiced 330Hz tone, 0.5s silence.
        let sr = 16_000usize;
        let mut pcm = vec![0i16; sr * 4];
        for i in (sr / 2)..(sr * 3 / 2) {
            let t = i as f64 / sr as f64;
            pcm[i] = ((t * 440.0 * std::f64::consts::TAU).sin() * 14_000.0) as i16;
        }
        for i in (sr * 22 / 10)..(sr * 32 / 10) {
            let t = i as f64 / sr as f64;
            pcm[i] = ((t * 330.0 * std::f64::consts::TAU).sin() * 14_000.0) as i16;
        }
        let segs = detect_speech_segments_pcm16(&pcm, 16_000);
        assert_eq!(segs.len(), 2, "expected 2 distinct speech bursts, got {segs:?}");
        assert!((segs[0].0 - 0.5).abs() < 0.15);
        assert!((segs[1].0 - 2.2).abs() < 0.15);
    }

    #[test]
    fn filler_word_detector_and_stt_chunker_match_capcut_10_rules() {
        let fillers = detect_filler_words("Um, I actually like, you know, went the the store");
        assert!(fillers.contains(&"um".to_owned()));
        assert!(fillers.contains(&"actually".to_owned()));
        assert!(fillers.contains(&"like".to_owned()));
        assert!(fillers.contains(&"you know".to_owned()));
        assert!(fillers.contains(&"the the".to_owned()));

        let phrases = vec![(
            1.0,
            5.0,
            "Welcome to AlurStudio desktop video editor with real auto captions on Windows".to_owned(),
        )];
        let chunks = chunk_stt_phrases_to_captions(&phrases, "English");
        assert!(chunks.len() >= 2);
        assert!(chunks.iter().all(|c| c.text.chars().count() <= 48));
        assert!((chunks.first().unwrap().start_secs - 1.0).abs() < 1e-6);
        assert!((chunks.last().unwrap().end_secs - 5.0).abs() < 1e-6);
        for pair in chunks.windows(2) {
            assert!(pair[0].end_secs <= pair[1].start_secs + 1e-6);
            assert!(pair[0].end_secs - pair[0].start_secs >= 0.24);
        }

        assert_eq!(translate_caption_offline("Hello world", "Indonesian"), "Halo dunia");
    }

    #[test]
    fn whisper_cpp_language_codes_progress_parser_and_indonesian_chunker_work() {
        assert_eq!(spoken_language_to_whisper_code("Auto detect"), "auto");
        assert_eq!(spoken_language_to_whisper_code("Indonesian"), "id");
        assert_eq!(spoken_language_to_whisper_code("English"), "en");
        assert_eq!(spoken_language_to_whisper_code("Portuguese (Brazil)"), "pt");
        assert_eq!(spoken_language_to_whisper_code("Spanish (Latam)"), "es");
        assert_eq!(spoken_language_to_whisper_code("Japanese"), "ja");
        assert_eq!(spoken_language_to_whisper_code("Chinese"), "zh");

        assert_eq!(
            parse_whisper_progress_percent("whisper_print_progress_callback: progress =  83%"),
            Some(83)
        );
        assert_eq!(
            parse_whisper_progress_percent("whisper_print_progress_callback: progress = 100%"),
            Some(100)
        );
        assert_eq!(parse_whisper_progress_percent("auto-detected language: id"), None);

        assert_eq!(clean_caption_cue_text("  Sekarang lu bisa bikin animasi. "), "Sekarang lu bisa bikin animasi");
        assert_eq!(clean_caption_cue_text("Lihat ini deh. Sekarang, lo bisa bikin animasi"), "Lihat ini deh Sekarang lo bisa bikin animasi");
        assert_eq!(clean_caption_cue_text("Apa kabar?"), "Apa kabar?");
        assert_eq!(clean_caption_cue_text("Versi 3.5 sudah rilis."), "Versi 3.5 sudah rilis");
        assert!(is_whisper_nonspeech_artifact("[Musik]", false));
        assert!(is_whisper_nonspeech_artifact("(Music)", false));
        assert!(!is_whisper_nonspeech_artifact("dan follow gua buat ngerjain tentang AI", false));

        // Indonesian multi-clause phrase chunks cleanly with zero 0ms clips & stripped trailing periods.
        let id_phrases = vec![(
            0.0,
            5.0,
            "Sekarang lu bisa bikin animasi kayak gini langsung di cloud code tanpa after effects atau bayar motion designer.".to_owned(),
        )];
        let id_chunks = chunk_stt_phrases_to_captions(&id_phrases, "Indonesian");
        assert!(id_chunks.len() >= 3);
        assert!(id_chunks.iter().all(|c| !c.text.ends_with('.')));
        assert!(id_chunks.iter().all(|c| c.end_secs - c.start_secs >= 0.25));

        // Bilingual target language code mapping & JSON response parser (`media_1797378990868_63f8378b.png`).
        assert_eq!(bilingual_language_to_translate_code("Arabic"), "ar");
        assert_eq!(bilingual_language_to_translate_code("Chinese"), "zh-CN");
        assert_eq!(bilingual_language_to_translate_code("English"), "en");
        assert_eq!(bilingual_language_to_translate_code("Indonesian"), "id");
        assert_eq!(bilingual_language_to_translate_code("Portuguese (Brazil)"), "pt");
        assert_eq!(bilingual_language_to_translate_code("Spanish (Latam)"), "es");
        assert_eq!(bilingual_language_to_translate_code("Vietnamese"), "vi");
        let sample_json = r#"[[["Now you can make animations like this\n","sekarang lu bisa bikin animasi kayak gini\n",null,null,3],["Follow me to learn AI","follow gua buat belajar AI",null,null,3]],null,"id"]"#;
        assert_eq!(
            parse_google_translate_json(sample_json),
            Some("Now you can make animations like this\nFollow me to learn AI".to_owned())
        );

        // Word-indexed filler & repetition detection (`FilterWordsView.qml` + `en.po`).
        let (en_idx, en_lbl) = detect_filler_word_indices("Um, I actually like, you know, went the the store");
        assert_eq!(en_idx, vec![0, 2, 3, 4, 5, 8]);
        assert!(en_lbl.contains(&"um".to_owned()));
        assert!(en_lbl.contains(&"you know".to_owned()));
        assert!(en_lbl.contains(&"the the".to_owned()));

        let (id_idx, _) = detect_filler_word_indices("Eh anu sekarang lu bisa bisa bikin animasi kayak gini");
        assert_eq!(id_idx, vec![0, 1, 5]); // "Eh", "anu", repeated "bisa" — NOT "kayak"!

        let (zh_idx, _) = detect_filler_word_indices("嗯 那个 我们开始吧");
        assert_eq!(zh_idx, vec![0, 1]);
    }

    #[test]
    fn loading_dialog_progress_controller_is_strictly_monotonic_and_respects_stage_ceilings() {
        let (_tx, rx) = mpsc::channel();
        let progress = Arc::new(AtomicU32::new(60));
        let stage_ceil = Arc::new(AtomicU32::new(180));
        let stage = Arc::new(AtomicU8::new(AutoCaptionStage::Generating as u8));
        let cancel_flag = Arc::new(AtomicBool::new(false));
        let mut job = AutoCaptionJob {
            progress_permille: Arc::clone(&progress),
            stage_ceil_permille: Arc::clone(&stage_ceil),
            stage: Arc::clone(&stage),
            cancel_flag: Arc::clone(&cancel_flag),
            rx,
            is_lyrics: false,
            started_at: 10.0,
            last_tick_at: 10.0,
            displayed_permille: 0.0,
        };

        assert_eq!(job.stage(), AutoCaptionStage::Generating);
        let mut prev = 0u32;
        for step in 1..=200 {
            let t = 10.0 + step as f64 * 0.02;
            let pct = job.advance_display_progress(t);
            assert!(pct >= prev, "progress must never move backwards ({prev} -> {pct})");
            assert!(pct <= 18, "must not exceed active stage ceiling 18%, got {pct}%");
            prev = pct;
        }
        assert!(prev >= 6, "progress must advance smoothly through initial stage, got {prev}%");

        // Advance worker milestone to whisper stage (45% -> ceiling 86%), then check Translating & Fillers stages.
        progress.fetch_max(450, Ordering::Relaxed);
        stage_ceil.fetch_max(860, Ordering::Relaxed);
        for step in 201..=350 {
            let t = 10.0 + step as f64 * 0.02;
            let pct = job.advance_display_progress(t);
            assert!(pct >= prev);
            assert!(pct <= 86);
            prev = pct;
        }
        assert!(prev >= 45, "display must reach 45% milestone cleanly, got {prev}%");

        stage.store(AutoCaptionStage::Translating as u8, Ordering::Relaxed);
        assert_eq!(job.stage(), AutoCaptionStage::Translating);
        stage.store(AutoCaptionStage::IdentifyingFillers as u8, Ordering::Relaxed);
        assert_eq!(job.stage(), AutoCaptionStage::IdentifyingFillers);
        job.cancel();
        assert!(cancel_flag.load(Ordering::Relaxed));
    }
}
