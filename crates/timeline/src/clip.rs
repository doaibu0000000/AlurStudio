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
}

impl TimelineClip {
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
