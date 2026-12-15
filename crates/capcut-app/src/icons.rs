use eframe::egui::epaint::{Mesh, Vertex};
use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, TextureId};

type CubicSeg = ((f32, f32), (f32, f32), (f32, f32), (f32, f32));

/// Canonical `0..100` upper sweeping arch of the AlurStudio brand mark (`alurstudio-mark.svg`).
const ALUR_UPPER_ARCH: &[CubicSeg] = &[
    ((82.39, 46.18), (79.39, 41.17), (75.83, 36.41), (72.48, 31.61)),
    ((72.48, 31.61), (70.00, 28.05), (67.65, 24.17), (64.57, 21.08)),
    ((64.57, 21.08), (57.15, 13.63), (45.31, 12.55), (37.34, 19.81)),
    ((37.34, 19.81), (34.34, 22.55), (32.34, 26.19), (30.23, 29.61)),
    ((30.23, 29.61), (28.35, 32.66), (26.46, 35.70), (24.59, 38.76)),
    ((24.59, 38.76), (20.26, 45.87), (15.91, 52.97), (11.54, 60.07)),
    ((11.54, 60.07), (9.49, 63.40), (7.24, 66.67), (5.34, 70.10)),
    ((5.34, 70.10), (2.52, 75.21), (4.24, 81.65), (9.66, 84.19)),
    ((9.66, 84.19), (11.44, 85.02), (13.47, 85.27), (15.41, 85.00)),
    ((15.41, 85.00), (23.46, 83.86), (27.33, 75.14), (31.16, 69.02)),
    ((31.16, 69.02), (32.20, 67.36), (33.23, 65.68), (34.27, 64.01)),
    ((34.27, 64.01), (36.60, 60.29), (38.94, 56.56), (41.25, 52.82)),
    ((41.25, 52.82), (46.89, 43.67), (51.69, 36.37), (63.81, 37.98)),
    ((63.81, 37.98), (66.44, 38.33), (69.03, 39.14), (71.47, 40.17)),
    ((71.47, 40.17), (75.32, 41.79), (78.87, 43.94), (82.39, 46.18)),
];

/// Canonical `0..100` lower-right crescent swoosh of the AlurStudio brand mark (`alurstudio-mark.svg`).
const ALUR_LOWER_SWOOSH: &[CubicSeg] = &[
    ((41.19, 60.37), (42.94, 59.93), (44.69, 59.44), (46.50, 59.29)),
    ((46.50, 59.29), (54.60, 58.61), (61.06, 63.30), (66.37, 68.89)),
    ((66.37, 68.89), (71.82, 74.63), (78.35, 83.80), (87.41, 82.08)),
    ((87.41, 82.08), (88.78, 81.82), (90.08, 81.31), (91.25, 80.56)),
    ((91.25, 80.56), (100.49, 74.61), (94.32, 62.27), (89.00, 55.90)),
    ((89.00, 55.90), (87.00, 53.50), (84.64, 51.41), (81.97, 49.77)),
    ((81.97, 49.77), (66.49, 40.26), (51.74, 47.80), (41.19, 60.37)),
];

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

/// Maps coordinates from the canonical `0..100` AlurStudio brand mark grid into `rect`.
fn alur_mark_point(rect: Rect, gx: f32, gy: f32) -> Pos2 {
    point_in(rect, (gx / 100.0).clamp(0.0, 1.0), (gy / 100.0).clamp(0.0, 1.0))
}

fn sample_closed_cubic(segs: &[CubicSeg], rect: Rect, steps_per_seg: usize) -> Vec<Pos2> {
    let mut pts = Vec::with_capacity(segs.len() * steps_per_seg);
    for &(p0, p1, p2, p3) in segs {
        for s in 0..steps_per_seg {
            let t = s as f32 / steps_per_seg as f32;
            let (x, y) = cubic_bezier(p0, p1, p2, p3, t);
            pts.push(alur_mark_point(rect, x, y));
        }
    }
    pts
}

fn cross2(a: Pos2, b: Pos2, c: Pos2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn point_in_triangle(p: Pos2, a: Pos2, b: Pos2, c: Pos2) -> bool {
    let c1 = cross2(a, b, p);
    let c2 = cross2(b, c, p);
    let c3 = cross2(c, a, p);
    c1 >= -1e-4 && c2 >= -1e-4 && c3 >= -1e-4
}

/// Triangulates a simple (possibly non-convex) closed polygon via ear clipping and paints it solid.
fn paint_filled_polygon(painter: &Painter, mut pts: Vec<Pos2>, color: Color32) {
    if pts.len() < 3 {
        return;
    }
    // Ensure positive signed area in screen coordinates so convex ears satisfy `cross2 > 0`.
    let mut area2 = 0.0f32;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        area2 += a.x * b.y - b.x * a.y;
    }
    if area2 < 0.0 {
        pts.reverse();
    }

    let mut mesh = Mesh::default();
    mesh.texture_id = TextureId::default();
    mesh.vertices = pts
        .iter()
        .map(|&pos| Vertex {
            pos,
            uv: Pos2::ZERO,
            color,
        })
        .collect();

    let mut rem: Vec<u32> = (0..pts.len() as u32).collect();
    let mut guard = rem.len() * rem.len() + 4;
    let mut i = 0usize;
    while rem.len() > 3 && guard > 0 {
        guard -= 1;
        let n = rem.len();
        let prev = rem[(i + n - 1) % n];
        let curr = rem[i % n];
        let next = rem[(i + 1) % n];
        let (a, b, c) = (pts[prev as usize], pts[curr as usize], pts[next as usize]);
        let is_ear = cross2(a, b, c) > 1e-5
            && !rem.iter().any(|&vi| {
                vi != prev
                    && vi != curr
                    && vi != next
                    && point_in_triangle(pts[vi as usize], a, b, c)
            });
        if is_ear {
            mesh.indices.extend_from_slice(&[prev, curr, next]);
            rem.remove(i % n);
            i = i.saturating_sub(1);
        } else {
            i = (i + 1) % n;
        }
    }
    if rem.len() == 3 {
        mesh.indices.extend_from_slice(&[rem[0], rem[1], rem[2]]);
    }

    painter.add(Shape::mesh(mesh));
    // Crisp hairline contour smooths polygon edges on small badges (e.g. 28×28 warning badge).
    painter.add(Shape::closed_line(pts, Stroke::new(0.65, color)));
}

/// Draws the vector AlurStudio twin-curve "A" brand mark (used both as raster fallback and
/// inside modal badges such as `shortcuts_dialog.rs`).
pub fn draw_fallback_brand_mark(painter: &Painter, rect: Rect, color: Color32) {
    let arch = sample_closed_cubic(ALUR_UPPER_ARCH, rect, 4);
    let swoosh = sample_closed_cubic(ALUR_LOWER_SWOOSH, rect, 5);
    paint_filled_polygon(painter, arch, color);
    paint_filled_polygon(painter, swoosh, color);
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
    fn alur_brand_mark_two_contours_are_closed_and_centered() {
        assert_eq!(ALUR_UPPER_ARCH.first().unwrap().0, ALUR_UPPER_ARCH.last().unwrap().3);
        assert_eq!(ALUR_LOWER_SWOOSH.first().unwrap().0, ALUR_LOWER_SWOOSH.last().unwrap().3);
        let unit = Rect::from_min_size(Pos2::ZERO, eframe::egui::Vec2::splat(100.0));
        let pts: Vec<Pos2> = sample_closed_cubic(ALUR_UPPER_ARCH, unit, 8)
            .into_iter()
            .chain(sample_closed_cubic(ALUR_LOWER_SWOOSH, unit, 8))
            .collect();
        let min_x = pts.iter().map(|p| p.x).fold(f32::INFINITY, f32::min);
        let max_x = pts.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
        let min_y = pts.iter().map(|p| p.y).fold(f32::INFINITY, f32::min);
        let max_y = pts.iter().map(|p| p.y).fold(f32::NEG_INFINITY, f32::max);
        assert!(((min_x + max_x) * 0.5 - 50.0).abs() < 1.0, "mark must be centered horizontally");
        assert!(((min_y + max_y) * 0.5 - 50.0).abs() < 1.0, "mark must be centered vertically");
        assert!(min_y > 12.0 && max_y < 88.0);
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
        assert!(dark_pixels > 9_000, "app icon must contain crisp black AlurStudio twin-curve A mark");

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
        assert!(visible_count > 3_500, "brand-mark.png must contain visible silhouette pixels");

        // 3. assets/app.ico (9-resolution Windows ICO with 16..=64 BMP + 128 & 256 PNG frames)
        let ico = include_bytes!("../assets/app.ico");
        assert!(ico.len() > 22);
        assert_eq!(&ico[0..4], &[0, 0, 1, 0], "valid Windows ICO header required");
        let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
        assert_eq!(count, 9, "ICO should contain all 9 Windows DPI sizes, found {count}");
        let sizes: Vec<u16> = (0..count)
            .map(|i| {
                let b = ico[6 + i * 16];
                if b == 0 { 256 } else { b as u16 }
            })
            .collect();
        assert_eq!(sizes, vec![16, 20, 24, 32, 40, 48, 64, 128, 256]);
    }
}
