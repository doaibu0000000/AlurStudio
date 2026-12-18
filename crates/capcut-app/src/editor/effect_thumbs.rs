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
        _ => {
            paint_base_studio_backdrop(&mut canvas, spec.bg_rgb, spec.accent_rgb);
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

fn paint_base_studio_backdrop(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    let top_l = [
        bg_rgb[0].saturating_add(22),
        bg_rgb[1].saturating_add(24),
        bg_rgb[2].saturating_add(26),
    ];
    let bot_r = [
        bg_rgb[0].saturating_sub(24),
        bg_rgb[1].saturating_sub(24),
        bg_rgb[2].saturating_sub(20),
    ];
    c.fill_bilinear_gradient(top_l, bg_rgb, bg_rgb, bot_r);
    c.blend_radial_glow(0.46, 0.38, 0.42, accent_rgb, 0.42);
    c.blend_ellipse(0.48, 0.88, 0.32, 0.28, 0.05, [28, 30, 38], 0.92);
    c.blend_ellipse(0.48, 0.40, 0.14, 0.18, 0.04, [218, 186, 170], 0.95);
}

#[cfg(test)]
mod tests {
    use super::*;
    use timeline::VIDEO_EFFECT_CATALOG;

    #[test]
    fn effect_thumbs_canvas_renders_rounded_rgba_cleanly() {
        let spider = rasterize_effect_thumb_rgba(&VIDEO_EFFECT_CATALOG[0], EFFECT_THUMB_SIZE);
        let glitch = rasterize_effect_thumb_rgba(&VIDEO_EFFECT_CATALOG[1], EFFECT_THUMB_SIZE);
        let rainbow = rasterize_effect_thumb_rgba(&VIDEO_EFFECT_CATALOG[4], EFFECT_THUMB_SIZE);
        let dot_grid = rasterize_effect_thumb_rgba(&VIDEO_EFFECT_CATALOG[5], EFFECT_THUMB_SIZE);
        assert_eq!(spider.len(), EFFECT_THUMB_SIZE * EFFECT_THUMB_SIZE * 4);
        assert_ne!(spider, dot_grid);
        assert_ne!(glitch, rainbow);
        // Rainbow Error lower glitch band has strong green channel dominance.
        let band_idx = ((EFFECT_THUMB_SIZE * 3 / 4) * EFFECT_THUMB_SIZE + EFFECT_THUMB_SIZE / 2) * 4;
        assert!(rainbow[band_idx + 1] > rainbow[band_idx]);
        assert_eq!(spider[3], 0);
        let center_idx = ((EFFECT_THUMB_SIZE / 2) * EFFECT_THUMB_SIZE + EFFECT_THUMB_SIZE / 2) * 4;
        assert_eq!(spider[center_idx + 3], 255);
    }
}
