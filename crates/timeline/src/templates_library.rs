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
        overlay_text: "EPIC TRANSITION",
        keywords: "epic transition for you action whip zoom cinema beat",
        categories: &[TemplateTreeChild::ForYou, TemplateTreeChild::Velocity],
        featured: true,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 6,
        duration_secs: 14.0,
        bg_rgb: [18, 22, 34],
        accent_rgb: [236, 54, 48],
        style: TemplateVisualStyle::EpicTransition,
    },
    TemplateItemSpec {
        id: "tpl_cute_cat_beat",
        title: "Cute Cat Beat",
        overlay_text: "semua mau yang",
        keywords: "cat cute beat lyric portrait pet meme for you",
        categories: &[
            TemplateTreeChild::ForYou,
            TemplateTreeChild::KehidupanSehariHari,
        ],
        featured: false,
        pro: false,
        orientation: TemplateAspectOrientation::Portrait,
        clip_count: 3,
        duration_secs: 12.0,
        bg_rgb: [122, 118, 126],
        accent_rgb: [110, 134, 214],
        style: TemplateVisualStyle::CuteBeat,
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
