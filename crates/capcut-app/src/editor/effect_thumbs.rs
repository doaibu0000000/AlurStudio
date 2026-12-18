//! Pure-Rust supersampled RGBA thumbnail generator and texture cache
//! for CapCut 10.0 Panel 1 `Effects` (`Video effects` & `Body effects`) cards.

use std::collections::HashMap;

use eframe::egui::{self, Color32, ColorImage, Rect, TextureHandle, TextureOptions};
use timeline::EffectItemSpec;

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
    paint_base_studio_backdrop(&mut canvas, spec.bg_rgb, spec.accent_rgb);
    canvas.apply_bottom_vignette(0.24);
    canvas.apply_subtle_film_grain(2);
    canvas.apply_rounded_corners(size as f32 * 0.072);
    canvas.rgba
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
        let rgba = rasterize_effect_thumb_rgba(&VIDEO_EFFECT_CATALOG[0], EFFECT_THUMB_SIZE);
        assert_eq!(rgba.len(), EFFECT_THUMB_SIZE * EFFECT_THUMB_SIZE * 4);
        assert_eq!(rgba[3], 0);
        let center_idx = ((EFFECT_THUMB_SIZE / 2) * EFFECT_THUMB_SIZE + EFFECT_THUMB_SIZE / 2) * 4;
        assert_eq!(rgba[center_idx + 3], 255);
    }
}
