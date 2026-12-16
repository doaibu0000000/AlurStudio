use crate::linkage::MainTrackLinkageSettings;

/// Active pointer/selection mode in the Timeline toolbar (`statusSwitchBtn` in `MainTimeLineToolBar.qml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimelineSelectTool {
    #[default]
    Select,
    Split,
    SelectRightward,
    SelectLeftward,
}

impl TimelineSelectTool {
    pub const ALL: [Self; 4] = [
        Self::Select,
        Self::Split,
        Self::SelectLeftward,
        Self::SelectRightward,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Select => "Select",
            Self::Split => "Split",
            Self::SelectLeftward => "Select leftward",
            Self::SelectRightward => "Select rightward",
        }
    }

    #[must_use]
    pub const fn shortcut(self) -> &'static str {
        match self {
            Self::Select => "A",
            Self::Split => "B",
            Self::SelectLeftward => "[",
            Self::SelectRightward => "]",
        }
    }
}

/// Timeline toggle & zoom state (`MainTimeLineToolBar.qml`).
#[derive(Debug, Clone, PartialEq)]
pub struct TimelineToolState {
    pub select_tool: TimelineSelectTool,
    pub main_track_magnet: bool,
    pub auto_snapping: bool,
    pub linkage: bool,
    pub linkage_settings: MainTrackLinkageSettings,
    pub preview_axis: bool,
    pub zoom_level: f32,
    pub playhead_fraction: f32,
}

impl Default for TimelineToolState {
    fn default() -> Self {
        Self {
            select_tool: TimelineSelectTool::Select,
            main_track_magnet: true,
            auto_snapping: true,
            linkage: true,
            linkage_settings: MainTrackLinkageSettings::default(),
            preview_axis: true,
            zoom_level: 0.35,
            playhead_fraction: 0.0,
        }
    }
}

impl TimelineToolState {
    /// Minimum extended zoom level for multi-hour timelines (`16 * 2^((-1.1 - 0.35) * 10) ≈ 0.00069 px/s`,
    /// covering CapCut 10.0's `10:00:00` / `20:00:00` / `30h` ruler scales while preserving `0.0..=1.0`
    /// for standard short/medium timelines).
    pub const MIN_LONG_ZOOM_LEVEL: f32 = -1.1;

    pub fn zoom_in(&mut self) {
        self.zoom_level = (self.zoom_level + 0.1).clamp(0.0, 1.0);
    }

    pub fn zoom_out(&mut self) {
        self.zoom_level = (self.zoom_level - 0.1).clamp(0.0, 1.0);
    }

    pub fn zoom_in_with_floor(&mut self, min_zoom: f32) {
        let lo = min_zoom.clamp(Self::MIN_LONG_ZOOM_LEVEL, 0.0);
        self.zoom_level = (self.zoom_level + 0.1).clamp(lo, 1.0);
    }

    pub fn zoom_out_with_floor(&mut self, min_zoom: f32) {
        let lo = min_zoom.clamp(Self::MIN_LONG_ZOOM_LEVEL, 0.0);
        self.zoom_level = (self.zoom_level - 0.1).clamp(lo, 1.0);
    }

    pub fn zoom_fit(&mut self) {
        self.zoom_level = 0.35;
    }

    /// Returns the dynamic zoom-out floor (`<= 0.0`) needed so timelines of any length (including
    /// multi-hour clips like `07:40:08:08`) can zoom out cleanly to fit `00:00 | 10:00:00 | 20:00:00`.
    #[must_use]
    pub fn min_zoom_for_duration(
        duration_secs: f64,
        viewport_w: f32,
        time_left_margin: f32,
    ) -> f32 {
        if duration_secs <= 1e-4 {
            return 0.0;
        }
        let empty_z = Self::compute_empty_project_zoom_level(duration_secs, viewport_w, time_left_margin);
        if empty_z >= 0.0 {
            0.0
        } else {
            (empty_z - 0.1).clamp(Self::MIN_LONG_ZOOM_LEVEL, 0.0)
        }
    }

    /// Computes CapCut 10.0 `quicklyAdjustZoomFit` (`Shift+Z`) zoom level so the full timeline
    /// duration fits cleanly inside the visible timeline viewport width (including >2h clips).
    #[must_use]
    pub fn compute_zoom_fit_level(
        duration_secs: f64,
        viewport_w: f32,
        time_left_margin: f32,
    ) -> f32 {
        if duration_secs <= 1e-4 {
            return 0.35;
        }
        // Leave `24px` trailing right margin so the end edge of the last clip stays clearly visible.
        let avail_w = (viewport_w - time_left_margin.max(0.0) - 24.0).max(40.0);
        let target_pps = avail_w / (duration_secs as f32).max(0.1);
        (0.35 + (target_pps / 16.0).log2() / 10.0).clamp(Self::MIN_LONG_ZOOM_LEVEL, 1.0)
    }

    /// CapCut 10.0 `VECConstKeys::kWidthRatioForEmptyProject` (`VECreator.dll` `0x1811ddd10` = `0.33`):
    /// computes the initial zoom level when dragging over or placing the first clip(s) into an empty
    /// Timeline so the clip spans `33%` of the scrollable canvas width (scaling 5s Photos to `00:05`,
    /// 54s Video/Audio to `01:00`, and 7h40m videos to `00:00 | 10:00:00 | 20:00:00`).
    #[must_use]
    pub fn compute_empty_project_zoom_level(
        duration_secs: f64,
        viewport_w: f32,
        time_left_margin: f32,
    ) -> f32 {
        if duration_secs <= 1e-4 {
            return 0.35;
        }
        const EMPTY_PROJECT_WIDTH_RATIO: f32 = 0.33;
        let canvas_w = (viewport_w - time_left_margin.max(0.0)).max(60.0);
        let target_w = (canvas_w * EMPTY_PROJECT_WIDTH_RATIO).max(48.0);
        let target_pps = target_w / (duration_secs as f32).max(0.1);
        (0.35 + (target_pps / 16.0).log2() / 10.0).clamp(Self::MIN_LONG_ZOOM_LEVEL, 1.0)
    }
}

/// Vertical height preset for the main Timeline track (`Track height`: Short / Default / Tall).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TrackHeightMode {
    Short,
    #[default]
    Default,
    Tall,
}

impl TrackHeightMode {
    pub const ALL: [Self; 3] = [Self::Short, Self::Default, Self::Tall];

    /// CapCut 9.9 `MainTimeLineSegmentVideoViewModel` (`VECreator.dll` `0x18280125d`):
    /// `track_height <= 34.0` enters `minimalMode` (title bar only; hides filmstrip, waveform,
    /// volume line, and fade anchors). With `kSegmentVerticalGap = 1.0`, `clip_h = track_h - 2.0`.
    pub const MINIMAL_MODE_MAX_CLIP_H: f32 = 32.0;

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Short => "Short",
            Self::Default => "Default",
            Self::Tall => "Tall",
        }
    }

    /// Track lane height in logical pixels matching CapCut 9.9 `VECreator.dll`:
    /// - `Short` (`0x18272c417`): `24.0`
    /// - `Default` (`0x1811c7f27`): `76.0`
    /// - `Tall` (`0x18272c67a`): `default * 1.5 - padding` = `76.0 * 1.5 - 1.0` = `113.0`
    #[must_use]
    pub const fn track_height_px(self) -> f32 {
        match self {
            Self::Short => 24.0,
            Self::Default => 76.0,
            Self::Tall => 113.0,
        }
    }

    /// Clip height in logical pixels (`track_height - 2 * kSegmentVerticalGap`, `VECreator.dll`
    /// `0x182736a8b` + `0x1811c8283` `padding = 1.0`): `Short` = `22`, `Default` = `74`, `Tall` = `111`.
    #[must_use]
    pub const fn clip_height_px(self) -> f32 {
        self.track_height_px() - 2.0
    }

    /// Overlay video track lane height matching CapCut 10.0 `VECreator.dll` `0x1827730ee..0x182773170`:
    /// - `Short`: `24.0` (`22.0` clip, `minimalMode`)
    /// - `Default` (`kSecondaryTrackHeight`): `52.0` (`50.0` clip)
    /// - `Tall` (`default * 1.5 - 1.0`): `77.0` (`75.0` clip)
    #[must_use]
    pub const fn overlay_track_height_px(self) -> f32 {
        match self {
            Self::Short => 24.0,
            Self::Default => 52.0,
            Self::Tall => 77.0,
        }
    }

    /// Overlay video clip height in logical pixels (`Short` = `22`, `Default` = `50`, `Tall` = `75`).
    #[must_use]
    pub const fn overlay_clip_height_px(self) -> f32 {
        self.overlay_track_height_px() - 2.0
    }

    /// Dedicated Audio track lane height matching CapCut 10.0 `VECreator.dll` `0x1827730ee..0x182773170`:
    /// - `Short`: `24.0` (`22.0` clip, `minimalMode` — hides waveform/volume/fade)
    /// - `Default` (`kAudioTrackHeight`): `50.0` (`48.0` clip)
    /// - `Tall` (`default * 1.5 - 1.0`): `74.0` (`72.0` clip)
    #[must_use]
    pub const fn audio_track_height_px(self) -> f32 {
        match self {
            Self::Short => 24.0,
            Self::Default => 50.0,
            Self::Tall => 74.0,
        }
    }

    /// Dedicated Audio clip height in logical pixels (`Short` = `22`, `Default` = `48`, `Tall` = `72`).
    #[must_use]
    pub const fn audio_clip_height_px(self) -> f32 {
        self.audio_track_height_px() - 2.0
    }

    /// Returns `true` when this preset renders in CapCut `minimalMode` (title bar only).
    #[must_use]
    pub const fn is_minimal_mode(self) -> bool {
        matches!(self, Self::Short)
    }

    /// Returns `true` when `clip_h` falls within CapCut `minimalMode` (`track_h <= 34.0` -> `clip_h <= 32.0`).
    #[must_use]
    pub fn is_minimal_clip_height(clip_h: f32) -> bool {
        clip_h <= Self::MINIMAL_MODE_MAX_CLIP_H
    }
}

/// Audio waveform strip height ratio inside video clips (`Audio waveform size`: 30% / 60% / 100%).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AudioWaveformSize {
    #[default]
    Pct30,
    Pct60,
    Pct100,
}

impl AudioWaveformSize {
    pub const ALL: [Self; 3] = [Self::Pct30, Self::Pct60, Self::Pct100];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Pct30 => "30%",
            Self::Pct60 => "60%",
            Self::Pct100 => "100%",
        }
    }

    /// Exact CapCut 9.9 `MainTimeLineSegmentVideoViewModel::updateHeightLayout`
    /// (`VECreator.dll` `0x18280125d..0x1828013a3`):
    /// - In `minimalMode` (`clip_h <= 32.0`, i.e., `Short` `22px`), hides waveform (`0.0`).
    /// - Main track (`is_main_track = true`): filmstrip takes `38/54` (`30%`), `18/54` (`60%`),
    ///   or `0` (`100%`) of `body = clip_h - header_h`; waveform fills the remainder (`body - film`).
    /// - Overlay track (`is_main_track = false`): filmstrip takes `24/40` (`30%`), `14/40` (`60%`),
    ///   or `0` (`100%`) of `body`; waveform fills the remainder.
    #[must_use]
    pub fn waveform_height_for_track_px(
        self,
        clip_h: f32,
        header_h: f32,
        is_main_track: bool,
    ) -> f32 {
        if TrackHeightMode::is_minimal_clip_height(clip_h) {
            return 0.0;
        }
        let body = (clip_h - header_h).max(0.0);
        if body <= 0.0 {
            return 0.0;
        }
        let film_ratio = if is_main_track {
            match self {
                Self::Pct30 => 38.0 / 54.0,
                Self::Pct60 => 18.0 / 54.0,
                Self::Pct100 => 0.0,
            }
        } else {
            match self {
                Self::Pct30 => 24.0 / 40.0,
                Self::Pct60 => 14.0 / 40.0,
                Self::Pct100 => 0.0,
            }
        };
        if film_ratio <= 0.0 {
            body
        } else {
            let film = (body * film_ratio).ceil().min(body);
            (body - film).max(0.0)
        }
    }

    /// Computes main-track waveform band height inside the clip body below the `18px` title header
    /// (`Default` 74px -> `16` / `37` / `56px`; `Tall` 111px -> `27` / `62` / `93px`; `Short` 22px -> `0px`).
    #[must_use]
    pub fn waveform_height_px(self, clip_h: f32, header_h: f32) -> f32 {
        self.waveform_height_for_track_px(clip_h, header_h, true)
    }
}

/// Toggle states and display presets for the main Timeline track header (`TimeLineTrackHeader.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MainTrackHeaderState {
    pub locked: bool,
    pub hidden: bool,
    pub muted: bool,
    pub height_mode: TrackHeightMode,
    pub waveform_size: AudioWaveformSize,
}

/// Toggle states and display presets for an overlay video track (`track_index` in
/// `1..AUDIO_TRACK_INDEX_BASE`, `MainTimeLineVideoTrack.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OverlayTrackHeaderState {
    pub locked: bool,
    pub hidden: bool,
    pub muted: bool,
    pub height_mode: TrackHeightMode,
    pub waveform_size: AudioWaveformSize,
}

/// First `track_index` reserved for dedicated Audio tracks stacked downward below the Main Track
/// (`MainTimeLineSegmentAudio.qml`, `kAudioTrackHeight = 50.0`).
/// - `0`: Main video track
/// - `1..AUDIO_TRACK_INDEX_BASE`: Overlay video tracks stacked upward above Main Track
/// - `AUDIO_TRACK_INDEX_BASE + slot`: Dedicated Audio tracks stacked downward below Main Track (`slot = 0, 1, ...`).
pub const AUDIO_TRACK_INDEX_BASE: usize = 10_000;

/// Returns `true` when `track_index` identifies a dedicated Audio track below Main Track.
#[must_use]
pub const fn is_audio_track_index(track_index: usize) -> bool {
    track_index >= AUDIO_TRACK_INDEX_BASE
}

/// Returns `true` when `track_index` identifies a visual overlay track above Main Track.
#[must_use]
pub const fn is_overlay_track_index(track_index: usize) -> bool {
    track_index >= 1 && track_index < AUDIO_TRACK_INDEX_BASE
}

/// Returns the 0-based audio track slot below Main Track (`0` = directly under Main Track).
#[must_use]
pub const fn audio_track_slot(track_index: usize) -> Option<usize> {
    if track_index >= AUDIO_TRACK_INDEX_BASE {
        Some(track_index - AUDIO_TRACK_INDEX_BASE)
    } else {
        None
    }
}

/// Builds the `track_index` for a 0-based dedicated Audio track slot below Main Track.
#[must_use]
pub const fn audio_track_index(slot: usize) -> usize {
    AUDIO_TRACK_INDEX_BASE + slot
}

/// Toggle states and height preset for a dedicated Audio track below Main Track (`TimeLineTrackHeader.qml`:
/// `[audio.svg] [Lock] [empty gap — no Hide/Eye] [Mute] [...]`, `Track settings -> Track height`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AudioTrackHeaderState {
    pub locked: bool,
    pub muted: bool,
    pub height_mode: TrackHeightMode,
}
