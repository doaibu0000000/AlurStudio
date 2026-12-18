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
        AiAvatarPortraitStyle::ParkBraidsHoodie => {
            paint_park_braids_hoodie_portrait(&mut canvas, spec);
        }
        AiAvatarPortraitStyle::IndoorHijabSage => {
            paint_indoor_hijab_sage_portrait(&mut canvas, spec);
        }
        AiAvatarPortraitStyle::NeonGamingStream => {
            paint_neon_gaming_portrait(&mut canvas, spec);
        }
        AiAvatarPortraitStyle::DaylightWindowStudio => {
            paint_daylight_window_portrait(&mut canvas, spec);
        }
        AiAvatarPortraitStyle::ExecutiveLaptop => {
            paint_executive_laptop_portrait(&mut canvas, spec);
        }
        AiAvatarPortraitStyle::Academic3D => {
            paint_academic_3d_portrait(&mut canvas, spec);
        }
        AiAvatarPortraitStyle::OutdoorWalking => {
            paint_outdoor_walking_portrait(&mut canvas, spec);
        }
        AiAvatarPortraitStyle::ClassicPresenter => {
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

/// Outdoor park bokeh portrait (`Amara-Lifestyle-Outdoor`): leafy bokeh background, warm
/// mottled knit hoodie, and twin dark braided pigtails framing the face.
fn paint_park_braids_hoodie_portrait(canvas: &mut PixelCanvas, spec: &AiAvatarPresetSpec) {
    canvas.fill_vertical_gradient([38, 60, 38], [52, 68, 46]);
    // Defocused park tree canopy & warm bokeh spots matching CapCut's first Trending card.
    canvas.blend_radial_glow(0.22, 0.16, 0.30, [94, 134, 72], 0.44);
    canvas.blend_radial_glow(0.78, 0.18, 0.34, [82, 122, 68], 0.40);
    canvas.blend_radial_glow(0.14, 0.42, 0.18, [188, 198, 178], 0.28);
    canvas.blend_radial_glow(0.84, 0.48, 0.16, [170, 176, 152], 0.22);
    canvas.blend_segment(0.15, 0.38, 0.15, 0.72, 0.018, [156, 160, 150], 0.38);

    // Cream mottled knit hoodie & soft collar fold.
    let hood_base = [212, 194, 168];
    let hood_shade = [164, 144, 122];
    let hood_fold = [126, 108, 92];
    canvas.blend_ellipse(0.50, 0.88, 0.45, 0.32, 0.03, hood_base, 0.99);
    canvas.blend_ellipse(0.50, 0.62, 0.24, 0.12, 0.04, hood_shade, 0.72);
    canvas.blend_ellipse(0.50, 0.86, 0.36, 0.18, 0.07, hood_shade, 0.36);
    for (fx, fy, w) in [
        (0.28, 0.80, 0.055),
        (0.42, 0.88, 0.06),
        (0.62, 0.79, 0.05),
        (0.70, 0.92, 0.06),
    ] {
        canvas.blend_rotated_ellipse(fx, fy, w, 0.022, 0.4, 0.05, hood_fold, 0.35);
    }

    // Neck + chin shadow + center-parted facial core.
    canvas.blend_ellipse(0.50, 0.56, 0.105, 0.10, 0.02, spec.skin_rgb, 1.0);
    canvas.blend_ellipse(0.50, 0.51, 0.095, 0.042, 0.03, [158, 114, 88], 0.48);
    paint_studio_face_features(canvas, spec, 0.50, 0.38, 1.0);

    // Two dark braided pigtails over left & right shoulders.
    let braid_dark = spec.hair_rgb;
    let braid_hi = [68, 60, 62];
    for step in 0..8 {
        let t = step as f32 / 7.0;
        let by = 0.43 + t * 0.47;
        let offset = 0.21 + t * 0.035;
        let bead_rx = 0.046 - t * 0.012;
        let bead_ry = 0.038 - t * 0.008;
        for bx in [0.50 - offset, 0.50 + offset] {
            canvas.blend_rotated_ellipse(bx, by, bead_rx, bead_ry, 0.35, 0.02, braid_dark, 0.98);
            if step % 2 == 0 {
                canvas.blend_ellipse(bx - 0.008, by - 0.008, bead_rx * 0.42, bead_ry * 0.32, 0.04, braid_hi, 0.48);
            }
        }
    }
    canvas.blend_segment(0.50, 0.20, 0.50, 0.24, 0.005, [224, 188, 162], 0.55);
}

/// Indoor studio portrait (`Rania-Lifestyle-Indoor`): soft interior wall + green foliage on left,
/// folded cream-taupe hijab drape cascading across a powder-sage blouse.
fn paint_indoor_hijab_sage_portrait(canvas: &mut PixelCanvas, spec: &AiAvatarPresetSpec) {
    canvas.fill_vertical_gradient([206, 200, 192], [174, 170, 164]);
    // Interior wall architectural edge + potted plant leaves on left side matching CapCut card.
    canvas.fill_norm_rect(0.0, 0.0, 0.24, 0.62, [172, 162, 148], 0.55);
    for (lx, ly, rx, ry, ang) in [
        (0.08, 0.16, 0.14, 0.05, -0.5),
        (0.14, 0.28, 0.16, 0.05, -0.2),
        (0.10, 0.38, 0.15, 0.05, 0.3),
        (0.06, 0.48, 0.14, 0.04, 0.6),
    ] {
        canvas.blend_rotated_ellipse(lx, ly, rx, ry, ang, 0.04, [62, 86, 56], 0.85);
    }

    // Soft powder-sage blouse with vertical sleeve fold shading.
    let sage = [142, 172, 180];
    let sage_shadow = [108, 138, 148];
    canvas.blend_ellipse(0.52, 0.90, 0.48, 0.38, 0.03, sage, 0.99);
    canvas.blend_ellipse(0.32, 0.94, 0.14, 0.26, 0.06, sage_shadow, 0.42);
    canvas.blend_ellipse(0.76, 0.94, 0.14, 0.26, 0.06, sage_shadow, 0.42);

    // Cream-taupe draped hijab crown + shoulder folds.
    let hijab = [214, 200, 186];
    let hijab_fold = [168, 152, 138];
    let hijab_deep = [132, 118, 108];
    canvas.blend_ellipse(0.52, 0.26, 0.26, 0.24, 0.03, hijab, 0.99);
    canvas.blend_rotated_ellipse(0.56, 0.56, 0.26, 0.34, 0.16, 0.04, hijab, 0.98);
    canvas.blend_rotated_ellipse(0.52, 0.52, 0.22, 0.08, -0.25, 0.05, hijab_fold, 0.55);
    canvas.blend_rotated_ellipse(0.58, 0.68, 0.18, 0.06, -0.18, 0.05, hijab_deep, 0.40);

    paint_studio_face_features(canvas, spec, 0.52, 0.26, 0.92);
}

/// Cyber-neon gamer stream portrait with teal/magenta rim lighting and stereo headset.
fn paint_neon_gaming_portrait(canvas: &mut PixelCanvas, spec: &AiAvatarPresetSpec) {
    canvas.fill_vertical_gradient([18, 44, 54], [24, 20, 44]);
    canvas.blend_radial_glow(0.18, 0.22, 0.42, [0, 212, 224], 0.42);
    canvas.blend_radial_glow(0.84, 0.28, 0.38, [224, 72, 168], 0.34);
    canvas.blend_segment(0.12, 0.14, 0.46, 0.08, 0.014, [96, 232, 240], 0.55);

    canvas.blend_ellipse(0.50, 0.90, 0.42, 0.32, 0.03, spec.outfit_rgb, 0.98);
    canvas.blend_ellipse(0.50, 0.56, 0.105, 0.10, 0.02, spec.skin_rgb, 1.0);
    // Stereo gaming headset arch & ear cushions.
    canvas.blend_ellipse(0.50, 0.34, 0.24, 0.22, 0.03, [34, 38, 46], 0.95);
    canvas.blend_ellipse(0.28, 0.38, 0.048, 0.085, 0.02, [28, 220, 230], 0.72);
    canvas.blend_ellipse(0.72, 0.38, 0.048, 0.085, 0.02, [224, 76, 172], 0.72);
    paint_studio_face_features(canvas, spec, 0.50, 0.38, 1.0);
}

/// Daylight loft portrait framed against bright glass window mullions matching CapCut Row 2 right.
fn paint_daylight_window_portrait(canvas: &mut PixelCanvas, spec: &AiAvatarPresetSpec) {
    canvas.fill_vertical_gradient([224, 228, 234], [164, 170, 178]);
    // Diagonal window mullion frames in daylight room.
    for x in [0.18, 0.48, 0.78] {
        canvas.blend_segment(x, 0.0, x + 0.12, 0.58, 0.020, [56, 62, 70], 0.78);
    }
    canvas.blend_segment(0.0, 0.36, 1.0, 0.24, 0.018, [56, 62, 70], 0.78);
    canvas.blend_radial_glow(0.62, 0.22, 0.45, [255, 252, 244], 0.34);

    if spec.female && !spec.has_hijab {
        canvas.blend_ellipse(0.50, 0.42, 0.28, 0.26, 0.04, spec.hair_rgb, 0.96);
    }
    canvas.blend_ellipse(0.50, 0.90, 0.42, 0.32, 0.03, spec.outfit_rgb, 0.98);
    canvas.blend_ellipse(0.50, 0.56, 0.105, 0.10, 0.02, spec.skin_rgb, 1.0);
    paint_studio_face_features(canvas, spec, 0.50, 0.38, 1.0);
}

/// Executive studio presenter with warm architectural interior depth and tailored collar lapels.
fn paint_executive_laptop_portrait(canvas: &mut PixelCanvas, spec: &AiAvatarPresetSpec) {
    paint_studio_presenter_base(canvas, spec);
    canvas.fill_norm_rect(0.08, 0.12, 0.26, 0.42, [196, 184, 168], 0.24);
    canvas.fill_norm_rect(0.46, 0.64, 0.54, 0.98, [238, 240, 245], 0.90);
    canvas.blend_segment(0.38, 0.62, 0.48, 0.84, 0.022, [34, 42, 54], 0.78);
    canvas.blend_segment(0.62, 0.62, 0.52, 0.84, 0.022, [34, 42, 54], 0.78);
}

/// Stylized 3D academic classroom presenter with chalkboard glow and knit collar accent.
fn paint_academic_3d_portrait(canvas: &mut PixelCanvas, spec: &AiAvatarPresetSpec) {
    canvas.fill_vertical_gradient([32, 68, 64], [22, 42, 44]);
    canvas.blend_radial_glow(0.30, 0.26, 0.38, [120, 212, 186], 0.24);
    if spec.female && !spec.has_hijab {
        canvas.blend_ellipse(0.50, 0.42, 0.28, 0.25, 0.04, spec.hair_rgb, 0.96);
    }
    canvas.blend_ellipse(0.50, 0.90, 0.42, 0.32, 0.03, spec.outfit_rgb, 0.98);
    canvas.blend_ellipse(0.50, 0.66, 0.14, 0.10, 0.03, [236, 238, 242], 0.92);
    canvas.blend_ellipse(0.50, 0.56, 0.105, 0.10, 0.02, spec.skin_rgb, 1.0);
    paint_studio_face_features(canvas, spec, 0.50, 0.37, 1.02);
}

/// Sunny outdoor street portrait with golden sun rim light and layered jacket silhouette.
fn paint_outdoor_walking_portrait(canvas: &mut PixelCanvas, spec: &AiAvatarPresetSpec) {
    canvas.fill_vertical_gradient([86, 114, 134], [52, 66, 72]);
    canvas.blend_radial_glow(0.76, 0.16, 0.36, [255, 224, 166], 0.44);
    canvas.blend_ellipse(0.50, 0.90, 0.43, 0.32, 0.03, spec.outfit_rgb, 0.99);
    canvas.blend_segment(0.42, 0.64, 0.48, 0.92, 0.018, [232, 232, 238], 0.68);
    canvas.blend_ellipse(0.50, 0.56, 0.105, 0.10, 0.02, spec.skin_rgb, 1.0);
    paint_studio_face_features(canvas, spec, 0.50, 0.37, 1.0);
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use timeline::{AI_AVATAR_PRESETS, AiAvatarPortraitStyle};

    use super::*;

    #[test]
    fn ai_avatar_thumbs_canvas_renders_all_presets_and_styles_uniquely() {
        assert_eq!(AI_AVATAR_THUMB_W, 144);
        assert_eq!(AI_AVATAR_THUMB_H, 208);

        let mut seen_buffers = HashSet::new();
        let mut seen_styles = HashSet::new();
        let center_idx = ((AI_AVATAR_THUMB_H / 2) * AI_AVATAR_THUMB_W + (AI_AVATAR_THUMB_W / 2)) * 4;

        for spec in AI_AVATAR_PRESETS {
            let rgba = rasterize_ai_avatar_thumb_rgba(spec, AI_AVATAR_THUMB_W, AI_AVATAR_THUMB_H);
            assert_eq!(rgba.len(), AI_AVATAR_THUMB_W * AI_AVATAR_THUMB_H * 4);
            assert_eq!(rgba[3], 0, "top-left corner must be rounded-transparent for {}", spec.id);
            assert_eq!(rgba[center_idx + 3], 255, "center pixel must be opaque for {}", spec.id);
            seen_styles.insert(spec.portrait_style);
            assert!(
                seen_buffers.insert(rgba),
                "avatar portrait {} must produce distinct RGBA artwork",
                spec.id
            );
        }

        assert_eq!(seen_styles.len(), AiAvatarPortraitStyle::ALL.len());
    }
}
