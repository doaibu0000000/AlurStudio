//! Pure-Rust supersampled portrait RGBA poster generator and texture cache
//! for CapCut 10.0 Panel 1 `Templates` cards (`144x224` portrait posters).

use eframe::egui::{self, Rect};
use timeline::{TemplateItemSpec, TemplateVisualStyle};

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
    match spec.style {
        TemplateVisualStyle::TransitSplitThree => paint_transit_three_split_scene(&mut canvas),
        TemplateVisualStyle::SplitHipHopCats => paint_split_hiphop_cats_scene(&mut canvas),
        TemplateVisualStyle::PolaroidCollage => {
            paint_polaroid_collage_poster(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        TemplateVisualStyle::SeedanceMotion => {
            paint_seedance_neon_stage_poster(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        TemplateVisualStyle::EpicTransition => {
            paint_epic_cinema_action_poster(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        TemplateVisualStyle::DailyVlog => {
            paint_daily_vlog_cafe_poster(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        TemplateVisualStyle::RetroCinema => {
            paint_retro_cinema_letterbox_poster(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        TemplateVisualStyle::VelocitySync => {
            paint_velocity_speed_sync_poster(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        TemplateVisualStyle::UrbanBeat => {
            paint_urban_station_beat_poster(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
        TemplateVisualStyle::CuteBeat => {
            paint_cute_pastel_portrait_poster(&mut canvas, spec.bg_rgb, spec.accent_rgb);
        }
    }
    canvas.apply_bottom_vignette(0.24);
    canvas.apply_subtle_film_grain(2);
    canvas.apply_rounded_corners(width as f32 * 0.068);
    canvas.rgba
}

/// CapCut 10.0 `For you` Card 1 (`ONE / TWO / THREE`): 3-strip metro platform, escalator & subway scenes.
fn paint_transit_three_split_scene(c: &mut PixelCanvas) {
    // Strip 1 (y: 0.00..0.33): Red/white commuter train arriving behind waiting passengers.
    c.fill_norm_rect(0.0, 0.0, 1.0, 0.335, [28, 28, 34], 1.0);
    c.fill_norm_rect(0.0, 0.0, 1.0, 0.14, [186, 48, 44], 0.92);
    c.fill_norm_rect(0.0, 0.12, 1.0, 0.24, [218, 214, 206], 0.94);
    for wx in [0.06, 0.24, 0.44, 0.64, 0.84] {
        c.fill_norm_rect(wx, 0.04, wx + 0.12, 0.16, [24, 28, 36], 0.88);
    }
    // Commuters standing along platform
    for (cx, w, col, head_col) in [
        (0.14, 0.08, [34, 38, 46], [208, 172, 152]),
        (0.32, 0.075, [152, 86, 52], [38, 28, 24]),
        (0.50, 0.07, [38, 42, 52], [214, 180, 160]),
        (0.66, 0.08, [26, 72, 134], [28, 24, 24]),
        (0.84, 0.075, [42, 40, 44], [198, 164, 144]),
    ] {
        c.blend_ellipse(cx, 0.15, w * 0.48, 0.036, 0.02, head_col, 0.96);
        c.blend_ellipse(cx, 0.26, w, 0.08, 0.03, col, 0.98);
    }

    // Strip 2 (y: 0.335..0.665): Golden-warm metro escalator perspective & person in blue cap.
    c.fill_norm_rect(0.0, 0.335, 1.0, 0.665, [142, 108, 72], 1.0);
    c.blend_radial_glow(0.50, 0.46, 0.38, [238, 198, 142], 0.68);
    // Perspective handrails & steps converging toward center
    c.blend_segment(0.04, 0.66, 0.38, 0.36, 0.018, [58, 52, 50], 0.94);
    c.blend_segment(0.96, 0.66, 0.62, 0.36, 0.018, [58, 52, 50], 0.94);
    c.blend_segment(0.14, 0.66, 0.42, 0.36, 0.010, [196, 178, 152], 0.72);
    c.blend_segment(0.86, 0.66, 0.58, 0.36, 0.010, [196, 178, 152], 0.72);
    // Person in blue baseball cap & light parka on escalator
    c.blend_ellipse(0.50, 0.41, 0.075, 0.045, 0.02, [42, 92, 172], 0.98);
    c.blend_ellipse(0.50, 0.55, 0.14, 0.08, 0.03, [224, 218, 210], 0.98);
    c.blend_ellipse(0.50, 0.60, 0.085, 0.055, 0.025, [34, 38, 46], 0.96);

    // Strip 3 (y: 0.665..1.00): Teal-gold metro station tracks left + bright platform right.
    c.fill_norm_rect(0.0, 0.665, 1.0, 1.0, [48, 96, 134], 1.0);
    c.blend_radial_glow(0.42, 0.78, 0.42, [132, 206, 234], 0.64);
    c.fill_norm_rect(0.56, 0.665, 1.0, 1.0, [216, 198, 178], 0.92);
    // Subway train on left tracks with yellow stripe
    c.fill_norm_rect(0.04, 0.74, 0.48, 0.96, [228, 232, 238], 0.94);
    c.fill_norm_rect(0.04, 0.84, 0.48, 0.88, [238, 182, 54], 0.96);
    c.fill_norm_rect(0.10, 0.76, 0.24, 0.82, [34, 48, 66], 0.92);
    // Waiting traveler silhouette on right platform
    c.blend_ellipse(0.76, 0.77, 0.042, 0.034, 0.02, [214, 180, 162], 0.96);
    c.blend_ellipse(0.76, 0.88, 0.075, 0.08, 0.03, [26, 30, 38], 0.98);

    // Crisp horizontal strip dividers
    c.fill_norm_rect(0.0, 0.330, 1.0, 0.339, [16, 18, 22], 0.96);
    c.fill_norm_rect(0.0, 0.662, 1.0, 0.671, [16, 18, 22], 0.96);
}

/// CapCut 10.0 `For you` Card 2 (`Cute Cat Beat`): split half-face tabby in LA snapback + British shorthair.
fn paint_split_hiphop_cats_scene(c: &mut PixelCanvas) {
    // Left backdrop: blurred charcoal indoor room; Right backdrop: soft slate curtain wall
    c.fill_bilinear_gradient([68, 72, 82], [96, 102, 114], [48, 52, 62], [82, 88, 100]);
    c.fill_norm_rect(0.50, 0.0, 1.0, 1.0, [118, 124, 134], 0.68);
    c.blend_radial_glow(0.68, 0.44, 0.42, [192, 198, 210], 0.42);

    // Left tabby cat half-head, cheek fur, ear glint & sharp amber eye under brim
    c.blend_ellipse(0.36, 0.72, 0.24, 0.28, 0.04, [112, 106, 98], 0.96);
    c.blend_ellipse(0.38, 0.56, 0.20, 0.19, 0.04, [148, 136, 122], 0.98);
    c.blend_ellipse(0.41, 0.62, 0.09, 0.06, 0.03, [218, 210, 198], 0.92);
    // Dark brown tabby stripes & moody narrow eye
    for dy in [0.49, 0.55, 0.61] {
        c.blend_segment(0.20, dy, 0.34, dy - 0.02, 0.014, [48, 42, 38], 0.78);
    }
    c.blend_ellipse(0.38, 0.50, 0.052, 0.026, 0.015, [28, 24, 22], 0.96);
    c.blend_ellipse(0.39, 0.50, 0.018, 0.018, 0.01, [168, 148, 98], 0.85);

    // Tall navy-black fitted cap crown left with crisp white `LA` monogram & wide visor brim
    c.blend_ellipse(0.34, 0.24, 0.25, 0.18, 0.03, [32, 38, 52], 0.99);
    c.blend_rotated_ellipse(0.34, 0.38, 0.28, 0.048, -0.04, 0.02, [22, 26, 38], 0.99);
    // Sharp white `L` & `A` embroidery on cap front
    c.blend_segment(0.27, 0.19, 0.27, 0.29, 0.011, [242, 244, 248], 0.96);
    c.blend_segment(0.27, 0.29, 0.33, 0.29, 0.011, [242, 244, 248], 0.96);
    c.blend_segment(0.35, 0.29, 0.385, 0.19, 0.010, [242, 244, 248], 0.96);
    c.blend_segment(0.385, 0.19, 0.42, 0.29, 0.010, [242, 244, 248], 0.96);
    c.blend_segment(0.365, 0.255, 0.405, 0.255, 0.008, [242, 244, 248], 0.94);

    // Right cute cream-silver shorthair cat half-face with wide dark round eye & dark snapback cap
    c.blend_ellipse(0.64, 0.72, 0.25, 0.26, 0.04, [156, 152, 146], 0.96);
    c.blend_ellipse(0.62, 0.50, 0.22, 0.18, 0.04, [218, 214, 208], 0.98);
    // Cute cat ear peeking & dark backward snapback cap top right
    c.blend_rotated_ellipse(0.76, 0.34, 0.10, 0.07, 0.35, 0.03, [142, 136, 130], 0.92);
    c.blend_rotated_ellipse(0.64, 0.26, 0.23, 0.13, 0.14, 0.03, [26, 30, 42], 0.99);
    // Giant round glossy eye with pinpoint white catchlight + pink-beige nose
    c.blend_ellipse(0.64, 0.46, 0.072, 0.056, 0.015, [14, 16, 22], 0.98);
    c.blend_ellipse(0.62, 0.445, 0.018, 0.014, 0.01, [242, 246, 255], 0.94);
    c.blend_ellipse(0.50, 0.56, 0.038, 0.022, 0.02, [138, 108, 106], 0.92);

    // Subtle central split seam blending both halves cleanly matching CapCut collage
    c.blend_segment(0.495, 0.04, 0.495, 0.96, 0.005, [34, 38, 44], 0.72);
}

fn paint_polaroid_collage_poster(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([64, 118, 178], bg_rgb, [38, 72, 118], accent_rgb);
    c.blend_radial_glow(0.38, 0.24, 0.44, [242, 246, 252], 0.36);
    for (cx, cy, bw, bh, tint) in [
        (0.32, 0.26, 0.40, 0.24, [118, 172, 214]),
        (0.66, 0.42, 0.40, 0.24, [238, 186, 128]),
        (0.38, 0.58, 0.42, 0.24, [166, 146, 198]),
    ] {
        c.fill_norm_rect(
            cx - bw * 0.5,
            cy - bh * 0.5,
            cx + bw * 0.5,
            cy + bh * 0.5 + 0.04,
            [242, 240, 234],
            0.96,
        );
        c.fill_norm_rect(
            cx - bw * 0.43,
            cy - bh * 0.42,
            cx + bw * 0.43,
            cy + bh * 0.36,
            tint,
            0.96,
        );
        c.blend_ellipse(cx, cy, bw * 0.14, bh * 0.22, 0.03, [252, 244, 224], 0.72);
    }
}

fn paint_seedance_neon_stage_poster(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([22, 16, 44], bg_rgb, [14, 12, 26], [62, 26, 74]);
    c.blend_radial_glow(0.50, 0.42, 0.56, accent_rgb, 0.62);
    c.blend_ellipse(0.50, 0.44, 0.36, 0.23, 0.06, accent_rgb, 0.42);
    c.blend_ellipse(0.50, 0.44, 0.29, 0.185, 0.04, bg_rgb, 0.78);
    c.blend_ellipse(0.50, 0.72, 0.22, 0.20, 0.04, [18, 16, 26], 0.96);
    c.blend_ellipse(0.50, 0.38, 0.11, 0.08, 0.03, [236, 206, 192], 0.96);
    c.blend_segment(0.14, 0.52, 0.86, 0.34, 0.012, accent_rgb, 0.82);
}

fn paint_epic_cinema_action_poster(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient([20, 22, 34], bg_rgb, [12, 14, 22], [44, 22, 28]);
    c.blend_radial_glow(0.50, 0.40, 0.52, accent_rgb, 0.56);
    c.fill_norm_rect(0.08, 0.16, 0.92, 0.62, [28, 30, 42], 0.88);
    c.fill_norm_rect(0.12, 0.20, 0.88, 0.58, accent_rgb, 0.36);
    c.blend_segment(0.12, 0.20, 0.88, 0.58, 0.014, accent_rgb, 0.76);
    c.blend_segment(0.88, 0.20, 0.12, 0.58, 0.014, [242, 244, 250], 0.54);
}

fn paint_daily_vlog_cafe_poster(c: &mut PixelCanvas, bg_rgb: [u8; 3], accent_rgb: [u8; 3]) {
    c.fill_bilinear_gradient(accent_rgb, bg_rgb, bg_rgb, [46, 36, 30]);
    c.blend_radial_glow(0.32, 0.24, 0.48, [252, 232, 198], 0.56);
    c.fill_norm_rect(0.14, 0.14, 0.54, 0.46, [248, 234, 212], 0.28);
    c.fill_norm_rect(0.0, 0.66, 1.0, 1.0, [52, 38, 30], 0.86);
    c.blend_ellipse(0.54, 0.46, 0.18, 0.14, 0.04, [232, 198, 178], 0.94);
    c.blend_ellipse(0.28, 0.72, 0.11, 0.06, 0.03, [238, 224, 202], 0.92);
}

fn paint_retro_cinema_letterbox_poster(
    c: &mut PixelCanvas,
    bg_rgb: [u8; 3],
    accent_rgb: [u8; 3],
) {
    c.fill_bilinear_gradient([28, 52, 76], bg_rgb, accent_rgb, [24, 34, 48]);
    c.blend_radial_glow(0.50, 0.44, 0.48, accent_rgb, 0.54);
    c.fill_norm_rect(0.0, 0.60, 1.0, 0.86, [22, 30, 42], 0.86);
    c.fill_norm_rect(0.0, 0.0, 1.0, 0.12, [10, 10, 12], 0.96);
    c.fill_norm_rect(0.0, 0.88, 1.0, 1.0, [10, 10, 12], 0.96);
}

fn paint_velocity_speed_sync_poster(
    c: &mut PixelCanvas,
    bg_rgb: [u8; 3],
    accent_rgb: [u8; 3],
) {
    c.fill_bilinear_gradient([16, 20, 34], bg_rgb, [14, 18, 28], [32, 46, 68]);
    c.blend_radial_glow(0.50, 0.44, 0.52, accent_rgb, 0.48);
    for (y0, y1) in [(0.24, 0.20), (0.44, 0.38), (0.64, 0.58)] {
        c.blend_segment(0.08, y0, 0.92, y1, 0.014, accent_rgb, 0.78);
    }
    c.blend_ellipse(0.50, 0.78, 0.28, 0.20, 0.04, [26, 30, 42], 0.94);
    c.blend_ellipse(0.50, 0.42, 0.15, 0.12, 0.04, [226, 194, 178], 0.96);
    c.apply_rgb_edge_split(3, 0.40);
}

fn paint_urban_station_beat_poster(
    c: &mut PixelCanvas,
    bg_rgb: [u8; 3],
    accent_rgb: [u8; 3],
) {
    c.fill_bilinear_gradient(bg_rgb, [46, 68, 82], [22, 28, 36], [34, 42, 54]);
    c.fill_norm_rect(0.10, 0.18, 0.90, 0.58, accent_rgb, 0.22);
    for col_x in [0.18, 0.50, 0.82] {
        c.blend_segment(col_x, 0.12, col_x, 0.84, 0.018, [22, 24, 30], 0.86);
    }
    c.blend_ellipse(0.52, 0.72, 0.22, 0.18, 0.04, [28, 32, 42], 0.94);
    c.blend_ellipse(0.52, 0.42, 0.14, 0.12, 0.03, [218, 186, 172], 0.95);
}

fn paint_cute_pastel_portrait_poster(
    c: &mut PixelCanvas,
    bg_rgb: [u8; 3],
    accent_rgb: [u8; 3],
) {
    let top_r = [
        bg_rgb[0].saturating_add(24),
        bg_rgb[1].saturating_add(24),
        bg_rgb[2].saturating_add(28),
    ];
    c.fill_bilinear_gradient(top_r, bg_rgb, bg_rgb, [44, 38, 48]);
    c.blend_radial_glow(0.48, 0.36, 0.54, accent_rgb, 0.52);
    c.blend_ellipse(0.50, 0.82, 0.34, 0.22, 0.05, [32, 30, 42], 0.94);
    c.blend_ellipse(0.50, 0.42, 0.16, 0.14, 0.04, [234, 202, 186], 0.96);
    c.blend_ellipse(0.28, 0.26, 0.045, 0.034, 0.02, accent_rgb, 0.82);
    c.blend_ellipse(0.74, 0.30, 0.038, 0.028, 0.02, accent_rgb, 0.78);
}

#[cfg(test)]
mod tests {
    use super::*;
    use timeline::{all_template_presets, TEMPLATE_CATALOG_PRIMARY};

    #[test]
    fn template_thumbs_canvas_renders_rounded_portrait_rgba_cleanly() {
        let rgba = rasterize_template_thumb_rgba(
            &TEMPLATE_CATALOG_PRIMARY[0],
            TEMPLATE_THUMB_W,
            TEMPLATE_THUMB_H,
        );
        assert_eq!(rgba.len(), TEMPLATE_THUMB_W * TEMPLATE_THUMB_H * 4);
        assert_eq!(rgba[3], 0);
        // Strip 2 warm amber center differs from Strip 1 red-train top and Strip 3 teal track bottom.
        let top_idx = ((TEMPLATE_THUMB_H / 10) * TEMPLATE_THUMB_W + 16) * 4;
        let mid_idx = ((TEMPLATE_THUMB_H / 2) * TEMPLATE_THUMB_W + 24) * 4;
        let bot_idx = ((TEMPLATE_THUMB_H * 5 / 6) * TEMPLATE_THUMB_W + 24) * 4;
        assert_ne!(rgba[top_idx..top_idx + 3], rgba[mid_idx..mid_idx + 3]);
        assert_ne!(rgba[mid_idx..mid_idx + 3], rgba[bot_idx..bot_idx + 3]);
        let cat_rgba = rasterize_template_thumb_rgba(
            &TEMPLATE_CATALOG_PRIMARY[1],
            TEMPLATE_THUMB_W,
            TEMPLATE_THUMB_H,
        );
        assert_eq!(cat_rgba.len(), TEMPLATE_THUMB_W * TEMPLATE_THUMB_H * 4);
        assert_ne!(rgba, cat_rgba);
        let center_idx =
            ((TEMPLATE_THUMB_H / 2) * TEMPLATE_THUMB_W + TEMPLATE_THUMB_W / 2) * 4;
        assert_eq!(rgba[center_idx + 3], 255);
        for spec in all_template_presets() {
            let buf = rasterize_template_thumb_rgba(spec, TEMPLATE_THUMB_W, TEMPLATE_THUMB_H);
            assert_eq!(buf.len(), TEMPLATE_THUMB_W * TEMPLATE_THUMB_H * 4);
            assert_eq!(buf[center_idx + 3], 255);
        }
    }
}
