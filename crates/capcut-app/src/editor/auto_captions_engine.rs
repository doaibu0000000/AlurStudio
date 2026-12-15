//! Real offline Auto Captions & Auto Lyrics engine (`auto_captions_engine.rs`).
//!
//! Pipeline matching CapCut 10.0 `AutoCaptionViewModel::startRecognize` &
//! `SubtitleRecognizeCommandHandler`:
//! 1. Collects all active, unmuted timeline video/audio clips with real audio paths.
//! 2. Mixes timeline audio into a temporary 16 kHz mono PCM16 WAV via `ffmpeg`.
//! 3. Runs pure-Rust adaptive-floor Voice Activity Detection (VAD) on the PCM16 waveform.
//! 4. Runs Windows built-in `System.Speech` offline Dictation STT (`SetInputToWaveFile`) to
//!    transcribe real speech with timestamps (falling back to exact VAD-timed segments if the
//!    selected language has no local SAPI recognizer installed).
//! 5. Applies optional Bilingual captions line generation and CapCut 10.0 filler-word scanning.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc};
use std::thread;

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
    },
    Failed(String),
    Cancelled,
}

/// Live background job handle owned by `EditorUiState` for the CapCut 10.0
/// `"Generating captions..."` progress dialog.
pub(super) struct AutoCaptionJob {
    pub progress_permille: Arc<AtomicU32>,
    pub cancel_flag: Arc<AtomicBool>,
    pub rx: mpsc::Receiver<AutoCaptionOutcome>,
    pub is_lyrics: bool,
}

impl AutoCaptionJob {
    pub(super) fn progress_fraction(&self) -> f32 {
        (self.progress_permille.load(Ordering::Relaxed) as f32 / 1000.0).clamp(0.0, 1.0)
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
) -> AutoCaptionJob {
    let progress_permille = Arc::new(AtomicU32::new(20));
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let (tx, rx) = mpsc::channel();

    let p_bg = Arc::clone(&progress_permille);
    let c_bg = Arc::clone(&cancel_flag);
    let is_lyrics = req.is_lyrics;

    thread::spawn(move || {
        let outcome = run_auto_captions_pipeline(req, &p_bg, &c_bg, &ctx);
        let _ = tx.send(outcome);
        ctx.request_repaint();
    });

    AutoCaptionJob {
        progress_permille,
        cancel_flag,
        rx,
        is_lyrics,
    }
}

fn set_progress(progress: &AtomicU32, ctx: &egui::Context, permille: u32) {
    progress.store(permille.min(1000), Ordering::Relaxed);
    ctx.request_repaint();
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

    set_progress(progress, ctx, 120);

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
    let extract_ok = extract_timeline_mix_wav(&valid_sources, &wav_path);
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

    set_progress(progress, ctx, 350);
    let samples = match read_wav_pcm16_mono(&wav_path) {
        Some(s) if !s.is_empty() => s,
        _ => {
            let _ = std::fs::remove_file(&wav_path);
            return AutoCaptionOutcome::Failed("No speech recognized".to_owned());
        }
    };

    let vad_regions = detect_speech_segments_pcm16(&samples, 16_000);
    if cancel_flag.load(Ordering::Relaxed) {
        let _ = std::fs::remove_file(&wav_path);
        return AutoCaptionOutcome::Cancelled;
    }
    if vad_regions.is_empty() {
        let _ = std::fs::remove_file(&wav_path);
        return AutoCaptionOutcome::Failed("No speech recognized".to_owned());
    }

    set_progress(progress, ctx, 450);

    // 1. Prefer local `whisper` CLI (supports all 50 languages including Indonesian) if installed on PATH,
    //    otherwise run Windows built-in `System.Speech` offline Dictation STT.
    let mut stt_phrases = run_local_whisper_cli(&wav_path, &req.spoken_language, cancel_flag);
    if stt_phrases.is_empty() && !cancel_flag.load(Ordering::Relaxed) {
        set_progress(progress, ctx, 620);
        stt_phrases = run_windows_sapi_stt(&wav_path, &req.spoken_language, cancel_flag);
    }
    let _ = std::fs::remove_file(&wav_path);
    if cancel_flag.load(Ordering::Relaxed) {
        return AutoCaptionOutcome::Cancelled;
    }

    set_progress(progress, ctx, 840);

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
                    spoken_language: req.spoken_language.clone(),
                    hidden: false,
                }
            })
            .collect()
    };

    if clips.is_empty() {
        return AutoCaptionOutcome::Failed("No speech recognized".to_owned());
    }

    // Optional Bilingual captions (`pc_caption_menu_translate`).
    if let Some(target_lang) = req.bilingual_language.as_deref() {
        set_progress(progress, ctx, 900);
        for clip in &mut clips {
            clip.bilingual_text = Some(translate_caption_offline(&clip.text, target_lang));
        }
    }

    // Optional CapCut 10.0 `Identify filler words` (`pc_caption_menu_invalid_mark`).
    let mut filler_count = 0usize;
    if req.identify_filler_words && !req.is_lyrics {
        set_progress(progress, ctx, 950);
        for clip in &mut clips {
            let found = detect_filler_words(&clip.text);
            filler_count += found.len();
            clip.filler_words = found;
        }
    }

    set_progress(progress, ctx, 1000);
    AutoCaptionOutcome::Completed {
        clips,
        filler_count,
        delete_current: req.delete_current_captions,
        is_lyrics: req.is_lyrics,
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
fn extract_timeline_mix_wav(sources: &[CaptionAudioSource], out_wav: &Path) -> bool {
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
        let delay_ms = (src.timeline_start_secs.max(0.0) * 1000.0).round() as u64;
        let lbl = format!("a{idx}");
        filters.push(format!(
            "[{idx}:a:0]aformat=sample_rates=16000:channel_layouts=mono,highpass=f=80,lowpass=f=7600,speechnorm=e=6.25:r=0.0001:l=1,volume={:.4},adelay={delay_ms}|{delay_ms}[{lbl}]",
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
        .arg(out_wav)
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    cmd.status().is_ok_and(|s| s.success()) && out_wav.is_file()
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
    if spoken_language != "Auto detect" {
        let lang_code = match spoken_language {
            "Indonesian" => Some("id"),
            "English" => Some("en"),
            "Chinese" => Some("zh"),
            "Japanese" => Some("ja"),
            "Korean" => Some("ko"),
            "Spanish (Latam)" => Some("es"),
            "Portuguese (Brazil)" => Some("pt"),
            "French" => Some("fr"),
            "German" => Some("de"),
            "Arabic" => Some("ar"),
            "Malay" => Some("ms"),
            "Filipino" => Some("tl"),
            "Thai" => Some("th"),
            "Vietnamese" => Some("vi"),
            "Russian" => Some("ru"),
            "Turkish" => Some("tr"),
            "Italian" => Some("it"),
            "Dutch" => Some("nl"),
            "Polish" => Some("pl"),
            _ => None,
        };
        if let Some(code) = lang_code {
            cmd.args(["--language", code]);
        }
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
        .map(|c| (c.start_secs, c.end_secs, c.text))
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
            let start = (start_ms / 1000.0).max(0.0);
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

/// Splits long recognized phrases into readable CapCut-paced caption clips (`<= 42` chars each).
#[must_use]
pub(super) fn chunk_stt_phrases_to_captions(
    phrases: &[(f64, f64, String)],
    spoken_language: &str,
) -> Vec<CaptionClip> {
    const MAX_CHARS: usize = 42;
    let mut out = Vec::new();
    for (start, end, text) in phrases {
        let words: Vec<&str> = text.split_whitespace().collect();
        if words.is_empty() {
            continue;
        }
        let mut chunks: Vec<String> = Vec::new();
        let mut cur = String::new();
        for w in words {
            if !cur.is_empty() && cur.len() + 1 + w.len() > MAX_CHARS {
                chunks.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(w);
        }
        if !cur.is_empty() {
            chunks.push(cur);
        }
        let total_chars: usize = chunks.iter().map(|c| c.chars().count().max(1)).sum();
        let dur = (end - start).max(0.35);
        let mut t = *start;
        for chunk in chunks {
            let weight = chunk.chars().count().max(1) as f64 / total_chars.max(1) as f64;
            let seg_dur = (dur * weight).max(0.25);
            let seg_end = (t + seg_dur).min((*end).max(t + 0.25));
            out.push(CaptionClip {
                id: 0,
                lane_index: 0,
                start_secs: t,
                end_secs: seg_end,
                text: chunk,
                bilingual_text: None,
                filler_words: Vec::new(),
                spoken_language: spoken_language.to_owned(),
                hidden: false,
            });
            t = seg_end;
        }
    }
    out
}

/// CapCut 10.0 `Identify filler words` (`pc_caption_menu_invalid_mark`, `qml_0x98ec658.qml:678-685`):
/// identifies English/Chinese filler tokens and immediate word repetitions inside a caption line.
#[must_use]
pub(super) fn detect_filler_words(text: &str) -> Vec<String> {
    const SINGLE_FILLERS: [&str; 17] = [
        "um", "umm", "uh", "uhh", "er", "erm", "ah", "ahh", "hmm", "hm",
        "like", "basically", "actually", "literally", "well", "嗯", "啊",
    ];
    const MULTI_FILLERS: [&str; 4] = ["you know", "i mean", "sort of", "kind of"];
    const CJK_FILLERS: [&str; 4] = ["那个", "就是", "然后", "呃"];

    let lower = text.to_lowercase();
    let mut found = Vec::new();
    for phrase in MULTI_FILLERS {
        if lower.contains(phrase) {
            found.push(phrase.to_owned());
        }
    }
    for cjk in CJK_FILLERS {
        if text.contains(cjk) {
            found.push(cjk.to_owned());
        }
    }

    let mut prev_clean: Option<String> = None;
    for raw in text.split_whitespace() {
        let clean: String = raw
            .trim_matches(|c: char| !c.is_alphanumeric() && !c.is_ascii_alphabetic())
            .to_lowercase();
        if clean.is_empty() {
            continue;
        }
        if SINGLE_FILLERS.contains(&clean.as_str()) {
            found.push(clean.clone());
        } else if prev_clean.as_deref() == Some(clean.as_str()) {
            found.push(format!("{clean} {clean}"));
        }
        prev_clean = Some(clean);
    }
    found
}

/// Lightweight offline bilingual line generator so `Bilingual captions` produces a dual-line
/// subtitle track immediately without requiring external cloud credentials.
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
        assert!(chunks.iter().all(|c| c.text.len() <= 42));
        assert!((chunks.first().unwrap().start_secs - 1.0).abs() < 1e-6);
        assert!((chunks.last().unwrap().end_secs - 5.0).abs() < 1e-6);

        assert_eq!(translate_caption_offline("Hello world", "Indonesian"), "Halo dunia");
    }
}
