//! Pure-Rust editor workspace domain models, layout presets, color tokens, and metrics
//! matching CapCut Desktop 9.9 (`MainWindow.qml`, `EditorLayout.qml`, `ProjectConfigView.qml`,
//! `NewTabPanel.qml`, `MainTimeLine.qml`, `Player.qml`, and `CommonAgentCollapsedBubble.qml`).

use crate::theme::Rgb;

/// Top-level application view destination.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AppScreen {
    #[default]
    Home,
    Editor,
}

/// Panel docking layout preset selectable from the Editor top-right `Layout` menu
/// (`Default`, `Media`, `Generative`, `Attributes` | `Vertical`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EditorLayoutMode {
    /// Standard desktop layout: Top-Left Media, Top-Center Player, Top-Right Details,
    /// and full-width Bottom Timeline (`layout_default.svg`).
    Default,
    /// Full-height Left Media; Top-Right Player + Details over Bottom-Right Timeline (`layout_media.svg`).
    Media,
    /// AI/Generative-focused workspace with wide Top-Left Media and `Generate` expanded.
    Generative,
    /// Full-height Right Details inspector; Top-Left Media + Player over Bottom-Left Timeline (`layout_adjustment.svg`).
    Attributes,
    /// Portrait/Vertical-Player layout: Top-Left Media, Top-Center Details,
    /// Bottom-Left+Center Timeline, and full-height Right Player (`layout_vertical.svg`).
    #[default]
    Vertical,
}

impl EditorLayoutMode {
    /// Top 4 layout presets shown above the separator in CapCut's Layout menu.
    pub const TOP_GROUP: [Self; 4] = [
        Self::Default,
        Self::Media,
        Self::Generative,
        Self::Attributes,
    ];

    /// All 5 selectable layout presets in exact menu order.
    pub const ALL: [Self; 5] = [
        Self::Default,
        Self::Media,
        Self::Generative,
        Self::Attributes,
        Self::Vertical,
    ];

    /// Exact English label matching CapCut Desktop 9.9's `Layout` menu.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Media => "Media",
            Self::Generative => "Generative",
            Self::Attributes => "Attributes",
            Self::Vertical => "Vertical",
        }
    }
}

/// Top category tabs inside the Editor Media/Material browser (`NewTabPanel.qml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MediaMainTab {
    #[default]
    Media,
    Audio,
    Text,
    Stickers,
    Effects,
    Transitions,
    Captions,
    Filters,
    Adjustment,
    Templates,
    AiAvatar,
}

impl MediaMainTab {
    pub const ALL: [Self; 11] = [
        Self::Media,
        Self::Audio,
        Self::Text,
        Self::Stickers,
        Self::Effects,
        Self::Transitions,
        Self::Captions,
        Self::Filters,
        Self::Adjustment,
        Self::Templates,
        Self::AiAvatar,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Media => "Media",
            Self::Audio => "Audio",
            Self::Text => "Text",
            Self::Stickers => "Stickers",
            Self::Effects => "Effects",
            Self::Transitions => "Transitions",
            Self::Captions => "Captions",
            Self::Filters => "Filters",
            Self::Adjustment => "Adjustment",
            Self::Templates => "Templates",
            Self::AiAvatar => "AI avatar",
        }
    }
}

/// Accordion sections in the Media left navigation tree (`NewMediaInspector.qml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaTreeGroup {
    Import,
    Yours,
    Generate,
    Spaces,
    Library,
    Dreamina,
}

impl MediaTreeGroup {
    pub const ALL: [Self; 6] = [
        Self::Import,
        Self::Yours,
        Self::Generate,
        Self::Spaces,
        Self::Library,
        Self::Dreamina,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Import => "Import",
            Self::Yours => "Yours",
            Self::Generate => "Generate",
            Self::Spaces => "Spaces",
            Self::Library => "Library",
            Self::Dreamina => "Dreamina",
        }
    }

    #[must_use]
    pub const fn has_ai_badge(self) -> bool {
        matches!(self, Self::Generate)
    }

    #[must_use]
    pub const fn children(self) -> &'static [MediaTreeChild] {
        match self {
            Self::Import => &[
                MediaTreeChild::Media,
                MediaTreeChild::Timeline,
                MediaTreeChild::Subprojects,
            ],
            Self::Yours => &[
                MediaTreeChild::Favorites,
                MediaTreeChild::Presets,
                MediaTreeChild::BrandAssets,
            ],
            Self::Generate => &[
                MediaTreeChild::AiImage,
                MediaTreeChild::AiVideo,
                MediaTreeChild::AiDialogueScene,
            ],
            Self::Spaces => &[MediaTreeChild::MySpace],
            Self::Library => &[
                MediaTreeChild::Trending,
                MediaTreeChild::ChristmasNewYear,
                MediaTreeChild::GreenScreen,
                MediaTreeChild::Background,
                MediaTreeChild::IntroEnd,
                MediaTreeChild::LibraryTransitions,
                MediaTreeChild::Scenery,
                MediaTreeChild::Atmosphere,
                MediaTreeChild::Life,
            ],
            Self::Dreamina => &[],
        }
    }
}

/// Selectable leaf nodes inside the Media left navigation tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MediaTreeChild {
    #[default]
    Media,
    Timeline,
    Subprojects,
    Favorites,
    Presets,
    BrandAssets,
    AiImage,
    AiVideo,
    AiDialogueScene,
    MySpace,
    Trending,
    ChristmasNewYear,
    GreenScreen,
    Background,
    IntroEnd,
    LibraryTransitions,
    Scenery,
    Atmosphere,
    Life,
    DreaminaAssets,
}

impl MediaTreeChild {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Media => "Media",
            Self::Timeline => "Timeline",
            Self::Subprojects => "Subprojects",
            Self::Favorites => "Favorites",
            Self::Presets => "My presets",
            Self::BrandAssets => "Brand assets",
            Self::AiImage => "AI image",
            Self::AiVideo => "AI video",
            Self::AiDialogueScene => "AI dialogue scene",
            Self::MySpace => "My Space",
            Self::Trending => "Trending",
            Self::ChristmasNewYear => "Christmas&NewYear",
            Self::GreenScreen => "Green Screen",
            Self::Background => "Background",
            Self::IntroEnd => "Intro&End",
            Self::LibraryTransitions => "Transitions",
            Self::Scenery => "Scenery",
            Self::Atmosphere => "Atmosphere",
            Self::Life => "Life",
            Self::DreaminaAssets => "Dreamina",
        }
    }
}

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

/// Project configuration details rendered in the `Details` inspector (`ProjectConfigView.qml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectDetails {
    pub name: String,
    pub projects_root: String,
    pub imported_media: String,
    pub arrange_layers: bool,
    pub proxy_enabled: bool,
    pub aspect_ratio: String,
    pub resolution: String,
    pub frame_rate: String,
    pub color_space: String,
}

impl ProjectDetails {
    /// Creates a new default project matching CapCut's auto-generated `MMDD` draft metadata.
    #[must_use]
    pub fn new_draft(name: impl Into<String>, projects_root: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            projects_root: projects_root.into(),
            imported_media: "Stay in original location".to_owned(),
            arrange_layers: true,
            proxy_enabled: false,
            aspect_ratio: "Original".to_owned(),
            resolution: "Adapted".to_owned(),
            frame_rate: "30.00fps".to_owned(),
            color_space: "Rec.709 SDR".to_owned(),
        }
    }

    /// Full draft folder path shown in the `Path:` row of `Details`.
    #[must_use]
    pub fn full_path(&self) -> String {
        let root = self.projects_root.trim_end_matches(['/', '\\']);
        format!("{root}/{}", self.name)
    }

    #[must_use]
    pub const fn arrange_layers_label(&self) -> &'static str {
        if self.arrange_layers {
            "Turned on"
        } else {
            "Turned off"
        }
    }

    #[must_use]
    pub const fn proxy_label(&self) -> &'static str {
        if self.proxy_enabled {
            "Turned on"
        } else {
            "Turned off"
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
}

/// Kind of imported local media asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaAssetKind {
    Video,
    Photo,
    Audio,
}

impl MediaAssetKind {
    /// Classifies a media file by its lowercase extension (without leading dot).
    #[must_use]
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_ascii_lowercase().as_str() {
            "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "tif" | "tiff" => Self::Photo,
            "mp3" | "wav" | "aac" | "flac" | "m4a" | "ogg" | "wma" => Self::Audio,
            _ => Self::Video,
        }
    }

    /// CapCut Player header label when previewing a selected item from the Media bin.
    #[must_use]
    pub const fn preview_header_label(self) -> &'static str {
        match self {
            Self::Video => "Previewing — video",
            Self::Photo => "Previewing — photo",
            Self::Audio => "Previewing — audio",
        }
    }
}

/// Metadata for an imported local media item displayed in the Media bin & Player preview.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportedMediaAsset {
    pub id: u64,
    pub path: String,
    pub file_name: String,
    pub kind: MediaAssetKind,
    pub duration_secs: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
}

impl ImportedMediaAsset {
    /// Formats duration as CapCut's card badge (`MM:SS`, or `H:MM:SS` if >= 1 hour).
    #[must_use]
    pub fn format_card_duration(&self) -> String {
        let total = self.duration_secs.max(0.0).round() as u64;
        let hrs = total / 3600;
        let mins = (total % 3600) / 60;
        let secs = total % 60;
        if hrs > 0 {
            format!("{hrs}:{mins:02}:{secs:02}")
        } else {
            format!("{mins:02}:{secs:02}")
        }
    }

    /// Formats a timestamp as CapCut's `HH:MM:SS:FF` player timecode.
    #[must_use]
    pub fn format_timecode(secs: f64, fps: f32) -> String {
        let rate = if fps.is_finite() && fps >= 1.0 {
            fps.round() as u64
        } else {
            30
        };
        let total_frames = (secs.max(0.0) * (rate as f64)).floor() as u64;
        let frames = total_frames % rate;
        let total_secs = total_frames / rate;
        let hrs = total_secs / 3600;
        let mins = (total_secs % 3600) / 60;
        let s = total_secs % 60;
        format!("{hrs:02}:{mins:02}:{s:02}:{frames:02}")
    }
}

/// Complete domain state for an active Editor session.
#[derive(Debug, Clone, PartialEq)]
pub struct EditorWorkspaceState {
    pub layout_mode: EditorLayoutMode,
    pub active_media_tab: MediaMainTab,
    pub selected_tree_child: MediaTreeChild,
    pub expanded_groups: [bool; 6],
    pub details: ProjectDetails,
    pub timeline: TimelineToolState,
    pub imported_media: Vec<ImportedMediaAsset>,
    pub selected_media_id: Option<u64>,
    pub auto_saved_time: Option<String>,
    pub preview_time_secs: f64,
    pub next_media_id: u64,
    pub credits_balance: u32,
    pub player_title: String,
    pub is_playing: bool,
    /// Horizontal split ratio of left-column (Media+Details+Timeline) vs full-height right Player.
    pub left_column_ratio: f32,
    /// Horizontal split ratio between Media and Details inside the top-left row.
    pub media_details_ratio: f32,
    /// Vertical split ratio between Top (Media+Details) and Bottom (Timeline).
    pub top_timeline_ratio: f32,
}

impl EditorWorkspaceState {
    /// Creates a new empty project workspace matching CapCut 9.9's initial post-`Create project` view.
    #[must_use]
    pub fn new_project(draft_name: impl Into<String>, projects_root: impl Into<String>) -> Self {
        Self {
            layout_mode: EditorLayoutMode::Vertical,
            active_media_tab: MediaMainTab::Media,
            selected_tree_child: MediaTreeChild::Media,
            // Only `Import` expanded on launch, matching CapCut 9.9 (`Yours`, `Generate`, `Spaces`, `Library`, `Dreamina` collapsed).
            expanded_groups: [true, false, false, false, false, false],
            details: ProjectDetails::new_draft(draft_name, projects_root),
            timeline: TimelineToolState::default(),
            imported_media: Vec::new(),
            selected_media_id: None,
            auto_saved_time: None,
            preview_time_secs: 0.0,
            next_media_id: 1,
            credits_balance: 500,
            player_title: "Player-Timeline 01".to_owned(),
            is_playing: false,
            left_column_ratio: 0.678,
            media_details_ratio: 0.551,
            top_timeline_ratio: 0.542,
        }
    }

    /// Registers a newly imported media file, selects it for preview, and updates the auto-saved clock.
    pub fn add_imported_media(
        &mut self,
        path: String,
        file_name: String,
        kind: MediaAssetKind,
        duration_secs: f64,
        width: u32,
        height: u32,
        fps: f32,
        saved_hms: String,
    ) -> u64 {
        let id = self.next_media_id;
        self.next_media_id += 1;
        self.imported_media.push(ImportedMediaAsset {
            id,
            path,
            file_name,
            kind,
            duration_secs,
            width,
            height,
            fps,
        });
        self.selected_media_id = Some(id);
        self.preview_time_secs = 0.0;
        self.is_playing = false;
        self.auto_saved_time = Some(saved_hms);
        id
    }

    /// Returns the currently selected imported media item (if any).
    #[must_use]
    pub fn selected_media(&self) -> Option<&ImportedMediaAsset> {
        let id = self.selected_media_id?;
        self.imported_media.iter().find(|m| m.id == id)
    }

    /// Resets the panel split ratios for the active layout mode back to CapCut 9.9 defaults.
    pub fn reset_current_layout(&mut self) {
        self.left_column_ratio = 0.678;
        self.media_details_ratio = 0.551;
        self.top_timeline_ratio = 0.542;
    }

    /// Returns whether the given left-tree group is currently expanded.
    #[must_use]
    pub const fn is_group_expanded(&self, group: MediaTreeGroup) -> bool {
        self.expanded_groups[group as usize]
    }

    /// Toggles expansion for a left-tree accordion group.
    pub fn toggle_group(&mut self, group: MediaTreeGroup) {
        let idx = group as usize;
        self.expanded_groups[idx] = !self.expanded_groups[idx];
    }

    /// Sanitizes and applies a renamed project title matching `MainWindowStyleTitleBar.qml`.
    pub fn rename_project(&mut self, raw: &str) -> bool {
        let filtered: String = raw
            .chars()
            .filter(|c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\n' | '\r'))
            .collect();
        let cleaned: String = filtered
            .trim()
            .trim_start_matches('.')
            .trim()
            .chars()
            .take(64)
            .collect();
        if cleaned.is_empty() {
            return false;
        }
        self.details.name = cleaned;
        true
    }
}

/// CapCut Desktop 9.9 Editor dark neutral color palette (`LVColor` tokens verified via REA).
pub struct EditorPalette;

impl EditorPalette {
    /// Outer window canvas & inter-panel gap (`LVColor.Fill_Background_Level2`, `#1C1C1C`).
    pub const WINDOW_BG: Rgb = Rgb::new(0x1C, 0x1C, 0x1C);
    /// Panel interior body (`LVColor.Fill_Background_Level3`, `#262626`).
    pub const PANEL_BG: Rgb = Rgb::new(0x26, 0x26, 0x26);
    /// Panel header, footer, and AI tool card fill (`LVColor.Fill_Background_Level4`, `#303030`).
    pub const PANEL_HEADER_BG: Rgb = Rgb::new(0x30, 0x30, 0x30);
    /// Media Import dropzone idle fill (`#3B3B3B`).
    pub const IMPORT_BOX_BG: Rgb = Rgb::new(0x3B, 0x3B, 0x3B);
    /// Media Import dropzone hover fill (`#434346`).
    pub const IMPORT_BOX_HOVER: Rgb = Rgb::new(0x43, 0x43, 0x46);
    /// Secondary left-menu button fill (`LVColor.Black5`, `#353538`).
    pub const BUTTON_BG: Rgb = Rgb::new(0x35, 0x35, 0x38);
    /// Secondary left-menu button hover fill (`#444448`).
    pub const BUTTON_HOVER: Rgb = Rgb::new(0x44, 0x44, 0x48);
    /// Titlebar right secondary pills (`Pro`, `+ 500`, `Share` — `LVColor.Fill_Button_Level3`, `#4F4F4F`).
    pub const TITLEBAR_PILL_BG: Rgb = Rgb::new(0x4F, 0x4F, 0x4F);
    /// Titlebar right secondary pills hover fill (`LVColor.Fill_Button_Level4`, `#5C5C60`).
    pub const TITLEBAR_PILL_HOVER: Rgb = Rgb::new(0x5C, 0x5C, 0x60);
    /// Modify footer button fill (`VETextButton_secondary1`, `#48484C`).
    pub const MODIFY_BTN_BG: Rgb = Rgb::new(0x48, 0x48, 0x4C);
    /// Modify footer button hover fill (`#55555A`).
    pub const MODIFY_BTN_HOVER: Rgb = Rgb::new(0x55, 0x55, 0x5A);
    /// CapCut primary cyan (`LVColor.Brand_Primary_Default`, `#00C1CD`).
    pub const BRAND_CYAN: Rgb = Rgb::new(0x00, 0xC1, 0xCD);
    /// CapCut primary cyan hover (`LVColor.Brand_Primary_Hover`, `#19CED9`).
    pub const BRAND_CYAN_HOVER: Rgb = Rgb::new(0x19, 0xCE, 0xD9);
    /// CapCut primary cyan pressed (`LVColor.Brand_Primary_Pressed`, `#00A5B0`).
    pub const BRAND_CYAN_PRESSED: Rgb = Rgb::new(0x00, 0xA5, 0xB0);
    /// Crisp primary text (`LVColor.Text_Primary`, `#E8E8EC`).
    pub const TEXT_PRIMARY: Rgb = Rgb::new(0xE8, 0xE8, 0xEC);
    /// Secondary detail value text (`LVColor.Text_Secondary`, `#D0D0D5`).
    pub const TEXT_SECONDARY: Rgb = Rgb::new(0xD0, 0xD0, 0xD5);
    /// Muted label / placeholder text (`LVColor.Text_Placeholder`, `#86868C`).
    pub const TEXT_MUTED: Rgb = Rgb::new(0x86, 0x86, 0x8C);
    /// Disabled player timecode text (`#38383B` from `ControlItem.qml: "#343435"`).
    pub const TIMECODE_DISABLED: Rgb = Rgb::new(0x38, 0x38, 0x3B);
    /// Hairline header separator (`LVColor.Black0`, `#1F1F21`).
    pub const HAIRLINE_DARK: Rgb = Rgb::new(0x1F, 0x1F, 0x21);
    /// Subtle internal divider (`LVColor.Line_Level2`, `#343438`).
    pub const DIVIDER_LINE: Rgb = Rgb::new(0x34, 0x34, 0x38);
    /// AI tool card border (`GenAiButton.qml: "#3E3E42"`).
    pub const CARD_BORDER: Rgb = Rgb::new(0x3E, 0x3E, 0x42);
    /// Tree group row background (`#303032`) and active pill (`#343438`).
    pub const TREE_GROUP_BG: Rgb = Rgb::new(0x30, 0x30, 0x32);
    pub const TREE_ACTIVE_BG: Rgb = Rgb::new(0x33, 0x33, 0x37);
}

/// CapCut Desktop 9.9 Editor geometry metrics (`MainWindow.qml` + panel QMLs).
pub struct EditorLayoutMetrics;

impl EditorLayoutMetrics {
    /// `MainWindow.qml`: `minimumVirtualWidth: CAPCUT ? 1268 : 1180`, `minimumVirtualHeight: 650`.
    pub const MIN_WINDOW_WIDTH: f32 = 1268.0;
    pub const MIN_WINDOW_HEIGHT: f32 = 650.0;
    /// `MainWindow.qml`: `titleBar.height: 36`.
    pub const TITLEBAR_HEIGHT: f32 = 36.0;
    /// Outer margin around the docked editor panel grid (`MainWindow.qml`: `8px`).
    pub const OUTER_MARGIN: f32 = 8.0;
    /// Gap between docked panels (`DockWidgetFrame` splitter gutter: `6px`).
    pub const PANEL_GAP: f32 = 6.0;
    /// Docked panel corner radius (`8px` across Media, Details, Timeline, Player).
    pub const PANEL_RADIUS: u8 = 8;
    /// Top header strip height inside Media tabs, Details header, and Player header (`42px`).
    pub const PANEL_HEADER_HEIGHT: f32 = 42.0;
    /// Details bottom footer bar height (`ProjectConfigView.qml`: `controlItem.height: 36`).
    pub const DETAILS_FOOTER_HEIGHT: f32 = 36.0;
    /// Timeline toolbar height (`MainTimeLine.qml`: `toolBarHeight: 32`).
    pub const TIMELINE_TOOLBAR_HEIGHT: f32 = 32.0;
    /// Player bottom control strip height (`Player.qml`: `36px`).
    pub const PLAYER_CONTROL_HEIGHT: f32 = 36.0;
    /// Left tree sidebar width inside Media panel (`NewTabPanel.qml`: `leftTabWidth: CAPCUT ? 120 : 96`).
    pub const MEDIA_TREE_WIDTH: f32 = 120.0;
    /// Floating EditPilot capsule height (`CommonAgentCollapsedBubble.qml`: `pillHeight: 48`).
    pub const EDITPILOT_PILL_HEIGHT: f32 = 48.0;

    /// Computes initial editor window `(width, height)` matching CapCut's smallest initial editor size
    /// (`MainWindow.qml`: `minimumVirtualWidth: 1268`, `minimumVirtualHeight: 650`), clamping down only
    /// if the display work area is smaller than `1268×650`.
    #[must_use]
    pub fn window_size_for_work_area(work_w: f32, work_h: f32) -> (f32, f32) {
        let max_w = (work_w - 24.0).max(960.0);
        let max_h = (work_h - 24.0).max(540.0);
        let w = Self::MIN_WINDOW_WIDTH.min(max_w).round();
        let h = Self::MIN_WINDOW_HEIGHT.min(max_h).round();
        (w, h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_project_defaults_match_capcut_editor_state() {
        let state = EditorWorkspaceState::new_project(
            "1211",
            "C:/Users/agung/AppData/Local/AlurStudio/User Data/Projects/com.alurstudio.draft",
        );
        assert_eq!(state.layout_mode, EditorLayoutMode::Vertical);
        assert_eq!(EditorLayoutMode::ALL.len(), 5);
        assert_eq!(EditorLayoutMode::TOP_GROUP.len(), 4);
        assert_eq!(state.active_media_tab, MediaMainTab::Media);
        assert_eq!(state.selected_tree_child, MediaTreeChild::Media);
        assert!(state.is_group_expanded(MediaTreeGroup::Import));
        assert!(!state.is_group_expanded(MediaTreeGroup::Yours));
        assert!(!state.is_group_expanded(MediaTreeGroup::Generate));
        assert!(MediaTreeGroup::Generate.has_ai_badge());
        assert_eq!(state.details.name, "1211");
        assert!(state.details.full_path().ends_with("/1211"));
        assert_eq!(state.details.imported_media, "Stay in original location");
        assert_eq!(state.details.arrange_layers_label(), "Turned on");
        assert_eq!(state.details.proxy_label(), "Turned off");
        assert_eq!(state.details.aspect_ratio, "Original");
        assert_eq!(state.details.resolution, "Adapted");
        assert_eq!(state.credits_balance, 500);
        assert_eq!(state.player_title, "Player-Timeline 01");
        assert!(state.timeline.main_track_magnet);
        assert!(state.timeline.auto_snapping);
        assert!(state.timeline.linkage);
        assert!(!state.timeline.preview_axis);
        assert_eq!(
            TimelineSelectTool::ALL.map(TimelineSelectTool::shortcut),
            ["A", "B", "[", "]"]
        );
    }

    #[test]
    fn rename_project_sanitizes_invalid_filename_chars() {
        let mut state = EditorWorkspaceState::new_project("1211", "C:/Drafts");
        assert!(state.rename_project("..My/Video:Edit*01"));
        assert_eq!(state.details.name, "MyVideoEdit01");
        assert_eq!(state.details.full_path(), "C:/Drafts/MyVideoEdit01");
        assert!(!state.rename_project("///..."));
        assert_eq!(state.details.name, "MyVideoEdit01");
    }

    #[test]
    fn toggle_group_and_zoom_clamp_cleanly() {
        let mut state = EditorWorkspaceState::new_project("1211", "C:/Drafts");
        assert!(!state.is_group_expanded(MediaTreeGroup::Generate));
        state.toggle_group(MediaTreeGroup::Generate);
        assert!(state.is_group_expanded(MediaTreeGroup::Generate));

        for _ in 0..20 {
            state.timeline.zoom_in();
        }
        assert!((state.timeline.zoom_level - 1.0).abs() < 1e-5);
        for _ in 0..20 {
            state.timeline.zoom_out();
        }
        assert!((state.timeline.zoom_level - 0.0).abs() < 1e-5);
        state.timeline.zoom_fit();
        assert!((state.timeline.zoom_level - 0.35).abs() < 1e-5);
    }

    #[test]
    fn editor_window_size_matches_main_window_qml_rule() {
        // 1920x1032 work area -> exact CapCut minimum initial editor footprint 1268x650
        assert_eq!(
            EditorLayoutMetrics::window_size_for_work_area(1920.0, 1032.0),
            (1268.0, 650.0)
        );
        // Compact 1366x728 work area -> still fits 1268x650 cleanly
        assert_eq!(
            EditorLayoutMetrics::window_size_for_work_area(1366.0, 728.0),
            (1268.0, 650.0)
        );
        // Smaller display -> clamps gracefully inside work area
        assert_eq!(
            EditorLayoutMetrics::window_size_for_work_area(1200.0, 640.0),
            (1176.0, 616.0)
        );
    }

    #[test]
    fn imported_media_formats_duration_and_timecode_cleanly() {
        let mut state = EditorWorkspaceState::new_project("1211", "C:/Drafts");
        let id = state.add_imported_media(
            "C:/Downloads/demo.mp4".to_owned(),
            "demo.mp4".to_owned(),
            MediaAssetKind::Video,
            13.78,
            1080,
            1920,
            30.0,
            "21:12:17".to_owned(),
        );
        let item = state.selected_media().expect("selected media exists");
        assert_eq!(item.id, id);
        assert_eq!(item.format_card_duration(), "00:14");
        assert_eq!(ImportedMediaAsset::format_timecode(item.duration_secs, item.fps), "00:00:13:23");
        assert_eq!(item.kind.preview_header_label(), "Previewing — video");
        assert_eq!(state.auto_saved_time.as_deref(), Some("21:12:17"));
    }
}
