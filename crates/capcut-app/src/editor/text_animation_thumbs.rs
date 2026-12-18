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
        TextAnimationCardVisual::PhantomSmoke
        | TextAnimationCardVisual::SoakedIn
        | TextAnimationCardVisual::ThunderSmoke
        | TextAnimationCardVisual::GlitchBlock
        | TextAnimationCardVisual::GradualReveal
        | TextAnimationCardVisual::FractureWave
        | TextAnimationCardVisual::CrossGlitter
        | TextAnimationCardVisual::Typewriter
        | TextAnimationCardVisual::FireSpark
        | TextAnimationCardVisual::NeonGlow
        | TextAnimationCardVisual::WaveSweep
        | TextAnimationCardVisual::OrbitSpin
        | TextAnimationCardVisual::ClassicMotion => {
            paint_anim_dark_studio_base(&mut canvas, accent);
        }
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
