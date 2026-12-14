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

