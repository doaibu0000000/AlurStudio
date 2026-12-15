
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
/// `Auto captions` (leaf), `Local captions` (leaf), and `Generate AI font` (leaf,
/// `NewTextInspector.qml` L76-109 `cc_pc_aifont_title_generateaifont`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextTreeGroup {
    AddText,
    Yours,
    TextEffects,
    TextTemplate,
    AutoCaptions,
    LocalCaptions,
    GenerateAiFont,
}

impl TextTreeGroup {
    pub const ALL: [Self; 7] = [
        Self::AddText,
        Self::Yours,
        Self::TextEffects,
        Self::TextTemplate,
        Self::AutoCaptions,
        Self::LocalCaptions,
        Self::GenerateAiFont,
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
            Self::GenerateAiFont => "Generate AI font",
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
            Self::AddText
            | Self::AutoCaptions
            | Self::LocalCaptions
            | Self::GenerateAiFont => &[],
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
    GenerateAiFont,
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
            Self::GenerateAiFont => TextTreeGroup::GenerateAiFont,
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
            Self::GenerateAiFont => "Generate AI font",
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

/// Top-level tabs in the standalone Audio Clip Inspector (`DraftInspectorAudio.qml`:
/// `Basic | Voice changer | Speed`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AudioInspectorTab {
    #[default]
    Basic,
    VoiceChanger,
    Speed,
}

impl AudioInspectorTab {
    pub const ALL: [Self; 3] = [Self::Basic, Self::VoiceChanger, Self::Speed];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Basic => "Basic",
            Self::VoiceChanger => "Voice changer",
            Self::Speed => "Speed",
        }
    }
}
