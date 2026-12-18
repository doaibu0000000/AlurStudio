//! Pure-Rust supersampled portrait RGBA poster generator and texture cache
//! for CapCut 10.0 Panel 1 `Templates` cards (`144x224` portrait posters).

use eframe::egui::{self, Rect};
use timeline::TemplateItemSpec;

use super::thumb_canvas::{paint_cached_rgba_thumbnail_dims, PixelCanvas};

/// Default rasterized dimensions (`144x224`, ~1:1.56 ratio) for CapCut `Templates` cards.
pub(super) const TEMPLATE_THUMB_W: usize = 144;
pub(super) const TEMPLATE_THUMB_H: usize = 224;

/// Renders the cached `144x224` RGBA raster poster for a `TemplateItemSpec` inside `rect`.
pub(super) fn paint_template_raster_thumbnail(
    ui: &egui::Ui,
    rect: Rect,
    spec: &TemplateItemSpec,
    uv: Rect,
) {
    paint_cached_rgba_thumbnail_dims(
        ui,
        rect,
        uv,
        "ed_template_thumb_cache",
        "ed_tpl_thumb_",
        spec.id,
        TEMPLATE_THUMB_W,
        TEMPLATE_THUMB_H,
        || rasterize_template_thumb_rgba(spec, TEMPLATE_THUMB_W, TEMPLATE_THUMB_H),
    );
}

/// Builds a portrait RGBA poster buffer (`width * height * 4`) with rounded corners
/// for a CapCut 10.0 `TemplateItemSpec`.
pub(super) fn rasterize_template_thumb_rgba(
    spec: &TemplateItemSpec,
    width: usize,
    height: usize,
) -> Vec<u8> {
    let mut canvas = PixelCanvas::new_rect(width, height);
    paint_base_poster_scene(&mut canvas, spec.bg_rgb, spec.accent_rgb);
    canvas.apply_bottom_vignette(0.24);
    canvas.apply_subtle_film_grain(2);
    canvas.apply_rounded_corners(width as f32 * 0.068);
    canvas.rgba
}

fn paint_base_poster_scene(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    let top_r = [
        bg_rgb[0].saturating_add(24),
        bg_rgb[1].saturating_add(24),
        bg_rgb[2].saturating_add(28),
    ];
    let bot_r = [
        bg_rgb[0].saturating_sub(24),
        bg_rgb[1].saturating_sub(24),
        bg_rgb[2].saturating_sub(20),
    ];
    c.fill_bilinear_gradient(top_r, bg_rgb, bg_rgb, bot_r);
    c.blend_radial_glow(0.48, 0.36, 0.52, accent_rgb, 0.44);
    c.blend_ellipse(0.50, 0.86, 0.34, 0.24, 0.05, [28, 30, 38], 0.92);
    c.blend_ellipse(0.50, 0.42, 0.16, 0.14, 0.04, [222, 188, 170], 0.94);
}

#[cfg(test)]
mod tests {
    use super::*;
    use timeline::TEMPLATE_CATALOG_PRIMARY;

    #[test]
    fn template_thumbs_canvas_renders_rounded_portrait_rgba_cleanly() {
        let rgba = rasterize_template_thumb_rgba(
            &TEMPLATE_CATALOG_PRIMARY[0],
            TEMPLATE_THUMB_W,
            TEMPLATE_THUMB_H,
        );
        assert_eq!(rgba.len(), TEMPLATE_THUMB_W * TEMPLATE_THUMB_H * 4);
        assert_eq!(rgba[3], 0);
        let center_idx =
            ((TEMPLATE_THUMB_H / 2) * TEMPLATE_THUMB_W + TEMPLATE_THUMB_W / 2) * 4;
        assert_eq!(rgba[center_idx + 3], 255);
    }
}
