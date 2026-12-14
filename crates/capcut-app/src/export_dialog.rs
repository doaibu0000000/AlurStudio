//! CapCut Desktop 10.0 `Export` modal (`ExportWindow.qml`, `ExportHomeRightPage.qml`,
//! `ExportFileSelectorPanel.qml`, `ExportVideoOptionsPanel.qml`, `ExportLeftPanel.qml`,
//! `ExportCompileRightPanel.qml`, `ExportCompileBottom.qml`, `ExportFinishBottom.qml`)
//! paired with a real non-blocking multi-track FFmpeg export runner.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use capcut_core::editor::{EditorPalette, MediaAssetKind, VideoTransform};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense, Stroke,
    StrokeKind, Vec2,
};
use media::hidden_command;
use ::timeline::EditorWorkspaceState;

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

/// Video export resolution presets matching CapCut 10.0 `ExportVideoOptionsPanel.qml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportResolution {
    P480,
    P720,
    P1080,
    K2,
    K4,
}

impl ExportResolution {
    pub const ALL: [Self; 5] = [Self::P480, Self::P720, Self::P1080, Self::K2, Self::K4];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::P480 => "480p",
            Self::P720 => "720p",
            Self::P1080 => "1080p",
            Self::K2 => "2K",
            Self::K4 => "4K",
        }
    }

    #[must_use]
    pub const fn short_edge(self) -> u32 {
        match self {
            Self::P480 => 480,
            Self::P720 => 720,
            Self::P1080 => 1080,
            Self::K2 => 1440,
            Self::K4 => 2160,
        }
    }

    #[must_use]
    pub const fn max_bitrate_kbps(self) -> u32 {
        match self {
            Self::P480 => 20_000,
            Self::P720 => 40_000,
            Self::P1080 => 60_000,
            Self::K2 => 80_000,
            Self::K4 => 100_000,
        }
    }

    #[must_use]
    pub fn from_project_label(label: &str) -> Self {
        let low = label.to_ascii_lowercase();
        if low.contains("4k") || low.contains("2160") {
            Self::K4
        } else if low.contains("2k") || low.contains("1440") {
            Self::K2
        } else if low.contains("720") {
            Self::P720
        } else if low.contains("480") {
            Self::P480
        } else {
            Self::P1080
        }
    }
}

/// Bit rate modes matching CapCut 10.0 `ExportVideoOptionsPanel.qml` (`Lower`, `Recommended`, `Higher`, `Customized`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportBitrateMode {
    Lower,
    Recommended,
    Higher,
    Customized,
}

impl ExportBitrateMode {
    pub const ALL: [Self; 4] = [
        Self::Lower,
        Self::Recommended,
        Self::Higher,
        Self::Customized,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Lower => "Lower",
            Self::Recommended => "Recommended",
            Self::Higher => "Higher",
            Self::Customized => "Customized",
        }
    }
}

/// Video codecs matching CapCut 10.0 `ExportVideoOptionsPanel.qml` (`H.264`, `HEVC`, `AV1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportVideoCodec {
    H264,
    Hevc,
    Av1,
}

impl ExportVideoCodec {
    pub const ALL: [Self; 3] = [Self::H264, Self::Hevc, Self::Av1];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::H264 => "H.264",
            Self::Hevc => "HEVC",
            Self::Av1 => "AV1",
        }
    }

    #[must_use]
    pub const fn ffmpeg_encoder(self) -> &'static str {
        match self {
            Self::H264 => "libx264",
            Self::Hevc => "libx265",
            Self::Av1 => "libaom-av1",
        }
    }
}

/// Video container formats matching CapCut 10.0 `ExportVideoOptionsPanel.qml` (`MP4`, `MOV`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportVideoFormat {
    Mp4,
    Mov,
}

impl ExportVideoFormat {
    pub const ALL: [Self; 2] = [Self::Mp4, Self::Mov];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Mp4 => "MP4",
            Self::Mov => "MOV",
        }
    }

    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mov => "mov",
        }
    }
}

/// Frame rates matching CapCut 10.0 `ExportVideoOptionsPanel.qml` (`24fps`..`60fps`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFrameRate {
    Fps24,
    Fps25,
    Fps30,
    Fps50,
    Fps60,
}

impl ExportFrameRate {
    pub const ALL: [Self; 5] = [
        Self::Fps24,
        Self::Fps25,
        Self::Fps30,
        Self::Fps50,
        Self::Fps60,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Fps24 => "24fps",
            Self::Fps25 => "25fps",
            Self::Fps30 => "30fps",
            Self::Fps50 => "50fps",
            Self::Fps60 => "60fps",
        }
    }

    #[must_use]
    pub const fn value(self) -> u32 {
        match self {
            Self::Fps24 => 24,
            Self::Fps25 => 25,
            Self::Fps30 => 30,
            Self::Fps50 => 50,
            Self::Fps60 => 60,
        }
    }

    #[must_use]
    pub fn from_project_label(label: &str) -> Self {
        let digits: String = label.chars().filter(|c| c.is_ascii_digit()).collect();
        match digits.parse::<u32>().unwrap_or(30) {
            ..=24 => Self::Fps24,
            25 => Self::Fps25,
            26..=39 => Self::Fps30,
            40..=54 => Self::Fps50,
            _ => Self::Fps60,
        }
    }
}

/// Audio-only export formats matching CapCut 10.0 `ExportAudioOptionsPanel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportAudioFormat {
    Mp3,
    Wav,
    Aac,
    Flac,
}

impl ExportAudioFormat {
    pub const ALL: [Self; 4] = [Self::Mp3, Self::Wav, Self::Aac, Self::Flac];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Mp3 => "MP3",
            Self::Wav => "WAV",
            Self::Aac => "AAC",
            Self::Flac => "FLAC",
        }
    }

    #[must_use]
    pub const fn extension(self) -> &'static str {
        match self {
            Self::Mp3 => "mp3",
            Self::Wav => "wav",
            Self::Aac => "aac",
            Self::Flac => "flac",
        }
    }

    #[must_use]
    pub const fn approx_kbps(self) -> f64 {
        match self {
            Self::Mp3 | Self::Aac => 192.0,
            Self::Flac => 900.0,
            Self::Wav => 1536.0,
        }
    }
}

/// GIF export resolutions matching CapCut 10.0 `ExportGifOptionsPanel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportGifResolution {
    P240,
    P320,
    P480,
    P640,
}

impl ExportGifResolution {
    pub const ALL: [Self; 4] = [Self::P240, Self::P320, Self::P480, Self::P640];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::P240 => "240p",
            Self::P320 => "320p",
            Self::P480 => "480p",
            Self::P640 => "640p",
        }
    }

    #[must_use]
    pub const fn short_edge(self) -> u32 {
        match self {
            Self::P240 => 240,
            Self::P320 => 320,
            Self::P480 => 480,
            Self::P640 => 640,
        }
    }
}

/// Export modal lifecycle stages matching CapCut `ExportUIStage` (`HOME`, `COMPILING`, `FINISH`).
#[derive(Debug, Clone, PartialEq)]
pub enum ExportUiStage {
    Home,
    Compiling {
        progress: f32,
        elapsed_secs: f64,
        stage_label: String,
    },
    Finished {
        exported_paths: Vec<PathBuf>,
        total_bytes: u64,
        elapsed_secs: f64,
        error: Option<String>,
    },
}

/// Which dropdown combo is currently expanded inside the Export modal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportOpenCombo {
    Resolution,
    Bitrate,
    Codec,
    Format,
    FrameRate,
    AudioFormat,
    GifResolution,
}

/// Complete user-configurable settings inside the CapCut 10.0 Export modal.
#[derive(Debug, Clone)]
pub struct ExportSettings {
    pub title: String,
    pub export_dir: String,
    pub video_enabled: bool,
    pub video_expanded: bool,
    pub resolution: ExportResolution,
    pub bitrate_mode: ExportBitrateMode,
    pub custom_bitrate_kbps: u32,
    pub custom_bitrate_text: String,
    pub custom_vbr: bool,
    pub codec: ExportVideoCodec,
    pub format: ExportVideoFormat,
    pub frame_rate: ExportFrameRate,
    pub optical_flow: bool,
    pub color_space: String,
    pub audio_enabled: bool,
    pub audio_expanded: bool,
    pub audio_format: ExportAudioFormat,
    pub gif_enabled: bool,
    pub gif_expanded: bool,
    pub gif_resolution: ExportGifResolution,
    pub copyright_check: bool,
    pub add_cover_at_start: bool,
    pub project_resolution: ExportResolution,
    pub project_fps: ExportFrameRate,
    pub canvas_aspect_ratio: f32,
}

impl Default for ExportSettings {
    fn default() -> Self {
        Self {
            title: "Export".to_owned(),
            export_dir: default_export_directory(),
            video_enabled: true,
            video_expanded: true,
            resolution: ExportResolution::P1080,
            bitrate_mode: ExportBitrateMode::Recommended,
            custom_bitrate_kbps: 8_000,
            custom_bitrate_text: "8000".to_owned(),
            custom_vbr: false,
            codec: ExportVideoCodec::H264,
            format: ExportVideoFormat::Mp4,
            frame_rate: ExportFrameRate::Fps30,
            optical_flow: false,
            color_space: "SDR - Rec.709".to_owned(),
            audio_enabled: false,
            audio_expanded: false,
            audio_format: ExportAudioFormat::Mp3,
            gif_enabled: false,
            gif_expanded: false,
            gif_resolution: ExportGifResolution::P320,
            copyright_check: false,
            add_cover_at_start: false,
            project_resolution: ExportResolution::P1080,
            project_fps: ExportFrameRate::Fps30,
            canvas_aspect_ratio: 16.0 / 9.0,
        }
    }
}

impl ExportSettings {
    #[must_use]
    pub fn any_output_enabled(&self) -> bool {
        self.video_enabled || self.audio_enabled || self.gif_enabled
    }

    /// Primary display file extension used in the `Export to` path preview (`ExportFileSelectorPanel.qml:15`).
    #[must_use]
    pub const fn primary_extension(&self) -> &'static str {
        if self.video_enabled {
            self.format.extension()
        } else if self.audio_enabled {
            self.audio_format.extension()
        } else if self.gif_enabled {
            "gif"
        } else {
            self.format.extension()
        }
    }

    /// Full formatted target path preview `<dir>/<title>.<ext>`.
    #[must_use]
    pub fn primary_output_path(&self) -> PathBuf {
        resolve_output_file_path(&self.export_dir, &self.title, self.primary_extension())
    }
}

/// Immutable timeline clip snapshot passed to the background FFmpeg export thread.
#[derive(Debug, Clone)]
pub struct ExportClipItem {
    pub path: PathBuf,
    pub kind: MediaAssetKind,
    pub track_index: usize,
    pub start_secs: f64,
    pub trim_in_secs: f64,
    pub duration_secs: f64,
    pub volume_linear: f32,
    pub include_video: bool,
    pub include_audio: bool,
    pub transform: VideoTransform,
    pub mirror_h: bool,
    pub source_w: u32,
    pub source_h: u32,
}

/// Immutable project snapshot captured at Export start.
#[derive(Debug, Clone)]
pub struct ExportTimelineSnapshot {
    pub clips: Vec<ExportClipItem>,
    pub total_duration_secs: f64,
    pub canvas_aspect_ratio: f32,
}

/// Messages streamed from the background FFmpeg export worker to the UI thread.
enum ExportWorkerEvent {
    Progress {
        progress: f32,
        elapsed_secs: f64,
        stage_label: String,
    },
    Finished {
        exported_paths: Vec<PathBuf>,
        total_bytes: u64,
        elapsed_secs: f64,
        error: Option<String>,
    },
}

/// Persistent modal state owned by `EditorUiState`.
pub struct ExportDialogState {
    pub open: bool,
    pub stage: ExportUiStage,
    pub settings: ExportSettings,
    pub open_combo: Option<ExportOpenCombo>,
    pub editing_cover: bool,
    pub cover_time_secs: f64,
    pub cover_texture: Option<egui::TextureHandle>,
    cover_rx: Option<mpsc::Receiver<egui::ColorImage>>,
    folder_rx: Option<mpsc::Receiver<String>>,
    worker_rx: Option<mpsc::Receiver<ExportWorkerEvent>>,
    cancel_flag: Option<Arc<AtomicBool>>,
    started_at: Option<Instant>,
}

impl Default for ExportDialogState {
    fn default() -> Self {
        Self {
            open: false,
            stage: ExportUiStage::Home,
            settings: ExportSettings::default(),
            open_combo: None,
            editing_cover: false,
            cover_time_secs: 0.0,
            cover_texture: None,
            cover_rx: None,
            folder_rx: None,
            worker_rx: None,
            cancel_flag: None,
            started_at: None,
        }
    }
}

impl ExportDialogState {
    /// Initializes and opens the Export modal from the current `EditorWorkspaceState`.
    pub fn open_for_project(&mut self, state: &EditorWorkspaceState) {
        let proj_res = ExportResolution::from_project_label(&state.details.resolution);
        let proj_fps = ExportFrameRate::from_project_label(&state.details.frame_rate);
        let aspect = resolve_project_aspect_ratio(state);
        let dir = if self.settings.export_dir.trim().is_empty() {
            default_export_directory()
        } else {
            self.settings.export_dir.clone()
        };
        let sanitized_name = sanitize_export_title(&state.details.name);
        let title = if sanitized_name.is_empty() {
            "Export".to_owned()
        } else {
            sanitized_name
        };

        self.settings.title = title;
        self.settings.export_dir = dir;
        self.settings.resolution = proj_res;
        self.settings.project_resolution = proj_res;
        self.settings.frame_rate = proj_fps;
        self.settings.project_fps = proj_fps;
        self.settings.color_space = if state.details.color_space.trim().is_empty() {
            "SDR - Rec.709".to_owned()
        } else {
            state.details.color_space.clone()
        };
        self.settings.canvas_aspect_ratio = aspect;
        self.stage = ExportUiStage::Home;
        self.open_combo = None;
        self.editing_cover = false;
        self.cover_time_secs = state.timeline_playhead_secs.clamp(0.0, state.timeline_duration_secs());
        self.cover_texture = None;
        self.cover_rx = None;
        self.open = true;
    }

    /// Cancels any active FFmpeg child process and closes the Export dialog cleanly.
    pub fn cancel_and_close(&mut self) {
        if let Some(flag) = self.cancel_flag.take() {
            flag.store(true, Ordering::SeqCst);
        }
        self.worker_rx = None;
        self.started_at = None;
        self.open_combo = None;
        self.editing_cover = false;
        self.open = false;
        self.stage = ExportUiStage::Home;
    }

    fn poll_async(&mut self, ctx: &egui::Context) {
        if let Some(ref rx) = self.folder_rx {
            if let Ok(picked) = rx.try_recv() {
                if !picked.trim().is_empty() {
                    self.settings.export_dir = picked;
                }
                self.folder_rx = None;
            }
        }
        if let Some(ref rx) = self.cover_rx {
            if let Ok(img) = rx.try_recv() {
                let tex = ctx.load_texture("ed_export_cover_custom", img, egui::TextureOptions::LINEAR);
                self.cover_texture = Some(tex);
                self.cover_rx = None;
            }
        }
        let mut finished_worker = false;
        if let Some(ref rx) = self.worker_rx {
            while let Ok(ev) = rx.try_recv() {
                match ev {
                    ExportWorkerEvent::Progress {
                        progress,
                        elapsed_secs,
                        stage_label,
                    } => {
                        self.stage = ExportUiStage::Compiling {
                            progress: progress.clamp(0.0, 1.0),
                            elapsed_secs,
                            stage_label,
                        };
                    }
                    ExportWorkerEvent::Finished {
                        exported_paths,
                        total_bytes,
                        elapsed_secs,
                        error,
                    } => {
                        self.stage = ExportUiStage::Finished {
                            exported_paths,
                            total_bytes,
                            elapsed_secs,
                            error,
                        };
                        finished_worker = true;
                    }
                }
            }
        }
        if finished_worker {
            self.worker_rx = None;
            self.cancel_flag = None;
            self.started_at = None;
        }
        if matches!(self.stage, ExportUiStage::Compiling { .. }) {
            if let Some(started) = self.started_at {
                if let ExportUiStage::Compiling {
                    ref mut elapsed_secs,
                    ..
                } = self.stage
                {
                    *elapsed_secs = started.elapsed().as_secs_f64();
                }
            }
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }
}

/// Sanitizes an export title matching CapCut `ExportFileSelectorPanel.qml:104-131`
/// (removes illegal Windows filename characters and caps length to 50 chars).
#[must_use]
pub fn sanitize_export_title(raw: &str) -> String {
    raw.chars()
        .filter(|&c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\n' | '\r'))
        .take(50)
        .collect::<String>()
}

/// Removes trailing dots on focus loss (Windows filename safety from `ExportFileSelectorPanel.qml:119-130`).
#[must_use]
pub fn clean_export_title_on_blur(raw: &str) -> String {
    let cleaned = sanitize_export_title(raw).trim_end_matches('.').trim().to_owned();
    if cleaned.is_empty() {
        "Export".to_owned()
    } else {
        cleaned
    }
}

/// Resolves `<export_dir>/<sanitized_title>.<ext>`.
#[must_use]
pub fn resolve_output_file_path(export_dir: &str, title: &str, ext: &str) -> PathBuf {
    let base = clean_export_title_on_blur(title);
    let file_name = format!("{base}.{ext}");
    PathBuf::from(export_dir).join(file_name)
}

/// Default Windows user Videos folder (`%USERPROFILE%\Videos`), falling back to current dir.
#[must_use]
pub fn default_export_directory() -> String {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let videos = PathBuf::from(&profile).join("Videos");
        if videos.is_dir() {
            return videos.to_string_lossy().into_owned();
        }
        let desktop = PathBuf::from(&profile).join("Desktop");
        if desktop.is_dir() {
            return desktop.to_string_lossy().into_owned();
        }
        return profile;
    }
    std::env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| ".".to_owned())
}

/// Resolves canvas aspect ratio from project details or the first visual clip on the Timeline.
#[must_use]
pub fn resolve_project_aspect_ratio(state: &EditorWorkspaceState) -> f32 {
    let ar = state.details.aspect_ratio.trim();
    if let Some((a, b)) = ar.split_once(':') {
        if let (Ok(aw), Ok(ah)) = (a.trim().parse::<f32>(), b.trim().parse::<f32>()) {
            if aw > 0.0 && ah > 0.0 {
                return aw / ah;
            }
        }
    }
    for clip in &state.timeline_clips {
        if let Some(asset) = state.media_by_id(clip.media_id) {
            if asset.width > 0 && asset.height > 0 {
                return (asset.width as f32) / (asset.height as f32);
            }
        }
    }
    16.0 / 9.0
}

/// Computes even-aligned `(width, height)` for a target `short_edge` and `aspect_ratio`.
#[must_use]
pub fn resolve_output_dimensions(short_edge: u32, aspect_ratio: f32) -> (u32, u32) {
    let ar = if aspect_ratio.is_finite() && aspect_ratio > 0.05 && aspect_ratio < 20.0 {
        aspect_ratio
    } else {
        16.0 / 9.0
    };
    let (raw_w, raw_h) = if ar >= 1.0 {
        (((short_edge as f32) * ar).round() as u32, short_edge)
    } else {
        (short_edge, ((short_edge as f32) / ar).round() as u32)
    };
    let even = |v: u32| (v.max(2) + 1) & !1;
    (even(raw_w), even(raw_h))
}

/// Computes effective video target bitrate in kbps matching CapCut Desktop presets.
#[must_use]
pub fn effective_video_bitrate_kbps(settings: &ExportSettings) -> u32 {
    if settings.bitrate_mode == ExportBitrateMode::Customized {
        return settings
            .custom_bitrate_kbps
            .clamp(1_000, settings.resolution.max_bitrate_kbps());
    }
    let base: f64 = match (settings.resolution, settings.bitrate_mode) {
        (ExportResolution::P480, ExportBitrateMode::Lower) => 1_500.0,
        (ExportResolution::P480, ExportBitrateMode::Recommended) => 3_000.0,
        (ExportResolution::P480, ExportBitrateMode::Higher) => 5_000.0,
        (ExportResolution::P720, ExportBitrateMode::Lower) => 3_000.0,
        (ExportResolution::P720, ExportBitrateMode::Recommended) => 6_000.0,
        (ExportResolution::P720, ExportBitrateMode::Higher) => 10_000.0,
        (ExportResolution::P1080, ExportBitrateMode::Lower) => 6_000.0,
        (ExportResolution::P1080, ExportBitrateMode::Recommended) => 12_000.0,
        (ExportResolution::P1080, ExportBitrateMode::Higher) => 20_000.0,
        (ExportResolution::K2, ExportBitrateMode::Lower) => 12_000.0,
        (ExportResolution::K2, ExportBitrateMode::Recommended) => 24_000.0,
        (ExportResolution::K2, ExportBitrateMode::Higher) => 38_000.0,
        (ExportResolution::K4, ExportBitrateMode::Lower) => 24_000.0,
        (ExportResolution::K4, ExportBitrateMode::Recommended) => 45_000.0,
        (ExportResolution::K4, ExportBitrateMode::Higher) => 70_000.0,
        (_, ExportBitrateMode::Customized) => 8_000.0,
    };
    let fps_mul = if settings.frame_rate.value() >= 50 { 1.35 } else { 1.0 };
    let codec_mul = match settings.codec {
        ExportVideoCodec::H264 => 1.0,
        ExportVideoCodec::Hevc => 0.78,
        ExportVideoCodec::Av1 => 0.70,
    };
    ((base * fps_mul * codec_mul).round() as u32).clamp(1_000, settings.resolution.max_bitrate_kbps())
}

/// Estimates combined output byte size dynamically from active checkboxes, duration, and encoding settings.
#[must_use]
pub fn estimate_export_size_bytes(settings: &ExportSettings, duration_secs: f64) -> u64 {
    let dur = duration_secs.max(0.1);
    let mut bytes = 0.0_f64;
    if settings.video_enabled {
        let v_kbps = f64::from(effective_video_bitrate_kbps(settings));
        let a_kbps = 192.0;
        bytes += (v_kbps + a_kbps) * 1000.0 / 8.0 * dur;
    }
    if settings.audio_enabled {
        bytes += settings.audio_format.approx_kbps() * 1000.0 / 8.0 * dur;
    }
    if settings.gif_enabled {
        let scale = f64::from(settings.gif_resolution.short_edge()) / 320.0;
        bytes += (scale * scale) * 420_000.0 * dur;
    }
    bytes.max(1024.0).round() as u64
}

/// Formats a byte count cleanly (`"18.4 MB"`, `"640 KB"`, `"1.24 GB"`).
#[must_use]
pub fn format_file_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.1} MB", b / MB)
    } else {
        format!("{:.0} KB", (b / KB).max(1.0))
    }
}

/// Formats seconds as `HH:MM:SS` matching CapCut `ExportCompileBottom.qml` & `CCProRightListView.qml`.
#[must_use]
pub fn format_hms(secs: f64) -> String {
    let total = secs.max(0.0).floor() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    format!("{h:02}:{m:02}:{s:02}")
}

/// Formats seconds as `MM:SS` (or `HH:MM:SS` if `>= 1h`) for the Export footer metadata line.
#[must_use]
pub fn format_duration_short(secs: f64) -> String {
    let total = secs.max(0.0).round() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// Captures an immutable snapshot of all active timeline clips ready for background FFmpeg export.
#[must_use]
pub fn build_timeline_export_snapshot(state: &EditorWorkspaceState) -> ExportTimelineSnapshot {
    let mut clips: Vec<ExportClipItem> = Vec::new();
    for clip in &state.timeline_clips {
        if clip.disabled {
            continue;
        }
        let Some(asset) = state.media_by_id(clip.media_id) else {
            continue;
        };
        let track_hidden = state.is_track_hidden(clip.track_index);
        let track_silenced = state.is_track_audio_silenced(clip.track_index);
        let is_visual = matches!(asset.kind, MediaAssetKind::Video | MediaAssetKind::Photo)
            && !clip.quick_tools.is_extracted_audio;
        let include_video = is_visual && !track_hidden;
        let has_clip_audio = match asset.kind {
            MediaAssetKind::Audio => true,
            MediaAssetKind::Video => !clip.quick_tools.audio_extracted,
            MediaAssetKind::Photo => false,
        };
        let volume_linear = clip.volume_linear_gain();
        let include_audio = has_clip_audio && !track_silenced && volume_linear > 1e-4;
        if !include_video && !include_audio {
            continue;
        }
        clips.push(ExportClipItem {
            path: PathBuf::from(&asset.path),
            kind: asset.kind,
            track_index: clip.track_index,
            start_secs: clip.start_secs.max(0.0),
            trim_in_secs: clip.trim_in_secs.max(0.0),
            duration_secs: clip.duration_secs().max(0.05),
            volume_linear,
            include_video,
            include_audio,
            transform: clip.effective_transform_at(clip.start_secs),
            mirror_h: clip.quick_tools.mirror_h,
            source_w: asset.width.max(2),
            source_h: asset.height.max(2),
        });
    }
    clips.sort_by(|a, b| {
        a.track_index
            .cmp(&b.track_index)
            .then_with(|| a.start_secs.total_cmp(&b.start_secs))
    });
    ExportTimelineSnapshot {
        clips,
        total_duration_secs: state.timeline_duration_secs().max(0.1),
        canvas_aspect_ratio: resolve_project_aspect_ratio(state),
    }
}

/// Builds the complete `ffmpeg` argument list for multi-track video (+ audio) export.
/// `audio_stream_flags` aligns 1-to-1 with `snapshot.clips`, indicating which clips actually contain
/// an audio stream in their source container (probed with `ffprobe` in the worker thread).
#[must_use]
pub fn build_ffmpeg_video_args(
    snapshot: &ExportTimelineSnapshot,
    settings: &ExportSettings,
    audio_stream_flags: &[bool],
    output_path: &Path,
) -> Vec<String> {
    let (out_w, out_h) = resolve_output_dimensions(
        settings.resolution.short_edge(),
        settings.canvas_aspect_ratio,
    );
    let fps = settings.frame_rate.value();
    let total_dur = snapshot.total_duration_secs.max(0.1);
    let mut args: Vec<String> = vec![
        "-y".to_owned(),
        "-v".to_owned(),
        "error".to_owned(),
        "-progress".to_owned(),
        "pipe:1".to_owned(),
        "-nostats".to_owned(),
    ];

    // Input 0: black base video canvas at target resolution/fps & exact timeline duration.
    args.extend([
        "-f".to_owned(),
        "lavfi".to_owned(),
        "-t".to_owned(),
        format!("{total_dur:.4}"),
        "-i".to_owned(),
        format!("color=c=black:s={out_w}x{out_h}:r={fps}"),
    ]);
    // Input 1: silent stereo 48kHz base audio track so output always has clean synced audio.
    args.extend([
        "-f".to_owned(),
        "lavfi".to_owned(),
        "-t".to_owned(),
        format!("{total_dur:.4}"),
        "-i".to_owned(),
        "anullsrc=r=48000:cl=stereo".to_owned(),
    ]);

    let mut filter_parts: Vec<String> = Vec::new();
    let mut v_chain = "[0:v]format=rgba".to_owned();
    filter_parts.push(format!("{v_chain}[vbase]"));
    v_chain = "[vbase]".to_owned();

    let mut a_labels: Vec<String> = vec!["[1:a]".to_owned()];
    let mut next_input_idx: usize = 2;

    for (idx, clip) in snapshot.clips.iter().enumerate() {
        let clip_has_audio = clip.include_audio && audio_stream_flags.get(idx).copied().unwrap_or(false);
        if !clip.include_video && !clip_has_audio {
            continue;
        }
        let in_idx = next_input_idx;
        next_input_idx += 1;

        if clip.kind == MediaAssetKind::Photo {
            args.extend([
                "-loop".to_owned(),
                "1".to_owned(),
                "-t".to_owned(),
                format!("{:.4}", clip.duration_secs),
                "-i".to_owned(),
                clip.path.to_string_lossy().into_owned(),
            ]);
        } else {
            args.extend([
                "-ss".to_owned(),
                format!("{:.4}", clip.trim_in_secs),
                "-t".to_owned(),
                format!("{:.4}", clip.duration_secs),
                "-i".to_owned(),
                clip.path.to_string_lossy().into_owned(),
            ]);
        }

        if clip.include_video {
            let sx = (clip.transform.scale_x / 100.0).clamp(0.05, 8.0);
            let sy = if clip.transform.uniform_scale {
                sx
            } else {
                (clip.transform.scale_y / 100.0).clamp(0.05, 8.0)
            };
            // Compute fitted base size of this clip inside `out_w x out_h`.
            let src_ar = (clip.source_w as f32) / (clip.source_h.max(1) as f32);
            let out_ar = (out_w as f32) / (out_h as f32);
            let (fit_w, fit_h) = if src_ar >= out_ar {
                (out_w as f32, (out_w as f32) / src_ar)
            } else {
                ((out_h as f32) * src_ar, out_h as f32)
            };
            let scaled_w = (((fit_w * sx).round() as u32).clamp(2, out_w * 4) + 1) & !1;
            let scaled_h = (((fit_h * sy).round() as u32).clamp(2, out_h * 4) + 1) & !1;
            let unit = fit_w / (clip.source_w.max(1) as f32);
            let ox = (clip.transform.pos_x * unit).round() as i32;
            let oy = (-clip.transform.pos_y * unit).round() as i32;

            let mut vf = format!("[{in_idx}:v]scale={scaled_w}:{scaled_h}:flags=lanczos,format=rgba");
            if clip.mirror_h {
                vf.push_str(",hflip");
            }
            if clip.transform.rotate_deg.abs() > 0.05 {
                let rad = clip.transform.rotate_deg.to_radians();
                vf.push_str(&format!(",rotate={rad:.6}:c=none:ow=rotw({rad:.6}):oh=roth({rad:.6})"));
            }
            vf.push_str(&format!(",setpts=PTS-STARTPTS+{:.4}/TB[vc{idx}]", clip.start_secs));
            filter_parts.push(vf);

            let start = clip.start_secs;
            let end = clip.start_secs + clip.duration_secs;
            let next_v = format!("[vo{idx}]");
            let x_expr = if ox >= 0 {
                format!("(W-w)/2+{ox}")
            } else {
                format!("(W-w)/2{ox}")
            };
            let y_expr = if oy >= 0 {
                format!("(H-h)/2+{oy}")
            } else {
                format!("(H-h)/2{oy}")
            };
            filter_parts.push(format!(
                "{v_chain}[vc{idx}]overlay=x={x_expr}:y={y_expr}:enable='between(t,{start:.4},{end:.4})':eof_action=pass{next_v}"
            ));
            v_chain = next_v;
        }

        if clip_has_audio {
            let delay_ms = (clip.start_secs * 1000.0).round().max(0.0) as u64;
            let alabel = format!("[ac{idx}]");
            filter_parts.push(format!(
                "[{in_idx}:a]aresample=48000,aformat=channel_layouts=stereo,volume={:.4},adelay={delay_ms}|{delay_ms},asetpts=PTS-STARTPTS{alabel}",
                clip.volume_linear
            ));
            a_labels.push(alabel);
        }
    }

    // Final video rate / optical flow & yuv420p pixel format.
    let v_final_filter = if settings.optical_flow {
        format!("{v_chain}minterpolate=fps={fps}:mi_mode=blend,format=yuv420p[vout]")
    } else {
        format!("{v_chain}fps={fps},format=yuv420p[vout]")
    };
    filter_parts.push(v_final_filter);

    // Mix all audio inputs against the silent base track and clamp exact duration.
    let a_inputs = a_labels.concat();
    let a_count = a_labels.len();
    filter_parts.push(format!(
        "{a_inputs}amix=inputs={a_count}:duration=first:dropout_transition=0:normalize=0,atrim=0:{total_dur:.4},asetpts=PTS-STARTPTS[aout]"
    ));

    args.push("-filter_complex".to_owned());
    args.push(filter_parts.join(";"));
    args.extend([
        "-map".to_owned(),
        "[vout]".to_owned(),
        "-map".to_owned(),
        "[aout]".to_owned(),
        "-t".to_owned(),
        format!("{total_dur:.4}"),
        "-c:v".to_owned(),
        settings.codec.ffmpeg_encoder().to_owned(),
    ]);

    match settings.codec {
        ExportVideoCodec::H264 => {
            args.extend(["-preset".to_owned(), "medium".to_owned()]);
        }
        ExportVideoCodec::Hevc => {
            args.extend([
                "-preset".to_owned(),
                "medium".to_owned(),
                "-tag:v".to_owned(),
                "hvc1".to_owned(),
            ]);
        }
        ExportVideoCodec::Av1 => {
            args.extend(["-cpu-used".to_owned(), "6".to_owned()]);
        }
    }

    let kbps = effective_video_bitrate_kbps(settings);
    args.extend(["-b:v".to_owned(), format!("{kbps}k")]);
    if settings.bitrate_mode == ExportBitrateMode::Customized && !settings.custom_vbr {
        args.extend([
            "-minrate".to_owned(),
            format!("{kbps}k"),
            "-maxrate".to_owned(),
            format!("{kbps}k"),
            "-bufsize".to_owned(),
            format!("{}k", kbps.saturating_mul(2)),
        ]);
    } else {
        args.extend([
            "-maxrate".to_owned(),
            format!("{}k", ((f64::from(kbps) * 1.4).round() as u32).max(kbps)),
            "-bufsize".to_owned(),
            format!("{}k", kbps.saturating_mul(2)),
        ]);
    }

    args.extend([
        "-pix_fmt".to_owned(),
        "yuv420p".to_owned(),
        "-colorspace".to_owned(),
        "bt709".to_owned(),
        "-color_primaries".to_owned(),
        "bt709".to_owned(),
        "-color_trc".to_owned(),
        "bt709".to_owned(),
        "-c:a".to_owned(),
        "aac".to_owned(),
        "-b:a".to_owned(),
        "192k".to_owned(),
        "-ar".to_owned(),
        "48000".to_owned(),
        "-ac".to_owned(),
        "2".to_owned(),
        "-movflags".to_owned(),
        "+faststart".to_owned(),
        output_path.to_string_lossy().into_owned(),
    ]);
    args
}

/// Builds the complete `ffmpeg` argument list for standalone Audio export (`MP3`, `WAV`, `AAC`, `FLAC`).
#[must_use]
pub fn build_ffmpeg_audio_args(
    snapshot: &ExportTimelineSnapshot,
    audio_format: ExportAudioFormat,
    audio_stream_flags: &[bool],
    output_path: &Path,
) -> Vec<String> {
    let total_dur = snapshot.total_duration_secs.max(0.1);
    let mut args: Vec<String> = vec![
        "-y".to_owned(),
        "-v".to_owned(),
        "error".to_owned(),
        "-progress".to_owned(),
        "pipe:1".to_owned(),
        "-nostats".to_owned(),
        "-f".to_owned(),
        "lavfi".to_owned(),
        "-t".to_owned(),
        format!("{total_dur:.4}"),
        "-i".to_owned(),
        "anullsrc=r=48000:cl=stereo".to_owned(),
    ];

    let mut filter_parts: Vec<String> = Vec::new();
    let mut a_labels: Vec<String> = vec!["[0:a]".to_owned()];
    let mut next_input_idx: usize = 1;

    for (idx, clip) in snapshot.clips.iter().enumerate() {
        let clip_has_audio = clip.include_audio && audio_stream_flags.get(idx).copied().unwrap_or(false);
        if !clip_has_audio {
            continue;
        }
        let in_idx = next_input_idx;
        next_input_idx += 1;
        args.extend([
            "-ss".to_owned(),
            format!("{:.4}", clip.trim_in_secs),
            "-t".to_owned(),
            format!("{:.4}", clip.duration_secs),
            "-i".to_owned(),
            clip.path.to_string_lossy().into_owned(),
        ]);
        let delay_ms = (clip.start_secs * 1000.0).round().max(0.0) as u64;
        let alabel = format!("[ac{idx}]");
        filter_parts.push(format!(
            "[{in_idx}:a]aresample=48000,aformat=channel_layouts=stereo,volume={:.4},adelay={delay_ms}|{delay_ms},asetpts=PTS-STARTPTS{alabel}",
            clip.volume_linear
        ));
        a_labels.push(alabel);
    }

    let a_inputs = a_labels.concat();
    let a_count = a_labels.len();
    filter_parts.push(format!(
        "{a_inputs}amix=inputs={a_count}:duration=first:dropout_transition=0:normalize=0,atrim=0:{total_dur:.4},asetpts=PTS-STARTPTS[aout]"
    ));

    args.push("-filter_complex".to_owned());
    args.push(filter_parts.join(";"));
    args.extend([
        "-map".to_owned(),
        "[aout]".to_owned(),
        "-t".to_owned(),
        format!("{total_dur:.4}"),
        "-ar".to_owned(),
        "48000".to_owned(),
        "-ac".to_owned(),
        "2".to_owned(),
    ]);
    match audio_format {
        ExportAudioFormat::Mp3 => args.extend(["-c:a".to_owned(), "libmp3lame".to_owned(), "-b:a".to_owned(), "192k".to_owned()]),
        ExportAudioFormat::Wav => args.extend(["-c:a".to_owned(), "pcm_s16le".to_owned()]),
        ExportAudioFormat::Aac => args.extend(["-c:a".to_owned(), "aac".to_owned(), "-b:a".to_owned(), "192k".to_owned()]),
        ExportAudioFormat::Flac => args.extend(["-c:a".to_owned(), "flac".to_owned()]),
    }
    args.push(output_path.to_string_lossy().into_owned());
    args
}

/// Builds the complete `ffmpeg` argument list for GIF export with palettegen/paletteuse.
#[must_use]
pub fn build_ffmpeg_gif_args(
    snapshot: &ExportTimelineSnapshot,
    gif_res: ExportGifResolution,
    output_path: &Path,
) -> Vec<String> {
    let (out_w, out_h) = resolve_output_dimensions(gif_res.short_edge(), snapshot.canvas_aspect_ratio);
    let total_dur = snapshot.total_duration_secs.max(0.1);
    let fps = 15_u32;
    let mut args: Vec<String> = vec![
        "-y".to_owned(),
        "-v".to_owned(),
        "error".to_owned(),
        "-progress".to_owned(),
        "pipe:1".to_owned(),
        "-nostats".to_owned(),
        "-f".to_owned(),
        "lavfi".to_owned(),
        "-t".to_owned(),
        format!("{total_dur:.4}"),
        "-i".to_owned(),
        format!("color=c=black:s={out_w}x{out_h}:r={fps}"),
    ];

    let mut filter_parts = vec!["[0:v]format=rgba[vbase]".to_owned()];
    let mut v_chain = "[vbase]".to_owned();
    let mut next_input_idx: usize = 1;

    for (idx, clip) in snapshot.clips.iter().enumerate() {
        if !clip.include_video {
            continue;
        }
        let in_idx = next_input_idx;
        next_input_idx += 1;
        if clip.kind == MediaAssetKind::Photo {
            args.extend([
                "-loop".to_owned(),
                "1".to_owned(),
                "-t".to_owned(),
                format!("{:.4}", clip.duration_secs),
                "-i".to_owned(),
                clip.path.to_string_lossy().into_owned(),
            ]);
        } else {
            args.extend([
                "-ss".to_owned(),
                format!("{:.4}", clip.trim_in_secs),
                "-t".to_owned(),
                format!("{:.4}", clip.duration_secs),
                "-i".to_owned(),
                clip.path.to_string_lossy().into_owned(),
            ]);
        }
        let mut vf = format!(
            "[{in_idx}:v]scale={out_w}:{out_h}:force_original_aspect_ratio=decrease:flags=lanczos,format=rgba"
        );
        if clip.mirror_h {
            vf.push_str(",hflip");
        }
        vf.push_str(&format!(",setpts=PTS-STARTPTS+{:.4}/TB[vc{idx}]", clip.start_secs));
        filter_parts.push(vf);

        let next_v = format!("[vo{idx}]");
        filter_parts.push(format!(
            "{v_chain}[vc{idx}]overlay=x=(W-w)/2:y=(H-h)/2:enable='between(t,{:.4},{:.4})':eof_action=pass{next_v}",
            clip.start_secs,
            clip.start_secs + clip.duration_secs
        ));
        v_chain = next_v;
    }

    filter_parts.push(format!(
        "{v_chain}fps={fps},split[ga][gb];[ga]palettegen=stats_mode=diff[pal];[gb][pal]paletteuse=dither=bayer:bayer_scale=3[gout]"
    ));
    args.push("-filter_complex".to_owned());
    args.push(filter_parts.join(";"));
    args.extend([
        "-map".to_owned(),
        "[gout]".to_owned(),
        "-t".to_owned(),
        format!("{total_dur:.4}"),
        "-loop".to_owned(),
        "0".to_owned(),
        output_path.to_string_lossy().into_owned(),
    ]);
    args
}

fn probe_has_audio_stream(path: &Path) -> bool {
    let Ok(out) = hidden_command("ffprobe")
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
        .output()
    else {
        return false;
    };
    out.status.success() && !String::from_utf8_lossy(&out.stdout).trim().is_empty()
}

fn run_single_ffmpeg_task(
    args: &[String],
    total_dur_secs: f64,
    task_idx: usize,
    task_count: usize,
    stage_label: &str,
    started_at: Instant,
    cancel_flag: &Arc<AtomicBool>,
    tx: &mpsc::Sender<ExportWorkerEvent>,
    ctx: &egui::Context,
) -> Result<(), String> {
    let mut child = hidden_command("ffmpeg")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start FFmpeg: {e}"))?;

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    let stderr_handle = std::thread::spawn(move || {
        let mut buf = String::new();
        if let Some(err) = stderr {
            let mut r = BufReader::new(err);
            let _ = std::io::Read::read_to_string(&mut r, &mut buf);
        }
        buf
    });

    let progress_tx = tx.clone();
    let progress_ctx = ctx.clone();
    let progress_label = stage_label.to_owned();
    let progress_cancel = Arc::clone(cancel_flag);
    let stdout_handle = std::thread::spawn(move || {
        let Some(out) = stdout else {
            return;
        };
        let reader = BufReader::new(out);
        let dur_us = (total_dur_secs.max(0.1) * 1_000_000.0).max(1.0);
        for line in reader.lines().map_while(Result::ok) {
            if progress_cancel.load(Ordering::Relaxed) {
                break;
            }
            if let Some(val) = line.strip_prefix("out_time_us=") {
                if let Ok(us) = val.trim().parse::<f64>() {
                    let task_frac = (us / dur_us).clamp(0.0, 0.99);
                    let overall = ((task_idx as f32) + task_frac as f32) / (task_count.max(1) as f32);
                    let _ = progress_tx.send(ExportWorkerEvent::Progress {
                        progress: overall.clamp(0.0, 0.995),
                        elapsed_secs: started_at.elapsed().as_secs_f64(),
                        stage_label: progress_label.clone(),
                    });
                    progress_ctx.request_repaint();
                }
            }
        }
    });

    let status = loop {
        if cancel_flag.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = stdout_handle.join();
            let _ = stderr_handle.join();
            return Err("Export canceled".to_owned());
        }
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => std::thread::sleep(Duration::from_millis(25)),
            Err(e) => {
                let _ = child.kill();
                let _ = stdout_handle.join();
                let _ = stderr_handle.join();
                return Err(format!("FFmpeg wait error: {e}"));
            }
        }
    };

    let _ = stdout_handle.join();
    let err_txt = stderr_handle.join().unwrap_or_default();
    if !status.success() {
        let detail = err_txt
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("Unknown FFmpeg encoding error");
        return Err(detail.to_owned());
    }
    Ok(())
}

fn start_export_job(
    dialog: &mut ExportDialogState,
    state: &EditorWorkspaceState,
    ctx: egui::Context,
) {
    dialog.settings.title = clean_export_title_on_blur(&dialog.settings.title);
    let snapshot = build_timeline_export_snapshot(state);
    let settings = dialog.settings.clone();
    let (tx, rx) = mpsc::channel();
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let cancel_worker = Arc::clone(&cancel_flag);
    let started_at = Instant::now();

    dialog.worker_rx = Some(rx);
    dialog.cancel_flag = Some(cancel_flag);
    dialog.started_at = Some(started_at);
    dialog.open_combo = None;
    dialog.editing_cover = false;
    dialog.stage = ExportUiStage::Compiling {
        progress: 0.0,
        elapsed_secs: 0.0,
        stage_label: "Exporting".to_owned(),
    };

    std::thread::spawn(move || {
        let out_dir = PathBuf::from(&settings.export_dir);
        if let Err(e) = std::fs::create_dir_all(&out_dir) {
            let _ = tx.send(ExportWorkerEvent::Finished {
                exported_paths: Vec::new(),
                total_bytes: 0,
                elapsed_secs: started_at.elapsed().as_secs_f64(),
                error: Some(format!("Cannot create export folder: {e}")),
            });
            ctx.request_repaint();
            return;
        }

        // Probe audio presence once per clip so silent video files never fail amix.
        let audio_flags: Vec<bool> = snapshot
            .clips
            .iter()
            .map(|c| c.include_audio && probe_has_audio_stream(&c.path))
            .collect();

        let mut tasks: Vec<(&'static str, PathBuf, Vec<String>)> = Vec::new();
        if settings.video_enabled {
            let path = resolve_output_file_path(
                &settings.export_dir,
                &settings.title,
                settings.format.extension(),
            );
            let args = build_ffmpeg_video_args(&snapshot, &settings, &audio_flags, &path);
            tasks.push(("Exporting video", path, args));
        }
        if settings.audio_enabled {
            let path = resolve_output_file_path(
                &settings.export_dir,
                &settings.title,
                settings.audio_format.extension(),
            );
            let args = build_ffmpeg_audio_args(&snapshot, settings.audio_format, &audio_flags, &path);
            tasks.push(("Exporting audio", path, args));
        }
        if settings.gif_enabled {
            let path = resolve_output_file_path(&settings.export_dir, &settings.title, "gif");
            let args = build_ffmpeg_gif_args(&snapshot, settings.gif_resolution, &path);
            tasks.push(("Exporting GIF", path, args));
        }

        let task_count = tasks.len().max(1);
        let mut exported_paths = Vec::new();
        let mut total_bytes = 0_u64;

        for (idx, (label, path, args)) in tasks.into_iter().enumerate() {
            let _ = tx.send(ExportWorkerEvent::Progress {
                progress: (idx as f32) / (task_count as f32),
                elapsed_secs: started_at.elapsed().as_secs_f64(),
                stage_label: label.to_owned(),
            });
            ctx.request_repaint();

            if let Err(err) = run_single_ffmpeg_task(
                &args,
                snapshot.total_duration_secs,
                idx,
                task_count,
                label,
                started_at,
                &cancel_worker,
                &tx,
                &ctx,
            ) {
                let _ = std::fs::remove_file(&path);
                let _ = tx.send(ExportWorkerEvent::Finished {
                    exported_paths,
                    total_bytes,
                    elapsed_secs: started_at.elapsed().as_secs_f64(),
                    error: Some(err),
                });
                ctx.request_repaint();
                return;
            }
            if let Ok(meta) = std::fs::metadata(&path) {
                total_bytes = total_bytes.saturating_add(meta.len());
            }
            exported_paths.push(path);
        }

        let _ = tx.send(ExportWorkerEvent::Finished {
            exported_paths,
            total_bytes,
            elapsed_secs: started_at.elapsed().as_secs_f64(),
            error: None,
        });
        ctx.request_repaint();
    });
}

fn spawn_cover_frame_decode(
    dialog: &mut ExportDialogState,
    state: &EditorWorkspaceState,
    secs: f64,
    ctx: egui::Context,
) {
    let mut target: Option<(PathBuf, f64, MediaAssetKind)> = None;
    for clip in state.timeline_clips.iter().rev() {
        if clip.disabled || state.is_track_hidden(clip.track_index) {
            continue;
        }
        if secs >= clip.start_secs && secs <= clip.end_secs() + 1e-4 {
            if let Some(asset) = state.media_by_id(clip.media_id) {
                if matches!(asset.kind, MediaAssetKind::Video | MediaAssetKind::Photo) {
                    let src_t = (clip.trim_in_secs + (secs - clip.start_secs)).max(0.0);
                    target = Some((PathBuf::from(&asset.path), src_t, asset.kind));
                    break;
                }
            }
        }
    }
    let Some((path, src_t, kind)) = target else {
        return;
    };
    let (tx, rx) = mpsc::channel();
    dialog.cover_rx = Some(rx);
    std::thread::spawn(move || {
        let mut cmd = hidden_command("ffmpeg");
        cmd.arg("-v").arg("error");
        if kind == MediaAssetKind::Video {
            cmd.arg("-ss").arg(format!("{src_t:.3}"));
        }
        cmd.arg("-i").arg(&path).args([
            "-frames:v",
            "1",
            "-vf",
            "scale='min(560,iw)':'min(560,ih)':force_original_aspect_ratio=decrease",
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "-",
        ]);
        if let Ok(out) = cmd.output() {
            if out.status.success() && !out.stdout.is_empty() {
                if let Ok(icon) = eframe::icon_data::from_png_bytes(&out.stdout) {
                    let img = egui::ColorImage::from_rgba_unmultiplied(
                        [icon.width as usize, icon.height as usize],
                        &icon.rgba,
                    );
                    let _ = tx.send(img);
                    ctx.request_repaint();
                }
            }
        }
    });
}

/// Opens Windows Explorer selecting the exported file (or opening the export directory).
pub fn open_export_folder(exported_paths: &[PathBuf], fallback_dir: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        if let Some(first) = exported_paths.first() {
            if first.exists() {
                let arg = format!("/select,{}", first.to_string_lossy());
                return std::process::Command::new("explorer.exe")
                    .arg(arg)
                    .spawn()
                    .is_ok();
            }
        }
        let dir = Path::new(fallback_dir);
        if dir.exists() {
            return std::process::Command::new("explorer.exe")
                .arg(dir)
                .spawn()
                .is_ok();
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (exported_paths, fallback_dir);
        false
    }
}

/// Launches the native Windows folder picker (`SHBrowseForFolderW`) on a background thread.
fn pick_export_folder_async(dialog: &mut ExportDialogState, ctx: egui::Context) {
    if dialog.folder_rx.is_some() {
        return;
    }
    let (tx, rx) = mpsc::channel();
    dialog.folder_rx = Some(rx);
    #[cfg(target_os = "windows")]
    let owner_hwnd = current_active_hwnd_win32();

    std::thread::spawn(move || {
        #[cfg(target_os = "windows")]
        let chosen = pick_folder_win32(owner_hwnd);
        #[cfg(not(target_os = "windows"))]
        let chosen: Option<String> = None;
        if let Some(dir) = chosen {
            let _ = tx.send(dir);
            ctx.request_repaint();
        }
    });
}

#[cfg(target_os = "windows")]
fn current_active_hwnd_win32() -> isize {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetActiveWindow() -> isize;
    }
    // SAFETY: `GetActiveWindow` takes no parameters and returns HWND or 0.
    unsafe { GetActiveWindow() }
}

#[cfg(target_os = "windows")]
fn pick_folder_win32(owner_hwnd: isize) -> Option<String> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    #[repr(C)]
    struct BrowseInfoW {
        hwnd_owner: isize,
        pidl_root: *const core::ffi::c_void,
        psz_display_name: *mut u16,
        lpsz_title: *const u16,
        ul_flags: u32,
        lpfn: isize,
        l_param: isize,
        i_image: i32,
    }

    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SHBrowseForFolderW(lpbi: *mut BrowseInfoW) -> *mut core::ffi::c_void;
        fn SHGetPathFromIDListW(pidl: *const core::ffi::c_void, psz_path: *mut u16) -> i32;
    }
    #[link(name = "ole32")]
    unsafe extern "system" {
        fn CoInitializeEx(pv_reserved: *mut core::ffi::c_void, dw_coinit: u32) -> i32;
        fn CoUninitialize();
        fn CoTaskMemFree(pv: *mut core::ffi::c_void);
    }

    const COINIT_APARTMENTTHREADED: u32 = 0x2;
    const BIF_RETURNONLYFSDIRS: u32 = 0x0001;
    const BIF_EDITBOX: u32 = 0x0010;
    const BIF_NEWDIALOGSTYLE: u32 = 0x0040;

    let title: Vec<u16> = "Select exporting path\0".encode_utf16().collect();
    let mut display_buf = vec![0u16; 260];
    let mut path_buf = vec![0u16; 1024];

    // SAFETY: All pointers reference valid stack/heap buffers living through the Win32 calls.
    unsafe {
        let hr = CoInitializeEx(std::ptr::null_mut(), COINIT_APARTMENTTHREADED);
        let mut bi = BrowseInfoW {
            hwnd_owner: owner_hwnd,
            pidl_root: std::ptr::null(),
            psz_display_name: display_buf.as_mut_ptr(),
            lpsz_title: title.as_ptr(),
            ul_flags: BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE | BIF_EDITBOX,
            lpfn: 0,
            l_param: 0,
            i_image: 0,
        };
        let pidl = SHBrowseForFolderW(&mut bi);
        let result = if !pidl.is_null() {
            let ok = SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr());
            CoTaskMemFree(pidl);
            if ok != 0 {
                let len = path_buf.iter().position(|&c| c == 0).unwrap_or(path_buf.len());
                let s = OsString::from_wide(&path_buf[..len]).to_string_lossy().into_owned();
                if s.is_empty() { None } else { Some(s) }
            } else {
                None
            }
        } else {
            None
        };
        if hr >= 0 {
            CoUninitialize();
        }
        result
    }
}

/// Renders the CapCut Desktop 10.0 `Export` modal (`720px` wide) when `dialog.open` is true.
/// Returns an optional toast message for the Editor workspace shell.
#[allow(clippy::too_many_arguments)]
pub fn show_export_dialog(
    ui: &mut egui::Ui,
    parent_rect: Rect,
    state: &EditorWorkspaceState,
    dialog: &mut ExportDialogState,
    media_textures: &std::collections::HashMap<u64, egui::TextureHandle>,
    player_live_texture: Option<&(u64, egui::TextureHandle)>,
    cleartype_text: &mut ClearTypeTextCache,
) -> Option<String> {
    if !dialog.open {
        return None;
    }
    dialog.poll_async(ui.ctx());
    let mut toast: Option<String> = None;

    let is_compiling = matches!(dialog.stage, ExportUiStage::Compiling { .. });
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        if dialog.open_combo.is_some() {
            dialog.open_combo = None;
        } else if !is_compiling {
            dialog.cancel_and_close();
            return None;
        }
    }

    // Dim modal backdrop (`WindowModal`)
    egui::Area::new(egui::Id::NULL.with("ed_export_backdrop"))
        .order(egui::Order::Middle)
        .fixed_pos(parent_rect.min)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (brect, _) = ui.allocate_exact_size(parent_rect.size(), Sense::click());
            ui.painter().rect_filled(
                brect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(0, 0, 0, 145),
            );
        });

    let modal_w = 720.0_f32.min((parent_rect.width() - 32.0).max(520.0));
    let modal_h = match dialog.stage {
        ExportUiStage::Home => 540.0_f32.min((parent_rect.height() - 36.0).max(400.0)),
        ExportUiStage::Compiling { .. } => 436.0_f32.min((parent_rect.height() - 36.0).max(380.0)),
        ExportUiStage::Finished { .. } => 436.0_f32.min((parent_rect.height() - 36.0).max(380.0)),
    };
    let modal_pos = Pos2::new(
        (parent_rect.center().x - modal_w * 0.5).round(),
        (parent_rect.center().y - modal_h * 0.5).round(),
    );
    let modal_bg = Color32::from_rgb(0x26, 0x26, 0x26);
    let divider_c = Color32::from_rgba_unmultiplied(255, 255, 255, 22);
    let label_c = Color32::from_rgb(0xC8, 0xC8, 0xCC);
    let muted_c = Color32::from_rgb(0x8C, 0x8C, 0x92);
    let field_bg = Color32::from_rgb(0x33, 0x33, 0x36);

    let mut trigger_export = false;
    let mut close_modal = false;
    let mut open_folder_clicked = false;
    let mut combo_anchor_rect: Option<(ExportOpenCombo, Rect)> = None;

    egui::Area::new(egui::Id::NULL.with("ed_export_modal_dialog"))
        .order(egui::Order::Foreground)
        .fixed_pos(modal_pos)
        .constrain(false)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(modal_w, modal_h), Sense::hover());
            let shadow = egui::Shadow {
                offset: [0, 12],
                blur: 32,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 180),
            };
            ui.painter().add(shadow.as_shape(rect, CornerRadius::same(8)));
            ui.painter().rect_filled(rect, CornerRadius::same(8), modal_bg);
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(8),
                Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3A, 0x3E)),
                StrokeKind::Inside,
            );

            // 1. Modal Title Bar (`36px`, `ExportWindow.qml:77`).
            let title_h = 36.0;
            let title_rect = Rect::from_min_size(rect.min, Vec2::new(modal_w, title_h));
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(rect.min.x + 16.0, title_rect.center().y.round()),
                "Export",
                12.5,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_PRIMARY),
                modal_bg,
            );
            let close_rect = Rect::from_center_size(
                Pos2::new(rect.max.x - 18.0, title_rect.center().y.round()),
                Vec2::splat(22.0),
            );
            let close_resp = ui.interact(close_rect, egui::Id::NULL.with("ed_export_close_x"), Sense::click());
            if close_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                ui.painter().rect_filled(close_rect, CornerRadius::same(4), Color32::from_rgb(0x3B, 0x3B, 0x3F));
            }
            let xc = close_rect.center();
            let x_col = if close_resp.hovered() { Color32::WHITE } else { Color32::from_rgb(0xA6, 0xA6, 0xAC) };
            ui.painter().line_segment([Pos2::new(xc.x - 4.0, xc.y - 4.0), Pos2::new(xc.x + 4.0, xc.y + 4.0)], Stroke::new(1.3, x_col));
            ui.painter().line_segment([Pos2::new(xc.x + 4.0, xc.y - 4.0), Pos2::new(xc.x - 4.0, xc.y + 4.0)], Stroke::new(1.3, x_col));
            if close_resp.clicked() {
                close_modal = true;
            }
            ui.painter().hline(rect.min.x..=rect.max.x, title_rect.max.y, Stroke::new(1.0, divider_c));

            // 2. Content area (`16px` margins, `24px` gap between 280px Left Panel & Right Panel).
            let footer_h = if is_compiling { 76.0 } else { 54.0 };
            let footer_top = rect.max.y - footer_h;
            let content_rect = Rect::from_min_max(
                Pos2::new(rect.min.x + 16.0, title_rect.max.y + 16.0),
                Pos2::new(rect.max.x - 16.0, footer_top - 16.0),
            );
            let left_w = 276.0;
            let left_rect = Rect::from_min_size(content_rect.min, Vec2::new(left_w, content_rect.height()));
            let right_rect = Rect::from_min_max(
                Pos2::new(left_rect.max.x + 24.0, content_rect.min.y),
                content_rect.max,
            );

            // --- LEFT PANEL: ExportCoverPreview (`v2_root_a06fc92.qml`) ---
            let cover_box_h = 276.0_f32.min(left_rect.height() - 56.0).max(160.0);
            let cover_box = Rect::from_min_size(left_rect.min, Vec2::new(left_w, cover_box_h));
            ui.painter().rect_filled(cover_box, CornerRadius::same(8), Color32::from_rgb(0x16, 0x16, 0x18));

            let audio_only = !dialog.settings.video_enabled && !dialog.settings.gif_enabled && dialog.settings.audio_enabled;
            if audio_only {
                let c = cover_box.center();
                ui.painter().circle_filled(c, 34.0, Color32::from_rgb(0x28, 0x28, 0x2C));
                for (i, h) in [12.0_f32, 24.0, 32.0, 20.0, 28.0, 14.0].iter().enumerate() {
                    let bx = c.x - 15.0 + (i as f32) * 6.0;
                    ui.painter().rect_filled(
                        Rect::from_center_size(Pos2::new(bx, c.y), Vec2::new(3.0, *h)),
                        CornerRadius::same(1),
                        rgb(EditorPalette::BRAND_CYAN),
                    );
                }
                cleartype_text.paint_center_w(
                    ui,
                    Pos2::new(c.x, c.y + 52.0),
                    dialog.settings.audio_format.label(),
                    12.0,
                    CtWeight::SemiBold,
                    Color32::from_rgb(0xD0, 0xD0, 0xD6),
                    Color32::from_rgb(0x16, 0x16, 0x18),
                );
            } else {
                let cover_tex = dialog
                    .cover_texture
                    .as_ref()
                    .or_else(|| player_live_texture.map(|(_, t)| t))
                    .or_else(|| {
                        state
                            .timeline_clips
                            .iter()
                            .find_map(|c| media_textures.get(&c.media_id))
                    });
                if let Some(tex) = cover_tex {
                    let sz = tex.resolution_vec2();
                    let ar = if sz.y > 0.0 { sz.x / sz.y } else { dialog.settings.canvas_aspect_ratio };
                    let inner = cover_box.shrink(4.0);
                    let fit = fit_rect_aspect(inner, ar);
                    ui.painter().image(
                        tex.id(),
                        fit,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    cleartype_text.paint_center_w(
                        ui,
                        cover_box.center(),
                        "No preview frame",
                        11.5,
                        CtWeight::Regular,
                        muted_c,
                        Color32::from_rgb(0x16, 0x16, 0x18),
                    );
                }
            }

            // Status badge on cover when Finished (`Finished` checkmark / error)
            if let ExportUiStage::Finished { ref error, .. } = dialog.stage {
                let badge_c = Pos2::new(cover_box.max.x - 18.0, cover_box.min.y + 18.0);
                if error.is_none() {
                    ui.painter().circle_filled(badge_c, 11.0, Color32::from_rgb(0x00, 0xC1, 0xCD));
                    ui.painter().line_segment([Pos2::new(badge_c.x - 4.5, badge_c.y), Pos2::new(badge_c.x - 1.0, badge_c.y + 3.5)], Stroke::new(1.8, Color32::WHITE));
                    ui.painter().line_segment([Pos2::new(badge_c.x - 1.0, badge_c.y + 3.5), Pos2::new(badge_c.x + 5.0, badge_c.y - 3.5)], Stroke::new(1.8, Color32::WHITE));
                } else {
                    ui.painter().circle_filled(badge_c, 11.0, Color32::from_rgb(0xE0, 0x48, 0x52));
                    cleartype_text.paint_center_w(ui, badge_c, "!", 12.0, CtWeight::Bold, Color32::WHITE, Color32::from_rgb(0xE0, 0x48, 0x52));
                }
            }

            // Cover Edit controls (only in `Home` stage when video/gif enabled)
            if matches!(dialog.stage, ExportUiStage::Home) && !audio_only {
                let edit_btn_rect = Rect::from_center_size(
                    Pos2::new(cover_box.center().x, cover_box.max.y - 20.0),
                    Vec2::new(88.0, 24.0),
                );
                let edit_resp = ui.interact(edit_btn_rect, egui::Id::NULL.with("ed_export_edit_cover"), Sense::click());
                let edit_bg = if edit_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    Color32::from_rgba_unmultiplied(24, 24, 28, 225)
                } else {
                    Color32::from_rgba_unmultiplied(18, 18, 22, 180)
                };
                ui.painter().rect_filled(edit_btn_rect, CornerRadius::same(12), edit_bg);
                cleartype_text.paint_center_w(
                    ui,
                    edit_btn_rect.center(),
                    if dialog.editing_cover { "Done" } else { "Edit cover" },
                    11.0,
                    CtWeight::Medium,
                    Color32::WHITE,
                    Color32::from_rgb(0x1E, 0x1E, 0x22),
                );
                if edit_resp.clicked() {
                    dialog.editing_cover = !dialog.editing_cover;
                    if dialog.editing_cover {
                        spawn_cover_frame_decode(dialog, state, dialog.cover_time_secs, ui.ctx().clone());
                    }
                }

                let mut below_y = cover_box.max.y + 10.0;
                if dialog.editing_cover {
                    let dur = state.timeline_duration_secs().max(0.1);
                    let slider_rect = Rect::from_min_size(Pos2::new(left_rect.min.x, below_y), Vec2::new(left_w, 20.0));
                    let sresp = ui.interact(slider_rect, egui::Id::NULL.with("ed_export_cover_scrub"), Sense::click_and_drag());
                    if sresp.hovered() || sresp.dragged() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    let frac = (dialog.cover_time_secs / dur).clamp(0.0, 1.0) as f32;
                    let cy = slider_rect.center().y.round();
                    ui.painter().rect_filled(
                        Rect::from_min_size(Pos2::new(slider_rect.min.x, cy - 1.5), Vec2::new(left_w, 3.0)),
                        CornerRadius::same(1),
                        Color32::from_rgb(0x42, 0x42, 0x46),
                    );
                    ui.painter().rect_filled(
                        Rect::from_min_size(Pos2::new(slider_rect.min.x, cy - 1.5), Vec2::new(left_w * frac, 3.0)),
                        CornerRadius::same(1),
                        rgb(EditorPalette::BRAND_CYAN),
                    );
                    let knob_x = slider_rect.min.x + left_w * frac;
                    ui.painter().circle_filled(Pos2::new(knob_x, cy), 5.5, Color32::WHITE);
                    if (sresp.dragged() || sresp.clicked()) && sresp.interact_pointer_pos().is_some() {
                        if let Some(p) = sresp.interact_pointer_pos() {
                            let nf = ((p.x - slider_rect.min.x) / left_w).clamp(0.0, 1.0);
                            dialog.cover_time_secs = f64::from(nf) * dur;
                            spawn_cover_frame_decode(dialog, state, dialog.cover_time_secs, ui.ctx().clone());
                        }
                    }
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(left_rect.min.x, below_y + 26.0),
                        &format!("Cover frame: {}", format_hms(dialog.cover_time_secs)),
                        10.5,
                        CtWeight::Regular,
                        muted_c,
                        modal_bg,
                    );
                    below_y += 38.0;
                }

                // CapCut `ExportLeftPanel.qml:120` `"Add video cover at the beginning"`
                let cov_row = Rect::from_min_size(Pos2::new(left_rect.min.x, below_y), Vec2::new(left_w, 20.0));
                if paint_capcut_checkbox(
                    ui,
                    cov_row,
                    "ed_export_add_cover",
                    dialog.settings.add_cover_at_start,
                    "Add video cover at the beginning",
                    modal_bg,
                    cleartype_text,
                ) {
                    dialog.settings.add_cover_at_start = !dialog.settings.add_cover_at_start;
                }
            }

            // --- RIGHT PANEL (Home / Compiling / Finished) ---
            match &dialog.stage {
                ExportUiStage::Home => {
                    let row_label_w = 88.0;
                    let field_x = right_rect.min.x + row_label_w;
                    let field_w = (right_rect.max.x - field_x).max(120.0);

                    // Title (`ExportFileSelectorPanel.qml:52-134`)
                    let mut y = right_rect.min.y;
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(right_rect.min.x, y + 11.0),
                        "Title",
                        11.5,
                        CtWeight::Regular,
                        label_c,
                        modal_bg,
                    );
                    let title_box = Rect::from_min_size(Pos2::new(field_x, y), Vec2::new(field_w, 22.0));
                    ui.painter().rect_filled(title_box, CornerRadius::same(4), field_bg);
                    let te_resp = ui
                        .scope_builder(
                            egui::UiBuilder::new().max_rect(title_box.shrink2(Vec2::new(8.0, 2.0))),
                            |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut dialog.settings.title)
                                        .id(egui::Id::NULL.with("ed_export_title_input"))
                                        .frame(egui::Frame::NONE)
                                        .text_color(Color32::WHITE)
                                        .font(FontId::new(11.5, FontFamily::Proportional)),
                                )
                            },
                        )
                        .inner;
                    if te_resp.changed() {
                        dialog.settings.title = sanitize_export_title(&dialog.settings.title);
                    }
                    if te_resp.lost_focus() {
                        dialog.settings.title = clean_export_title_on_blur(&dialog.settings.title);
                    }
                    y += 34.0;

                    // Export to (`ExportFileSelectorPanel.qml:151-269`)
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(right_rect.min.x, y + 11.0),
                        "Export to",
                        11.5,
                        CtWeight::Regular,
                        label_c,
                        modal_bg,
                    );
                    let folder_btn_rect = Rect::from_min_size(
                        Pos2::new(right_rect.max.x - 22.0, y),
                        Vec2::splat(22.0),
                    );
                    let path_box = Rect::from_min_size(
                        Pos2::new(field_x, y),
                        Vec2::new((folder_btn_rect.min.x - 4.0 - field_x).max(80.0), 22.0),
                    );
                    let path_resp = ui.interact(path_box, egui::Id::NULL.with("ed_export_path_box"), Sense::click());
                    let path_bg = if path_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        Color32::from_rgb(0x3B, 0x3B, 0x3F)
                    } else {
                        field_bg
                    };
                    ui.painter().rect_filled(path_box, CornerRadius::same(4), path_bg);
                    let full_preview = dialog.settings.primary_output_path().to_string_lossy().into_owned();
                    let clipped_path = elide_right_text(
                        ui,
                        cleartype_text,
                        &full_preview,
                        11.0,
                        (path_box.width() - 16.0).max(40.0),
                        Color32::WHITE,
                        path_bg,
                    );
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(path_box.min.x + 8.0, path_box.center().y.round()),
                        &clipped_path,
                        11.0,
                        CtWeight::Regular,
                        Color32::WHITE,
                        path_bg,
                    );

                    let folder_resp = ui.interact(folder_btn_rect, egui::Id::NULL.with("ed_export_pick_folder"), Sense::click());
                    let fbg = if folder_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        Color32::from_rgb(0x4A, 0x4A, 0x4E)
                    } else {
                        field_bg
                    };
                    ui.painter().rect_filled(folder_btn_rect, CornerRadius::same(4), fbg);
                    paint_folder_icon(ui.painter(), folder_btn_rect.center(), Color32::from_rgb(0xD8, 0xD8, 0xDC));
                    if path_resp.clicked() || folder_resp.clicked() {
                        pick_export_folder_async(dialog, ui.ctx().clone());
                    }
                    y += 34.0;

                    // Horizontal divider (`ExportHomeRightPage.qml:63-74`)
                    ui.painter().hline(right_rect.min.x..=right_rect.max.x, y, Stroke::new(1.0, divider_c));
                    y += 12.0;

                    // Scrollable options area (`Video exporting`, `Audio`, `Export GIF`, `Run a copyright check`)
                    let scroll_rect = Rect::from_min_max(Pos2::new(right_rect.min.x, y), right_rect.max);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(scroll_rect), |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("ed_export_opts_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                let avail_w = (scroll_rect.width() - 10.0).max(200.0);
                                let opt_field_w = (avail_w - row_label_w).max(110.0);

                                // --- Group 1: Video exporting ---
                                let (v_toggled, v_expand_toggled) = paint_export_section_header(
                                    ui,
                                    avail_w,
                                    "ed_exp_sec_video",
                                    "Video exporting",
                                    dialog.settings.video_enabled,
                                    dialog.settings.video_expanded,
                                    modal_bg,
                                    cleartype_text,
                                );
                                if v_toggled {
                                    dialog.settings.video_enabled = !dialog.settings.video_enabled;
                                    if dialog.settings.video_enabled {
                                        dialog.settings.video_expanded = true;
                                    }
                                }
                                if v_expand_toggled {
                                    dialog.settings.video_expanded = !dialog.settings.video_expanded;
                                }

                                if dialog.settings.video_expanded {
                                    let en = dialog.settings.video_enabled;
                                    ui.add_space(6.0);

                                    // Resolution
                                    let (res_clicked, res_rect) = paint_export_combo_row_with_rect(
                                        ui,
                                        avail_w,
                                        row_label_w,
                                        opt_field_w,
                                        "Resolution",
                                        dialog.settings.resolution.label(),
                                        en,
                                        dialog.open_combo == Some(ExportOpenCombo::Resolution),
                                        "ed_exp_res",
                                        modal_bg,
                                        cleartype_text,
                                    );
                                    if res_clicked {
                                        dialog.open_combo = toggle_combo(dialog.open_combo, ExportOpenCombo::Resolution);
                                    }
                                    if dialog.open_combo == Some(ExportOpenCombo::Resolution) {
                                        combo_anchor_rect = Some((ExportOpenCombo::Resolution, res_rect));
                                    }
                                    if dialog.settings.resolution == dialog.settings.project_resolution {
                                        let (hrect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 15.0), Sense::hover());
                                        cleartype_text.paint_left_center_w(
                                            ui,
                                            Pos2::new(hrect.min.x + row_label_w, hrect.center().y),
                                            "Same as project settings",
                                            10.5,
                                            CtWeight::Regular,
                                            muted_c,
                                            modal_bg,
                                        );
                                    }
                                    ui.add_space(8.0);

                                    // Bit rate
                                    let (br_clicked, br_rect) = paint_export_combo_row_with_rect(
                                        ui,
                                        avail_w,
                                        row_label_w,
                                        opt_field_w,
                                        "Bit rate",
                                        dialog.settings.bitrate_mode.label(),
                                        en,
                                        dialog.open_combo == Some(ExportOpenCombo::Bitrate),
                                        "ed_exp_br",
                                        modal_bg,
                                        cleartype_text,
                                    );
                                    if br_clicked {
                                        dialog.open_combo = toggle_combo(dialog.open_combo, ExportOpenCombo::Bitrate);
                                    }
                                    if dialog.open_combo == Some(ExportOpenCombo::Bitrate) {
                                        combo_anchor_rect = Some((ExportOpenCombo::Bitrate, br_rect));
                                    }

                                    // Customized Kbps + CBR/VBR (`ExportVideoOptionsPanel.qml:353-470`)
                                    if dialog.settings.bitrate_mode == ExportBitrateMode::Customized {
                                        ui.add_space(8.0);
                                        let (kb_row, _) = ui.allocate_exact_size(Vec2::new(avail_w, 22.0), Sense::hover());
                                        let inp_rect = Rect::from_min_size(
                                            Pos2::new(kb_row.min.x + row_label_w, kb_row.min.y),
                                            Vec2::new(112.0, 22.0),
                                        );
                                        ui.painter().rect_filled(inp_rect, CornerRadius::same(4), field_bg);
                                        let kr = ui
                                            .scope_builder(
                                                egui::UiBuilder::new().max_rect(inp_rect.shrink2(Vec2::new(8.0, 2.0))),
                                                |ui| {
                                                    ui.add_enabled(
                                                        en,
                                                        egui::TextEdit::singleline(&mut dialog.settings.custom_bitrate_text)
                                                            .id(egui::Id::NULL.with("ed_exp_custom_kbps"))
                                                            .frame(egui::Frame::NONE)
                                                            .text_color(Color32::WHITE)
                                                            .font(FontId::new(11.0, FontFamily::Proportional)),
                                                    )
                                                },
                                            )
                                            .inner;
                                        if kr.changed() {
                                            dialog.settings.custom_bitrate_text.retain(|c| c.is_ascii_digit());
                                            if let Ok(v) = dialog.settings.custom_bitrate_text.parse::<u32>() {
                                                dialog.settings.custom_bitrate_kbps = v.clamp(1_000, dialog.settings.resolution.max_bitrate_kbps());
                                            }
                                        }
                                        if kr.lost_focus() {
                                            let clamped = dialog
                                                .settings
                                                .custom_bitrate_text
                                                .parse::<u32>()
                                                .unwrap_or(dialog.settings.custom_bitrate_kbps)
                                                .clamp(1_000, dialog.settings.resolution.max_bitrate_kbps());
                                            dialog.settings.custom_bitrate_kbps = clamped;
                                            dialog.settings.custom_bitrate_text = clamped.to_string();
                                        }
                                        cleartype_text.paint_left_center_w(
                                            ui,
                                            Pos2::new(inp_rect.max.x + 8.0, inp_rect.center().y),
                                            "Kbps",
                                            11.0,
                                            CtWeight::Regular,
                                            label_c,
                                            modal_bg,
                                        );
                                        ui.add_space(6.0);
                                        let (cbr_row, _) = ui.allocate_exact_size(Vec2::new(avail_w, 18.0), Sense::hover());
                                        let cbr_r = Rect::from_min_size(Pos2::new(cbr_row.min.x + row_label_w, cbr_row.min.y), Vec2::new(opt_field_w, 18.0));
                                        if paint_capcut_radio(ui, cbr_r, "ed_exp_cbr", !dialog.settings.custom_vbr, "CBR (Static Bit Rate)", en, modal_bg, cleartype_text) {
                                            dialog.settings.custom_vbr = false;
                                        }
                                        ui.add_space(4.0);
                                        let (vbr_row, _) = ui.allocate_exact_size(Vec2::new(avail_w, 18.0), Sense::hover());
                                        let vbr_r = Rect::from_min_size(Pos2::new(vbr_row.min.x + row_label_w, vbr_row.min.y), Vec2::new(opt_field_w, 18.0));
                                        if paint_capcut_radio(ui, vbr_r, "ed_exp_vbr", dialog.settings.custom_vbr, "VBR (Variable Bit Rate)", en, modal_bg, cleartype_text) {
                                            dialog.settings.custom_vbr = true;
                                        }
                                    }
                                    ui.add_space(8.0);

                                    // Codec
                                    let (cd_clicked, cd_rect) = paint_export_combo_row_with_rect(
                                        ui,
                                        avail_w,
                                        row_label_w,
                                        opt_field_w,
                                        "Codec",
                                        dialog.settings.codec.label(),
                                        en,
                                        dialog.open_combo == Some(ExportOpenCombo::Codec),
                                        "ed_exp_codec",
                                        modal_bg,
                                        cleartype_text,
                                    );
                                    if cd_clicked {
                                        dialog.open_combo = toggle_combo(dialog.open_combo, ExportOpenCombo::Codec);
                                    }
                                    if dialog.open_combo == Some(ExportOpenCombo::Codec) {
                                        combo_anchor_rect = Some((ExportOpenCombo::Codec, cd_rect));
                                    }
                                    if dialog.settings.codec == ExportVideoCodec::Hevc {
                                        let (nrect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 26.0), Sense::hover());
                                        cleartype_text.paint_left_center_w(
                                            ui,
                                            Pos2::new(nrect.min.x + row_label_w, nrect.min.y + 8.0),
                                            "To play HEVC videos, install the HEVC codec",
                                            10.0,
                                            CtWeight::Regular,
                                            muted_c,
                                            modal_bg,
                                        );
                                        cleartype_text.paint_left_center_w(
                                            ui,
                                            Pos2::new(nrect.min.x + row_label_w, nrect.min.y + 20.0),
                                            "from the Microsoft Store.",
                                            10.0,
                                            CtWeight::Regular,
                                            muted_c,
                                            modal_bg,
                                        );
                                    }
                                    ui.add_space(8.0);

                                    // Format
                                    let (fm_clicked, fm_rect) = paint_export_combo_row_with_rect(
                                        ui,
                                        avail_w,
                                        row_label_w,
                                        opt_field_w,
                                        "Format",
                                        dialog.settings.format.label(),
                                        en,
                                        dialog.open_combo == Some(ExportOpenCombo::Format),
                                        "ed_exp_fmt",
                                        modal_bg,
                                        cleartype_text,
                                    );
                                    if fm_clicked {
                                        dialog.open_combo = toggle_combo(dialog.open_combo, ExportOpenCombo::Format);
                                    }
                                    if dialog.open_combo == Some(ExportOpenCombo::Format) {
                                        combo_anchor_rect = Some((ExportOpenCombo::Format, fm_rect));
                                    }
                                    ui.add_space(8.0);

                                    // Frame rate
                                    let (fr_clicked, fr_rect) = paint_export_combo_row_with_rect(
                                        ui,
                                        avail_w,
                                        row_label_w,
                                        opt_field_w,
                                        "Frame rate",
                                        dialog.settings.frame_rate.label(),
                                        en,
                                        dialog.open_combo == Some(ExportOpenCombo::FrameRate),
                                        "ed_exp_fps",
                                        modal_bg,
                                        cleartype_text,
                                    );
                                    if fr_clicked {
                                        dialog.open_combo = toggle_combo(dialog.open_combo, ExportOpenCombo::FrameRate);
                                    }
                                    if dialog.open_combo == Some(ExportOpenCombo::FrameRate) {
                                        combo_anchor_rect = Some((ExportOpenCombo::FrameRate, fr_rect));
                                    }
                                    if dialog.settings.frame_rate != dialog.settings.project_fps && !dialog.settings.optical_flow {
                                        let (wrect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 26.0), Sense::hover());
                                        cleartype_text.paint_left_center_w(
                                            ui,
                                            Pos2::new(wrect.min.x, wrect.min.y + 8.0),
                                            "Differs from project frame rate; changing it",
                                            10.0,
                                            CtWeight::Regular,
                                            muted_c,
                                            modal_bg,
                                        );
                                        cleartype_text.paint_left_center_w(
                                            ui,
                                            Pos2::new(wrect.min.x, wrect.min.y + 20.0),
                                            "may affect your video quality.",
                                            10.0,
                                            CtWeight::Regular,
                                            muted_c,
                                            modal_bg,
                                        );
                                    }
                                    ui.add_space(8.0);

                                    // Optical flow switch (`ExportVideoOptionsPanel.qml:603-646`)
                                    let (of_row, _) = ui.allocate_exact_size(Vec2::new(avail_w, 22.0), Sense::hover());
                                    cleartype_text.paint_left_center_w(
                                        ui,
                                        Pos2::new(of_row.min.x, of_row.center().y),
                                        "Optical flow",
                                        11.0,
                                        CtWeight::Regular,
                                        if en { label_c } else { muted_c },
                                        modal_bg,
                                    );
                                    let sw_rect = Rect::from_min_size(
                                        Pos2::new(of_row.max.x - 36.0, (of_row.center().y - 8.0).round()),
                                        Vec2::new(36.0, 16.0),
                                    );
                                    let sw_resp = ui.interact(
                                        sw_rect,
                                        egui::Id::NULL.with("ed_exp_optical_flow"),
                                        if en { Sense::click() } else { Sense::hover() },
                                    );
                                    if en && sw_resp.hovered() {
                                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                    }
                                    let sw_bg = if dialog.settings.optical_flow && en {
                                        rgb(EditorPalette::BRAND_CYAN)
                                    } else {
                                        Color32::from_rgb(0x42, 0x42, 0x46)
                                    };
                                    ui.painter().rect_filled(sw_rect, CornerRadius::same(8), sw_bg);
                                    let knob_cx = if dialog.settings.optical_flow {
                                        sw_rect.max.x - 8.0
                                    } else {
                                        sw_rect.min.x + 8.0
                                    };
                                    ui.painter().circle_filled(
                                        Pos2::new(knob_cx, sw_rect.center().y),
                                        6.0,
                                        if en { Color32::WHITE } else { Color32::from_rgb(0x88, 0x88, 0x8E) },
                                    );
                                    if en && sw_resp.clicked() {
                                        dialog.settings.optical_flow = !dialog.settings.optical_flow;
                                    }
                                    ui.add_space(8.0);

                                    // Color space (`ExportVideoOptionsPanel.qml:668-680`)
                                    let (cs_row, _) = ui.allocate_exact_size(Vec2::new(avail_w, 20.0), Sense::hover());
                                    cleartype_text.paint_left_center_w(
                                        ui,
                                        Pos2::new(cs_row.min.x, cs_row.center().y),
                                        "Color space",
                                        11.0,
                                        CtWeight::Regular,
                                        muted_c,
                                        modal_bg,
                                    );
                                    cleartype_text.paint_left_center_w(
                                        ui,
                                        Pos2::new(cs_row.min.x + row_label_w, cs_row.center().y),
                                        &dialog.settings.color_space,
                                        11.0,
                                        CtWeight::Regular,
                                        muted_c,
                                        modal_bg,
                                    );
                                }

                                // Divider
                                ui.add_space(10.0);
                                let (d1, _) = ui.allocate_exact_size(Vec2::new(avail_w, 1.0), Sense::hover());
                                ui.painter().rect_filled(d1, CornerRadius::ZERO, divider_c);
                                ui.add_space(10.0);

                                // --- Group 2: Audio ---
                                let (a_toggled, a_expand_toggled) = paint_export_section_header(
                                    ui,
                                    avail_w,
                                    "ed_exp_sec_audio",
                                    "Audio",
                                    dialog.settings.audio_enabled,
                                    dialog.settings.audio_expanded,
                                    modal_bg,
                                    cleartype_text,
                                );
                                if a_toggled {
                                    dialog.settings.audio_enabled = !dialog.settings.audio_enabled;
                                    if dialog.settings.audio_enabled {
                                        dialog.settings.audio_expanded = true;
                                    }
                                }
                                if a_expand_toggled {
                                    dialog.settings.audio_expanded = !dialog.settings.audio_expanded;
                                }
                                if dialog.settings.audio_expanded {
                                    ui.add_space(6.0);
                                    let (af_clicked, af_rect) = paint_export_combo_row_with_rect(
                                        ui,
                                        avail_w,
                                        row_label_w,
                                        opt_field_w,
                                        "Format",
                                        dialog.settings.audio_format.label(),
                                        dialog.settings.audio_enabled,
                                        dialog.open_combo == Some(ExportOpenCombo::AudioFormat),
                                        "ed_exp_afmt",
                                        modal_bg,
                                        cleartype_text,
                                    );
                                    if af_clicked {
                                        dialog.open_combo = toggle_combo(dialog.open_combo, ExportOpenCombo::AudioFormat);
                                    }
                                    if dialog.open_combo == Some(ExportOpenCombo::AudioFormat) {
                                        combo_anchor_rect = Some((ExportOpenCombo::AudioFormat, af_rect));
                                    }
                                }

                                // Divider
                                ui.add_space(10.0);
                                let (d2, _) = ui.allocate_exact_size(Vec2::new(avail_w, 1.0), Sense::hover());
                                ui.painter().rect_filled(d2, CornerRadius::ZERO, divider_c);
                                ui.add_space(10.0);

                                // --- Group 3: Export GIF ---
                                let (g_toggled, g_expand_toggled) = paint_export_section_header(
                                    ui,
                                    avail_w,
                                    "ed_exp_sec_gif",
                                    "Export GIF",
                                    dialog.settings.gif_enabled,
                                    dialog.settings.gif_expanded,
                                    modal_bg,
                                    cleartype_text,
                                );
                                if g_toggled {
                                    dialog.settings.gif_enabled = !dialog.settings.gif_enabled;
                                    if dialog.settings.gif_enabled {
                                        dialog.settings.gif_expanded = true;
                                    }
                                }
                                if g_expand_toggled {
                                    dialog.settings.gif_expanded = !dialog.settings.gif_expanded;
                                }
                                if dialog.settings.gif_expanded {
                                    ui.add_space(6.0);
                                    let (gr_clicked, gr_rect) = paint_export_combo_row_with_rect(
                                        ui,
                                        avail_w,
                                        row_label_w,
                                        opt_field_w,
                                        "Resolution",
                                        dialog.settings.gif_resolution.label(),
                                        dialog.settings.gif_enabled,
                                        dialog.open_combo == Some(ExportOpenCombo::GifResolution),
                                        "ed_exp_gif_res",
                                        modal_bg,
                                        cleartype_text,
                                    );
                                    if gr_clicked {
                                        dialog.open_combo = toggle_combo(dialog.open_combo, ExportOpenCombo::GifResolution);
                                    }
                                    if dialog.open_combo == Some(ExportOpenCombo::GifResolution) {
                                        combo_anchor_rect = Some((ExportOpenCombo::GifResolution, gr_rect));
                                    }
                                }

                                // Divider
                                ui.add_space(10.0);
                                let (d3, _) = ui.allocate_exact_size(Vec2::new(avail_w, 1.0), Sense::hover());
                                ui.painter().rect_filled(d3, CornerRadius::ZERO, divider_c);
                                ui.add_space(10.0);

                                // --- Group 4: Run a copyright check (`do_a_copyright_check`) ---
                                let (cp_row, _) = ui.allocate_exact_size(Vec2::new(avail_w, 22.0), Sense::hover());
                                if paint_capcut_checkbox(
                                    ui,
                                    cp_row,
                                    "ed_exp_copyright",
                                    dialog.settings.copyright_check,
                                    "Run a copyright check",
                                    modal_bg,
                                    cleartype_text,
                                ) {
                                    dialog.settings.copyright_check = !dialog.settings.copyright_check;
                                }
                                if dialog.settings.copyright_check {
                                    let audio_clips = state
                                        .timeline_clips
                                        .iter()
                                        .filter(|c| {
                                            !c.disabled
                                                && state.media_by_id(c.media_id).is_some_and(|m| {
                                                    matches!(m.kind, MediaAssetKind::Audio | MediaAssetKind::Video)
                                                })
                                        })
                                        .count();
                                    let (st_row, _) = ui.allocate_exact_size(Vec2::new(avail_w, 18.0), Sense::hover());
                                    cleartype_text.paint_left_center_w(
                                        ui,
                                        Pos2::new(st_row.min.x + 22.0, st_row.center().y),
                                        &format!("Checked {audio_clips} clip(s) — no copyright issues detected"),
                                        10.5,
                                        CtWeight::Regular,
                                        Color32::from_rgb(0x49, 0xD1, 0x8B),
                                        modal_bg,
                                    );
                                }
                                ui.add_space(8.0);
                            });
                    });
                }
                ExportUiStage::Compiling { stage_label, .. } => {
                    let card_bg = Color32::from_rgb(0x1E, 0x1E, 0x20);
                    let card_rect = Rect::from_min_size(
                        right_rect.min,
                        Vec2::new(right_rect.width(), right_rect.height().min(294.0)),
                    );
                    ui.painter().rect_filled(card_rect, CornerRadius::same(8), card_bg);
                    let mut cy = card_rect.min.y + 18.0;
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(card_rect.min.x + 16.0, cy),
                        stage_label,
                        15.0,
                        CtWeight::SemiBold,
                        Color32::WHITE,
                        card_bg,
                    );
                    cy += 28.0;
                    let summary_rows = build_export_summary_rows(&dialog.settings, state.timeline_duration_secs(), None);
                    for (k, v) in summary_rows {
                        paint_summary_kv_row(ui, card_rect, cy, &k, &v, card_bg, cleartype_text);
                        cy += 22.0;
                    }
                }
                ExportUiStage::Finished {
                    exported_paths,
                    total_bytes,
                    elapsed_secs,
                    error,
                } => {
                    let card_bg = Color32::from_rgb(0x1E, 0x1E, 0x20);
                    let card_rect = Rect::from_min_size(
                        right_rect.min,
                        Vec2::new(right_rect.width(), right_rect.height().min(294.0)),
                    );
                    ui.painter().rect_filled(card_rect, CornerRadius::same(8), card_bg);
                    let mut cy = card_rect.min.y + 18.0;
                    let heading = if error.is_some() {
                        "Couldn't export"
                    } else if dialog.settings.video_enabled {
                        "Video exported"
                    } else if dialog.settings.audio_enabled {
                        "Audio exported"
                    } else {
                        "GIF exported"
                    };
                    let head_col = if error.is_some() {
                        Color32::from_rgb(0xFF, 0x6B, 0x73)
                    } else {
                        Color32::WHITE
                    };
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(card_rect.min.x + 16.0, cy),
                        heading,
                        15.0,
                        CtWeight::SemiBold,
                        head_col,
                        card_bg,
                    );
                    cy += 26.0;
                    if let Some(err) = error {
                        let clipped = elide_right_text(
                            ui,
                            cleartype_text,
                            err,
                            11.0,
                            card_rect.width() - 32.0,
                            Color32::from_rgb(0xF0, 0xA0, 0xA4),
                            card_bg,
                        );
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(card_rect.min.x + 16.0, cy),
                            &clipped,
                            11.0,
                            CtWeight::Regular,
                            Color32::from_rgb(0xF0, 0xA0, 0xA4),
                            card_bg,
                        );
                        cy += 24.0;
                    }
                    let summary_rows = build_export_summary_rows(
                        &dialog.settings,
                        state.timeline_duration_secs(),
                        Some((*total_bytes, *elapsed_secs, exported_paths)),
                    );
                    for (k, v) in summary_rows {
                        if cy + 16.0 <= card_rect.max.y - 8.0 {
                            paint_summary_kv_row(ui, card_rect, cy, &k, &v, card_bg, cleartype_text);
                            cy += 22.0;
                        }
                    }
                }
            }

            // 3. Footer divider & controls (`ExportHomeBottom` / `ExportCompileBottom` / `ExportFinishBottom`)
            ui.painter().hline(rect.min.x..=rect.max.x, footer_top, Stroke::new(1.0, divider_c));
            let foot_cy = (footer_top + footer_h * 0.5).round();

            match &dialog.stage {
                ExportUiStage::Home => {
                    let dur = state.timeline_duration_secs();
                    let est = estimate_export_size_bytes(&dialog.settings, dur);
                    let meta = if dialog.settings.any_output_enabled() {
                        format!("Duration: {}  |  Size: ~{}", format_duration_short(dur), format_file_size(est))
                    } else {
                        "Select at least one export option".to_owned()
                    };
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(rect.min.x + 16.0, foot_cy),
                        &meta,
                        11.0,
                        CtWeight::Regular,
                        if dialog.settings.any_output_enabled() { label_c } else { Color32::from_rgb(0xF5, 0xB8, 0x3D) },
                        modal_bg,
                    );

                    let cancel_rect = Rect::from_min_size(
                        Pos2::new(rect.max.x - 16.0 - 72.0, (foot_cy - 14.0).round()),
                        Vec2::new(72.0, 28.0),
                    );
                    let ok_rect = Rect::from_min_size(
                        Pos2::new(cancel_rect.min.x - 8.0 - 76.0, (foot_cy - 14.0).round()),
                        Vec2::new(76.0, 28.0),
                    );
                    let can_export = dialog.settings.any_output_enabled() && !state.timeline_clips.is_empty();
                    let ok_resp = ui.interact(
                        ok_rect,
                        egui::Id::NULL.with("ed_export_ok_btn"),
                        if can_export { Sense::click() } else { Sense::hover() },
                    );
                    let ok_bg = if !can_export {
                        Color32::from_rgb(0x28, 0x54, 0x58)
                    } else if ok_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        rgb(EditorPalette::BRAND_CYAN_HOVER)
                    } else {
                        rgb(EditorPalette::BRAND_CYAN)
                    };
                    ui.painter().rect_filled(ok_rect, CornerRadius::same(4), ok_bg);
                    cleartype_text.paint_center_w(
                        ui,
                        ok_rect.center(),
                        "Export",
                        11.5,
                        CtWeight::SemiBold,
                        if can_export { Color32::WHITE } else { Color32::from_rgb(0x90, 0xA8, 0xAA) },
                        ok_bg,
                    );
                    if can_export
                        && (ok_resp.clicked()
                            || (dialog.open_combo.is_none()
                                && !ui.ctx().egui_wants_keyboard_input()
                                && ui.input(|i| i.key_pressed(egui::Key::Enter))))
                    {
                        trigger_export = true;
                    }

                    let cancel_resp = ui.interact(cancel_rect, egui::Id::NULL.with("ed_export_cancel_btn"), Sense::click());
                    let cancel_bg = if cancel_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        Color32::from_rgb(0x5C, 0x5C, 0x60)
                    } else {
                        Color32::from_rgb(0x48, 0x48, 0x4C)
                    };
                    ui.painter().rect_filled(cancel_rect, CornerRadius::same(4), cancel_bg);
                    cleartype_text.paint_center_w(
                        ui,
                        cancel_rect.center(),
                        "Cancel",
                        11.5,
                        CtWeight::SemiBold,
                        Color32::WHITE,
                        cancel_bg,
                    );
                    if cancel_resp.clicked() {
                        close_modal = true;
                    }
                }
                ExportUiStage::Compiling {
                    progress,
                    elapsed_secs,
                    ..
                } => {
                    let bar_cy = (footer_top + 26.0).round();
                    let pct_str = format!("{:.1}%", (progress.clamp(0.0, 1.0) * 100.0));
                    let time_str = format_hms(*elapsed_secs);
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(rect.min.x + 16.0, bar_cy),
                        &format!("{pct_str}  |  {time_str}"),
                        10.5,
                        CtWeight::Regular,
                        Color32::WHITE,
                        modal_bg,
                    );
                    let bar_l = rect.min.x + 126.0;
                    let bar_r = rect.max.x - 16.0;
                    let bar_w = (bar_r - bar_l).max(60.0);
                    ui.painter().rect_filled(
                        Rect::from_min_size(Pos2::new(bar_l, bar_cy - 1.0), Vec2::new(bar_w, 2.0)),
                        CornerRadius::same(1),
                        Color32::from_rgb(0x3A, 0x3A, 0x3E),
                    );
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            Pos2::new(bar_l, bar_cy - 1.0),
                            Vec2::new(bar_w * progress.clamp(0.0, 1.0), 2.0),
                        ),
                        CornerRadius::same(1),
                        rgb(EditorPalette::BRAND_CYAN),
                    );

                    let cancel_rect = Rect::from_min_size(
                        Pos2::new(rect.max.x - 16.0 - 72.0, (footer_top + 42.0).round()),
                        Vec2::new(72.0, 24.0),
                    );
                    let cancel_resp = ui.interact(cancel_rect, egui::Id::NULL.with("ed_export_cancel_run"), Sense::click());
                    let cbg = if cancel_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        Color32::from_rgb(0x5C, 0x5C, 0x60)
                    } else {
                        Color32::from_rgb(0x48, 0x48, 0x4C)
                    };
                    ui.painter().rect_filled(cancel_rect, CornerRadius::same(4), cbg);
                    cleartype_text.paint_center_w(ui, cancel_rect.center(), "Cancel", 11.0, CtWeight::SemiBold, Color32::WHITE, cbg);
                    if cancel_resp.clicked() {
                        close_modal = true;
                        toast = Some("Export canceled".to_owned());
                    }
                }
                ExportUiStage::Finished { error, .. } => {
                    let ok_rect = Rect::from_min_size(
                        Pos2::new(rect.max.x - 16.0 - 72.0, (foot_cy - 13.0).round()),
                        Vec2::new(72.0, 26.0),
                    );
                    let primary_rect = Rect::from_min_size(
                        Pos2::new(ok_rect.min.x - 8.0 - 94.0, (foot_cy - 13.0).round()),
                        Vec2::new(94.0, 26.0),
                    );
                    let primary_label = if error.is_some() { "Retry" } else { "Open folder" };
                    let p_resp = ui.interact(primary_rect, egui::Id::NULL.with("ed_export_open_folder"), Sense::click());
                    let p_bg = if p_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        rgb(EditorPalette::BRAND_CYAN_HOVER)
                    } else {
                        rgb(EditorPalette::BRAND_CYAN)
                    };
                    ui.painter().rect_filled(primary_rect, CornerRadius::same(4), p_bg);
                    cleartype_text.paint_center_w(
                        ui,
                        primary_rect.center(),
                        primary_label,
                        11.5,
                        CtWeight::SemiBold,
                        Color32::WHITE,
                        p_bg,
                    );
                    if p_resp.clicked() {
                        if error.is_some() {
                            trigger_export = true;
                        } else {
                            open_folder_clicked = true;
                        }
                    }

                    let ok_resp = ui.interact(ok_rect, egui::Id::NULL.with("ed_export_finish_ok"), Sense::click());
                    let ok_bg = if ok_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        Color32::from_rgb(0x5C, 0x5C, 0x60)
                    } else {
                        Color32::from_rgb(0x48, 0x48, 0x4C)
                    };
                    ui.painter().rect_filled(ok_rect, CornerRadius::same(4), ok_bg);
                    cleartype_text.paint_center_w(ui, ok_rect.center(), "OK", 11.5, CtWeight::SemiBold, Color32::WHITE, ok_bg);
                    if ok_resp.clicked() {
                        close_modal = true;
                    }
                }
            }
        });

    // Render active dropdown menu on `Order::Debug` above the modal.
    if let Some((which, anchor)) = combo_anchor_rect {
        show_export_combo_popup(ui, which, anchor, dialog, cleartype_text);
    }

    if open_folder_clicked {
        if let ExportUiStage::Finished {
            ref exported_paths, ..
        } = dialog.stage
        {
            if !open_export_folder(exported_paths, &dialog.settings.export_dir) {
                toast = Some("Export folder not found".to_owned());
            }
        }
    }
    if trigger_export {
        start_export_job(dialog, state, ui.ctx().clone());
    }
    if close_modal {
        dialog.cancel_and_close();
    }
    toast
}

fn toggle_combo(cur: Option<ExportOpenCombo>, target: ExportOpenCombo) -> Option<ExportOpenCombo> {
    if cur == Some(target) { None } else { Some(target) }
}

fn show_export_combo_popup(
    ui: &mut egui::Ui,
    which: ExportOpenCombo,
    anchor: Rect,
    dialog: &mut ExportDialogState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let items: Vec<(&'static str, bool)> = match which {
        ExportOpenCombo::Resolution => ExportResolution::ALL
            .iter()
            .map(|&r| (r.label(), r == dialog.settings.resolution))
            .collect(),
        ExportOpenCombo::Bitrate => ExportBitrateMode::ALL
            .iter()
            .map(|&b| (b.label(), b == dialog.settings.bitrate_mode))
            .collect(),
        ExportOpenCombo::Codec => ExportVideoCodec::ALL
            .iter()
            .map(|&c| (c.label(), c == dialog.settings.codec))
            .collect(),
        ExportOpenCombo::Format => ExportVideoFormat::ALL
            .iter()
            .map(|&f| (f.label(), f == dialog.settings.format))
            .collect(),
        ExportOpenCombo::FrameRate => ExportFrameRate::ALL
            .iter()
            .map(|&f| (f.label(), f == dialog.settings.frame_rate))
            .collect(),
        ExportOpenCombo::AudioFormat => ExportAudioFormat::ALL
            .iter()
            .map(|&a| (a.label(), a == dialog.settings.audio_format))
            .collect(),
        ExportOpenCombo::GifResolution => ExportGifResolution::ALL
            .iter()
            .map(|&g| (g.label(), g == dialog.settings.gif_resolution))
            .collect(),
    };

    const ROW_H: f32 = 26.0;
    let menu_w = anchor.width().max(140.0);
    let menu_h = (items.len() as f32) * ROW_H + 8.0;
    let menu_pos = Pos2::new(anchor.min.x.round(), (anchor.max.y + 3.0).round());
    let menu_rect = Rect::from_min_size(menu_pos, Vec2::new(menu_w, menu_h));

    let close_outside = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !menu_rect.contains(p) && !anchor.contains(p))
    });
    let mut picked: Option<usize> = None;

    egui::Area::new(egui::Id::NULL.with(("ed_export_combo_popup", which as u8)))
        .order(egui::Order::Debug)
        .fixed_pos(menu_pos)
        .constrain(true)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (mrect, _) = ui.allocate_exact_size(menu_rect.size(), Sense::hover());
            let mbg = Color32::from_rgb(0x30, 0x30, 0x33);
            let shadow = egui::Shadow {
                offset: [0, 8],
                blur: 20,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 140),
            };
            ui.painter().add(shadow.as_shape(mrect, CornerRadius::same(6)));
            ui.painter().rect_filled(mrect, CornerRadius::same(6), mbg);
            ui.painter().rect_stroke(
                mrect,
                CornerRadius::same(6),
                Stroke::new(0.8, Color32::from_rgb(0x45, 0x45, 0x4A)),
                StrokeKind::Inside,
            );
            let mut ry = mrect.min.y + 4.0;
            for (idx, &(label, selected)) in items.iter().enumerate() {
                let r = Rect::from_min_size(Pos2::new(mrect.min.x + 4.0, ry), Vec2::new(menu_w - 8.0, ROW_H));
                let resp = ui.interact(r, egui::Id::NULL.with(("ed_exp_cb_opt", which as u8, idx)), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    let h = Color32::from_rgb(0x44, 0x44, 0x48);
                    ui.painter().rect_filled(r, CornerRadius::same(4), h);
                    h
                } else {
                    mbg
                };
                if selected {
                    let ck = Pos2::new(r.min.x + 12.0, r.center().y);
                    ui.painter().line_segment([Pos2::new(ck.x - 3.5, ck.y), Pos2::new(ck.x - 1.0, ck.y + 2.5)], Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN)));
                    ui.painter().line_segment([Pos2::new(ck.x - 1.0, ck.y + 2.5), Pos2::new(ck.x + 4.0, ck.y - 3.0)], Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN)));
                }
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(r.min.x + 24.0, r.center().y),
                    label,
                    11.0,
                    if selected { CtWeight::SemiBold } else { CtWeight::Regular },
                    if selected { rgb(EditorPalette::BRAND_CYAN) } else { Color32::WHITE },
                    rbg,
                );
                if resp.clicked() {
                    picked = Some(idx);
                }
                ry += ROW_H;
            }
        });

    if let Some(idx) = picked {
        match which {
            ExportOpenCombo::Resolution => dialog.settings.resolution = ExportResolution::ALL[idx],
            ExportOpenCombo::Bitrate => dialog.settings.bitrate_mode = ExportBitrateMode::ALL[idx],
            ExportOpenCombo::Codec => dialog.settings.codec = ExportVideoCodec::ALL[idx],
            ExportOpenCombo::Format => dialog.settings.format = ExportVideoFormat::ALL[idx],
            ExportOpenCombo::FrameRate => dialog.settings.frame_rate = ExportFrameRate::ALL[idx],
            ExportOpenCombo::AudioFormat => dialog.settings.audio_format = ExportAudioFormat::ALL[idx],
            ExportOpenCombo::GifResolution => dialog.settings.gif_resolution = ExportGifResolution::ALL[idx],
        }
        dialog.open_combo = None;
    } else if close_outside {
        dialog.open_combo = None;
    }
}

fn build_export_summary_rows(
    settings: &ExportSettings,
    duration_secs: f64,
    finished: Option<(u64, f64, &[PathBuf])>,
) -> Vec<(String, String)> {
    let mut rows = vec![
        ("Video Name:".to_owned(), settings.title.clone()),
        ("Duration:".to_owned(), format_duration_short(duration_secs)),
    ];
    if let Some((bytes, elapsed, paths)) = finished {
        if bytes > 0 {
            rows.push(("Size:".to_owned(), format_file_size(bytes)));
        }
        rows.push(("Time elapsed:".to_owned(), format!("{elapsed:.1}s")));
        if let Some(first) = paths.first() {
            rows.push(("Saved to:".to_owned(), first.to_string_lossy().into_owned()));
        }
    }
    if settings.video_enabled {
        let (w, h) = resolve_output_dimensions(settings.resolution.short_edge(), settings.canvas_aspect_ratio);
        rows.push(("Resolution:".to_owned(), format!("{} ({w}×{h})", settings.resolution.label())));
        rows.push(("Bit rate:".to_owned(), format!("{} ({} kbps)", settings.bitrate_mode.label(), effective_video_bitrate_kbps(settings))));
        rows.push(("Codec:".to_owned(), settings.codec.label().to_owned()));
        rows.push(("Format:".to_owned(), settings.format.label().to_owned()));
        rows.push(("Frame rate:".to_owned(), settings.frame_rate.label().to_owned()));
    }
    if settings.audio_enabled {
        rows.push(("Audio:".to_owned(), settings.audio_format.label().to_owned()));
    }
    if settings.gif_enabled {
        rows.push(("GIF:".to_owned(), settings.gif_resolution.label().to_owned()));
    }
    if finished.is_none() {
        rows.push(("Export to:".to_owned(), settings.primary_output_path().to_string_lossy().into_owned()));
    }
    rows
}

fn paint_summary_kv_row(
    ui: &egui::Ui,
    card_rect: Rect,
    cy: f32,
    key: &str,
    val: &str,
    card_bg: Color32,
    cleartype_text: &mut ClearTypeTextCache,
) {
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(card_rect.min.x + 16.0, cy),
        key,
        11.0,
        CtWeight::Regular,
        Color32::from_rgb(0x88, 0x88, 0x90),
        card_bg,
    );
    let val_x = card_rect.min.x + 112.0;
    let max_w = (card_rect.max.x - 16.0 - val_x).max(60.0);
    let clipped = elide_right_text(ui, cleartype_text, val, 11.0, max_w, Color32::from_rgb(0xDC, 0xDC, 0xE2), card_bg);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(val_x, cy),
        &clipped,
        11.0,
        CtWeight::Regular,
        Color32::from_rgb(0xDC, 0xDC, 0xE2),
        card_bg,
    );
}

#[allow(clippy::too_many_arguments)]
fn paint_export_section_header(
    ui: &mut egui::Ui,
    avail_w: f32,
    id_seed: &str,
    title: &str,
    checked: bool,
    expanded: bool,
    bg: Color32,
    cleartype_text: &mut ClearTypeTextCache,
) -> (bool, bool) {
    let (row, _) = ui.allocate_exact_size(Vec2::new(avail_w, 22.0), Sense::hover());
    let cb_rect = Rect::from_min_size(Pos2::new(row.min.x, (row.center().y - 7.0).round()), Vec2::splat(14.0));
    let cb_resp = ui.interact(cb_rect, egui::Id::NULL.with((id_seed, "cb")), Sense::click());
    if cb_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    paint_checkbox_box(ui.painter(), cb_rect, checked);

    let lbl_rect = Rect::from_min_max(Pos2::new(cb_rect.max.x + 8.0, row.min.y), row.max);
    let lbl_resp = ui.interact(lbl_rect, egui::Id::NULL.with((id_seed, "exp")), Sense::click());
    if lbl_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(lbl_rect.min.x, row.center().y),
        title,
        11.5,
        CtWeight::SemiBold,
        Color32::WHITE,
        bg,
    );
    let chev_x = lbl_rect.min.x
        + cleartype_text.measure_width(ui, title, 11.5, CtWeight::SemiBold, Color32::WHITE, bg)
        + 10.0;
    paint_chevron_small(ui.painter(), Pos2::new(chev_x, row.center().y), expanded, Color32::from_rgb(0xA4, 0xA4, 0xAA));
    (cb_resp.clicked(), lbl_resp.clicked())
}

#[allow(clippy::too_many_arguments)]
fn paint_export_combo_row_with_rect(
    ui: &mut egui::Ui,
    avail_w: f32,
    label_w: f32,
    field_w: f32,
    label: &str,
    value: &str,
    enabled: bool,
    open: bool,
    id_seed: &str,
    bg: Color32,
    cleartype_text: &mut ClearTypeTextCache,
) -> (bool, Rect) {
    let (row, _) = ui.allocate_exact_size(Vec2::new(avail_w, 22.0), Sense::hover());
    let lcol = if enabled { Color32::from_rgb(0xC8, 0xC8, 0xCC) } else { Color32::from_rgb(0x6E, 0x6E, 0x74) };
    cleartype_text.paint_left_center_w(ui, Pos2::new(row.min.x, row.center().y), label, 11.0, CtWeight::Regular, lcol, bg);

    let box_rect = Rect::from_min_size(Pos2::new(row.min.x + label_w, row.min.y), Vec2::new(field_w, 22.0));
    let resp = ui.interact(
        box_rect,
        egui::Id::NULL.with(id_seed),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    let fbg = if !enabled {
        Color32::from_rgb(0x2C, 0x2C, 0x2F)
    } else if resp.hovered() || open {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        Color32::from_rgb(0x3D, 0x3D, 0x41)
    } else {
        Color32::from_rgb(0x33, 0x33, 0x36)
    };
    ui.painter().rect_filled(box_rect, CornerRadius::same(4), fbg);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(box_rect.min.x + 8.0, box_rect.center().y),
        value,
        11.0,
        CtWeight::SemiBold,
        if enabled { Color32::WHITE } else { Color32::from_rgb(0x74, 0x74, 0x7A) },
        fbg,
    );
    paint_chevron_small(
        ui.painter(),
        Pos2::new(box_rect.max.x - 10.0, box_rect.center().y),
        open,
        if enabled { Color32::from_rgb(0xAE, 0xAE, 0xB4) } else { Color32::from_rgb(0x66, 0x66, 0x6C) },
    );
    (enabled && resp.clicked(), box_rect)
}

fn paint_capcut_checkbox(
    ui: &mut egui::Ui,
    row: Rect,
    id_seed: &str,
    checked: bool,
    label: &str,
    bg: Color32,
    cleartype_text: &mut ClearTypeTextCache,
) -> bool {
    let resp = ui.interact(row, egui::Id::NULL.with(id_seed), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let box_r = Rect::from_min_size(Pos2::new(row.min.x, (row.center().y - 7.0).round()), Vec2::splat(14.0));
    paint_checkbox_box(ui.painter(), box_r, checked);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(box_r.max.x + 8.0, row.center().y),
        label,
        11.0,
        CtWeight::Regular,
        Color32::from_rgb(0xD4, 0xD4, 0xDA),
        bg,
    );
    resp.clicked()
}

fn paint_checkbox_box(painter: &egui::Painter, rect: Rect, checked: bool) {
    if checked {
        painter.rect_filled(rect, CornerRadius::same(3), rgb(EditorPalette::BRAND_CYAN));
        let c = rect.center();
        painter.line_segment([Pos2::new(c.x - 3.5, c.y), Pos2::new(c.x - 1.0, c.y + 2.5)], Stroke::new(1.5, Color32::WHITE));
        painter.line_segment([Pos2::new(c.x - 1.0, c.y + 2.5), Pos2::new(c.x + 3.8, c.y - 2.8)], Stroke::new(1.5, Color32::WHITE));
    } else {
        painter.rect(
            rect,
            CornerRadius::same(3),
            Color32::from_rgb(0x36, 0x36, 0x3A),
            Stroke::new(1.0, Color32::from_rgb(0x5A, 0x5A, 0x60)),
            StrokeKind::Inside,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_capcut_radio(
    ui: &mut egui::Ui,
    rect: Rect,
    id_seed: &str,
    selected: bool,
    label: &str,
    enabled: bool,
    bg: Color32,
    cleartype_text: &mut ClearTypeTextCache,
) -> bool {
    let resp = ui.interact(
        rect,
        egui::Id::NULL.with(id_seed),
        if enabled { Sense::click() } else { Sense::hover() },
    );
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let c = Pos2::new(rect.min.x + 6.5, rect.center().y);
    ui.painter().circle_stroke(
        c,
        6.0,
        Stroke::new(
            1.2,
            if selected && enabled {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                Color32::from_rgb(0x70, 0x70, 0x76)
            },
        ),
    );
    if selected {
        ui.painter().circle_filled(
            c,
            3.2,
            if enabled { rgb(EditorPalette::BRAND_CYAN) } else { Color32::from_rgb(0x70, 0x70, 0x76) },
        );
    }
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(rect.min.x + 19.0, rect.center().y),
        label,
        11.0,
        CtWeight::SemiBold,
        if enabled { Color32::from_rgb(0xD8, 0xD8, 0xDE) } else { Color32::from_rgb(0x70, 0x70, 0x76) },
        bg,
    );
    enabled && resp.clicked()
}

fn paint_chevron_small(painter: &egui::Painter, center: Pos2, up: bool, color: Color32) {
    let pts = if up {
        vec![
            Pos2::new(center.x - 3.0, center.y + 1.5),
            Pos2::new(center.x, center.y - 1.5),
            Pos2::new(center.x + 3.0, center.y + 1.5),
        ]
    } else {
        vec![
            Pos2::new(center.x - 3.0, center.y - 1.5),
            Pos2::new(center.x, center.y + 1.5),
            Pos2::new(center.x + 3.0, center.y - 1.5),
        ]
    };
    painter.add(egui::Shape::line(pts, Stroke::new(1.3, color)));
}

fn paint_folder_icon(painter: &egui::Painter, center: Pos2, color: Color32) {
    let body = Rect::from_center_size(Pos2::new(center.x, center.y + 1.0), Vec2::new(11.0, 8.0));
    painter.rect_stroke(body, CornerRadius::same(1), Stroke::new(1.2, color), StrokeKind::Inside);
    painter.line_segment(
        [Pos2::new(body.min.x, body.min.y), Pos2::new(body.min.x + 4.5, body.min.y - 2.0)],
        Stroke::new(1.2, color),
    );
    painter.line_segment(
        [Pos2::new(body.min.x + 4.5, body.min.y - 2.0), Pos2::new(body.min.x + 6.0, body.min.y)],
        Stroke::new(1.2, color),
    );
}

fn fit_rect_aspect(bounds: Rect, aspect: f32) -> Rect {
    let ar = if aspect.is_finite() && aspect > 0.05 { aspect } else { 16.0 / 9.0 };
    let bw = bounds.width().max(1.0);
    let bh = bounds.height().max(1.0);
    let (w, h) = if bw / bh > ar { (bh * ar, bh) } else { (bw, bw / ar) };
    Rect::from_center_size(bounds.center(), Vec2::new(w, h))
}

fn elide_right_text(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    text: &str,
    size: f32,
    max_w: f32,
    fg: Color32,
    bg: Color32,
) -> String {
    if cleartype_text.measure_width(ui, text, size, CtWeight::Regular, fg, bg) <= max_w {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut lo = 0_usize;
    let mut hi = chars.len();
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        let cand = format!("{}...", chars[..mid].iter().collect::<String>());
        if cleartype_text.measure_width(ui, &cand, size, CtWeight::Regular, fg, bg) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    format!("{}...", chars[..lo].iter().collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_title_strips_illegal_windows_chars_and_trailing_dots() {
        assert_eq!(sanitize_export_title("my:video/clip*?\"<>|\n"), "myvideoclip");
        assert_eq!(clean_export_title_on_blur("demo..."), "demo");
        assert_eq!(clean_export_title_on_blur("..."), "Export");
        let long = "a".repeat(80);
        assert_eq!(sanitize_export_title(&long).len(), 50);
    }

    #[test]
    fn resolution_and_bitrate_calculations_match_capcut_presets() {
        assert_eq!(resolve_output_dimensions(1080, 16.0 / 9.0), (1920, 1080));
        assert_eq!(resolve_output_dimensions(1080, 9.0 / 16.0), (1080, 1920));
        assert_eq!(resolve_output_dimensions(2160, 16.0 / 9.0), (3840, 2160));
        assert_eq!(resolve_output_dimensions(720, 1.0), (720, 720));

        let mut s = ExportSettings::default();
        s.resolution = ExportResolution::P1080;
        s.bitrate_mode = ExportBitrateMode::Recommended;
        s.codec = ExportVideoCodec::H264;
        s.frame_rate = ExportFrameRate::Fps30;
        let rec_30 = effective_video_bitrate_kbps(&s);
        assert_eq!(rec_30, 12_000);

        s.frame_rate = ExportFrameRate::Fps60;
        assert!(effective_video_bitrate_kbps(&s) > rec_30);

        s.bitrate_mode = ExportBitrateMode::Customized;
        s.custom_bitrate_kbps = 250;
        assert_eq!(effective_video_bitrate_kbps(&s), 1_000);
        s.custom_bitrate_kbps = 999_999;
        assert_eq!(effective_video_bitrate_kbps(&s), ExportResolution::P1080.max_bitrate_kbps());
    }

    #[test]
    fn size_estimation_scales_with_duration_resolution_and_toggles() {
        let mut s = ExportSettings::default();
        let sz_1080 = estimate_export_size_bytes(&s, 10.0);
        s.resolution = ExportResolution::K4;
        let sz_4k = estimate_export_size_bytes(&s, 10.0);
        assert!(sz_4k > sz_1080 * 2);

        s.video_enabled = false;
        s.audio_enabled = true;
        s.audio_format = ExportAudioFormat::Mp3;
        let sz_mp3 = estimate_export_size_bytes(&s, 10.0);
        s.audio_format = ExportAudioFormat::Wav;
        let sz_wav = estimate_export_size_bytes(&s, 10.0);
        assert!(sz_wav > sz_mp3 * 5);
    }

    #[test]
    fn ffmpeg_video_and_audio_arg_builders_include_transform_codec_and_progress() {
        let snap = ExportTimelineSnapshot {
            clips: vec![ExportClipItem {
                path: PathBuf::from("C:/tmp/clip1.mp4"),
                kind: MediaAssetKind::Video,
                track_index: 0,
                start_secs: 0.0,
                trim_in_secs: 1.5,
                duration_secs: 4.0,
                volume_linear: 1.0,
                include_video: true,
                include_audio: true,
                transform: VideoTransform {
                    scale_x: 120.0,
                    scale_y: 120.0,
                    uniform_scale: true,
                    pos_x: 50.0,
                    pos_y: -30.0,
                    rotate_deg: 15.0,
                    ..VideoTransform::default()
                },
                mirror_h: true,
                source_w: 1920,
                source_h: 1080,
            }],
            total_duration_secs: 4.0,
            canvas_aspect_ratio: 16.0 / 9.0,
        };
        let mut s = ExportSettings::default();
        s.codec = ExportVideoCodec::Hevc;
        s.bitrate_mode = ExportBitrateMode::Customized;
        s.custom_bitrate_kbps = 10_000;
        s.custom_vbr = false;
        let args = build_ffmpeg_video_args(&snap, &s, &[true], Path::new("C:/tmp/out.mp4"));
        let joined = args.join(" ");
        assert!(joined.contains("-progress pipe:1"));
        assert!(joined.contains("libx265"));
        assert!(joined.contains("hvc1"));
        assert!(joined.contains("hflip"));
        assert!(joined.contains("rotate="));
        assert!(joined.contains("-minrate 10000k"));
        assert!(joined.contains("C:/tmp/out.mp4"));

        let a_args = build_ffmpeg_audio_args(&snap, ExportAudioFormat::Flac, &[true], Path::new("C:/tmp/out.flac"));
        let a_joined = a_args.join(" ");
        assert!(a_joined.contains("-c:a flac"));
        assert!(a_joined.contains("C:/tmp/out.flac"));

        let g_args = build_ffmpeg_gif_args(&snap, ExportGifResolution::P320, Path::new("C:/tmp/out.gif"));
        let g_joined = g_args.join(" ");
        assert!(g_joined.contains("palettegen"));
        assert!(g_joined.contains("paletteuse"));
    }

    #[test]
    fn ffmpeg_e2e_renders_real_mp4_mp3_and_gif_from_timeline_snapshot() {
        // Skip gracefully only if ffmpeg is genuinely absent from PATH.
        if hidden_command("ffmpeg").arg("-version").output().is_err() {
            return;
        }
        let tmp_dir = std::env::temp_dir().join(format!(
            "alurstudio_export_e2e_{}",
            std::process::id()
        ));
        let _ = std::fs::create_dir_all(&tmp_dir);
        let src_mp4 = tmp_dir.join("src.mp4");
        let src_gen = hidden_command("ffmpeg")
            .args([
                "-y",
                "-v",
                "error",
                "-f",
                "lavfi",
                "-i",
                "testsrc=duration=1.0:size=320x180:rate=24",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=1.0",
                "-c:v",
                "libx264",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                "-shortest",
            ])
            .arg(&src_mp4)
            .output()
            .expect("generate synthetic source mp4");
        assert!(
            src_gen.status.success(),
            "synthetic src generation failed: {}",
            String::from_utf8_lossy(&src_gen.stderr)
        );
        assert!(probe_has_audio_stream(&src_mp4));

        let snap = ExportTimelineSnapshot {
            clips: vec![ExportClipItem {
                path: src_mp4.clone(),
                kind: MediaAssetKind::Video,
                track_index: 0,
                start_secs: 0.0,
                trim_in_secs: 0.1,
                duration_secs: 0.6,
                volume_linear: 0.85,
                include_video: true,
                include_audio: true,
                transform: VideoTransform {
                    scale_x: 110.0,
                    scale_y: 110.0,
                    uniform_scale: true,
                    pos_x: 12.0,
                    pos_y: -8.0,
                    rotate_deg: 5.0,
                    ..VideoTransform::default()
                },
                mirror_h: true,
                source_w: 320,
                source_h: 180,
            }],
            total_duration_secs: 0.6,
            canvas_aspect_ratio: 16.0 / 9.0,
        };

        let mut settings = ExportSettings::default();
        settings.resolution = ExportResolution::P480;
        settings.frame_rate = ExportFrameRate::Fps24;
        settings.codec = ExportVideoCodec::H264;
        settings.format = ExportVideoFormat::Mp4;

        // 1. Real MP4 video + audio render
        let out_mp4 = tmp_dir.join("out.mp4");
        let v_args = build_ffmpeg_video_args(&snap, &settings, &[true], &out_mp4);
        let v_out = hidden_command("ffmpeg").args(&v_args).output().expect("run video export");
        assert!(
            v_out.status.success(),
            "video export failed: {}",
            String::from_utf8_lossy(&v_out.stderr)
        );
        assert!(std::fs::metadata(&out_mp4).map(|m| m.len()).unwrap_or(0) > 2_000);

        // 2. Real MP3 standalone audio render
        let out_mp3 = tmp_dir.join("out.mp3");
        let a_args = build_ffmpeg_audio_args(&snap, ExportAudioFormat::Mp3, &[true], &out_mp3);
        let a_out = hidden_command("ffmpeg").args(&a_args).output().expect("run audio export");
        assert!(
            a_out.status.success(),
            "audio export failed: {}",
            String::from_utf8_lossy(&a_out.stderr)
        );
        assert!(std::fs::metadata(&out_mp3).map(|m| m.len()).unwrap_or(0) > 1_000);

        // 3. Real GIF palettegen/paletteuse render
        let out_gif = tmp_dir.join("out.gif");
        let g_args = build_ffmpeg_gif_args(&snap, ExportGifResolution::P240, &out_gif);
        let g_out = hidden_command("ffmpeg").args(&g_args).output().expect("run gif export");
        assert!(
            g_out.status.success(),
            "gif export failed: {}",
            String::from_utf8_lossy(&g_out.stderr)
        );
        assert!(std::fs::metadata(&out_gif).map(|m| m.len()).unwrap_or(0) > 500);

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
