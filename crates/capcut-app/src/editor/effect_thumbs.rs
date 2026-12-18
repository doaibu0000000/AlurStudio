//! Pure-Rust supersampled RGBA thumbnail generator and texture cache
//! for CapCut 10.0 Panel 1 `Effects` (`Video effects` & `Body effects`) cards.

use std::collections::HashMap;

use eframe::egui::{self, Color32, ColorImage, Rect, TextureHandle, TextureOptions};
use timeline::{EffectItemSpec, EffectVisualMotif};

use super::thumb_canvas::PixelCanvas;

/// Default rasterized edge size for CapCut `Effects` thumbnail cache entries.
pub(super) const EFFECT_THUMB_SIZE: usize = 144;

#[derive(Clone, Default)]
struct EffectThumbCache {
    textures: HashMap<&'static str, TextureHandle>,
}

fn cache_id() -> egui::Id {
    egui::Id::NULL.with("ed_effect_thumb_cache")
}

/// Renders the cached 144x144 RGBA raster thumbnail for an `EffectItemSpec` inside `rect`.
pub(super) fn paint_effect_raster_thumbnail(
    ui: &egui::Ui,
    rect: Rect,
    spec: &EffectItemSpec,
    uv: Rect,
) {
    if !rect.is_positive() {
        return;
    }
    let ctx = ui.ctx();
    let tex_id = {
        let mut cache = ctx
            .data(|d| d.get_temp::<EffectThumbCache>(cache_id()))
            .unwrap_or_default();
        let tex = cache.textures.entry(spec.id).or_insert_with(|| {
            let rgba = rasterize_effect_thumb_rgba(spec, EFFECT_THUMB_SIZE);
            let image = ColorImage::from_rgba_unmultiplied([EFFECT_THUMB_SIZE, EFFECT_THUMB_SIZE], &rgba);
            ctx.load_texture(format!("ed_fx_thumb_{}", spec.id), image, TextureOptions::LINEAR)
        });
        let id = tex.id();
        ctx.data_mut(|d| d.insert_temp(cache_id(), cache));
        id
    };
    ui.painter().image(tex_id, rect, uv, Color32::WHITE);
}

/// Builds a square RGBA thumbnail buffer (`size * size * 4`) with rounded corners
/// for a CapCut 10.0 `EffectItemSpec`.
pub(super) fn rasterize_effect_thumb_rgba(spec: &EffectItemSpec, size: usize) -> Vec<u8> {
    let mut canvas = PixelCanvas::new(size);
    match spec.motif {
        EffectVisualMotif::CoolAuraBlur => {
            paint_blue_studio_sunglasses_portrait(&mut canvas);
            canvas.blend_radial_glow(0.46, 0.34, 0.46, [156, 184, 240], 0.24);
        }
        EffectVisualMotif::DotGridHalftone => {
            paint_blue_studio_sunglasses_portrait(&mut canvas);
            canvas.apply_halftone_dot_grid(5.6, 1.4, [212, 222, 238], 0.42);
        }
        EffectVisualMotif::GlitchTapePortrait => {
            paint_cyan_studio_denim_portrait(&mut canvas);
            canvas.apply_rgb_edge_split(2, 0.34);
        }
        EffectVisualMotif::RainbowErrorGlitch => {
            paint_cyan_studio_denim_portrait(&mut canvas);
            paint_rainbow_error_datamosh(&mut canvas);
        }
        EffectVisualMotif::WetCherryStain => {
            paint_blue_studio_sunglasses_portrait(&mut canvas);
            canvas.blend_radial_glow(0.68, 0.42, 0.48, [126, 18, 36], 0.56);
            canvas.blend_radial_glow(0.60, 0.24, 0.34, [158, 36, 52], 0.36);
            canvas.blend_radial_glow(0.54, 0.72, 0.38, [104, 18, 34], 0.28);
        }
        EffectVisualMotif::LaserNexusSkyline => {
            paint_laser_nexus_manhattan_skyline(&mut canvas);
        }
        EffectVisualMotif::PortraitGlow => {
            paint_red_safelight_portrait(&mut canvas, spec.accent_rgb);
        }
        EffectVisualMotif::GoldSparks | EffectVisualMotif::NeonSparkle => {
            paint_gold_sparks_portrait(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        EffectVisualMotif::ButterbearFrame => {
            paint_butterbear_frame_scene(&mut canvas, spec.accent_rgb);
        }
        EffectVisualMotif::FashionFullBody => {
            paint_white_studio_editorial(&mut canvas);
        }
        EffectVisualMotif::CityscapeSunset => {
            paint_golden_skyline_scene(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        EffectVisualMotif::SuperSpot | EffectVisualMotif::HaloBlur => {
            paint_spotlight_halo_portrait(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        EffectVisualMotif::ColorizeBw => {
            paint_colorize_bw_split_portrait(&mut canvas, spec.accent_rgb);
        }
        EffectVisualMotif::RetroFilmStrip
        | EffectVisualMotif::WarmFilmGrain
        | EffectVisualMotif::RetroMotion => {
            paint_retro_film_frame_scene(&mut canvas, spec.bg_rgb, spec.accent_rgb, spec.motif);
        }
        EffectVisualMotif::EarthZoom | EffectVisualMotif::Zoom3d => {
            paint_zoom_depth_scene(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        EffectVisualMotif::AutoVelocity => {
            paint_auto_velocity_motion_scene(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        EffectVisualMotif::PinkBandSplit
        | EffectVisualMotif::ClockCloneSplit
        | EffectVisualMotif::RecolorSlash => {
            paint_split_screen_scene(&mut canvas, spec.bg_rgb, spec.accent_rgb, spec.motif);
        }
        EffectVisualMotif::GlitchScanlines => {
            paint_glitch_scanlines_portrait(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        EffectVisualMotif::ComicHalftone => {
            paint_comic_halftone_pop(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        EffectVisualMotif::GlowingBodyLines
        | EffectVisualMotif::ElectricStorm
        | EffectVisualMotif::StrokeOutline => {
            paint_body_neon_lines_scene(&mut canvas, spec.bg_rgb, spec.accent_rgb, spec.motif);
        }
        EffectVisualMotif::HallucinationSplit => {
            paint_body_hallucination_scene(&mut canvas, spec.bg_rgb);
        }
        EffectVisualMotif::SuperpowersEnergy => {
            paint_body_superpowers_scene(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        EffectVisualMotif::SelfieFlash
        | EffectVisualMotif::SelfieHearts
        | EffectVisualMotif::SelfieLove => {
            paint_selfie_portrait_scene(&mut canvas, spec.bg_rgb, spec.accent_rgb, spec.motif);
        }
        EffectVisualMotif::EmbarrassedFace
        | EffectVisualMotif::BigMouth
        | EffectVisualMotif::BigHead => {
            paint_funny_face_scene(&mut canvas, spec.bg_rgb, spec.accent_rgb, spec.motif);
        }
        EffectVisualMotif::PugMask
        | EffectVisualMotif::StylizedAvatarMan
        | EffectVisualMotif::PiggyMask => {
            paint_avatar_mask_scene(&mut canvas, spec.bg_rgb, spec.accent_rgb, spec.motif);
        }
    }
    canvas.apply_bottom_vignette(0.24);
    canvas.apply_subtle_film_grain(2);
    canvas.apply_rounded_corners(size as f32 * 0.072);
    canvas.rgba
}

/// Shared CapCut 10.0 blue-backdrop side-profile portrait with raised hand and sunglasses.
pub(super) fn paint_blue_studio_sunglasses_portrait(c: &mut PixelCanvas) {
    c.fill_bilinear_gradient(
        [86, 142, 202],
        [66, 118, 178],
        [62, 108, 166],
        [44, 82, 134],
    );
    c.blend_radial_glow(0.32, 0.44, 0.52, [132, 182, 232], 0.34);

    // Rich voluminous curly dark espresso hair mass flowing right down past shoulder.
    for (cx, cy, rx, ry, rot) in [
        (0.56, 0.28, 0.20, 0.16, 0.10),
        (0.72, 0.44, 0.17, 0.22, -0.18),
        (0.78, 0.64, 0.14, 0.22, -0.10),
        (0.68, 0.80, 0.14, 0.18, 0.08),
    ] {
        c.blend_rotated_ellipse(cx, cy, rx, ry, rot, 0.06, [18, 16, 20], 0.96);
    }

    // Profile neck & jawline turned left in soft bronze studio key light.
    c.blend_rotated_ellipse(0.46, 0.54, 0.085, 0.14, 0.10, 0.03, [156, 116, 92], 0.98);
    c.blend_rotated_ellipse(0.43, 0.35, 0.14, 0.16, -0.06, 0.03, [188, 144, 116], 0.99);
    // Ear & cheek shadow nuance
    c.blend_ellipse(0.53, 0.38, 0.032, 0.055, 0.025, [152, 112, 88], 0.90);

    // Ice-lavender fitted long-sleeve top & bent left arm raised over crown.
    c.blend_rotated_ellipse(0.46, 0.88, 0.26, 0.32, 0.05, 0.04, [184, 198, 218], 0.99);
    c.blend_rotated_ellipse(0.58, 0.86, 0.16, 0.28, 0.12, 0.05, [132, 146, 168], 0.92);
    // Upper arm + bent forearm cradling hair
    c.blend_segment(0.28, 0.72, 0.10, 0.36, 0.058, [196, 208, 226], 0.99);
    c.blend_segment(0.10, 0.36, 0.44, 0.19, 0.052, [202, 214, 232], 0.99);
    c.blend_rotated_ellipse(0.48, 0.20, 0.07, 0.035, 0.12, 0.03, [184, 140, 112], 0.96);

    // Slim retro dark sunglasses angled across left profile bridge.
    c.blend_segment(0.30, 0.31, 0.44, 0.30, 0.024, [14, 14, 18], 0.98);
    c.blend_segment(0.44, 0.30, 0.52, 0.33, 0.010, [22, 22, 28], 0.94);
    c.blend_ellipse(0.36, 0.305, 0.05, 0.022, 0.015, [28, 32, 42], 0.88);
    c.blend_ellipse(0.36, 0.42, 0.03, 0.012, 0.015, [138, 86, 78], 0.85);
}

/// Shared CapCut 10.0 cyan-studio young man portrait (sunglasses & denim overshirt).
pub(super) fn paint_cyan_studio_denim_portrait(c: &mut PixelCanvas) {
    c.fill_bilinear_gradient(
        [42, 168, 198],
        [72, 204, 226],
        [28, 126, 158],
        [44, 158, 188],
    );
    c.blend_radial_glow(0.62, 0.24, 0.56, [118, 228, 242], 0.36);

    // Denim overshirt shoulders + white crewneck undershirt triangle.
    c.blend_rotated_ellipse(0.49, 0.90, 0.38, 0.34, -0.04, 0.04, [66, 82, 120], 0.99);
    c.blend_rotated_ellipse(0.64, 0.92, 0.24, 0.30, 0.14, 0.05, [48, 60, 92], 0.96);
    c.blend_segment(0.32, 0.64, 0.44, 1.0, 0.025, [88, 106, 146], 0.85);
    c.blend_segment(0.62, 0.60, 0.56, 1.0, 0.025, [54, 68, 102], 0.88);
    // White inner tee V
    c.blend_ellipse(0.49, 0.68, 0.075, 0.14, 0.025, [216, 222, 232], 0.98);
    // Neck & downward-tilted jawline
    c.blend_ellipse(0.46, 0.53, 0.08, 0.12, 0.03, [116, 76, 56], 0.99);
    c.blend_rotated_ellipse(0.42, 0.35, 0.135, 0.165, 0.08, 0.035, [140, 94, 70], 0.99);
    // Subtle cheek shade + dark locks top-bun hair silhouette
    c.blend_ellipse(0.46, 0.36, 0.06, 0.11, 0.05, [96, 62, 46], 0.44);
    c.blend_ellipse(0.43, 0.19, 0.14, 0.11, 0.05, [18, 16, 20], 0.98);
    c.blend_rotated_ellipse(0.44, 0.10, 0.055, 0.065, -0.18, 0.04, [16, 14, 18], 0.96);
    // Dark slim sunglasses angled slightly down
    c.blend_segment(0.28, 0.35, 0.46, 0.34, 0.026, [12, 12, 16], 0.98);
    c.blend_ellipse(0.34, 0.35, 0.048, 0.024, 0.015, [24, 28, 36], 0.90);
    c.blend_ellipse(0.44, 0.34, 0.042, 0.022, 0.015, [24, 28, 36], 0.90);
}

fn paint_rainbow_error_datamosh(c: &mut PixelCanvas) {
    // Glowing neon green digital corruption block band across lower 38% of frame.
    c.fill_norm_rect(0.0, 0.62, 1.0, 1.0, [74, 246, 88], 0.88);
    c.blend_radial_glow(0.34, 0.72, 0.36, [162, 255, 134], 0.62);
    c.blend_radial_glow(0.76, 0.82, 0.30, [48, 232, 114], 0.56);
    for (x0, y0, x1, y1, col, a) in [
        (0.04, 0.62, 0.34, 0.72, [144, 255, 132], 0.92),
        (0.38, 0.65, 0.68, 0.78, [86, 252, 98], 0.90),
        (0.12, 0.75, 0.24, 0.84, [24, 72, 34], 0.85),
        (0.26, 0.79, 0.33, 0.86, [238, 86, 178], 0.78),
        (0.56, 0.72, 0.65, 0.80, [42, 198, 212], 0.82),
        (0.06, 0.86, 0.28, 0.96, [22, 54, 42], 0.74),
        (0.42, 0.86, 0.60, 0.96, [18, 92, 58], 0.76),
        (0.68, 0.68, 0.92, 0.82, [94, 252, 116], 0.88),
        (0.72, 0.82, 0.94, 0.95, [32, 174, 86], 0.82),
    ] {
        c.fill_norm_rect(x0, y0, x1, y1, col, a);
    }
    c.apply_rgb_edge_split(3, 0.45);
}

fn paint_laser_nexus_manhattan_skyline(c: &mut PixelCanvas) {
    // Pastel periwinkle twilight sky warming into soft apricot-pink at the city horizon.
    c.fill_bilinear_gradient(
        [136, 152, 192],
        [152, 166, 202],
        [232, 196, 182],
        [218, 178, 170],
    );
    c.blend_radial_glow(0.52, 0.48, 0.54, [244, 212, 194], 0.48);

    // Distant twilight towers
    for (x0, y0, x1, col) in [
        (0.02, 0.48, 0.14, [106, 108, 126]),
        (0.16, 0.44, 0.27, [98, 102, 120]),
        (0.30, 0.40, 0.40, [88, 94, 114]),
        (0.46, 0.46, 0.58, [96, 100, 118]),
        (0.60, 0.50, 0.70, [104, 106, 124]),
        (0.84, 0.48, 0.98, [92, 96, 114]),
    ] {
        c.fill_norm_rect(x0, y0, x1, 0.92, col, 0.88);
    }

    // Iconic Art-Deco Empire State setback silhouette + tapering needle spire right-of-center.
    c.fill_norm_rect(0.71, 0.44, 0.84, 1.0, [58, 62, 78], 0.98);
    c.fill_norm_rect(0.735, 0.34, 0.815, 0.45, [66, 70, 88], 0.98);
    c.fill_norm_rect(0.758, 0.29, 0.792, 0.35, [76, 80, 98], 0.98);
    c.blend_segment(0.775, 0.18, 0.775, 0.29, 0.006, [92, 94, 110], 0.96);

    // Midground dark slate city towers & fine sunlit glass edges.
    for (x0, y0, x1, col) in [
        (0.00, 0.62, 0.12, [44, 48, 62]),
        (0.11, 0.56, 0.22, [52, 56, 72]),
        (0.24, 0.64, 0.34, [48, 52, 66]),
        (0.36, 0.48, 0.49, [42, 46, 62]),
        (0.50, 0.58, 0.64, [50, 54, 68]),
        (0.64, 0.60, 0.74, [38, 42, 56]),
        (0.83, 0.58, 0.96, [44, 48, 62]),
    ] {
        c.fill_norm_rect(x0, y0, x1, 1.0, col, 0.96);
    }

    // Subtle city window specks + dusk neon horizon mist.
    for row in 0..8 {
        let wy = 0.56 + (row as f32) * 0.048;
        for col_i in 0..10 {
            let wx = 0.05 + (col_i as f32) * 0.095 + ((row % 2) as f32) * 0.025;
            c.fill_norm_rect(wx, wy, wx + 0.014, wy + 0.012, [238, 212, 186], 0.42);
        }
    }
}

fn paint_red_safelight_portrait(c: &mut PixelCanvas, accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([28, 36, 56], [84, 24, 28], [16, 18, 28], [128, 30, 34]);
    c.blend_radial_glow(0.68, 0.34, 0.56, accent_rgb, 0.72);
    c.blend_ellipse(0.46, 0.90, 0.36, 0.32, 0.04, [24, 16, 20], 0.96);
    c.blend_ellipse(0.46, 0.40, 0.15, 0.19, 0.04, [212, 134, 126], 0.96);
    c.blend_ellipse(0.54, 0.40, 0.08, 0.14, 0.06, accent_rgb, 0.44);
    c.blend_ellipse(0.44, 0.24, 0.19, 0.13, 0.06, [34, 18, 22], 0.94);
}

fn paint_gold_sparks_portrait(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient(bg_rgb, [168, 124, 72], [58, 44, 38], [88, 62, 46]);
    c.blend_radial_glow(0.50, 0.42, 0.54, accent_rgb, 0.38);
    c.blend_ellipse(0.48, 0.88, 0.34, 0.30, 0.05, [32, 24, 24], 0.94);
    c.blend_ellipse(0.48, 0.42, 0.14, 0.18, 0.04, [224, 186, 162], 0.95);
    for (sx, sy, sr, sa) in [
        (0.22, 0.24, 0.08, 0.85),
        (0.76, 0.22, 0.09, 0.88),
        (0.32, 0.56, 0.06, 0.72),
        (0.72, 0.62, 0.075, 0.82),
        (0.52, 0.18, 0.065, 0.78),
        (0.18, 0.74, 0.055, 0.68),
    ] {
        c.blend_radial_glow(sx, sy, sr * 1.6, accent_rgb, sa * 0.55);
        c.blend_ellipse(sx, sy, sr * 0.24, sr * 0.24, 0.04, [255, 248, 208], sa);
    }
}

fn paint_butterbear_frame_scene(c: &mut PixelCanvas, accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([245, 224, 198], [234, 208, 178], [218, 188, 158], [202, 172, 142]);
    // Cozy warm cream border framing sunlit portrait center
    c.fill_norm_rect(0.10, 0.10, 0.90, 0.90, [250, 238, 220], 0.82);
    c.fill_norm_rect(0.16, 0.16, 0.84, 0.84, [196, 168, 142], 0.92);
    c.blend_ellipse(0.48, 0.80, 0.26, 0.22, 0.05, [238, 224, 204], 0.94);
    c.blend_ellipse(0.48, 0.44, 0.13, 0.16, 0.04, [236, 202, 184], 0.96);
    // Warm golden bear badge accent top-right
    c.blend_ellipse(0.72, 0.21, 0.032, 0.032, 0.02, accent_rgb, 0.94);
    c.blend_ellipse(0.80, 0.21, 0.032, 0.032, 0.02, accent_rgb, 0.94);
    c.blend_ellipse(0.76, 0.26, 0.065, 0.058, 0.02, accent_rgb, 0.98);
    c.blend_ellipse(0.76, 0.275, 0.026, 0.020, 0.02, [252, 236, 212], 0.95);
}

fn paint_white_studio_editorial(c: &mut PixelCanvas) {
    c.fill_bilinear_gradient([224, 228, 234], [206, 212, 220], [192, 198, 208], [174, 180, 192]);
    c.blend_radial_glow(0.48, 0.36, 0.56, [248, 250, 255], 0.64);
    c.blend_ellipse(0.48, 0.92, 0.32, 0.34, 0.04, [32, 36, 44], 0.96);
    c.blend_ellipse(0.48, 0.58, 0.075, 0.12, 0.03, [212, 178, 162], 0.98);
    c.blend_ellipse(0.48, 0.34, 0.135, 0.175, 0.04, [232, 198, 182], 0.98);
    c.blend_ellipse(0.48, 0.20, 0.175, 0.12, 0.05, [38, 34, 38], 0.94);
}

fn paint_golden_skyline_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([86, 78, 108], bg_rgb, accent_rgb, [246, 172, 98]);
    c.blend_radial_glow(0.44, 0.38, 0.44, [255, 224, 148], 0.78);
    c.blend_ellipse(0.44, 0.36, 0.09, 0.09, 0.04, [255, 246, 204], 0.92);
    for (x0, y0, x1, col) in [
        (0.06, 0.58, 0.22, [34, 32, 44]),
        (0.24, 0.42, 0.42, [28, 26, 38]),
        (0.44, 0.48, 0.62, [36, 34, 46]),
        (0.64, 0.54, 0.86, [26, 24, 36]),
    ] {
        c.fill_norm_rect(x0, y0, x1, 1.0, col, 0.96);
    }
}

fn paint_spotlight_halo_portrait(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([20, 22, 28], bg_rgb, [14, 16, 22], [32, 34, 42]);
    c.blend_radial_glow(0.48, 0.38, 0.50, accent_rgb, 0.68);
    c.blend_radial_glow(0.48, 0.36, 0.24, [255, 248, 234], 0.56);
    c.blend_ellipse(0.48, 0.90, 0.34, 0.30, 0.05, [22, 24, 30], 0.96);
    c.blend_ellipse(0.48, 0.40, 0.145, 0.185, 0.04, [228, 198, 182], 0.96);
}

fn paint_colorize_bw_split_portrait(c: &mut PixelCanvas, accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([56, 58, 62], accent_rgb, [32, 34, 38], [46, 52, 62]);
    c.fill_norm_rect(0.0, 0.0, 0.5, 1.0, [42, 44, 48], 0.72);
    c.blend_ellipse(0.48, 0.88, 0.32, 0.28, 0.04, [24, 26, 30], 0.96);
    c.blend_ellipse(0.48, 0.40, 0.14, 0.18, 0.04, [216, 184, 168], 0.96);
    c.fill_norm_rect(0.0, 0.0, 0.5, 1.0, [132, 134, 138], 0.32);
    c.blend_segment(0.5, 0.06, 0.5, 0.94, 0.008, [238, 242, 248], 0.78);
}

fn paint_retro_film_frame_scene(
    c: &mut PixelCanvas,
    bg_rgb: [u8; 3],
    accent_rgb: [u8; 3],
    motif: EffectVisualMotif,
) {
    c.fill_bilinear_gradient([36, 32, 36], bg_rgb, [24, 22, 24], [48, 42, 38]);
    c.blend_radial_glow(0.48, 0.44, 0.48, accent_rgb, 0.46);
    c.blend_ellipse(0.48, 0.88, 0.32, 0.28, 0.05, [28, 24, 24], 0.94);
    c.blend_ellipse(0.48, 0.42, 0.14, 0.18, 0.04, [224, 186, 162], 0.96);
    if matches!(motif, EffectVisualMotif::RetroMotion) {
        c.blend_ellipse(0.58, 0.42, 0.14, 0.18, 0.08, accent_rgb, 0.30);
    }
    // Classic 35mm dark sprocket margins & warm perforations
    c.fill_norm_rect(0.0, 0.0, 0.12, 1.0, [14, 14, 16], 0.92);
    c.fill_norm_rect(0.88, 0.0, 1.0, 1.0, [14, 14, 16], 0.92);
    for sy in [0.14, 0.36, 0.58, 0.80] {
        c.fill_norm_rect(0.03, sy, 0.09, sy + 0.08, accent_rgb, 0.82);
        c.fill_norm_rect(0.91, sy, 0.97, sy + 0.08, accent_rgb, 0.82);
    }
    if matches!(motif, EffectVisualMotif::WarmFilmGrain) {
        c.apply_subtle_film_grain(5);
    }
}

fn paint_zoom_depth_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([22, 34, 62], bg_rgb, [16, 24, 46], [54, 72, 108]);
    c.blend_radial_glow(0.50, 0.44, 0.52, accent_rgb, 0.58);
    for rad_deg in [0.0_f32, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0] {
        let rad = rad_deg.to_radians();
        c.blend_segment(
            0.50 + rad.cos() * 0.22,
            0.46 + rad.sin() * 0.22,
            0.50 + rad.cos() * 0.46,
            0.46 + rad.sin() * 0.46,
            0.010,
            accent_rgb,
            0.52,
        );
    }
    c.blend_ellipse(0.50, 0.46, 0.22, 0.22, 0.05, [218, 228, 244], 0.36);
    c.blend_ellipse(0.48, 0.86, 0.30, 0.24, 0.05, [24, 28, 40], 0.92);
    c.blend_ellipse(0.48, 0.44, 0.13, 0.17, 0.04, [224, 192, 174], 0.96);
}

fn paint_auto_velocity_motion_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient(bg_rgb, [34, 44, 58], [28, 32, 42], [20, 26, 36]);
    c.blend_radial_glow(0.52, 0.46, 0.46, accent_rgb, 0.44);
    for (y0, y1) in [(0.24, 0.18), (0.48, 0.40), (0.72, 0.64)] {
        c.blend_segment(0.08, y0, 0.92, y1, 0.014, accent_rgb, 0.78);
    }
    c.blend_ellipse(0.50, 0.86, 0.30, 0.26, 0.05, [30, 32, 40], 0.92);
    c.blend_ellipse(0.50, 0.44, 0.13, 0.17, 0.04, [220, 186, 168], 0.94);
}

fn paint_split_screen_scene(
    c: &mut PixelCanvas,
    bg_rgb: [u8; 3],
    accent_rgb: [u8; 3],
    motif: EffectVisualMotif,
) {
    c.fill_bilinear_gradient(bg_rgb, accent_rgb, [44, 56, 72], bg_rgb);
    c.blend_ellipse(0.48, 0.88, 0.32, 0.28, 0.05, [28, 32, 42], 0.94);
    c.blend_ellipse(0.48, 0.42, 0.14, 0.18, 0.04, [224, 188, 170], 0.95);
    match motif {
        EffectVisualMotif::PinkBandSplit => {
            c.fill_norm_rect(0.0, 0.41, 1.0, 0.57, accent_rgb, 0.74);
        }
        EffectVisualMotif::ClockCloneSplit => {
            c.blend_ellipse(0.32, 0.44, 0.11, 0.15, 0.04, [224, 188, 170], 0.48);
            c.blend_segment(0.50, 0.06, 0.50, 0.94, 0.010, accent_rgb, 0.86);
        }
        _ => {
            c.blend_segment(0.14, 0.10, 0.86, 0.90, 0.016, accent_rgb, 0.90);
        }
    }
}

fn paint_glitch_scanlines_portrait(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([24, 28, 44], bg_rgb, [18, 22, 36], [36, 30, 52]);
    c.blend_ellipse(0.48, 0.88, 0.32, 0.28, 0.04, [26, 28, 42], 0.94);
    c.blend_ellipse(0.48, 0.42, 0.14, 0.18, 0.04, [218, 186, 172], 0.95);
    for (y0, x0, x1, col) in [
        (0.24, 0.12, 0.84, [246, 72, 128]),
        (0.40, 0.18, 0.90, accent_rgb),
        (0.58, 0.08, 0.76, [246, 72, 128]),
        (0.74, 0.22, 0.88, accent_rgb),
    ] {
        c.fill_norm_rect(x0, y0, x1, y0 + 0.045, col, 0.68);
    }
    c.apply_rgb_edge_split(4, 0.55);
}

fn paint_comic_halftone_pop(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([94, 62, 142], bg_rgb, accent_rgb, [118, 74, 152]);
    c.blend_radial_glow(0.48, 0.42, 0.44, accent_rgb, 0.52);
    c.blend_ellipse(0.48, 0.88, 0.34, 0.30, 0.02, [28, 24, 46], 0.96);
    c.blend_ellipse(0.48, 0.42, 0.15, 0.19, 0.02, [242, 206, 174], 0.98);
    c.apply_halftone_dot_grid(8.2, 2.2, accent_rgb, 0.34);
}

fn paint_body_neon_lines_scene(
    c: &mut PixelCanvas,
    bg_rgb: [u8; 3],
    accent_rgb: [u8; 3],
    motif: EffectVisualMotif,
) {
    c.fill_bilinear_gradient([22, 24, 42], bg_rgb, [14, 16, 28], [26, 28, 48]);
    c.blend_radial_glow(0.50, 0.44, 0.48, accent_rgb, 0.48);
    // Neon outer aura rim around dancing silhouette
    c.blend_ellipse(0.50, 0.86, 0.28, 0.28, 0.06, accent_rgb, 0.55);
    c.blend_ellipse(0.50, 0.86, 0.23, 0.25, 0.04, [34, 38, 52], 0.96);
    c.blend_ellipse(0.50, 0.38, 0.14, 0.16, 0.05, accent_rgb, 0.65);
    c.blend_ellipse(0.50, 0.38, 0.11, 0.13, 0.03, [232, 212, 198], 0.95);
    c.blend_segment(0.20, 0.68, 0.82, 0.24, 0.016, accent_rgb, 0.88);
    if matches!(motif, EffectVisualMotif::ElectricStorm) {
        c.blend_segment(0.28, 0.24, 0.72, 0.74, 0.012, [214, 248, 255], 0.85);
    }
}

fn paint_body_hallucination_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([22, 24, 34], bg_rgb, [16, 18, 26], [30, 26, 40]);
    c.blend_ellipse(0.41, 0.52, 0.22, 0.34, 0.05, [0, 212, 224], 0.54);
    c.blend_ellipse(0.59, 0.52, 0.22, 0.34, 0.05, [244, 92, 168], 0.54);
    c.blend_ellipse(0.50, 0.86, 0.28, 0.26, 0.04, [28, 30, 38], 0.94);
    c.blend_ellipse(0.50, 0.42, 0.13, 0.17, 0.04, [232, 228, 236], 0.96);
}

fn paint_body_superpowers_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([28, 22, 18], bg_rgb, [18, 14, 14], [46, 30, 20]);
    c.blend_radial_glow(0.50, 0.46, 0.54, accent_rgb, 0.68);
    c.blend_radial_glow(0.50, 0.46, 0.26, [255, 244, 198], 0.72);
    c.blend_ellipse(0.50, 0.88, 0.28, 0.26, 0.05, [24, 20, 22], 0.94);
    c.blend_ellipse(0.50, 0.42, 0.125, 0.165, 0.04, [236, 206, 188], 0.96);
}

fn paint_selfie_portrait_scene(
    c: &mut PixelCanvas,
    bg_rgb: [u8; 3],
    accent_rgb: [u8; 3],
    motif: EffectVisualMotif,
) {
    c.fill_bilinear_gradient(bg_rgb, [68, 56, 72], [38, 34, 44], [52, 42, 56]);
    c.blend_radial_glow(0.50, 0.40, 0.50, accent_rgb, 0.44);
    c.blend_ellipse(0.50, 0.90, 0.34, 0.30, 0.04, [38, 34, 42], 0.95);
    c.blend_ellipse(0.50, 0.44, 0.15, 0.19, 0.04, [232, 198, 182], 0.98);
    if matches!(motif, EffectVisualMotif::SelfieHearts | EffectVisualMotif::SelfieLove) {
        for (hx, hy, hr) in [(0.26, 0.24, 0.048), (0.74, 0.26, 0.044), (0.34, 0.48, 0.028)] {
            c.blend_radial_glow(hx, hy, hr * 1.8, accent_rgb, 0.45);
            c.blend_ellipse(hx, hy, hr, hr, 0.03, accent_rgb, 0.92);
        }
    } else {
        c.blend_radial_glow(0.50, 0.36, 0.34, [255, 250, 242], 0.54);
    }
}

fn paint_funny_face_scene(
    c: &mut PixelCanvas,
    bg_rgb: [u8; 3],
    accent_rgb: [u8; 3],
    motif: EffectVisualMotif,
) {
    c.fill_bilinear_gradient(bg_rgb, [74, 70, 82], [44, 42, 48], [32, 30, 36]);
    let head_r = if matches!(motif, EffectVisualMotif::BigHead) { 0.22 } else { 0.17 };
    c.blend_ellipse(0.50, 0.88, 0.30, 0.24, 0.05, [34, 34, 42], 0.95);
    c.blend_ellipse(0.50, 0.45, head_r, head_r * 1.15, 0.04, [232, 196, 176], 0.98);
    c.blend_ellipse(0.41, 0.41, 0.032, 0.032, 0.015, [36, 30, 28], 0.95);
    c.blend_ellipse(0.59, 0.41, 0.032, 0.032, 0.015, [36, 30, 28], 0.95);
    let mouth_h = if matches!(motif, EffectVisualMotif::BigMouth) { 0.068 } else { 0.032 };
    c.blend_ellipse(0.50, 0.55, 0.078, mouth_h, 0.02, accent_rgb, 0.94);
}

fn paint_avatar_mask_scene(
    c: &mut PixelCanvas,
    bg_rgb: [u8; 3],
    accent_rgb: [u8; 3],
    motif: EffectVisualMotif,
) {
    c.fill_bilinear_gradient(bg_rgb, [72, 70, 78], [46, 46, 52], [34, 34, 40]);
    c.blend_ellipse(0.50, 0.90, 0.32, 0.26, 0.05, [32, 34, 40], 0.95);
    match motif {
        EffectVisualMotif::PugMask => {
            c.blend_ellipse(0.28, 0.36, 0.08, 0.11, 0.03, [46, 36, 32], 0.96);
            c.blend_ellipse(0.72, 0.36, 0.08, 0.11, 0.03, [46, 36, 32], 0.96);
            c.blend_ellipse(0.50, 0.46, 0.21, 0.20, 0.04, accent_rgb, 0.98);
            c.blend_ellipse(0.50, 0.52, 0.095, 0.075, 0.03, [58, 46, 42], 0.96);
        }
        EffectVisualMotif::PiggyMask => {
            c.blend_ellipse(0.32, 0.26, 0.07, 0.08, 0.03, accent_rgb, 0.96);
            c.blend_ellipse(0.68, 0.26, 0.07, 0.08, 0.03, accent_rgb, 0.96);
            c.blend_ellipse(0.50, 0.48, 0.21, 0.20, 0.04, accent_rgb, 0.98);
            c.blend_ellipse(0.50, 0.52, 0.078, 0.055, 0.025, [228, 146, 154], 0.96);
        }
        EffectVisualMotif::StylizedAvatarMan | _ => {
            c.blend_ellipse(0.50, 0.34, 0.20, 0.17, 0.04, accent_rgb, 0.96);
            c.blend_ellipse(0.50, 0.48, 0.17, 0.19, 0.04, [232, 198, 178], 0.98);
            c.blend_ellipse(0.43, 0.46, 0.028, 0.024, 0.015, [32, 32, 42], 0.94);
            c.blend_ellipse(0.57, 0.46, 0.028, 0.024, 0.015, [32, 32, 42], 0.94);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use timeline::{all_effect_presets, VIDEO_EFFECT_CATALOG};

    #[test]
    fn effect_thumbs_canvas_renders_rounded_rgba_cleanly() {
        let spider = rasterize_effect_thumb_rgba(&VIDEO_EFFECT_CATALOG[0], EFFECT_THUMB_SIZE);
        let glitch = rasterize_effect_thumb_rgba(&VIDEO_EFFECT_CATALOG[1], EFFECT_THUMB_SIZE);
        let cherry = rasterize_effect_thumb_rgba(&VIDEO_EFFECT_CATALOG[2], EFFECT_THUMB_SIZE);
        let nexus = rasterize_effect_thumb_rgba(&VIDEO_EFFECT_CATALOG[3], EFFECT_THUMB_SIZE);
        let rainbow = rasterize_effect_thumb_rgba(&VIDEO_EFFECT_CATALOG[4], EFFECT_THUMB_SIZE);
        let dot_grid = rasterize_effect_thumb_rgba(&VIDEO_EFFECT_CATALOG[5], EFFECT_THUMB_SIZE);
        assert_eq!(spider.len(), EFFECT_THUMB_SIZE * EFFECT_THUMB_SIZE * 4);
        assert_ne!(spider, dot_grid);
        assert_ne!(spider, cherry);
        assert_ne!(cherry, nexus);
        assert_ne!(glitch, rainbow);
        // Rainbow Error lower glitch band has strong green channel dominance.
        let band_idx = ((EFFECT_THUMB_SIZE * 3 / 4) * EFFECT_THUMB_SIZE + EFFECT_THUMB_SIZE / 2) * 4;
        assert!(rainbow[band_idx + 1] > rainbow[band_idx]);
        assert_eq!(spider[3], 0);
        let center_idx = ((EFFECT_THUMB_SIZE / 2) * EFFECT_THUMB_SIZE + EFFECT_THUMB_SIZE / 2) * 4;
        assert_eq!(spider[center_idx + 3], 255);
        for spec in all_effect_presets() {
            let rgba = rasterize_effect_thumb_rgba(spec, EFFECT_THUMB_SIZE);
            assert_eq!(rgba.len(), EFFECT_THUMB_SIZE * EFFECT_THUMB_SIZE * 4);
            assert_eq!(rgba[center_idx + 3], 255);
        }
    }
}
