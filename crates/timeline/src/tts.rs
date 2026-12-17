//! CapCut 10.0 `Text to speech` voice catalog, filter taxonomies, and custom voice metadata.

/// Top category pills in CapCut 10.0 `Text to speech` (`Trending` .. `Anime`, plus `★` Favorites).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TtsVoiceCategory {
    Favorites,
    Trending,
    English,
    Japanese,
    Korean,
    Chinese,
    Russian,
    Vietnamese,
    Thai,
    Indonesian,
    Portuguese,
    Arabic,
    Spanish,
    Turkish,
    French,
    Deutsch,
    Filipino,
    Italian,
    Dutch,
    Polish,
    Romanian,
    New,
    Viral,
    Narration,
    Premium,
    Characters,
    Commercial,
    Chat,
    Anime,
}

impl TtsVoiceCategory {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Favorites => "Favorites",
            Self::Trending => "Trending",
            Self::English => "English",
            Self::Japanese => "Japanese",
            Self::Korean => "Korean",
            Self::Chinese => "Chinese",
            Self::Russian => "Russian",
            Self::Vietnamese => "Vietnamese",
            Self::Thai => "Thai",
            Self::Indonesian => "Indonesian",
            Self::Portuguese => "Portuguese",
            Self::Arabic => "Arabic",
            Self::Spanish => "Spanish",
            Self::Turkish => "Turkish",
            Self::French => "French",
            Self::Deutsch => "Deutsch",
            Self::Filipino => "Filipino",
            Self::Italian => "Italian",
            Self::Dutch => "Dutch",
            Self::Polish => "Polish",
            Self::Romanian => "Romanian",
            Self::New => "New",
            Self::Viral => "Viral",
            Self::Narration => "Narration",
            Self::Premium => "Premium",
            Self::Characters => "Characters",
            Self::Commercial => "Commercial",
            Self::Chat => "Chat",
            Self::Anime => "Anime",
        }
    }
}

/// Exact horizontal category pill order captured from CapCut 10.0 `Text to speech`.
pub const TEXT_TO_SPEECH_CATEGORIES: [TtsVoiceCategory; 28] = [
    TtsVoiceCategory::Trending,
    TtsVoiceCategory::English,
    TtsVoiceCategory::Japanese,
    TtsVoiceCategory::Korean,
    TtsVoiceCategory::Chinese,
    TtsVoiceCategory::Russian,
    TtsVoiceCategory::Vietnamese,
    TtsVoiceCategory::Thai,
    TtsVoiceCategory::Indonesian,
    TtsVoiceCategory::Portuguese,
    TtsVoiceCategory::Arabic,
    TtsVoiceCategory::Spanish,
    TtsVoiceCategory::Turkish,
    TtsVoiceCategory::French,
    TtsVoiceCategory::Deutsch,
    TtsVoiceCategory::Filipino,
    TtsVoiceCategory::Italian,
    TtsVoiceCategory::Dutch,
    TtsVoiceCategory::Polish,
    TtsVoiceCategory::Romanian,
    TtsVoiceCategory::New,
    TtsVoiceCategory::Viral,
    TtsVoiceCategory::Narration,
    TtsVoiceCategory::Premium,
    TtsVoiceCategory::Characters,
    TtsVoiceCategory::Commercial,
    TtsVoiceCategory::Chat,
    TtsVoiceCategory::Anime,
];

/// Filter `Commercial` pill option (`All | Commercial`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TtsCommercialFilter {
    #[default]
    All,
    Commercial,
}

impl TtsCommercialFilter {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Commercial => "Commercial",
        }
    }
}

/// Filter `Age` dropdown options observed in CapCut 10.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TtsAgeFilter {
    #[default]
    All,
    MiddleAged,
    Child,
    Teenager,
    NonHuman,
    Elderly,
    Youth,
}

impl TtsAgeFilter {
    pub const ALL: [Self; 7] = [
        Self::All,
        Self::MiddleAged,
        Self::Child,
        Self::Teenager,
        Self::NonHuman,
        Self::Elderly,
        Self::Youth,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::MiddleAged => "Middle-aged",
            Self::Child => "Child",
            Self::Teenager => "Teenager",
            Self::NonHuman => "Non-human",
            Self::Elderly => "Elderly",
            Self::Youth => "Youth",
        }
    }
}

/// Filter `Gender` dropdown options observed in CapCut 10.0.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TtsGenderFilter {
    #[default]
    All,
    Other,
    Female,
    Male,
}

impl TtsGenderFilter {
    pub const ALL: [Self; 4] = [Self::All, Self::Other, Self::Female, Self::Male];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Other => "Other",
            Self::Female => "Female",
            Self::Male => "Male",
        }
    }
}

/// Filter `Style` dropdown options matching voice delivery style labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TtsStyleFilter {
    #[default]
    All,
    Gentle,
    MultiStyle,
    Lively,
    Excited,
    Friendly,
    Funny,
    Expressive,
    Cute,
    Magnetic,
    Authoritative,
    Angry,
    Serious,
    Warm,
}

impl TtsStyleFilter {
    pub const ALL: [Self; 14] = [
        Self::All,
        Self::Gentle,
        Self::MultiStyle,
        Self::Lively,
        Self::Excited,
        Self::Friendly,
        Self::Funny,
        Self::Expressive,
        Self::Cute,
        Self::Magnetic,
        Self::Authoritative,
        Self::Angry,
        Self::Serious,
        Self::Warm,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Gentle => "Gentle",
            Self::MultiStyle => "Multi-style",
            Self::Lively => "Lively",
            Self::Excited => "Excited",
            Self::Friendly => "Friendly",
            Self::Funny => "Funny",
            Self::Expressive => "Expressive",
            Self::Cute => "Cute",
            Self::Magnetic => "Magnetic",
            Self::Authoritative => "Authoritative",
            Self::Angry => "Angry",
            Self::Serious => "Serious",
            Self::Warm => "Warm",
        }
    }
}

/// Secondary voice mood/tone filter in CapCut's filter drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TtsToneFilter {
    #[default]
    All,
    Flat,
    Calm,
    Cheerful,
    Formal,
    Energetic,
    Deep,
    Sweet,
}

impl TtsToneFilter {
    pub const ALL: [Self; 8] = [
        Self::All,
        Self::Flat,
        Self::Calm,
        Self::Cheerful,
        Self::Formal,
        Self::Energetic,
        Self::Deep,
        Self::Sweet,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Flat => "Flat",
            Self::Calm => "Calm",
            Self::Cheerful => "Cheerful",
            Self::Formal => "Formal",
            Self::Energetic => "Energetic",
            Self::Deep => "Deep",
            Self::Sweet => "Sweet",
        }
    }
}

/// Filter `Accent` dropdown options.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TtsAccentFilter {
    #[default]
    All,
    American,
    British,
    Indonesian,
    Japanese,
    Korean,
    Chinese,
    Latin,
    European,
}

impl TtsAccentFilter {
    pub const ALL: [Self; 9] = [
        Self::All,
        Self::American,
        Self::British,
        Self::Indonesian,
        Self::Japanese,
        Self::Korean,
        Self::Chinese,
        Self::Latin,
        Self::European,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::American => "American",
            Self::British => "British",
            Self::Indonesian => "Indonesian",
            Self::Japanese => "Japanese",
            Self::Korean => "Korean",
            Self::Chinese => "Chinese",
            Self::Latin => "Latin",
            Self::European => "European",
        }
    }
}

/// Language choices available in the filter drawer (`All` plus primary voice locales).
pub const TTS_FILTER_LANGUAGES: [&str; 12] = [
    "All",
    "English",
    "Indonesian",
    "Japanese",
    "Korean",
    "Chinese",
    "Vietnamese",
    "Thai",
    "Spanish",
    "French",
    "Deutsch",
    "Portuguese",
];

/// Static catalog descriptor for a built-in CapCut 10.0 `Text to speech` voice card.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextToSpeechVoiceSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub pro: bool,
    pub avatar_rgb: [u8; 3],
    pub is_mic_icon: bool,
    pub is_commercial: bool,
    pub age: TtsAgeFilter,
    pub gender: TtsGenderFilter,
    pub style: TtsStyleFilter,
    pub tone: TtsToneFilter,
    pub language: &'static str,
    pub accent: TtsAccentFilter,
    pub categories: &'static [TtsVoiceCategory],
    /// Relative speech rate offset for SAPI synthesis (`-3..=3`).
    pub sapi_rate: i8,
    /// Pitch multiplier for FFmpeg `asetrate`/`atempo` voice characterization (`0.78..=1.28`).
    pub pitch_ratio: f32,
}

/// User-created voice profile under `Custom voices` (10s+ audio sample).
#[derive(Debug, Clone, PartialEq)]
pub struct CustomTtsVoice {
    pub id: String,
    pub name: String,
    pub source_audio_path: String,
    pub duration_secs: f64,
    pub created_label: String,
}

/// Built-in CapCut 10.0 `Text to speech` voice catalog across every tab & filter dimension.
pub const TEXT_TO_SPEECH_VOICES: &[TextToSpeechVoiceSpec] = &[
    // --- Trending / Popular ---
    TextToSpeechVoiceSpec {
        id: "funny_storyteller",
        name: "Funny Host",
        subtitle: "Funny",
        pro: true,
        avatar_rgb: [0x4D, 0x7E, 0xB8],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Funny,
        tone: TtsToneFilter::Energetic,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::Trending, TtsVoiceCategory::English, TtsVoiceCategory::Viral],
        sapi_rate: 1,
        pitch_ratio: 1.04,
    },
    TextToSpeechVoiceSpec {
        id: "quiet_girl",
        name: "Quiet Belle",
        subtitle: "Gentle",
        pro: true,
        avatar_rgb: [0xB4, 0x93, 0xCE],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Gentle,
        tone: TtsToneFilter::Calm,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::Trending, TtsVoiceCategory::English, TtsVoiceCategory::Premium],
        sapi_rate: -1,
        pitch_ratio: 1.08,
    },
    TextToSpeechVoiceSpec {
        id: "sales_emotions",
        name: "Sales Emotions",
        subtitle: "Multi-style",
        pro: true,
        avatar_rgb: [0xD9, 0xA8, 0x8F],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::MultiStyle,
        tone: TtsToneFilter::Cheerful,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::Trending, TtsVoiceCategory::Commercial, TtsVoiceCategory::Premium],
        sapi_rate: 1,
        pitch_ratio: 1.06,
    },
    TextToSpeechVoiceSpec {
        id: "grandma_rong",
        name: "Grandma Rong",
        subtitle: "Angry",
        pro: true,
        avatar_rgb: [0xB0, 0x45, 0x62],
        is_mic_icon: false,
        is_commercial: false,
        age: TtsAgeFilter::Elderly,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Angry,
        tone: TtsToneFilter::Deep,
        language: "Chinese",
        accent: TtsAccentFilter::Chinese,
        categories: &[TtsVoiceCategory::Trending, TtsVoiceCategory::Chinese, TtsVoiceCategory::Characters],
        sapi_rate: 0,
        pitch_ratio: 0.90,
    },
    TextToSpeechVoiceSpec {
        id: "cool_dude",
        name: "Cool Dude",
        subtitle: "Expressive",
        pro: false,
        avatar_rgb: [0x4B, 0x87, 0x7A],
        is_mic_icon: true,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Expressive,
        tone: TtsToneFilter::Calm,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::Trending, TtsVoiceCategory::English, TtsVoiceCategory::Chat],
        sapi_rate: 0,
        pitch_ratio: 0.94,
    },
    TextToSpeechVoiceSpec {
        id: "artus",
        name: "Artus",
        subtitle: "Gentle",
        pro: false,
        avatar_rgb: [0x59, 0x66, 0x7A],
        is_mic_icon: true,
        is_commercial: false,
        age: TtsAgeFilter::MiddleAged,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Gentle,
        tone: TtsToneFilter::Calm,
        language: "English",
        accent: TtsAccentFilter::British,
        categories: &[TtsVoiceCategory::Trending, TtsVoiceCategory::English, TtsVoiceCategory::Narration],
        sapi_rate: -1,
        pitch_ratio: 0.91,
    },
    TextToSpeechVoiceSpec {
        id: "adam_narration",
        name: "Adam",
        subtitle: "Authoritative",
        pro: false,
        avatar_rgb: [0x3D, 0x6B, 0x99],
        is_mic_icon: true,
        is_commercial: true,
        age: TtsAgeFilter::MiddleAged,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Authoritative,
        tone: TtsToneFilter::Deep,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::Trending, TtsVoiceCategory::English, TtsVoiceCategory::Narration, TtsVoiceCategory::Viral],
        sapi_rate: 0,
        pitch_ratio: 0.87,
    },
    TextToSpeechVoiceSpec {
        id: "pierce_g",
        name: "Pierce G",
        subtitle: "Excited",
        pro: false,
        avatar_rgb: [0xA8, 0x57, 0x42],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Excited,
        tone: TtsToneFilter::Energetic,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::Trending, TtsVoiceCategory::English, TtsVoiceCategory::Commercial],
        sapi_rate: 2,
        pitch_ratio: 1.02,
    },
    TextToSpeechVoiceSpec {
        id: "hype_leader",
        name: "Hype Leader",
        subtitle: "Lively",
        pro: true,
        avatar_rgb: [0x3F, 0x9A, 0xA8],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Lively,
        tone: TtsToneFilter::Energetic,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::Trending, TtsVoiceCategory::English, TtsVoiceCategory::Commercial, TtsVoiceCategory::Viral],
        sapi_rate: 2,
        pitch_ratio: 1.05,
    },
    TextToSpeechVoiceSpec {
        id: "kind_storyteller",
        name: "Kind Storyteller",
        subtitle: "Friendly",
        pro: false,
        avatar_rgb: [0x78, 0x8F, 0x62],
        is_mic_icon: true,
        is_commercial: true,
        age: TtsAgeFilter::MiddleAged,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Friendly,
        tone: TtsToneFilter::Calm,
        language: "English",
        accent: TtsAccentFilter::British,
        categories: &[TtsVoiceCategory::Trending, TtsVoiceCategory::English, TtsVoiceCategory::Narration],
        sapi_rate: -1,
        pitch_ratio: 1.02,
    },
    TextToSpeechVoiceSpec {
        id: "stoic_male",
        name: "Stoic Male",
        subtitle: "Serious",
        pro: true,
        avatar_rgb: [0x50, 0x56, 0x66],
        is_mic_icon: true,
        is_commercial: false,
        age: TtsAgeFilter::MiddleAged,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Serious,
        tone: TtsToneFilter::Deep,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::English, TtsVoiceCategory::Narration, TtsVoiceCategory::Deutsch],
        sapi_rate: -1,
        pitch_ratio: 0.85,
    },
    TextToSpeechVoiceSpec {
        id: "cozy_whisperer",
        name: "Cozy Whisperer",
        subtitle: "Gentle",
        pro: true,
        avatar_rgb: [0xC9, 0x8E, 0x7A],
        is_mic_icon: false,
        is_commercial: false,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Gentle,
        tone: TtsToneFilter::Calm,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::English, TtsVoiceCategory::Chat, TtsVoiceCategory::Premium],
        sapi_rate: -2,
        pitch_ratio: 1.09,
    },
    TextToSpeechVoiceSpec {
        id: "young_child",
        name: "Young Child",
        subtitle: "Cute",
        pro: false,
        avatar_rgb: [0xE3, 0xB3, 0x56],
        is_mic_icon: true,
        is_commercial: false,
        age: TtsAgeFilter::Child,
        gender: TtsGenderFilter::Other,
        style: TtsStyleFilter::Cute,
        tone: TtsToneFilter::Sweet,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::English, TtsVoiceCategory::Characters],
        sapi_rate: 1,
        pitch_ratio: 1.24,
    },
    TextToSpeechVoiceSpec {
        id: "bright_lady",
        name: "Bright Lady",
        subtitle: "Friendly",
        pro: true,
        avatar_rgb: [0xC4, 0x6F, 0x5B],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Friendly,
        tone: TtsToneFilter::Cheerful,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::English, TtsVoiceCategory::Chat, TtsVoiceCategory::Commercial],
        sapi_rate: 0,
        pitch_ratio: 1.07,
    },
    TextToSpeechVoiceSpec {
        id: "tired_guy",
        name: "Tired Guy",
        subtitle: "Magnetic",
        pro: true,
        avatar_rgb: [0x70, 0x7A, 0x8C],
        is_mic_icon: false,
        is_commercial: false,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Magnetic,
        tone: TtsToneFilter::Flat,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::Trending, TtsVoiceCategory::English, TtsVoiceCategory::Viral],
        sapi_rate: -2,
        pitch_ratio: 0.88,
    },
    // --- Indonesian voices ---
    TextToSpeechVoiceSpec {
        id: "id_hendra",
        name: "Hendra",
        subtitle: "Friendly",
        pro: false,
        avatar_rgb: [0x3D, 0x8E, 0x7E],
        is_mic_icon: true,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Friendly,
        tone: TtsToneFilter::Calm,
        language: "Indonesian",
        accent: TtsAccentFilter::Indonesian,
        categories: &[TtsVoiceCategory::Indonesian, TtsVoiceCategory::Narration, TtsVoiceCategory::Commercial],
        sapi_rate: 0,
        pitch_ratio: 0.94,
    },
    TextToSpeechVoiceSpec {
        id: "id_icha_pro",
        name: "Icha Pro",
        subtitle: "Multi-style",
        pro: true,
        avatar_rgb: [0xD4, 0x7D, 0x9C],
        is_mic_icon: true,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::MultiStyle,
        tone: TtsToneFilter::Cheerful,
        language: "Indonesian",
        accent: TtsAccentFilter::Indonesian,
        categories: &[TtsVoiceCategory::Trending, TtsVoiceCategory::Indonesian, TtsVoiceCategory::Premium, TtsVoiceCategory::Commercial],
        sapi_rate: 0,
        pitch_ratio: 1.07,
    },
    TextToSpeechVoiceSpec {
        id: "id_rizki",
        name: "Rizki",
        subtitle: "Friendly",
        pro: false,
        avatar_rgb: [0x58, 0x9C, 0x5E],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Friendly,
        tone: TtsToneFilter::Energetic,
        language: "Indonesian",
        accent: TtsAccentFilter::Indonesian,
        categories: &[TtsVoiceCategory::Indonesian, TtsVoiceCategory::Chat, TtsVoiceCategory::New],
        sapi_rate: 1,
        pitch_ratio: 0.96,
    },
    TextToSpeechVoiceSpec {
        id: "id_ervan",
        name: "Ervan",
        subtitle: "Lively",
        pro: false,
        avatar_rgb: [0x4D, 0x75, 0xA8],
        is_mic_icon: true,
        is_commercial: true,
        age: TtsAgeFilter::MiddleAged,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Lively,
        tone: TtsToneFilter::Formal,
        language: "Indonesian",
        accent: TtsAccentFilter::Indonesian,
        categories: &[TtsVoiceCategory::Indonesian, TtsVoiceCategory::New, TtsVoiceCategory::Commercial],
        sapi_rate: 0,
        pitch_ratio: 0.92,
    },
    TextToSpeechVoiceSpec {
        id: "id_kartika",
        name: "Kartika",
        subtitle: "Warm",
        pro: true,
        avatar_rgb: [0xC2, 0x8A, 0x5E],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Warm,
        tone: TtsToneFilter::Sweet,
        language: "Indonesian",
        accent: TtsAccentFilter::Indonesian,
        categories: &[TtsVoiceCategory::Indonesian, TtsVoiceCategory::Chat, TtsVoiceCategory::Narration],
        sapi_rate: 0,
        pitch_ratio: 1.05,
    },
    // --- Japanese / Korean / Chinese / Anime / Asian ---
    TextToSpeechVoiceSpec {
        id: "jp_calm_dubbing",
        name: "Calm Dubbing",
        subtitle: "Gentle",
        pro: true,
        avatar_rgb: [0x78, 0x92, 0xB8],
        is_mic_icon: false,
        is_commercial: false,
        age: TtsAgeFilter::MiddleAged,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Gentle,
        tone: TtsToneFilter::Calm,
        language: "Japanese",
        accent: TtsAccentFilter::Japanese,
        categories: &[TtsVoiceCategory::Japanese, TtsVoiceCategory::Narration],
        sapi_rate: -1,
        pitch_ratio: 1.04,
    },
    TextToSpeechVoiceSpec {
        id: "jp_kawaii_vocalist",
        name: "Kawaii Vocalist",
        subtitle: "Cute",
        pro: true,
        avatar_rgb: [0xE0, 0x87, 0xB2],
        is_mic_icon: false,
        is_commercial: false,
        age: TtsAgeFilter::Teenager,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Cute,
        tone: TtsToneFilter::Sweet,
        language: "Japanese",
        accent: TtsAccentFilter::Japanese,
        categories: &[TtsVoiceCategory::Japanese, TtsVoiceCategory::Anime, TtsVoiceCategory::Characters],
        sapi_rate: 1,
        pitch_ratio: 1.18,
    },
    TextToSpeechVoiceSpec {
        id: "anime_adorable_girl",
        name: "Adorable Girl",
        subtitle: "Cute",
        pro: true,
        avatar_rgb: [0xD4, 0xA8, 0x7A],
        is_mic_icon: false,
        is_commercial: false,
        age: TtsAgeFilter::Child,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Cute,
        tone: TtsToneFilter::Sweet,
        language: "Japanese",
        accent: TtsAccentFilter::Japanese,
        categories: &[TtsVoiceCategory::Anime, TtsVoiceCategory::Japanese, TtsVoiceCategory::Characters],
        sapi_rate: 1,
        pitch_ratio: 1.21,
    },
    TextToSpeechVoiceSpec {
        id: "anime_rumbling_clown",
        name: "Rumbling Clown",
        subtitle: "Flat",
        pro: true,
        avatar_rgb: [0xDC, 0x85, 0x85],
        is_mic_icon: false,
        is_commercial: false,
        age: TtsAgeFilter::NonHuman,
        gender: TtsGenderFilter::Other,
        style: TtsStyleFilter::Funny,
        tone: TtsToneFilter::Flat,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::Anime, TtsVoiceCategory::Characters, TtsVoiceCategory::Viral],
        sapi_rate: -1,
        pitch_ratio: 0.86,
    },
    TextToSpeechVoiceSpec {
        id: "anime_soft_girl",
        name: "Soft Girl",
        subtitle: "Gentle",
        pro: true,
        avatar_rgb: [0x6E, 0x75, 0x99],
        is_mic_icon: false,
        is_commercial: false,
        age: TtsAgeFilter::Teenager,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Gentle,
        tone: TtsToneFilter::Sweet,
        language: "Japanese",
        accent: TtsAccentFilter::Japanese,
        categories: &[TtsVoiceCategory::Anime, TtsVoiceCategory::Japanese],
        sapi_rate: -1,
        pitch_ratio: 1.12,
    },
    TextToSpeechVoiceSpec {
        id: "anime_cutie_pie",
        name: "Cutie Pie",
        subtitle: "Cute",
        pro: true,
        avatar_rgb: [0xC9, 0x57, 0x4E],
        is_mic_icon: false,
        is_commercial: false,
        age: TtsAgeFilter::Child,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Cute,
        tone: TtsToneFilter::Cheerful,
        language: "Japanese",
        accent: TtsAccentFilter::Japanese,
        categories: &[TtsVoiceCategory::Anime, TtsVoiceCategory::Characters],
        sapi_rate: 1,
        pitch_ratio: 1.22,
    },
    TextToSpeechVoiceSpec {
        id: "kr_sunny_prince",
        name: "Sunny Prince",
        subtitle: "Lively",
        pro: false,
        avatar_rgb: [0x64, 0x8F, 0xCC],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Lively,
        tone: TtsToneFilter::Cheerful,
        language: "Korean",
        accent: TtsAccentFilter::Korean,
        categories: &[TtsVoiceCategory::Korean, TtsVoiceCategory::Chat, TtsVoiceCategory::Anime],
        sapi_rate: 1,
        pitch_ratio: 0.98,
    },
    TextToSpeechVoiceSpec {
        id: "kr_kind_big_sister",
        name: "Kind Big Sister",
        subtitle: "Warm",
        pro: false,
        avatar_rgb: [0xBA, 0x82, 0xA8],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Warm,
        tone: TtsToneFilter::Calm,
        language: "Korean",
        accent: TtsAccentFilter::Korean,
        categories: &[TtsVoiceCategory::Korean, TtsVoiceCategory::Chat],
        sapi_rate: 0,
        pitch_ratio: 1.06,
    },
    TextToSpeechVoiceSpec {
        id: "cn_sugar_velvet",
        name: "Sugar Velvet",
        subtitle: "Cute",
        pro: false,
        avatar_rgb: [0xC9, 0x7A, 0x7E],
        is_mic_icon: true,
        is_commercial: true,
        age: TtsAgeFilter::Teenager,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Cute,
        tone: TtsToneFilter::Sweet,
        language: "Chinese",
        accent: TtsAccentFilter::Chinese,
        categories: &[TtsVoiceCategory::Chinese, TtsVoiceCategory::Commercial],
        sapi_rate: 0,
        pitch_ratio: 1.14,
    },
    TextToSpeechVoiceSpec {
        id: "ru_chill_spirit",
        name: "Chill Spirit",
        subtitle: "Friendly",
        pro: false,
        avatar_rgb: [0x5B, 0x7C, 0x99],
        is_mic_icon: true,
        is_commercial: false,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Friendly,
        tone: TtsToneFilter::Calm,
        language: "Russian",
        accent: TtsAccentFilter::European,
        categories: &[TtsVoiceCategory::Russian, TtsVoiceCategory::Narration],
        sapi_rate: 0,
        pitch_ratio: 0.90,
    },
    TextToSpeechVoiceSpec {
        id: "vn_hoai_my",
        name: "HoaiMy",
        subtitle: "Gentle",
        pro: false,
        avatar_rgb: [0xAA, 0x84, 0x72],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Gentle,
        tone: TtsToneFilter::Sweet,
        language: "Vietnamese",
        accent: TtsAccentFilter::Indonesian,
        categories: &[TtsVoiceCategory::Vietnamese, TtsVoiceCategory::Narration],
        sapi_rate: 0,
        pitch_ratio: 1.08,
    },
    TextToSpeechVoiceSpec {
        id: "th_niwat",
        name: "Niwat",
        subtitle: "Serious",
        pro: false,
        avatar_rgb: [0x4B, 0x67, 0x7F],
        is_mic_icon: true,
        is_commercial: true,
        age: TtsAgeFilter::MiddleAged,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Serious,
        tone: TtsToneFilter::Formal,
        language: "Thai",
        accent: TtsAccentFilter::Indonesian,
        categories: &[TtsVoiceCategory::Thai, TtsVoiceCategory::Narration],
        sapi_rate: 0,
        pitch_ratio: 0.92,
    },
    // --- European / Latin / Narrative / Commercial / Characters ---
    TextToSpeechVoiceSpec {
        id: "pt_zeca",
        name: "Zeca",
        subtitle: "Friendly",
        pro: false,
        avatar_rgb: [0x4F, 0x8D, 0x7C],
        is_mic_icon: true,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Friendly,
        tone: TtsToneFilter::Cheerful,
        language: "Portuguese",
        accent: TtsAccentFilter::Latin,
        categories: &[TtsVoiceCategory::Portuguese, TtsVoiceCategory::Chat],
        sapi_rate: 1,
        pitch_ratio: 0.97,
    },
    TextToSpeechVoiceSpec {
        id: "ar_lone_knight",
        name: "Lone Knight",
        subtitle: "Authoritative",
        pro: false,
        avatar_rgb: [0x6A, 0x5A, 0x7D],
        is_mic_icon: false,
        is_commercial: false,
        age: TtsAgeFilter::MiddleAged,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Authoritative,
        tone: TtsToneFilter::Deep,
        language: "Arabic",
        accent: TtsAccentFilter::European,
        categories: &[TtsVoiceCategory::Arabic, TtsVoiceCategory::Characters],
        sapi_rate: -1,
        pitch_ratio: 0.86,
    },
    TextToSpeechVoiceSpec {
        id: "es_cartman",
        name: "Cartman",
        subtitle: "Funny",
        pro: false,
        avatar_rgb: [0xD1, 0x62, 0x52],
        is_mic_icon: false,
        is_commercial: false,
        age: TtsAgeFilter::Child,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Funny,
        tone: TtsToneFilter::Energetic,
        language: "Spanish",
        accent: TtsAccentFilter::Latin,
        categories: &[TtsVoiceCategory::Spanish, TtsVoiceCategory::Characters, TtsVoiceCategory::Viral],
        sapi_rate: 1,
        pitch_ratio: 1.19,
    },
    TextToSpeechVoiceSpec {
        id: "tr_cute_angel",
        name: "Cute Angel",
        subtitle: "Gentle",
        pro: false,
        avatar_rgb: [0x9F, 0x79, 0xB8],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Teenager,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Gentle,
        tone: TtsToneFilter::Sweet,
        language: "Turkish",
        accent: TtsAccentFilter::European,
        categories: &[TtsVoiceCategory::Turkish, TtsVoiceCategory::Chat],
        sapi_rate: 0,
        pitch_ratio: 1.10,
    },
    TextToSpeechVoiceSpec {
        id: "fr_carole",
        name: "Carole",
        subtitle: "Warm",
        pro: false,
        avatar_rgb: [0x82, 0x8E, 0xB5],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::MiddleAged,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Warm,
        tone: TtsToneFilter::Formal,
        language: "French",
        accent: TtsAccentFilter::European,
        categories: &[TtsVoiceCategory::French, TtsVoiceCategory::Narration],
        sapi_rate: 0,
        pitch_ratio: 1.03,
    },
    TextToSpeechVoiceSpec {
        id: "de_leni",
        name: "Leni",
        subtitle: "Friendly",
        pro: false,
        avatar_rgb: [0x6D, 0x99, 0xA6],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Friendly,
        tone: TtsToneFilter::Calm,
        language: "Deutsch",
        accent: TtsAccentFilter::European,
        categories: &[TtsVoiceCategory::Deutsch, TtsVoiceCategory::Commercial],
        sapi_rate: 0,
        pitch_ratio: 1.05,
    },
    TextToSpeechVoiceSpec {
        id: "ph_sunny_buddy",
        name: "Sunny Buddy",
        subtitle: "Lively",
        pro: false,
        avatar_rgb: [0xD4, 0x9A, 0x4E],
        is_mic_icon: true,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Lively,
        tone: TtsToneFilter::Cheerful,
        language: "Filipino",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::Filipino, TtsVoiceCategory::Chat],
        sapi_rate: 1,
        pitch_ratio: 1.00,
    },
    TextToSpeechVoiceSpec {
        id: "it_lucia",
        name: "Lucia",
        subtitle: "Expressive",
        pro: false,
        avatar_rgb: [0xB3, 0x62, 0x7A],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Expressive,
        tone: TtsToneFilter::Cheerful,
        language: "Italian",
        accent: TtsAccentFilter::European,
        categories: &[TtsVoiceCategory::Italian, TtsVoiceCategory::Commercial],
        sapi_rate: 0,
        pitch_ratio: 1.06,
    },
    TextToSpeechVoiceSpec {
        id: "nl_matthew",
        name: "Matthew",
        subtitle: "Warm",
        pro: false,
        avatar_rgb: [0x50, 0x73, 0x8F],
        is_mic_icon: false,
        is_commercial: true,
        age: TtsAgeFilter::MiddleAged,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Warm,
        tone: TtsToneFilter::Formal,
        language: "Dutch",
        accent: TtsAccentFilter::European,
        categories: &[TtsVoiceCategory::Dutch, TtsVoiceCategory::Narration],
        sapi_rate: 0,
        pitch_ratio: 0.93,
    },
    TextToSpeechVoiceSpec {
        id: "pl_shy_girl",
        name: "Shy Girl",
        subtitle: "Gentle",
        pro: false,
        avatar_rgb: [0xA4, 0x8D, 0xC4],
        is_mic_icon: false,
        is_commercial: false,
        age: TtsAgeFilter::Teenager,
        gender: TtsGenderFilter::Female,
        style: TtsStyleFilter::Gentle,
        tone: TtsToneFilter::Sweet,
        language: "Polish",
        accent: TtsAccentFilter::European,
        categories: &[TtsVoiceCategory::Polish, TtsVoiceCategory::Characters],
        sapi_rate: -1,
        pitch_ratio: 1.11,
    },
    TextToSpeechVoiceSpec {
        id: "ro_quiet_poet",
        name: "Quiet Poet",
        subtitle: "Gentle",
        pro: false,
        avatar_rgb: [0x67, 0x78, 0x8A],
        is_mic_icon: true,
        is_commercial: false,
        age: TtsAgeFilter::MiddleAged,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Gentle,
        tone: TtsToneFilter::Calm,
        language: "Romanian",
        accent: TtsAccentFilter::European,
        categories: &[TtsVoiceCategory::Romanian, TtsVoiceCategory::Narration],
        sapi_rate: -1,
        pitch_ratio: 0.91,
    },
    TextToSpeechVoiceSpec {
        id: "nar_top_dog",
        name: "Top Dog",
        subtitle: "Lively",
        pro: true,
        avatar_rgb: [0x5B, 0x62, 0x70],
        is_mic_icon: true,
        is_commercial: true,
        age: TtsAgeFilter::Youth,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Lively,
        tone: TtsToneFilter::Energetic,
        language: "English",
        accent: TtsAccentFilter::American,
        categories: &[TtsVoiceCategory::Narration, TtsVoiceCategory::New, TtsVoiceCategory::Commercial],
        sapi_rate: 1,
        pitch_ratio: 0.97,
    },
    TextToSpeechVoiceSpec {
        id: "nar_british_male",
        name: "British Male",
        subtitle: "Authoritative",
        pro: true,
        avatar_rgb: [0x3D, 0x56, 0x78],
        is_mic_icon: true,
        is_commercial: true,
        age: TtsAgeFilter::MiddleAged,
        gender: TtsGenderFilter::Male,
        style: TtsStyleFilter::Authoritative,
        tone: TtsToneFilter::Formal,
        language: "English",
        accent: TtsAccentFilter::British,
        categories: &[TtsVoiceCategory::Narration, TtsVoiceCategory::English, TtsVoiceCategory::Premium],
        sapi_rate: 0,
        pitch_ratio: 0.89,
    },
    TextToSpeechVoiceSpec {
        id: "char_court_jester",
        name: "Court Jester",
        subtitle: "Funny",
        pro: true,
        avatar_rgb: [0xC9, 0x7E, 0x45],
        is_mic_icon: false,
        is_commercial: false,
        age: TtsAgeFilter::NonHuman,
        gender: TtsGenderFilter::Other,
        style: TtsStyleFilter::Funny,
        tone: TtsToneFilter::Energetic,
        language: "English",
        accent: TtsAccentFilter::British,
        categories: &[TtsVoiceCategory::Characters, TtsVoiceCategory::Viral],
        sapi_rate: 2,
        pitch_ratio: 1.15,
    },
];

use std::collections::HashSet;

/// Looks up a built-in `Text to speech` voice preset by ID.
#[must_use]
pub fn find_tts_voice(voice_id: &str) -> Option<&'static TextToSpeechVoiceSpec> {
    TEXT_TO_SPEECH_VOICES.iter().find(|v| v.id == voice_id)
}

/// Multi-criteria Filter drawer state for CapCut 10.0 `Text to speech`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TextToSpeechFilter {
    pub commercial: TtsCommercialFilter,
    pub age: TtsAgeFilter,
    pub gender: TtsGenderFilter,
    pub style: TtsStyleFilter,
    pub tone: TtsToneFilter,
    /// `None` means `All` languages.
    pub language: Option<String>,
    pub accent: TtsAccentFilter,
}

impl TextToSpeechFilter {
    /// Returns how many filter dimensions differ from their default (`All`) value.
    #[must_use]
    pub fn active_count(&self) -> usize {
        let mut count = 0;
        if self.commercial != TtsCommercialFilter::All {
            count += 1;
        }
        if self.age != TtsAgeFilter::All {
            count += 1;
        }
        if self.gender != TtsGenderFilter::All {
            count += 1;
        }
        if self.style != TtsStyleFilter::All {
            count += 1;
        }
        if self.tone != TtsToneFilter::All {
            count += 1;
        }
        if self.language.as_ref().is_some_and(|l| l != "All") {
            count += 1;
        }
        if self.accent != TtsAccentFilter::All {
            count += 1;
        }
        count
    }

    /// Resets every filter dimension back to `All`.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Returns true if `voice` satisfies all currently selected Filter drawer constraints.
    #[must_use]
    pub fn matches(&self, voice: &TextToSpeechVoiceSpec) -> bool {
        if self.commercial == TtsCommercialFilter::Commercial && !voice.is_commercial {
            return false;
        }
        if self.age != TtsAgeFilter::All && voice.age != self.age {
            return false;
        }
        if self.gender != TtsGenderFilter::All && voice.gender != self.gender {
            return false;
        }
        if self.style != TtsStyleFilter::All && voice.style != self.style {
            return false;
        }
        if self.tone != TtsToneFilter::All && voice.tone != self.tone {
            return false;
        }
        if let Some(ref lang) = self.language {
            if lang != "All" && !voice.language.eq_ignore_ascii_case(lang) {
                return false;
            }
        }
        if self.accent != TtsAccentFilter::All && voice.accent != self.accent {
            return false;
        }
        true
    }
}

/// Filters `TEXT_TO_SPEECH_VOICES` by category (`Favorites` or category chip), live search query,
/// and the Filter drawer criteria.
#[must_use]
pub fn filter_text_to_speech_voices(
    category: TtsVoiceCategory,
    search_query: &str,
    filter: &TextToSpeechFilter,
    favorites: &HashSet<String>,
) -> Vec<&'static TextToSpeechVoiceSpec> {
    let q = search_query.trim().to_ascii_lowercase();
    TEXT_TO_SPEECH_VOICES
        .iter()
        .filter(|voice| {
            let in_cat = if category == TtsVoiceCategory::Favorites {
                favorites.contains(voice.id)
            } else if q.is_empty() {
                voice.categories.contains(&category)
            } else {
                true
            };
            if !in_cat {
                return false;
            }
            if !q.is_empty() {
                let matches_q = voice.name.to_ascii_lowercase().contains(&q)
                    || voice.subtitle.to_ascii_lowercase().contains(&q)
                    || voice.language.to_ascii_lowercase().contains(&q)
                    || voice.accent.label().to_ascii_lowercase().contains(&q)
                    || voice.style.label().to_ascii_lowercase().contains(&q);
                if !matches_q {
                    return false;
                }
            }
            filter.matches(voice)
        })
        .collect()
}
