//! CapCut 10.0 `Stickers` tab domain catalogs (`Stickers`, `Shapes`, `GIPHY`),
//! `AI generated` sticker styles/showcase prompts, and history DTOs.

use capcut_core::editor::StickerTreeChild;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StickerCatalogKind {
    Sticker,
    Shape,
    Giphy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StickerShapeKind {
    Square,
    Circle,
    Triangle,
    Parallelogram,
    Trapezoid,
    Line,
    Arrow,
    AnchorBox,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StickerVisualMotif {
    EqualizerBars,
    HeartSparkle,
    GiftRibbon,
    CherryBlossom,
    NeonSubscribe,
    ShopNowTag,
    EmojiChef,
    Snowflake,
    SantaHat,
    CandleGlow,
    AnimalPuppy,
    AnimalCat,
    PixelCandy,
    WeatherSun,
    WeatherCloud,
    MusicNote,
    SpeechBubble,
    FilmFrame,
    PanahArrow,
    CupcakeCherry,
    SmpteColorBars,
    CatHeartHands,
    RedCalloutLoop,
    ScribbleHeart,
    PandaWave,
    SparkleFrame,
    ShapeOutline(StickerShapeKind),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StickerItemSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub keywords: &'static str,
    pub kind: StickerCatalogKind,
    pub categories: &'static [StickerTreeChild],
    pub pro: bool,
    pub commercial_free: bool,
    pub bg_rgb: [u8; 3],
    pub accent_rgb: [u8; 3],
    pub motif: StickerVisualMotif,
    pub default_duration_secs: f64,
}

pub const STICKER_CATALOG: &[StickerItemSpec] = &[
    StickerItemSpec {
        id: "stk_equalizer_bars",
        title: "Beat Equalizer",
        keywords: "music audio equalizer bars trending",
        kind: StickerCatalogKind::Sticker,
        categories: &[
            StickerTreeChild::StickersTrending,
            StickerTreeChild::StickersMusicFestival,
            StickerTreeChild::StickersVibes,
        ],
        pro: true,
        commercial_free: false,
        bg_rgb: [42, 42, 48],
        accent_rgb: [236, 236, 244],
        motif: StickerVisualMotif::EqualizerBars,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_cute_hamster",
        title: "Heart Paws",
        keywords: "cute meme animal paws trending",
        kind: StickerCatalogKind::Sticker,
        categories: &[
            StickerTreeChild::StickersTrending,
            StickerTreeChild::StickersAnimalMeme,
            StickerTreeChild::StickersButterbear,
        ],
        pro: true,
        commercial_free: true,
        bg_rgb: [52, 44, 58],
        accent_rgb: [248, 168, 198],
        motif: StickerVisualMotif::AnimalPuppy,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_surprise_cat",
        title: "Surprised Cat",
        keywords: "cat meme funny animal trending",
        kind: StickerCatalogKind::Sticker,
        categories: &[
            StickerTreeChild::StickersTrending,
            StickerTreeChild::StickersAnimalMeme,
            StickerTreeChild::StickersMaltese,
        ],
        pro: true,
        commercial_free: true,
        bg_rgb: [58, 48, 42],
        accent_rgb: [244, 186, 134],
        motif: StickerVisualMotif::AnimalCat,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_red_gift_box",
        title: "Red Gift Box",
        keywords: "gift present box ribbon birthday christmas sale",
        kind: StickerCatalogKind::Sticker,
        categories: &[
            StickerTreeChild::StickersTrending,
            StickerTreeChild::StickersChristmas,
            StickerTreeChild::StickersBirthday,
            StickerTreeChild::StickersSale,
        ],
        pro: false,
        commercial_free: true,
        bg_rgb: [64, 34, 36],
        accent_rgb: [242, 68, 72],
        motif: StickerVisualMotif::GiftRibbon,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_pink_blossom",
        title: "Pink Blossom",
        keywords: "flower blossom pink summer love trending",
        kind: StickerCatalogKind::Sticker,
        categories: &[
            StickerTreeChild::StickersTrending,
            StickerTreeChild::StickersSummer,
            StickerTreeChild::StickersVisionBoard,
        ],
        pro: false,
        commercial_free: true,
        bg_rgb: [58, 42, 52],
        accent_rgb: [248, 152, 194],
        motif: StickerVisualMotif::CherryBlossom,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_chef_kiss",
        title: "Chef Kiss Emoji",
        keywords: "emoji kiss food hits trending",
        kind: StickerCatalogKind::Sticker,
        categories: &[
            StickerTreeChild::StickersTrending,
            StickerTreeChild::StickersEmoji,
            StickerTreeChild::StickersHits,
            StickerTreeChild::StickersFood,
        ],
        pro: false,
        commercial_free: true,
        bg_rgb: [56, 52, 34],
        accent_rgb: [250, 206, 58],
        motif: StickerVisualMotif::EmojiChef,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_panah_neon_arrow",
        title: "Panah Neon Arrow",
        keywords: "panah arrow pointer direction classic icons symbol bookmark",
        kind: StickerCatalogKind::Sticker,
        categories: &[
            StickerTreeChild::StickersTrending,
            StickerTreeChild::StickersIcons,
            StickerTreeChild::StickersSymbol,
            StickerTreeChild::StickersClassic,
            StickerTreeChild::StickersBookmark,
        ],
        pro: false,
        commercial_free: true,
        bg_rgb: [36, 52, 58],
        accent_rgb: [0, 224, 232],
        motif: StickerVisualMotif::PanahArrow,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_santa_ribbon",
        title: "Festive Ribbon Bow",
        keywords: "christmas bow ribbon holiday gift",
        kind: StickerCatalogKind::Sticker,
        categories: &[StickerTreeChild::StickersChristmas, StickerTreeChild::StickersRibbon],
        pro: true,
        commercial_free: false,
        bg_rgb: [58, 36, 54],
        accent_rgb: [232, 86, 176],
        motif: StickerVisualMotif::GiftRibbon,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_santa_hat",
        title: "Cozy Santa Hat",
        keywords: "christmas hat holiday coverup",
        kind: StickerCatalogKind::Sticker,
        categories: &[StickerTreeChild::StickersChristmas, StickerTreeChild::StickersCoverUps],
        pro: true,
        commercial_free: false,
        bg_rgb: [54, 38, 42],
        accent_rgb: [234, 92, 108],
        motif: StickerVisualMotif::SantaHat,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_festive_candle",
        title: "Warm Holiday Candle",
        keywords: "christmas candle light birthday",
        kind: StickerCatalogKind::Sticker,
        categories: &[StickerTreeChild::StickersChristmas, StickerTreeChild::StickersBirthday],
        pro: true,
        commercial_free: true,
        bg_rgb: [44, 52, 42],
        accent_rgb: [248, 198, 72],
        motif: StickerVisualMotif::CandleGlow,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_gold_snowflake",
        title: "Gold Snowflake",
        keywords: "christmas snow ice weather winter",
        kind: StickerCatalogKind::Sticker,
        categories: &[StickerTreeChild::StickersChristmas, StickerTreeChild::StickersWeather],
        pro: true,
        commercial_free: true,
        bg_rgb: [40, 48, 56],
        accent_rgb: [238, 212, 112],
        motif: StickerVisualMotif::Snowflake,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_shop_now_tag",
        title: "Shop Now",
        keywords: "shop now sale marketing new badge button",
        kind: StickerCatalogKind::Sticker,
        categories: &[
            StickerTreeChild::StickersNew,
            StickerTreeChild::StickersSale,
            StickerTreeChild::StickersBubble,
        ],
        pro: true,
        commercial_free: true,
        bg_rgb: [58, 34, 38],
        accent_rgb: [232, 48, 66],
        motif: StickerVisualMotif::ShopNowTag,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_subscribe_pill",
        title: "Subscribe Button",
        keywords: "subscribe youtube new social icons frame",
        kind: StickerCatalogKind::Sticker,
        categories: &[
            StickerTreeChild::StickersNew,
            StickerTreeChild::StickersHits,
            StickerTreeChild::StickersScroll,
        ],
        pro: true,
        commercial_free: true,
        bg_rgb: [48, 42, 46],
        accent_rgb: [238, 54, 54],
        motif: StickerVisualMotif::NeonSubscribe,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_heart_tap",
        title: "Beating Love Heart",
        keywords: "love heart click tap romance",
        kind: StickerCatalogKind::Sticker,
        categories: &[
            StickerTreeChild::StickersLove,
            StickerTreeChild::StickersNew,
            StickerTreeChild::StickersBDuck,
        ],
        pro: false,
        commercial_free: true,
        bg_rgb: [60, 36, 46],
        accent_rgb: [248, 76, 134],
        motif: StickerVisualMotif::HeartSparkle,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_golden_retriever",
        title: "Festive Puppy",
        keywords: "dog animal puppy christmas",
        kind: StickerCatalogKind::Sticker,
        categories: &[StickerTreeChild::StickersAnimal, StickerTreeChild::StickersMaltese],
        pro: true,
        commercial_free: true,
        bg_rgb: [54, 46, 38],
        accent_rgb: [232, 174, 88],
        motif: StickerVisualMotif::AnimalPuppy,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_pixel_candy_cane",
        title: "Pixel Candy Cane",
        keywords: "pixel retro gaming candy robot alphabet",
        kind: StickerCatalogKind::Sticker,
        categories: &[
            StickerTreeChild::StickersPixelatedStyle,
            StickerTreeChild::StickersGaming,
            StickerTreeChild::StickersRobot,
            StickerTreeChild::StickersAlphabet,
        ],
        pro: true,
        commercial_free: true,
        bg_rgb: [52, 38, 44],
        accent_rgb: [244, 78, 86],
        motif: StickerVisualMotif::PixelCandy,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_sunny_shades",
        title: "Cool Sun",
        keywords: "sun weather summer happy soccer",
        kind: StickerCatalogKind::Sticker,
        categories: &[
            StickerTreeChild::StickersWeather,
            StickerTreeChild::StickersSummer,
            StickerTreeChild::StickersSoccer,
        ],
        pro: false,
        commercial_free: true,
        bg_rgb: [56, 50, 34],
        accent_rgb: [252, 204, 48],
        motif: StickerVisualMotif::WeatherSun,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "stk_fluffy_cloud",
        title: "Fluffy Cloud",
        keywords: "cloud weather memo frame",
        kind: StickerCatalogKind::Sticker,
        categories: &[
            StickerTreeChild::StickersWeather,
            StickerTreeChild::StickersMemo,
            StickerTreeChild::StickersFrame,
        ],
        pro: true,
        commercial_free: true,
        bg_rgb: [38, 48, 60],
        accent_rgb: [132, 198, 246],
        motif: StickerVisualMotif::WeatherCloud,
        default_duration_secs: 3.0,
    },
];

pub const SHAPE_CATALOG: &[StickerItemSpec] = &[
    StickerItemSpec {
        id: "shp_square",
        title: "Square",
        keywords: "square box rectangle shape",
        kind: StickerCatalogKind::Shape,
        categories: &[],
        pro: false,
        commercial_free: true,
        bg_rgb: [54, 54, 58],
        accent_rgb: [240, 240, 244],
        motif: StickerVisualMotif::ShapeOutline(StickerShapeKind::Square),
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "shp_circle",
        title: "Circle",
        keywords: "circle ring round shape",
        kind: StickerCatalogKind::Shape,
        categories: &[],
        pro: false,
        commercial_free: true,
        bg_rgb: [54, 54, 58],
        accent_rgb: [240, 240, 244],
        motif: StickerVisualMotif::ShapeOutline(StickerShapeKind::Circle),
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "shp_triangle",
        title: "Triangle",
        keywords: "triangle polygon shape",
        kind: StickerCatalogKind::Shape,
        categories: &[],
        pro: false,
        commercial_free: true,
        bg_rgb: [54, 54, 58],
        accent_rgb: [240, 240, 244],
        motif: StickerVisualMotif::ShapeOutline(StickerShapeKind::Triangle),
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "shp_parallelogram",
        title: "Parallelogram",
        keywords: "parallelogram skew shape",
        kind: StickerCatalogKind::Shape,
        categories: &[],
        pro: false,
        commercial_free: true,
        bg_rgb: [54, 54, 58],
        accent_rgb: [240, 240, 244],
        motif: StickerVisualMotif::ShapeOutline(StickerShapeKind::Parallelogram),
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "shp_trapezoid",
        title: "Trapezoid",
        keywords: "trapezoid polygon shape",
        kind: StickerCatalogKind::Shape,
        categories: &[],
        pro: false,
        commercial_free: true,
        bg_rgb: [54, 54, 58],
        accent_rgb: [240, 240, 244],
        motif: StickerVisualMotif::ShapeOutline(StickerShapeKind::Trapezoid),
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "shp_line",
        title: "Line",
        keywords: "line divider rule shape",
        kind: StickerCatalogKind::Shape,
        categories: &[],
        pro: false,
        commercial_free: true,
        bg_rgb: [54, 54, 58],
        accent_rgb: [240, 240, 244],
        motif: StickerVisualMotif::ShapeOutline(StickerShapeKind::Line),
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "shp_arrow",
        title: "Arrow",
        keywords: "arrow panah pointer direction shape",
        kind: StickerCatalogKind::Shape,
        categories: &[],
        pro: false,
        commercial_free: true,
        bg_rgb: [54, 54, 58],
        accent_rgb: [240, 240, 244],
        motif: StickerVisualMotif::ShapeOutline(StickerShapeKind::Arrow),
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "shp_pen_frame",
        title: "Frame Box",
        keywords: "frame anchor pen mask shape",
        kind: StickerCatalogKind::Shape,
        categories: &[],
        pro: false,
        commercial_free: true,
        bg_rgb: [54, 54, 58],
        accent_rgb: [240, 240, 244],
        motif: StickerVisualMotif::ShapeOutline(StickerShapeKind::AnchorBox),
        default_duration_secs: 3.0,
    },
];

pub const GIPHY_CATALOG: &[StickerItemSpec] = &[
    StickerItemSpec {
        id: "gph_applause_clap",
        title: "Applause Clap",
        keywords: "clap reaction giphy gif applause",
        kind: StickerCatalogKind::Giphy,
        categories: &[StickerTreeChild::GiphyGifs],
        pro: false,
        commercial_free: true,
        bg_rgb: [46, 50, 62],
        accent_rgb: [232, 186, 98],
        motif: StickerVisualMotif::FilmFrame,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "gph_santa_dance",
        title: "Holiday Shake",
        keywords: "santa dance christmas giphy gif",
        kind: StickerCatalogKind::Giphy,
        categories: &[StickerTreeChild::GiphyGifs],
        pro: false,
        commercial_free: true,
        bg_rgb: [64, 38, 40],
        accent_rgb: [242, 74, 74],
        motif: StickerVisualMotif::GiftRibbon,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "gph_doggo_stare",
        title: "Dachshund Stare",
        keywords: "dog animal puppy giphy gif",
        kind: StickerCatalogKind::Giphy,
        categories: &[StickerTreeChild::GiphyGifs],
        pro: false,
        commercial_free: true,
        bg_rgb: [58, 48, 38],
        accent_rgb: [212, 154, 92],
        motif: StickerVisualMotif::AnimalPuppy,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "gph_suit_monkey",
        title: "Busy Monkey",
        keywords: "monkey suit reaction giphy gif",
        kind: StickerCatalogKind::Giphy,
        categories: &[StickerTreeChild::GiphyGifs],
        pro: false,
        commercial_free: true,
        bg_rgb: [44, 54, 58],
        accent_rgb: [128, 212, 224],
        motif: StickerVisualMotif::SpeechBubble,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "gph_stk_red_heart",
        title: "Pulse Heart Sticker",
        keywords: "heart red love giphy sticker",
        kind: StickerCatalogKind::Giphy,
        categories: &[StickerTreeChild::GiphyStickers],
        pro: false,
        commercial_free: true,
        bg_rgb: [64, 38, 46],
        accent_rgb: [238, 44, 62],
        motif: StickerVisualMotif::HeartSparkle,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "gph_stk_thank_you",
        title: "Thank You Badge",
        keywords: "thank you outro giphy sticker",
        kind: StickerCatalogKind::Giphy,
        categories: &[StickerTreeChild::GiphyStickers],
        pro: false,
        commercial_free: true,
        bg_rgb: [48, 46, 56],
        accent_rgb: [242, 224, 96],
        motif: StickerVisualMotif::SpeechBubble,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "gph_stk_pink_bow",
        title: "Pastel Pink Bow",
        keywords: "bow cute pink ribbon giphy sticker",
        kind: StickerCatalogKind::Giphy,
        categories: &[StickerTreeChild::GiphyStickers],
        pro: false,
        commercial_free: true,
        bg_rgb: [62, 46, 56],
        accent_rgb: [246, 152, 186],
        motif: StickerVisualMotif::MusicNote,
        default_duration_secs: 3.0,
    },
    StickerItemSpec {
        id: "gph_stk_red_arrow",
        title: "Curved Red Arrow",
        keywords: "panah arrow red pointer giphy sticker",
        kind: StickerCatalogKind::Giphy,
        categories: &[StickerTreeChild::GiphyStickers],
        pro: false,
        commercial_free: true,
        bg_rgb: [58, 40, 40],
        accent_rgb: [242, 46, 46],
        motif: StickerVisualMotif::PanahArrow,
        default_duration_secs: 3.0,
    },
];

#[must_use]
pub fn find_sticker_item(id: &str) -> Option<&'static StickerItemSpec> {
    STICKER_CATALOG
        .iter()
        .chain(SHAPE_CATALOG.iter())
        .chain(GIPHY_CATALOG.iter())
        .find(|s| s.id == id)
}

#[must_use]
pub fn filter_sticker_catalog(
    kind: StickerCatalogKind,
    category: Option<StickerTreeChild>,
    query: &str,
    commercial_only: bool,
) -> Vec<&'static StickerItemSpec> {
    let q = query.trim().to_ascii_lowercase();
    let list = match kind {
        StickerCatalogKind::Sticker => STICKER_CATALOG,
        StickerCatalogKind::Shape => SHAPE_CATALOG,
        StickerCatalogKind::Giphy => GIPHY_CATALOG,
    };
    let mut matches: Vec<&'static StickerItemSpec> = list
        .iter()
        .filter(|s| {
            let cat_ok = if !q.is_empty() && kind == StickerCatalogKind::Sticker {
                true
            } else {
                category.is_none_or(|c| s.categories.contains(&c))
            };
            let com_ok = !commercial_only || s.commercial_free;
            let q_ok = q.is_empty()
                || s.title.to_ascii_lowercase().contains(&q)
                || s.keywords.to_ascii_lowercase().contains(&q);
            cat_ok && com_ok && q_ok
        })
        .collect();
    if matches.is_empty() && q.is_empty() && category.is_some() {
        matches = list
            .iter()
            .filter(|s| !commercial_only || s.commercial_free)
            .take(6)
            .collect();
    }
    matches
}

/// CapCut 10.0 `Stickers > AI generated > Adjust` style presets (`f_012.png`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AiStickerStyle {
    #[default]
    Cartoon3D,
    FlatVector,
    PixelArt,
    NeonGlow,
}

impl AiStickerStyle {
    pub const ALL: [Self; 4] = [Self::Cartoon3D, Self::FlatVector, Self::PixelArt, Self::NeonGlow];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Cartoon3D => "3D Cartoon",
            Self::FlatVector => "Flat Vector",
            Self::PixelArt => "Pixel Art",
            Self::NeonGlow => "Neon Glow",
        }
    }

    #[must_use]
    pub const fn accent_rgb(self) -> [u8; 3] {
        match self {
            Self::Cartoon3D => [246, 128, 168],
            Self::FlatVector => [72, 208, 224],
            Self::PixelArt => [164, 124, 248],
            Self::NeonGlow => [0, 232, 224],
        }
    }
}

pub const AI_STICKER_SHOWCASE_PROMPTS: &[&str] = &[
    "a cupcake with a cherry on top",
    "cute retro boombox with floating neon music notes",
    "pixel art golden trophy with sparkles",
    "minimalist white hand-drawn curved arrow",
];

#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedStickerEntry {
    pub id: String,
    pub prompt: String,
    pub title: String,
    pub style: AiStickerStyle,
    pub png_path: String,
    pub created_label: String,
}
