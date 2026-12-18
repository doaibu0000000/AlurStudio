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
        TextAnimationCardVisual::GlitchBlock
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
