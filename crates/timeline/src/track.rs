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
            preview_axis: false,
            zoom_level: 0.35,
            playhead_fraction: 0.0,
        }
    }
}

impl TimelineToolState {
    pub fn zoom_in(&mut self) {
        self.zoom_level = (self.zoom_level + 0.1).clamp(0.0, 1.0);
    }

    pub fn zoom_out(&mut self) {
        self.zoom_level = (self.zoom_level - 0.1).clamp(0.0, 1.0);
    }

    pub fn zoom_fit(&mut self) {
        self.zoom_level = 0.35;
    }

    /// Computes CapCut 10.0 `quicklyAdjustZoomFit` (`Shift+Z`) zoom level (`0.0..=1.0`) so the
    /// full timeline duration fits cleanly inside the visible timeline viewport width.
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
        (0.35 + (target_pps / 16.0).log2() / 10.0).clamp(0.0, 1.0)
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

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Short => "Short",
            Self::Default => "Default",
            Self::Tall => "Tall",
        }
    }

    /// Clip height in logical pixels matching CapCut 9.9 (`Short` = 50, `Default` = 74, `Tall` = 102).
    #[must_use]
    pub const fn clip_height_px(self) -> f32 {
        match self {
            Self::Short => 50.0,
            Self::Default => 74.0,
            Self::Tall => 102.0,
        }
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

    /// Computes waveform band height inside the clip body below the `17px` title header
    /// (`MainTimeLineSegmentVideo.qml` L1463: `16px` at `Default` 74px height + `30%` preset).
    #[must_use]
    pub fn waveform_height_px(self, clip_h: f32, header_h: f32) -> f32 {
        let body = (clip_h - header_h).max(8.0);
        match self {
            Self::Pct30 => (body * 0.28).round().clamp(10.0, body),
            Self::Pct60 => (body * 0.60).round().clamp(14.0, body),
            Self::Pct100 => body,
        }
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

/// Toggle states for an overlay video track (`track_index >= 1`, `MainTimeLineVideoTrack.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OverlayTrackHeaderState {
    pub locked: bool,
    pub hidden: bool,
    pub muted: bool,
}
