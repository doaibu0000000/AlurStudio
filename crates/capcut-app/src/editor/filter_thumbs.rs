//! Pure-Rust supersampled RGBA thumbnail generator and texture cache
//! for CapCut 10.0 Panel 1 `Filters` preview cards.

use std::collections::HashMap;

use eframe::egui::{self, Color32, ColorImage, Rect, TextureHandle, TextureOptions};
use timeline::{FilterColorGradeKind, FilterItemSpec, FilterThumbScene};

use super::thumb_canvas::PixelCanvas;

const THUMB_SIZE: usize = 144;

#[derive(Clone, Default)]
struct FilterThumbCache {
    textures: HashMap<&'static str, TextureHandle>,
}

fn cache_id() -> egui::Id {
    egui::Id::NULL.with("ed_filter_thumb_cache")
}

/// Renders the cached 144x144 RGBA raster thumbnail for a `FilterItemSpec` inside `rect`.
pub(super) fn paint_filter_raster_thumbnail(
    ui: &egui::Ui,
    rect: Rect,
    spec: &FilterItemSpec,
    uv: Rect,
) {
    if !rect.is_positive() {
        return;
    }
    let ctx = ui.ctx();
    let tex_id = {
        let mut cache = ctx
            .data(|d| d.get_temp::<FilterThumbCache>(cache_id()))
            .unwrap_or_default();
        let tex = cache.textures.entry(spec.id).or_insert_with(|| {
            let rgba = rasterize_filter_thumb_rgba(spec, THUMB_SIZE);
            let image = ColorImage::from_rgba_unmultiplied([THUMB_SIZE, THUMB_SIZE], &rgba);
            ctx.load_texture(format!("ed_flt_thumb_{}", spec.id), image, TextureOptions::LINEAR)
        });
        let id = tex.id();
        ctx.data_mut(|d| d.insert_temp(cache_id(), cache));
        id
    };
    ui.painter().image(tex_id, rect, uv, Color32::WHITE);
}

/// Builds a square RGBA thumbnail buffer (`size * size * 4`) with rounded corners
/// matching CapCut 10.0 `Filters` aesthetic previews.
pub(super) fn rasterize_filter_thumb_rgba(spec: &FilterItemSpec, size: usize) -> Vec<u8> {
    let mut canvas = PixelCanvas::new(size);
    match spec.thumb_scene() {
        FilterThumbScene::StudioTealPortrait => paint_studio_teal_portrait(&mut canvas),
        FilterThumbScene::RetroInnSign => paint_retro_inn_sign(&mut canvas),
        FilterThumbScene::DvBlueFashion => paint_dv_blue_fashion(&mut canvas),
        FilterThumbScene::CoastalSunhat => paint_coastal_sunhat(&mut canvas),
        FilterThumbScene::NoirFedoraPortrait => paint_noir_fedora_portrait(&mut canvas),
        FilterThumbScene::SunlitRippleFade => paint_sunlit_ripple_fade(&mut canvas),
        FilterThumbScene::CanyonSky => paint_canyon_sky(&mut canvas),
        FilterThumbScene::PalmTwilight => paint_palm_twilight(&mut canvas),
        FilterThumbScene::CarWindowCoast => paint_car_window_coast(&mut canvas),
        FilterThumbScene::ChristmasWarm => {
            paint_christmas_warm_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::NewYearSpark => {
            paint_new_year_spark_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::FoodEditorial => {
            paint_food_editorial_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::NightNeonStreet => {
            paint_night_neon_street_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::SunsetHorizon => {
            paint_sunset_horizon_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::MonochromePortrait => {
            paint_monochrome_portrait_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::RetroFilmCafe => {
            paint_retro_film_cafe_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::Clean4KPortrait => {
            paint_clean_4k_portrait_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::LandscapeScenic => {
            paint_landscape_scenic_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::PortraitEditorial => {
            paint_portrait_editorial_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::BeachCoastal => {
            paint_beach_coastal_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::FilmHalation => {
            paint_film_halation_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::CreamySoft => {
            paint_creamy_soft_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::FlashPortrait => {
            paint_flash_portrait_scene(&mut canvas, spec.bg_rgb, spec.tint_rgb);
        }
        FilterThumbScene::GenericGrade => {
            paint_color_grade_scene(&mut canvas, spec.grade, spec.bg_rgb, spec.tint_rgb);
        }
    }
    canvas.apply_bottom_vignette(0.24);
    canvas.apply_subtle_film_grain(match spec.grade {
        FilterColorGradeKind::VintageGrain | FilterColorGradeKind::RetroCcd => 5,
        _ => 2,
    });
    canvas.apply_rounded_corners(size as f32 * 0.072);
    canvas.rgba
}

/// CapCut 10.0 `Cyber Horror`: cool sage-mint studio backdrop with dark coat close portrait.
fn paint_studio_teal_portrait(c: &mut PixelCanvas) {
    c.fill_bilinear_gradient(
        [138, 172, 160],
        [94, 126, 116],
        [182, 210, 198],
        [54, 78, 72],
    );
    c.blend_radial_glow(0.30, 0.44, 0.54, [214, 234, 224], 0.46);
    // Dark emerald-black winter coat shoulders + crisp V-neck collar folds
    c.blend_ellipse(0.47, 1.04, 0.46, 0.36, 0.04, [10, 16, 18], 1.0);
    c.blend_ellipse(0.47, 0.72, 0.28, 0.16, 0.06, [18, 26, 26], 0.96);
    c.blend_segment(0.28, 0.70, 0.46, 1.0, 0.025, [34, 46, 46], 0.88);
    c.blend_segment(0.66, 0.70, 0.48, 1.0, 0.025, [20, 28, 28], 0.88);
    // Collarbone throat triangle + sculpted neck cylinder shadow
    c.blend_ellipse(0.47, 0.61, 0.09, 0.16, 0.03, [196, 166, 152], 1.0);
    c.blend_ellipse(0.47, 0.47, 0.085, 0.09, 0.04, [158, 128, 118], 0.90);
    // Parted dark chestnut hair framing cheeks, earlobes & shoulders
    c.blend_ellipse(0.47, 0.24, 0.22, 0.25, 0.06, [52, 28, 24], 0.98);
    c.blend_rotated_ellipse(0.31, 0.44, 0.062, 0.24, -0.10, 0.05, [46, 24, 22], 0.95);
    c.blend_rotated_ellipse(0.63, 0.45, 0.062, 0.24, 0.12, 0.05, [36, 18, 16], 0.95);
    // Cool-porcelain oval face + cheekbone & nose modeling
    c.blend_ellipse(0.47, 0.27, 0.155, 0.195, 0.04, [220, 188, 174], 1.0);
    c.blend_ellipse(0.55, 0.29, 0.08, 0.14, 0.08, [178, 148, 138], 0.46);
    c.blend_segment(0.468, 0.23, 0.468, 0.315, 0.011, [236, 208, 194], 0.65);
    c.blend_segment(0.38, 0.21, 0.44, 0.20, 0.008, [68, 44, 38], 0.80);
    c.blend_segment(0.50, 0.20, 0.56, 0.21, 0.008, [68, 44, 38], 0.80);
    c.blend_ellipse(0.41, 0.245, 0.028, 0.016, 0.025, [48, 40, 38], 0.88);
    c.blend_ellipse(0.53, 0.245, 0.028, 0.016, 0.025, [48, 40, 38], 0.88);
    c.blend_ellipse(0.47, 0.37, 0.042, 0.017, 0.025, [132, 72, 70], 0.88);
}

fn paint_feathery_palm_crown(
    c: &mut PixelCanvas,
    cx: f32,
    cy: f32,
    scale: f32,
    core_col: [u8; 3],
    tip_col: [u8; 3],
) {
    c.blend_ellipse(cx, cy, 0.12 * scale, 0.09 * scale, 0.08, core_col, 0.92);
    for (dx, dy) in [
        (-0.28, -0.06),
        (-0.26, 0.07),
        (-0.19, 0.18),
        (-0.15, -0.15),
        (0.01, -0.19),
        (0.16, -0.15),
        (0.28, -0.05),
        (0.26, 0.08),
        (0.18, 0.19),
    ] {
        let sx = dx * scale;
        let sy = dy * scale;
        c.blend_segment(cx, cy, cx + sx, cy + sy, 0.018, core_col, 0.88);
        c.blend_segment(
            cx + sx * 0.46,
            cy + sy * 0.46,
            cx + sx * 0.93,
            cy + sy * 0.93 + 0.05,
            0.013,
            tip_col,
            0.72,
        );
    }
}

/// CapCut 10.0 `Hardwood Record`: overcast coastal mist, feathery palm crown & weathered `INN` motel marquee.
fn paint_retro_inn_sign(c: &mut PixelCanvas) {
    c.fill_vertical_gradient([178, 180, 178], [152, 154, 152]);
    c.blend_radial_glow(0.50, 0.50, 0.60, [206, 208, 202], 0.36);
    // Steel post & weathered palm trunk rising up center
    c.blend_segment(0.50, 0.14, 0.50, 1.0, 0.019, [74, 64, 54], 1.0);
    c.blend_segment(0.50, 0.12, 0.50, 0.44, 0.032, [52, 42, 32], 0.98);
    paint_feathery_palm_crown(c, 0.50, 0.14, 1.02, [42, 36, 26], [52, 44, 32]);
    // Primary weathered cream motel marquee signboard & secondary lower slat
    c.fill_norm_rect(0.13, 0.39, 0.87, 0.59, [220, 210, 192], 0.98);
    c.fill_norm_rect(0.13, 0.39, 0.87, 0.405, [152, 138, 120], 0.92);
    c.fill_norm_rect(0.13, 0.575, 0.87, 0.59, [138, 124, 108], 0.92);
    c.fill_norm_rect(0.28, 0.62, 0.72, 0.70, [208, 196, 176], 0.96);
    c.fill_norm_rect(0.35, 0.65, 0.65, 0.67, [142, 108, 78], 0.68);
    // Retro rust-ochre sunset disc + bold `INN` lettering
    c.blend_ellipse(0.32, 0.49, 0.082, 0.056, 0.025, [192, 114, 52], 0.95);
    c.blend_ellipse(0.32, 0.49, 0.048, 0.030, 0.025, [228, 182, 122], 0.92);
    c.draw_bitmap_word("INN", 0.58, 0.49, 0.025, [156, 86, 44], 0.96);
}

/// CapCut 10.0 `Old DV`: high-contrast cool cobalt & dazzling ice-white flash editorial portrait.
fn paint_dv_blue_fashion(c: &mut PixelCanvas) {
    c.fill_bilinear_gradient(
        [236, 246, 255],
        [68, 116, 194],
        [214, 232, 252],
        [58, 100, 174],
    );
    c.blend_radial_glow(0.15, 0.24, 0.56, [246, 252, 255], 0.82);
    // Flying windblown dark-navy hair strands top-left & center
    c.blend_rotated_ellipse(0.45, 0.16, 0.28, 0.15, -0.35, 0.08, [14, 24, 52], 0.92);
    for (x0, y0, x1, y1) in [
        (0.56, 0.10, 0.20, 0.04),
        (0.54, 0.16, 0.18, 0.16),
        (0.52, 0.22, 0.24, 0.28),
        (0.48, 0.28, 0.30, 0.36),
    ] {
        c.blend_segment(x0, y0, x1, y1, 0.015, [16, 26, 56], 0.84);
    }
    // Tilted flash-lit editorial face + cheekbones
    c.blend_rotated_ellipse(0.64, 0.18, 0.15, 0.18, -0.45, 0.04, [190, 216, 248], 0.98);
    c.blend_rotated_ellipse(0.67, 0.22, 0.07, 0.12, -0.45, 0.05, [72, 104, 164], 0.54);
    c.blend_ellipse(0.60, 0.15, 0.025, 0.015, 0.02, [22, 36, 70], 0.78);
    c.blend_ellipse(0.68, 0.25, 0.032, 0.015, 0.02, [42, 70, 126], 0.80);
    // Diagonal bare collarbone specular highlight + dark cobalt slip dress silhouette
    c.blend_rotated_ellipse(0.42, 0.66, 0.22, 0.36, -0.58, 0.05, [156, 192, 238], 0.98);
    c.blend_radial_glow(0.35, 0.56, 0.17, [232, 244, 255], 0.78);
    c.blend_rotated_ellipse(0.46, 0.88, 0.28, 0.24, -0.45, 0.04, [10, 20, 44], 0.98);
    c.blend_segment(0.25, 0.61, 0.44, 0.82, 0.015, [12, 22, 46], 0.96);
}

/// CapCut 10.0 `Airy Cool`: sparkling teal ocean surf, white sand, and wide-brim straw sunhat portrait.
fn paint_coastal_sunhat(c: &mut PixelCanvas) {
    c.fill_bilinear_gradient(
        [152, 206, 228],
        [130, 190, 216],
        [98, 158, 186],
        [84, 146, 176],
    );
    // Double breaking white surf bands & deep teal wave trough
    c.fill_norm_rect(0.0, 0.28, 1.0, 0.34, [232, 244, 248], 0.65);
    c.fill_norm_rect(0.0, 0.34, 1.0, 0.39, [88, 142, 168], 0.55);
    c.fill_norm_rect(0.0, 0.39, 1.0, 0.44, [238, 246, 250], 0.85);
    // Bright sunlit cream beach sand + soft foreground towel highlight
    c.fill_norm_rect(0.0, 0.43, 1.0, 1.0, [218, 210, 192], 0.98);
    c.blend_radial_glow(0.32, 0.78, 0.54, [242, 238, 228], 0.62);
    c.blend_rotated_ellipse(0.50, 0.82, 0.42, 0.14, 0.05, 0.08, [190, 182, 166], 0.65);
    // Lounging torso, patterned beachwear, bent arm resting on beach
    c.blend_rotated_ellipse(0.58, 0.70, 0.28, 0.16, 0.18, 0.05, [196, 144, 114], 0.98);
    c.blend_rotated_ellipse(0.76, 0.68, 0.20, 0.11, -0.15, 0.05, [186, 134, 104], 0.96);
    c.blend_rotated_ellipse(0.62, 0.68, 0.11, 0.08, 0.2, 0.04, [66, 46, 36], 0.86);
    c.blend_rotated_ellipse(0.24, 0.72, 0.18, 0.06, -0.45, 0.04, [202, 152, 122], 0.96);
    // Wide-brim woven beige straw hat casting soft rim shadow
    c.blend_rotated_ellipse(0.38, 0.36, 0.26, 0.12, -0.22, 0.04, [224, 204, 162], 0.98);
    c.blend_rotated_ellipse(0.38, 0.34, 0.21, 0.085, -0.22, 0.05, [242, 226, 192], 0.45);
    c.blend_rotated_ellipse(0.36, 0.42, 0.22, 0.09, -0.22, 0.04, [152, 124, 88], 0.58);
    c.blend_rotated_ellipse(0.39, 0.30, 0.12, 0.08, -0.18, 0.04, [202, 178, 132], 0.98);
    c.blend_segment(0.28, 0.34, 0.48, 0.29, 0.012, [96, 72, 52], 0.78);
    // Sunlit face leaning on hand & dark brunette hair
    c.blend_ellipse(0.36, 0.49, 0.105, 0.10, 0.04, [196, 146, 120], 0.98);
    c.blend_rotated_ellipse(0.30, 0.51, 0.055, 0.10, 0.15, 0.04, [38, 28, 24], 0.94);
    c.blend_segment(0.46, 0.58, 0.62, 0.72, 0.014, [72, 50, 40], 0.75);
}

/// CapCut 10.0 `Pulp Retro Film`: burnt-sienna dusk desert band, dark fedora silhouette & amber half-lit face.
fn paint_noir_fedora_portrait(c: &mut PixelCanvas) {
    c.fill_vertical_gradient([112, 48, 28], [166, 80, 38]);
    c.blend_radial_glow(0.50, 0.46, 0.66, [188, 98, 48], 0.42);
    // Dark dusk horizon ridge across lower half
    c.fill_norm_rect(0.0, 0.55, 1.0, 1.0, [44, 22, 14], 0.92);
    c.fill_norm_rect(0.0, 0.535, 1.0, 0.56, [156, 72, 34], 0.62);
    // Broad sharp charcoal-brown suit shoulders, dark tie & amber shirt collar
    c.blend_ellipse(0.50, 0.96, 0.41, 0.36, 0.04, [20, 12, 10], 0.99);
    c.blend_segment(0.33, 0.60, 0.48, 0.98, 0.022, [10, 6, 6], 0.98);
    c.blend_segment(0.67, 0.60, 0.52, 0.98, 0.022, [10, 6, 6], 0.98);
    c.blend_ellipse(0.50, 0.63, 0.068, 0.13, 0.03, [126, 72, 46], 0.96);
    c.blend_segment(0.50, 0.64, 0.50, 0.98, 0.020, [18, 10, 10], 0.98);
    // Chiaroscuro amber-lit face (left warm, right deep umber shadow)
    c.blend_ellipse(0.50, 0.39, 0.115, 0.155, 0.04, [168, 98, 62], 0.98);
    c.blend_ellipse(0.56, 0.41, 0.075, 0.135, 0.05, [48, 24, 16], 0.68);
    c.blend_segment(0.495, 0.33, 0.495, 0.43, 0.011, [196, 120, 76], 0.55);
    c.blend_ellipse(0.455, 0.365, 0.022, 0.014, 0.02, [28, 14, 12], 0.85);
    c.blend_ellipse(0.545, 0.365, 0.022, 0.014, 0.02, [28, 14, 12], 0.85);
    // Iconic wide-brim fedora silhouette & pinched crown
    c.blend_ellipse(0.50, 0.255, 0.28, 0.048, 0.03, [20, 12, 10], 0.99);
    c.blend_ellipse(0.50, 0.165, 0.145, 0.10, 0.04, [24, 14, 12], 0.99);
    c.blend_ellipse(0.50, 0.22, 0.145, 0.020, 0.02, [64, 34, 22], 0.72);
}

/// CapCut 10.0 `CCD Fade`: lifted neutral ocean water ripples & sunlit diagonal portrait in surf.
fn paint_sunlit_ripple_fade(c: &mut PixelCanvas) {
    c.fill_bilinear_gradient(
        [152, 156, 152],
        [136, 142, 140],
        [118, 124, 122],
        [106, 112, 110],
    );
    // Organic coastal water caustics & analog beige specular glints
    for (cx, cy, rx, ry, a) in [
        (0.18, 0.18, 0.14, 0.03, 0.28),
        (0.76, 0.22, 0.16, 0.035, 0.42),
        (0.20, 0.70, 0.18, 0.04, 0.38),
        (0.82, 0.68, 0.15, 0.035, 0.48),
        (0.26, 0.46, 0.12, 0.025, 0.34),
        (0.68, 0.86, 0.14, 0.025, -0.25),
    ] {
        c.blend_rotated_ellipse(cx, cy, rx, ry, a, 0.05, [224, 220, 210], 0.64);
    }
    // Tilted backlit chest/shoulder catching lifted CCD sunlight
    c.blend_rotated_ellipse(0.42, 0.78, 0.30, 0.24, -0.45, 0.06, [186, 154, 134], 0.96);
    c.blend_radial_glow(0.32, 0.68, 0.24, [232, 210, 192], 0.62);
    // Submerged dark wet hair framing face + profile tilted upward
    c.blend_rotated_ellipse(0.60, 0.46, 0.18, 0.22, -0.35, 0.07, [60, 48, 42], 0.92);
    c.blend_rotated_ellipse(0.50, 0.46, 0.14, 0.16, -0.42, 0.04, [196, 162, 140], 0.98);
    c.blend_rotated_ellipse(0.46, 0.43, 0.06, 0.09, -0.40, 0.04, [234, 210, 192], 0.66);
}

/// CapCut 10.0 `Aqua Film`: deep sapphire sky, towering cumulus clouds & terracotta desert canyon boulder.
fn paint_canyon_sky(c: &mut PixelCanvas) {
    c.fill_bilinear_gradient(
        [20, 86, 188],
        [28, 108, 206],
        [86, 174, 238],
        [108, 188, 244],
    );
    // Multi-lobe white cumulus clouds center-right with soft shadow undersides
    for (cx, cy, rx, ry, col, a) in [
        (0.56, 0.68, 0.28, 0.14, [158, 196, 232], 0.72),
        (0.64, 0.50, 0.24, 0.16, [242, 248, 255], 0.94),
        (0.84, 0.58, 0.22, 0.18, [238, 246, 255], 0.90),
        (0.46, 0.74, 0.20, 0.12, [232, 242, 252], 0.82),
        (0.70, 0.38, 0.13, 0.10, [248, 252, 255], 0.90),
    ] {
        c.blend_ellipse(cx, cy, rx, ry, 0.16, col, a);
    }
    // Sunlit warm sandstone canyon ridge bottom-left & jagged mesa spur
    c.blend_rotated_ellipse(0.12, 0.78, 0.24, 0.30, 0.42, 0.035, [144, 102, 62], 0.98);
    c.blend_rotated_ellipse(0.20, 0.90, 0.24, 0.22, -0.22, 0.04, [66, 48, 34], 0.96);
    c.blend_rotated_ellipse(0.54, 0.98, 0.38, 0.14, 0.0, 0.05, [28, 22, 18], 0.98);
    c.blend_radial_glow(0.68, 0.44, 0.22, [255, 255, 255], 0.38);
}

/// CapCut 10.0 `Palm Dusk`: muted taupe-slate dusk sky & silhouetted feathery palm crown.
fn paint_palm_twilight(c: &mut PixelCanvas) {
    c.fill_bilinear_gradient(
        [118, 114, 124],
        [98, 94, 104],
        [90, 84, 94],
        [68, 64, 74],
    );
    c.blend_radial_glow(0.32, 0.44, 0.52, [162, 158, 166], 0.40);
    c.blend_ellipse(0.28, 0.70, 0.34, 0.12, 0.16, [136, 132, 140], 0.35);
    c.blend_segment(0.49, 0.38, 0.44, 1.0, 0.021, [32, 28, 32], 0.97);
    paint_feathery_palm_crown(c, 0.49, 0.34, 1.10, [32, 28, 32], [38, 34, 38]);
}

/// CapCut 10.0 `Coastal Drive`: glossy curved car A-pillar & side mirror framing azure palm sky.
fn paint_car_window_coast(c: &mut PixelCanvas) {
    c.fill_bilinear_gradient(
        [44, 140, 218],
        [72, 168, 236],
        [148, 214, 246],
        [172, 226, 250],
    );
    // Distant turquoise coast horizon + emerald palm crown outside window
    c.blend_ellipse(0.68, 0.88, 0.42, 0.14, 0.18, [224, 244, 252], 0.72);
    c.blend_segment(0.66, 0.70, 0.68, 1.0, 0.016, [34, 48, 34], 0.94);
    paint_feathery_palm_crown(c, 0.66, 0.72, 0.62, [24, 58, 38], [32, 74, 48]);
    // Warm tan-grey interior trim & dark glossy curved A-pillar + roof arch on left
    c.blend_rotated_ellipse(0.08, 0.50, 0.18, 0.66, -0.10, 0.025, [192, 174, 152], 0.98);
    c.fill_norm_rect(0.0, 0.0, 0.115, 1.0, [14, 16, 20], 0.98);
    c.fill_norm_rect(0.0, 0.0, 1.0, 0.065, [16, 18, 22], 0.96);
    c.blend_rotated_ellipse(0.24, 0.46, 0.11, 0.52, -0.14, 0.025, [18, 20, 24], 0.98);
    c.blend_segment(0.32, 0.06, 0.20, 0.96, 0.011, [82, 86, 94], 0.76);
    // Exterior side mirror silhouette & subtle specular highlight lower-left
    c.blend_rotated_ellipse(0.30, 0.86, 0.15, 0.14, -0.15, 0.03, [14, 16, 20], 0.98);
    c.blend_rotated_ellipse(0.28, 0.80, 0.08, 0.03, -0.15, 0.04, [64, 68, 76], 0.48);
}

fn paint_christmas_warm_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([22, 46, 34], bg_rgb, [14, 24, 20], [32, 22, 20]);
    for (cx, cy, r, col) in [
        (0.22, 0.24, 0.12, [246, 202, 108]),
        (0.76, 0.28, 0.11, [238, 128, 104]),
        (0.68, 0.72, 0.10, tint_rgb),
        (0.18, 0.66, 0.09, [252, 226, 152]),
    ] {
        c.blend_radial_glow(cx, cy, r, col, 0.72);
    }
    // Evergreen silhouette foreground bough + warm knit portrait
    c.blend_ellipse(0.84, 0.34, 0.24, 0.32, 0.08, [18, 52, 34], 0.84);
    c.blend_ellipse(0.46, 0.84, 0.34, 0.30, 0.05, [132, 34, 34], 0.92);
    c.blend_ellipse(0.46, 0.44, 0.15, 0.19, 0.04, [234, 198, 178], 0.96);
    c.blend_radial_glow(0.46, 0.42, 0.24, tint_rgb, 0.22);
}

fn paint_new_year_spark_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([26, 18, 42], bg_rgb, [14, 12, 24], [38, 22, 36]);
    c.blend_radial_glow(0.56, 0.34, 0.38, tint_rgb, 0.76);
    c.blend_radial_glow(0.56, 0.34, 0.16, [255, 244, 196], 0.88);
    for (dx, dy) in [
        (-0.24, -0.06),
        (0.24, -0.08),
        (-0.18, 0.18),
        (0.20, 0.16),
        (0.0, -0.22),
    ] {
        c.blend_segment(0.56, 0.34, 0.56 + dx, 0.34 + dy, 0.008, [255, 228, 138], 0.85);
    }
    c.blend_ellipse(0.42, 0.84, 0.32, 0.30, 0.05, [22, 18, 30], 0.95);
    c.blend_ellipse(0.42, 0.46, 0.14, 0.18, 0.04, [228, 186, 162], 0.95);
}

fn paint_food_editorial_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([196, 168, 136], tint_rgb, [132, 102, 78], bg_rgb);
    c.blend_radial_glow(0.28, 0.24, 0.48, [252, 238, 212], 0.55);
    // Plated ceramic dish top-down + warm roasted center & sprig accent
    c.blend_ellipse(0.50, 0.54, 0.34, 0.34, 0.04, [238, 232, 222], 0.96);
    c.blend_ellipse(0.50, 0.54, 0.25, 0.25, 0.05, [218, 210, 198], 0.92);
    c.blend_ellipse(0.48, 0.53, 0.15, 0.13, 0.05, [186, 114, 58], 0.95);
    c.blend_ellipse(0.56, 0.48, 0.07, 0.05, 0.04, [96, 144, 68], 0.90);
}

fn paint_night_neon_street_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([14, 20, 36], bg_rgb, [8, 10, 18], [18, 26, 44]);
    for (bx, bw, bh) in [(0.08, 0.22, 0.62), (0.36, 0.24, 0.78), (0.68, 0.24, 0.58)] {
        c.fill_norm_rect(bx, 1.0 - bh, bx + bw, 0.70, [14, 16, 24], 0.95);
    }
    // Neon signage & wet street reflections
    c.fill_norm_rect(0.40, 0.34, 0.56, 0.42, tint_rgb, 0.92);
    c.blend_radial_glow(0.48, 0.38, 0.30, tint_rgb, 0.58);
    c.blend_radial_glow(0.24, 0.52, 0.22, [242, 92, 164], 0.50);
    c.fill_norm_rect(0.0, 0.68, 1.0, 1.0, [12, 14, 22], 0.88);
    c.blend_ellipse(0.48, 0.82, 0.18, 0.08, 0.14, tint_rgb, 0.46);
    c.blend_ellipse(0.26, 0.84, 0.12, 0.06, 0.14, [242, 92, 164], 0.38);
}

fn paint_sunset_horizon_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([92, 74, 108], bg_rgb, tint_rgb, [246, 154, 96]);
    c.blend_radial_glow(0.50, 0.54, 0.34, [255, 224, 148], 0.86);
    c.blend_ellipse(0.50, 0.54, 0.10, 0.10, 0.04, [255, 244, 208], 0.94);
    // Layered dusk hills + ocean reflection shimmer
    c.blend_ellipse(0.24, 0.72, 0.42, 0.16, 0.06, [54, 38, 46], 0.92);
    c.blend_ellipse(0.78, 0.76, 0.40, 0.18, 0.06, [44, 30, 38], 0.94);
    c.fill_norm_rect(0.0, 0.68, 1.0, 1.0, [26, 20, 28], 0.86);
    c.blend_ellipse(0.50, 0.74, 0.14, 0.025, 0.08, [252, 198, 118], 0.65);
}

fn paint_monochrome_portrait_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    let luma_top = ((u16::from(tint_rgb[0]) + u16::from(tint_rgb[1]) + u16::from(tint_rgb[2])) / 3) as u8;
    let luma_bot = ((u16::from(bg_rgb[0]) + u16::from(bg_rgb[1]) + u16::from(bg_rgb[2])) / 3) as u8;
    let top_col = [luma_top.max(112), luma_top.max(112), luma_top.saturating_add(4).max(114)];
    let bot_col = [luma_bot.min(72), luma_bot.min(72), luma_bot.min(76)];
    c.fill_bilinear_gradient(top_col, [58, 60, 64], bot_col, [26, 28, 32]);
    c.blend_radial_glow(0.36, 0.36, 0.44, [232, 234, 238], 0.38);
    // Silver gelatin studio bust + chiaroscuro cheek modeling
    c.blend_ellipse(0.48, 0.88, 0.36, 0.32, 0.04, [18, 19, 22], 0.98);
    c.blend_ellipse(0.48, 0.56, 0.09, 0.14, 0.04, [172, 174, 178], 0.95);
    c.blend_ellipse(0.48, 0.32, 0.16, 0.20, 0.05, [218, 220, 224], 0.98);
    c.blend_ellipse(0.56, 0.34, 0.08, 0.14, 0.06, [84, 86, 92], 0.58);
}

fn paint_retro_film_cafe_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    c.fill_bilinear_gradient(tint_rgb, [168, 134, 102], bg_rgb, [76, 54, 42]);
    c.blend_radial_glow(0.30, 0.28, 0.46, [252, 228, 182], 0.58);
    // Warm sunlit window pane + wooden cafe tabletop + ceramic mug silhouette
    c.fill_norm_rect(0.14, 0.12, 0.52, 0.52, [242, 226, 196], 0.26);
    c.fill_norm_rect(0.0, 0.64, 1.0, 1.0, [68, 46, 34], 0.88);
    c.blend_ellipse(0.54, 0.52, 0.16, 0.20, 0.06, [224, 188, 158], 0.86);
    c.blend_ellipse(0.54, 0.82, 0.30, 0.24, 0.05, [48, 36, 30], 0.92);
    c.blend_ellipse(0.24, 0.72, 0.085, 0.07, 0.03, [228, 214, 192], 0.94);
}

fn paint_clean_4k_portrait_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([214, 228, 238], tint_rgb, bg_rgb, [168, 192, 208]);
    c.blend_radial_glow(0.46, 0.36, 0.44, [248, 252, 255], 0.62);
    // Crisp high-definition daylight bust + clean `4K` badge stamp upper-right
    c.blend_ellipse(0.48, 0.88, 0.34, 0.30, 0.04, [36, 46, 62], 0.94);
    c.blend_ellipse(0.48, 0.38, 0.16, 0.20, 0.04, [238, 206, 190], 0.98);
    c.blend_ellipse(0.48, 0.22, 0.19, 0.14, 0.06, [54, 42, 38], 0.92);
    c.fill_norm_rect(0.68, 0.08, 0.92, 0.21, [20, 24, 32], 0.74);
    c.draw_bitmap_word("4K", 0.80, 0.145, 0.014, [110, 238, 244], 0.95);
}

fn paint_landscape_scenic_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([68, 134, 212], tint_rgb, [168, 204, 232], bg_rgb);
    c.blend_ellipse(0.68, 0.26, 0.26, 0.10, 0.15, [242, 248, 255], 0.78);
    // Layered mountain ridges + pine valley reflection
    c.blend_rotated_ellipse(0.24, 0.62, 0.42, 0.20, 0.24, 0.05, [48, 72, 92], 0.92);
    c.blend_rotated_ellipse(0.76, 0.66, 0.44, 0.22, -0.22, 0.05, [34, 54, 72], 0.95);
    c.fill_norm_rect(0.0, 0.70, 1.0, 1.0, [24, 42, 52], 0.92);
    c.blend_ellipse(0.50, 0.84, 0.36, 0.06, 0.14, tint_rgb, 0.38);
}

fn paint_portrait_editorial_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    c.fill_bilinear_gradient(tint_rgb, bg_rgb, bg_rgb, [44, 42, 48]);
    c.blend_radial_glow(0.36, 0.36, 0.48, [246, 232, 220], 0.44);
    // Soft shallow-depth editorial bust with natural skin key light
    c.blend_ellipse(0.48, 0.90, 0.36, 0.32, 0.04, [30, 32, 40], 0.96);
    c.blend_ellipse(0.48, 0.56, 0.09, 0.14, 0.04, [202, 168, 152], 0.98);
    c.blend_ellipse(0.48, 0.28, 0.22, 0.24, 0.06, [52, 34, 30], 0.95);
    c.blend_ellipse(0.48, 0.32, 0.155, 0.195, 0.04, [228, 194, 178], 0.98);
    c.blend_ellipse(0.43, 0.29, 0.025, 0.015, 0.02, [46, 36, 34], 0.82);
    c.blend_ellipse(0.53, 0.29, 0.025, 0.015, 0.02, [46, 36, 34], 0.82);
}

fn paint_beach_coastal_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([96, 178, 224], tint_rgb, [122, 196, 218], [86, 166, 192]);
    // White cresting surf foam over golden beach shoreline
    c.fill_norm_rect(0.0, 0.42, 1.0, 0.50, [238, 246, 250], 0.78);
    c.fill_norm_rect(0.0, 0.50, 1.0, 1.0, [226, 206, 172], 0.96);
    c.blend_ellipse(0.56, 0.72, 0.48, 0.22, 0.20, bg_rgb, 0.28);
    paint_feathery_palm_crown(c, 0.14, 0.18, 0.78, [34, 62, 42], [44, 78, 52]);
}

fn paint_film_halation_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([52, 44, 42], bg_rgb, [24, 20, 22], [36, 26, 24]);
    // Warm amber halation highlight glow on left frame edge (35mm print bleed)
    c.blend_radial_glow(0.18, 0.36, 0.36, [238, 128, 86], 0.48);
    c.blend_radial_glow(0.52, 0.38, 0.42, tint_rgb, 0.38);
    c.blend_ellipse(0.52, 0.86, 0.34, 0.30, 0.05, [22, 18, 20], 0.96);
    c.blend_ellipse(0.52, 0.40, 0.15, 0.19, 0.04, [212, 178, 158], 0.94);
    c.blend_ellipse(0.52, 0.24, 0.19, 0.15, 0.06, [38, 28, 26], 0.92);
}

fn paint_creamy_soft_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([238, 228, 218], tint_rgb, bg_rgb, [202, 186, 172]);
    c.blend_radial_glow(0.34, 0.30, 0.56, [255, 248, 240], 0.68);
    // Airy cream knitwear bust & rosy pastel skin illumination
    c.blend_ellipse(0.48, 0.90, 0.38, 0.30, 0.05, [228, 216, 202], 0.95);
    c.blend_ellipse(0.48, 0.56, 0.09, 0.14, 0.04, [238, 204, 188], 0.98);
    c.blend_ellipse(0.48, 0.32, 0.16, 0.20, 0.05, [242, 210, 196], 0.98);
    c.blend_ellipse(0.48, 0.20, 0.20, 0.14, 0.06, [118, 92, 76], 0.88);
}

fn paint_flash_portrait_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], tint_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([34, 34, 42], bg_rgb, [16, 16, 22], [24, 24, 32]);
    // Direct front point-and-shoot flash burst centered behind subject
    c.blend_radial_glow(0.48, 0.38, 0.44, tint_rgb, 0.78);
    c.blend_radial_glow(0.48, 0.38, 0.22, [255, 250, 252], 0.64);
    c.blend_ellipse(0.50, 0.88, 0.34, 0.30, 0.04, [18, 18, 24], 0.98);
    c.blend_ellipse(0.48, 0.40, 0.15, 0.19, 0.04, [238, 212, 202], 0.98);
    c.blend_ellipse(0.48, 0.24, 0.19, 0.14, 0.05, [26, 24, 30], 0.96);
}

fn paint_color_grade_scene(
    c: &mut PixelCanvas,
    grade: FilterColorGradeKind,
    bg_rgb: [u8; 3],
    tint_rgb: [u8; 3],
) {
    match grade {
        FilterColorGradeKind::Monochrome | FilterColorGradeKind::DigitalNoir => {
            paint_monochrome_portrait_scene(c, bg_rgb, tint_rgb);
        }
        FilterColorGradeKind::NightNeon => {
            paint_night_neon_street_scene(c, bg_rgb, tint_rgb);
        }
        FilterColorGradeKind::WarmSun | FilterColorGradeKind::WarmCream => {
            paint_creamy_soft_scene(c, bg_rgb, tint_rgb);
        }
        FilterColorGradeKind::Early2000s | FilterColorGradeKind::FlashStudio => {
            paint_flash_portrait_scene(c, bg_rgb, tint_rgb);
        }
        FilterColorGradeKind::TealFilm | FilterColorGradeKind::CoolMint => {
            paint_portrait_editorial_scene(c, bg_rgb, tint_rgb);
        }
        FilterColorGradeKind::VintageGrain | FilterColorGradeKind::RetroCcd => {
            paint_retro_film_cafe_scene(c, bg_rgb, tint_rgb);
        }
        FilterColorGradeKind::LowKeyStark => {
            paint_film_halation_scene(c, bg_rgb, tint_rgb);
        }
        FilterColorGradeKind::VibrantPop => {
            paint_beach_coastal_scene(c, bg_rgb, tint_rgb);
        }
    }
}
