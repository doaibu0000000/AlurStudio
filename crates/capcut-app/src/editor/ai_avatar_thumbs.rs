//! Pure-Rust supersampled portrait RGBA studio avatar generator and texture cache
//! for CapCut 10.0 `AI avatar` cards (`144x208` vertical portrait posters).

use capcut_core::editor::AiAvatarPanelMetrics;
use eframe::egui::{self, Rect};
use timeline::{AiAvatarPortraitStyle, AiAvatarPresetSpec};

use super::thumb_canvas::{paint_cached_rgba_thumbnail_dims, PixelCanvas};

/// Default rasterized dimensions (`144x208`) for CapCut `AI avatar` cards.
pub(super) const AI_AVATAR_THUMB_W: usize = AiAvatarPanelMetrics::CARD_THUMB_W;
pub(super) const AI_AVATAR_THUMB_H: usize = AiAvatarPanelMetrics::CARD_THUMB_H;

/// Renders the cached `144x208` RGBA portrait thumbnail for an `AiAvatarPresetSpec` inside `rect`.
pub(super) fn paint_ai_avatar_raster_thumbnail(
    ui: &egui::Ui,
    rect: Rect,
    spec: &AiAvatarPresetSpec,
    uv: Rect,
) {
    paint_cached_rgba_thumbnail_dims(
        ui,
        rect,
        uv,
        "ed_ai_avatar_thumb_cache",
        "ed_av_thumb_",
        spec.id,
        AI_AVATAR_THUMB_W,
        AI_AVATAR_THUMB_H,
        || rasterize_ai_avatar_thumb_rgba(spec, AI_AVATAR_THUMB_W, AI_AVATAR_THUMB_H),
    );
}

/// Builds a portrait RGBA buffer (`width * height * 4`) with rounded corners
/// for a CapCut 10.0 `AiAvatarPresetSpec`.
pub(super) fn rasterize_ai_avatar_thumb_rgba(
    spec: &AiAvatarPresetSpec,
    width: usize,
    height: usize,
) -> Vec<u8> {
    let mut canvas = PixelCanvas::new_rect(width, height);
    match spec.portrait_style {
        AiAvatarPortraitStyle::ParkBraidsHoodie
        | AiAvatarPortraitStyle::IndoorHijabSage
        | AiAvatarPortraitStyle::NeonGamingStream
        | AiAvatarPortraitStyle::DaylightWindowStudio
        | AiAvatarPortraitStyle::ExecutiveLaptop
        | AiAvatarPortraitStyle::Academic3D
        | AiAvatarPortraitStyle::OutdoorWalking
        | AiAvatarPortraitStyle::ClassicPresenter => {
            paint_studio_presenter_base(&mut canvas, spec);
        }
    }
    canvas.apply_bottom_vignette(0.24);
    canvas.apply_rounded_corners(10.0);
    canvas.rgba
}

/// Shared studio portrait base composition (shoulders, neck shading, soft facial oval,
/// brows, eyes, nose bridge, and lip shading) for `AI avatar` cards.
pub(super) fn paint_studio_presenter_base(canvas: &mut PixelCanvas, spec: &AiAvatarPresetSpec) {
    let top_bg = [
        spec.bg_rgb[0].saturating_add(16),
        spec.bg_rgb[1].saturating_add(18),
        spec.bg_rgb[2].saturating_add(20),
    ];
    let bot_bg = [
        spec.bg_rgb[0].saturating_sub(18),
        spec.bg_rgb[1].saturating_sub(18),
        spec.bg_rgb[2].saturating_sub(16),
    ];
    canvas.fill_vertical_gradient(top_bg, bot_bg);
    canvas.blend_radial_glow(0.46, 0.28, 0.45, [245, 240, 228], 0.14);

    // Back hair volume before shoulders/face.
    if spec.female && !spec.has_hijab {
        canvas.blend_ellipse(0.50, 0.42, 0.28, 0.25, 0.04, spec.hair_rgb, 0.96);
    }

    // Shoulders / torso garment.
    canvas.blend_ellipse(0.50, 0.92, 0.42, 0.34, 0.03, spec.outfit_rgb, 0.98);
    let shade = [
        spec.outfit_rgb[0].saturating_sub(26),
        spec.outfit_rgb[1].saturating_sub(26),
        spec.outfit_rgb[2].saturating_sub(24),
    ];
    canvas.blend_ellipse(0.50, 0.98, 0.38, 0.24, 0.05, shade, 0.45);

    // Neck + subtle chin cast shadow.
    canvas.blend_ellipse(0.50, 0.56, 0.11, 0.11, 0.02, spec.skin_rgb, 1.0);
    canvas.blend_ellipse(
        0.50,
        0.51,
        0.10,
        0.045,
        0.03,
        [
            spec.skin_rgb[0].saturating_sub(48),
            spec.skin_rgb[1].saturating_sub(46),
            spec.skin_rgb[2].saturating_sub(42),
        ],
        0.48,
    );

    paint_studio_face_features(canvas, spec, 0.50, 0.36, 1.0);
}

/// Paints studio-lit facial anatomy (jaw oval, cheeks, eyes, brows, nose shadow, lips,
/// hair crown/hijab frame, and glasses) centered at `(cx, cy)`.
pub(super) fn paint_studio_face_features(
    canvas: &mut PixelCanvas,
    spec: &AiAvatarPresetSpec,
    cx: f32,
    cy: f32,
    scale: f32,
) {
    let skin = spec.skin_rgb;
    let skin_warm = [
        skin[0].saturating_sub(24),
        skin[1].saturating_sub(28),
        skin[2].saturating_sub(26),
    ];
    let rx = 0.185 * scale;
    let ry = 0.165 * scale;

    if spec.has_hijab {
        canvas.blend_ellipse(cx, cy - 0.01 * scale, rx * 1.48, ry * 1.38, 0.03, spec.hair_rgb, 0.99);
        canvas.blend_ellipse(
            cx,
            cy + 0.18 * scale,
            rx * 1.56,
            ry * 1.34,
            0.04,
            [
                spec.hair_rgb[0].saturating_sub(14),
                spec.hair_rgb[1].saturating_sub(14),
                spec.hair_rgb[2].saturating_sub(12),
            ],
            0.96,
        );
    }

    // Face oval + warm jaw shadow + sunlit cheek highlight.
    canvas.blend_ellipse(cx, cy, rx, ry, 0.025, skin, 1.0);
    canvas.blend_ellipse(cx, cy + ry * 0.62, rx * 0.72, ry * 0.36, 0.06, skin_warm, 0.35);
    canvas.blend_radial_glow(cx - 0.03 * scale, cy - 0.02 * scale, rx * 0.85, [255, 232, 214], 0.16);
    canvas.blend_ellipse(
        cx - 0.075 * scale,
        cy + 0.03 * scale,
        0.045 * scale,
        0.028 * scale,
        0.08,
        [218, 128, 118],
        0.22,
    );
    canvas.blend_ellipse(
        cx + 0.075 * scale,
        cy + 0.03 * scale,
        0.045 * scale,
        0.028 * scale,
        0.08,
        [218, 128, 118],
        0.22,
    );

    if !spec.has_hijab {
        canvas.blend_ellipse(cx, cy - ry * 0.68, rx * 1.04, ry * 0.56, 0.03, spec.hair_rgb, 0.98);
        if spec.female {
            canvas.blend_ellipse(cx - rx * 0.82, cy - ry * 0.12, rx * 0.32, ry * 0.92, 0.03, spec.hair_rgb, 0.96);
            canvas.blend_ellipse(cx + rx * 0.82, cy - ry * 0.12, rx * 0.32, ry * 0.92, 0.03, spec.hair_rgb, 0.96);
        }
    }

    // Eyebrows, scleras, irises, nose contour, and natural lips.
    let brow_col = if spec.has_hijab { [34, 28, 28] } else { spec.hair_rgb };
    let eye_y = cy - 0.014 * scale;
    let lx = cx - 0.068 * scale;
    let rx_eye = cx + 0.068 * scale;
    canvas.blend_segment(lx - 0.032 * scale, eye_y - 0.034 * scale, lx + 0.028 * scale, eye_y - 0.038 * scale, 0.008 * scale, brow_col, 0.88);
    canvas.blend_segment(rx_eye - 0.028 * scale, eye_y - 0.038 * scale, rx_eye + 0.032 * scale, eye_y - 0.034 * scale, 0.008 * scale, brow_col, 0.88);

    for ex in [lx, rx_eye] {
        canvas.blend_ellipse(ex, eye_y, 0.028 * scale, 0.014 * scale, 0.02, [242, 238, 234], 0.95);
        canvas.blend_ellipse(ex, eye_y, 0.016 * scale, 0.013 * scale, 0.02, [34, 26, 24], 0.98);
        canvas.blend_ellipse(ex - 0.004 * scale, eye_y - 0.004 * scale, 0.005 * scale, 0.004 * scale, 0.02, [255, 255, 255], 0.85);
    }

    // Nose tip shadow & bridge highlight.
    canvas.blend_segment(cx, cy - 0.01 * scale, cx, cy + 0.038 * scale, 0.009 * scale, [252, 224, 206], 0.28);
    canvas.blend_ellipse(cx, cy + 0.048 * scale, 0.022 * scale, 0.011 * scale, 0.04, skin_warm, 0.50);

    // Lips.
    canvas.blend_ellipse(cx, cy + 0.095 * scale, 0.048 * scale, 0.014 * scale, 0.03, [178, 92, 92], 0.88);
    canvas.blend_segment(cx - 0.040 * scale, cy + 0.092 * scale, cx + 0.040 * scale, cy + 0.092 * scale, 0.004 * scale, [118, 48, 52], 0.72);

    if spec.has_glasses {
        let fr = [22, 24, 30];
        for ex in [lx, rx_eye] {
            canvas.blend_segment(ex - 0.042 * scale, eye_y - 0.024 * scale, ex + 0.042 * scale, eye_y - 0.024 * scale, 0.006 * scale, fr, 0.92);
            canvas.blend_segment(ex - 0.042 * scale, eye_y + 0.024 * scale, ex + 0.042 * scale, eye_y + 0.024 * scale, 0.006 * scale, fr, 0.92);
            canvas.blend_segment(ex - 0.042 * scale, eye_y - 0.024 * scale, ex - 0.042 * scale, eye_y + 0.024 * scale, 0.006 * scale, fr, 0.92);
            canvas.blend_segment(ex + 0.042 * scale, eye_y - 0.024 * scale, ex + 0.042 * scale, eye_y + 0.024 * scale, 0.006 * scale, fr, 0.92);
        }
        canvas.blend_segment(lx + 0.042 * scale, eye_y - 0.010 * scale, rx_eye - 0.042 * scale, eye_y - 0.010 * scale, 0.006 * scale, fr, 0.92);
    }
}
