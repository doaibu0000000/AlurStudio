//! Background Windows SAPI + FFmpeg speech synthesis & preview audition workers for `Text to speech`.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use capcut_core::editor::{ImportedMediaAsset, MediaAssetKind};
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Vec2};
use timeline::{EditorWorkspaceState, TextToSpeechVoiceSpec, TtsGenderFilter, find_tts_voice};

use crate::media_playback::VideoPlaybackEngine;

/// Returns `%LOCALAPPDATA%/AlurStudio/User Data/Cache/TtsAudio`.
pub(super) fn tts_cache_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("AlurStudio")
        .join("User Data")
        .join("Cache")
        .join("TtsAudio")
}

/// Builds FFmpeg `asetrate`/`atempo` pitch-shift filter preserving duration when `pitch_ratio != 1.0`.
#[must_use]
pub(super) fn build_tts_pitch_filter(pitch_ratio: f32) -> Option<String> {
    if !pitch_ratio.is_finite() {
        return None;
    }
    let r = pitch_ratio.clamp(0.70, 1.40);
    if (r - 1.0).abs() <= 0.015 {
        return None;
    }
    let tempo = (1.0 / r).clamp(0.55, 1.85);
    Some(format!("asetrate=44100*{r:.4},aresample=48000,atempo={tempo:.4}"))
}

/// Picks up to 10 words from the active text/caption clip for instant voice preview audition.
#[must_use]
pub(super) fn resolve_audition_sample_text(state: &EditorWorkspaceState, is_text: bool) -> String {
    let raw = if is_text {
        state.selected_text_clip().map(|c| c.text.as_str())
    } else {
        state
            .selected_caption_clip_id
            .and_then(|id| state.caption_clips.iter().find(|c| c.id == id))
            .map(|c| c.text.as_str())
    };
    let clipped: String = raw
        .unwrap_or("")
        .split_whitespace()
        .take(10)
        .collect::<Vec<_>>()
        .join(" ");
    if clipped.is_empty() {
        "Hello, welcome to AlurStudio voice preview.".to_owned()
    } else {
        clipped
    }
}

/// Synchronously synthesizes `text` to `out_path` (48 kHz stereo PCM WAV) via Windows SAPI + FFmpeg.
pub(super) fn synthesize_tts_wav_blocking(
    text: &str,
    out_path: &Path,
    gender: TtsGenderFilter,
    sapi_rate: i8,
    pitch_ratio: f32,
) -> Result<f64, String> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err("Enter text before synthesizing speech".to_owned());
    }
    if let Some(parent) = out_path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create TTS cache folder: {e}"))?;
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis());
    let raw_wav = out_path.with_file_name(format!("tts_raw_{stamp}.wav"));
    let safe_text = trimmed.replace('\'', "''");
    let safe_raw = raw_wav.to_string_lossy().replace('\'', "''");
    let rate = sapi_rate.clamp(-4, 4);
    let gender_hint = match gender {
        TtsGenderFilter::Female => "Female",
        TtsGenderFilter::Male => "Male",
        _ => "",
    };
    let ps = if gender_hint.is_empty() {
        format!(
            "Add-Type -AssemblyName System.Speech; \
             $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
             $s.Rate = {rate}; \
             $s.SetOutputToWaveFile('{safe_raw}'); \
             $s.Speak('{safe_text}'); \
             $s.Dispose()"
        )
    } else {
        format!(
            "Add-Type -AssemblyName System.Speech; \
             $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
             $v = $s.GetInstalledVoices() | Where-Object {{ $_.VoiceInfo.Gender -eq '{gender_hint}' }} | Select-Object -First 1; \
             if ($v) {{ $s.SelectVoice($v.VoiceInfo.Name) }}; \
             $s.Rate = {rate}; \
             $s.SetOutputToWaveFile('{safe_raw}'); \
             $s.Speak('{safe_text}'); \
             $s.Dispose()"
        )
    };
    let ok = media::hidden_command("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &ps])
        .output()
        .is_ok_and(|o| o.status.success() && raw_wav.is_file());
    if !ok {
        return Err("Windows SAPI speech synthesis failed".to_owned());
    }

    let af = build_tts_pitch_filter(pitch_ratio);
    let mut ff = media::hidden_ffmpeg();
    ff.arg("-y").arg("-i").arg(&raw_wav);
    if let Some(ref f) = af {
        ff.arg("-af").arg(f);
    }
    let norm_ok = ff
        .args(["-ar", "48000", "-ac", "2"])
        .arg(out_path)
        .output()
        .is_ok_and(|o| o.status.success() && out_path.is_file());
    let _ = std::fs::remove_file(&raw_wav);

    if !norm_ok {
        return Err("FFmpeg failed normalizing TTS audio".to_owned());
    }
    let (dur, _, _, _) = media::probe_with_ffprobe(out_path);
    Ok(if dur > 0.1 { dur } else { 1.2 })
}

#[derive(Default)]
struct TtsAuditionRuntime {
    generation: u64,
    active_voice_id: Option<String>,
    ready_wav: Option<(u64, String, String, f64)>,
    player: Option<VideoPlaybackEngine>,
}

fn audition_runtime_handle(ctx: &egui::Context) -> Arc<Mutex<TtsAuditionRuntime>> {
    let id = egui::Id::NULL.with("ed_tts_audition_runtime_arc");
    ctx.data(|d| d.get_temp::<Arc<Mutex<TtsAuditionRuntime>>>(id))
        .unwrap_or_else(|| {
            let arc = Arc::new(Mutex::new(TtsAuditionRuntime::default()));
            ctx.data_mut(|d| d.insert_temp(id, arc.clone()));
            arc
        })
}

/// Stops any active voice preview playback and clears active badge state.
pub(super) fn stop_voice_audition(ctx: &egui::Context) {
    let arc = audition_runtime_handle(ctx);
    if let Ok(mut rt) = arc.lock() {
        rt.generation += 1;
        rt.active_voice_id = None;
        rt.ready_wav = None;
        if let Some(mut p) = rt.player.take() {
            p.stop_nonblocking();
        }
    }
}

/// Starts or restarts background voice audition for `voice` with sample `text`.
pub(super) fn start_voice_audition(
    ctx: &egui::Context,
    voice: &TextToSpeechVoiceSpec,
    sample_text: String,
) {
    let arc = audition_runtime_handle(ctx);
    let epoch = {
        let Ok(mut rt) = arc.lock() else {
            return;
        };
        if let Some(mut prev) = rt.player.take() {
            prev.stop_nonblocking();
        }
        rt.generation += 1;
        rt.active_voice_id = Some(voice.id.to_owned());
        rt.ready_wav = None;
        rt.generation
    };

    let mut hasher = DefaultHasher::new();
    voice.id.hash(&mut hasher);
    sample_text.hash(&mut hasher);
    let key = hasher.finish();
    let wav_path = tts_cache_dir().join(format!("preview_{}_{key:x}.wav", voice.id));

    let voice_id = voice.id.to_owned();
    let gender = voice.gender;
    let rate = voice.sapi_rate;
    let pitch = voice.pitch_ratio;
    let ctx_clone = ctx.clone();

    std::thread::spawn(move || {
        let dur_res = if wav_path.is_file() {
            let (d, _, _, _) = media::probe_with_ffprobe(&wav_path);
            if d > 0.1 {
                Ok(d)
            } else {
                synthesize_tts_wav_blocking(&sample_text, &wav_path, gender, rate, pitch)
            }
        } else {
            synthesize_tts_wav_blocking(&sample_text, &wav_path, gender, rate, pitch)
        };
        if let Ok(dur) = dur_res {
            let path_str = wav_path.to_string_lossy().replace('\\', "/");
            if let Ok(mut rt) = arc.lock() {
                if rt.generation == epoch {
                    rt.ready_wav = Some((epoch, voice_id, path_str, dur));
                }
            }
        } else if let Ok(mut rt) = arc.lock() {
            if rt.generation == epoch {
                rt.active_voice_id = None;
            }
        }
        ctx_clone.request_repaint();
    });
}

/// Polls preview playback state, starting `VideoPlaybackEngine` when WAV synthesis finishes
/// and clearing the badge when audio finishes playing. Returns actively auditioning voice ID.
pub(super) fn poll_voice_audition(ctx: &egui::Context) -> Option<String> {
    let arc = audition_runtime_handle(ctx);
    let Ok(mut rt) = arc.lock() else {
        return None;
    };
    if let Some((epoch, vid, path, dur)) = rt.ready_wav.take() {
        if rt.generation == epoch {
            if let Some(mut prev) = rt.player.take() {
                prev.stop_nonblocking();
            }
            let asset = ImportedMediaAsset {
                id: epoch,
                path,
                file_name: format!("preview_{vid}.wav"),
                kind: MediaAssetKind::Audio,
                duration_secs: dur,
                width: 0,
                height: 0,
                fps: 30.0,
                created_at_unix_ms: 0,
            };
            rt.player = Some(VideoPlaybackEngine::start(&asset, 0.0, (16, 16), ctx.clone()));
            rt.active_voice_id = Some(vid);
        }
    }
    let finished = rt.player.as_ref().is_some_and(|p| p.poll().finished);
    if finished {
        if let Some(mut p) = rt.player.take() {
            p.stop_nonblocking();
        }
        rt.active_voice_id = None;
    }
    rt.active_voice_id.clone()
}

/// Paints an animated 3-bar cyan equalizer indicator inside a voice card thumbnail while playing.
pub(super) fn paint_audition_equalizer(
    painter: &egui::Painter,
    thumb_r: Rect,
    now_secs: f64,
    accent: Color32,
) {
    painter.rect_filled(
        thumb_r,
        CornerRadius::same(6),
        Color32::from_rgba_unmultiplied(12, 16, 20, 175),
    );
    let cx = thumb_r.center().x;
    let bot_y = thumb_r.max.y - 9.0;
    for idx in 0..3 {
        let phase = now_secs * 9.0 + (idx as f64) * 1.4;
        let h = 6.0 + ((phase.sin() * 0.5 + 0.5) as f32) * 12.0;
        let bx = cx + ((idx as f32) - 1.0) * 6.0 - 1.5;
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(bx, bot_y - h), Vec2::new(3.0, h)),
            CornerRadius::same(1),
            accent,
        );
    }
}

/// Resolves synthesis voice tuning for either a built-in voice ID or custom voice ID.
#[must_use]
pub(super) fn resolve_tts_profile(
    state: &EditorWorkspaceState,
    is_text: bool,
) -> Option<(String, TtsGenderFilter, i8, f32)> {
    let style = if is_text {
        state
            .selected_text_clip()
            .map(|c| c.effective_style(&state.caption_style))?
    } else {
        &state.caption_style
    };
    if let Some(vid) = style.tts_voice_id.as_deref() {
        let v = find_tts_voice(vid)?;
        return Some((v.name.to_owned(), v.gender, v.sapi_rate, v.pitch_ratio));
    }
    if let Some(cid) = style.tts_custom_voice_id.as_deref() {
        let label = state
            .custom_tts_voices
            .iter()
            .find(|cv| cv.id == cid)
            .map_or_else(|| "Custom voice".to_owned(), |cv| cv.name.clone());
        return Some((label, TtsGenderFilter::All, 0, 1.0));
    }
    None
}

pub(super) struct TtsGenerateOutcome {
    pub clip_id: u64,
    pub is_text: bool,
    pub voice_label: String,
    pub start_secs: f64,
    pub wav_path: Option<String>,
    pub file_name: String,
    pub duration_secs: f64,
    pub waveform_peaks: Vec<f32>,
    pub error: Option<String>,
}

#[derive(Default)]
struct TtsGenerateJobState {
    in_flight: bool,
    finished: Option<TtsGenerateOutcome>,
}

fn tts_generate_job_handle(ctx: &egui::Context) -> Arc<Mutex<TtsGenerateJobState>> {
    let id = egui::Id::NULL.with("ed_tts_generate_speech_job_arc");
    ctx.data(|d| d.get_temp::<Arc<Mutex<TtsGenerateJobState>>>(id))
        .unwrap_or_else(|| {
            let arc = Arc::new(Mutex::new(TtsGenerateJobState::default()));
            ctx.data_mut(|d| d.insert_temp(id, arc.clone()));
            arc
        })
}

/// Returns `true` when non-blocking speech WAV synthesis is currently running.
pub(super) fn is_generate_tts_in_flight(ctx: &egui::Context) -> bool {
    let arc = tts_generate_job_handle(ctx);
    arc.lock().map_or(false, |guard| guard.in_flight)
}

/// Resolves target text/caption `(clip_id, start_secs, spoken_text)` for `Generate speech`.
fn resolve_generate_target(state: &EditorWorkspaceState, is_text: bool) -> Option<(u64, f64, String)> {
    if is_text {
        let clip = state.selected_text_clip()?;
        return Some((clip.id, clip.start_secs, clip.text.trim().to_owned()));
    }
    if let Some(cid) = state.selected_caption_clip_id {
        if let Some(clip) = state.caption_clips.iter().find(|c| c.id == cid && !c.is_text_overlay()) {
            return Some((clip.id, clip.start_secs, clip.text.trim().to_owned()));
        }
    }
    state
        .caption_clips
        .iter()
        .find(|c| !c.is_text_overlay())
        .map(|clip| (clip.id, clip.start_secs, clip.text.trim().to_owned()))
}

/// Spawns non-blocking Windows SAPI + FFmpeg speech generation for the active text/caption clip.
pub(super) fn start_generate_tts_speech(
    ctx: &egui::Context,
    state: &EditorWorkspaceState,
    ui_state: &mut super::EditorUiState,
    is_text: bool,
    now: f64,
) {
    let Some((voice_label, gender, rate, pitch)) = resolve_tts_profile(state, is_text) else {
        ui_state.show_toast("Select a voice before generating speech", now);
        return;
    };
    let Some((clip_id, start_secs, spoken_text)) = resolve_generate_target(state, is_text) else {
        ui_state.show_toast("Select a text or caption clip first", now);
        return;
    };
    if spoken_text.is_empty() {
        ui_state.show_toast("Enter text before generating speech", now);
        return;
    }

    let arc = tts_generate_job_handle(ctx);
    {
        let Ok(mut guard) = arc.lock() else {
            return;
        };
        if guard.in_flight {
            return;
        }
        guard.in_flight = true;
        guard.finished = None;
    }

    stop_voice_audition(ctx);
    ui_state.show_toast(format!("Generating speech ({voice_label})..."), now);
    let ctx_clone = ctx.clone();

    std::thread::spawn(move || {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let file_name = format!("tts_{clip_id}_{stamp}.wav");
        let out_path = tts_cache_dir().join(&file_name);
        let outcome = match synthesize_tts_wav_blocking(&spoken_text, &out_path, gender, rate, pitch) {
            Ok(dur) => {
                let peaks = audio::extract_audio_waveform_peaks(&out_path);
                TtsGenerateOutcome {
                    clip_id,
                    is_text,
                    voice_label,
                    start_secs,
                    wav_path: Some(out_path.to_string_lossy().replace('\\', "/")),
                    file_name,
                    duration_secs: dur,
                    waveform_peaks: peaks,
                    error: None,
                }
            }
            Err(err) => TtsGenerateOutcome {
                clip_id,
                is_text,
                voice_label,
                start_secs,
                wav_path: None,
                file_name,
                duration_secs: 0.0,
                waveform_peaks: Vec::new(),
                error: Some(err),
            },
        };
        if let Ok(mut guard) = arc.lock() {
            guard.in_flight = false;
            guard.finished = Some(outcome);
        }
        ctx_clone.request_repaint();
    });
}

/// Polls completed `Generate speech` synthesis and inserts the WAV + waveform onto Audio Track.
pub(super) fn poll_generate_tts_speech(
    ctx: &egui::Context,
    state: &mut EditorWorkspaceState,
    ui_state: &mut super::EditorUiState,
    now: f64,
) -> bool {
    let arc = tts_generate_job_handle(ctx);
    let (in_flight, done) = {
        let Ok(mut guard) = arc.lock() else {
            return false;
        };
        (guard.in_flight, guard.finished.take())
    };
    if let Some(res) = done {
        if let Some(err) = res.error {
            ui_state.show_toast(err, now);
        } else if let Some(path) = res.wav_path {
            let was_empty = state.timeline_clips.is_empty();
            let prev_cap_sel = if !state.selected_caption_clip_ids.is_empty() {
                state.selected_caption_clip_ids.clone()
            } else {
                state.selected_caption_clip_id.into_iter().collect()
            };
            let ts = media::local_time_hms();
            if let Some((vo_mid, vo_cid)) = state.add_recorded_voiceover(
                path,
                res.file_name,
                res.duration_secs,
                res.start_secs,
                ts,
            ) {
                if was_empty {
                    let (vp_w, left_m) = ui_state.timeline_viewport_metrics();
                    state.zoom_for_first_clip_in_empty_timeline(vp_w, left_m);
                    ui_state.timeline_scroll_x = 0.0;
                }
                if !res.waveform_peaks.is_empty() {
                    ui_state.media_waveforms.insert(vo_mid, res.waveform_peaks);
                }
                if res.is_text {
                    if let Some(clip) = state.caption_clips.iter_mut().find(|c| c.id == res.clip_id) {
                        let st = clip
                            .text_style
                            .get_or_insert_with(::timeline::CaptionClip::default_text_style);
                        st.tts_audio_clip_id = Some(vo_cid);
                    }
                } else {
                    state.caption_style.tts_audio_clip_id = Some(vo_cid);
                }
                if !prev_cap_sel.is_empty() {
                    state.set_caption_clip_selection(prev_cap_sel);
                }
                super::sync_track_live_audio(state, ui_state);
                ui_state.reset_player_cache();
                ui_state.show_toast(
                    format!("Speech added to timeline ({})", res.voice_label),
                    now,
                );
            }
        }
    }
    in_flight
}
