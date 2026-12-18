//! CapCut 10.0 `Text > AI avatars` presenter catalog, Frame modes, Background palettes, and custom avatars.

/// Exact 21 category pills captured from CapCut 10.0 `Text > AI avatars` (`ins_056.png`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AiAvatarCategory {
    MyAvatars,
    Trending,
    Marketing,
    Gaming,
    Beauty,
    Stylized,
    Podcast,
    GreenScreen,
    Christmas,
    Walking,
    Learning,
    Female,
    AiGenerated,
    Male,
    Ugc,
    News,
    Sports,
    Professional,
    Healing,
    Health,
    Casual,
}

impl AiAvatarCategory {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::MyAvatars => "My avatars",
            Self::Trending => "Trending",
            Self::Marketing => "Marketing",
            Self::Gaming => "Gaming",
            Self::Beauty => "Beauty",
            Self::Stylized => "Stylized",
            Self::Podcast => "Podcast",
            Self::GreenScreen => "Green Screen",
            Self::Christmas => "Christmas",
            Self::Walking => "Walking",
            Self::Learning => "Learning",
            Self::Female => "Female",
            Self::AiGenerated => "AI-generated",
            Self::Male => "Male",
            Self::Ugc => "UGC",
            Self::News => "News",
            Self::Sports => "Sports",
            Self::Professional => "Professional",
            Self::Healing => "Healing",
            Self::Health => "Health",
            Self::Casual => "Casual",
        }
    }
}

pub const AI_AVATAR_CATEGORIES: [AiAvatarCategory; 21] = [
    AiAvatarCategory::MyAvatars,
    AiAvatarCategory::Trending,
    AiAvatarCategory::Marketing,
    AiAvatarCategory::Gaming,
    AiAvatarCategory::Beauty,
    AiAvatarCategory::Stylized,
    AiAvatarCategory::Podcast,
    AiAvatarCategory::GreenScreen,
    AiAvatarCategory::Christmas,
    AiAvatarCategory::Walking,
    AiAvatarCategory::Learning,
    AiAvatarCategory::Female,
    AiAvatarCategory::AiGenerated,
    AiAvatarCategory::Male,
    AiAvatarCategory::Ugc,
    AiAvatarCategory::News,
    AiAvatarCategory::Sports,
    AiAvatarCategory::Professional,
    AiAvatarCategory::Healing,
    AiAvatarCategory::Health,
    AiAvatarCategory::Casual,
];

/// Exact 4 framing crop modes under `Frame` (`ins_067.png`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AiAvatarFrameMode {
    #[default]
    FullBody,
    HalfBody,
    CloseUp,
    CircleFrame,
}

impl AiAvatarFrameMode {
    pub const ALL: [Self; 4] = [
        Self::FullBody,
        Self::HalfBody,
        Self::CloseUp,
        Self::CircleFrame,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::FullBody => "Full body",
            Self::HalfBody => "Half body",
            Self::CloseUp => "Close-up",
            Self::CircleFrame => "Circle frame",
        }
    }
}

/// Active `Background` selection under `Text > AI avatars` (`ins_074.png`, `ins_082.png`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AiAvatarBackground {
    #[default]
    None,
    SolidColor([u8; 4]),
    PresetImage(String),
    CustomImage(String),
}

/// Swatch palette captured from CapCut 10.0 `AI avatars > Background > Colors` (`ins_074.png`, `ins_075.png`).
pub const AI_AVATAR_BG_COLORS: &[[u8; 3]] = &[
    // Row 1 (after `[⊘]` and `[Spectrum]`)
    [0xFF, 0xFF, 0xFF],
    [0xD2, 0xD2, 0xD2],
    [0x9C, 0x9C, 0x9C],
    [0x6A, 0x6A, 0x6A],
    [0x00, 0x00, 0x00],
    [0xFF, 0xD1, 0xDC],
    // Row 2
    [0xF2, 0x92, 0x86],
    [0xF0, 0x57, 0x52],
    [0xDC, 0x1E, 0x45],
    [0x98, 0x1E, 0x35],
    [0xFB, 0xDC, 0xCC],
    [0xFA, 0xB8, 0x94],
    [0xF6, 0x8C, 0x46],
    [0xEC, 0x6B, 0x0C],
    // Row 3
    [0xA9, 0x3E, 0x36],
    [0xFC, 0xF5, 0xCE],
    [0xF8, 0xEE, 0x8C],
    [0xF2, 0xD3, 0x76],
    [0xE6, 0xAA, 0x0D],
    [0xAC, 0x73, 0x3D],
    [0xF2, 0xCE, 0xE2],
    [0xEB, 0x95, 0xBD],
    // Row 4
    [0xDA, 0x60, 0x9C],
    [0xBF, 0x1E, 0x6C],
    [0x86, 0x26, 0x52],
    [0xE6, 0xE3, 0xFE],
    [0xC0, 0xC6, 0xFC],
    [0x90, 0x94, 0xDF],
    [0x72, 0x57, 0xD4],
    [0x4A, 0x44, 0x7A],
    // Row 5 (blues / teals)
    [0xC8, 0xDE, 0xF8],
    [0x8F, 0xB7, 0xF2],
    [0x44, 0x8F, 0xEE],
    [0x15, 0x77, 0xD1],
    [0x34, 0x4A, 0x7D],
    [0xCB, 0xF6, 0xFC],
    [0x6C, 0xDB, 0xEF],
    [0x23, 0xC4, 0xDF],
    // Row 6
    [0x17, 0x98, 0xB4],
    [0x28, 0x60, 0x78],
    [0xE0, 0xF5, 0xEF],
    [0xA2, 0xD7, 0xC4],
    [0x1C, 0xAD, 0x95],
    [0x0A, 0x8E, 0x75],
    [0x09, 0x66, 0x4D],
    [0xE4, 0xE3, 0xC2],
    // Row 7 (greens / neutrals)
    [0xB5, 0xC6, 0x44],
    [0x8C, 0xA0, 0x20],
    [0x4C, 0x7A, 0x34],
    [0x3F, 0x5C, 0x3A],
    [0xDD, 0xD2, 0xD1],
    [0xB3, 0xA5, 0xA0],
    [0x8E, 0x7C, 0x74],
    [0x66, 0x57, 0x50],
];

/// Studio backdrop image option under `Background > Images` (`ins_082.png`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AiAvatarBgImageSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub wall_rgb: [u8; 3],
    pub accent_rgb: [u8; 3],
    pub floor_rgb: [u8; 3],
}

pub const AI_AVATAR_BG_IMAGES: &[AiAvatarBgImageSpec] = &[
    AiAvatarBgImageSpec {
        id: "bg_white_loft",
        name: "Bright Loft",
        wall_rgb: [0xD6, 0xD3, 0xCD],
        accent_rgb: [0x6A, 0x8A, 0x56],
        floor_rgb: [0xA8, 0x96, 0x80],
    },
    AiAvatarBgImageSpec {
        id: "bg_cozy_lamp",
        name: "Cozy Study",
        wall_rgb: [0x2C, 0x3E, 0x4F],
        accent_rgb: [0xE6, 0x9D, 0x45],
        floor_rgb: [0x59, 0x3A, 0x2B],
    },
    AiAvatarBgImageSpec {
        id: "bg_studio_shelf",
        name: "Studio Shelf",
        wall_rgb: [0xDF, 0xE2, 0xDE],
        accent_rgb: [0x5B, 0x9B, 0x6D],
        floor_rgb: [0xB4, 0xB8, 0xAE],
    },
    AiAvatarBgImageSpec {
        id: "bg_minimal_desk",
        name: "Minimal Desk",
        wall_rgb: [0xD9, 0xD1, 0xCA],
        accent_rgb: [0xB8, 0x68, 0x54],
        floor_rgb: [0x8E, 0x7A, 0x6E],
    },
    AiAvatarBgImageSpec {
        id: "bg_boardroom",
        name: "Boardroom Screen",
        wall_rgb: [0x92, 0x96, 0x9C],
        accent_rgb: [0xF2, 0xF5, 0xF8],
        floor_rgb: [0x4B, 0x4F, 0x55],
    },
    AiAvatarBgImageSpec {
        id: "bg_window_curtain",
        name: "Sunlit Curtain",
        wall_rgb: [0xE5, 0xDF, 0xDB],
        accent_rgb: [0xD8, 0x42, 0x42],
        floor_rgb: [0xA2, 0x94, 0x8E],
    },
    AiAvatarBgImageSpec {
        id: "bg_brick_cafe",
        name: "Brick Cafe",
        wall_rgb: [0x6D, 0x46, 0x39],
        accent_rgb: [0xF2, 0xBD, 0x6B],
        floor_rgb: [0x3F, 0x2A, 0x22],
    },
    AiAvatarBgImageSpec {
        id: "bg_podcast_neon",
        name: "Podcast Studio",
        wall_rgb: [0x23, 0x26, 0x38],
        accent_rgb: [0x00, 0xC8, 0xD8],
        floor_rgb: [0x17, 0x1A, 0x26],
    },
    AiAvatarBgImageSpec {
        id: "bg_bookshelf_office",
        name: "Executive Office",
        wall_rgb: [0x5E, 0x52, 0x48],
        accent_rgb: [0x9A, 0xC0, 0x9E],
        floor_rgb: [0x3D, 0x36, 0x31],
    },
    AiAvatarBgImageSpec {
        id: "bg_palm_terrace",
        name: "Outdoor Terrace",
        wall_rgb: [0x88, 0xAC, 0xC2],
        accent_rgb: [0x4B, 0x8B, 0x5A],
        floor_rgb: [0xB4, 0xA8, 0x98],
    },
    AiAvatarBgImageSpec {
        id: "bg_warm_gallery",
        name: "Warm Gallery",
        wall_rgb: [0xC9, 0xB8, 0xA8],
        accent_rgb: [0xE8, 0x8A, 0x62],
        floor_rgb: [0x82, 0x6D, 0x60],
    },
];

/// Visual portrait scene & studio composition style for CapCut 10.0 AI Avatar thumbnails.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AiAvatarPortraitStyle {
    ParkBraidsHoodie,
    IndoorHijabSage,
    NeonGamingStream,
    DaylightWindowStudio,
    ExecutiveLaptop,
    Academic3D,
    OutdoorWalking,
    ClassicPresenter,
}

impl AiAvatarPortraitStyle {
    pub const ALL: [Self; 8] = [
        Self::ParkBraidsHoodie,
        Self::IndoorHijabSage,
        Self::NeonGamingStream,
        Self::DaylightWindowStudio,
        Self::ExecutiveLaptop,
        Self::Academic3D,
        Self::OutdoorWalking,
        Self::ClassicPresenter,
    ];
}

/// Built-in CapCut 10.0 AI Avatar presenter preset (`ins_001.png`, `ins_004.png`, `sheet_01.png`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AiAvatarPresetSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub bg_rgb: [u8; 3],
    pub skin_rgb: [u8; 3],
    pub hair_rgb: [u8; 3],
    pub outfit_rgb: [u8; 3],
    pub has_glasses: bool,
    pub has_hijab: bool,
    pub is_stylized: bool,
    pub female: bool,
    pub portrait_style: AiAvatarPortraitStyle,
    pub default_voice_id: &'static str,
    pub categories: &'static [AiAvatarCategory],
}

pub const AI_AVATAR_PRESETS: &[AiAvatarPresetSpec] = &[
    AiAvatarPresetSpec {
        id: "amara_lifestyle",
        name: "Amara-Lifestyle-Outdoor",
        bg_rgb: [0x3D, 0x57, 0x42],
        skin_rgb: [0xDC, 0xA8, 0x86],
        hair_rgb: [0x22, 0x20, 0x24],
        outfit_rgb: [0xD8, 0xC6, 0xAC],
        has_glasses: false,
        has_hijab: false,
        is_stylized: false,
        female: true,
        portrait_style: AiAvatarPortraitStyle::ParkBraidsHoodie,
        default_voice_id: "id_icha_pro",
        categories: &[AiAvatarCategory::Trending, AiAvatarCategory::Female, AiAvatarCategory::Ugc, AiAvatarCategory::Casual],
    },
    AiAvatarPresetSpec {
        id: "rania_lifestyle",
        name: "Rania-Lifestyle-Indoor",
        bg_rgb: [0x4B, 0x5A, 0x4E],
        skin_rgb: [0xDF, 0xAF, 0x8C],
        hair_rgb: [0xC9, 0xC4, 0xBE],
        outfit_rgb: [0x82, 0x9C, 0xAA],
        has_glasses: false,
        has_hijab: true,
        is_stylized: false,
        female: true,
        portrait_style: AiAvatarPortraitStyle::IndoorHijabSage,
        default_voice_id: "id_kartika",
        categories: &[AiAvatarCategory::Trending, AiAvatarCategory::Female, AiAvatarCategory::Healing, AiAvatarCategory::Health],
    },
    AiAvatarPresetSpec {
        id: "eric_casual",
        name: "Eric-Sitting",
        bg_rgb: [0x44, 0x5E, 0x3D],
        skin_rgb: [0xC7, 0x92, 0x70],
        hair_rgb: [0x1E, 0x1D, 0x22],
        outfit_rgb: [0x36, 0x55, 0x7A],
        has_glasses: false,
        has_hijab: false,
        is_stylized: false,
        female: false,
        portrait_style: AiAvatarPortraitStyle::ClassicPresenter,
        default_voice_id: "id_hendra",
        categories: &[AiAvatarCategory::Trending, AiAvatarCategory::Male, AiAvatarCategory::Casual],
    },
    AiAvatarPresetSpec {
        id: "leo_student_3d",
        name: "Leo-Student",
        bg_rgb: [0x24, 0x48, 0x46],
        skin_rgb: [0xEF, 0xC3, 0xAA],
        hair_rgb: [0x22, 0x23, 0x29],
        outfit_rgb: [0x2A, 0x46, 0x74],
        has_glasses: true,
        has_hijab: false,
        is_stylized: true,
        female: false,
        portrait_style: AiAvatarPortraitStyle::NeonGamingStream,
        default_voice_id: "adam_narration",
        categories: &[AiAvatarCategory::Trending, AiAvatarCategory::Stylized, AiAvatarCategory::Learning, AiAvatarCategory::AiGenerated, AiAvatarCategory::Male],
    },
    AiAvatarPresetSpec {
        id: "rina_sunglasses",
        name: "Rina-Casual",
        bg_rgb: [0x92, 0x96, 0x9E],
        skin_rgb: [0xDC, 0xA9, 0x88],
        hair_rgb: [0xB3, 0xAC, 0xB8],
        outfit_rgb: [0x2B, 0x2D, 0x34],
        has_glasses: true,
        has_hijab: true,
        is_stylized: false,
        female: true,
        portrait_style: AiAvatarPortraitStyle::DaylightWindowStudio,
        default_voice_id: "bright_lady",
        categories: &[AiAvatarCategory::Trending, AiAvatarCategory::Female, AiAvatarCategory::Walking, AiAvatarCategory::Casual],
    },
    AiAvatarPresetSpec {
        id: "arif_office_laptop",
        name: "Arif-Office-Laptop",
        bg_rgb: [0x88, 0x8D, 0x94],
        skin_rgb: [0xD9, 0xA7, 0x84],
        hair_rgb: [0x24, 0x22, 0x26],
        outfit_rgb: [0x3D, 0x46, 0x52],
        has_glasses: false,
        has_hijab: false,
        is_stylized: false,
        female: false,
        portrait_style: AiAvatarPortraitStyle::ExecutiveLaptop,
        default_voice_id: "id_ervan",
        categories: &[AiAvatarCategory::Marketing, AiAvatarCategory::Professional, AiAvatarCategory::Male, AiAvatarCategory::Podcast],
    },
    AiAvatarPresetSpec {
        id: "budi_garuda",
        name: "Budi-Garuda",
        bg_rgb: [0x6D, 0x5A, 0x4A],
        skin_rgb: [0xCE, 0x9B, 0x7A],
        hair_rgb: [0x1F, 0x1E, 0x24],
        outfit_rgb: [0xC9, 0x43, 0x43],
        has_glasses: false,
        has_hijab: false,
        is_stylized: false,
        female: false,
        portrait_style: AiAvatarPortraitStyle::OutdoorWalking,
        default_voice_id: "id_rizki",
        categories: &[AiAvatarCategory::Marketing, AiAvatarCategory::Sports, AiAvatarCategory::GreenScreen, AiAvatarCategory::Male],
    },
    AiAvatarPresetSpec {
        id: "hana_studio",
        name: "Hana-Studio",
        bg_rgb: [0xC4, 0xB8, 0xAB],
        skin_rgb: [0xEF, 0xC8, 0xB4],
        hair_rgb: [0x35, 0x28, 0x25],
        outfit_rgb: [0xDF, 0xDF, 0xE4],
        has_glasses: false,
        has_hijab: false,
        is_stylized: false,
        female: true,
        portrait_style: AiAvatarPortraitStyle::DaylightWindowStudio,
        default_voice_id: "quiet_girl",
        categories: &[AiAvatarCategory::Marketing, AiAvatarCategory::Beauty, AiAvatarCategory::News, AiAvatarCategory::Female, AiAvatarCategory::Professional],
    },
    AiAvatarPresetSpec {
        id: "james_gaming",
        name: "James-Game-Stream",
        bg_rgb: [0x66, 0x2F, 0x62],
        skin_rgb: [0xE6, 0xB6, 0x9B],
        hair_rgb: [0x38, 0x28, 0x22],
        outfit_rgb: [0x26, 0x5A, 0x9B],
        has_glasses: true,
        has_hijab: false,
        is_stylized: false,
        female: false,
        portrait_style: AiAvatarPortraitStyle::NeonGamingStream,
        default_voice_id: "hype_leader",
        categories: &[AiAvatarCategory::Gaming, AiAvatarCategory::Male, AiAvatarCategory::AiGenerated],
    },
    AiAvatarPresetSpec {
        id: "anya_gaming",
        name: "Anya-Game-Stream",
        bg_rgb: [0x45, 0x35, 0x6E],
        skin_rgb: [0xEF, 0xC7, 0xB4],
        hair_rgb: [0x8A, 0x3E, 0x82],
        outfit_rgb: [0x2E, 0x2B, 0x3C],
        has_glasses: false,
        has_hijab: false,
        is_stylized: true,
        female: true,
        portrait_style: AiAvatarPortraitStyle::Academic3D,
        default_voice_id: "jp_kawaii_vocalist",
        categories: &[AiAvatarCategory::Gaming, AiAvatarCategory::Female, AiAvatarCategory::Stylized, AiAvatarCategory::Christmas],
    },
    AiAvatarPresetSpec {
        id: "brooks_gaming",
        name: "Brooks-Game-Stream",
        bg_rgb: [0x2D, 0x4E, 0x62],
        skin_rgb: [0xC9, 0x93, 0x71],
        hair_rgb: [0x22, 0x20, 0x24],
        outfit_rgb: [0x2C, 0x7A, 0x82],
        has_glasses: false,
        has_hijab: false,
        is_stylized: false,
        female: false,
        portrait_style: AiAvatarPortraitStyle::NeonGamingStream,
        default_voice_id: "cool_dude",
        categories: &[AiAvatarCategory::Gaming, AiAvatarCategory::Male, AiAvatarCategory::Podcast],
    },
    AiAvatarPresetSpec {
        id: "emilia_bedroom",
        name: "Emilia in a bedroom",
        bg_rgb: [0xCD, 0xC5, 0xBC],
        skin_rgb: [0xEC, 0xC0, 0xA8],
        hair_rgb: [0x34, 0x25, 0x22],
        outfit_rgb: [0x45, 0x6B, 0x8E],
        has_glasses: false,
        has_hijab: false,
        is_stylized: false,
        female: true,
        portrait_style: AiAvatarPortraitStyle::DaylightWindowStudio,
        default_voice_id: "cozy_whisperer",
        categories: &[AiAvatarCategory::Casual, AiAvatarCategory::Healing, AiAvatarCategory::Female, AiAvatarCategory::Ugc],
    },
    AiAvatarPresetSpec {
        id: "anthony_car",
        name: "Anthony in a car",
        bg_rgb: [0x2D, 0x52, 0x4B],
        skin_rgb: [0xDE, 0xAE, 0x90],
        hair_rgb: [0x2B, 0x25, 0x24],
        outfit_rgb: [0x38, 0x3A, 0x40],
        has_glasses: false,
        has_hijab: false,
        is_stylized: false,
        female: false,
        portrait_style: AiAvatarPortraitStyle::OutdoorWalking,
        default_voice_id: "tired_guy",
        categories: &[AiAvatarCategory::Casual, AiAvatarCategory::Male, AiAvatarCategory::Walking],
    },
    AiAvatarPresetSpec {
        id: "devon_podcast",
        name: "Devon-Podcast",
        bg_rgb: [0x5B, 0x46, 0x38],
        skin_rgb: [0xC2, 0x8B, 0x6A],
        hair_rgb: [0x1C, 0x1B, 0x20],
        outfit_rgb: [0x3A, 0x3A, 0x42],
        has_glasses: true,
        has_hijab: false,
        is_stylized: false,
        female: false,
        portrait_style: AiAvatarPortraitStyle::ExecutiveLaptop,
        default_voice_id: "nar_top_dog",
        categories: &[AiAvatarCategory::Podcast, AiAvatarCategory::Professional, AiAvatarCategory::Learning, AiAvatarCategory::News],
    },
];

/// Source origin for user-created custom AI avatars (`My avatars > Create`, `ins_023.png`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomAiAvatarSource {
    Video,
    Photo,
}

/// User-created AI avatar stored under `My avatars`.
#[derive(Debug, Clone, PartialEq)]
pub struct CustomAiAvatar {
    pub id: String,
    pub name: String,
    pub source: CustomAiAvatarSource,
    pub source_path: String,
    pub created_label: String,
}

/// Looks up a built-in AI Avatar preset by ID.
#[must_use]
pub fn find_ai_avatar(avatar_id: &str) -> Option<&'static AiAvatarPresetSpec> {
    AI_AVATAR_PRESETS.iter().find(|a| a.id == avatar_id)
}

/// Looks up a built-in AI Avatar studio background image by ID.
#[must_use]
pub fn find_ai_avatar_bg_image(img_id: &str) -> Option<&'static AiAvatarBgImageSpec> {
    AI_AVATAR_BG_IMAGES.iter().find(|b| b.id == img_id)
}

/// Filters built-in `AI_AVATAR_PRESETS` matching `category` (`MyAvatars` renders custom avatars instead).
#[must_use]
pub fn filter_ai_avatars_by_category(category: AiAvatarCategory) -> Vec<&'static AiAvatarPresetSpec> {
    if category == AiAvatarCategory::MyAvatars {
        return Vec::new();
    }
    AI_AVATAR_PRESETS
        .iter()
        .filter(|preset| preset.categories.contains(&category))
        .collect()
}

/// Lookbook pose/outfit preset for CapCut 10.0 `AI avatar > Fashion model`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FashionModelSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub pose: &'static str,
    pub backdrop_rgb: [u8; 3],
    pub outfit_rgb: [u8; 3],
}

pub const FASHION_MODEL_PRESETS: &[FashionModelSpec] = &[
    FashionModelSpec {
        id: "fm_runway_minimal",
        name: "Runway Minimal",
        pose: "Editorial Walk",
        backdrop_rgb: [0x2C, 0x2E, 0x36],
        outfit_rgb: [0xE6, 0xE2, 0xDA],
    },
    FashionModelSpec {
        id: "fm_streetwear",
        name: "Urban Streetwear",
        pose: "3/4 Turn",
        backdrop_rgb: [0x42, 0x48, 0x54],
        outfit_rgb: [0x38, 0xB6, 0xC4],
    },
    FashionModelSpec {
        id: "fm_studio_blazer",
        name: "Studio Blazer",
        pose: "Seated Lookbook",
        backdrop_rgb: [0x6A, 0x5C, 0x52],
        outfit_rgb: [0x2A, 0x2D, 0x34],
    },
    FashionModelSpec {
        id: "fm_casual_resort",
        name: "Resort Linen",
        pose: "Sunlit Stroll",
        backdrop_rgb: [0x7C, 0x9C, 0xAE],
        outfit_rgb: [0xF2, 0xE4, 0xCE],
    },
];

/// Looks up a `Fashion model` preset by unique ID.
#[must_use]
pub fn find_fashion_model(id: &str) -> Option<&'static FashionModelSpec> {
    FASHION_MODEL_PRESETS.iter().find(|p| p.id == id)
}

/// Target language option for CapCut 10.0 `AI avatar > Video translator`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VideoTranslateLangSpec {
    pub code: &'static str,
    pub label: &'static str,
    pub sample_greeting: &'static str,
}

pub const VIDEO_TRANSLATE_LANGS: &[VideoTranslateLangSpec] = &[
    VideoTranslateLangSpec {
        code: "id",
        label: "Indonesian",
        sample_greeting: "Halo semuanya, selamat datang!",
    },
    VideoTranslateLangSpec {
        code: "en",
        label: "English",
        sample_greeting: "Hello everyone, welcome back!",
    },
    VideoTranslateLangSpec {
        code: "ja",
        label: "Japanese",
        sample_greeting: "皆さん、こんにちは！",
    },
    VideoTranslateLangSpec {
        code: "ko",
        label: "Korean",
        sample_greeting: "안녕하세요 여러분!",
    },
    VideoTranslateLangSpec {
        code: "es",
        label: "Spanish",
        sample_greeting: "¡Hola a todos, bienvenidos!",
    },
    VideoTranslateLangSpec {
        code: "zh",
        label: "Mandarin",
        sample_greeting: "大家好，欢迎观看！",
    },
    VideoTranslateLangSpec {
        code: "fr",
        label: "French",
        sample_greeting: "Bonjour à tous, bienvenue !",
    },
    VideoTranslateLangSpec {
        code: "de",
        label: "German",
        sample_greeting: "Hallo zusammen, willkommen!",
    },
];

/// Looks up a `Video translator` language target by ISO `code`.
#[must_use]
pub fn find_translate_lang(code: &str) -> Option<&'static VideoTranslateLangSpec> {
    VIDEO_TRANSLATE_LANGS.iter().find(|l| l.code == code)
}

/// Staging preset for CapCut 10.0 `AI avatar > AI dialogue scene`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DialogueSceneStyleSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub turn_duration_ms: u32,
}

pub const DIALOGUE_SCENE_STYLES: &[DialogueSceneStyleSpec] = &[
    DialogueSceneStyleSpec {
        id: "dlg_podcast",
        label: "Podcast Interview",
        turn_duration_ms: 2800,
    },
    DialogueSceneStyleSpec {
        id: "dlg_debate",
        label: "Product Showcase Q&A",
        turn_duration_ms: 2400,
    },
    DialogueSceneStyleSpec {
        id: "dlg_news",
        label: "Co-Anchor News Desk",
        turn_duration_ms: 3000,
    },
    DialogueSceneStyleSpec {
        id: "dlg_tutorial",
        label: "Friendly Tutorial Duo",
        turn_duration_ms: 2600,
    },
];

/// Looks up a dialogue scene preset by ID.
#[must_use]
pub fn find_dialogue_scene_style(id: &str) -> Option<&'static DialogueSceneStyleSpec> {
    DIALOGUE_SCENE_STYLES.iter().find(|s| s.id == id)
}
