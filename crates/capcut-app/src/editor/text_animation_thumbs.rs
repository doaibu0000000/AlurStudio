//! Pure-Rust supersampled RGBA card backdrop generator and texture cache
//! for CapCut 10.0 `Animation` (`In | Out | Loop`) gallery cards (`128x124`).

use capcut_core::editor::TextAnimationPanelMetrics;
use eframe::egui::{self, Rect};
use timeline::{TextAnimationCardVisual, TextAnimationSpec};

use super::thumb_canvas::{paint_cached_rgba_thumbnail_dims, PixelCanvas};

/// Default rasterized dimensions (`128x124`) for CapCut `Animation` cards.
pub(super) const TEXT_ANIM_THUMB_W: usize = TextAnimationPanelMetrics::CARD_THUMB_W;
pub(super) const TEXT_ANIM_THUMB_H: usize = TextAnimationPanelMetrics::CARD_THUMB_H;

/// Renders the cached `128x124` RGBA backdrop artwork for a `TextAnimationSpec` inside `rect`.
pub(super) fn paint_text_animation_raster_bg(
    ui: &egui::Ui,
    rect: Rect,
    spec: &TextAnimationSpec,
    uv: Rect,
) {
    paint_cached_rgba_thumbnail_dims(
        ui,
        rect,
        uv,
        "ed_text_anim_thumb_cache",
        "ed_anim_thumb_",
        spec.id,
        TEXT_ANIM_THUMB_W,
        TEXT_ANIM_THUMB_H,
        || rasterize_text_anim_thumb_rgba(spec, TEXT_ANIM_THUMB_W, TEXT_ANIM_THUMB_H),
    );
}

/// Builds a rounded RGBA card backdrop buffer (`width * height * 4`) for a `TextAnimationSpec`.
pub(super) fn rasterize_text_anim_thumb_rgba(
    spec: &TextAnimationSpec,
    width: usize,
    height: usize,
) -> Vec<u8> {
    let mut canvas = PixelCanvas::new_rect(width, height);
    let accent = [spec.accent_rgba[0], spec.accent_rgba[1], spec.accent_rgba[2]];
    match spec.card_visual() {
        TextAnimationCardVisual::PhantomSmoke => paint_phantom_smoke_bg(&mut canvas),
        TextAnimationCardVisual::SoakedIn => paint_soaked_in_bg(&mut canvas),
        TextAnimationCardVisual::ThunderSmoke => paint_thunder_smoke_bg(&mut canvas, accent),
        TextAnimationCardVisual::GlitchBlock => paint_glitch_block_bg(&mut canvas, accent),
        TextAnimationCardVisual::GradualReveal => paint_gradual_reveal_bg(&mut canvas),
        TextAnimationCardVisual::FractureWave => paint_fracture_wave_bg(&mut canvas, accent),
        TextAnimationCardVisual::CrossGlitter => paint_cross_glitter_bg(&mut canvas),
        TextAnimationCardVisual::Typewriter => paint_typewriter_bg(&mut canvas, accent),
        TextAnimationCardVisual::FireSpark => paint_fire_spark_bg(&mut canvas, accent),
        TextAnimationCardVisual::NeonGlow => paint_neon_glow_bg(&mut canvas, accent),
        TextAnimationCardVisual::WaveSweep => paint_wave_sweep_bg(&mut canvas, accent),
        TextAnimationCardVisual::OrbitSpin => paint_orbit_spin_bg(&mut canvas, accent),
        TextAnimationCardVisual::ClassicMotion => paint_anim_dark_studio_base(&mut canvas, accent),
    }
    canvas.apply_bottom_vignette(0.28);
    canvas.apply_rounded_corners(8.0);
    canvas.rgba
}

/// Base CapCut 10.0 dark neutral animation studio card canvas with subtle ambient glow.
pub(super) fn paint_anim_dark_studio_base(canvas: &mut PixelCanvas, accent: [u8; 3]) {
    canvas.fill_vertical_gradient([36, 37, 42], [28, 29, 33]);
    canvas.blend_radial_glow(0.50, 0.44, 0.46, accent, 0.20);
}

/// Ghostly diagonal vapor plumes matching CapCut `Phantom Smoke` (`Phan...moke`).
fn paint_phantom_smoke_bg(canvas: &mut PixelCanvas) {
    canvas.fill_vertical_gradient([26, 27, 32], [18, 19, 23]);
    canvas.blend_rotated_ellipse(0.38, 0.44, 0.42, 0.14, -0.22, 0.10, [196, 206, 218], 0.28);
    canvas.blend_rotated_ellipse(0.64, 0.36, 0.36, 0.12, 0.18, 0.12, [224, 230, 238], 0.34);
    canvas.blend_radial_glow(0.52, 0.44, 0.34, [236, 240, 248], 0.24);
    canvas.blend_segment(0.18, 0.56, 0.84, 0.32, 0.045, [212, 220, 232], 0.22);
}

/// Deep liquid ink pool behind crisp neutral typography matching CapCut `Soaked In`.
fn paint_soaked_in_bg(canvas: &mut PixelCanvas) {
    canvas.fill_vertical_gradient([34, 35, 39], [20, 21, 24]);
    canvas.blend_radial_glow(0.50, 0.42, 0.36, [120, 126, 138], 0.22);
    canvas.blend_ellipse(0.50, 0.48, 0.34, 0.18, 0.08, [16, 17, 20], 0.32);
}

/// Violet thundercloud swirl matching CapCut `Thunder Smoke` (`Thun...moke`).
fn paint_thunder_smoke_bg(canvas: &mut PixelCanvas, accent: [u8; 3]) {
    canvas.fill_vertical_gradient([22, 16, 32], [12, 10, 18]);
    canvas.blend_radial_glow(0.56, 0.38, 0.44, accent, 0.48);
    canvas.blend_rotated_ellipse(0.46, 0.36, 0.34, 0.22, -0.35, 0.10, [148, 92, 232], 0.42);
    canvas.blend_rotated_ellipse(0.60, 0.46, 0.32, 0.20, 0.40, 0.12, [196, 148, 255], 0.34);
    canvas.blend_segment(0.28, 0.62, 0.68, 0.26, 0.015, [224, 198, 255], 0.28);
}

/// Horizontal glitch shear bars + chromatic split matching CapCut `Glitch Block`.
fn paint_glitch_block_bg(canvas: &mut PixelCanvas, accent: [u8; 3]) {
    paint_anim_dark_studio_base(canvas, accent);
    for (x0, y0, x1, y1, col, alpha) in [
        (0.14, 0.25, 0.84, 0.30, [92, 224, 248], 0.20),
        (0.12, 0.43, 0.88, 0.47, [242, 246, 255], 0.30),
        (0.16, 0.56, 0.86, 0.61, [242, 74, 138], 0.24),
    ] {
        canvas.fill_norm_rect(x0, y0, x1, y1, col, alpha);
    }
    canvas.apply_rgb_edge_split(3, 0.45);
}

/// Left-to-right tonal veil matching CapCut `Gradual Reveal` (`Gradu...eveal`).
fn paint_gradual_reveal_bg(canvas: &mut PixelCanvas) {
    canvas.fill_bilinear_gradient([22, 23, 27], [52, 54, 60], [18, 19, 23], [40, 42, 48]);
    canvas.blend_radial_glow(0.66, 0.44, 0.44, [218, 224, 236], 0.22);
}

/// Diagonal light wave sweep across dark glass matching CapCut `Fracture Wave` (`Fract... Wave`).
fn paint_fracture_wave_bg(canvas: &mut PixelCanvas, accent: [u8; 3]) {
    canvas.fill_vertical_gradient([30, 32, 37], [22, 23, 27]);
    canvas.blend_rotated_ellipse(0.52, 0.42, 0.44, 0.14, -0.32, 0.08, accent, 0.26);
    canvas.blend_segment(0.14, 0.64, 0.86, 0.24, 0.025, [244, 248, 255], 0.34);
    canvas.blend_segment(0.18, 0.72, 0.82, 0.34, 0.015, [196, 212, 236], 0.22);
}

/// Fine white glitter particle swarm matching CapCut `Cross Glitter`.
fn paint_cross_glitter_bg(canvas: &mut PixelCanvas) {
    canvas.fill_vertical_gradient([29, 30, 35], [22, 23, 27]);
    canvas.blend_radial_glow(0.32, 0.42, 0.34, [238, 242, 252], 0.20);
    for (x, y, r, alpha) in [
        (0.17, 0.25, 0.008, 0.90),
        (0.21, 0.29, 0.010, 0.95),
        (0.25, 0.27, 0.007, 0.85),
        (0.29, 0.33, 0.009, 0.92),
        (0.18, 0.36, 0.008, 0.80),
        (0.24, 0.38, 0.011, 0.94),
        (0.31, 0.40, 0.008, 0.88),
        (0.36, 0.37, 0.009, 0.92),
        (0.20, 0.44, 0.007, 0.78),
        (0.27, 0.45, 0.010, 0.95),
        (0.33, 0.47, 0.008, 0.90),
        (0.39, 0.44, 0.010, 0.94),
        (0.45, 0.42, 0.007, 0.86),
        (0.23, 0.51, 0.009, 0.85),
        (0.30, 0.52, 0.008, 0.92),
        (0.36, 0.54, 0.011, 0.96),
        (0.42, 0.51, 0.008, 0.88),
        (0.48, 0.49, 0.009, 0.90),
        (0.54, 0.46, 0.007, 0.78),
        (0.27, 0.58, 0.008, 0.82),
        (0.34, 0.59, 0.010, 0.92),
        (0.40, 0.58, 0.008, 0.88),
        (0.46, 0.56, 0.009, 0.90),
        (0.52, 0.55, 0.008, 0.84),
        (0.38, 0.64, 0.008, 0.76),
        (0.44, 0.62, 0.010, 0.86),
        (0.50, 0.61, 0.008, 0.82),
        (0.57, 0.58, 0.009, 0.78),
    ] {
        canvas.blend_ellipse(x, y, r, r, 0.10, [246, 249, 255], alpha);
    }
    canvas.blend_segment(0.18, 0.30, 0.56, 0.60, 0.007, [236, 242, 254], 0.28);
}

/// Crisp typewriter key-glow backdrop.
fn paint_typewriter_bg(canvas: &mut PixelCanvas, accent: [u8; 3]) {
    paint_anim_dark_studio_base(canvas, accent);
    canvas.fill_norm_rect(0.18, 0.26, 0.82, 0.64, [24, 25, 30], 0.55);
}

/// Ember spark shower & warm radiance.
fn paint_fire_spark_bg(canvas: &mut PixelCanvas, accent: [u8; 3]) {
    canvas.fill_vertical_gradient([34, 24, 24], [20, 14, 14]);
    canvas.blend_radial_glow(0.50, 0.62, 0.44, accent, 0.34);
    for (x, y) in [(0.26, 0.24), (0.48, 0.18), (0.72, 0.26), (0.62, 0.40)] {
        canvas.blend_ellipse(x, y, 0.016, 0.016, 0.08, accent, 0.85);
    }
}

/// Neon tube glow & dual halo backdrop.
fn paint_neon_glow_bg(canvas: &mut PixelCanvas, accent: [u8; 3]) {
    paint_anim_dark_studio_base(canvas, accent);
    canvas.blend_radial_glow(0.50, 0.44, 0.40, accent, 0.36);
}

/// Ocean wave sweep crest.
fn paint_wave_sweep_bg(canvas: &mut PixelCanvas, accent: [u8; 3]) {
    paint_anim_dark_studio_base(canvas, accent);
    canvas.blend_segment(0.12, 0.62, 0.50, 0.44, 0.022, accent, 0.34);
    canvas.blend_segment(0.50, 0.44, 0.88, 0.58, 0.022, accent, 0.34);
    canvas.blend_rotated_ellipse(0.50, 0.48, 0.36, 0.10, -0.14, 0.08, accent, 0.16);
}

/// Orbital halo ring backdrop.
fn paint_orbit_spin_bg(canvas: &mut PixelCanvas, accent: [u8; 3]) {
    paint_anim_dark_studio_base(canvas, accent);
    canvas.blend_ellipse(0.50, 0.44, 0.34, 0.24, 0.04, accent, 0.22);
    canvas.blend_ellipse(0.50, 0.44, 0.22, 0.16, 0.04, accent, 0.14);
    canvas.blend_ellipse(0.78, 0.44, 0.025, 0.025, 0.06, accent, 0.88);
    canvas.blend_ellipse(0.22, 0.44, 0.018, 0.018, 0.06, accent, 0.46);
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use timeline::TEXT_ANIMATION_PRESETS;

    use super::*;

    #[test]
    fn text_animation_thumbs_render_rounded_hero_backdrops_uniquely() {
        assert_eq!(TEXT_ANIM_THUMB_W, 128);
        assert_eq!(TEXT_ANIM_THUMB_H, 124);

        let center_idx = ((TEXT_ANIM_THUMB_H / 2) * TEXT_ANIM_THUMB_W + (TEXT_ANIM_THUMB_W / 2)) * 4;
        let mut hero_buffers = HashSet::new();
        let mut all_visuals = HashSet::new();

        for (idx, spec) in TEXT_ANIMATION_PRESETS.iter().enumerate() {
            let rgba = rasterize_text_anim_thumb_rgba(spec, TEXT_ANIM_THUMB_W, TEXT_ANIM_THUMB_H);
            assert_eq!(rgba.len(), TEXT_ANIM_THUMB_W * TEXT_ANIM_THUMB_H * 4);
            assert_eq!(rgba[3], 0, "top-left corner must be transparent for {}", spec.id);
            assert_eq!(rgba[center_idx + 3], 255, "center pixel must be opaque for {}", spec.id);
            all_visuals.insert(spec.card_visual());
            if idx < 7 {
                assert!(
                    hero_buffers.insert(rgba),
                    "hero card {} must produce unique backdrop buffer",
                    spec.id
                );
            }
        }

        assert_eq!(hero_buffers.len(), 7);
        assert!(all_visuals.len() >= 10);
    }
}
