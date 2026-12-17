//! CapCut 10.0 `Text > Yours` (`Favorites`, `Presets`, `AI fonts`), `Text template`,
//! Brand kit text presets, and prompt-driven AI font metadata.

use capcut_core::editor::TextTreeChild;

use crate::clip::{TEXT_EFFECT_PRESETS, TextEffectCategory, TextEffectSpec, TextEffectStyleKind};

/// Left-sidebar `Text > Text template` categories matching `TextTreeChild::Template*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextTemplateCategory {
    Trending,
    Title,
    Vlog,
    Subtitle,
    SocialMedia,
    Spark,
    News,
    Message,
}

impl TextTemplateCategory {
    #[must_use]
    pub const fn from_tree_child(child: TextTreeChild) -> Option<Self> {
        match child {
            TextTreeChild::TemplateTrending => Some(Self::Trending),
            TextTreeChild::TemplateTitle => Some(Self::Title),
            TextTreeChild::TemplateVlog => Some(Self::Vlog),
            TextTreeChild::TemplateSubtitle => Some(Self::Subtitle),
            TextTreeChild::TemplateSocialMedia => Some(Self::SocialMedia),
            TextTreeChild::TemplateSpark => Some(Self::Spark),
            TextTreeChild::TemplateNews => Some(Self::News),
            TextTreeChild::TemplateMessage => Some(Self::Message),
            _ => None,
        }
    }
}

/// Declarative CapCut 10.0 `Text > Text template` card metadata.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextTemplateSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub sample_text: &'static str,
    pub categories: &'static [TextTemplateCategory],
    pub commercial_free: bool,
    pub fill_rgba: [u8; 4],
    pub accent_rgba: [u8; 4],
    pub outline_rgba: [u8; 4],
    pub bg_rgba: [u8; 4],
    pub font_size: f32,
    pub bold: bool,
    pub italic: bool,
    pub effect_id: Option<&'static str>,
}

pub const TEXT_TEMPLATE_PRESETS: &[TextTemplateSpec] = &[
    TextTemplateSpec {
        id: "tpl_headline_pop",
        name: "Headline Pop",
        sample_text: "BIG STORY",
        categories: &[TextTemplateCategory::Trending, TextTemplateCategory::Title],
        commercial_free: true,
        fill_rgba: [255, 232, 64, 255],
        accent_rgba: [255, 118, 40, 255],
        outline_rgba: [20, 20, 26, 255],
        bg_rgba: [34, 38, 46, 255],
        font_size: 28.0,
        bold: true,
        italic: false,
        effect_id: Some("trend_gold_sparkle"),
    },
    TextTemplateSpec {
        id: "tpl_vlog_morning",
        name: "Vlog Daily",
        sample_text: "DAILY VLOG",
        categories: &[TextTemplateCategory::Trending, TextTemplateCategory::Vlog],
        commercial_free: true,
        fill_rgba: [255, 255, 255, 255],
        accent_rgba: [0, 193, 205, 255],
        outline_rgba: [18, 22, 26, 255],
        bg_rgba: [28, 34, 38, 255],
        font_size: 22.0,
        bold: true,
        italic: false,
        effect_id: None,
    },
    TextTemplateSpec {
        id: "tpl_cinema_subtitle",
        name: "Cinema Sub",
        sample_text: "Scene 01",
        categories: &[TextTemplateCategory::Subtitle, TextTemplateCategory::Vlog],
        commercial_free: true,
        fill_rgba: [248, 248, 242, 255],
        accent_rgba: [180, 184, 196, 255],
        outline_rgba: [12, 12, 14, 255],
        bg_rgba: [22, 22, 26, 220],
        font_size: 18.0,
        bold: false,
        italic: true,
        effect_id: None,
    },
    TextTemplateSpec {
        id: "tpl_social_hook",
        name: "Viral Hook",
        sample_text: "WATCH THIS",
        categories: &[TextTemplateCategory::Trending, TextTemplateCategory::SocialMedia],
        commercial_free: false,
        fill_rgba: [255, 255, 255, 255],
        accent_rgba: [254, 44, 85, 255],
        outline_rgba: [0, 242, 234, 255],
        bg_rgba: [254, 44, 85, 255],
        font_size: 26.0,
        bold: true,
        italic: false,
        effect_id: Some("trend_neon_chrome"),
    },
    TextTemplateSpec {
        id: "tpl_spark_promo",
        name: "Spark Promo",
        sample_text: "NEW DROP",
        categories: &[TextTemplateCategory::Trending, TextTemplateCategory::Spark],
        commercial_free: true,
        fill_rgba: [255, 226, 98, 255],
        accent_rgba: [255, 166, 38, 255],
        outline_rgba: [58, 30, 8, 255],
        bg_rgba: [42, 32, 22, 255],
        font_size: 25.0,
        bold: true,
        italic: false,
        effect_id: Some("trend_gold_sparkle"),
    },
    TextTemplateSpec {
        id: "tpl_breaking_news",
        name: "News Ticker",
        sample_text: "BREAKING",
        categories: &[TextTemplateCategory::News, TextTemplateCategory::Title],
        commercial_free: true,
        fill_rgba: [255, 255, 255, 255],
        accent_rgba: [220, 32, 48, 255],
        outline_rgba: [18, 18, 20, 255],
        bg_rgba: [212, 28, 42, 255],
        font_size: 24.0,
        bold: true,
        italic: false,
        effect_id: None,
    },
    TextTemplateSpec {
        id: "tpl_chat_bubble",
        name: "Chat Reply",
        sample_text: "Hey there!",
        categories: &[TextTemplateCategory::Message, TextTemplateCategory::SocialMedia],
        commercial_free: true,
        fill_rgba: [20, 22, 28, 255],
        accent_rgba: [92, 224, 152, 255],
        outline_rgba: [232, 240, 246, 255],
        bg_rgba: [232, 244, 248, 255],
        font_size: 19.0,
        bold: true,
        italic: false,
        effect_id: None,
    },
    TextTemplateSpec {
        id: "tpl_chapter_title",
        name: "Chapter Title",
        sample_text: "PART ONE",
        categories: &[TextTemplateCategory::Title, TextTemplateCategory::Subtitle],
        commercial_free: false,
        fill_rgba: [240, 244, 255, 255],
        accent_rgba: [96, 158, 255, 255],
        outline_rgba: [24, 34, 58, 255],
        bg_rgba: [26, 32, 48, 255],
        font_size: 27.0,
        bold: true,
        italic: false,
        effect_id: Some("trend_inferno_ember"),
    },
    TextTemplateSpec {
        id: "tpl_spark_clean",
        name: "Soft Glow",
        sample_text: "GLOW UP",
        categories: &[TextTemplateCategory::Spark, TextTemplateCategory::Vlog],
        commercial_free: true,
        fill_rgba: [255, 214, 238, 255],
        accent_rgba: [234, 96, 198, 255],
        outline_rgba: [64, 24, 58, 255],
        bg_rgba: [44, 28, 42, 255],
        font_size: 23.0,
        bold: true,
        italic: true,
        effect_id: None,
    },
    TextTemplateSpec {
        id: "tpl_news_lower",
        name: "Live Update",
        sample_text: "LIVE NOW",
        categories: &[TextTemplateCategory::News, TextTemplateCategory::Message],
        commercial_free: true,
        fill_rgba: [255, 255, 255, 255],
        accent_rgba: [36, 148, 242, 255],
        outline_rgba: [14, 24, 38, 255],
        bg_rgba: [22, 92, 168, 255],
        font_size: 21.0,
        bold: true,
        italic: false,
        effect_id: None,
    },
];

#[must_use]
pub fn find_text_template(id: &str) -> Option<&'static TextTemplateSpec> {
    TEXT_TEMPLATE_PRESETS.iter().find(|t| t.id == id)
}

#[must_use]
pub fn filter_text_templates(
    category: Option<TextTemplateCategory>,
    commercial_only: bool,
) -> Vec<&'static TextTemplateSpec> {
    TEXT_TEMPLATE_PRESETS
        .iter()
        .filter(|t| {
            let cat_ok = category.is_none_or(|c| t.categories.contains(&c));
            let com_ok = !commercial_only || t.commercial_free;
            cat_ok && com_ok
        })
        .collect()
}

#[must_use]
pub fn find_text_effect_index_by_id(id: &str) -> Option<usize> {
    TEXT_EFFECT_PRESETS.iter().position(|e| e.id == id)
}

#[must_use]
pub fn filter_text_effects_for_tree_child(child: TextTreeChild) -> Vec<(usize, &'static TextEffectSpec)> {
    TEXT_EFFECT_PRESETS
        .iter()
        .enumerate()
        .filter(|(_, s)| match child {
            TextTreeChild::EffectsTrending => s.category == TextEffectCategory::Trending,
            TextTreeChild::EffectsBasic => s.category == TextEffectCategory::Classic,
            TextTreeChild::EffectsLuminance | TextTreeChild::EffectsGlow => matches!(
                s.kind,
                TextEffectStyleKind::GoldGlitter
                    | TextEffectStyleKind::PastelGlow
                    | TextEffectStyleKind::FireGlow
                    | TextEffectStyleKind::FrostGlacier
            ),
            TextTreeChild::EffectsMulticolor => matches!(
                s.kind,
                TextEffectStyleKind::RainbowPrism | TextEffectStyleKind::LimeSplash
            ),
            TextTreeChild::EffectsShadow => s.category == TextEffectCategory::Classic || matches!(
                s.kind,
                TextEffectStyleKind::CrimsonExtrude | TextEffectStyleKind::BronzeBevel
            ),
            TextTreeChild::EffectsNeon => matches!(
                s.kind,
                TextEffectStyleKind::NeonChrome
                    | TextEffectStyleKind::NeonGreen
                    | TextEffectStyleKind::CyberViolet
                    | TextEffectStyleKind::AcidLime
            ),
            TextTreeChild::EffectsRetro => matches!(
                s.kind,
                TextEffectStyleKind::BronzeBevel | TextEffectStyleKind::GoldWhiteOutline
            ),
            TextTreeChild::EffectsComic => matches!(
                s.kind,
                TextEffectStyleKind::CrimsonExtrude | TextEffectStyleKind::AcidLime
            ),
            TextTreeChild::EffectsWordArt => s.category == TextEffectCategory::New || s.category == TextEffectCategory::Hits,
            _ => false,
        })
        .collect()
}

/// Workspace Brand Kit preset item displayed inside `Text > Yours > Presets`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrandTextPreset {
    pub id: String,
    pub name: String,
    pub sample_text: String,
    pub fill_rgba: [u8; 4],
    pub accent_rgba: [u8; 4],
    pub bold: bool,
    pub font_size: u16,
}

#[must_use]
pub fn default_brand_text_presets() -> Vec<BrandTextPreset> {
    vec![
        BrandTextPreset {
            id: "brand_text_1".to_owned(),
            name: "brand_text_1".to_owned(),
            sample_text: "Brand Headline".to_owned(),
            fill_rgba: [255, 255, 255, 255],
            accent_rgba: [0, 193, 205, 255],
            bold: true,
            font_size: 22,
        },
        BrandTextPreset {
            id: "brand_text_2".to_owned(),
            name: "brand_text_2".to_owned(),
            sample_text: "Brand Subtitle".to_owned(),
            fill_rgba: [224, 228, 236, 255],
            accent_rgba: [120, 128, 144, 255],
            bold: false,
            font_size: 16,
        },
    ]
}

/// User-generated custom AI font entry displayed inside `Text > Yours > AI fonts`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedAiFont {
    pub id: String,
    pub name: String,
    pub prompt: String,
    pub fill_rgba: [u8; 4],
    pub outline_rgba: [u8; 4],
    pub glow_rgba: [u8; 4],
    pub bold: bool,
    pub italic: bool,
    pub created_label: String,
    pub effect_id: Option<String>,
}

#[must_use]
pub fn build_ai_font_from_prompt(id: String, prompt: &str, created_label: String) -> SavedAiFont {
    let trimmed = prompt.trim();
    let lower = trimmed.to_ascii_lowercase();
    let (fill_rgba, outline_rgba, glow_rgba, effect_id, italic) = if lower.contains("neon") || lower.contains("cyber") {
        ([248, 244, 255, 255], [48, 232, 255, 255], [232, 68, 248, 210], Some("trend_neon_chrome"), false)
    } else if lower.contains("gold") || lower.contains("chrome") || lower.contains("metal") {
        ([255, 224, 96, 255], [96, 58, 12, 255], [255, 214, 72, 200], Some("trend_gold_sparkle"), false)
    } else if lower.contains("fire") || lower.contains("flame") {
        ([255, 210, 120, 255], [160, 42, 12, 255], [255, 118, 20, 220], Some("trend_inferno_ember"), false)
    } else if lower.contains("brush") || lower.contains("script") {
        ([244, 246, 252, 255], [24, 28, 36, 255], [130, 178, 255, 160], None, true)
    } else {
        ([232, 250, 255, 255], [0, 193, 205, 255], [0, 193, 205, 180], None, false)
    };
    let short_name: String = trimmed.chars().take(18).collect();
    let name = if short_name.is_empty() {
        "AI Font".to_owned()
    } else {
        short_name
    };
    SavedAiFont {
        id,
        name,
        prompt: trimmed.to_owned(),
        fill_rgba,
        outline_rgba,
        glow_rgba,
        bold: true,
        italic,
        created_label,
        effect_id: effect_id.map(str::to_owned),
    }
}
