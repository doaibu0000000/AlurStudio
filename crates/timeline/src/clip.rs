use capcut_core::editor::{
    TransformKeyframes, VideoBlendSettings, VideoEnhanceQualityLevel, VideoOpticalFlowFps,
    VideoReduceNoiseLevel, VideoStabilizeLevel, VideoTransform,
};

/// Minimum Timeline clip audio volume in dB (`MainTimeLineSegmentVideo.qml` L1602: `volumeDown: -60`, displayed as `-∞dB`).
pub const VOLUME_DB_MIN: f32 = -60.0;
/// Maximum Timeline clip audio volume in dB (`MainTimeLineSegmentVideo.qml` L1601: `volumeUp: 20`).
pub const VOLUME_DB_MAX: f32 = 20.0;

/// Per-clip CapCut 10.0 quick-toolbar effect/transform/audio toggles (`MainTimeLineToolBar.qml`
/// + `MainTimelineToolbarPopup.qml`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClipQuickTools {
    /// Horizontal mirror flip (`Mirror`, `mirror_1.svg`).
    pub mirror_h: bool,
    /// Reverse playback toggle (`Reverse`, `reverse_1.svg`).
    pub reversed: bool,
    /// Optional fixed source timestamp when this segment is a Freeze frame (`Freeze`, `freeze_1.svg`).
    pub frozen_frame_secs: Option<f64>,
    /// Auto background removal (`Remove background`, `auto_removal2.svg`).
    pub auto_removal: bool,
    /// Feather slider (`0..=100`, default `0`) when `auto_removal` is ON.
    pub auto_removal_feather: u8,
    /// Expand slider (`-20..=20`, default `0`) when `auto_removal` is ON.
    pub auto_removal_expand: i8,
    /// Auto color adjust (`Auto adjust`, `auto_adjust2.svg`).
    pub auto_adjust: bool,
    /// Auto adjust intensity (`0..=100`, default `50`).
    pub auto_adjust_intensity: u8,
    /// Video stabilization (`Enhance visuals` -> `Stabilize`).
    pub stabilize: bool,
    /// Video stabilization level (`Video > Basic > Stabilize > Level`).
    pub stabilize_level: VideoStabilizeLevel,
    /// Image/video quality enhancement (`Enhance visuals` / `Enhance quality`).
    pub enhance_quality: bool,
    /// Enhance quality preset (`Video > Basic > Enhance quality > Level`).
    pub enhance_quality_level: VideoEnhanceQualityLevel,
    /// Video image noise reduction (`Video > Basic > Reduce image noise`).
    pub reduce_image_noise: bool,
    /// Video image noise reduction level (`Weak` / `Strong`).
    pub reduce_image_noise_level: VideoReduceNoiseLevel,
    /// Video optical flow frame interpolation (`Video > Basic > Optical flow`).
    pub optical_flow: bool,
    /// Video optical flow target frame rate (`30 fps` / `50 fps` / `60 fps`).
    pub optical_flow_fps: VideoOpticalFlowFps,
    /// Audio has been detached from this video clip (`Extract audio`).
    pub audio_extracted: bool,
    /// Companion extracted audio clip ID on an overlay track so restoring audio removes it cleanly.
    pub extracted_audio_clip_id: Option<u64>,
    /// When `true`, this clip is an extracted audio-only segment referencing a Video asset's audio track.
    pub is_extracted_audio: bool,
    /// Vocal isolation toggle (`Isolate voice` / `Vocal isolation`).
    pub vocal_isolation: bool,
    /// `true` = Keep vocal, `false` = Remove vocal (CapCut `MainTimelineToolbarPopup.qml` default `Keep vocal`).
    pub vocal_isolation_keep: bool,
    /// Audio noise reduction (`Enhance audio` / `Reduce noise`).
    pub reduce_noise: bool,
    /// Studio voice enhancement (`Enhance audio` / `Enhance voice`).
    pub enhance_voice: bool,
    /// Loudness normalization (`Enhance audio` / `Normalize loudness`).
    pub normalize_loudness: bool,
    /// Audio auto-beat mode (`Auto mark beats`: `None`, `Some(0)` = Beats 1, `Some(1)` = Beats 2, `Some(2)` = Melody).
    pub ai_beat_mode: Option<u8>,
}

impl Default for ClipQuickTools {
    fn default() -> Self {
        Self {
            mirror_h: false,
            reversed: false,
            frozen_frame_secs: None,
            auto_removal: false,
            auto_removal_feather: 0,
            auto_removal_expand: 0,
            auto_adjust: false,
            auto_adjust_intensity: 50,
            stabilize: false,
            stabilize_level: VideoStabilizeLevel::Recommended,
            enhance_quality: false,
            enhance_quality_level: VideoEnhanceQualityLevel::Uhd,
            reduce_image_noise: false,
            reduce_image_noise_level: VideoReduceNoiseLevel::Weak,
            optical_flow: false,
            optical_flow_fps: VideoOpticalFlowFps::Fps50,
            audio_extracted: false,
            extracted_audio_clip_id: None,
            is_extracted_audio: false,
            vocal_isolation: false,
            vocal_isolation_keep: true,
            reduce_noise: false,
            enhance_voice: false,
            normalize_loudness: false,
            ai_beat_mode: None,
        }
    }
}

impl ClipQuickTools {
    /// Returns `true` when either `Stabilize` or `Enhance quality` is ON (`enhance_quality_tools_on2.svg`).
    #[must_use]
    pub const fn enhance_visuals_active(&self) -> bool {
        self.stabilize || self.enhance_quality
    }

    /// Returns `true` when either `Extract audio` or `Isolate voice` is ON (`extract_audio_on2.svg`).
    #[must_use]
    pub const fn extract_audio_group_active(&self) -> bool {
        self.audio_extracted || self.vocal_isolation
    }

    /// Returns `true` when any audio enhancement feature is ON (`enhance_audio_on2.svg`).
    #[must_use]
    pub const fn enhance_audio_active(&self) -> bool {
        self.reduce_noise || self.enhance_voice || self.normalize_loudness
    }
}

/// A single control point along a clip's variable/curve speed envelope (`Speed > Curve`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedCurvePoint {
    /// Normalized position along clip duration (`0.0..=1.0`).
    pub t: f32,
    /// Playback speed multiplier (`0.1..=10.0`, default `1.0`).
    pub speed: f32,
}

/// Non-destructive normalized crop rectangle (`Edit > Crop`, `0.0..=1.0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClipCropRect {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

impl Default for ClipCropRect {
    fn default() -> Self {
        Self {
            left: 0.0,
            top: 0.0,
            right: 1.0,
            bottom: 1.0,
        }
    }
}

impl ClipCropRect {
    /// Returns `true` when the crop covers the entire frame with no inset.
    #[must_use]
    pub fn is_full(self) -> bool {
        self.left <= 1e-4
            && self.top <= 1e-4
            && self.right >= 1.0 - 1e-4
            && self.bottom >= 1.0 - 1e-4
    }

    /// Computes a centered crop rectangle for target aspect ratio `target_aspect = w / h`
    /// inside a source frame of aspect ratio `source_aspect = src_w / src_h`.
    #[must_use]
    pub fn centered_for_aspect(source_aspect: f32, target_aspect: f32) -> Self {
        if source_aspect <= 1e-4 || target_aspect <= 1e-4 {
            return Self::default();
        }
        if (source_aspect - target_aspect).abs() <= 1e-3 {
            return Self::default();
        }
        if target_aspect < source_aspect {
            let w_norm = (target_aspect / source_aspect).clamp(0.1, 1.0);
            let pad = (1.0 - w_norm) * 0.5;
            Self {
                left: pad,
                top: 0.0,
                right: 1.0 - pad,
                bottom: 1.0,
            }
        } else {
            let h_norm = (source_aspect / target_aspect).clamp(0.1, 1.0);
            let pad = (1.0 - h_norm) * 0.5;
            Self {
                left: 0.0,
                top: pad,
                right: 1.0,
                bottom: 1.0 - pad,
            }
        }
    }
}

/// Extended CapCut 10.0 per-clip metadata powering Timeline clip context menu operations:
/// `Group`/`Ungroup`, `Create compound clip (subproject)`, `Create multi-camera clip`,
/// `Edit > Crop`, `Restore LUT`, `Edit effects`, and `Show variable speed animation`.
#[derive(Debug, Clone, PartialEq)]
pub struct ClipExtendedMeta {
    /// Shared group ID assigned by `Group` (`Ctrl+G`).
    pub group_id: Option<u64>,
    /// Nested child clips when this clip is a Compound Clip (`Alt+G`), with `start_secs`
    /// stored relative to the compound clip's `start_secs`.
    pub compound_children: Vec<TimelineClip>,
    /// Optional label override shown on the Timeline clip header (e.g. `"Compound clip 1"`).
    pub custom_label: Option<String>,
    /// Multi-camera angle clips when created via `Create multi-camera clip`.
    pub multicam_angles: Vec<TimelineClip>,
    /// Active camera angle index into `multicam_angles`.
    pub active_multicam_idx: usize,
    /// Non-destructive crop rectangle (`Edit > Crop`).
    pub crop: ClipCropRect,
    /// Whether variable/curve speed is enabled on this clip (`Shift+B` / `Speed > Curve`).
    pub speed_curve_enabled: bool,
    /// Control points for variable speed animation (`t in 0..=1`, `speed in 0.1..=10.0`).
    pub speed_curve_points: Vec<SpeedCurvePoint>,
    /// Uniform speed rate multiplier (`0.1..=100.0`, default `1.0`).
    pub speed_rate: f32,
    /// Per-clip `Restore LUT` display name (`None` = unapplied).
    pub restore_lut: Option<String>,
    /// Active applied effect/filter labels (e.g. `"AI edit: Cinematic"`, `"Relight"`).
    pub active_effects: Vec<String>,
}

impl Default for ClipExtendedMeta {
    fn default() -> Self {
        Self {
            group_id: None,
            compound_children: Vec::new(),
            custom_label: None,
            multicam_angles: Vec::new(),
            active_multicam_idx: 0,
            crop: ClipCropRect::default(),
            speed_curve_enabled: false,
            speed_curve_points: Vec::new(),
            speed_rate: 1.0,
            restore_lut: None,
            active_effects: Vec::new(),
        }
    }
}

impl ClipExtendedMeta {
    /// Clones inheritable visual/speed/effect metadata for the right half of a split clip
    /// (without duplicating nested compound children ownership).
    #[must_use]
    pub fn clone_for_split(&self) -> Self {
        Self {
            group_id: self.group_id,
            compound_children: Vec::new(),
            custom_label: self.custom_label.clone(),
            multicam_angles: self.multicam_angles.clone(),
            active_multicam_idx: self.active_multicam_idx,
            crop: self.crop,
            speed_curve_enabled: self.speed_curve_enabled,
            speed_curve_points: self.speed_curve_points.clone(),
            speed_rate: self.speed_rate,
            restore_lut: self.restore_lut.clone(),
            active_effects: self.active_effects.clone(),
        }
    }
}

/// A placed clip segment on the Timeline (`0` = main video track, `1..` = overlay video tracks
/// stacked upward above the main track matching `MainTimeLineVideoTrack.qml`).
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineClip {
    pub id: u64,
    pub media_id: u64,
    /// Video track index (`0` = main track at bottom, `1, 2, ...` = overlay tracks stacked upward).
    pub track_index: usize,
    pub start_secs: f64,
    pub trim_in_secs: f64,
    pub trim_out_secs: f64,
    pub transform: VideoTransform,
    /// Per-clip Transform & Blend keyframes (`Scale X/Y`, `Position X/Y`, `Rotate`, `Opacity`).
    pub transform_keyframes: TransformKeyframes,
    /// CapCut 10.0 `Video > Basic > Blend` settings (`enabled`, `mode`, `opacity`).
    pub blend: VideoBlendSettings,
    /// Audio clip volume gain in dB (`-60.0` = `-∞dB` mute .. `+20.0dB`, default `0.0dB`).
    pub volume_db: f32,
    /// When `true`, the clip is deactivated (`V`: `Activate/Deactivate clip`) — dimmed on the
    /// Timeline and excluded from Player video & audio output without deleting it.
    pub disabled: bool,
    /// Per-clip CapCut 10.0 quick-toolbar flags & parameters.
    pub quick_tools: ClipQuickTools,
    /// Extended CapCut 10.0 clip metadata (group, compound, multicam, crop, speed curve, LUT, effects).
    pub meta: ClipExtendedMeta,
}

impl TimelineClip {
    /// Returns `true` when this clip wraps nested child clips (`Create compound clip (subproject)`).
    #[must_use]
    pub fn is_compound(&self) -> bool {
        !self.meta.compound_children.is_empty()
    }

    /// Returns `true` when this clip is a multi-camera clip (`>= 2` angles).
    #[must_use]
    pub fn is_multicam(&self) -> bool {
        self.meta.multicam_angles.len() >= 2
    }

    /// Returns `true` when the clip has any active visual/video effects or adjustments (`Edit effects`).
    #[must_use]
    pub fn has_active_effects(&self) -> bool {
        self.quick_tools.auto_adjust
            || self.quick_tools.auto_removal
            || self.quick_tools.stabilize
            || self.quick_tools.enhance_quality
            || self.quick_tools.reduce_image_noise
            || self.quick_tools.optical_flow
            || self.meta.restore_lut.is_some()
            || !self.meta.active_effects.is_empty()
            || !self.meta.crop.is_full()
    }

    /// Returns `true` when variable/curve speed is enabled (`Show variable speed animation`).
    #[must_use]
    pub fn has_variable_speed(&self) -> bool {
        self.meta.speed_curve_enabled && self.meta.speed_curve_points.len() >= 2
    }

    /// Evaluates the clip's instantaneous playback speed multiplier at normalized position `norm_t` (`0..=1`).
    #[must_use]
    pub fn effective_speed_at(&self, norm_t: f32) -> f32 {
        if !self.has_variable_speed() {
            return self.meta.speed_rate.clamp(0.1, 100.0);
        }
        let t = norm_t.clamp(0.0, 1.0);
        let pts = &self.meta.speed_curve_points;
        if t <= pts[0].t {
            return pts[0].speed.clamp(0.1, 10.0);
        }
        for win in pts.windows(2) {
            if t <= win[1].t {
                let span = (win[1].t - win[0].t).max(1e-5);
                let u = ((t - win[0].t) / span).clamp(0.0, 1.0);
                return (win[0].speed + (win[1].speed - win[0].speed) * u).clamp(0.1, 10.0);
            }
        }
        pts.last().map_or(1.0, |p| p.speed.clamp(0.1, 10.0))
    }
    /// Active duration of the clip on the Timeline.
    #[must_use]
    pub fn duration_secs(&self) -> f64 {
        (self.trim_out_secs - self.trim_in_secs).max(0.1)
    }

    /// Timeline end timestamp (`start_secs + duration_secs`).
    #[must_use]
    pub fn end_secs(&self) -> f64 {
        self.start_secs + self.duration_secs()
    }

    /// Clip-local offset in seconds clamped to `[0.0, duration_secs()]`.
    #[must_use]
    pub fn local_offset_secs(&self, timeline_secs: f64) -> f64 {
        (timeline_secs - self.start_secs).clamp(0.0, self.duration_secs())
    }

    /// Evaluates the clip's effective `VideoTransform` at `timeline_secs` (interpolating any
    /// active Transform keyframes on `Scale X/Y`, `Position X/Y`, and `Rotate`).
    #[must_use]
    pub fn effective_transform_at(&self, timeline_secs: f64) -> VideoTransform {
        if self.transform_keyframes.is_empty() {
            self.transform
        } else {
            self.transform_keyframes
                .evaluate_transform(self.transform, self.local_offset_secs(timeline_secs))
        }
    }

    /// Evaluates the clip's effective `VideoBlendSettings` at `timeline_secs`
    /// (interpolating any active `Opacity` / `KFTypeAlpha` keyframes).
    #[must_use]
    pub fn effective_blend_at(&self, timeline_secs: f64) -> VideoBlendSettings {
        if self.transform_keyframes.opacity.is_empty() {
            self.blend
        } else {
            VideoBlendSettings {
                enabled: self.blend.enabled,
                mode: self.blend.mode,
                opacity: self
                    .transform_keyframes
                    .evaluate_opacity(self.blend.opacity, self.local_offset_secs(timeline_secs)),
            }
        }
    }

    /// Linear PCM amplitude multiplier derived from `volume_db` (`-60.0dB` -> `0.0` true mute,
    /// `0.0dB` -> `1.0`, `+20.0dB` -> `10.0`).
    #[must_use]
    pub fn volume_linear_gain(&self) -> f32 {
        if self.volume_db <= VOLUME_DB_MIN + 1e-3 {
            0.0
        } else {
            10.0_f32.powf(self.volume_db.clamp(VOLUME_DB_MIN, VOLUME_DB_MAX) / 20.0)
        }
    }
}

/// CapCut 10.0 `Text > Basic > Case` transformation (`TT`, `tt`, `Tt`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CaptionCaseMode {
    #[default]
    Original,
    Upper,
    Lower,
    Title,
}

/// Minimum uniform scale factor for Player caption transform (`EditControl.qml` corner dots).
pub const CAPTION_SCALE_MIN: f32 = 0.2;
/// Maximum uniform scale factor for Player caption transform (`EditControl.qml` corner dots).
pub const CAPTION_SCALE_MAX: f32 = 5.0;
/// Minimum explicit caption wrap width relative to Player canvas width (`leftHandle`/`rightHandle`).
pub const CAPTION_FIXED_WIDTH_MIN_NORM: f32 = 0.08;
/// Maximum explicit caption wrap width relative to Player canvas width (`leftHandle`/`rightHandle`).
pub const CAPTION_FIXED_WIDTH_MAX_NORM: f32 = 1.80;

/// CapCut 10.0 `Captions > Text > Basic` styling state (`frame_032.png`, `frame_038.png`).
#[derive(Debug, Clone, PartialEq)]
pub struct CaptionStyle {
    pub apply_to_all: bool,
    pub font_family: String,
    pub font_size: f32,
    pub bold: bool,
    pub underline: bool,
    pub italic: bool,
    pub case_mode: CaptionCaseMode,
    /// Normalized offset `(dx, dy)` relative to player frame size for interactive Player drag.
    pub pos_offset_norm: [f32; 2],
    /// Uniform visual scale factor (`1.0` = 100%, modified by Player corner dots `dotRT`/`dotLB`/`dotRB`).
    pub scale: f32,
    /// Optional explicit wrap-box width relative to player frame width (at `scale == 1.0`),
    /// set when dragging CapCut's left/right vertical white pill handles (`fixedWidthUndo`).
    pub fixed_width_norm: Option<f32>,
    pub rotation_deg: f32,
}

impl Default for CaptionStyle {
    fn default() -> Self {
        Self {
            apply_to_all: true,
            font_family: "System".to_owned(),
            font_size: 10.0,
            bold: false,
            underline: false,
            italic: false,
            case_mode: CaptionCaseMode::Original,
            pos_offset_norm: [0.0, 0.0],
            scale: 1.0,
            fixed_width_norm: None,
            rotation_deg: 0.0,
        }
    }
}

impl CaptionStyle {
    /// Applies the active `Case` (`TT` / `tt` / `Tt`) transformation to a caption string.
    #[must_use]
    pub fn transform_text(&self, raw: &str) -> String {
        match self.case_mode {
            CaptionCaseMode::Original => raw.to_owned(),
            CaptionCaseMode::Upper => raw.to_uppercase(),
            CaptionCaseMode::Lower => raw.to_lowercase(),
            CaptionCaseMode::Title => raw
                .split_whitespace()
                .map(|w| {
                    let mut chars = w.chars();
                    match chars.next() {
                        Some(first) => {
                            let mut s = first.to_uppercase().to_string();
                            s.push_str(&chars.as_str().to_lowercase());
                            s
                        }
                        None => String::new(),
                    }
                })
                .collect::<Vec<_>>()
                .join(" "),
        }
    }
}

/// A timed caption/subtitle segment on the Timeline (`LVColor.Track_Brown` `#9C4937` bar,
/// matching CapCut 10.0 `Auto captions` / `Auto lyrics` / `Local captions`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct CaptionClip {
    pub id: u64,
    /// Caption lane (`0` = primary subtitle track above video tracks; `1+` stacked lanes).
    pub lane_index: usize,
    pub start_secs: f64,
    pub end_secs: f64,
    /// Primary caption line (recognized speech or imported subtitle text).
    pub text: String,
    /// Optional translated second subtitle line when `Bilingual captions` is active.
    pub bilingual_text: Option<String>,
    /// Filler words detected in `text` when `Identify filler words` is enabled.
    pub filler_words: Vec<String>,
    /// 0-based whitespace-token indices in `text` currently marked for one-click deletion
    /// in CapCut 10.0 `FilterWordsView` (`Remove filler words`).
    pub filler_word_indices: Vec<usize>,
    /// Spoken language label used during recognition or import (e.g., `"Auto detect"`, `"English"`).
    pub spoken_language: String,
    pub hidden: bool,
    /// Optional per-clip Player position offset override when `Apply to all` is OFF.
    pub pos_offset_norm: Option<[f32; 2]>,
    /// Optional per-clip uniform Player scale override when `Apply to all` is OFF.
    pub scale: Option<f32>,
    /// Optional per-clip Player fixed wrap-width override when `Apply to all` is OFF.
    pub fixed_width_norm: Option<f32>,
    /// Optional per-clip Player rotation override in degrees when `Apply to all` is OFF.
    pub rotation_deg: Option<f32>,
}

impl CaptionClip {
    #[must_use]
    pub fn duration_secs(&self) -> f64 {
        (self.end_secs - self.start_secs).max(0.1)
    }

    #[must_use]
    pub fn contains_time(&self, timeline_secs: f64) -> bool {
        !self.hidden && timeline_secs >= self.start_secs - 1e-6 && timeline_secs < self.end_secs
    }

    #[must_use]
    pub fn effective_pos_offset(&self, style: &CaptionStyle) -> [f32; 2] {
        self.pos_offset_norm.unwrap_or(style.pos_offset_norm)
    }

    #[must_use]
    pub fn effective_scale(&self, style: &CaptionStyle) -> f32 {
        self.scale
            .unwrap_or(style.scale)
            .clamp(CAPTION_SCALE_MIN, CAPTION_SCALE_MAX)
    }

    #[must_use]
    pub fn effective_fixed_width_norm(&self, style: &CaptionStyle) -> Option<f32> {
        self.fixed_width_norm
            .or(style.fixed_width_norm)
            .map(|w| w.clamp(CAPTION_FIXED_WIDTH_MIN_NORM, CAPTION_FIXED_WIDTH_MAX_NORM))
    }

    #[must_use]
    pub fn effective_rotation_deg(&self, style: &CaptionStyle) -> f32 {
        self.rotation_deg.unwrap_or(style.rotation_deg)
    }
}

/// Formats seconds into SRT timestamp `HH:MM:SS,mmm`.
#[must_use]
pub fn format_srt_timestamp(secs: f64) -> String {
    let total_ms = (secs.max(0.0) * 1000.0).round() as u64;
    let h = total_ms / 3_600_000;
    let m = (total_ms % 3_600_000) / 60_000;
    let s = (total_ms % 60_000) / 1_000;
    let ms = total_ms % 1_000;
    format!("{h:02}:{m:02}:{s:02},{ms:03}")
}

/// Formats timeline caption clips as standard UTF-8 `.srt` subtitle content matching CapCut 10.0
/// `TESrtSubtitleWriter::writeSubtitle` (`cccreator.dll` `0x1808eff40`) + `SubtitleManagerImpl`
/// (`videoeditor.dll` `0x1816271f2`): skips hidden and empty/whitespace-only clips, sorts
/// chronologically, writes 1-based indices with `HH:MM:SS,mmm --> HH:MM:SS,mmm`, primary (+ optional
/// bilingual) lines, and a blank line separator after each cue.
#[must_use]
pub fn format_captions_as_srt(clips: &[CaptionClip]) -> String {
    let mut sorted: Vec<&CaptionClip> = clips
        .iter()
        .filter(|c| !c.hidden && !c.text.trim().is_empty())
        .collect();
    sorted.sort_by(|a, b| {
        a.start_secs
            .total_cmp(&b.start_secs)
            .then_with(|| a.end_secs.total_cmp(&b.end_secs))
            .then_with(|| a.lane_index.cmp(&b.lane_index))
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut out = String::new();
    for (idx, clip) in sorted.iter().enumerate() {
        let start_secs = clip.start_secs.max(0.0);
        let end_secs = clip.end_secs.max(start_secs + 0.001);
        let start = format_srt_timestamp(start_secs);
        let end = format_srt_timestamp(end_secs);
        out.push_str(&format!("{}\n{start} --> {end}\n{}\n", idx + 1, clip.text.trim()));
        if let Some(bi) = &clip.bilingual_text {
            let bi_trimmed = bi.trim();
            if !bi_trimmed.is_empty() {
                out.push_str(bi_trimmed);
                out.push('\n');
            }
        }
        out.push('\n');
    }
    out
}

/// Formats timeline caption clips as plain UTF-8 `.txt` lines matching CapCut 10.0
/// `TETxtSubtitleWriter::writeSubtitle` (`cccreator.dll` `0x1808f93a0`..`0x1808f94f5`): skips hidden
/// and empty/whitespace-only clips, sorts chronologically, and writes pure text lines (`text\n`)
/// with no timestamps, cue numbers, or blank lines.
#[must_use]
pub fn format_captions_as_txt(clips: &[CaptionClip]) -> String {
    let mut sorted: Vec<&CaptionClip> = clips
        .iter()
        .filter(|c| !c.hidden && !c.text.trim().is_empty())
        .collect();
    sorted.sort_by(|a, b| {
        a.start_secs
            .total_cmp(&b.start_secs)
            .then_with(|| a.end_secs.total_cmp(&b.end_secs))
            .then_with(|| a.lane_index.cmp(&b.lane_index))
            .then_with(|| a.id.cmp(&b.id))
    });
    let mut out = String::new();
    for clip in sorted {
        out.push_str(clip.text.trim());
        out.push('\n');
        if let Some(bi) = &clip.bilingual_text {
            let bi_trimmed = bi.trim();
            if !bi_trimmed.is_empty() {
                out.push_str(bi_trimmed);
                out.push('\n');
            }
        }
    }
    out
}

/// Parses `.srt`, `.lrc`, or `.ass` caption files into timed [`CaptionClip`] entries.
#[must_use]
pub fn parse_subtitle_file_content(ext_lower: &str, raw: &str) -> Vec<CaptionClip> {
    let content = raw.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    match ext_lower {
        "lrc" => parse_lrc_captions(&content),
        "ass" | "ssa" => parse_ass_captions(&content),
        _ => parse_srt_captions(&content),
    }
}

fn parse_hms_timestamp(token: &str) -> Option<f64> {
    let clean = token.trim().replace(',', ".");
    let mut parts = clean.split(':');
    let h: f64 = parts.next()?.trim().parse().ok()?;
    let m: f64 = parts.next()?.trim().parse().ok()?;
    let s: f64 = parts.next()?.trim().parse().ok()?;
    Some(h * 3600.0 + m * 60.0 + s)
}

fn parse_srt_captions(content: &str) -> Vec<CaptionClip> {
    let mut out = Vec::new();
    for block in content.split("\n\n") {
        let lines: Vec<&str> = block.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        if lines.is_empty() {
            continue;
        }
        let Some(ts_idx) = lines.iter().position(|l| l.contains("-->")) else {
            continue;
        };
        let mut sides = lines[ts_idx].split("-->");
        let Some(start) = sides.next().and_then(parse_hms_timestamp) else {
            continue;
        };
        let Some(end) = sides.next().and_then(|s| parse_hms_timestamp(s.split_whitespace().next().unwrap_or(""))) else {
            continue;
        };
        let text_lines = &lines[ts_idx + 1..];
        if text_lines.is_empty() {
            continue;
        }
        let primary = text_lines[0].to_owned();
        let bilingual = if text_lines.len() > 1 {
            Some(text_lines[1..].join(" "))
        } else {
            None
        };
        out.push(CaptionClip {
            id: 0,
            lane_index: 0,
            start_secs: start.max(0.0),
            end_secs: end.max(start + 0.2),
            text: primary,
            bilingual_text: bilingual,
            filler_words: Vec::new(),
            filler_word_indices: Vec::new(),
            spoken_language: "Imported".to_owned(),
            hidden: false,
            ..CaptionClip::default()
        });
    }
    out
}

fn parse_lrc_captions(content: &str) -> Vec<CaptionClip> {
    let mut rows: Vec<(f64, String)> = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix('[') else {
            continue;
        };
        let Some((ts, body)) = rest.split_once(']') else {
            continue;
        };
        let Some((m_str, s_str)) = ts.split_once(':') else {
            continue;
        };
        let (Ok(m), Ok(s)) = (m_str.trim().parse::<f64>(), s_str.trim().parse::<f64>()) else {
            continue;
        };
        let text = body.trim();
        if !text.is_empty() {
            rows.push(((m * 60.0 + s).max(0.0), text.to_owned()));
        }
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::with_capacity(rows.len());
    for (idx, (start, text)) in rows.iter().enumerate() {
        let next_start = rows.get(idx + 1).map(|(t, _)| *t).unwrap_or(*start + 2.5);
        let end = next_start.clamp(*start + 0.4, *start + 5.0);
        out.push(CaptionClip {
            id: 0,
            lane_index: 0,
            start_secs: *start,
            end_secs: end,
            text: text.clone(),
            bilingual_text: None,
            filler_words: Vec::new(),
            filler_word_indices: Vec::new(),
            spoken_language: "Imported".to_owned(),
            hidden: false,
            ..CaptionClip::default()
        });
    }
    out
}

fn parse_ass_captions(content: &str) -> Vec<CaptionClip> {
    let mut out = Vec::new();
    for line in content.lines() {
        let Some(body) = line.trim().strip_prefix("Dialogue:") else {
            continue;
        };
        let fields: Vec<&str> = body.splitn(10, ',').collect();
        if fields.len() < 10 {
            continue;
        }
        let Some(start) = parse_hms_timestamp(fields[1]) else {
            continue;
        };
        let Some(end) = parse_hms_timestamp(fields[2]) else {
            continue;
        };
        let raw_text = fields[9].replace("\\N", "\n").replace("\\n", "\n");
        let mut cleaned = String::with_capacity(raw_text.len());
        let mut in_tag = false;
        for ch in raw_text.chars() {
            match ch {
                '{' => in_tag = true,
                '}' => in_tag = false,
                _ if !in_tag => cleaned.push(ch),
                _ => {}
            }
        }
        let mut lines = cleaned.lines().map(str::trim).filter(|l| !l.is_empty());
        let Some(primary) = lines.next() else {
            continue;
        };
        let rest: Vec<&str> = lines.collect();
        out.push(CaptionClip {
            id: 0,
            lane_index: 0,
            start_secs: start.max(0.0),
            end_secs: end.max(start + 0.2),
            text: primary.to_owned(),
            bilingual_text: if rest.is_empty() { None } else { Some(rest.join(" ")) },
            filler_words: Vec::new(),
            filler_word_indices: Vec::new(),
            spoken_language: "Imported".to_owned(),
            hidden: false,
            ..CaptionClip::default()
        });
    }
    out
}
