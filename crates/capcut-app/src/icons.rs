use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke};

/// Maps normalized `(nx, ny)` coordinates in `[0.0, 1.0]` inside `rect` to screen coordinates.
fn point_in(rect: Rect, nx: f32, ny: f32) -> Pos2 {
    Pos2::new(rect.min.x + rect.width() * nx, rect.min.y + rect.height() * ny)
}

/// Evaluates a cubic Bezier curve at parameter `t` in `[0.0, 1.0]`.
fn cubic_bezier(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    let uu = u * u;
    let tt = t * t;
    let x = uu * u * p0.0 + 3.0 * uu * t * p1.0 + 3.0 * u * tt * p2.0 + tt * t * p3.0;
    let y = uu * u * p0.1 + 3.0 * uu * t * p1.1 + 3.0 * u * tt * p2.1 + tt * t * p3.1;
    (x, y)
}

/// Maps coordinates from the canonical `0..100` Alur Center-Loop (`13.4` flagship weight) grid into `rect`.
fn alur_mark_point(rect: Rect, gx: f32, gy: f32) -> Pos2 {
    // Tight optical bounds of the canonical 13.4-weight mark: x in [9, 96], y in [14, 86].
    let nx = ((gx - 9.0) / 87.0).clamp(0.0, 1.0);
    let ny = ((gy - 14.0) / 72.0).clamp(0.0, 1.0);
    point_in(rect, nx, ny)
}

/// Draws a fallback geometric AlurStudio (`Alur Center-Loop`) brand mark if the raster asset fails to decode.
pub fn draw_fallback_brand_mark(painter: &Painter, rect: Rect, color: Color32) {
    let stroke_w = (rect.width().min(rect.height()) * 0.165).max(1.8);
    let stroke = Stroke::new(stroke_w, color);

    // 1. Left leg + centered top arch descending to just above the crossbar weave gap.
    let mut upper_arch = vec![alur_mark_point(rect, 16.7, 81.57)];
    for i in 0..=8 {
        let t = i as f32 / 8.0;
        let (x, y) = cubic_bezier((38.25, 29.5), (42.80, 18.0), (57.20, 18.0), (61.75, 29.5), t);
        upper_arch.push(alur_mark_point(rect, x, y));
    }
    upper_arch.push(alur_mark_point(rect, 63.8, 41.2));
    painter.add(Shape::line(upper_arch, stroke));

    // 2. Lower right leg emerging below the weave gap -> teardrop loop -> over-passing crossbar.
    let mut loop_and_bar = vec![
        alur_mark_point(rect, 67.3, 62.6),
        alur_mark_point(rect, 68.09, 67.0),
    ];
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        let (x, y) = cubic_bezier((68.09, 67.0), (71.09, 84.37), (88.73, 83.87), (88.73, 67.27), t);
        loop_and_bar.push(alur_mark_point(rect, x, y));
    }
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        let (x, y) = cubic_bezier((88.73, 67.27), (88.73, 53.5), (77.03, 52.0), (60.0, 52.0), t);
        loop_and_bar.push(alur_mark_point(rect, x, y));
    }
    loop_and_bar.push(alur_mark_point(rect, 40.6, 52.0));
    painter.add(Shape::line(loop_and_bar, stroke));
}

/// Draws a circular dark-slate monogram fallback when no avatar texture is loaded.
pub fn draw_fallback_avatar(painter: &Painter, center: Pos2, radius: f32) {
    painter.circle_filled(center, radius, Color32::from_rgb(42, 62, 68));
    painter.circle_filled(
        Pos2::new(center.x, center.y - radius * 0.18),
        radius * 0.28,
        Color32::from_rgb(192, 212, 216),
    );
    painter.circle_filled(
        Pos2::new(center.x, center.y + radius * 0.55),
        radius * 0.45,
        Color32::from_rgb(138, 168, 176),
    );
    painter.circle_stroke(
        center,
        radius,
        Stroke::new(1.0, Color32::from_rgba_premultiplied(255, 255, 255, 28)),
    );
}

/// Draws a crisp GitHub-style outline heart icon for the Sponsor action button.
pub fn draw_heart_outline_icon(painter: &Painter, center: Pos2, color: Color32) {
    let pts = vec![
        Pos2::new(center.x, center.y + 4.0),
        Pos2::new(center.x - 4.4, center.y - 0.1),
        Pos2::new(center.x - 4.7, center.y - 2.2),
        Pos2::new(center.x - 3.3, center.y - 3.7),
        Pos2::new(center.x - 1.3, center.y - 3.6),
        Pos2::new(center.x, center.y - 2.1),
        Pos2::new(center.x + 1.3, center.y - 3.6),
        Pos2::new(center.x + 3.3, center.y - 3.7),
        Pos2::new(center.x + 4.7, center.y - 2.2),
        Pos2::new(center.x + 4.4, center.y - 0.1),
    ];
    painter.add(Shape::closed_line(pts, Stroke::new(1.3, color)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alur_center_loop_apex_is_dead_center() {
        let (apex_x, apex_y) =
            cubic_bezier((38.25, 29.5), (42.80, 18.0), (57.20, 18.0), (61.75, 29.5), 0.5);
        assert!((apex_x - 50.0).abs() < 1e-4, "apex x must be 50.0, got {apex_x}");
        assert!(apex_y > 18.0 && apex_y < 23.0, "unexpected apex y: {apex_y}");
    }

    #[test]
    fn embedded_brand_assets_are_valid_and_consistent() {
        // 1. docs/logo.png (256x256 squircle app icon with transparent corners + white card + dark mark)
        let app_icon = eframe::icon_data::from_png_bytes(include_bytes!("../../../docs/logo.png"))
            .expect("docs/logo.png must decode");
        assert_eq!((app_icon.width, app_icon.height), (256, 256));
        assert_eq!(app_icon.rgba[3], 0, "outer corner must be transparent");
        let top_idx = (24 * 256 + 128) * 4;
        assert!(
            app_icon.rgba[top_idx] > 240 && app_icon.rgba[top_idx + 3] == 255,
            "squircle background must be crisp white"
        );
        let dark_pixels = app_icon
            .rgba
            .chunks_exact(4)
            .filter(|p| p[3] > 200 && p[0] < 30 && p[1] < 30 && p[2] < 30)
            .count();
        assert!(dark_pixels > 4_000, "app icon must contain crisp black Alur Center-Loop mark");

        // 2. assets/brand-mark.png (128x128 pure-white straight-alpha silhouette for header tinting)
        let brand_mark = eframe::icon_data::from_png_bytes(include_bytes!("../assets/brand-mark.png"))
            .expect("assets/brand-mark.png must decode");
        assert_eq!((brand_mark.width, brand_mark.height), (128, 128));
        assert_eq!(brand_mark.rgba[3], 0, "brand mark corners must be transparent");
        let mut visible_count = 0usize;
        for p in brand_mark.rgba.chunks_exact(4) {
            if p[3] > 0 {
                visible_count += 1;
                assert_eq!(
                    (p[0], p[1], p[2]),
                    (255, 255, 255),
                    "brand-mark.png must use pure-white straight alpha for clean header tinting"
                );
            }
        }
        assert!(visible_count > 2_000, "brand-mark.png must contain visible silhouette pixels");

        // 3. assets/app.ico (multi-resolution Windows ICO with 16, 32, and 256 frames)
        let ico = include_bytes!("../assets/app.ico");
        assert!(ico.len() > 22);
        assert_eq!(&ico[0..4], &[0, 0, 1, 0], "valid Windows ICO header required");
        let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
        assert!(count >= 4, "ICO should contain multiple DPI sizes, found {count}");
        let sizes: Vec<u16> = (0..count)
            .map(|i| {
                let b = ico[6 + i * 16];
                if b == 0 { 256 } else { b as u16 }
            })
            .collect();
        assert!(sizes.contains(&16) && sizes.contains(&32) && sizes.contains(&256));
    }
}
