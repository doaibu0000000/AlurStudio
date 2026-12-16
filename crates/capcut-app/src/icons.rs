use std::sync::OnceLock;

use eframe::egui::epaint::{Mesh, Vertex};
use eframe::egui::{Color32, ColorImage, Painter, Pos2, Rect, Shape, Stroke, TextureId};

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

/// Exact CapCut 10.0 `new_color_table_globalLoading_en.webp` (`FusionUI.dll @ 0x1b6fca`)
/// loop cadence: `81` frames × `20 ms` = `1620 ms` (`50.0 fps`).
pub const LOADING_LOGO_CYCLE_SECS: f64 = 1.62;
pub const LOADING_LOGO_FRAME_COUNT: u32 = 81;

const LOADING_LOGO_TEX_SIZE: usize = 128;

struct LoadingLogoField {
    /// 4×4 MSAA coverage (`0.0..=1.0`) for `ALUR_UPPER_ARCH`.
    arch_alpha: Vec<f32>,
    /// Normalized arc-length coordinate along `ALUR_UPPER_ARCH` (`0.0..=0.62`).
    arch_s: Vec<f32>,
    /// 4×4 MSAA coverage (`0.0..=1.0`) for `ALUR_LOWER_SWOOSH`.
    swoosh_alpha: Vec<f32>,
    /// Normalized arc-length coordinate along `ALUR_LOWER_SWOOSH` (`0.62..=1.00`).
    swoosh_s: Vec<f32>,
}

fn point_in_poly_f32(x: f32, y: f32, poly: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n.saturating_sub(1);
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        if ((yi > y) != (yj > y)) && (x < (xj - xi) * (y - yi) / (yj - yi + 1e-6) + xi) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn sample_closed_grid(segs: &[CubicSeg], steps: usize) -> Vec<(f32, f32)> {
    let mut pts = Vec::with_capacity(segs.len() * steps);
    for &(p0, p1, p2, p3) in segs {
        for s in 0..steps {
            let t = s as f32 / steps as f32;
            pts.push(cubic_bezier(p0, p1, p2, p3, t));
        }
    }
    pts
}

fn sample_spine_arclen(segs: &[CubicSeg], samples: usize) -> Vec<(f32, f32, f32)> {
    let mut raw = Vec::with_capacity(segs.len() * 32 + 1);
    for &(p0, p1, p2, p3) in segs {
        for s in 0..32 {
            raw.push(cubic_bezier(p0, p1, p2, p3, s as f32 / 32.0));
        }
    }
    if let Some(last) = segs.last() {
        raw.push(last.3);
    }
    let mut lens = Vec::with_capacity(raw.len());
    lens.push(0.0_f32);
    for i in 1..raw.len() {
        let dx = raw[i].0 - raw[i - 1].0;
        let dy = raw[i].1 - raw[i - 1].1;
        lens.push(lens[i - 1] + dx.hypot(dy));
    }
    let total = lens.last().copied().unwrap_or(1.0).max(1e-5);
    let mut out = Vec::with_capacity(samples + 1);
    let mut j = 0usize;
    for k in 0..=samples {
        let target = total * (k as f32 / samples as f32);
        while j + 1 < lens.len().saturating_sub(1) && lens[j + 1] < target {
            j += 1;
        }
        let d = (lens[j + 1] - lens[j]).max(1e-6);
        let a = ((target - lens[j]) / d).clamp(0.0, 1.0);
        let x = raw[j].0 + (raw[j + 1].0 - raw[j].0) * a;
        let y = raw[j].1 + (raw[j + 1].1 - raw[j].1) * a;
        out.push((x, y, k as f32 / samples as f32));
    }
    out
}

fn closest_spine_s(x: f32, y: f32, spine: &[(f32, f32, f32)]) -> f32 {
    let mut best_d = f32::INFINITY;
    let mut best_s = 0.0_f32;
    for &(sx, sy, s) in spine {
        let dx = x - sx;
        let dy = y - sy;
        let d = dx * dx + dy * dy;
        if d < best_d {
            best_d = d;
            best_s = s;
        }
    }
    best_s
}

fn loading_logo_field() -> &'static LoadingLogoField {
    static FIELD: OnceLock<LoadingLogoField> = OnceLock::new();
    FIELD.get_or_init(|| {
        let poly_arch = sample_closed_grid(ALUR_UPPER_ARCH, 10);
        let poly_swoosh = sample_closed_grid(ALUR_LOWER_SWOOSH, 10);

        // Smooth centerlines extended slightly past rounded tips so the chasing gap enters
        // and exits past the outermost pixels with zero lingering edge shadow.
        const SPINE_ARCH: &[CubicSeg] = &[
            ((6.5, 83.0), (20.5, 61.5), (34.5, 38.5), (47.0, 26.5)),
            ((47.0, 26.5), (56.5, 21.5), (68.0, 32.0), (83.5, 47.0)),
        ];
        const SPINE_SWOOSH: &[CubicSeg] = &[
            ((40.0, 60.5), (57.5, 50.5), (74.5, 57.5), (94.0, 77.5)),
        ];
        let sp1 = sample_spine_arclen(SPINE_ARCH, 96);
        let sp2 = sample_spine_arclen(SPINE_SWOOSH, 72);

        let n = LOADING_LOGO_TEX_SIZE * LOADING_LOGO_TEX_SIZE;
        let mut arch_alpha = vec![0.0_f32; n];
        let mut arch_s = vec![0.0_f32; n];
        let mut swoosh_alpha = vec![0.0_f32; n];
        let mut swoosh_s = vec![0.0_f32; n];

        let scale = 100.0 / LOADING_LOGO_TEX_SIZE as f32;
        const SUB: [f32; 4] = [0.125, 0.375, 0.625, 0.875];
        for y in 0..LOADING_LOGO_TEX_SIZE {
            for x in 0..LOADING_LOGO_TEX_SIZE {
                let mut c1 = 0u8;
                let mut c2 = 0u8;
                for &oy in &SUB {
                    let gy = (y as f32 + oy) * scale;
                    for &ox in &SUB {
                        let gx = (x as f32 + ox) * scale;
                        if point_in_poly_f32(gx, gy, &poly_arch) {
                            c1 += 1;
                        }
                        if point_in_poly_f32(gx, gy, &poly_swoosh) {
                            c2 += 1;
                        }
                    }
                }
                let idx = y * LOADING_LOGO_TEX_SIZE + x;
                let gx = (x as f32 + 0.5) * scale;
                let gy = (y as f32 + 0.5) * scale;
                if c1 > 0 {
                    arch_alpha[idx] = f32::from(c1) / 16.0;
                    arch_s[idx] = closest_spine_s(gx, gy, &sp1) * 0.62;
                }
                if c2 > 0 {
                    swoosh_alpha[idx] = f32::from(c2) / 16.0;
                    swoosh_s[idx] = 0.62 + closest_spine_s(gx, gy, &sp2) * 0.38;
                }
            }
        }
        LoadingLogoField {
            arch_alpha,
            arch_s,
            swoosh_alpha,
            swoosh_s,
        }
    })
}

#[inline]
fn chasing_gap_visibility(s: f32, g0: f32, g1: f32) -> f32 {
    const FEATHER: f32 = 0.008;
    let inside = (s - g0).min(g1 - s);
    if inside <= -FEATHER {
        1.0
    } else if inside >= FEATHER {
        0.0
    } else {
        let t = (inside + FEATHER) / (2.0 * FEATHER);
        1.0 - t * t * (3.0 - 2.0 * t)
    }
}

/// Maps elapsed seconds onto CapCut 10.0's exact 50 fps (`20 ms`/frame, `81`-frame `1.62 s` cycle)
/// loading animation frame index `0..81`.
#[must_use]
pub fn loading_logo_frame_index(elapsed_secs: f64) -> u32 {
    let phase = elapsed_secs.rem_euclid(LOADING_LOGO_CYCLE_SECS) / LOADING_LOGO_CYCLE_SECS;
    ((phase * f64::from(LOADING_LOGO_FRAME_COUNT)).floor() as u32) % LOADING_LOGO_FRAME_COUNT
}

/// Renders one `128×128` 2× HiDPI crisp anti-aliased frame of AlurStudio's brand mark executing
/// CapCut 10.0's exact `1620 ms` continuous chasing-gap trim-path ribbon animation (`#FFFFFF` on
/// transparent background, zero alpha pulsing, razor-sharp perpendicular cut traveling from the
/// lower-left foot over the upper arch and sweeping through the lower crescent swoosh).
#[must_use]
pub fn alur_loading_logo_frame_image(frame_index: u32) -> ColorImage {
    let field = loading_logo_field();
    let fi = frame_index % LOADING_LOGO_FRAME_COUNT;
    let u = fi as f32 / (LOADING_LOGO_FRAME_COUNT - 1) as f32;
    let ease = u * u * (3.0 - 2.0 * u);
    const GAP_W: f32 = 0.22;
    let center = -GAP_W * 0.65 + ease * (1.0 + GAP_W * 1.30);
    let g0 = center - GAP_W * 0.5;
    let g1 = center + GAP_W * 0.5;

    let n = LOADING_LOGO_TEX_SIZE * LOADING_LOGO_TEX_SIZE;
    let mut pixels = vec![Color32::TRANSPARENT; n];
    for i in 0..n {
        let mut a = 0.0_f32;
        let a1 = field.arch_alpha[i];
        if a1 > 0.0 {
            a += a1 * chasing_gap_visibility(field.arch_s[i], g0, g1);
        }
        let a2 = field.swoosh_alpha[i];
        if a2 > 0.0 {
            a += a2 * chasing_gap_visibility(field.swoosh_s[i], g0, g1);
        }
        if a > 0.004 {
            let alpha_u8 = (a.clamp(0.0, 1.0) * 255.0).round() as u8;
            pixels[i] = Color32::from_rgba_unmultiplied(255, 255, 255, alpha_u8);
        }
    }
    ColorImage::new([LOADING_LOGO_TEX_SIZE, LOADING_LOGO_TEX_SIZE], pixels)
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

    #[test]
    fn alur_loading_logo_animation_matches_capcut_1620ms_50fps_chasing_gap_profile() {
        assert!((LOADING_LOGO_CYCLE_SECS - 1.62).abs() < 1e-9);
        assert_eq!(LOADING_LOGO_FRAME_COUNT, 81);
        assert_eq!(loading_logo_frame_index(0.0), 0);
        assert_eq!(loading_logo_frame_index(0.81), 40);
        assert_eq!(loading_logo_frame_index(1.62), 0);

        let count_opaque = |img: &ColorImage| -> usize {
            img.pixels().iter().filter(|p| p.a() > 128).count()
        };
        let f0 = alur_loading_logo_frame_image(0);
        let f24 = alur_loading_logo_frame_image(24);
        let f40 = alur_loading_logo_frame_image(40);
        let f80 = alur_loading_logo_frame_image(80);
        assert_eq!(f0.resolution(), [128, 128]);

        let c0 = count_opaque(&f0);
        let c24 = count_opaque(&f24);
        let c40 = count_opaque(&f40);
        let c80 = count_opaque(&f80);
        // Frame 0 and frame 80 form the complete AlurStudio logo (`> 3500` opaque white pixels);
        // mid-cycle frames smoothly carve the traveling gap while keeping most of the silhouette visible.
        assert!(c0 > 3_500, "frame 0 should show full logo, got {c0}");
        assert_eq!(c0, c80, "loop endpoints must reconnect seamlessly");
        assert!(c24 < c0 - 400 && c24 > c0 / 2, "frame 24 chasing gap mismatch: c0={c0}, c24={c24}");
        assert!(c40 < c0 - 400 && c40 > c0 / 2, "frame 40 chasing gap mismatch: c0={c0}, c40={c40}");
        // Every non-transparent pixel stays pure premultiplied `#FFFFFF` (`r == g == b == a`, zero gray wash).
        assert!(f40.pixels().iter().filter(|p| p.a() > 0).all(|p| p.r() == p.a() && p.g() == p.a() && p.b() == p.a()));
    }
}
