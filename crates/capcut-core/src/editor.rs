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

/// Top-level left sidebar entries inside the Editor `Text` tab (`NewTextInspector.qml` L48-111 & L345):
/// `Add text` (leaf), `Yours` (`v`), `Text effects` (`v`), `Text template` (`v`),
/// `Auto captions` (leaf), and `Local captions` (leaf).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextTreeGroup {
    AddText,
    Yours,
    TextEffects,
    TextTemplate,
    AutoCaptions,
    LocalCaptions,
}

impl TextTreeGroup {
    pub const ALL: [Self; 6] = [
        Self::AddText,
        Self::Yours,
        Self::TextEffects,
        Self::TextTemplate,
        Self::AutoCaptions,
        Self::LocalCaptions,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::AddText => "Add text",
            Self::Yours => "Yours",
            Self::TextEffects => "Text effects",
            Self::TextTemplate => "Text template",
            Self::AutoCaptions => "Auto captions",
            Self::LocalCaptions => "Local captions",
        }
    }

    /// Returns `true` for accordion groups that display a disclosure chevron (`NewTextInspector.qml`
    /// L345: `setMarkAlwaysVisibleKeys([tabKeyMyText, tabKeyTextFlower, tabKeyTextTemplate])`).
    #[must_use]
    pub const fn has_children(self) -> bool {
        !self.children().is_empty()
    }

    #[must_use]
    pub const fn children(self) -> &'static [TextTreeChild] {
        match self {
            Self::AddText | Self::AutoCaptions | Self::LocalCaptions => &[],
            Self::Yours => &[
                TextTreeChild::Favorites,
                TextTreeChild::MyPresets,
                TextTreeChild::BrandPresets,
                TextTreeChild::AiFonts,
            ],
            Self::TextEffects => &[
                TextTreeChild::EffectsTrending,
                TextTreeChild::EffectsBasic,
                TextTreeChild::EffectsLuminance,
                TextTreeChild::EffectsMulticolor,
                TextTreeChild::EffectsShadow,
                TextTreeChild::EffectsGlow,
                TextTreeChild::EffectsNeon,
                TextTreeChild::EffectsRetro,
                TextTreeChild::EffectsComic,
                TextTreeChild::EffectsWordArt,
            ],
            Self::TextTemplate => &[
                TextTreeChild::TemplateTrending,
                TextTreeChild::TemplateTitle,
                TextTreeChild::TemplateVlog,
                TextTreeChild::TemplateSubtitle,
                TextTreeChild::TemplateSocialMedia,
                TextTreeChild::TemplateSpark,
                TextTreeChild::TemplateNews,
                TextTreeChild::TemplateMessage,
            ],
        }
    }
}

/// Sub-category leaf items nested under expandable `TextTreeGroup` sections (`Yours`, `Text effects`, `Text template`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextTreeChild {
    Favorites,
    MyPresets,
    BrandPresets,
    AiFonts,
    EffectsTrending,
    EffectsBasic,
    EffectsLuminance,
    EffectsMulticolor,
    EffectsShadow,
    EffectsGlow,
    EffectsNeon,
    EffectsRetro,
    EffectsComic,
    EffectsWordArt,
    TemplateTrending,
    TemplateTitle,
    TemplateVlog,
    TemplateSubtitle,
    TemplateSocialMedia,
    TemplateSpark,
    TemplateNews,
    TemplateMessage,
}

impl TextTreeChild {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Favorites => "Favorites",
            Self::MyPresets => "My presets",
            Self::BrandPresets => "Brand presets",
            Self::AiFonts => "AI fonts",
            Self::EffectsTrending | Self::TemplateTrending => "Trending",
            Self::EffectsBasic => "Basic",
            Self::EffectsLuminance => "Luminance",
            Self::EffectsMulticolor => "Multicolor",
            Self::EffectsShadow => "Shadow",
            Self::EffectsGlow => "Glow",
            Self::EffectsNeon => "Neon",
            Self::EffectsRetro => "Retro",
            Self::EffectsComic => "Comic",
            Self::EffectsWordArt => "WordArt",
            Self::TemplateTitle => "Title",
            Self::TemplateVlog => "Vlog",
            Self::TemplateSubtitle => "Subtitle",
            Self::TemplateSocialMedia => "Social media",
            Self::TemplateSpark => "Spark",
            Self::TemplateNews => "News",
            Self::TemplateMessage => "Message",
        }
    }
}

/// Active selection inside the Editor `Text` tab left navigation tree (`NewTextInspector.qml` L351).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextTreeSelection {
    #[default]
    AddText,
    GroupChild(TextTreeGroup, TextTreeChild),
    AutoCaptions,
    LocalCaptions,
}

impl TextTreeSelection {
    /// Returns the owning top-level `TextTreeGroup` for this selection.
    #[must_use]
    pub const fn group(self) -> TextTreeGroup {
        match self {
            Self::AddText => TextTreeGroup::AddText,
            Self::GroupChild(group, _) => group,
            Self::AutoCaptions => TextTreeGroup::AutoCaptions,
            Self::LocalCaptions => TextTreeGroup::LocalCaptions,
        }
    }

    /// Human-readable heading for non-`Add text` empty/category panels.
    #[must_use]
    pub const fn display_label(self) -> &'static str {
        match self {
            Self::AddText => "Add text",
            Self::GroupChild(_, child) => child.label(),
            Self::AutoCaptions => "Auto captions",
            Self::LocalCaptions => "Local captions",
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

    /// Explicit composition canvas dimensions `(width, height)` for a non-Original CapCut
    /// `RatioSelectMenu.qml` aspect ratio preset (`None` for `"Original"` / `"Adapted"` / `"Custom"`).
    #[must_use]
    pub fn aspect_ratio_dimensions(&self) -> Option<(u32, u32)> {
        match self.aspect_ratio.as_str() {
            "16:9" => Some((1920, 1080)),
            "4:3" => Some((1440, 1080)),
            "2.35:1" => Some((1920, 818)),
            "2:1" => Some((1920, 960)),
            "1.85:1" => Some((1920, 1038)),
            "9:16" => Some((1080, 1920)),
            "3:4" => Some((1080, 1440)),
            "5.8-inch" => Some((1124, 2436)),
            "1:1" => Some((1080, 1080)),
            _ => None,
        }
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

/// The 9 track/clip categories configurable inside CapCut 10.0 `GlobalLinkageSettingDialog.qml`
/// (`LinkageSettingModel` in `VECreator.dll` `0x18166c440..0x18166d0b0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LinkageItemKind {
    Text,
    Effects,
    Stickers,
    Filters,
    Adjust,
    Overlay,
    Audio,
    SoundEffects,
    TextToSpeech,
}

impl LinkageItemKind {
    /// Exact CapCut 10.0 9-item display order (`4 + 4 + 1` grid in `GlobalLinkageSettingDialog.qml`).
    pub const ALL: [Self; 9] = [
        Self::Text,
        Self::Effects,
        Self::Stickers,
        Self::Filters,
        Self::Adjust,
        Self::Overlay,
        Self::Audio,
        Self::SoundEffects,
        Self::TextToSpeech,
    ];

    /// Stable `linkage_id` string from `LinkageSettingModel` (`VECreator.dll` `0x18166c454..0x18166cf56`).
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Effects => "effect",
            Self::Stickers => "sticker",
            Self::Filters => "filter",
            Self::Adjust => "adjust",
            Self::Overlay => "vice",
            Self::Audio => "music",
            Self::SoundEffects => "sound",
            Self::TextToSpeech => "tts",
        }
    }

    /// English display label (`pc_maintrack_linkage_panel_cliptype_*`).
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Text => "Text",
            Self::Effects => "Effects",
            Self::Stickers => "Stickers",
            Self::Filters => "Filters",
            Self::Adjust => "Adjust",
            Self::Overlay => "Overlay",
            Self::Audio => "Audio",
            Self::SoundEffects => "Sound effects",
            Self::TextToSpeech => "Text to speech",
        }
    }
}

/// Per-category main-track linkage toggles (`GlobalLinkageSettingDialog.qml`).
///
/// Matches CapCut 10.0 defaults: `Text`, `Effects`, `Stickers`, `Filters`, `Adjust`,
/// `Sound effects`, and `Text to speech` enabled; `Overlay` and `Audio` unchecked by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MainTrackLinkageSettings {
    pub text: bool,
    pub effects: bool,
    pub stickers: bool,
    pub filters: bool,
    pub adjust: bool,
    pub overlay: bool,
    pub audio: bool,
    pub sound_effects: bool,
    pub text_to_speech: bool,
}

impl Default for MainTrackLinkageSettings {
    fn default() -> Self {
        Self {
            text: true,
            effects: true,
            stickers: true,
            filters: true,
            adjust: true,
            overlay: false,
            audio: false,
            sound_effects: true,
            text_to_speech: true,
        }
    }
}

impl MainTrackLinkageSettings {
    #[must_use]
    pub const fn get(self, kind: LinkageItemKind) -> bool {
        match kind {
            LinkageItemKind::Text => self.text,
            LinkageItemKind::Effects => self.effects,
            LinkageItemKind::Stickers => self.stickers,
            LinkageItemKind::Filters => self.filters,
            LinkageItemKind::Adjust => self.adjust,
            LinkageItemKind::Overlay => self.overlay,
            LinkageItemKind::Audio => self.audio,
            LinkageItemKind::SoundEffects => self.sound_effects,
            LinkageItemKind::TextToSpeech => self.text_to_speech,
        }
    }

    pub fn set(&mut self, kind: LinkageItemKind, enabled: bool) {
        match kind {
            LinkageItemKind::Text => self.text = enabled,
            LinkageItemKind::Effects => self.effects = enabled,
            LinkageItemKind::Stickers => self.stickers = enabled,
            LinkageItemKind::Filters => self.filters = enabled,
            LinkageItemKind::Adjust => self.adjust = enabled,
            LinkageItemKind::Overlay => self.overlay = enabled,
            LinkageItemKind::Audio => self.audio = enabled,
            LinkageItemKind::SoundEffects => self.sound_effects = enabled,
            LinkageItemKind::TextToSpeech => self.text_to_speech = enabled,
        }
    }

    pub fn toggle(&mut self, kind: LinkageItemKind) {
        self.set(kind, !self.get(kind));
    }

    #[must_use]
    pub fn selected_count(self) -> usize {
        LinkageItemKind::ALL
            .into_iter()
            .filter(|&k| self.get(k))
            .count()
    }

    #[must_use]
    pub fn all_selected(self) -> bool {
        self.selected_count() == LinkageItemKind::ALL.len()
    }

    #[must_use]
    pub fn none_selected(self) -> bool {
        self.selected_count() == 0
    }

    pub fn set_all(&mut self, enabled: bool) {
        for kind in LinkageItemKind::ALL {
            self.set(kind, enabled);
        }
    }

    /// Tri-state `Select all` toggle (`GlobalLinkageSettingDialog.qml` `ButtonGroup`):
    /// if all 9 are checked -> uncheck all; if unchecked or partially checked -> check all 9.
    pub fn toggle_select_all(&mut self) {
        let target = !self.all_selected();
        self.set_all(target);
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

/// Video clip spatial transform properties (`SegmentTransformView.qml`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VideoTransform {
    pub scale_x: f32,
    pub scale_y: f32,
    pub uniform_scale: bool,
    pub pos_x: f32,
    pub pos_y: f32,
    pub rotate_deg: f32,
}

impl Default for VideoTransform {
    fn default() -> Self {
        Self {
            scale_x: 100.0,
            scale_y: 100.0,
            uniform_scale: true,
            pos_x: 0.0,
            pos_y: 0.0,
            rotate_deg: 0.0,
        }
    }
}

impl VideoTransform {
    /// Restores default identity transform (`100%`, `0`, `0`, `0.00°`).
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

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
    /// Image/video quality enhancement (`Enhance visuals` / `Enhance quality`).
    pub enhance_quality: bool,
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
            enhance_quality: false,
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

/// Active tab in Panel 2 when Timeline has clips and no clip is selected (`Project | Details`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ProjectInspectorTab {
    #[default]
    Project,
    Details,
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

/// Top-level tabs in the Video Clip Inspector (`DraftInspectorVideo.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum VideoInspectorTab {
    #[default]
    Video,
    Audio,
    Speed,
    Animation,
    Adjust,
    Ai,
}

impl VideoInspectorTab {
    pub const ALL: [Self; 6] = [
        Self::Video,
        Self::Audio,
        Self::Speed,
        Self::Animation,
        Self::Adjust,
        Self::Ai,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Video => "Video",
            Self::Audio => "Audio",
            Self::Speed => "Speed",
            Self::Animation => "Animation",
            Self::Adjust => "Adjust",
            Self::Ai => "AI stylize",
        }
    }
}

/// Sub-tabs inside the `Video` tab (`VideoSettingSubView.qml`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum VideoBasicSubTab {
    #[default]
    Basic,
    RemoveBg,
    Mask,
    Retouch,
}

impl VideoBasicSubTab {
    pub const ALL: [Self; 4] = [Self::Basic, Self::RemoveBg, Self::Mask, Self::Retouch];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Basic => "Basic",
            Self::RemoveBg => "Remove BG",
            Self::Mask => "Mask",
            Self::Retouch => "Retouch",
        }
    }
}

/// Complete domain state for an active Editor session.
#[derive(Debug, Clone, PartialEq)]
pub struct EditorWorkspaceState {
    pub layout_mode: EditorLayoutMode,
    pub active_media_tab: MediaMainTab,
    pub selected_tree_child: MediaTreeChild,
    pub expanded_groups: [bool; 6],
    pub selected_text_nav: TextTreeSelection,
    pub expanded_text_groups: [bool; 6],
    pub details: ProjectDetails,
    pub timeline: TimelineToolState,
    pub imported_media: Vec<ImportedMediaAsset>,
    /// Single active Media bin asset shown in the Player preview (`None` while marquee/multi-selected
    /// so the Player remains on `"Player-Timeline 01"`, matching CapCut 10.0).
    pub selected_media_id: Option<u64>,
    /// All currently selected Media bin asset IDs (single-click, `Ctrl+Click`, `Shift+Click`, or marquee box select).
    pub selected_media_ids: Vec<u64>,
    pub timeline_clips: Vec<TimelineClip>,
    pub next_timeline_clip_id: u64,
    pub selected_timeline_clip_id: Option<u64>,
    /// All currently selected Timeline clip IDs (single-click, `Ctrl+Click`, or marquee box select).
    pub selected_timeline_clip_ids: Vec<u64>,
    pub timeline_playhead_secs: f64,
    pub main_track: MainTrackHeaderState,
    /// Header toggle states for overlay video tracks (`index 0` = `track_index 1`, stacked upward).
    pub overlay_tracks: Vec<OverlayTrackHeaderState>,
    pub video_inspector_tab: VideoInspectorTab,
    pub video_sub_tab: VideoBasicSubTab,
    pub project_inspector_tab: ProjectInspectorTab,
    pub global_edits: [bool; 6],
    pub transform_expanded: bool,
    pub timeline_undo_stack: Vec<Vec<TimelineClip>>,
    pub timeline_redo_stack: Vec<Vec<TimelineClip>>,
    /// Timeline ruler markers `(time_secs, color_idx)` placed via `M` / `Alt+M`.
    pub timeline_markers: Vec<(f64, u8)>,
    /// Rotating marker color palette index (`0..6`) advanced by `Alt+M` (`Add marker with new color`).
    pub next_marker_color_idx: u8,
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
            // CapCut 10.0 `NewTextInspector.qml` L351: `Add text` selected by default; all expandable groups collapsed.
            selected_text_nav: TextTreeSelection::AddText,
            expanded_text_groups: [false; 6],
            details: ProjectDetails::new_draft(draft_name, projects_root),
            timeline: TimelineToolState::default(),
            imported_media: Vec::new(),
            selected_media_id: None,
            selected_media_ids: Vec::new(),
            timeline_clips: Vec::new(),
            next_timeline_clip_id: 1,
            selected_timeline_clip_id: None,
            selected_timeline_clip_ids: Vec::new(),
            timeline_playhead_secs: 0.0,
            main_track: MainTrackHeaderState::default(),
            overlay_tracks: Vec::new(),
            video_inspector_tab: VideoInspectorTab::Video,
            video_sub_tab: VideoBasicSubTab::Basic,
            project_inspector_tab: ProjectInspectorTab::Project,
            global_edits: [false; 6],
            transform_expanded: true,
            timeline_undo_stack: Vec::new(),
            timeline_redo_stack: Vec::new(),
            timeline_markers: Vec::new(),
            next_marker_color_idx: 0,
            auto_saved_time: None,
            preview_time_secs: 0.0,
            next_media_id: 1,
            credits_balance: 500,
            player_title: "Player-Timeline 01".to_owned(),
            is_playing: false,
            left_column_ratio: 0.6787,
            media_details_ratio: 0.5609,
            top_timeline_ratio: 0.5426,
        }
    }
}

/// Normalizes a local media file path for duplicate detection, matching CapCut 10.0
/// `LocalMediaInfoGridViewModel::onSigImportFinished` (`VECreator.dll` `0x182d80b98` `QDir::cleanPath`
/// + `0x180b8df20`) and `DraftStore::importMaterial` (`videoeditor.dll` `0x181331670`):
/// converts backslashes to forward slashes, collapses duplicate separators (preserving leading UNC `//`),
/// trims trailing slashes (preserving root/drive roots), and lowercases ASCII for Windows path equality.
#[must_use]
pub fn normalize_media_path_key(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let is_unc = trimmed.starts_with("\\\\") || trimmed.starts_with("//");
    let mut out = String::with_capacity(trimmed.len());
    if is_unc {
        out.push_str("//");
    }
    let mut prev_slash = is_unc;
    for ch in trimmed.chars() {
        let c = if ch == '\\' { '/' } else { ch };
        if c == '/' {
            if !prev_slash {
                out.push('/');
                prev_slash = true;
            }
        } else {
            out.push(c.to_ascii_lowercase());
            prev_slash = false;
        }
    }
    while out.len() > 1 && out.ends_with('/') {
        let is_drive_root = out.len() == 3 && out.as_bytes()[1] == b':';
        if is_drive_root || (is_unc && out.len() == 2) {
            break;
        }
        out.pop();
    }
    out
}

/// Registers or resolves an imported media asset cleanly without creating duplicates.
impl EditorWorkspaceState {
    /// Finds an already-imported media asset matching `path` (normalized slash/case equality).
    #[must_use]
    pub fn find_imported_media_by_path(&self, path: &str) -> Option<u64> {
        let key = normalize_media_path_key(path);
        if key.is_empty() {
            return None;
        }
        self.imported_media
            .iter()
            .find(|m| normalize_media_path_key(&m.path) == key)
            .map(|m| m.id)
    }

    /// Returns normalized path keys for all currently imported media assets (used to skip duplicate
    /// background decode work when the user re-imports an already-present file).
    #[must_use]
    pub fn imported_media_path_keys(&self) -> Vec<String> {
        self.imported_media
            .iter()
            .map(|m| normalize_media_path_key(&m.path))
            .filter(|k| !k.is_empty())
            .collect()
    }

    /// Registers a newly imported media file OR reuses the existing asset when the same normalized
    /// path is already present (`LocalMediaInfoGridViewModel::onSigImportFinished` `VECreator.dll`
    /// `0x182d80ae0..0x182d80e6e` + `DraftStore::importMaterial` `videoeditor.dll` `0x181331670`).
    /// Returns `(asset_id, is_new)`.
    #[allow(clippy::too_many_arguments)]
    pub fn upsert_imported_media(
        &mut self,
        path: String,
        file_name: String,
        kind: MediaAssetKind,
        duration_secs: f64,
        width: u32,
        height: u32,
        fps: f32,
        saved_hms: String,
    ) -> (u64, bool) {
        if let Some(existing_id) = self.find_imported_media_by_path(&path) {
            let already_single_selected = self.selected_media_id == Some(existing_id)
                && self.selected_media_ids.len() <= 1;
            self.clear_timeline_selection();
            if !already_single_selected {
                self.select_single_media(existing_id);
                self.preview_time_secs = 0.0;
                self.is_playing = false;
            }
            self.auto_saved_time = Some(saved_hms);
            return (existing_id, false);
        }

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
        self.select_single_media(id);
        self.clear_timeline_selection();
        self.preview_time_secs = 0.0;
        self.is_playing = false;
        self.auto_saved_time = Some(saved_hms);
        (id, true)
    }

    /// Applies CapCut 10.0's post-import Media bin selection (`VECreator.dll` `0x182d890db`):
    /// single-item imports select and preview that item without disturbing an already-selected
    /// preview; multi-item batch imports select all imported/matched items in the batch.
    pub fn select_imported_media_batch(&mut self, ids: Vec<u64>, saved_hms: String) {
        let mut unique: Vec<u64> = Vec::with_capacity(ids.len());
        for id in ids {
            if self.imported_media.iter().any(|m| m.id == id) && !unique.contains(&id) {
                unique.push(id);
            }
        }
        if unique.is_empty() {
            return;
        }
        self.clear_timeline_selection();
        if unique.len() == 1 {
            let id = unique[0];
            let already_single_selected =
                self.selected_media_id == Some(id) && self.selected_media_ids.len() <= 1;
            if !already_single_selected {
                self.select_single_media(id);
                self.preview_time_secs = 0.0;
                self.is_playing = false;
            }
        } else {
            self.set_media_box_selection(unique);
        }
        self.auto_saved_time = Some(saved_hms);
    }
}

impl EditorWorkspaceState {
    /// Registers a newly imported media file (or returns the existing asset ID if the same file
    /// path is already imported), selects it for preview, and updates the auto-saved clock.
    #[allow(clippy::too_many_arguments)]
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
        self.upsert_imported_media(
            path,
            file_name,
            kind,
            duration_secs,
            width,
            height,
            fps,
            saved_hms,
        )
        .0
    }

    /// Refines an already-imported media asset's metadata in-place once background probing completes.
    pub fn update_imported_media_metadata(
        &mut self,
        id: u64,
        duration_secs: f64,
        width: u32,
        height: u32,
        fps: f32,
    ) {
        if let Some(asset) = self.imported_media.iter_mut().find(|m| m.id == id) {
            if duration_secs.is_finite() && duration_secs > 0.0 {
                asset.duration_secs = duration_secs;
            }
            if width > 0 && height > 0 {
                asset.width = width;
                asset.height = height;
            }
            if fps.is_finite() && fps >= 1.0 {
                asset.fps = fps;
            }
        }
    }

    /// Returns the currently selected imported media item for single-card preview (if any).
    #[must_use]
    pub fn selected_media(&self) -> Option<&ImportedMediaAsset> {
        let id = self.selected_media_id?;
        self.imported_media.iter().find(|m| m.id == id)
    }

    /// Returns `true` when `media_id` belongs to the active single or multi-item Media bin selection.
    #[must_use]
    pub fn is_media_selected(&self, media_id: u64) -> bool {
        self.selected_media_id == Some(media_id) || self.selected_media_ids.contains(&media_id)
    }

    /// Returns `true` when at least one Media bin item is selected (single preview or marquee/multi-select).
    #[must_use]
    pub fn has_media_selection(&self) -> bool {
        self.selected_media_id.is_some() || !self.selected_media_ids.is_empty()
    }

    /// Returns all currently selected Media bin asset IDs (deduped and restricted to live assets).
    #[must_use]
    pub fn selected_media_ids_effective(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = self
            .selected_media_ids
            .iter()
            .copied()
            .filter(|id| self.imported_media.iter().any(|m| m.id == *id))
            .collect();
        if let Some(id) = self.selected_media_id {
            if self.imported_media.iter().any(|m| m.id == id) && !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    }

    /// Returns the count of selected Media bin items (shown in CapCut's `AI clipper` footer `"N items selected"`).
    #[must_use]
    pub fn selected_media_count(&self) -> usize {
        self.selected_media_ids_effective().len()
    }

    /// Selects a single Media bin item and activates single-card Player preview.
    pub fn select_single_media(&mut self, media_id: u64) {
        self.selected_media_id = Some(media_id);
        self.selected_media_ids.clear();
        self.selected_media_ids.push(media_id);
    }

    /// Replaces the Media bin selection from a marquee rubber-band box or `Shift+Click` range.
    /// Keeps `selected_media_id = None` so the Player stays on `"Player-Timeline 01"` (CapCut 10.0 REA).
    pub fn set_media_box_selection(&mut self, media_ids: Vec<u64>) {
        self.selected_media_ids.clear();
        for id in media_ids {
            if self.imported_media.iter().any(|m| m.id == id) && !self.selected_media_ids.contains(&id) {
                self.selected_media_ids.push(id);
            }
        }
        self.selected_media_id = None;
    }

    /// Toggles a Media bin item inside the multi-selection (`Ctrl+Click`).
    pub fn toggle_media_selected(&mut self, media_id: u64) {
        let mut ids = self.selected_media_ids_effective();
        if let Some(pos) = ids.iter().position(|&id| id == media_id) {
            ids.remove(pos);
        } else if self.imported_media.iter().any(|m| m.id == media_id) {
            ids.push(media_id);
        }
        self.selected_media_ids = ids;
        self.selected_media_id = if self.selected_media_ids.len() == 1 {
            Some(self.selected_media_ids[0])
        } else {
            None
        };
    }

    /// Clears all selected Media bin items (both preview selection and multi-selection).
    pub fn clear_media_selection(&mut self) {
        self.selected_media_id = None;
        self.selected_media_ids.clear();
    }

    /// Finds an imported media asset by id.
    #[must_use]
    pub fn media_by_id(&self, id: u64) -> Option<&ImportedMediaAsset> {
        self.imported_media.iter().find(|m| m.id == id)
    }

    /// Returns true if the given media asset has at least one clip placed on the Timeline.
    #[must_use]
    pub fn is_media_added_to_timeline(&self, media_id: u64) -> bool {
        self.timeline_clips.iter().any(|c| c.media_id == media_id)
    }

    /// Total duration across all Timeline tracks (main + overlay).
    #[must_use]
    pub fn timeline_duration_secs(&self) -> f64 {
        self.timeline_clips
            .iter()
            .map(TimelineClip::end_secs)
            .fold(0.0_f64, f64::max)
    }

    /// Total duration of the main video track (`track_index == 0`).
    #[must_use]
    pub fn main_track_duration_secs(&self) -> f64 {
        self.timeline_clips
            .iter()
            .filter(|c| c.track_index == 0)
            .map(TimelineClip::end_secs)
            .fold(0.0_f64, f64::max)
    }

    /// Number of overlay video tracks currently present above the main track (`0` when only main exists).
    #[must_use]
    pub fn overlay_track_count(&self) -> usize {
        let max_clip_track = self
            .timeline_clips
            .iter()
            .map(|c| c.track_index)
            .max()
            .unwrap_or(0);
        max_clip_track.max(self.overlay_tracks.len())
    }

    #[must_use]
    pub fn is_track_locked(&self, track_index: usize) -> bool {
        if track_index == 0 {
            self.main_track.locked
        } else {
            self.overlay_tracks
                .get(track_index - 1)
                .is_some_and(|t| t.locked)
        }
    }

    #[must_use]
    pub fn is_track_hidden(&self, track_index: usize) -> bool {
        if track_index == 0 {
            self.main_track.hidden
        } else {
            self.overlay_tracks
                .get(track_index - 1)
                .is_some_and(|t| t.hidden)
        }
    }

    #[must_use]
    pub fn is_track_muted(&self, track_index: usize) -> bool {
        if track_index == 0 {
            self.main_track.muted
        } else {
            self.overlay_tracks
                .get(track_index - 1)
                .is_some_and(|t| t.muted)
        }
    }

    /// Returns whether audio playback for `track_index` is silenced — either explicitly muted
    /// (`TrackAttribute & 0x01`, `videoeditor.dll` `0x18170d8e9`) or hidden (`TrackAttribute & 0x02`,
    /// `VECreator.dll` `0x18277765b` + `videoeditor.dll` `0x181718625` where hiding a track disables
    /// the entire NLE segment including both video and audio while preserving the independent Mute flag).
    #[must_use]
    pub fn is_track_audio_silenced(&self, track_index: usize) -> bool {
        self.is_track_muted(track_index) || self.is_track_hidden(track_index)
    }

    /// Removes any clips on `track_index` from the current Timeline selection (used when locking a track).
    pub fn deselect_clips_on_track(&mut self, track_index: usize) {
        let remaining: Vec<u64> = self
            .selected_timeline_clip_ids_effective()
            .into_iter()
            .filter(|&id| {
                self.timeline_clips
                    .iter()
                    .find(|c| c.id == id)
                    .is_some_and(|c| c.track_index != track_index)
            })
            .collect();
        self.set_timeline_clip_selection(remaining);
    }

    pub fn toggle_track_locked(&mut self, track_index: usize) {
        let now_locked = if track_index == 0 {
            self.main_track.locked = !self.main_track.locked;
            self.main_track.locked
        } else if let Some(t) = self.overlay_tracks.get_mut(track_index - 1) {
            t.locked = !t.locked;
            t.locked
        } else {
            false
        };
        if now_locked {
            self.deselect_clips_on_track(track_index);
        }
    }

    pub fn toggle_track_hidden(&mut self, track_index: usize) {
        if track_index == 0 {
            self.main_track.hidden = !self.main_track.hidden;
        } else if let Some(t) = self.overlay_tracks.get_mut(track_index - 1) {
            t.hidden = !t.hidden;
        }
    }

    pub fn toggle_track_muted(&mut self, track_index: usize) {
        if track_index == 0 {
            self.main_track.muted = !self.main_track.muted;
        } else if let Some(t) = self.overlay_tracks.get_mut(track_index - 1) {
            t.muted = !t.muted;
        }
    }

    /// Returns whether `[start_secs, start_secs + duration_secs)` overlaps any existing clip on `track_index`.
    #[must_use]
    pub fn has_overlap_on_track(
        &self,
        track_index: usize,
        start_secs: f64,
        duration_secs: f64,
        ignore_clip_id: Option<u64>,
    ) -> bool {
        match ignore_clip_id {
            Some(id) => self.has_overlap_on_track_excluding(track_index, start_secs, duration_secs, &[id]),
            None => self.has_overlap_on_track_excluding(track_index, start_secs, duration_secs, &[]),
        }
    }

    /// Checks whether `[start_secs, start_secs + duration_secs]` overlaps any clip on
    /// `track_index` outside `ignore_clip_ids` (used for 2D multi-clip drag placement).
    #[must_use]
    pub fn has_overlap_on_track_excluding(
        &self,
        track_index: usize,
        start_secs: f64,
        duration_secs: f64,
        ignore_clip_ids: &[u64],
    ) -> bool {
        let end_secs = start_secs + duration_secs.max(0.05);
        self.timeline_clips.iter().any(|c| {
            c.track_index == track_index
                && !ignore_clip_ids.contains(&c.id)
                && c.start_secs < end_secs - 1e-4
                && c.end_secs() > start_secs + 1e-4
        })
    }

    fn sync_overlay_tracks(&mut self) {
        let max_track = self
            .timeline_clips
            .iter()
            .map(|c| c.track_index)
            .max()
            .unwrap_or(0);
        if self.overlay_tracks.len() < max_track {
            self.overlay_tracks
                .resize(max_track, OverlayTrackHeaderState::default());
        } else {
            self.overlay_tracks.truncate(max_track);
        }
    }

    fn compact_empty_overlay_tracks(&mut self) {
        let max_track = self
            .timeline_clips
            .iter()
            .map(|c| c.track_index)
            .max()
            .unwrap_or(0);
        let mut t = 1;
        let mut limit = max_track;
        while t <= limit {
            let has_any = self.timeline_clips.iter().any(|c| c.track_index == t);
            if !has_any {
                for c in &mut self.timeline_clips {
                    if c.track_index > t {
                        c.track_index -= 1;
                    }
                }
                if t - 1 < self.overlay_tracks.len() {
                    self.overlay_tracks.remove(t - 1);
                }
                limit -= 1;
            } else {
                t += 1;
            }
        }
        self.sync_overlay_tracks();
    }

    /// Adds an imported media asset onto the Timeline via the Media card `+` (`Add to track`)
    /// button, matching CapCut 10.0 `MainTimeLineCanvasUtilsModelImpl::clickResourcesAdd`
    /// (`VECreator.dll` `0x1827a063b..0x1827a09ad`) + `lvve::DraftUpdate::insert_segment`
    /// (`videoeditor.dll` `0x1810e1110`):
    /// - Empty timeline or (`main_track_magnet` ON and Main Track unlocked): inserts on Main Track
    ///   (`track_index = 0`) at `timeline_playhead_secs` using the clip-midpoint seam rule and
    ///   ripple-compacts Main Track while keeping overlay tracks (`track_index >= 1`) stationary
    ///   (CapCut `videoeditor.dll` `addVideo` does not invoke `LinkageConsumer`).
    /// - Free-layer mode (`!main_track_magnet`) or locked Main Track: places at
    ///   `timeline_playhead_secs` on the lowest unlocked video track without overlap (or creates a
    ///   new overlay track above).
    /// Selects the newly placed clip, deselects the Media bin card, keeps the playhead stationary
    /// (unless timeline was empty -> `0.0`), and records an Undo snapshot.
    pub fn add_media_to_timeline(
        &mut self,
        media_id: u64,
        in_ratio: f32,
        out_ratio: f32,
        saved_hms: String,
    ) -> Option<u64> {
        let asset = self.media_by_id(media_id)?;
        let dur = asset.duration_secs.max(0.1);
        let in_r = in_ratio.clamp(0.0, 0.99) as f64;
        let out_r = out_ratio.clamp((in_r + 0.01) as f32, 1.0) as f64;
        let clip_dur = (out_r * dur - in_r * dur).max(0.1);

        let was_empty = self.timeline_clips.is_empty();
        let target_start = if was_empty {
            0.0
        } else {
            self.timeline_playhead_secs.max(0.0)
        };

        if was_empty || (self.timeline.main_track_magnet && !self.is_track_locked(0)) {
            return self.add_media_to_timeline_on_track(
                media_id,
                in_ratio,
                out_ratio,
                0,
                target_start,
                false,
                saved_hms,
            );
        }

        let max_existing = self.overlay_track_count();
        let first_candidate = usize::from(self.is_track_locked(0));
        for track_idx in first_candidate..=max_existing {
            if !self.is_track_locked(track_idx)
                && !self.has_overlap_on_track(track_idx, target_start, clip_dur, None)
            {
                return self.add_media_to_timeline_on_track(
                    media_id,
                    in_ratio,
                    out_ratio,
                    track_idx,
                    target_start,
                    false,
                    saved_hms,
                );
            }
        }
        self.add_media_to_timeline_on_track(
            media_id,
            in_ratio,
            out_ratio,
            max_existing + 1,
            target_start,
            true,
            saved_hms,
        )
    }

    /// Adds an imported media asset onto either the main track (`track_index == 0`) or an overlay
    /// video track above it (`track_index >= 1`). When `insert_new_track` is true on `track_index >= 1`,
    /// existing tracks at or above `track_index` shift upward by one lane (matching CapCut's cyan
    /// horizontal track-insertion line `MainTimeLineHighlightTipsTrack.qml`).
    #[allow(clippy::too_many_arguments)]
    pub fn add_media_to_timeline_on_track(
        &mut self,
        media_id: u64,
        in_ratio: f32,
        out_ratio: f32,
        track_index: usize,
        start_secs: f64,
        insert_new_track: bool,
        saved_hms: String,
    ) -> Option<u64> {
        let asset = self.media_by_id(media_id)?.clone();
        let dur = asset.duration_secs.max(0.1);
        let in_r = in_ratio.clamp(0.0, 0.99) as f64;
        let out_r = out_ratio.clamp((in_r + 0.01) as f32, 1.0) as f64;
        let trim_in_secs = in_r * dur;
        let trim_out_secs = (out_r * dur).max(trim_in_secs + 0.1);

        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();

        let was_empty = self.timeline_clips.is_empty();
        let effective_track = if was_empty { 0 } else { track_index };

        if effective_track > 0 {
            if insert_new_track {
                for c in &mut self.timeline_clips {
                    if c.track_index >= effective_track {
                        c.track_index += 1;
                    }
                }
                let idx = effective_track - 1;
                if idx <= self.overlay_tracks.len() {
                    self.overlay_tracks
                        .insert(idx, OverlayTrackHeaderState::default());
                } else {
                    self.overlay_tracks
                        .resize(effective_track, OverlayTrackHeaderState::default());
                }
            } else if self.overlay_tracks.len() < effective_track {
                self.overlay_tracks
                    .resize(effective_track, OverlayTrackHeaderState::default());
            }
        }

        let clip_id = self.next_timeline_clip_id;
        self.next_timeline_clip_id += 1;

        if effective_track == 0 && self.timeline.main_track_magnet && !was_empty {
            // Exact CapCut 10.0 `lvve::DraftUpdate::insert_segment` (`videoeditor.dll` `0x1810e1110`)
            // + `adjust_track_target_start_time` (`0x181110220`):
            // find the first Main Track clip whose midpoint (`start + dur * 0.5`) is `>= target_start`
            // (or append if `target_start >= last.end`) and ripple-compact Main Track from `0.0`.
            // Overlay tracks (`track_index >= 1`) stay stationary even when `linkage` is ON,
            // matching CapCut 10.0 (`videoeditor.dll` has no `LinkageConsumer` for `addVideo`).
            let target_start = start_secs.max(0.0);
            let mut main_clips: Vec<TimelineClip> = Vec::new();
            let mut other_clips: Vec<TimelineClip> = Vec::new();
            for c in self.timeline_clips.drain(..) {
                if c.track_index == 0 {
                    main_clips.push(c);
                } else {
                    other_clips.push(c);
                }
            }
            main_clips.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs));
            let insert_pos = if let Some(last) = main_clips.last() {
                if target_start >= last.end_secs() - 1e-4 {
                    main_clips.len()
                } else {
                    main_clips
                        .iter()
                        .position(|c| target_start <= c.start_secs + c.duration_secs() * 0.5 + 1e-4)
                        .unwrap_or(main_clips.len())
                }
            } else {
                0
            };
            let new_clip = TimelineClip {
                id: clip_id,
                media_id,
                track_index: 0,
                start_secs: target_start,
                trim_in_secs,
                trim_out_secs,
                transform: VideoTransform::default(),
                volume_db: 0.0,
                disabled: false,
                quick_tools: ClipQuickTools::default(),
            };
            main_clips.insert(insert_pos, new_clip);

            let mut cursor = 0.0;
            for c in &mut main_clips {
                c.start_secs = cursor;
                cursor = c.end_secs();
            }
            self.timeline_clips = main_clips;
            self.timeline_clips.extend(other_clips);
        } else {
            let placed_start = if was_empty { 0.0 } else { start_secs.max(0.0) };
            self.timeline_clips.push(TimelineClip {
                id: clip_id,
                media_id,
                track_index: effective_track,
                start_secs: placed_start,
                trim_in_secs,
                trim_out_secs,
                transform: VideoTransform::default(),
                volume_db: 0.0,
                disabled: false,
                quick_tools: ClipQuickTools::default(),
            });
        }

        self.sync_overlay_tracks();
        self.clear_media_selection();
        self.select_single_timeline_clip(clip_id);
        self.is_playing = false;
        if was_empty {
            self.timeline_playhead_secs = 0.0;
        }
        self.video_inspector_tab = VideoInspectorTab::Video;
        self.video_sub_tab = VideoBasicSubTab::Basic;
        self.auto_saved_time = Some(saved_hms);
        Some(clip_id)
    }

    /// Adds a batch of imported media items `(media_id, in_ratio, out_ratio)` sequentially to the
    /// Timeline via the `+` (`Add to track`) shortcut, recording a single Undo snapshot and
    /// multi-selecting all newly placed clips (matching CapCut 10.0 `addManyToTrack`).
    pub fn add_media_batch_to_timeline(
        &mut self,
        items: &[(u64, f32, f32)],
        saved_hms: String,
    ) -> Vec<u64> {
        if items.is_empty() {
            return Vec::new();
        }
        if items.len() == 1 {
            let (id, in_r, out_r) = items[0];
            return self
                .add_media_to_timeline(id, in_r, out_r, saved_hms)
                .into_iter()
                .collect();
        }

        let total_dur: f64 = items
            .iter()
            .filter_map(|&(id, in_r, out_r)| {
                let asset = self.media_by_id(id)?;
                let dur = asset.duration_secs.max(0.1);
                let lo = in_r.clamp(0.0, 0.99) as f64;
                let hi = out_r.clamp((lo + 0.01) as f32, 1.0) as f64;
                Some((hi * dur - lo * dur).max(0.1))
            })
            .sum();
        let was_empty = self.timeline_clips.is_empty();
        let target_start = if was_empty {
            0.0
        } else {
            self.timeline_playhead_secs.max(0.0)
        };

        if was_empty || (self.timeline.main_track_magnet && !self.is_track_locked(0)) {
            return self.add_media_batch_to_timeline_on_track(
                items,
                0,
                target_start,
                false,
                saved_hms,
            );
        }

        let max_existing = self.overlay_track_count();
        let first_candidate = usize::from(self.is_track_locked(0));
        for track_idx in first_candidate..=max_existing {
            if !self.is_track_locked(track_idx)
                && !self.has_overlap_on_track(track_idx, target_start, total_dur.max(0.1), None)
            {
                return self.add_media_batch_to_timeline_on_track(
                    items,
                    track_idx,
                    target_start,
                    false,
                    saved_hms,
                );
            }
        }
        self.add_media_batch_to_timeline_on_track(
            items,
            max_existing + 1,
            target_start,
            true,
            saved_hms,
        )
    }

    /// Adds a batch of imported media items sequentially onto a specific Timeline track (or a newly
    /// inserted overlay track), recording a single Undo snapshot and multi-selecting all newly
    /// created Timeline clips (matching CapCut 10.0 multi-media drag-and-drop).
    pub fn add_media_batch_to_timeline_on_track(
        &mut self,
        items: &[(u64, f32, f32)],
        track_index: usize,
        start_secs: f64,
        insert_new_track: bool,
        saved_hms: String,
    ) -> Vec<u64> {
        let mut resolved: Vec<(u64, f64, f64)> = Vec::new();
        for &(media_id, in_ratio, out_ratio) in items {
            let Some(asset) = self.media_by_id(media_id) else {
                continue;
            };
            let dur = asset.duration_secs.max(0.1);
            let in_r = in_ratio.clamp(0.0, 0.99) as f64;
            let out_r = out_ratio.clamp((in_r + 0.01) as f32, 1.0) as f64;
            let trim_in_secs = in_r * dur;
            let trim_out_secs = (out_r * dur).max(trim_in_secs + 0.1);
            resolved.push((media_id, trim_in_secs, trim_out_secs));
        }
        if resolved.is_empty() {
            return Vec::new();
        }

        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();

        let was_empty = self.timeline_clips.is_empty();
        let effective_track = if was_empty { 0 } else { track_index };

        if effective_track > 0 {
            if insert_new_track {
                for c in &mut self.timeline_clips {
                    if c.track_index >= effective_track {
                        c.track_index += 1;
                    }
                }
                let idx = effective_track - 1;
                if idx <= self.overlay_tracks.len() {
                    self.overlay_tracks
                        .insert(idx, OverlayTrackHeaderState::default());
                } else {
                    self.overlay_tracks
                        .resize(effective_track, OverlayTrackHeaderState::default());
                }
            } else if self.overlay_tracks.len() < effective_track {
                self.overlay_tracks
                    .resize(effective_track, OverlayTrackHeaderState::default());
            }
        }

        let mut created_ids = Vec::with_capacity(resolved.len());
        let mut new_clips = Vec::with_capacity(resolved.len());
        let mut cursor = if was_empty { 0.0 } else { start_secs.max(0.0) };
        for (media_id, trim_in_secs, trim_out_secs) in resolved {
            let clip_id = self.next_timeline_clip_id;
            self.next_timeline_clip_id += 1;
            created_ids.push(clip_id);
            let clip_dur = (trim_out_secs - trim_in_secs).max(0.1);
            new_clips.push(TimelineClip {
                id: clip_id,
                media_id,
                track_index: effective_track,
                start_secs: cursor,
                trim_in_secs,
                trim_out_secs,
                transform: VideoTransform::default(),
                volume_db: 0.0,
                disabled: false,
                quick_tools: ClipQuickTools::default(),
            });
            cursor += clip_dur;
        }

        if effective_track == 0 && self.timeline.main_track_magnet && !was_empty {
            let target_start = start_secs.max(0.0);
            let mut main_clips: Vec<TimelineClip> = Vec::new();
            let mut other_clips: Vec<TimelineClip> = Vec::new();
            for c in self.timeline_clips.drain(..) {
                if c.track_index == 0 {
                    main_clips.push(c);
                } else {
                    other_clips.push(c);
                }
            }
            main_clips.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs));
            let insert_pos = if let Some(last) = main_clips.last() {
                if target_start >= last.end_secs() - 1e-4 {
                    main_clips.len()
                } else {
                    main_clips
                        .iter()
                        .position(|c| target_start <= c.start_secs + c.duration_secs() * 0.5 + 1e-4)
                        .unwrap_or(main_clips.len())
                }
            } else {
                0
            };
            main_clips.splice(insert_pos..insert_pos, new_clips);
            let mut ripple_cursor = 0.0;
            for c in &mut main_clips {
                c.start_secs = ripple_cursor;
                ripple_cursor = c.end_secs();
            }
            self.timeline_clips = main_clips;
            self.timeline_clips.extend(other_clips);
        } else {
            self.timeline_clips.extend(new_clips);
        }

        self.sync_overlay_tracks();
        self.clear_media_selection();
        self.set_timeline_clip_selection(created_ids.clone());
        self.is_playing = false;
        if was_empty {
            self.timeline_playhead_secs = 0.0;
        }
        self.video_inspector_tab = VideoInspectorTab::Video;
        self.video_sub_tab = VideoBasicSubTab::Basic;
        self.auto_saved_time = Some(saved_hms);
        created_ids
    }

    /// Returns `true` when `clip_id` belongs to the active single or multi-clip Timeline selection.
    #[must_use]
    pub fn is_timeline_clip_selected(&self, clip_id: u64) -> bool {
        self.selected_timeline_clip_id == Some(clip_id)
            || self.selected_timeline_clip_ids.contains(&clip_id)
    }

    /// Returns `true` when any clip on `track_index` is currently selected.
    #[must_use]
    pub fn is_track_selected(&self, track_index: usize) -> bool {
        self.timeline_clips
            .iter()
            .any(|c| c.track_index == track_index && self.is_timeline_clip_selected(c.id))
    }

    /// Returns all currently selected valid Timeline clip IDs without duplicates.
    #[must_use]
    pub fn selected_timeline_clip_ids_effective(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = Vec::with_capacity(self.selected_timeline_clip_ids.len() + 1);
        for &id in &self.selected_timeline_clip_ids {
            if self.timeline_clips.iter().any(|c| c.id == id) && !ids.contains(&id) {
                ids.push(id);
            }
        }
        if let Some(id) = self.selected_timeline_clip_id {
            if self.timeline_clips.iter().any(|c| c.id == id) && !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    }

    /// Replaces the Timeline selection with a single clip.
    pub fn select_single_timeline_clip(&mut self, clip_id: u64) {
        self.selected_timeline_clip_id = Some(clip_id);
        self.selected_timeline_clip_ids.clear();
        self.selected_timeline_clip_ids.push(clip_id);
    }

    /// Toggles a clip inside the multi-selection (`Ctrl+Click`).
    pub fn toggle_timeline_clip_selected(&mut self, clip_id: u64) {
        let mut ids = self.selected_timeline_clip_ids_effective();
        if let Some(pos) = ids.iter().position(|&id| id == clip_id) {
            ids.remove(pos);
        } else if self.timeline_clips.iter().any(|c| c.id == clip_id) {
            ids.push(clip_id);
        }
        self.set_timeline_clip_selection(ids);
    }

    /// Replaces the Timeline selection with a deduplicated set of clip IDs (e.g. marquee box select).
    pub fn set_timeline_clip_selection(&mut self, clip_ids: Vec<u64>) {
        self.selected_timeline_clip_ids.clear();
        for id in clip_ids {
            if self.timeline_clips.iter().any(|c| c.id == id)
                && !self.selected_timeline_clip_ids.contains(&id)
            {
                self.selected_timeline_clip_ids.push(id);
            }
        }
        self.selected_timeline_clip_id = self.selected_timeline_clip_ids.last().copied();
    }

    /// Clears all selected Timeline clips.
    pub fn clear_timeline_selection(&mut self) {
        self.selected_timeline_clip_id = None;
        self.selected_timeline_clip_ids.clear();
    }

    /// Returns the currently selected primary Timeline clip (if any).
    #[must_use]
    pub fn selected_timeline_clip(&self) -> Option<&TimelineClip> {
        let id = self
            .selected_timeline_clip_id
            .or_else(|| self.selected_timeline_clip_ids.last().copied())?;
        self.timeline_clips.iter().find(|c| c.id == id)
    }

    /// Returns a mutable reference to the currently selected primary Timeline clip (if any).
    #[must_use]
    pub fn selected_timeline_clip_mut(&mut self) -> Option<&mut TimelineClip> {
        let id = self
            .selected_timeline_clip_id
            .or_else(|| self.selected_timeline_clip_ids.last().copied())?;
        self.timeline_clips.iter_mut().find(|c| c.id == id)
    }

    /// Resolves the effective media kind of a Timeline clip (`MediaAssetKind::Audio` for extracted
    /// audio segments even when referencing a Video media asset).
    #[must_use]
    pub fn effective_clip_kind(&self, clip: &TimelineClip) -> Option<MediaAssetKind> {
        if clip.quick_tools.is_extracted_audio {
            return Some(MediaAssetKind::Audio);
        }
        self.media_by_id(clip.media_id).map(|a| a.kind)
    }

    /// Returns the effective media kind of the currently selected primary Timeline clip (if any
    /// and on an unlocked track).
    #[must_use]
    pub fn selected_timeline_clip_kind(&self) -> Option<MediaAssetKind> {
        let clip = self.selected_timeline_clip()?;
        if self.is_track_locked(clip.track_index) {
            return None;
        }
        self.effective_clip_kind(clip)
    }

    /// Resolves the topmost visible Timeline clip covering `time_secs` (overlay tracks override the
    /// main track beneath them, matching CapCut's compositing order), falling back to a clip ending
    /// right at `time_secs` (`<= 0.05s`).
    #[must_use]
    pub fn active_timeline_clip_at(
        &self,
        time_secs: f64,
    ) -> Option<(&TimelineClip, &ImportedMediaAsset)> {
        let clip = self
            .timeline_clips
            .iter()
            .filter(|c| !c.disabled && !self.is_track_hidden(c.track_index))
            .filter(|c| time_secs >= c.start_secs && time_secs < c.end_secs())
            .max_by_key(|c| (c.track_index, c.id))
            .or_else(|| {
                self.timeline_clips
                    .iter()
                    .filter(|c| !c.disabled && !self.is_track_hidden(c.track_index))
                    .filter(|c| (time_secs - c.end_secs()).abs() <= 0.05)
                    .max_by_key(|c| (c.track_index, c.id))
            })
            .or_else(|| {
                self.timeline_clips
                    .iter()
                    .filter(|c| !c.disabled)
                    .filter(|c| time_secs >= c.start_secs && time_secs < c.end_secs())
                    .max_by_key(|c| (c.track_index, c.id))
            })?;
        let asset = self.media_by_id(clip.media_id)?;
        Some((clip, asset))
    }

    /// Resolves the topmost visible visual (`Video` / `Photo`) Timeline clip covering `time_secs`.
    /// Unlike `active_timeline_clip_at`, returns `None` inside empty gaps or when all covering
    /// tracks are hidden, holding the ending clip's last frame only when parked at the end of the
    /// Timeline (`time_secs >= timeline_duration_secs() - 0.05`).
    #[must_use]
    pub fn active_visible_video_clip_at(
        &self,
        time_secs: f64,
    ) -> Option<(&TimelineClip, &ImportedMediaAsset)> {
        let is_visual = |c: &&TimelineClip| {
            !c.quick_tools.is_extracted_audio
                && self
                    .media_by_id(c.media_id)
                    .is_some_and(|a| matches!(a.kind, MediaAssetKind::Video | MediaAssetKind::Photo))
        };
        let clip = self
            .timeline_clips
            .iter()
            .filter(|c| !c.disabled && !self.is_track_hidden(c.track_index))
            .filter(is_visual)
            .filter(|c| time_secs >= c.start_secs && time_secs < c.end_secs())
            .max_by_key(|c| (c.track_index, c.id))
            .or_else(|| {
                let total = self.timeline_duration_secs();
                if total > 0.0 && time_secs >= total - 0.05 {
                    self.timeline_clips
                        .iter()
                        .filter(|c| !c.disabled && !self.is_track_hidden(c.track_index))
                        .filter(is_visual)
                        .filter(|c| (time_secs - c.end_secs()).abs() <= 0.05)
                        .max_by_key(|c| (c.track_index, c.id))
                } else {
                    None
                }
            })?;
        let asset = self.media_by_id(clip.media_id)?;
        Some((clip, asset))
    }

    /// Looks ahead up to `lookahead_secs` after `time_secs` for the earliest visible video clip
    /// transition (e.g. entering an overlay track or returning to the main track when an overlay
    /// ends) so the playback engine can pre-warm the upcoming decoder for 0ms frame-accurate cuts.
    #[must_use]
    pub fn next_visible_video_transition_after(
        &self,
        time_secs: f64,
        lookahead_secs: f64,
    ) -> Option<(f64, &TimelineClip, &ImportedMediaAsset)> {
        if lookahead_secs <= 0.0 {
            return None;
        }
        let current_id = self
            .active_visible_video_clip_at(time_secs)
            .map(|(c, _)| c.id);
        let horizon = time_secs + lookahead_secs;
        let mut boundaries: Vec<f64> = Vec::new();
        for c in &self.timeline_clips {
            if c.disabled || self.is_track_hidden(c.track_index) {
                continue;
            }
            if c.start_secs > time_secs + 1e-4 && c.start_secs <= horizon {
                boundaries.push(c.start_secs);
            }
            let end = c.end_secs();
            if end > time_secs + 1e-4 && end <= horizon {
                boundaries.push(end);
            }
        }
        boundaries.sort_by(f64::total_cmp);
        boundaries.dedup_by(|a, b| (*a - *b).abs() < 1e-5);
        for t in boundaries {
            if let Some((next_clip, next_asset)) = self.active_visible_video_clip_at(t + 1e-4) {
                if Some(next_clip.id) != current_id {
                    return Some((t, next_clip, next_asset));
                }
            }
        }
        None
    }

    /// Returns all audible (`Video` / `Audio`) Timeline clips covering `time_secs` on non-hidden
    /// tracks, ordered deterministically by `(track_index, id)`. Matching CapCut 10.0 REA
    /// (`videoeditor.dll` `0x181718625`), hiding a track disables both video and audio output while
    /// preserving the track's independent Mute flag (`is_track_muted`).
    #[must_use]
    pub fn active_audio_clips_at(&self, time_secs: f64) -> Vec<(&TimelineClip, &ImportedMediaAsset)> {
        let mut out: Vec<(&TimelineClip, &ImportedMediaAsset)> = self
            .timeline_clips
            .iter()
            .filter(|c| !c.disabled && !c.quick_tools.audio_extracted && !self.is_track_hidden(c.track_index))
            .filter(|c| time_secs >= c.start_secs && time_secs < c.end_secs())
            .filter_map(|c| {
                let asset = self.media_by_id(c.media_id)?;
                matches!(asset.kind, MediaAssetKind::Video | MediaAssetKind::Audio)
                    .then_some((c, asset))
            })
            .collect();
        out.sort_by_key(|(c, _)| (c.track_index, c.id));
        out
    }

    /// Returns the primary composition canvas dimensions `(width, height)` anchored to the first
    /// visual clip on Main Track (falling back to the first visual clip on any track), overridden
    /// when `details.aspect_ratio` selects an explicit CapCut `RatioSelectMenu.qml` preset.
    #[must_use]
    pub fn timeline_canvas_dimensions(&self) -> Option<(u32, u32)> {
        let pick_dim = |track_filter: Option<usize>| -> Option<(u32, u32)> {
            self.timeline_clips
                .iter()
                .filter(|c| track_filter.is_none_or(|t| c.track_index == t))
                .filter_map(|c| self.media_by_id(c.media_id))
                .find(|a| {
                    matches!(a.kind, MediaAssetKind::Video | MediaAssetKind::Photo)
                        && a.width > 0
                        && a.height > 0
                })
                .map(|a| (a.width, a.height))
        };
        let orig = pick_dim(Some(0)).or_else(|| pick_dim(None));
        if let Some(override_dims) = self.details.aspect_ratio_dimensions() {
            return orig.map(|_| override_dims);
        }
        orig
    }

    /// Deletes all currently selected unlocked Timeline clips as a single undoable edit, compacts
    /// the main track when magnet is ON, collapses any overlay tracks left completely empty, and
    /// deletes/shifts linked overlay clips when `linkage && linkage_settings.overlay` is enabled.
    pub fn delete_selected_timeline_clip(&mut self) -> bool {
        let mut removable: Vec<u64> = self
            .selected_timeline_clip_ids_effective()
            .into_iter()
            .filter(|id| {
                self.timeline_clips
                    .iter()
                    .find(|c| c.id == *id)
                    .is_some_and(|c| !self.is_track_locked(c.track_index))
            })
            .collect();
        if removable.is_empty() {
            return false;
        }
        let link_overlays = self.timeline.linkage && self.timeline.linkage_settings.overlay;
        let main_before: Vec<(u64, f64, f64)> = self
            .timeline_clips
            .iter()
            .filter(|c| c.track_index == 0)
            .map(|c| (c.id, c.start_secs, c.end_secs()))
            .collect();
        let deleted_main_spans: Vec<(f64, f64)> = main_before
            .iter()
            .filter(|(id, _, _)| removable.contains(id))
            .map(|&(_, s, e)| (s, e))
            .collect();
        if link_overlays && !deleted_main_spans.is_empty() {
            let linked_ov: Vec<u64> = self
                .timeline_clips
                .iter()
                .filter(|c| c.track_index > 0 && !self.is_track_locked(c.track_index))
                .filter(|c| {
                    deleted_main_spans
                        .iter()
                        .any(|&(ms, me)| c.start_secs >= ms - 1e-4 && c.start_secs < me - 1e-4)
                })
                .map(|c| c.id)
                .collect();
            for oid in linked_ov {
                if !removable.contains(&oid) {
                    removable.push(oid);
                }
            }
        }
        let overlay_parents: Vec<(u64, u64, f64)> = if link_overlays {
            self.collect_linked_overlay_parents(&main_before)
        } else {
            Vec::new()
        };

        let mut removed_main = false;
        let mut removed_overlay = false;
        for c in &self.timeline_clips {
            if removable.contains(&c.id) {
                if c.track_index == 0 {
                    removed_main = true;
                } else {
                    removed_overlay = true;
                }
            }
        }
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();
        self.timeline_clips.retain(|c| !removable.contains(&c.id));
        if removed_main && self.timeline.main_track_magnet {
            self.compact_main_track();
            if link_overlays {
                self.apply_linked_overlay_shifts(&overlay_parents);
            }
        }
        if removed_overlay {
            self.compact_empty_overlay_tracks();
        }
        self.clear_timeline_selection();
        self.is_playing = false;
        let max_t = self.timeline_duration_secs();
        if self.timeline_playhead_secs > max_t {
            self.timeline_playhead_secs = max_t;
        }
        true
    }

    /// Splits the selected Timeline clip at `timeline_playhead_secs` if playhead lies strictly inside it.
    pub fn split_selected_timeline_clip(&mut self) -> bool {
        let Some(sel_id) = self.selected_timeline_clip_id else {
            return false;
        };
        let Some(idx) = self.timeline_clips.iter().position(|c| c.id == sel_id) else {
            return false;
        };
        let clip = self.timeline_clips[idx].clone();
        let t = self.timeline_playhead_secs;
        if t <= clip.start_secs + 0.08 || t >= clip.end_secs() - 0.08 {
            return false;
        }
        let split_offset = t - clip.start_secs;
        let split_src = clip.trim_in_secs + split_offset;

        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();

        let right_id = self.next_timeline_clip_id;
        self.next_timeline_clip_id += 1;

        self.timeline_clips[idx].trim_out_secs = split_src;
        let mut right_tools = clip.quick_tools;
        right_tools.extracted_audio_clip_id = None;
        let right = TimelineClip {
            id: right_id,
            media_id: clip.media_id,
            track_index: clip.track_index,
            start_secs: t,
            trim_in_secs: split_src,
            trim_out_secs: clip.trim_out_secs,
            transform: clip.transform,
            volume_db: clip.volume_db,
            disabled: clip.disabled,
            quick_tools: right_tools,
        };
        self.timeline_clips.insert(idx + 1, right);
        self.select_single_timeline_clip(right_id);
        true
    }

    /// Splits the selected unlocked clip(s) straddling `timeline_playhead_secs` — or, when no
    /// selected clip covers the playhead, falls back to the topmost unlocked clip under the
    /// playhead (matching CapCut's `Split` `C` shortcut).
    pub fn split_timeline_at_playhead(&mut self) -> bool {
        let t = self.timeline_playhead_secs;
        let selected_ids = self.selected_timeline_clip_ids_effective();
        let mut target_ids: Vec<u64> = self
            .timeline_clips
            .iter()
            .filter(|c| {
                selected_ids.contains(&c.id)
                    && !self.is_track_locked(c.track_index)
                    && t > c.start_secs + 0.08
                    && t < c.end_secs() - 0.08
            })
            .map(|c| c.id)
            .collect();
        if target_ids.is_empty() {
            if let Some(fallback) = self
                .timeline_clips
                .iter()
                .filter(|c| {
                    !self.is_track_locked(c.track_index)
                        && t > c.start_secs + 0.08
                        && t < c.end_secs() - 0.08
                })
                .max_by_key(|c| (c.track_index, c.id))
            {
                target_ids.push(fallback.id);
            }
        }
        self.split_clip_ids_at_playhead(&target_ids)
    }

    /// Splits EVERY unlocked clip across ALL tracks straddling `timeline_playhead_secs` in a
    /// single undoable edit (`Split all` `Ctrl+Shift+B`).
    pub fn split_all_timeline_at_playhead(&mut self) -> bool {
        let t = self.timeline_playhead_secs;
        let target_ids: Vec<u64> = self
            .timeline_clips
            .iter()
            .filter(|c| {
                !self.is_track_locked(c.track_index)
                    && t > c.start_secs + 0.08
                    && t < c.end_secs() - 0.08
            })
            .map(|c| c.id)
            .collect();
        self.split_clip_ids_at_playhead(&target_ids)
    }

    fn split_clip_ids_at_playhead(&mut self, target_ids: &[u64]) -> bool {
        if target_ids.is_empty() {
            return false;
        }
        let t = self.timeline_playhead_secs;
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();

        let mut new_right_ids = Vec::with_capacity(target_ids.len());
        let mut i = 0;
        while i < self.timeline_clips.len() {
            let cid = self.timeline_clips[i].id;
            if target_ids.contains(&cid) {
                let clip = self.timeline_clips[i].clone();
                if t > clip.start_secs + 0.08 && t < clip.end_secs() - 0.08 {
                    let split_src = clip.trim_in_secs + (t - clip.start_secs);
                    let right_id = self.next_timeline_clip_id;
                    self.next_timeline_clip_id += 1;
                    self.timeline_clips[i].trim_out_secs = split_src;
                    let mut right_tools = clip.quick_tools;
                    right_tools.extracted_audio_clip_id = None;
                    let right = TimelineClip {
                        id: right_id,
                        media_id: clip.media_id,
                        track_index: clip.track_index,
                        start_secs: t,
                        trim_in_secs: split_src,
                        trim_out_secs: clip.trim_out_secs,
                        transform: clip.transform,
                        volume_db: clip.volume_db,
                        disabled: clip.disabled,
                        quick_tools: right_tools,
                    };
                    self.timeline_clips.insert(i + 1, right);
                    new_right_ids.push(right_id);
                    i += 2;
                    continue;
                }
            }
            i += 1;
        }
        if new_right_ids.is_empty() {
            self.timeline_undo_stack.pop();
            return false;
        }
        self.set_timeline_clip_selection(new_right_ids);
        true
    }

    /// CapCut 10.0 `MainTimeLineSegmentViewModel::clicked` in `Split (B)` (`Cutting`) mode:
    /// splits the specified unlocked clip at `split_time_secs` WITHOUT moving `timeline_playhead_secs`
    /// and WITHOUT altering the existing Timeline clip selection (verified in CapCut 10.0.0.4298 REA).
    pub fn split_timeline_clip_at_time(&mut self, clip_id: u64, split_time_secs: f64) -> bool {
        let Some(idx) = self.timeline_clips.iter().position(|c| c.id == clip_id) else {
            return false;
        };
        let clip = self.timeline_clips[idx].clone();
        if self.is_track_locked(clip.track_index) {
            return false;
        }
        if split_time_secs <= clip.start_secs + 0.08 || split_time_secs >= clip.end_secs() - 0.08 {
            return false;
        }
        let split_src = clip.trim_in_secs + (split_time_secs - clip.start_secs);
        let was_selected = self.is_timeline_clip_selected(clip_id);
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();

        let right_id = self.next_timeline_clip_id;
        self.next_timeline_clip_id += 1;

        self.timeline_clips[idx].trim_out_secs = split_src;
        let mut right_tools = clip.quick_tools;
        right_tools.extracted_audio_clip_id = None;
        let right = TimelineClip {
            id: right_id,
            media_id: clip.media_id,
            track_index: clip.track_index,
            start_secs: split_time_secs,
            trim_in_secs: split_src,
            trim_out_secs: clip.trim_out_secs,
            transform: clip.transform,
            volume_db: clip.volume_db,
            disabled: clip.disabled,
            quick_tools: right_tools,
        };
        self.timeline_clips.insert(idx + 1, right);
        // CapCut 10.0 `Split (B)` (`media_1797166246972_188006fc.mp4` `split_10_12.png` vs `frame_20..22`):
        // if the split clip was selected, advance selection to its newly created right piece;
        // if it was unselected, leave existing selection untouched.
        if was_selected {
            if self.selected_timeline_clip_id == Some(clip_id) {
                self.selected_timeline_clip_id = Some(right_id);
            }
            if let Some(slot) = self
                .selected_timeline_clip_ids
                .iter_mut()
                .find(|id| **id == clip_id)
            {
                *slot = right_id;
            } else {
                self.selected_timeline_clip_ids.push(right_id);
            }
        }
        true
    }

    /// CapCut 10.0 `MainTimeLineCanvasModelImpl::selectForwardSegments` (`Select leftward`, `[`,
    /// `VECreator.dll` `0x18273faf0..0x18273fe6c`): selects every unlocked clip across ALL tracks
    /// whose `start_secs < cursor_time_secs` (including any clip straddling `cursor_time_secs`).
    pub fn select_timeline_clips_leftward(&mut self, cursor_time_secs: f64) -> Vec<u64> {
        let t = cursor_time_secs.max(0.0);
        let ids: Vec<u64> = self
            .timeline_clips
            .iter()
            .filter(|c| !self.is_track_locked(c.track_index) && c.start_secs < t)
            .map(|c| c.id)
            .collect();
        self.set_timeline_clip_selection(ids.clone());
        ids
    }

    /// CapCut 10.0 `MainTimeLineCanvasModelImpl::selectBackwardSegments` (`Select rightward`, `]`,
    /// `VECreator.dll` `0x18273f190..0x18273f50c`): selects every unlocked clip across ALL tracks
    /// whose `end_secs() > cursor_time_secs` (including any clip straddling `cursor_time_secs`).
    pub fn select_timeline_clips_rightward(&mut self, cursor_time_secs: f64) -> Vec<u64> {
        let t = cursor_time_secs.max(0.0);
        let ids: Vec<u64> = self
            .timeline_clips
            .iter()
            .filter(|c| !self.is_track_locked(c.track_index) && c.end_secs() > t)
            .map(|c| c.id)
            .collect();
        self.set_timeline_clip_selection(ids.clone());
        ids
    }

    /// Shifts a group of unlocked clips horizontally by `delta_secs`, clamping against `t = 0.0`
    /// and any non-group clips on the same track so dragging a `Select leftward`/`Select rightward`
    /// selection never overlaps unrelated segments (`MainTimeLine.qml:892-915`).
    pub fn shift_timeline_clips_horizontally(&mut self, clip_ids: &[u64], delta_secs: f64) -> bool {
        if clip_ids.is_empty() || delta_secs.abs() <= 1e-6 {
            return false;
        }
        let mut min_delta = f64::NEG_INFINITY;
        let mut max_delta = f64::INFINITY;
        let mut movable_ids = Vec::new();
        for c in &self.timeline_clips {
            if !clip_ids.contains(&c.id) || self.is_track_locked(c.track_index) {
                continue;
            }
            movable_ids.push(c.id);
            min_delta = min_delta.max(-c.start_secs);
            for other in &self.timeline_clips {
                if other.track_index != c.track_index || clip_ids.contains(&other.id) {
                    continue;
                }
                if other.end_secs() <= c.start_secs + 1e-4 {
                    min_delta = min_delta.max(other.end_secs() - c.start_secs);
                } else if other.start_secs >= c.end_secs() - 1e-4 {
                    max_delta = max_delta.min(other.start_secs - c.end_secs());
                }
            }
        }
        if movable_ids.is_empty() {
            return false;
        }
        let clamped = delta_secs.clamp(min_delta, max_delta);
        if clamped.abs() <= 1e-6 {
            return false;
        }
        for c in &mut self.timeline_clips {
            if movable_ids.contains(&c.id) {
                c.start_secs = (c.start_secs + clamped).max(0.0);
            }
        }
        true
    }

    /// CapCut 10.0 `MainTimeLineHighlightTipsSegment.qml` multi-clip horizontal drag preview:
    /// returns `(track_index, start_secs, end_secs)` for every dragged unlocked clip's dark gray
    /// rounded placeholder slot (respecting `main_track_magnet` compaction & reordering on Main Track).
    #[must_use]
    pub fn preview_group_drag_placeholders(
        &self,
        clip_ids: &[u64],
        delta_secs: f64,
    ) -> Vec<(usize, f64, f64)> {
        let mut out = Vec::new();
        if clip_ids.is_empty() {
            return out;
        }
        // Main Track (`track_index == 0`)
        if !self.is_track_locked(0) {
            let mut dragged_main: Vec<&TimelineClip> = self
                .timeline_clips
                .iter()
                .filter(|c| c.track_index == 0 && clip_ids.contains(&c.id))
                .collect();
            dragged_main.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs).then(a.id.cmp(&b.id)));
            if !dragged_main.is_empty() {
                if self.timeline.main_track_magnet {
                    let mut unselected: Vec<&TimelineClip> = self
                        .timeline_clips
                        .iter()
                        .filter(|c| c.track_index == 0 && !clip_ids.contains(&c.id))
                        .collect();
                    unselected.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs).then(a.id.cmp(&b.id)));
                    let target_start = (dragged_main[0].start_secs + delta_secs).max(0.0);
                    let insert_at = unselected
                        .iter()
                        .take_while(|c| (c.start_secs + c.duration_secs() * 0.5) < target_start)
                        .count();
                    let mut cursor: f64 = unselected[..insert_at].iter().map(|c| c.duration_secs()).sum();
                    for c in dragged_main {
                        let dur = c.duration_secs();
                        out.push((0, cursor, cursor + dur));
                        cursor += dur;
                    }
                } else {
                    let clamped = self.clamped_track_group_delta(0, clip_ids, delta_secs);
                    for c in dragged_main {
                        let s = (c.start_secs + clamped).max(0.0);
                        out.push((0, s, s + c.duration_secs()));
                    }
                }
            }
        }
        // Overlay tracks (`track_index >= 1`)
        let max_track = self.timeline_clips.iter().map(|c| c.track_index).max().unwrap_or(0);
        for ti in 1..=max_track {
            if self.is_track_locked(ti) {
                continue;
            }
            let dragged_ov: Vec<&TimelineClip> = self
                .timeline_clips
                .iter()
                .filter(|c| c.track_index == ti && clip_ids.contains(&c.id))
                .collect();
            if dragged_ov.is_empty() {
                continue;
            }
            let clamped = self.clamped_track_group_delta(ti, clip_ids, delta_secs);
            for c in dragged_ov {
                let s = (c.start_secs + clamped).max(0.0);
                out.push((ti, s, s + c.duration_secs()));
            }
        }
        out
    }

    fn clamped_track_group_delta(&self, track_index: usize, clip_ids: &[u64], delta_secs: f64) -> f64 {
        let mut min_delta = f64::NEG_INFINITY;
        let mut max_delta = f64::INFINITY;
        let mut any = false;
        for c in &self.timeline_clips {
            if c.track_index != track_index || !clip_ids.contains(&c.id) {
                continue;
            }
            any = true;
            min_delta = min_delta.max(-c.start_secs);
            for other in &self.timeline_clips {
                if other.track_index != track_index || clip_ids.contains(&other.id) {
                    continue;
                }
                if other.end_secs() <= c.start_secs + 1e-4 {
                    min_delta = min_delta.max(other.end_secs() - c.start_secs);
                } else if other.start_secs >= c.end_secs() - 1e-4 {
                    max_delta = max_delta.min(other.start_secs - c.end_secs());
                }
            }
        }
        if !any {
            0.0
        } else {
            delta_secs.clamp(min_delta, max_delta)
        }
    }

    /// Commits a CapCut 10.0 horizontal multi-clip group drag (`Select leftward`/`Select rightward` or
    /// multi-selected drag) in a single undoable step:
    /// - When `main_track_magnet` is ON: reorders dragged Main-track clips cleanly into their target
    ///   slot with zero gap (so dragging trailing clips right and dropping snaps back cleanly!).
    /// - When `main_track_magnet` is OFF: shifts Main-track clips freely without overlapping.
    /// - Overlay tracks (`track_index >= 1`) shift horizontally by clamped `delta_secs`.
    pub fn commit_group_drag_horizontally(&mut self, clip_ids: &[u64], delta_secs: f64) -> bool {
        if clip_ids.is_empty() || delta_secs.abs() <= 1e-4 {
            return false;
        }
        let prev = self.timeline_clips.clone();
        // 1. Main track
        if !self.is_track_locked(0) {
            let has_dragged_main = self
                .timeline_clips
                .iter()
                .any(|c| c.track_index == 0 && clip_ids.contains(&c.id));
            if has_dragged_main {
                if self.timeline.main_track_magnet {
                    let mut dragged_main: Vec<TimelineClip> = self
                        .timeline_clips
                        .iter()
                        .filter(|c| c.track_index == 0 && clip_ids.contains(&c.id))
                        .cloned()
                        .collect();
                    dragged_main.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs).then(a.id.cmp(&b.id)));
                    let mut unselected: Vec<TimelineClip> = self
                        .timeline_clips
                        .iter()
                        .filter(|c| c.track_index == 0 && !clip_ids.contains(&c.id))
                        .cloned()
                        .collect();
                    unselected.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs).then(a.id.cmp(&b.id)));
                    let target_start = (dragged_main[0].start_secs + delta_secs).max(0.0);
                    let insert_at = unselected
                        .iter()
                        .take_while(|c| (c.start_secs + c.duration_secs() * 0.5) < target_start)
                        .count();
                    let mut ordered_main = Vec::with_capacity(unselected.len() + dragged_main.len());
                    ordered_main.extend(unselected[..insert_at].iter().cloned());
                    ordered_main.extend(dragged_main);
                    ordered_main.extend(unselected[insert_at..].iter().cloned());
                    let mut cursor = 0.0;
                    for c in &mut ordered_main {
                        c.start_secs = cursor;
                        cursor += c.duration_secs();
                    }
                    let overlays: Vec<TimelineClip> = self
                        .timeline_clips
                        .iter()
                        .filter(|c| c.track_index != 0)
                        .cloned()
                        .collect();
                    self.timeline_clips = ordered_main;
                    self.timeline_clips.extend(overlays);
                } else {
                    let clamped = self.clamped_track_group_delta(0, clip_ids, delta_secs);
                    if clamped.abs() > 1e-6 {
                        for c in &mut self.timeline_clips {
                            if c.track_index == 0 && clip_ids.contains(&c.id) {
                                c.start_secs = (c.start_secs + clamped).max(0.0);
                            }
                        }
                    }
                }
            }
        }
        // 2. Overlay tracks
        let max_track = self.timeline_clips.iter().map(|c| c.track_index).max().unwrap_or(0);
        for ti in 1..=max_track {
            if self.is_track_locked(ti) {
                continue;
            }
            let clamped = self.clamped_track_group_delta(ti, clip_ids, delta_secs);
            if clamped.abs() > 1e-6 {
                for c in &mut self.timeline_clips {
                    if c.track_index == ti && clip_ids.contains(&c.id) {
                        c.start_secs = (c.start_secs + clamped).max(0.0);
                    }
                }
            }
        }
        if self.timeline_clips != prev {
            self.timeline_undo_stack.push(prev);
            self.timeline_redo_stack.clear();
            true
        } else {
            false
        }
    }

    /// Trims either a single clip or all multi-selected unlocked clips (`multi_cutLeft`/`multi_cutRight`)
    /// on the requested edge by `delta_secs`.
    pub fn trim_selected_timeline_clips(&mut self, anchor_clip_id: u64, is_left: bool, delta_secs: f64) -> bool {
        let sel = self.selected_timeline_clip_ids_effective();
        if sel.len() > 1 && sel.contains(&anchor_clip_id) {
            let mut any = false;
            for cid in sel {
                if self.trim_timeline_clip(cid, is_left, delta_secs) {
                    any = true;
                }
            }
            any
        } else {
            self.trim_timeline_clip(anchor_clip_id, is_left, delta_secs)
        }
    }

    /// `Delete left (Q)`: trims the portion of the selected (or playhead-covered) unlocked clip
    /// to the left of `timeline_playhead_secs`, compacting Main Track when magnet is ON.
    pub fn delete_left_of_playhead(&mut self) -> bool {
        self.delete_side_at_playhead(true)
    }

    /// `Delete right (W)`: trims the portion of the selected (or playhead-covered) unlocked clip
    /// to the right of `timeline_playhead_secs`, compacting Main Track when magnet is ON.
    pub fn delete_right_of_playhead(&mut self) -> bool {
        self.delete_side_at_playhead(false)
    }

    fn delete_side_at_playhead(&mut self, delete_left: bool) -> bool {
        let t = self.timeline_playhead_secs;
        let sel_ids = self.selected_timeline_clip_ids_effective();
        let target_idx = self
            .timeline_clips
            .iter()
            .position(|c| {
                sel_ids.contains(&c.id)
                    && !self.is_track_locked(c.track_index)
                    && t > c.start_secs + 0.08
                    && t < c.end_secs() - 0.08
            })
            .or_else(|| {
                self.timeline_clips
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| {
                        !self.is_track_locked(c.track_index)
                            && t > c.start_secs + 0.08
                            && t < c.end_secs() - 0.08
                    })
                    .max_by_key(|(_, c)| (c.track_index, c.id))
                    .map(|(idx, _)| idx)
            });
        let Some(idx) = target_idx else {
            return false;
        };
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();

        let clip_id = self.timeline_clips[idx].id;
        let track_index = self.timeline_clips[idx].track_index;
        let link_overlays =
            track_index == 0 && self.timeline.main_track_magnet && self.timeline.linkage && self.timeline.linkage_settings.overlay;
        let main_before: Vec<(u64, f64, f64)> = if link_overlays {
            self.timeline_clips
                .iter()
                .filter(|c| c.track_index == 0)
                .map(|c| (c.id, c.start_secs, c.end_secs()))
                .collect()
        } else {
            Vec::new()
        };
        let overlay_parents = if link_overlays {
            self.collect_linked_overlay_parents(&main_before)
        } else {
            Vec::new()
        };

        let split_src = self.timeline_clips[idx].trim_in_secs + (t - self.timeline_clips[idx].start_secs);
        if delete_left {
            self.timeline_clips[idx].trim_in_secs = split_src;
            self.timeline_clips[idx].start_secs = t;
            if track_index == 0 && self.timeline.main_track_magnet {
                self.compact_main_track();
                if link_overlays {
                    self.apply_linked_overlay_shifts(&overlay_parents);
                }
            }
            if let Some(c) = self.timeline_clips.iter().find(|c| c.id == clip_id) {
                self.timeline_playhead_secs = c.start_secs;
            }
        } else {
            self.timeline_clips[idx].trim_out_secs = split_src;
            if track_index == 0 && self.timeline.main_track_magnet {
                self.compact_main_track();
                if link_overlays {
                    self.apply_linked_overlay_shifts(&overlay_parents);
                }
            }
        }
        self.select_single_timeline_clip(clip_id);
        let total = self.timeline_duration_secs();
        if self.timeline_playhead_secs > total {
            self.timeline_playhead_secs = total;
        }
        self.is_playing = false;
        true
    }

    /// `Activate/Deactivate clip (V)`: toggles `disabled` on all selected unlocked clips in a
    /// single undoable edit (deactivates if any selected clip is active; reactivates if all are disabled).
    pub fn toggle_activate_selected_clips(&mut self) -> bool {
        let targets: Vec<u64> = self
            .selected_timeline_clip_ids_effective()
            .into_iter()
            .filter(|id| {
                self.timeline_clips
                    .iter()
                    .find(|c| c.id == *id)
                    .is_some_and(|c| !self.is_track_locked(c.track_index))
            })
            .collect();
        if targets.is_empty() {
            return false;
        }
        let any_active = self
            .timeline_clips
            .iter()
            .any(|c| targets.contains(&c.id) && !c.disabled);
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();
        for c in &mut self.timeline_clips {
            if targets.contains(&c.id) {
                c.disabled = any_active;
            }
        }
        true
    }

    /// Adjusts `volume_db` by `delta_db` (e.g. `±0.1 dB` via `Ctrl+.` / `Ctrl+,`) across all
    /// selected unlocked clips, clamped cleanly to `[VOLUME_DB_MIN, VOLUME_DB_MAX]`.
    pub fn adjust_selected_clips_volume_db(&mut self, delta_db: f32) -> bool {
        let targets: Vec<u64> = self
            .selected_timeline_clip_ids_effective()
            .into_iter()
            .filter(|id| {
                self.timeline_clips
                    .iter()
                    .find(|c| c.id == *id)
                    .is_some_and(|c| !self.is_track_locked(c.track_index))
            })
            .collect();
        if targets.is_empty() {
            return false;
        }
        let mut will_change = false;
        for c in &self.timeline_clips {
            if targets.contains(&c.id) {
                let next = ((c.volume_db + delta_db) * 10.0).round() / 10.0;
                let clamped = next.clamp(VOLUME_DB_MIN, VOLUME_DB_MAX);
                if (clamped - c.volume_db).abs() > 1e-4 {
                    will_change = true;
                    break;
                }
            }
        }
        if !will_change {
            return false;
        }
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();
        for c in &mut self.timeline_clips {
            if targets.contains(&c.id) {
                let next = ((c.volume_db + delta_db) * 10.0).round() / 10.0;
                c.volume_db = next.clamp(VOLUME_DB_MIN, VOLUME_DB_MAX);
            }
        }
        true
    }

    /// Collects all sorted, deduplicated Timeline cut boundaries (`0.0`, clip starts/ends).
    fn timeline_cut_points(&self) -> Vec<f64> {
        let mut pts = Vec::with_capacity(self.timeline_clips.len() * 2 + 1);
        pts.push(0.0);
        for c in &self.timeline_clips {
            pts.push(c.start_secs.max(0.0));
            pts.push(c.end_secs().max(0.0));
        }
        pts.sort_by(f64::total_cmp);
        pts.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        pts
    }

    /// `Last cut point (↑)`: returns the nearest cut boundary strictly before `time_secs`.
    #[must_use]
    pub fn prev_cut_point_before(&self, time_secs: f64) -> Option<f64> {
        self.timeline_cut_points()
            .into_iter()
            .rev()
            .find(|&p| p < time_secs - 1e-3)
    }

    /// `Next cut point (↓)`: returns the nearest cut boundary strictly after `time_secs`.
    #[must_use]
    pub fn next_cut_point_after(&self, time_secs: f64) -> Option<f64> {
        self.timeline_cut_points()
            .into_iter()
            .find(|&p| p > time_secs + 1e-3)
    }

    /// `Select by clip (Shift+X)`: selects all unlocked clips intersecting `timeline_playhead_secs`.
    pub fn select_clips_at_playhead(&mut self) -> bool {
        let t = self.timeline_playhead_secs;
        let ids: Vec<u64> = self
            .timeline_clips
            .iter()
            .filter(|c| {
                !self.is_track_locked(c.track_index)
                    && t >= c.start_secs - 1e-4
                    && t <= c.end_secs() + 1e-4
            })
            .map(|c| c.id)
            .collect();
        if ids.is_empty() {
            return false;
        }
        self.clear_media_selection();
        self.set_timeline_clip_selection(ids);
        true
    }

    /// `Paste (Ctrl+V)`: pastes copied Timeline clip(s) at `timeline_playhead_secs` preserving
    /// relative timing, transforms, and volume in one undoable edit.
    pub fn paste_timeline_clips_at_playhead(&mut self, clips: &[TimelineClip]) -> Vec<u64> {
        if clips.is_empty() {
            return Vec::new();
        }
        let min_start = clips
            .iter()
            .map(|c| c.start_secs)
            .fold(f64::INFINITY, f64::min);
        if !min_start.is_finite() {
            return Vec::new();
        }
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();

        let base_t = self.timeline_playhead_secs.max(0.0);
        let mut created_ids = Vec::with_capacity(clips.len());
        let mut ordered = clips.to_vec();
        ordered.sort_by(|a, b| {
            a.track_index
                .cmp(&b.track_index)
                .then_with(|| a.start_secs.total_cmp(&b.start_secs))
        });

        for src in ordered {
            let rel = (src.start_secs - min_start).max(0.0);
            let target_start = base_t + rel;
            let clip_dur = src.duration_secs();
            let clip_id = self.next_timeline_clip_id;
            self.next_timeline_clip_id += 1;

            if src.track_index == 0
                && self.timeline.main_track_magnet
                && !self.is_track_locked(0)
            {
                let mut main_clips: Vec<TimelineClip> = Vec::new();
                let mut other_clips: Vec<TimelineClip> = Vec::new();
                for c in self.timeline_clips.drain(..) {
                    if c.track_index == 0 {
                        main_clips.push(c);
                    } else {
                        other_clips.push(c);
                    }
                }
                main_clips.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs));
                let insert_pos = if let Some(last) = main_clips.last() {
                    if target_start >= last.end_secs() - 1e-4 {
                        main_clips.len()
                    } else {
                        main_clips
                            .iter()
                            .position(|c| {
                                target_start <= c.start_secs + c.duration_secs() * 0.5 + 1e-4
                            })
                            .unwrap_or(main_clips.len())
                    }
                } else {
                    0
                };
                let mut pasted = src;
                pasted.id = clip_id;
                pasted.track_index = 0;
                pasted.start_secs = target_start;
                main_clips.insert(insert_pos, pasted);
                let mut cursor = 0.0;
                for c in &mut main_clips {
                    c.start_secs = cursor;
                    cursor = c.end_secs();
                }
                self.timeline_clips = main_clips;
                self.timeline_clips.extend(other_clips);
            } else {
                let mut chosen_track = src.track_index;
                if self.is_track_locked(chosen_track)
                    || self.has_overlap_on_track(chosen_track, target_start, clip_dur, None)
                {
                    let max_existing = self.overlay_track_count();
                    let first = usize::from(self.is_track_locked(0));
                    chosen_track = (first..=max_existing)
                        .find(|&t| {
                            !self.is_track_locked(t)
                                && !self.has_overlap_on_track(t, target_start, clip_dur, None)
                        })
                        .unwrap_or(max_existing + 1);
                }
                let mut pasted = src;
                pasted.id = clip_id;
                pasted.track_index = chosen_track;
                pasted.start_secs = target_start;
                self.timeline_clips.push(pasted);
            }
            created_ids.push(clip_id);
        }

        self.sync_overlay_tracks();
        self.clear_media_selection();
        self.set_timeline_clip_selection(created_ids.clone());
        self.is_playing = false;
        created_ids
    }

    /// Finds a Timeline ruler marker within `eps` seconds of `time_secs`.
    #[must_use]
    pub fn timeline_marker_near(&self, time_secs: f64, eps: f64) -> Option<usize> {
        self.timeline_markers
            .iter()
            .position(|(mt, _)| (*mt - time_secs).abs() <= eps)
    }

    /// Returns `true` when `timeline_playhead_secs` sits on an existing ruler marker (`<= 0.05s`),
    /// switching CapCut 10.0's marker toolbar button to `Delete marker(M)` (`marker_delete.svg`).
    #[must_use]
    pub fn has_timeline_marker_at_playhead(&self) -> bool {
        self.timeline_marker_near(self.timeline_playhead_secs, 0.05)
            .is_some()
    }

    /// Toggles a ruler marker at `timeline_playhead_secs`: removes an existing marker within `0.05s`
    /// (returning `false`) or adds a new marker (returning `true`).
    pub fn toggle_timeline_marker_at_playhead(&mut self) -> bool {
        if let Some(idx) = self.timeline_marker_near(self.timeline_playhead_secs, 0.05) {
            self.timeline_markers.remove(idx);
            false
        } else {
            self.add_timeline_marker(false);
            true
        }
    }

    /// Flips horizontal mirror (`Mirror`, `mirror_1.svg`) on the selected unlocked visual clip(s)
    /// as an undoable edit.
    pub fn mirror_selected_timeline_clip(&mut self) -> bool {
        let targets: Vec<u64> = self
            .selected_timeline_clip_ids_effective()
            .into_iter()
            .filter(|id| {
                self.timeline_clips
                    .iter()
                    .find(|c| c.id == *id)
                    .is_some_and(|c| {
                        !self.is_track_locked(c.track_index)
                            && matches!(
                                self.effective_clip_kind(c),
                                Some(MediaAssetKind::Video | MediaAssetKind::Photo)
                            )
                    })
            })
            .collect();
        if targets.is_empty() {
            return false;
        }
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();
        for c in &mut self.timeline_clips {
            if targets.contains(&c.id) {
                c.quick_tools.mirror_h = !c.quick_tools.mirror_h;
            }
        }
        true
    }

    /// Rotates the selected unlocked visual clip(s) by `+90°` clockwise (`Rotate`, `rotate_1.svg`),
    /// wrapped cleanly into `(-180°, 180°]` as an undoable edit.
    pub fn rotate_selected_timeline_clip_90(&mut self) -> bool {
        let targets: Vec<u64> = self
            .selected_timeline_clip_ids_effective()
            .into_iter()
            .filter(|id| {
                self.timeline_clips
                    .iter()
                    .find(|c| c.id == *id)
                    .is_some_and(|c| {
                        !self.is_track_locked(c.track_index)
                            && matches!(
                                self.effective_clip_kind(c),
                                Some(MediaAssetKind::Video | MediaAssetKind::Photo)
                            )
                    })
            })
            .collect();
        if targets.is_empty() {
            return false;
        }
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();
        for c in &mut self.timeline_clips {
            if targets.contains(&c.id) {
                let mut next = (c.transform.rotate_deg + 90.0) % 360.0;
                if next > 180.0 {
                    next -= 360.0;
                } else if next <= -180.0 {
                    next += 360.0;
                }
                c.transform.rotate_deg = if next.abs() < 1e-4 { 0.0 } else { next };
            }
        }
        true
    }

    /// Toggles reverse playback (`Reverse`, `reverse_1.svg`) on the selected unlocked Video clip(s)
    /// as an undoable edit.
    pub fn toggle_reverse_selected_timeline_clip(&mut self) -> bool {
        let targets: Vec<u64> = self
            .selected_timeline_clip_ids_effective()
            .into_iter()
            .filter(|id| {
                self.timeline_clips
                    .iter()
                    .find(|c| c.id == *id)
                    .is_some_and(|c| {
                        !self.is_track_locked(c.track_index)
                            && self.effective_clip_kind(c) == Some(MediaAssetKind::Video)
                    })
            })
            .collect();
        if targets.is_empty() {
            return false;
        }
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();
        for c in &mut self.timeline_clips {
            if targets.contains(&c.id) {
                c.quick_tools.reversed = !c.quick_tools.reversed;
            }
        }
        true
    }

    /// Inserts a `3.0s` Freeze frame segment (`Freeze`, `freeze_1.svg`) at `timeline_playhead_secs`
    /// on the selected unlocked Video clip as a single undoable edit, splitting the clip if the
    /// playhead lies strictly inside it and rippling Main Track (plus linked overlays) when Magnet is ON.
    pub fn freeze_selected_timeline_clip_at_playhead(&mut self) -> bool {
        let Some(sel_id) = self.selected_timeline_clip_id else {
            return false;
        };
        let Some(idx) = self.timeline_clips.iter().position(|c| c.id == sel_id) else {
            return false;
        };
        let clip = self.timeline_clips[idx].clone();
        if self.is_track_locked(clip.track_index)
            || self.effective_clip_kind(&clip) != Some(MediaAssetKind::Video)
        {
            return false;
        }
        const FREEZE_DUR: f64 = 3.0;
        let t = self.timeline_playhead_secs.clamp(clip.start_secs, clip.end_secs());
        let rel = (t - clip.start_secs).clamp(0.0, clip.duration_secs());
        let src_t = (clip.trim_in_secs + rel).clamp(clip.trim_in_secs, clip.trim_out_secs);

        let link_overlays = clip.track_index == 0
            && self.timeline.main_track_magnet
            && self.timeline.linkage
            && self.timeline.linkage_settings.overlay;
        let main_before: Vec<(u64, f64, f64)> = if link_overlays {
            self.timeline_clips
                .iter()
                .filter(|c| c.track_index == 0)
                .map(|c| (c.id, c.start_secs, c.end_secs()))
                .collect()
        } else {
            Vec::new()
        };
        let overlay_parents = if link_overlays {
            self.collect_linked_overlay_parents(&main_before)
        } else {
            Vec::new()
        };

        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();

        let freeze_id = self.next_timeline_clip_id;
        self.next_timeline_clip_id += 1;
        let mut freeze_tools = clip.quick_tools;
        freeze_tools.frozen_frame_secs = Some(src_t);
        freeze_tools.audio_extracted = true;
        freeze_tools.extracted_audio_clip_id = None;

        let strictly_inside = t > clip.start_secs + 0.08 && t < clip.end_secs() - 0.08;
        let freeze_start = if strictly_inside { t } else { clip.end_secs() };
        let freeze_clip = TimelineClip {
            id: freeze_id,
            media_id: clip.media_id,
            track_index: clip.track_index,
            start_secs: freeze_start,
            trim_in_secs: 0.0,
            trim_out_secs: FREEZE_DUR,
            transform: clip.transform,
            volume_db: VOLUME_DB_MIN,
            disabled: clip.disabled,
            quick_tools: freeze_tools,
        };

        if strictly_inside {
            let right_id = self.next_timeline_clip_id;
            self.next_timeline_clip_id += 1;
            self.timeline_clips[idx].trim_out_secs = src_t;
            let mut right_tools = clip.quick_tools;
            right_tools.extracted_audio_clip_id = None;
            let right_clip = TimelineClip {
                id: right_id,
                media_id: clip.media_id,
                track_index: clip.track_index,
                start_secs: freeze_start + FREEZE_DUR,
                trim_in_secs: src_t,
                trim_out_secs: clip.trim_out_secs,
                transform: clip.transform,
                volume_db: clip.volume_db,
                disabled: clip.disabled,
                quick_tools: right_tools,
            };
            self.timeline_clips.insert(idx + 1, freeze_clip);
            self.timeline_clips.insert(idx + 2, right_clip);
        } else {
            self.timeline_clips.insert(idx + 1, freeze_clip);
        }

        if clip.track_index == 0 && self.timeline.main_track_magnet {
            self.compact_main_track();
            if link_overlays {
                self.apply_linked_overlay_shifts(&overlay_parents);
            }
        }
        self.select_single_timeline_clip(freeze_id);
        self.is_playing = false;
        true
    }

    /// Toggles `Extract audio` on the selected unlocked Video clip as an undoable edit:
    /// - When not yet extracted: mutes embedded audio (`audio_extracted = true`) and places a synced
    ///   extracted Audio clip on the lowest unlocked non-overlapping track (`>= 1`), returning `Some(true)`.
    /// - When already extracted: restores embedded audio (`audio_extracted = false`) and removes the
    ///   companion extracted audio clip (if still present), returning `Some(false)`.
    pub fn extract_or_restore_audio_selected_clip(&mut self) -> Option<bool> {
        let sel_id = self.selected_timeline_clip_id?;
        let idx = self.timeline_clips.iter().position(|c| c.id == sel_id)?;
        let clip = self.timeline_clips[idx].clone();
        if self.is_track_locked(clip.track_index)
            || self.effective_clip_kind(&clip) != Some(MediaAssetKind::Video)
        {
            return None;
        }
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();

        if !clip.quick_tools.audio_extracted {
            let dur = clip.duration_secs();
            let mut target_track = 1usize;
            while self.is_track_locked(target_track)
                || self.has_overlap_on_track(target_track, clip.start_secs, dur, None)
            {
                target_track += 1;
            }
            let audio_id = self.next_timeline_clip_id;
            self.next_timeline_clip_id += 1;
            let mut audio_tools = ClipQuickTools::default();
            audio_tools.is_extracted_audio = true;
            audio_tools.reduce_noise = clip.quick_tools.reduce_noise;
            audio_tools.enhance_voice = clip.quick_tools.enhance_voice;
            audio_tools.normalize_loudness = clip.quick_tools.normalize_loudness;
            audio_tools.vocal_isolation = clip.quick_tools.vocal_isolation;
            audio_tools.vocal_isolation_keep = clip.quick_tools.vocal_isolation_keep;
            self.timeline_clips[idx].quick_tools.audio_extracted = true;
            self.timeline_clips[idx].quick_tools.extracted_audio_clip_id = Some(audio_id);
            self.timeline_clips.push(TimelineClip {
                id: audio_id,
                media_id: clip.media_id,
                track_index: target_track,
                start_secs: clip.start_secs,
                trim_in_secs: clip.trim_in_secs,
                trim_out_secs: clip.trim_out_secs,
                transform: VideoTransform::default(),
                volume_db: clip.volume_db,
                disabled: clip.disabled,
                quick_tools: audio_tools,
            });
            self.sync_overlay_tracks();
            Some(true)
        } else {
            let companion_id = self.timeline_clips[idx].quick_tools.extracted_audio_clip_id.take();
            self.timeline_clips[idx].quick_tools.audio_extracted = false;
            if let Some(aid) = companion_id {
                self.timeline_clips.retain(|c| c.id != aid);
                self.compact_empty_overlay_tracks();
            }
            Some(false)
        }
    }

    /// Automatically splits the selected unlocked Video clip into scene cuts (`Split scenes`,
    /// `split_scenes2.svg`) as a single undoable edit. Returns the number of resulting clips (`0` if
    /// the clip is too short or unavailable).
    pub fn split_scenes_selected_clip(&mut self) -> usize {
        let Some(sel_id) = self.selected_timeline_clip_id else {
            return 0;
        };
        let Some(idx) = self.timeline_clips.iter().position(|c| c.id == sel_id) else {
            return 0;
        };
        let clip = self.timeline_clips[idx].clone();
        if self.is_track_locked(clip.track_index)
            || self.effective_clip_kind(&clip) != Some(MediaAssetKind::Video)
        {
            return 0;
        }
        let dur = clip.duration_secs();
        let parts = if dur >= 3.0 {
            3usize
        } else if dur >= 1.0 {
            2usize
        } else {
            return 0;
        };
        let seg_dur = dur / (parts as f64);
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();

        self.timeline_clips[idx].trim_out_secs = clip.trim_in_secs + seg_dur;
        let mut created_ids = vec![clip.id];
        for p in 1..parts {
            let new_id = self.next_timeline_clip_id;
            self.next_timeline_clip_id += 1;
            let seg_in = clip.trim_in_secs + seg_dur * (p as f64);
            let seg_out = if p + 1 == parts {
                clip.trim_out_secs
            } else {
                clip.trim_in_secs + seg_dur * ((p + 1) as f64)
            };
            let mut seg_tools = clip.quick_tools;
            seg_tools.extracted_audio_clip_id = None;
            self.timeline_clips.insert(
                idx + p,
                TimelineClip {
                    id: new_id,
                    media_id: clip.media_id,
                    track_index: clip.track_index,
                    start_secs: clip.start_secs + seg_dur * (p as f64),
                    trim_in_secs: seg_in,
                    trim_out_secs: seg_out,
                    transform: clip.transform,
                    volume_db: clip.volume_db,
                    disabled: clip.disabled,
                    quick_tools: seg_tools,
                },
            );
            created_ids.push(new_id);
        }
        self.set_timeline_clip_selection(created_ids);
        parts
    }

    /// Mutates `quick_tools` on the currently selected unlocked primary Timeline clip while
    /// recording an Undo snapshot whenever `record_undo` is true.
    pub fn mutate_selected_clip_quick_tools<F>(&mut self, record_undo: bool, f: F) -> bool
    where
        F: FnOnce(&mut ClipQuickTools),
    {
        let Some(sel_id) = self.selected_timeline_clip_id else {
            return false;
        };
        let Some(idx) = self.timeline_clips.iter().position(|c| c.id == sel_id) else {
            return false;
        };
        if self.is_track_locked(self.timeline_clips[idx].track_index) {
            return false;
        }
        let before = self.timeline_clips[idx].quick_tools;
        let mut after = before;
        f(&mut after);
        if after == before {
            return false;
        }
        if record_undo {
            self.timeline_undo_stack.push(self.timeline_clips.clone());
            self.timeline_redo_stack.clear();
        }
        self.timeline_clips[idx].quick_tools = after;
        true
    }

    /// `Add marker (M)` / `Add marker with new color (Alt+M)`: places or recolors a ruler marker
    /// at `timeline_playhead_secs`.
    pub fn add_timeline_marker(&mut self, next_color: bool) {
        if next_color {
            self.next_marker_color_idx = (self.next_marker_color_idx + 1) % 6;
        }
        let t = self.timeline_playhead_secs.max(0.0);
        let color = self.next_marker_color_idx;
        if let Some((_, existing_col)) = self
            .timeline_markers
            .iter_mut()
            .find(|(mt, _)| (*mt - t).abs() < 0.02)
        {
            *existing_col = color;
        } else {
            self.timeline_markers.push((t, color));
            self.timeline_markers
                .sort_by(|a, b| a.0.total_cmp(&b.0));
        }
    }

    /// `Go to previous marker (Alt+Shift+M)`: returns the nearest marker strictly before `time_secs`.
    #[must_use]
    pub fn prev_marker_before(&self, time_secs: f64) -> Option<f64> {
        self.timeline_markers
            .iter()
            .rev()
            .find(|&&(t, _)| t < time_secs - 1e-3)
            .map(|&(t, _)| t)
    }

    /// `Go to next marker (Shift+M)`: returns the nearest marker strictly after `time_secs`.
    #[must_use]
    pub fn next_marker_after(&self, time_secs: f64) -> Option<f64> {
        self.timeline_markers
            .iter()
            .find(|&&(t, _)| t > time_secs + 1e-3)
            .map(|&(t, _)| t)
    }

    /// Trims a Timeline clip's left or right edge within its source media bounds and compacts
    /// subsequent main-track clips when `main_track_magnet` is enabled.
    pub fn trim_timeline_clip(&mut self, clip_id: u64, is_left: bool, delta_secs: f64) -> bool {
        if delta_secs.abs() < 1e-4 {
            return false;
        }
        let Some(idx) = self.timeline_clips.iter().position(|c| c.id == clip_id) else {
            return false;
        };
        let clip_track = self.timeline_clips[idx].track_index;
        if self.is_track_locked(clip_track) {
            return false;
        }
        let link_overlays = clip_track == 0
            && self.timeline.main_track_magnet
            && self.timeline.linkage
            && self.timeline.linkage_settings.overlay;
        let main_before: Vec<(u64, f64, f64)> = if link_overlays {
            self.timeline_clips
                .iter()
                .filter(|c| c.track_index == 0)
                .map(|c| (c.id, c.start_secs, c.end_secs()))
                .collect()
        } else {
            Vec::new()
        };
        let overlay_parents = if link_overlays {
            self.collect_linked_overlay_parents(&main_before)
        } else {
            Vec::new()
        };
        let media_id = self.timeline_clips[idx].media_id;
        let max_src = self
            .media_by_id(media_id)
            .map_or(self.timeline_clips[idx].trim_out_secs, |a| a.duration_secs.max(0.1));
        let clip = &mut self.timeline_clips[idx];
        const MIN_DUR: f64 = 0.2;
        if is_left {
            let new_in = (clip.trim_in_secs + delta_secs)
                .clamp(0.0, (clip.trim_out_secs - MIN_DUR).max(0.0));
            if (new_in - clip.trim_in_secs).abs() < 1e-4 {
                return false;
            }
            let shift = new_in - clip.trim_in_secs;
            clip.trim_in_secs = new_in;
            if clip_track > 0 || !self.timeline.main_track_magnet {
                clip.start_secs = (clip.start_secs + shift).max(0.0);
            }
        } else {
            let new_out = (clip.trim_out_secs + delta_secs)
                .clamp((clip.trim_in_secs + MIN_DUR).min(max_src), max_src);
            if (new_out - clip.trim_out_secs).abs() < 1e-4 {
                return false;
            }
            clip.trim_out_secs = new_out;
        }
        if clip_track == 0 && self.timeline.main_track_magnet {
            self.compact_main_track();
            if link_overlays {
                self.apply_linked_overlay_shifts(&overlay_parents);
            }
        }
        let total = self.timeline_duration_secs();
        if self.timeline_playhead_secs > total {
            self.timeline_playhead_secs = total;
        }
        true
    }

    /// Moves an existing Timeline clip to `(new_track_index, new_start_secs)` during intra-timeline
    /// dragging (matching CapCut's live drag on overlay tracks and main track).
    /// When `insert_new_track` is true on `new_track_index >= 1`, shifts tracks `>= new_track_index`
    /// upward by one lane so the clip lands cleanly on a brand-new overlay track.
    pub fn move_timeline_clip(
        &mut self,
        clip_id: u64,
        new_track_index: usize,
        new_start_secs: f64,
        insert_new_track: bool,
    ) -> bool {
        let Some(idx) = self.timeline_clips.iter().position(|c| c.id == clip_id) else {
            return false;
        };
        let old_track = self.timeline_clips[idx].track_index;
        if self.is_track_locked(old_track) || (!insert_new_track && self.is_track_locked(new_track_index)) {
            return false;
        }
        let dur = self.timeline_clips[idx].duration_secs();
        let target_start = new_start_secs.max(0.0);
        let link_overlays =
            old_track == 0 && self.timeline.linkage && self.timeline.linkage_settings.overlay;
        let overlay_parents: Vec<(u64, u64, f64)> = if link_overlays {
            let main_before: Vec<(u64, f64, f64)> = self
                .timeline_clips
                .iter()
                .filter(|c| c.track_index == 0)
                .map(|c| (c.id, c.start_secs, c.end_secs()))
                .collect();
            self.collect_linked_overlay_parents(&main_before)
        } else {
            Vec::new()
        };

        if insert_new_track && new_track_index > 0 {
            for c in &mut self.timeline_clips {
                if c.id != clip_id && c.track_index >= new_track_index {
                    c.track_index += 1;
                }
            }
            let hdr_idx = new_track_index - 1;
            if hdr_idx <= self.overlay_tracks.len() {
                self.overlay_tracks
                    .insert(hdr_idx, OverlayTrackHeaderState::default());
            } else {
                self.overlay_tracks
                    .resize(new_track_index, OverlayTrackHeaderState::default());
            }
            if let Some(c) = self.timeline_clips.iter_mut().find(|c| c.id == clip_id) {
                c.track_index = new_track_index;
                c.start_secs = target_start;
            }
            if old_track == 0 && self.timeline.main_track_magnet {
                self.compact_main_track();
            }
            if link_overlays {
                self.apply_linked_overlay_shifts(&overlay_parents);
            }
            self.sync_overlay_tracks();
            return true;
        }

        if new_track_index > 0 {
            if self.has_overlap_on_track(new_track_index, target_start, dur, Some(clip_id)) {
                return false;
            }
            if self.overlay_tracks.len() < new_track_index {
                self.overlay_tracks
                    .resize(new_track_index, OverlayTrackHeaderState::default());
            }
            if let Some(c) = self.timeline_clips.iter_mut().find(|c| c.id == clip_id) {
                c.track_index = new_track_index;
                c.start_secs = target_start;
            }
            if old_track == 0 && self.timeline.main_track_magnet {
                self.compact_main_track();
            }
            if link_overlays {
                self.apply_linked_overlay_shifts(&overlay_parents);
            }
            self.sync_overlay_tracks();
            return true;
        }

        // Moving onto main track (`track_index == 0`).
        if self.timeline.main_track_magnet {
            let mut moved_clip: Option<TimelineClip> = None;
            let mut main_clips: Vec<TimelineClip> = Vec::new();
            let mut other_clips: Vec<TimelineClip> = Vec::new();
            for mut c in self.timeline_clips.drain(..) {
                if c.id == clip_id {
                    c.track_index = 0;
                    c.start_secs = target_start;
                    moved_clip = Some(c);
                } else if c.track_index == 0 {
                    main_clips.push(c);
                } else {
                    other_clips.push(c);
                }
            }
            main_clips.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs));
            if let Some(mc) = moved_clip {
                let insert_pos = main_clips
                    .iter()
                    .position(|c| target_start <= c.start_secs + c.duration_secs() * 0.5)
                    .unwrap_or(main_clips.len());
                main_clips.insert(insert_pos, mc);
            }
            let mut cursor = 0.0;
            for c in &mut main_clips {
                c.start_secs = cursor;
                cursor = c.end_secs();
            }
            self.timeline_clips = main_clips;
            self.timeline_clips.extend(other_clips);
            if link_overlays {
                self.apply_linked_overlay_shifts(&overlay_parents);
            }
            return true;
        }

        if self.has_overlap_on_track(0, target_start, dur, Some(clip_id)) {
            return false;
        }
        if let Some(c) = self.timeline_clips.iter_mut().find(|c| c.id == clip_id) {
            c.track_index = 0;
            c.start_secs = target_start;
        }
        if link_overlays {
            self.apply_linked_overlay_shifts(&overlay_parents);
        }
        true
    }

    /// Moves a group of selected unlocked Timeline clips in 2D (`Select (A)` multi-clip drag,
    /// `MainTimeLineSegment.qml:888-911` + `MainTimeLineCanvasModelImpl::dragSegmentDropOnNormal`),
    /// shifting every clip horizontally by `delta_secs` (clamped so the leftmost clip lands at
    /// `>= 0.0`) and placing them onto `target_anchor_track` (or newly inserted overlay track(s)
    /// when `insert_new_track` is true), while preserving multi-selection.
    pub fn move_timeline_clips_group(
        &mut self,
        clip_ids: &[u64],
        anchor_clip_id: u64,
        target_anchor_track: usize,
        delta_secs: f64,
        insert_new_track: bool,
    ) -> bool {
        let movable: Vec<TimelineClip> = self
            .timeline_clips
            .iter()
            .filter(|c| clip_ids.contains(&c.id) && !self.is_track_locked(c.track_index))
            .cloned()
            .collect();
        if movable.is_empty() {
            return false;
        }
        if movable.len() == 1 {
            let only = &movable[0];
            return self.move_timeline_clip(
                only.id,
                target_anchor_track,
                (only.start_secs + delta_secs).max(0.0),
                insert_new_track,
            );
        }

        let movable_ids: Vec<u64> = movable.iter().map(|c| c.id).collect();
        let min_start = movable
            .iter()
            .map(|c| c.start_secs)
            .fold(f64::INFINITY, f64::min);
        let eff_delta = if min_start.is_finite() {
            delta_secs.max(-min_start)
        } else {
            0.0
        };
        let anchor_old_track = movable
            .iter()
            .find(|c| c.id == anchor_clip_id)
            .unwrap_or(&movable[0])
            .track_index;
        let same_source_track = movable.iter().all(|c| c.track_index == anchor_old_track);
        let any_left_main = movable.iter().any(|c| c.track_index == 0);

        if insert_new_track && target_anchor_track > 0 {
            let mut distinct_tracks: Vec<usize> = movable.iter().map(|c| c.track_index).collect();
            distinct_tracks.sort_unstable();
            distinct_tracks.dedup();
            let inserted_count = distinct_tracks.len().max(1);

            for c in &mut self.timeline_clips {
                if !movable_ids.contains(&c.id) && c.track_index >= target_anchor_track {
                    c.track_index += inserted_count;
                }
            }
            let hdr_idx = target_anchor_track - 1;
            for offset in 0..inserted_count {
                let pos = hdr_idx + offset;
                if pos <= self.overlay_tracks.len() {
                    self.overlay_tracks
                        .insert(pos, OverlayTrackHeaderState::default());
                } else {
                    self.overlay_tracks
                        .resize(pos + 1, OverlayTrackHeaderState::default());
                }
            }
            for c in &mut self.timeline_clips {
                if movable_ids.contains(&c.id) {
                    let rank = distinct_tracks
                        .iter()
                        .position(|&t| t == c.track_index)
                        .unwrap_or(0);
                    c.track_index = target_anchor_track + rank;
                    c.start_secs = (c.start_secs + eff_delta).max(0.0);
                }
            }
            if any_left_main && self.timeline.main_track_magnet {
                self.compact_main_track();
            }
            self.sync_overlay_tracks();
            return true;
        }

        if target_anchor_track == 0 {
            if self.is_track_locked(0) {
                return false;
            }
            if !same_source_track {
                // Multi-track selection staying horizontally anchored on Main Track.
                if !self.is_track_locked(0) {
                    let has_dragged_main = movable.iter().any(|c| c.track_index == 0);
                    if has_dragged_main {
                        if self.timeline.main_track_magnet {
                            let mut dragged_main: Vec<TimelineClip> = self
                                .timeline_clips
                                .iter()
                                .filter(|c| c.track_index == 0 && movable_ids.contains(&c.id))
                                .cloned()
                                .collect();
                            dragged_main.sort_by(|a, b| {
                                a.start_secs.total_cmp(&b.start_secs).then(a.id.cmp(&b.id))
                            });
                            let mut unselected: Vec<TimelineClip> = self
                                .timeline_clips
                                .iter()
                                .filter(|c| c.track_index == 0 && !movable_ids.contains(&c.id))
                                .cloned()
                                .collect();
                            unselected.sort_by(|a, b| {
                                a.start_secs.total_cmp(&b.start_secs).then(a.id.cmp(&b.id))
                            });
                            let target_first = (dragged_main[0].start_secs + eff_delta).max(0.0);
                            let insert_at = unselected
                                .iter()
                                .take_while(|c| {
                                    (c.start_secs + c.duration_secs() * 0.5) < target_first
                                })
                                .count();
                            let mut ordered_main =
                                Vec::with_capacity(unselected.len() + dragged_main.len());
                            ordered_main.extend(unselected[..insert_at].iter().cloned());
                            ordered_main.extend(dragged_main);
                            ordered_main.extend(unselected[insert_at..].iter().cloned());
                            let mut cursor = 0.0;
                            for c in &mut ordered_main {
                                c.start_secs = cursor;
                                cursor += c.duration_secs();
                            }
                            let overlays: Vec<TimelineClip> = self
                                .timeline_clips
                                .iter()
                                .filter(|c| c.track_index != 0)
                                .cloned()
                                .collect();
                            self.timeline_clips = ordered_main;
                            self.timeline_clips.extend(overlays);
                        } else {
                            let clamped = self.clamped_track_group_delta(0, &movable_ids, eff_delta);
                            for c in &mut self.timeline_clips {
                                if c.track_index == 0 && movable_ids.contains(&c.id) {
                                    c.start_secs = (c.start_secs + clamped).max(0.0);
                                }
                            }
                        }
                    }
                }
                let max_track = self
                    .timeline_clips
                    .iter()
                    .map(|c| c.track_index)
                    .max()
                    .unwrap_or(0);
                for ti in 1..=max_track {
                    if self.is_track_locked(ti) {
                        continue;
                    }
                    let clamped = self.clamped_track_group_delta(ti, &movable_ids, eff_delta);
                    for c in &mut self.timeline_clips {
                        if c.track_index == ti && movable_ids.contains(&c.id) {
                            c.start_secs = (c.start_secs + clamped).max(0.0);
                        }
                    }
                }
                return true;
            }

            if self.timeline.main_track_magnet {
                let mut dragged: Vec<TimelineClip> = Vec::with_capacity(movable.len());
                let mut unselected_main: Vec<TimelineClip> = Vec::new();
                let mut other_tracks: Vec<TimelineClip> = Vec::new();
                for mut c in self.timeline_clips.drain(..) {
                    if movable_ids.contains(&c.id) {
                        c.track_index = 0;
                        c.start_secs = (c.start_secs + eff_delta).max(0.0);
                        dragged.push(c);
                    } else if c.track_index == 0 {
                        unselected_main.push(c);
                    } else {
                        other_tracks.push(c);
                    }
                }
                dragged.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs).then(a.id.cmp(&b.id)));
                unselected_main
                    .sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs).then(a.id.cmp(&b.id)));
                let target_first = dragged.first().map_or(0.0, |c| c.start_secs);
                let insert_at = unselected_main
                    .iter()
                    .take_while(|c| (c.start_secs + c.duration_secs() * 0.5) < target_first)
                    .count();
                let mut ordered_main = Vec::with_capacity(unselected_main.len() + dragged.len());
                ordered_main.extend(unselected_main[..insert_at].iter().cloned());
                ordered_main.extend(dragged);
                ordered_main.extend(unselected_main[insert_at..].iter().cloned());
                let mut cursor = 0.0;
                for c in &mut ordered_main {
                    c.start_secs = cursor;
                    cursor += c.duration_secs();
                }
                self.timeline_clips = ordered_main;
                self.timeline_clips.extend(other_tracks);
                self.sync_overlay_tracks();
                return true;
            }

            for c in &movable {
                let s = (c.start_secs + eff_delta).max(0.0);
                if self.has_overlap_on_track_excluding(0, s, c.duration_secs(), &movable_ids) {
                    return false;
                }
            }
            for c in &mut self.timeline_clips {
                if movable_ids.contains(&c.id) {
                    c.track_index = 0;
                    c.start_secs = (c.start_secs + eff_delta).max(0.0);
                }
            }
            self.sync_overlay_tracks();
            return true;
        }

        // Moving onto existing overlay track(s) (`target_anchor_track >= 1`).
        let track_delta = target_anchor_track as isize - anchor_old_track as isize;
        let mut max_dst_track = target_anchor_track;
        for c in &movable {
            let dst_track = if same_source_track {
                target_anchor_track
            } else {
                (c.track_index as isize + track_delta).max(1) as usize
            };
            max_dst_track = max_dst_track.max(dst_track);
            if self.is_track_locked(dst_track) {
                return false;
            }
            let s = (c.start_secs + eff_delta).max(0.0);
            if self.has_overlap_on_track_excluding(dst_track, s, c.duration_secs(), &movable_ids) {
                return false;
            }
        }
        if self.overlay_tracks.len() < max_dst_track {
            self.overlay_tracks
                .resize(max_dst_track, OverlayTrackHeaderState::default());
        }
        for c in &mut self.timeline_clips {
            if movable_ids.contains(&c.id) {
                let dst_track = if same_source_track {
                    target_anchor_track
                } else {
                    (c.track_index as isize + track_delta).max(1) as usize
                };
                c.track_index = dst_track;
                c.start_secs = (c.start_secs + eff_delta).max(0.0);
            }
        }
        if any_left_main && self.timeline.main_track_magnet {
            self.compact_main_track();
        }
        self.sync_overlay_tracks();
        true
    }

    fn collect_linked_overlay_parents(
        &self,
        main_before: &[(u64, f64, f64)],
    ) -> Vec<(u64, u64, f64)> {
        self.timeline_clips
            .iter()
            .filter(|c| c.track_index > 0 && !self.is_track_locked(c.track_index))
            .filter_map(|ov| {
                main_before
                    .iter()
                    .find(|&&(_, ms, me)| ov.start_secs >= ms - 1e-4 && ov.start_secs < me - 1e-4)
                    .map(|&(mid, ms, _)| (ov.id, mid, ms))
            })
            .collect()
    }

    fn apply_linked_overlay_shifts(&mut self, parents: &[(u64, u64, f64)]) {
        for &(ov_id, main_id, old_main_start) in parents {
            let Some(new_main_start) = self
                .timeline_clips
                .iter()
                .find(|c| c.id == main_id)
                .map(|c| c.start_secs)
            else {
                continue;
            };
            let delta = new_main_start - old_main_start;
            if delta.abs() > 1e-6 {
                if let Some(ov) = self.timeline_clips.iter_mut().find(|c| c.id == ov_id) {
                    ov.start_secs = (ov.start_secs + delta).max(0.0);
                }
            }
        }
    }

    fn compact_main_track(&mut self) {
        let mut main_order: Vec<(u64, f64)> = self
            .timeline_clips
            .iter()
            .filter(|c| c.track_index == 0)
            .map(|c| (c.id, c.start_secs))
            .collect();
        main_order.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        let mut cursor = 0.0;
        for (id, _) in main_order {
            if let Some(c) = self.timeline_clips.iter_mut().find(|c| c.id == id) {
                c.start_secs = cursor;
                cursor = c.end_secs();
            }
        }
    }

    /// Toggles `Main track magnet (P)` matching CapCut 10.0 (`en.po` locked-track guards + instant
    /// magnetic gap compaction when re-enabled `OFF -> ON`, including linked overlay shifts).
    pub fn toggle_main_track_magnet(&mut self) -> Result<bool, &'static str> {
        if self.is_track_locked(0) {
            return Err(if self.timeline.main_track_magnet {
                "Main track is locked. Couldn't turn off main track magnet."
            } else {
                "Main track is locked. Couldn't turn on main track magnet."
            });
        }
        let next = !self.timeline.main_track_magnet;
        self.timeline.main_track_magnet = next;
        if next {
            let mut main_clips: Vec<(u64, f64, f64)> = self
                .timeline_clips
                .iter()
                .filter(|c| c.track_index == 0)
                .map(|c| (c.id, c.start_secs, c.end_secs()))
                .collect();
            main_clips.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
            let mut cursor = 0.0;
            let has_gap = main_clips.iter().any(|&(_, start, end)| {
                let gap = (start - cursor).abs() > 1e-4;
                cursor = cursor + (end - start);
                gap
            });
            if has_gap {
                self.timeline_undo_stack.push(self.timeline_clips.clone());
                self.timeline_redo_stack.clear();
                let link_overlays = self.timeline.linkage && self.timeline.linkage_settings.overlay;
                let overlay_parents = if link_overlays {
                    self.collect_linked_overlay_parents(&main_clips)
                } else {
                    Vec::new()
                };
                self.compact_main_track();
                if link_overlays {
                    self.apply_linked_overlay_shifts(&overlay_parents);
                }
                let total = self.timeline_duration_secs();
                if self.timeline_playhead_secs > total {
                    self.timeline_playhead_secs = total;
                }
            }
        }
        Ok(next)
    }

    /// Fits the Timeline horizontal zoom (`quicklyAdjustZoomFit`, `Shift+Z`) so the full timeline
    /// duration spans cleanly inside `viewport_w`.
    pub fn zoom_fit_to_viewport(&mut self, viewport_w: f32, time_left_margin: f32) {
        let total = self.timeline_duration_secs();
        self.timeline.zoom_level =
            TimelineToolState::compute_zoom_fit_level(total, viewport_w, time_left_margin);
    }

    /// Imports a freshly recorded Voiceover `.wav` file and places it onto the lowest free
    /// non-overlapping track above the Main Track starting at `start_secs`.
    pub fn add_recorded_voiceover(
        &mut self,
        path: String,
        file_name: String,
        duration_secs: f64,
        start_secs: f64,
        timestamp_label: String,
    ) -> Option<(u64, u64)> {
        let dur = duration_secs.max(0.1);
        let media_id = self.add_imported_media(
            path,
            file_name,
            MediaAssetKind::Audio,
            dur,
            0,
            0,
            30.0,
            timestamp_label.clone(),
        );
        let start = start_secs.max(0.0);
        let mut track_idx = 1usize;
        while self.is_track_locked(track_idx)
            || self.has_overlap_on_track(track_idx, start, dur, None)
        {
            track_idx += 1;
        }
        let clip_id = self.add_media_to_timeline_on_track(
            media_id,
            0.0,
            1.0,
            track_idx,
            start,
            false,
            timestamp_label,
        )?;
        Some((media_id, clip_id))
    }

    /// Collapses empty overlay tracks and clamps the playhead after an intra-timeline clip drag ends.
    pub fn finish_clip_move_cleanup(&mut self) {
        self.compact_empty_overlay_tracks();
        let total = self.timeline_duration_secs();
        if self.timeline_playhead_secs > total {
            self.timeline_playhead_secs = total;
        }
    }

    /// Undoes the last Timeline edit (`Ctrl+Z`).
    pub fn undo_timeline(&mut self) -> bool {
        let Some(prev) = self.timeline_undo_stack.pop() else {
            return false;
        };
        self.timeline_redo_stack.push(self.timeline_clips.clone());
        self.timeline_clips = prev;
        self.sync_overlay_tracks();
        if let Some(last_id) = self.timeline_clips.last().map(|c| c.id) {
            self.select_single_timeline_clip(last_id);
        } else {
            self.clear_timeline_selection();
        }
        self.is_playing = false;
        let max_t = self.timeline_duration_secs();
        self.timeline_playhead_secs = self.timeline_playhead_secs.min(max_t);
        true
    }

    /// Redoes the last undone Timeline edit (`Ctrl+Shift+Z`).
    pub fn redo_timeline(&mut self) -> bool {
        let Some(next) = self.timeline_redo_stack.pop() else {
            return false;
        };
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_clips = next;
        self.sync_overlay_tracks();
        if let Some(last_id) = self.timeline_clips.last().map(|c| c.id) {
            self.select_single_timeline_clip(last_id);
        } else {
            self.clear_timeline_selection();
        }
        self.is_playing = false;
        let max_t = self.timeline_duration_secs();
        self.timeline_playhead_secs = self.timeline_playhead_secs.min(max_t);
        true
    }

    /// Resets the panel split ratios for the active layout mode back to CapCut 10.0 defaults
    /// (`1268×650`: `Media 470px`, `Details 368px`, `Player 400px`, `Top 325px`, `Timeline 274px`).
    pub fn reset_current_layout(&mut self) {
        self.left_column_ratio = 0.6787;
        self.media_details_ratio = 0.5609;
        self.top_timeline_ratio = 0.5426;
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

    /// Returns whether the given `Text` tab left-tree group is currently expanded.
    #[must_use]
    pub const fn is_text_group_expanded(&self, group: TextTreeGroup) -> bool {
        group.has_children() && self.expanded_text_groups[group as usize]
    }

    /// Returns whether the given `Text` tab top-level group is currently active.
    #[must_use]
    pub fn is_text_group_active(&self, group: TextTreeGroup) -> bool {
        self.selected_text_nav.group() == group
    }

    /// Handles clicking a top-level item in the `Text` tab left navigation tree
    /// (`NewTextInspector.qml` `tabControl`): leaf items (`Add text`, `Auto captions`,
    /// `Local captions`) activate directly; expandable groups (`Yours`, `Text effects`,
    /// `Text template`) toggle expansion and select their first child when opened.
    pub fn click_text_group(&mut self, group: TextTreeGroup) {
        match group {
            TextTreeGroup::AddText => {
                self.selected_text_nav = TextTreeSelection::AddText;
            }
            TextTreeGroup::AutoCaptions => {
                self.selected_text_nav = TextTreeSelection::AutoCaptions;
            }
            TextTreeGroup::LocalCaptions => {
                self.selected_text_nav = TextTreeSelection::LocalCaptions;
            }
            TextTreeGroup::Yours | TextTreeGroup::TextEffects | TextTreeGroup::TextTemplate => {
                let idx = group as usize;
                self.expanded_text_groups[idx] = !self.expanded_text_groups[idx];
                if self.expanded_text_groups[idx] && self.selected_text_nav.group() != group {
                    if let Some(&first) = group.children().first() {
                        self.selected_text_nav = TextTreeSelection::GroupChild(group, first);
                    }
                }
            }
        }
    }

    /// Selects a sub-category child under an expandable `Text` tab group.
    pub fn select_text_child(&mut self, group: TextTreeGroup, child: TextTreeChild) {
        if group.children().contains(&child) {
            self.expanded_text_groups[group as usize] = true;
            self.selected_text_nav = TextTreeSelection::GroupChild(group, child);
        }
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
    /// Modify footer button fill (`ProjectConfigView.qml` `VETextButton_secondary1`, `#4F4F4F`).
    pub const MODIFY_BTN_BG: Rgb = Rgb::new(0x4F, 0x4F, 0x4F);
    /// Modify footer button hover fill (`#5C5C60`).
    pub const MODIFY_BTN_HOVER: Rgb = Rgb::new(0x5C, 0x5C, 0x60);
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
    /// Tree group row background & active child pill (`#3B3B3B`, measured from CapCut 10.0).
    pub const TREE_GROUP_BG: Rgb = Rgb::new(0x3B, 0x3B, 0x3B);
    pub const TREE_ACTIVE_BG: Rgb = Rgb::new(0x3B, 0x3B, 0x3B);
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
    /// Gap between docked panels (`DockWidgetFrame.qml` `contentsMargin: 1` × 2 + `5px` splitter = `7px`).
    pub const PANEL_GAP: f32 = 7.0;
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

    #[test]
    fn adding_splitting_deleting_and_undoing_timeline_clips_works() {
        let mut state = EditorWorkspaceState::new_project("1211", "C:/Drafts");
        let media_id = state.add_imported_media(
            "C:/Downloads/demo.mp4".to_owned(),
            "demo.mp4".to_owned(),
            MediaAssetKind::Video,
            14.0,
            1080,
            1920,
            30.0,
            "23:04:43".to_owned(),
        );
        assert!(!state.is_media_added_to_timeline(media_id));

        let clip_id = state
            .add_media_to_timeline(media_id, 0.0, 1.0, "23:05:03".to_owned())
            .expect("clip dropped onto timeline");
        assert!(state.is_media_added_to_timeline(media_id));
        assert_eq!(state.selected_media_id, None);
        assert_eq!(state.selected_timeline_clip_id, Some(clip_id));
        assert!((state.timeline_duration_secs() - 14.0).abs() < 1e-6);

        // Mutate transform & verify reset restores identity.
        {
            let clip = state.selected_timeline_clip_mut().unwrap();
            clip.transform.scale_x = 150.0;
            clip.transform.pos_x = 42.0;
            clip.transform.rotate_deg = 15.0;
            clip.transform.reset();
            assert_eq!(clip.transform, VideoTransform::default());
        }

        // Split at 5.0s -> 2 clips totaling 14.0s.
        state.timeline_playhead_secs = 5.0;
        assert!(state.split_selected_timeline_clip());
        assert_eq!(state.timeline_clips.len(), 2);
        assert!((state.timeline_duration_secs() - 14.0).abs() < 1e-6);

        // Delete right half, then undo & redo cleanly.
        assert!(state.delete_selected_timeline_clip());
        assert_eq!(state.timeline_clips.len(), 1);
        assert!(state.undo_timeline());
        assert_eq!(state.timeline_clips.len(), 2);
        assert!(state.redo_timeline());
        assert_eq!(state.timeline_clips.len(), 1);

        // Track height / waveform presets & edge trimming clamp cleanly within source bounds.
        assert_eq!(TrackHeightMode::Short.clip_height_px(), 50.0);
        assert_eq!(TrackHeightMode::Default.clip_height_px(), 74.0);
        assert_eq!(TrackHeightMode::Tall.clip_height_px(), 102.0);
        assert_eq!(AudioWaveformSize::Pct30.waveform_height_px(74.0, 17.0), 16.0);
        assert_eq!(AudioWaveformSize::Pct100.waveform_height_px(74.0, 17.0), 57.0);
        let rem_id = state.timeline_clips[0].id;
        let orig_dur = state.timeline_clips[0].duration_secs();
        assert!(state.trim_timeline_clip(rem_id, false, -2.0));
        assert!((state.timeline_clips[0].duration_secs() - (orig_dur - 2.0)).abs() < 1e-4);
    }

    #[test]
    fn overlay_video_tracks_stack_composite_and_prune_cleanly() {
        let mut state = EditorWorkspaceState::new_project("1212", "C:/Drafts");
        let m1 = state.add_imported_media(
            "C:/Downloads/base.mp4".to_owned(),
            "base.mp4".to_owned(),
            MediaAssetKind::Video,
            20.0,
            1920,
            1080,
            30.0,
            "21:00:00".to_owned(),
        );
        let m2 = state.add_imported_media(
            "C:/Downloads/overlay.mp4".to_owned(),
            "overlay.mp4".to_owned(),
            MediaAssetKind::Video,
            10.0,
            1920,
            1080,
            30.0,
            "21:00:01".to_owned(),
        );
        let base_id = state
            .add_media_to_timeline(m1, 0.0, 1.0, "21:00:02".to_owned())
            .unwrap();
        assert_eq!(state.overlay_track_count(), 0);

        // Drop overlay above main track at 2.0s -> creates overlay track 1.
        let ov_id = state
            .add_media_to_timeline_on_track(m2, 0.0, 1.0, 1, 2.0, true, "21:00:03".to_owned())
            .unwrap();
        assert_eq!(state.overlay_track_count(), 1);
        assert_eq!(state.selected_timeline_clip_id, Some(ov_id));
        assert!((state.main_track_duration_secs() - 20.0).abs() < 1e-6);
        assert!((state.timeline_duration_secs() - 20.0).abs() < 1e-6);

        // Topmost visible track wins at 5.0s; hiding overlay track falls back to main track.
        assert_eq!(state.active_timeline_clip_at(5.0).unwrap().0.id, ov_id);
        state.toggle_track_hidden(1);
        assert_eq!(state.active_timeline_clip_at(5.0).unwrap().0.id, base_id);
        state.toggle_track_hidden(1);

        // Deleting the only overlay clip prunes the empty overlay track without moving base clip.
        state.selected_timeline_clip_id = Some(ov_id);
        assert!(state.delete_selected_timeline_clip());
        assert_eq!(state.overlay_track_count(), 0);
        assert_eq!(state.timeline_clips.len(), 1);
        assert_eq!(state.timeline_clips[0].id, base_id);
        assert!((state.timeline_clips[0].start_secs - 0.0).abs() < 1e-6);

        // Undo restores the overlay track cleanly.
        assert!(state.undo_timeline());
        assert_eq!(state.overlay_track_count(), 1);
        assert_eq!(state.timeline_clips.len(), 2);

        // Moving an existing overlay clip horizontally updates its start_secs cleanly without shifting main track.
        assert!(state.move_timeline_clip(ov_id, 1, 13.0, false));
        let moved = state.timeline_clips.iter().find(|c| c.id == ov_id).unwrap();
        assert_eq!(moved.track_index, 1);
        assert!((moved.start_secs - 13.0).abs() < 1e-6);
        assert!((state.timeline_duration_secs() - 23.0).abs() < 1e-6);
        assert!((state.main_track_duration_secs() - 20.0).abs() < 1e-6);

        // Dragging it back to 0.0s works cleanly.
        assert!(state.move_timeline_clip(ov_id, 1, 0.0, false));
        state.finish_clip_move_cleanup();
        let back = state.timeline_clips.iter().find(|c| c.id == ov_id).unwrap();
        assert!((back.start_secs - 0.0).abs() < 1e-6);
        assert_eq!(state.overlay_track_count(), 1);

        // Dragging sole overlay clip down onto Main Track (`00:20..00:30`) collapses empty Track 1.
        assert!(state.move_timeline_clip(ov_id, 0, 20.0, false));
        state.finish_clip_move_cleanup();
        assert_eq!(state.overlay_track_count(), 0);
        let on_main = state.timeline_clips.iter().find(|c| c.id == ov_id).unwrap();
        assert_eq!(on_main.track_index, 0);
        assert!((on_main.start_secs - 20.0).abs() < 1e-6);
        assert!((state.main_track_duration_secs() - 30.0).abs() < 1e-6);

        // Dragging 2nd Main Track clip back up above Main Track creates Overlay Track 1 and compacts Main Track.
        assert!(state.move_timeline_clip(ov_id, 1, 5.0, true));
        state.finish_clip_move_cleanup();
        assert_eq!(state.overlay_track_count(), 1);
        assert!((state.main_track_duration_secs() - 20.0).abs() < 1e-6);

        // Adding a 3rd clip on Track 1 (`20..30`), then dragging it onto a new Track 2 (`6..16`) stacks cleanly.
        let ov2_id = state
            .add_media_to_timeline_on_track(m2, 0.0, 1.0, 1, 20.0, false, "21:00:05".to_owned())
            .unwrap();
        assert!(state.move_timeline_clip(ov2_id, 2, 6.0, true));
        state.finish_clip_move_cleanup();
        assert_eq!(state.overlay_track_count(), 2);
        // Dragging Track 2 clip back down into free Track 1 slot (`20..30`) collapses Track 2.
        assert!(state.move_timeline_clip(ov2_id, 1, 20.0, false));
        state.finish_clip_move_cleanup();
        assert_eq!(state.overlay_track_count(), 1);
    }

    #[test]
    fn multitrack_audio_and_video_transition_lookahead_match_capcut() {
        let mut state = EditorWorkspaceState::new_project("MultiTrack", "C:/Projects");
        let m_main = state.add_imported_media(
            "C:/Downloads/main.mp4".to_owned(),
            "main.mp4".to_owned(),
            MediaAssetKind::Video,
            20.0,
            1080,
            1920,
            30.0,
            "06:00:00".to_owned(),
        );
        let m_over = state.add_imported_media(
            "C:/Downloads/over.mp4".to_owned(),
            "over.mp4".to_owned(),
            MediaAssetKind::Video,
            6.0,
            1920,
            1080,
            30.0,
            "06:00:01".to_owned(),
        );
        let main_id = state
            .add_media_to_timeline(m_main, 0.0, 1.0, "06:00:02".to_owned())
            .unwrap();
        let over_id = state
            .add_media_to_timeline_on_track(m_over, 0.0, 1.0, 1, 1.4, true, "06:00:03".to_owned())
            .unwrap();

        // Canvas stays anchored to Main Track's 9:16 dimensions even with a 16:9 overlay.
        assert_eq!(state.timeline_canvas_dimensions(), Some((1080, 1920)));
        // Selecting an explicit CapCut aspect ratio overrides the composition canvas dimensions,
        // and returning to `"Original"` restores the Main Track's native dimensions.
        state.details.aspect_ratio = "16:9".to_owned();
        assert_eq!(state.timeline_canvas_dimensions(), Some((1920, 1080)));
        state.details.aspect_ratio = "1:1".to_owned();
        assert_eq!(state.timeline_canvas_dimensions(), Some((1080, 1080)));
        state.details.aspect_ratio = "5.8-inch".to_owned();
        assert_eq!(state.timeline_canvas_dimensions(), Some((1124, 2436)));
        state.details.aspect_ratio = "Original".to_owned();
        assert_eq!(state.timeline_canvas_dimensions(), Some((1080, 1920)));

        // Before overlay starts (`t = 0.9s`): only Main Track audio is active, and lookahead
        // detects the upcoming entry into Overlay Track 1 at `t = 1.4s`.
        let audio_before: Vec<u64> = state
            .active_audio_clips_at(0.9)
            .into_iter()
            .map(|(c, _)| c.id)
            .collect();
        assert_eq!(audio_before, vec![main_id]);
        let (tr_t, tr_clip, _) = state
            .next_visible_video_transition_after(0.9, 0.65)
            .expect("should look ahead to overlay start");
        assert!((tr_t - 1.4).abs() < 1e-6);
        assert_eq!(tr_clip.id, over_id);

        // During overlap (`t = 3.0s`): BOTH Main Track and Overlay Track 1 audio are active;
        // hiding Overlay Track 1 (eye icon) disables BOTH its video and audio (`videoeditor.dll`
        // `0x181718625`) while keeping `is_track_muted(1)` independent (`false`).
        let audio_overlap: Vec<u64> = state
            .active_audio_clips_at(3.0)
            .into_iter()
            .map(|(c, _)| c.id)
            .collect();
        assert_eq!(audio_overlap, vec![main_id, over_id]);
        state.toggle_track_hidden(1);
        assert_eq!(state.active_visible_video_clip_at(3.0).unwrap().0.id, main_id);
        assert!(state.is_track_audio_silenced(1));
        assert!(!state.is_track_muted(1));
        let audio_while_hidden: Vec<u64> = state
            .active_audio_clips_at(3.0)
            .into_iter()
            .map(|(c, _)| c.id)
            .collect();
        assert_eq!(audio_while_hidden, vec![main_id]);
        state.toggle_track_hidden(1);
        assert!(!state.is_track_audio_silenced(1));

        // Right before Overlay Track 1 ends (`t = 7.0s`, overlay ends at `7.4s`), lookahead
        // detects returning to Main Track at `t = 7.4s`.
        let (back_t, back_clip, _) = state
            .next_visible_video_transition_after(7.0, 0.65)
            .expect("should look ahead to overlay end");
        assert!((back_t - 7.4).abs() < 1e-6);
        assert_eq!(back_clip.id, main_id);
    }

    #[test]
    fn multiselect_clips_toggle_track_highlight_and_batch_delete_cleanly() {
        let mut state = EditorWorkspaceState::new_project("1213", "C:/Drafts");
        let mid = state.add_imported_media(
            "C:/Downloads/clip.mp4".to_owned(),
            "clip.mp4".to_owned(),
            MediaAssetKind::Video,
            20.2,
            1080,
            1920,
            30.0,
            "08:44:00".to_owned(),
        );
        let c0 = state.add_media_to_timeline(mid, 0.0, 1.0, "08:44:01".to_owned()).unwrap();
        let c1 = state
            .add_media_to_timeline_on_track(mid, 0.0, 1.0, 1, 10.5, true, "08:44:02".to_owned())
            .unwrap();
        let c2 = state
            .add_media_to_timeline_on_track(mid, 0.0, 1.0, 2, 13.5, true, "08:44:03".to_owned())
            .unwrap();

        state.set_timeline_clip_selection(vec![c1, c2, c1]);
        assert_eq!(state.selected_timeline_clip_ids_effective(), vec![c1, c2]);
        assert!(!state.is_timeline_clip_selected(c0));
        assert!(state.is_timeline_clip_selected(c1));
        assert!(state.is_timeline_clip_selected(c2));
        assert!(!state.is_track_selected(0));
        assert!(state.is_track_selected(1));
        assert!(state.is_track_selected(2));

        // Ctrl+Click toggles Main Track clip in, then toggles Track 1 clip out.
        state.toggle_timeline_clip_selected(c0);
        assert!(state.is_timeline_clip_selected(c0));
        state.toggle_timeline_clip_selected(c1);
        assert!(!state.is_timeline_clip_selected(c1));
        assert_eq!(state.selected_timeline_clip_ids_effective(), vec![c2, c0]);

        // Batch-deleting Track 1 + Track 2 clips in one undoable edit prunes both overlay tracks.
        state.set_timeline_clip_selection(vec![c1, c2]);
        assert!(state.delete_selected_timeline_clip());
        assert_eq!(state.timeline_clips.len(), 1);
        assert_eq!(state.timeline_clips[0].id, c0);
        assert_eq!(state.overlay_track_count(), 0);
        assert!(state.selected_timeline_clip_ids_effective().is_empty());

        assert!(state.undo_timeline());
        assert_eq!(state.timeline_clips.len(), 3);
        assert_eq!(state.overlay_track_count(), 2);
    }

    #[test]
    fn click_add_to_track_inserts_at_playhead_and_keeps_overlays_pinned_matching_capcut_rea() {
        // Mirrors exact CapCut 10.0 `MainTimeLineCanvasUtilsModelImpl::clickResourcesAdd`
        // (`VECreator.dll` `0x1827a063b..0x1827a09ad`) + `lvve::DraftUpdate::insert_segment`
        // (`videoeditor.dll` `0x1810e1110`) + `adjust_track_target_start_time` (`0x181110220`):
        // Main Track clips ripple-insert around the playhead midpoint, while overlay tracks stay
        // pinned at their timestamps even when `linkage` is ON.
        let mut state = EditorWorkspaceState::new_project("1213 (1)", "C:/Drafts");
        let mid = state.add_imported_media(
            "C:/Videos/1212_jernih_hd_1080p.mp4".to_owned(),
            "1212_jernih_hd_1080p.mp4".to_owned(),
            MediaAssetKind::Video,
            20.2,
            1080,
            1920,
            30.0,
            "09:24:59".to_owned(),
        );

        // 1. Empty timeline -> `+` places C1 at `0..20.2`, selected, playhead stays `0.0`.
        let c1 = state.add_media_to_timeline(mid, 0.0, 1.0, "09:25:13".to_owned()).unwrap();
        assert_eq!(state.selected_timeline_clip_id, Some(c1));
        assert!((state.timeline_playhead_secs - 0.0).abs() < 1e-6);

        // 2. Playhead still at `0.0` -> `+` inserts C2 BEFORE C1 (`0..20.2`), shifts C1 to `20.2..40.4`,
        //    selects newly inserted C2, playhead stays `0.0`.
        let c2 = state.add_media_to_timeline(mid, 0.0, 1.0, "09:25:16".to_owned()).unwrap();
        assert_eq!(state.selected_timeline_clip_id, Some(c2));
        assert!((state.timeline_playhead_secs - 0.0).abs() < 1e-6);
        let main_order = |s: &EditorWorkspaceState| -> Vec<(u64, f64)> {
            let mut v: Vec<(u64, f64)> = s
                .timeline_clips
                .iter()
                .filter(|c| c.track_index == 0)
                .map(|c| (c.id, (c.start_secs * 10.0).round() / 10.0))
                .collect();
            v.sort_by(|a, b| a.1.total_cmp(&b.1));
            v
        };
        assert_eq!(main_order(&state), vec![(c2, 0.0), (c1, 20.2)]);

        // 3. Overlay at `0.0` with `linkage = true`: clicking `+` at `playhead = 0.0` TWICE
        //    ripple-shifts Main Track right, while Track 1 overlay stays pinned at `0.0`!
        assert!(state.timeline.linkage);
        let ov_zero = state
            .add_media_to_timeline_on_track(mid, 0.0, 1.0, 1, 0.0, true, "09:48:10".to_owned())
            .unwrap();
        state.timeline_playhead_secs = 0.0;
        let c_head1 = state.add_media_to_timeline(mid, 0.0, 1.0, "09:48:12".to_owned()).unwrap();
        let c_head2 = state.add_media_to_timeline(mid, 0.0, 1.0, "09:48:14".to_owned()).unwrap();
        assert_eq!(state.selected_timeline_clip_id, Some(c_head2));
        assert_eq!(
            main_order(&state),
            vec![(c_head2, 0.0), (c_head1, 20.2), (c2, 40.4), (c1, 60.6)]
        );
        let ov_zero_clip = state.timeline_clips.iter().find(|c| c.id == ov_zero).unwrap();
        assert!(
            (ov_zero_clip.start_secs - 0.0).abs() < 1e-4,
            "Track 1 overlay at 0.0 must stay pinned when `+` inserts on Main Track even with linkage ON"
        );

        // 4. Move playhead to `80.8` (end) -> `+` appends C3 at `80.8..101.0`, selects C3, playhead stays `80.8`.
        state.timeline_playhead_secs = 80.8;
        let c3 = state.add_media_to_timeline(mid, 0.0, 1.0, "09:25:21".to_owned()).unwrap();
        assert_eq!(state.selected_timeline_clip_id, Some(c3));
        assert!((state.timeline_playhead_secs - 80.8).abs() < 1e-6);
        assert_eq!(
            main_order(&state),
            vec![(c_head2, 0.0), (c_head1, 20.2), (c2, 40.4), (c1, 60.6), (c3, 80.8)]
        );

        // 5. Seam & midpoint insertion (`0x1810e1110`): playhead at `20.2` inserts at index 1 (`20.2`),
        //    playhead at `15.0` (`> 10.1` midpoint of clip 0) also inserts AFTER clip 0 (at index 1),
        //    while overlays stay pinned at their exact start times.
        let ov_mid = state
            .add_media_to_timeline_on_track(mid, 0.0, 0.5, 1, 25.0, false, "09:25:26".to_owned())
            .unwrap();
        state.timeline_playhead_secs = 15.0;
        let c5 = state.add_media_to_timeline(mid, 0.0, 1.0, "09:25:29".to_owned()).unwrap();
        assert_eq!(state.selected_timeline_clip_id, Some(c5));
        assert_eq!(
            main_order(&state),
            vec![
                (c_head2, 0.0),
                (c5, 20.2),
                (c_head1, 40.4),
                (c2, 60.6),
                (c1, 80.8),
                (c3, 101.0),
            ]
        );
        let ov_mid_clip = state.timeline_clips.iter().find(|c| c.id == ov_mid).unwrap();
        assert!((ov_mid_clip.start_secs - 25.0).abs() < 1e-4, "overlay must stay pinned on addVideo");

        // 6. Free-layer mode (`main_track_magnet = false`): `+` places at playhead on lowest free track.
        state.timeline.main_track_magnet = false;
        state.timeline_playhead_secs = 2.0;
        let free_clip = state.add_media_to_timeline(mid, 0.0, 0.25, "09:25:40".to_owned()).unwrap();
        let fc = state.timeline_clips.iter().find(|c| c.id == free_clip).unwrap();
        assert_eq!(fc.track_index, 2, "Main Track & Track 1 both occupied at 2.0s -> creates Track 2");
        assert!((fc.start_secs - 2.0).abs() < 1e-4);
    }

    #[test]
    fn media_multiselect_and_batch_drop_to_timeline_match_capcut_rea() {
        let mut state = EditorWorkspaceState::new_project("1213", "C:/Drafts");
        let m1 = state.add_imported_media(
            "C:/Videos/1212_jernih_hd_1080p.mp4".to_owned(),
            "1212_jernih_hd_1080p.mp4".to_owned(),
            MediaAssetKind::Video,
            20.2,
            1080,
            1920,
            30.0,
            "11:19:38".to_owned(),
        );
        let m2 = state.add_imported_media(
            "C:/Videos/kalo_kamu.mp4".to_owned(),
            "kalo_kamu.mp4".to_owned(),
            MediaAssetKind::Video,
            20.2,
            1080,
            1920,
            30.0,
            "11:19:38".to_owned(),
        );

        // 1. Marquee box-select selects both items while keeping `selected_media_id == None`
        //    so Player remains on `"Player-Timeline 01"` (matching CapCut 10.0 REA).
        state.set_media_box_selection(vec![m1, m2]);
        assert_eq!(state.selected_media_id, None);
        assert_eq!(state.selected_media_count(), 2);
        assert!(state.is_media_selected(m1));
        assert!(state.is_media_selected(m2));
        assert_eq!(state.selected_media_ids_effective(), vec![m1, m2]);

        // 2. Ctrl+Click toggle removes one item and promotes the remaining item, then toggles back.
        state.toggle_media_selected(m2);
        assert_eq!(state.selected_media_count(), 1);
        assert_eq!(state.selected_media_id, Some(m1));
        state.toggle_media_selected(m2);
        assert_eq!(state.selected_media_count(), 2);
        assert_eq!(state.selected_media_id, None);

        // 3. Multi-media drag-and-drop onto empty Timeline places both clips back-to-back at 0.0,
        //    marks both `Added`, multi-selects BOTH new clips, and records a single Undo snapshot.
        let added = state.add_media_batch_to_timeline_on_track(
            &[(m1, 0.0, 1.0), (m2, 0.0, 1.0)],
            0,
            0.0,
            false,
            "11:19:50".to_owned(),
        );
        assert_eq!(added.len(), 2);
        assert!(!state.has_media_selection());
        assert!(state.is_media_added_to_timeline(m1));
        assert!(state.is_media_added_to_timeline(m2));
        assert_eq!(state.selected_timeline_clip_ids_effective(), added);
        assert_eq!(state.timeline_clips.len(), 2);
        assert!((state.timeline_clips[0].start_secs - 0.0).abs() < 1e-6);
        assert!((state.timeline_clips[1].start_secs - 20.2).abs() < 1e-4);
        assert!((state.timeline_duration_secs() - 40.4).abs() < 1e-4);
        assert_eq!(state.timeline_undo_stack.len(), 1);

        // Single Undo reverts BOTH dropped clips cleanly.
        assert!(state.undo_timeline());
        assert!(state.timeline_clips.is_empty());
    }

    #[test]
    fn locking_track_deselects_clips_on_that_track_only() {
        let mut state = EditorWorkspaceState::new_project("1213", "C:/Drafts");
        let m1 = state.add_imported_media(
            "C:/Videos/a.mp4".to_owned(),
            "a.mp4".to_owned(),
            MediaAssetKind::Video,
            10.0,
            1080,
            1920,
            30.0,
            "12:00:00".to_owned(),
        );
        let c_main = state
            .add_media_to_timeline_on_track(m1, 0.0, 1.0, 0, 0.0, false, "12:00:01".to_owned())
            .expect("main clip");
        let c_ov = state
            .add_media_to_timeline_on_track(m1, 0.0, 1.0, 1, 2.0, true, "12:00:02".to_owned())
            .expect("overlay clip");

        state.set_timeline_clip_selection(vec![c_main, c_ov]);
        assert!(state.is_timeline_clip_selected(c_main));
        assert!(state.is_timeline_clip_selected(c_ov));

        // Locking Main Track deselects only `c_main`, keeping `c_ov` selected.
        state.toggle_track_locked(0);
        assert!(state.is_track_locked(0));
        assert!(!state.is_timeline_clip_selected(c_main));
        assert!(state.is_timeline_clip_selected(c_ov));
        assert_eq!(state.selected_timeline_clip_id, Some(c_ov));

        // Locking Overlay Track 1 deselects `c_ov` as well.
        state.toggle_track_locked(1);
        assert!(state.is_track_locked(1));
        assert!(state.selected_timeline_clip_ids_effective().is_empty());
        assert_eq!(state.selected_timeline_clip_id, None);
    }

    #[test]
    fn duplicate_media_import_deduplicates_silently_matching_capcut_10_rea() {
        assert_eq!(
            normalize_media_path_key(r"C:\Users\agung\Downloads\\1212_jernih_hd_1080p.mp4"),
            "c:/users/agung/downloads/1212_jernih_hd_1080p.mp4"
        );
        assert_eq!(
            normalize_media_path_key("c:/Users/agung/Downloads/1212_jernih_hd_1080p.mp4/"),
            "c:/users/agung/downloads/1212_jernih_hd_1080p.mp4"
        );

        let mut state = EditorWorkspaceState::new_project("1213", "C:/Drafts");
        let (id1, is_new1) = state.upsert_imported_media(
            "C:/Users/agung/Downloads/1212_jernih_hd_1080p.mp4".to_owned(),
            "1212_jernih_hd_1080p.mp4".to_owned(),
            MediaAssetKind::Video,
            20.2,
            1080,
            1920,
            30.0,
            "12:48:27".to_owned(),
        );
        assert!(is_new1);
        assert_eq!(state.imported_media.len(), 1);
        assert_eq!(state.selected_media_id, Some(id1));
        assert_eq!(state.auto_saved_time.as_deref(), Some("12:48:27"));

        // Re-importing the exact same file (even with Windows backslashes & different casing)
        // must NOT create a duplicate card, keeps the existing card selected, and refreshes Auto saved.
        state.preview_time_secs = 4.5;
        let (id_dup, is_new_dup) = state.upsert_imported_media(
            r"c:\users\agung\downloads\1212_JERNIH_HD_1080P.MP4".to_owned(),
            "1212_JERNIH_HD_1080P.MP4".to_owned(),
            MediaAssetKind::Video,
            20.2,
            1080,
            1920,
            30.0,
            "12:48:33".to_owned(),
        );
        assert!(!is_new_dup);
        assert_eq!(id_dup, id1);
        assert_eq!(state.imported_media.len(), 1);
        assert_eq!(state.selected_media_id, Some(id1));
        assert!((state.preview_time_secs - 4.5).abs() < 1e-6);
        assert_eq!(state.auto_saved_time.as_deref(), Some("12:48:33"));

        // Importing a second distinct file adds card 2; re-importing card 1 re-selects card 1 without duplicating.
        let (id2, is_new2) = state.upsert_imported_media(
            "C:/Users/agung/Downloads/kalo_kamu.mp4".to_owned(),
            "kalo_kamu.mp4".to_owned(),
            MediaAssetKind::Video,
            15.0,
            1080,
            1920,
            30.0,
            "12:48:40".to_owned(),
        );
        assert!(is_new2);
        assert_ne!(id2, id1);
        assert_eq!(state.imported_media.len(), 2);
        assert_eq!(state.selected_media_id, Some(id2));

        let (id1_again, is_new_again) = state.upsert_imported_media(
            "C:/Users/agung/Downloads/1212_jernih_hd_1080p.mp4".to_owned(),
            "1212_jernih_hd_1080p.mp4".to_owned(),
            MediaAssetKind::Video,
            20.2,
            1080,
            1920,
            30.0,
            "12:48:45".to_owned(),
        );
        assert!(!is_new_again);
        assert_eq!(id1_again, id1);
        assert_eq!(state.imported_media.len(), 2);
        assert_eq!(state.selected_media_id, Some(id1));

        // Multi-file batch selection (`VECreator.dll` `0x182d890db`) selects all items in the batch.
        state.select_imported_media_batch(vec![id1, id2], "12:48:50".to_owned());
        assert_eq!(state.selected_media_count(), 2);
        assert_eq!(state.selected_media_ids_effective(), vec![id1, id2]);
    }

    #[test]
    fn shortcut_domain_actions_split_delete_sides_deactivate_volume_cuts_paste_and_markers() {
        let mut state = EditorWorkspaceState::new_project("1213", "C:/Drafts");
        let mid = state.add_imported_media(
            "C:/Videos/demo.mp4".to_owned(),
            "demo.mp4".to_owned(),
            MediaAssetKind::Video,
            20.0,
            1080,
            1920,
            30.0,
            "13:00:00".to_owned(),
        );
        let c_main = state
            .add_media_to_timeline(mid, 0.0, 1.0, "13:00:01".to_owned())
            .unwrap();
        let c_ov = state
            .add_media_to_timeline_on_track(mid, 0.0, 0.5, 1, 4.0, true, "13:00:02".to_owned())
            .unwrap();

        // Split all (`Ctrl+Shift+B`) at 6.0s splits both Main Track (`0..20`) and Overlay (`4..14`) in 1 undo step.
        state.timeline_playhead_secs = 6.0;
        let undo_before = state.timeline_undo_stack.len();
        assert!(state.split_all_timeline_at_playhead());
        assert_eq!(state.timeline_clips.len(), 4);
        assert_eq!(state.timeline_undo_stack.len(), undo_before + 1);
        assert!(state.undo_timeline());
        assert_eq!(state.timeline_clips.len(), 2);

        // Split (`C`) without selection falls back to topmost unlocked clip under playhead (`c_ov`).
        state.clear_timeline_selection();
        state.timeline_playhead_secs = 6.0;
        assert!(state.split_timeline_at_playhead());
        assert_eq!(state.timeline_clips.len(), 3);
        assert!(state.undo_timeline());

        // Delete left (`Q`) on Main Track clip at 5.0s trims 5s and compacts Main Track to 0..15.
        state.select_single_timeline_clip(c_main);
        state.timeline_playhead_secs = 5.0;
        assert!(state.delete_left_of_playhead());
        let main_after_q = state.timeline_clips.iter().find(|c| c.id == c_main).unwrap();
        assert!((main_after_q.start_secs - 0.0).abs() < 1e-4);
        assert!((main_after_q.duration_secs() - 15.0).abs() < 1e-4);
        assert!((state.timeline_playhead_secs - 0.0).abs() < 1e-4);

        // Delete right (`W`) on Main Track clip at 10.0s trims right side to 0..10.
        state.timeline_playhead_secs = 10.0;
        assert!(state.delete_right_of_playhead());
        let main_after_w = state.timeline_clips.iter().find(|c| c.id == c_main).unwrap();
        assert!((main_after_w.duration_secs() - 10.0).abs() < 1e-4);

        // Activate/Deactivate clip (`V`) hides clip from both video and audio output cleanly.
        state.select_single_timeline_clip(c_ov);
        assert!(state.toggle_activate_selected_clips());
        assert!(state.timeline_clips.iter().find(|c| c.id == c_ov).unwrap().disabled);
        assert_eq!(state.active_visible_video_clip_at(6.0).unwrap().0.id, c_main);
        assert_eq!(state.active_audio_clips_at(6.0).len(), 1);
        assert!(state.toggle_activate_selected_clips());
        assert!(!state.timeline_clips.iter().find(|c| c.id == c_ov).unwrap().disabled);
        assert_eq!(state.active_visible_video_clip_at(6.0).unwrap().0.id, c_ov);
        assert_eq!(state.active_audio_clips_at(6.0).len(), 2);

        // Volume ±0.1dB (`Ctrl+.` / `Ctrl+,`) adjusts cleanly without floating drift.
        assert!(state.adjust_selected_clips_volume_db(0.1));
        assert!((state.timeline_clips.iter().find(|c| c.id == c_ov).unwrap().volume_db - 0.1).abs() < 1e-4);
        assert!(state.adjust_selected_clips_volume_db(-0.1));
        assert!(state.timeline_clips.iter().find(|c| c.id == c_ov).unwrap().volume_db.abs() < 1e-4);

        // Cut-point navigation (`↑` / `↓`) jumps between 0.0, 4.0, 10.0, 14.0.
        assert_eq!(state.next_cut_point_after(0.0), Some(4.0));
        assert_eq!(state.next_cut_point_after(4.0), Some(10.0));
        assert_eq!(state.prev_cut_point_before(10.0), Some(4.0));
        assert_eq!(state.prev_cut_point_before(4.0), Some(0.0));

        // Select by clip (`Shift+X`) selects both Main Track and Overlay covering 6.0s.
        state.clear_timeline_selection();
        state.timeline_playhead_secs = 6.0;
        assert!(state.select_clips_at_playhead());
        assert_eq!(state.selected_timeline_clip_ids_effective().len(), 2);

        // Copy & Paste (`Ctrl+C` / `Ctrl+V`) duplicates clip onto timeline at playhead.
        let copied = vec![state.timeline_clips.iter().find(|c| c.id == c_ov).unwrap().clone()];
        state.timeline_playhead_secs = 15.0;
        let pasted = state.paste_timeline_clips_at_playhead(&copied);
        assert_eq!(pasted.len(), 1);
        assert_eq!(state.timeline_clips.len(), 3);

        // Markers (`M`, `Alt+M`, `Shift+M`, `Alt+Shift+M`).
        state.timeline_playhead_secs = 2.0;
        state.add_timeline_marker(false);
        state.timeline_playhead_secs = 8.0;
        state.add_timeline_marker(true);
        assert_eq!(state.timeline_markers.len(), 2);
        assert_eq!(state.timeline_markers[0].1, 0);
        assert_eq!(state.timeline_markers[1].1, 1);
        assert_eq!(state.next_marker_after(0.0), Some(2.0));
        assert_eq!(state.next_marker_after(2.0), Some(8.0));
        assert_eq!(state.prev_marker_before(8.0), Some(2.0));
    }

    #[test]
    fn main_track_linkage_settings_defaults_select_all_and_overlay_behavior_match_capcut_rea() {
        // 1. Exact CapCut 10.0 `GlobalLinkageSettingDialog.qml` defaults: 7/9 checked
        // (`Overlay` and `Audio` unchecked by default -> indeterminate `Select all`).
        let mut settings = MainTrackLinkageSettings::default();
        assert_eq!(settings.selected_count(), 7);
        assert!(!settings.all_selected());
        assert!(!settings.none_selected());
        assert!(settings.get(LinkageItemKind::Text));
        assert!(settings.get(LinkageItemKind::Effects));
        assert!(settings.get(LinkageItemKind::Stickers));
        assert!(settings.get(LinkageItemKind::Filters));
        assert!(settings.get(LinkageItemKind::Adjust));
        assert!(!settings.get(LinkageItemKind::Overlay));
        assert!(!settings.get(LinkageItemKind::Audio));
        assert!(settings.get(LinkageItemKind::SoundEffects));
        assert!(settings.get(LinkageItemKind::TextToSpeech));

        // Tri-state `Select all` cycle: partial (7/9) -> all (9/9) -> none (0/9) -> all (9/9).
        settings.toggle_select_all();
        assert!(settings.all_selected());
        settings.toggle_select_all();
        assert!(settings.none_selected());
        settings.toggle_select_all();
        assert!(settings.all_selected());

        // 2. Functional overlay linkage on move & delete when `linkage && linkage_settings.overlay`.
        let mut state = EditorWorkspaceState::new_project("LinkTest", "C:/Drafts");
        let mid = state.add_imported_media(
            "C:/Videos/clip.mp4".to_owned(),
            "clip.mp4".to_owned(),
            MediaAssetKind::Video,
            10.0,
            1080,
            1920,
            30.0,
            "17:20:00".to_owned(),
        );
        let m1 = state
            .add_media_to_timeline_on_track(mid, 0.0, 1.0, 0, 0.0, false, "17:20:01".to_owned())
            .unwrap();
        let m2 = state
            .add_media_to_timeline_on_track(mid, 0.0, 1.0, 0, 10.0, false, "17:20:02".to_owned())
            .unwrap();
        let ov1 = state
            .add_media_to_timeline_on_track(mid, 0.0, 0.4, 1, 2.0, true, "17:20:03".to_owned())
            .unwrap();
        let ov2 = state
            .add_media_to_timeline_on_track(mid, 0.0, 0.4, 1, 13.0, false, "17:20:04".to_owned())
            .unwrap();

        // With default `overlay = false`, reordering m1 after m2 leaves ov1 & ov2 stationary.
        assert!(!state.timeline.linkage_settings.overlay);
        assert!(state.move_timeline_clip(m1, 0, 18.0, false));
        assert!((state.timeline_clips.iter().find(|c| c.id == ov1).unwrap().start_secs - 2.0).abs() < 1e-4);
        assert!((state.timeline_clips.iter().find(|c| c.id == ov2).unwrap().start_secs - 13.0).abs() < 1e-4);
        // Move m1 back to start (`0..10`), m2 to `10..20`.
        assert!(state.move_timeline_clip(m1, 0, 0.0, false));

        // Turn on `Overlay` linkage: moving m1 after m2 shifts ov1 (+10s -> 12.0) and ov2 (-10s -> 3.0)!
        state.timeline.linkage = true;
        state.timeline.linkage_settings.overlay = true;
        assert!(state.move_timeline_clip(m1, 0, 18.0, false));
        assert!((state.timeline_clips.iter().find(|c| c.id == ov1).unwrap().start_secs - 12.0).abs() < 1e-4);
        assert!((state.timeline_clips.iter().find(|c| c.id == ov2).unwrap().start_secs - 3.0).abs() < 1e-4);

        // Deleting m2 (now at `0..10`) deletes linked ov2 (at `3.0`) AND ripples m1 (`10->0`) + ov1 (`12->2`)!
        state.select_single_timeline_clip(m2);
        assert!(state.delete_selected_timeline_clip());
        assert!(state.timeline_clips.iter().all(|c| c.id != m2 && c.id != ov2));
        assert!((state.timeline_clips.iter().find(|c| c.id == m1).unwrap().start_secs - 0.0).abs() < 1e-4);
        assert!((state.timeline_clips.iter().find(|c| c.id == ov1).unwrap().start_secs - 2.0).abs() < 1e-4);
    }

    #[test]
    fn right_toolbar_magnet_lock_gap_close_trim_linkage_zoom_fit_and_voiceover_work() {
        let mut state = EditorWorkspaceState::new_project("RightTbAudit", "C:/Projects");
        let mid = state.add_imported_media(
            "C:/Videos/sample.mp4".to_owned(),
            "sample.mp4".to_owned(),
            MediaAssetKind::Video,
            10.0,
            1920,
            1080,
            30.0,
            "18:10:00".to_owned(),
        );
        let m1 = state
            .add_media_to_timeline_on_track(mid, 0.0, 1.0, 0, 0.0, false, "18:10:01".to_owned())
            .unwrap();
        let m2 = state
            .add_media_to_timeline_on_track(mid, 0.0, 1.0, 0, 10.0, false, "18:10:02".to_owned())
            .unwrap();
        let ov2 = state
            .add_media_to_timeline_on_track(mid, 0.0, 0.3, 1, 12.0, true, "18:10:03".to_owned())
            .unwrap();

        // 1. Locked Main Track blocks toggling Main track magnet with exact CapCut 10.0 toast message.
        state.toggle_track_locked(0);
        assert_eq!(
            state.toggle_main_track_magnet(),
            Err("Main track is locked. Couldn't turn off main track magnet.")
        );
        assert!(state.timeline.main_track_magnet);
        state.toggle_track_locked(0);

        // 2. Turning magnet OFF -> moving m2 to leave a 5s gap -> turning magnet back ON closes gap
        //    AND shifts linked overlay ov2 by the exact -5s delta!
        assert_eq!(state.toggle_main_track_magnet(), Ok(false));
        assert!(state.move_timeline_clip(m2, 0, 15.0, false));
        assert!((state.timeline_clips.iter().find(|c| c.id == m2).unwrap().start_secs - 15.0).abs() < 1e-4);
        state.timeline_clips.iter_mut().find(|c| c.id == ov2).unwrap().start_secs = 17.0;
        state.timeline.linkage = true;
        state.timeline.linkage_settings.overlay = true;
        assert_eq!(state.toggle_main_track_magnet(), Ok(true));
        assert!((state.timeline_clips.iter().find(|c| c.id == m2).unwrap().start_secs - 10.0).abs() < 1e-4);
        assert!((state.timeline_clips.iter().find(|c| c.id == ov2).unwrap().start_secs - 12.0).abs() < 1e-4);

        // 3. Trimming m1's right edge shorter by 4s compacts m2 (`10 -> 6`) and linked ov2 (`12 -> 8`).
        assert!(state.trim_timeline_clip(m1, false, -4.0));
        assert!((state.timeline_clips.iter().find(|c| c.id == m2).unwrap().start_secs - 6.0).abs() < 1e-4);
        assert!((state.timeline_clips.iter().find(|c| c.id == ov2).unwrap().start_secs - 8.0).abs() < 1e-4);

        // 4. Delete right (W) inside m1 ripples m2 and linked ov2 cleanly.
        state.timeline_playhead_secs = 3.0;
        state.select_single_timeline_clip(m1);
        assert!(state.delete_right_of_playhead());
        assert!((state.timeline_clips.iter().find(|c| c.id == m2).unwrap().start_secs - 3.0).abs() < 1e-4);
        assert!((state.timeline_clips.iter().find(|c| c.id == ov2).unwrap().start_secs - 5.0).abs() < 1e-4);

        // 5. Dynamic `zoom_fit_to_viewport` computes lower zoom for long timelines and higher for short ones.
        let z_short = TimelineToolState::compute_zoom_fit_level(5.0, 900.0, 14.0);
        let z_long = TimelineToolState::compute_zoom_fit_level(180.0, 900.0, 14.0);
        assert!(z_short > z_long);
        state.zoom_fit_to_viewport(900.0, 14.0);
        let expected_z = TimelineToolState::compute_zoom_fit_level(state.timeline_duration_secs(), 900.0, 14.0);
        assert!((state.timeline.zoom_level - expected_z).abs() < 1e-5);

        // 6. Recorded Voiceover `.wav` lands cleanly on a non-overlapping track as `MediaAssetKind::Audio`.
        let (vo_mid, vo_cid) = state
            .add_recorded_voiceover(
                "C:/Projects/voiceover_001.wav".to_owned(),
                "voiceover_001.wav".to_owned(),
                4.5,
                5.0,
                "18:10:10".to_owned(),
            )
            .expect("voiceover added");
        let vo_asset = state.media_by_id(vo_mid).unwrap();
        assert_eq!(vo_asset.kind, MediaAssetKind::Audio);
        let vo_clip = state.timeline_clips.iter().find(|c| c.id == vo_cid).unwrap();
        assert!(vo_clip.track_index >= 1);
        assert!((vo_clip.start_secs - 5.0).abs() < 1e-4);
        // Should avoid overlapping ov2 on track 1 at `5.0..8.0` -> placed on track 2!
        assert_eq!(vo_clip.track_index, 2);
    }

    #[test]
    fn left_toolbar_quick_actions_and_marker_toggle_match_capcut_10_rea() {
        let mut state = EditorWorkspaceState::new_project("LeftTb10", "C:/Projects");
        let vid = state.add_imported_media(
            "C:/Videos/clip.mp4".to_owned(),
            "clip.mp4".to_owned(),
            MediaAssetKind::Video,
            9.0,
            1920,
            1080,
            30.0,
            "19:00:00".to_owned(),
        );
        let c1 = state
            .add_media_to_timeline(vid, 0.0, 1.0, "19:00:01".to_owned())
            .expect("video clip placed");
        assert_eq!(state.selected_timeline_clip_kind(), Some(MediaAssetKind::Video));

        // 1. Marker toggle adds at playhead and deletes when playhead sits on marker (`marker_delete.svg`).
        state.timeline_playhead_secs = 2.0;
        assert!(!state.has_timeline_marker_at_playhead());
        assert!(state.toggle_timeline_marker_at_playhead());
        assert!(state.has_timeline_marker_at_playhead());
        assert_eq!(state.timeline_markers.len(), 1);
        assert!(!state.toggle_timeline_marker_at_playhead());
        assert!(!state.has_timeline_marker_at_playhead());
        assert!(state.timeline_markers.is_empty());

        // 2. Mirror & Rotate +90° (undoable).
        assert!(state.mirror_selected_timeline_clip());
        assert!(state.selected_timeline_clip().unwrap().quick_tools.mirror_h);
        assert!(state.rotate_selected_timeline_clip_90());
        assert!((state.selected_timeline_clip().unwrap().transform.rotate_deg - 90.0).abs() < 1e-4);
        assert!(state.rotate_selected_timeline_clip_90());
        assert!((state.selected_timeline_clip().unwrap().transform.rotate_deg - 180.0).abs() < 1e-4);
        assert!(state.rotate_selected_timeline_clip_90());
        assert!((state.selected_timeline_clip().unwrap().transform.rotate_deg + 90.0).abs() < 1e-4);
        assert!(state.undo_timeline());
        assert!((state.selected_timeline_clip().unwrap().transform.rotate_deg - 180.0).abs() < 1e-4);

        // 3. Reverse toggle.
        assert!(state.toggle_reverse_selected_timeline_clip());
        assert!(state.selected_timeline_clip().unwrap().quick_tools.reversed);

        // 4. Extract audio detaches audio onto overlay track, silences source video audio, and classifies detached clip as Audio.
        assert_eq!(state.extract_or_restore_audio_selected_clip(), Some(true));
        let src_clip = state.timeline_clips.iter().find(|c| c.id == c1).unwrap().clone();
        assert!(src_clip.quick_tools.audio_extracted);
        let audio_id = src_clip
            .quick_tools
            .extracted_audio_clip_id
            .expect("detached audio clip id");
        let audio_clip = state.timeline_clips.iter().find(|c| c.id == audio_id).unwrap();
        assert_eq!(state.effective_clip_kind(audio_clip), Some(MediaAssetKind::Audio));
        assert_eq!(audio_clip.track_index, 1);
        // Active audio at t=1.0 should come ONLY from the extracted audio clip (not doubled with source video).
        let audible = state.active_audio_clips_at(1.0);
        assert_eq!(audible.len(), 1);
        assert_eq!(audible[0].0.id, audio_id);
        // Visual output at t=1.0 still comes from the video clip (extracted audio never steals video!).
        assert_eq!(state.active_visible_video_clip_at(1.0).unwrap().0.id, c1);
        // Restoring audio removes companion clip and un-extracts video clip.
        state.select_single_timeline_clip(c1);
        assert_eq!(state.extract_or_restore_audio_selected_clip(), Some(false));
        assert_eq!(state.timeline_clips.len(), 1);
        assert!(!state.timeline_clips[0].quick_tools.audio_extracted);

        // 5. Freeze inserts a 3.0s frozen segment in the middle of the clip and compacts Main Track.
        state.timeline_playhead_secs = 3.0;
        state.select_single_timeline_clip(c1);
        assert!(state.freeze_selected_timeline_clip_at_playhead());
        assert_eq!(state.timeline_clips.len(), 3);
        assert!((state.timeline_duration_secs() - 12.0).abs() < 1e-4);
        let frozen = state.selected_timeline_clip().unwrap();
        assert!(frozen.quick_tools.frozen_frame_secs.is_some());
        assert!((frozen.duration_secs() - 3.0).abs() < 1e-4);
    }

    #[test]
    fn capcut_10_split_at_cursor_time_and_directional_select_match_rea() {
        let mut state = EditorWorkspaceState::new_project("SelectSplitRea", "C:/Projects");
        let vid = state.add_imported_media(
            "C:/Videos/clip.mp4".to_owned(),
            "clip.mp4".to_owned(),
            MediaAssetKind::Video,
            20.0,
            1920,
            1080,
            30.0,
            "19:10:00".to_owned(),
        );
        let c1 = state
            .add_media_to_timeline(vid, 0.0, 1.0, "19:10:01".to_owned())
            .expect("main clip");
        // Clear selection & place playhead at 1.25s (matching CapCut frame_10 -> frame_12).
        state.clear_timeline_selection();
        state.timeline_playhead_secs = 1.25;

        // 1. Click-split at cursor time 4.0s keeps playhead stationary at 1.25s and preserves empty selection.
        assert!(state.split_timeline_clip_at_time(c1, 4.0));
        assert_eq!(state.timeline_clips.len(), 2);
        assert!((state.timeline_playhead_secs - 1.25).abs() < 1e-6);
        assert!(state.selected_timeline_clip_ids_effective().is_empty());
        let right_id = state.timeline_clips[1].id;
        assert!((state.timeline_clips[0].end_secs() - 4.0).abs() < 1e-6);
        assert!((state.timeline_clips[1].start_secs - 4.0).abs() < 1e-6);

        // 2. Splitting an unselected left clip while right clip is selected preserves right clip selection!
        state.select_single_timeline_clip(right_id);
        state.timeline_playhead_secs = 8.6;
        assert!(state.split_timeline_clip_at_time(c1, 2.0));
        assert_eq!(state.timeline_clips.len(), 3);
        assert!((state.timeline_playhead_secs - 8.6).abs() < 1e-6);
        assert_eq!(state.selected_timeline_clip_ids_effective(), vec![right_id]);
        let mid_id = state.timeline_clips[1].id;

        // 3. Rejects too-close-to-edge splits and locked-track splits.
        assert!(!state.split_timeline_clip_at_time(c1, 0.02));
        state.toggle_track_locked(0);
        assert!(!state.split_timeline_clip_at_time(c1, 1.0));
        state.toggle_track_locked(0);

        // Add an overlay clip on track 1 spanning [3.0 .. 10.0] to verify multi-track directional select.
        let ov_id = state
            .add_media_to_timeline_on_track(vid, 0.0, 0.35, 1, 3.0, false, "19:10:02".to_owned())
            .expect("overlay clip");

        // 4. `Select leftward` (`[`, `selectForwardSegments`): `start_secs < cursor_time` across all unlocked tracks.
        // At t = 3.5s: c1 [0..2], mid [2..4], ov [3..10] all have start < 3.5; right [4..20] does not.
        let left_hits = state.select_timeline_clips_leftward(3.5);
        assert_eq!(left_hits, vec![c1, mid_id, ov_id]);
        assert_eq!(state.selected_timeline_clip_ids_effective(), vec![c1, mid_id, ov_id]);

        // At t = 1.5s: only c1 [0..2] has start < 1.5.
        let left_one = state.select_timeline_clips_leftward(1.5);
        assert_eq!(left_one, vec![c1]);

        // 5. `Select rightward` (`]`, `selectBackwardSegments`): `end_secs() > cursor_time` across all unlocked tracks.
        // At t = 3.5s: mid [2..4], right [4..20], ov [3..10] all have end > 3.5; c1 [0..2] does not.
        let right_hits = state.select_timeline_clips_rightward(3.5);
        assert_eq!(right_hits, vec![mid_id, right_id, ov_id]);

        // Locked overlay track is excluded from both leftward and rightward selection.
        state.toggle_track_locked(1);
        assert_eq!(state.select_timeline_clips_rightward(3.5), vec![mid_id, right_id]);
        assert_eq!(state.select_timeline_clips_leftward(3.5), vec![c1, mid_id]);
        state.toggle_track_locked(1);

        // 6. Group horizontal shift moves rightward selection cleanly without overlapping c1 [0..2].
        assert!(state.shift_timeline_clips_horizontally(&[mid_id, right_id, ov_id], 1.5));
        let mid_after = state.timeline_clips.iter().find(|c| c.id == mid_id).unwrap();
        let right_after = state.timeline_clips.iter().find(|c| c.id == right_id).unwrap();
        assert!((mid_after.start_secs - 3.5).abs() < 1e-6);
        assert!((right_after.start_secs - 5.5).abs() < 1e-6);
        // Shifting left by -5.0 clamps cleanly at c1's end (2.0s) so mid never overlaps c1!
        assert!(state.shift_timeline_clips_horizontally(&[mid_id, right_id, ov_id], -5.0));
        let mid_clamped = state.timeline_clips.iter().find(|c| c.id == mid_id).unwrap();
        assert!((mid_clamped.start_secs - 2.0).abs() < 1e-6);

        // 7. CapCut 10.0 multi-clip group drag with Main Track Magnet ON (`hi_05 -> hi_08`):
        //    dragging trailing `[mid_id, right_id]` rightward shows compacted dark-gray placeholders
        //    right after `c1` (`2.0..4.0` and `4.0..20.0`), and dropping snaps back with ZERO gap!
        state.timeline.main_track_magnet = true;
        let ph = state.preview_group_drag_placeholders(&[mid_id, right_id], 5.0);
        assert_eq!(ph.len(), 2);
        assert_eq!(ph[0].0, 0);
        assert!((ph[0].1 - 2.0).abs() < 1e-6);
        assert!((ph[0].2 - 4.0).abs() < 1e-6);
        assert!((ph[1].1 - 4.0).abs() < 1e-6);
        assert!((ph[1].2 - 20.0).abs() < 1e-6);
        // Dropping past end with magnet ON produces no gap & no redundant undo entry.
        assert!(!state.commit_group_drag_horizontally(&[mid_id, right_id], 5.0));
        // Dragging `[mid_id, right_id]` left past `c1`'s midpoint (`1.0s`) reorders them BEFORE `c1` with 0 gap!
        assert!(state.commit_group_drag_horizontally(&[mid_id, right_id], -2.0));
        assert_eq!(state.timeline_clips[0].id, mid_id);
        assert!((state.timeline_clips[0].start_secs - 0.0).abs() < 1e-6);
        assert_eq!(state.timeline_clips[1].id, right_id);
        assert!((state.timeline_clips[1].start_secs - 2.0).abs() < 1e-6);
        assert_eq!(state.timeline_clips[2].id, c1);
        assert!((state.timeline_clips[2].start_secs - 18.0).abs() < 1e-6);

        // 8. Multi-clip trim (`multi_cutRight.svg`) trims all selected unlocked clips together.
        state.set_timeline_clip_selection(vec![mid_id, c1]);
        let mid_dur_before = state.timeline_clips[0].duration_secs();
        let c1_dur_before = state.timeline_clips[2].duration_secs();
        assert!(state.trim_selected_timeline_clips(mid_id, false, -0.5));
        assert!((state.timeline_clips.iter().find(|c| c.id == mid_id).unwrap().duration_secs() - (mid_dur_before - 0.5)).abs() < 1e-4);
        assert!((state.timeline_clips.iter().find(|c| c.id == c1).unwrap().duration_secs() - (c1_dur_before - 0.5)).abs() < 1e-4);

        // 9. CapCut 10.0 `Split (B)` on a SELECTED overlay clip advances selection to its right piece
        //    (`media_1797166246972_188006fc.mp4` `split_10_12.png`), while splitting an unselected clip
        //    leaves selection untouched (`frame_20..22`).
        state.select_single_timeline_clip(ov_id);
        let ov_start = state.timeline_clips.iter().find(|c| c.id == ov_id).unwrap().start_secs;
        assert!(state.split_timeline_clip_at_time(ov_id, ov_start + 2.5));
        let ov_right_id = state.selected_timeline_clip_id.expect("right piece selected");
        assert_ne!(ov_right_id, ov_id);
        assert_eq!(state.selected_timeline_clip_ids_effective(), vec![ov_right_id]);
        // Split again to get 3 overlay clips on Track 1 (`[ov_id, ov_right_id, ov_third_id]`).
        assert!(state.split_timeline_clip_at_time(ov_right_id, ov_start + 4.5));
        let ov_third_id = state.selected_timeline_clip_id.expect("third piece selected");

        // 10. 2D multi-clip group move on Overlay Track (`media_1797166246972_188006fc.mp4` `sheet_seg3`):
        //     - Shifting all 3 overlay clips right by +3.5s on Track 1 moves all 3 rigidly.
        let group3 = vec![ov_id, ov_right_id, ov_third_id];
        state.set_timeline_clip_selection(group3.clone());
        assert!(state.move_timeline_clips_group(&group3, ov_third_id, 1, 3.5, false));
        state.finish_clip_move_cleanup();
        let g0 = state.timeline_clips.iter().find(|c| c.id == ov_id).unwrap();
        let g1 = state.timeline_clips.iter().find(|c| c.id == ov_right_id).unwrap();
        let g2 = state.timeline_clips.iter().find(|c| c.id == ov_third_id).unwrap();
        assert_eq!((g0.track_index, g1.track_index, g2.track_index), (1, 1, 1));
        assert!((g0.start_secs - (ov_start + 3.5)).abs() < 1e-4);
        assert!((g1.start_secs - (ov_start + 6.0)).abs() < 1e-4);
        assert!((g2.start_secs - (ov_start + 8.0)).abs() < 1e-4);
        //     - Dragging all 3 left past `00:00` and releasing above Track 1 (`insert_new_track=true`)
        //       clamps leftmost clip cleanly to `0.0` and prunes the emptied Track 1 cleanly (`left_seg3`).
        assert!(state.move_timeline_clips_group(&group3, ov_third_id, 2, -20.0, true));
        state.finish_clip_move_cleanup();
        assert_eq!(state.overlay_track_count(), 1);
        let g0 = state.timeline_clips.iter().find(|c| c.id == ov_id).unwrap();
        let g1 = state.timeline_clips.iter().find(|c| c.id == ov_right_id).unwrap();
        let g2 = state.timeline_clips.iter().find(|c| c.id == ov_third_id).unwrap();
        assert_eq!((g0.track_index, g1.track_index, g2.track_index), (1, 1, 1));
        assert!(g0.start_secs.abs() < 1e-4);
        assert!((g1.start_secs - 2.5).abs() < 1e-4);
        assert!((g2.start_secs - 4.5).abs() < 1e-4);
        //     - Moving a 2-clip subset `[ov_right_id, ov_third_id]` UP onto a newly inserted Track 2
        //       keeps `ov_id` on Track 1 and places both moved clips cleanly on Track 2!
        let group2 = vec![ov_right_id, ov_third_id];
        assert!(state.move_timeline_clips_group(&group2, ov_third_id, 2, 1.0, true));
        state.finish_clip_move_cleanup();
        assert_eq!(state.overlay_track_count(), 2);
        assert_eq!(state.timeline_clips.iter().find(|c| c.id == ov_id).unwrap().track_index, 1);
        assert_eq!(state.timeline_clips.iter().find(|c| c.id == ov_right_id).unwrap().track_index, 2);
        assert_eq!(state.timeline_clips.iter().find(|c| c.id == ov_third_id).unwrap().track_index, 2);
    }

    #[test]
    fn text_tab_tree_defaults_and_navigation_match_capcut_10() {
        let mut state = EditorWorkspaceState::new_project("1211", "C:/Drafts");

        // CapCut 10.0 `NewTextInspector.qml`: 6 top-level rows, `Add text` active by default,
        // and only `Yours`, `Text effects`, `Text template` have disclosure chevrons/children.
        let labels: Vec<&str> = TextTreeGroup::ALL.iter().map(|g| g.label()).collect();
        assert_eq!(
            labels,
            vec![
                "Add text",
                "Yours",
                "Text effects",
                "Text template",
                "Auto captions",
                "Local captions",
            ]
        );
        assert!(!TextTreeGroup::AddText.has_children());
        assert!(TextTreeGroup::Yours.has_children());
        assert!(TextTreeGroup::TextEffects.has_children());
        assert!(TextTreeGroup::TextTemplate.has_children());
        assert!(!TextTreeGroup::AutoCaptions.has_children());
        assert!(!TextTreeGroup::LocalCaptions.has_children());

        assert_eq!(state.selected_text_nav, TextTreeSelection::AddText);
        assert!(state.is_text_group_active(TextTreeGroup::AddText));
        for g in TextTreeGroup::ALL {
            assert!(!state.is_text_group_expanded(g));
        }

        // Clicking expandable group `Yours` expands it and activates its first child (`Favorites`).
        state.click_text_group(TextTreeGroup::Yours);
        assert!(state.is_text_group_expanded(TextTreeGroup::Yours));
        assert_eq!(
            state.selected_text_nav,
            TextTreeSelection::GroupChild(TextTreeGroup::Yours, TextTreeChild::Favorites)
        );
        assert!(state.is_text_group_active(TextTreeGroup::Yours));

        // Selecting a sibling child updates active selection.
        state.select_text_child(TextTreeGroup::Yours, TextTreeChild::MyPresets);
        assert_eq!(
            state.selected_text_nav,
            TextTreeSelection::GroupChild(TextTreeGroup::Yours, TextTreeChild::MyPresets)
        );

        // Clicking leaf items `Auto captions` / `Local captions` / `Add text` switches directly without expanding.
        state.click_text_group(TextTreeGroup::AutoCaptions);
        assert_eq!(state.selected_text_nav, TextTreeSelection::AutoCaptions);
        assert!(!state.is_text_group_expanded(TextTreeGroup::AutoCaptions));

        state.click_text_group(TextTreeGroup::LocalCaptions);
        assert_eq!(state.selected_text_nav, TextTreeSelection::LocalCaptions);

        state.click_text_group(TextTreeGroup::AddText);
        assert_eq!(state.selected_text_nav, TextTreeSelection::AddText);
    }
}
