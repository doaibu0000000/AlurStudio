//! CapCut 10.0 `Templates` tab domain catalog (`For you` through `Anime`),
//! covering orientation (`Portrait` / `Landscape`), clip slot counts, duration ranges,
//! Featured badges, and visual template composition styles.

use capcut_core::editor::{
    TemplateClipsFilter, TemplateDurationFilter, TemplateOrientationFilter, TemplateTreeChild,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateAspectOrientation {
    Portrait,
    Landscape,
}

impl TemplateAspectOrientation {
    #[must_use]
    pub const fn matches_filter(self, filter: TemplateOrientationFilter) -> bool {
        match filter {
            TemplateOrientationFilter::All => true,
            TemplateOrientationFilter::Landscape => matches!(self, Self::Landscape),
            TemplateOrientationFilter::Portrait => matches!(self, Self::Portrait),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateVisualStyle {
    TransitSplitThree,
    SplitHipHopCats,
    EpicTransition,
    CuteBeat,
    PolaroidCollage,
    SeedanceMotion,
    UrbanBeat,
    RetroCinema,
    VelocitySync,
    DailyVlog,
}

#[derive(Debug, Clone, Copy)]
pub struct TemplateItemSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub overlay_text: &'static str,
    pub keywords: &'static str,
    pub categories: &'static [TemplateTreeChild],
    pub featured: bool,
    pub pro: bool,
    pub orientation: TemplateAspectOrientation,
    pub clip_count: u16,
    pub duration_secs: f32,
    pub bg_rgb: [u8; 3],
    pub accent_rgb: [u8; 3],
    pub style: TemplateVisualStyle,
}

impl TemplateItemSpec {
    #[must_use]
    pub fn matches_filters(
        &self,
        category: Option<TemplateTreeChild>,
        query: &str,
        orientation: TemplateOrientationFilter,
        clips: TemplateClipsFilter,
        duration: TemplateDurationFilter,
    ) -> bool {
        if let Some(cat) = category {
            if !self.categories.contains(&cat) {
                return false;
            }
        }
        if !self.orientation.matches_filter(orientation)
            || !clips.matches_clip_count(self.clip_count)
            || !duration.matches_duration_secs(self.duration_secs)
        {
            return false;
        }
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        self.title.to_ascii_lowercase().contains(&q)
            || self.overlay_text.to_ascii_lowercase().contains(&q)
            || self.keywords.contains(&q)
    }
}

/// Primary CapCut 10.0 `Templates` presets covering `For you` through `Velocity`.
pub const TEMPLATE_CATALOG_PRIMARY: &[TemplateItemSpec] = &[
    TemplateItemSpec {
        id: "tpl_epic_transition",
        title: "EPIC TRANSITION",
        overlay_text: "ONE / TWO / THREE",
        keywords: "epic transition one two three transit metro escalator for you velocity",
        categories: &[TemplateTreeChild::ForYou, TemplateTreeChild::Velocity],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 6,
        duration_secs: 14.0,
        bg_rgb: [28, 34, 46],
        accent_rgb: [248, 248, 252],
        style: TemplateVisualStyle::TransitSplitThree,
    },
    TemplateItemSpec {
        id: "tpl_cute_cat_beat",
        title: "Cute Cat Beat",
        overlay_text: "LA CAT BEAT",
        keywords: "cat cute beat split cap la tabby british shorthair for you",
        categories: &[
            TemplateTreeChild::ForYou,
            TemplateTreeChild::KehidupanSehariHari,
        ],
        featured: false,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 3,
        duration_secs: 12.0,
        bg_rgb: [122, 128, 138],
        accent_rgb: [236, 240, 248],
        style: TemplateVisualStyle::SplitHipHopCats,
    },
    TemplateItemSpec {
        id: "tpl_spark_collage",
        title: "October Polaroid Grid",
        overlay_text: "OCTOBER",
        keywords: "spark polaroid collage photo dump grid aesthetic",
        categories: &[TemplateTreeChild::Spark, TemplateTreeChild::ForYou],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 10,
        duration_secs: 22.0,
        bg_rgb: [44, 96, 158],
        accent_rgb: [248, 226, 168],
        style: TemplateVisualStyle::PolaroidCollage,
    },
    TemplateItemSpec {
        id: "tpl_spark_frame_dump",
        title: "Spark Photo Story",
        overlay_text: "MEMORIES",
        keywords: "spark photo dump story frame memory travel",
        categories: &[TemplateTreeChild::Spark, TemplateTreeChild::Travel],
        featured: false,
        pro: true,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 8,
        duration_secs: 19.0,
        bg_rgb: [76, 86, 102],
        accent_rgb: [255, 202, 58],
        style: TemplateVisualStyle::PolaroidCollage,
    },
    TemplateItemSpec {
        id: "tpl_seedance_motion",
        title: "Seedance AI Motion",
        overlay_text: "SEEDANCE 2.0",
        keywords: "seedance 2.0 ai dance glow rhythm viral neon",
        categories: &[TemplateTreeChild::Seedance2, TemplateTreeChild::ForYou],
        featured: true,
        pro: true,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 2,
        duration_secs: 15.0,
        bg_rgb: [36, 20, 56],
        accent_rgb: [255, 122, 47],
        style: TemplateVisualStyle::SeedanceMotion,
    },
    TemplateItemSpec {
        id: "tpl_selfie_glow",
        title: "Selfie Mirror Pop",
        overlay_text: "SELFIE MODE",
        keywords: "selfie beauty portrait flash glow soft",
        categories: &[TemplateTreeChild::Selfie],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 1,
        duration_secs: 10.0,
        bg_rgb: [78, 66, 84],
        accent_rgb: [244, 174, 212],
        style: TemplateVisualStyle::CuteBeat,
    },
    TemplateItemSpec {
        id: "tpl_daily_cafe",
        title: "Daily Morning Vlog",
        overlay_text: "DAILY VLOG",
        keywords: "kehidupan sehari-hari daily vlog coffee morning routine",
        categories: &[TemplateTreeChild::KehidupanSehariHari],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 5,
        duration_secs: 28.0,
        bg_rgb: [94, 78, 64],
        accent_rgb: [240, 208, 156],
        style: TemplateVisualStyle::DailyVlog,
    },
    TemplateItemSpec {
        id: "tpl_travel_horizon",
        title: "Coastal Travel Reel",
        overlay_text: "ESCAPE",
        keywords: "travel horizon landscape sunset road trip cinema",
        categories: &[TemplateTreeChild::Travel],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Landscape,
        clip_count: 7,
        duration_secs: 38.0,
        bg_rgb: [34, 74, 98],
        accent_rgb: [108, 224, 232],
        style: TemplateVisualStyle::RetroCinema,
    },
    TemplateItemSpec {
        id: "tpl_lirik_aggressive",
        title: "AGGRESSIVE Beat",
        overlay_text: "AGGRESSIVE",
        keywords: "lirik irama beat typography station urban train",
        categories: &[TemplateTreeChild::LirikIrama],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 4,
        duration_secs: 16.0,
        bg_rgb: [32, 48, 56],
        accent_rgb: [224, 236, 240],
        style: TemplateVisualStyle::UrbanBeat,
    },
    TemplateItemSpec {
        id: "tpl_pro_editorial",
        title: "Pro Cinema Suite",
        overlay_text: "STUDIO PRO",
        keywords: "pro studio editorial landscape film grade transitions",
        categories: &[TemplateTreeChild::Pro],
        featured: true,
        pro: true,
        orientation: TemplateAspectOrientation::Landscape,
        clip_count: 12,
        duration_secs: 72.0,
        bg_rgb: [28, 30, 38],
        accent_rgb: [155, 120, 255],
        style: TemplateVisualStyle::RetroCinema,
    },
    TemplateItemSpec {
        id: "tpl_velocity_rush",
        title: "Velocity Flash Cut",
        overlay_text: "VELOCITY",
        keywords: "velocity speed ramp flash shake beat sync",
        categories: &[TemplateTreeChild::Velocity, TemplateTreeChild::ForYou],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 2,
        duration_secs: 11.0,
        bg_rgb: [24, 28, 42],
        accent_rgb: [0, 224, 240],
        style: TemplateVisualStyle::VelocitySync,
    },
];

/// Extended CapCut 10.0 `Templates` presets covering `pasangan` through `Anime`.
pub const TEMPLATE_CATALOG_EXTENDED: &[TemplateItemSpec] = &[
    TemplateItemSpec {
        id: "tpl_pasangan_sweet",
        title: "Sweet Couple Story",
        overlay_text: "US FOREVER",
        keywords: "pasangan couple love romantic story aesthetic",
        categories: &[TemplateTreeChild::Pasangan],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 5,
        duration_secs: 20.0,
        bg_rgb: [88, 62, 74],
        accent_rgb: [248, 178, 198],
        style: TemplateVisualStyle::CuteBeat,
    },
    TemplateItemSpec {
        id: "tpl_teman_squad",
        title: "Bestie Road Trip",
        overlay_text: "SQUAD GOALS",
        keywords: "teman friends bestie roadtrip fun collage",
        categories: &[TemplateTreeChild::Teman],
        featured: false,
        pro: false,
        orientation: TemplateAspectOrientation::Landscape,
        clip_count: 8,
        duration_secs: 34.0,
        bg_rgb: [52, 82, 92],
        accent_rgb: [250, 214, 118],
        style: TemplateVisualStyle::PolaroidCollage,
    },
    TemplateItemSpec {
        id: "tpl_keluarga_warm",
        title: "Warm Family Album",
        overlay_text: "FAMILY",
        keywords: "keluarga family home album warm memories",
        categories: &[TemplateTreeChild::Keluarga],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Landscape,
        clip_count: 15,
        duration_secs: 90.0,
        bg_rgb: [96, 80, 62],
        accent_rgb: [244, 216, 172],
        style: TemplateVisualStyle::DailyVlog,
    },
    TemplateItemSpec {
        id: "tpl_bayi_milestone",
        title: "Baby Milestone Frame",
        overlay_text: "BABY DAYS",
        keywords: "bayi baby cute milestone scrap collage frame",
        categories: &[TemplateTreeChild::Bayi],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 6,
        duration_secs: 18.0,
        bg_rgb: [110, 124, 134],
        accent_rgb: [250, 232, 186],
        style: TemplateVisualStyle::PolaroidCollage,
    },
    TemplateItemSpec {
        id: "tpl_motivasi_grind",
        title: "Mindset Grind Quote",
        overlay_text: "NEVER QUIT",
        keywords: "motivasi motivation quote fitness mindset cinema",
        categories: &[TemplateTreeChild::Motivasi],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 3,
        duration_secs: 14.0,
        bg_rgb: [26, 28, 34],
        accent_rgb: [236, 182, 84],
        style: TemplateVisualStyle::UrbanBeat,
    },
    TemplateItemSpec {
        id: "tpl_permainan_montage",
        title: "Gaming Clutch Sync",
        overlay_text: "CLUTCH GG",
        keywords: "permainan game gaming esports highlight velocity",
        categories: &[TemplateTreeChild::Permainan, TemplateTreeChild::Velocity],
        featured: true,
        pro: true,
        orientation: TemplateAspectOrientation::Landscape,
        clip_count: 6,
        duration_secs: 24.0,
        bg_rgb: [22, 26, 48],
        accent_rgb: [98, 238, 246],
        style: TemplateVisualStyle::VelocitySync,
    },
    TemplateItemSpec {
        id: "tpl_sekolah_hello",
        title: "HELLO WORLD! School",
        overlay_text: "HELLO WORLD!",
        keywords: "kehidupan sekolah school campus friends sticker collage",
        categories: &[TemplateTreeChild::KehidupanSekolah],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 4,
        duration_secs: 15.0,
        bg_rgb: [52, 96, 86],
        accent_rgb: [246, 224, 96],
        style: TemplateVisualStyle::CuteBeat,
    },
    TemplateItemSpec {
        id: "tpl_anniversary_date",
        title: "One Year Anniversary",
        overlay_text: "ANNIVERSARY",
        keywords: "anniversary love milestone recap couple timeline",
        categories: &[TemplateTreeChild::Anniversary, TemplateTreeChild::Pasangan],
        featured: true,
        pro: true,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 10,
        duration_secs: 45.0,
        bg_rgb: [74, 44, 58],
        accent_rgb: [248, 198, 168],
        style: TemplateVisualStyle::RetroCinema,
    },
    TemplateItemSpec {
        id: "tpl_fashion_runway",
        title: "OOTD Editorial Cut",
        overlay_text: "FASHION LOOK",
        keywords: "fashion ootd editorial aesthetic runway flash",
        categories: &[TemplateTreeChild::Fashion],
        featured: true,
        pro: true,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 5,
        duration_secs: 17.0,
        bg_rgb: [46, 44, 50],
        accent_rgb: [232, 212, 192],
        style: TemplateVisualStyle::UrbanBeat,
    },
    TemplateItemSpec {
        id: "tpl_olahraga_sprint",
        title: "Sport Match Highlight",
        overlay_text: "GAME DAY",
        keywords: "olahraga sport run gym football action replay",
        categories: &[TemplateTreeChild::Olahraga],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Landscape,
        clip_count: 9,
        duration_secs: 42.0,
        bg_rgb: [28, 62, 46],
        accent_rgb: [152, 244, 114],
        style: TemplateVisualStyle::EpicTransition,
    },
    TemplateItemSpec {
        id: "tpl_kecantikan_glow",
        title: "Glass Skin Routine",
        overlay_text: "GLOW UP",
        keywords: "kecantikan beauty makeup skincare aesthetic glow",
        categories: &[TemplateTreeChild::Kecantikan, TemplateTreeChild::Selfie],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 3,
        duration_secs: 13.0,
        bg_rgb: [108, 76, 86],
        accent_rgb: [252, 218, 224],
        style: TemplateVisualStyle::CuteBeat,
    },
    TemplateItemSpec {
        id: "tpl_perumahan_tour",
        title: "Modern Interior Tour",
        overlay_text: "HOUSE TOUR",
        keywords: "perumahan house interior room aesthetic tour landscape",
        categories: &[TemplateTreeChild::Perumahan],
        featured: false,
        pro: false,
        orientation: TemplateAspectOrientation::Landscape,
        clip_count: 14,
        duration_secs: 195.0,
        bg_rgb: [66, 62, 56],
        accent_rgb: [224, 214, 194],
        style: TemplateVisualStyle::DailyVlog,
    },
    TemplateItemSpec {
        id: "tpl_meme_dead_inside",
        title: "Dead Inside Meme",
        overlay_text: "DEAD INSIDE",
        keywords: "meme comedy reaction edit funny viral",
        categories: &[TemplateTreeChild::Meme],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 1,
        duration_secs: 8.0,
        bg_rgb: [36, 48, 66],
        accent_rgb: [248, 96, 82],
        style: TemplateVisualStyle::EpicTransition,
    },
    TemplateItemSpec {
        id: "tpl_anime_cyber_cat",
        title: "Anime Beat Matrix",
        overlay_text: "ANIME MIX",
        keywords: "anime matrix edit transition glowing sync",
        categories: &[TemplateTreeChild::Anime, TemplateTreeChild::ForYou],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 2,
        duration_secs: 14.0,
        bg_rgb: [26, 20, 38],
        accent_rgb: [112, 238, 212],
        style: TemplateVisualStyle::SeedanceMotion,
    },
    TemplateItemSpec {
        id: "tpl_anime_miku_pop",
        title: "Miku Portrait Pop",
        overlay_text: "MIKU POP",
        keywords: "anime miku portrait pink orange glow velocity",
        categories: &[TemplateTreeChild::Anime, TemplateTreeChild::Velocity],
        featured: false,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 1,
        duration_secs: 11.0,
        bg_rgb: [132, 68, 52],
        accent_rgb: [252, 186, 138],
        style: TemplateVisualStyle::CuteBeat,
    },
];

/// Returns an iterator across all CapCut 10.0 `Templates` presets.
pub fn all_template_presets() -> impl Iterator<Item = &'static TemplateItemSpec> {
    TEMPLATE_CATALOG_PRIMARY
        .iter()
        .chain(TEMPLATE_CATALOG_EXTENDED.iter())
}

/// Looks up a template preset by unique `id`.
#[must_use]
pub fn find_template_preset(id: &str) -> Option<&'static TemplateItemSpec> {
    all_template_presets().find(|spec| spec.id == id)
}

/// Filters templates across category, search query, orientation, clip count, and duration.
#[must_use]
pub fn filter_templates_catalog(
    category: Option<TemplateTreeChild>,
    query: &str,
    orientation: TemplateOrientationFilter,
    clips: TemplateClipsFilter,
    duration: TemplateDurationFilter,
) -> Vec<&'static TemplateItemSpec> {
    all_template_presets()
        .filter(|spec| spec.matches_filters(category, query, orientation, clips, duration))
        .collect()
}
