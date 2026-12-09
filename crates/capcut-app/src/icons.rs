use capcut_core::header::{HeaderUtilityAction, WindowControlAction};
use eframe::egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2};

/// Maps normalized `(nx, ny)` coordinates in `[0.0, 1.0]` inside `rect` to screen coordinates.
fn point_in(rect: Rect, nx: f32, ny: f32) -> Pos2 {
    Pos2::new(rect.min.x + rect.width() * nx, rect.min.y + rect.height() * ny)
}

/// Draws a fallback geometric brand mark if the raster brand asset fails to decode.
pub fn draw_fallback_brand_mark(painter: &Painter, rect: Rect, color: Color32) {
    let top_bar = Rect::from_min_max(point_in(rect, 0.00, 0.00), point_in(rect, 0.76, 0.17));
    let bottom_bar = Rect::from_min_max(point_in(rect, 0.00, 0.83), point_in(rect, 0.76, 1.00));
    let left_top_stub = Rect::from_min_max(point_in(rect, 0.00, 0.17), point_in(rect, 0.12, 0.30));
    let left_bottom_stub =
        Rect::from_min_max(point_in(rect, 0.00, 0.70), point_in(rect, 0.12, 0.83));

    for bar in [top_bar, bottom_bar, left_top_stub, left_bottom_stub] {
        painter.rect_filled(bar, CornerRadius::ZERO, color);
    }

    painter.add(Shape::convex_polygon(
        vec![
            point_in(rect, 0.14, 0.14),
            point_in(rect, 0.98, 0.90),
            point_in(rect, 0.86, 0.99),
            point_in(rect, 0.02, 0.24),
        ],
        color,
        Stroke::NONE,
    ));

    painter.add(Shape::convex_polygon(
        vec![
            point_in(rect, 0.86, 0.01),
            point_in(rect, 0.98, 0.10),
            point_in(rect, 0.14, 0.86),
            point_in(rect, 0.02, 0.76),
        ],
        color,
        Stroke::NONE,
    ));
}

/// Draws one of the four top-right utility glyphs matching the 14×14 reference icon metrics.
pub fn draw_utility_icon(
    painter: &Painter,
    button_rect: Rect,
    action: HeaderUtilityAction,
    color: Color32,
) {
    let center = button_rect.center();

    match action {
        HeaderUtilityAction::Share => draw_share_icon(painter, center, color),
        HeaderUtilityAction::UpdateHelp => draw_update_circle_icon(painter, center, color),
        HeaderUtilityAction::Feedback => draw_feedback_icon(painter, center, color),
        HeaderUtilityAction::Settings => draw_settings_icon(painter, center, color),
    }
}

/// Three small hollow rings connected by open segments matching CapCut bold proportions.
fn draw_share_icon(painter: &Painter, center: Pos2, color: Color32) {
    let stroke = Stroke::new(1.45, color);
    let left = center + Vec2::new(-3.6, 0.0);
    let top_right = center + Vec2::new(3.4, -3.6);
    let bottom_right = center + Vec2::new(3.4, 3.6);
    let node_radius = 1.45;

    for target in [top_right, bottom_right] {
        let dir = (target - left).normalized();
        let start = left + dir * (node_radius + 0.2);
        let end = target - dir * (node_radius + 0.2);
        painter.line_segment([start, end], stroke);
    }

    for node in [left, top_right, bottom_right] {
        painter.circle_stroke(node, node_radius, stroke);
    }
}

/// 14×14 stroked circle containing a bold upward arrow.
fn draw_update_circle_icon(painter: &Painter, center: Pos2, color: Color32) {
    let stroke = Stroke::new(1.3, color);
    painter.circle_stroke(center, 5.5, stroke);

    let tip = Pos2::new(center.x, center.y - 2.9);
    let wing_right = Pos2::new(center.x + 2.8, center.y + 0.0);
    let wing_left = Pos2::new(center.x - 2.8, center.y + 0.0);
    painter.add(Shape::convex_polygon(
        vec![tip, wing_right, wing_left],
        color,
        Stroke::NONE,
    ));

    let stem = Rect::from_min_max(
        Pos2::new(center.x - 0.9, center.y - 0.2),
        Pos2::new(center.x + 0.9, center.y + 2.9),
    );
    painter.rect_filled(stem, CornerRadius::ZERO, color);
}

/// Chamfered-corner speech bubble with open bottom V-tail and cleanly separated `!`.
fn draw_feedback_icon(painter: &Painter, center: Pos2, color: Color32) {
    let stroke = Stroke::new(1.55, color);
    let left = center.x - 6.0;
    let right = center.x + 6.0;
    let top = center.y - 5.5;
    let bottom = center.y + 3.9;
    let cx = center.x;
    let c = 0.95; // subtle corner bevel avoiding miter spikes
    let tail_hw = 1.75;
    let tail_tip_y = bottom + 2.05;

    let outline = vec![
        Pos2::new(left + c, top),
        Pos2::new(right - c, top),
        Pos2::new(right, top + c),
        Pos2::new(right, bottom - c),
        Pos2::new(right - c, bottom),
        Pos2::new(cx + tail_hw, bottom),
        Pos2::new(cx, tail_tip_y),
        Pos2::new(cx - tail_hw, bottom),
        Pos2::new(left + c, bottom),
        Pos2::new(left, bottom - c),
        Pos2::new(left, top + c),
    ];
    painter.add(Shape::closed_line(outline, stroke));

    // Exclamation mark with a taller top bar, compact dot, and clear bottom margin.
    let bar = Rect::from_min_max(
        Pos2::new(cx - 0.8, top + 1.85),
        Pos2::new(cx + 0.8, top + 4.15),
    );
    let dot = Rect::from_min_max(
        Pos2::new(cx - 0.8, top + 5.45),
        Pos2::new(cx + 0.8, top + 6.55),
    );
    painter.rect_filled(bar, CornerRadius::ZERO, color);
    painter.rect_filled(dot, CornerRadius::ZERO, color);
}

/// Smooth 14×14 pointy-top hexagon nut with crisp walls and compact inner ring.
fn draw_settings_icon(painter: &Painter, center: Pos2, color: Color32) {
    let vertices = vec![
        center + Vec2::new(0.0, -6.1),
        center + Vec2::new(5.5, -3.0),
        center + Vec2::new(5.5, 3.0),
        center + Vec2::new(0.0, 6.1),
        center + Vec2::new(-5.5, 3.0),
        center + Vec2::new(-5.5, -3.0),
    ];

    painter.add(Shape::closed_line(vertices, Stroke::new(1.6, color)));
    painter.circle_stroke(center, 1.25, Stroke::new(1.4, color));
}

/// Draws Windows-style vector minimize, maximize/restore, or close glyphs (`10×10` bounds).
pub fn draw_window_control(
    painter: &Painter,
    button_rect: Rect,
    action: WindowControlAction,
    is_maximized: bool,
    color: Color32,
) {
    let center = button_rect.center();

    match action {
        WindowControlAction::Minimize => {
            painter.line_segment(
                [
                    Pos2::new(center.x - 4.5, center.y),
                    Pos2::new(center.x + 4.5, center.y),
                ],
                Stroke::new(1.15, color),
            );
        }
        WindowControlAction::ToggleMaximize => {
            let stroke = Stroke::new(1.1, color);
            if is_maximized {
                let front = Rect::from_center_size(center + Vec2::new(-1.0, 1.0), Vec2::splat(7.5));
                painter.rect_stroke(front, CornerRadius::ZERO, stroke, StrokeKind::Inside);

                let back_top_left = Pos2::new(front.min.x + 2.0, front.min.y - 2.0);
                let back_top_right = Pos2::new(front.max.x + 2.0, front.min.y - 2.0);
                let back_bottom_right = Pos2::new(front.max.x + 2.0, front.max.y - 2.0);
                painter.line_segment([back_top_left, back_top_right], stroke);
                painter.line_segment([back_top_right, back_bottom_right], stroke);
            } else {
                let box_rect = Rect::from_center_size(center, Vec2::splat(9.0));
                painter.rect_stroke(box_rect, CornerRadius::ZERO, stroke, StrokeKind::Inside);
            }
        }
        WindowControlAction::Close => {
            let half = 4.2;
            let stroke = Stroke::new(1.15, color);
            painter.line_segment(
                [
                    Pos2::new(center.x - half, center.y - half),
                    Pos2::new(center.x + half, center.y + half),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x - half, center.y + half),
                    Pos2::new(center.x + half, center.y - half),
                ],
                stroke,
            );
        }
    }
}

/// Renders CapCut's asymmetric double-harpoon switch-account glyph inside a circle button.
pub fn draw_switch_account_icon(painter: &Painter, center: Pos2, color: Color32) {
    let stroke = Stroke::new(1.35, color);
    // Top harpoon pointing right (`---->`)
    painter.add(Shape::line(
        vec![
            Pos2::new(center.x - 4.6, center.y - 1.6),
            Pos2::new(center.x + 4.6, center.y - 1.6),
            Pos2::new(center.x + 1.8, center.y - 4.3),
        ],
        stroke,
    ));
    // Bottom harpoon pointing left (`<----`)
    painter.add(Shape::line(
        vec![
            Pos2::new(center.x + 4.6, center.y + 1.6),
            Pos2::new(center.x - 4.6, center.y + 1.6),
            Pos2::new(center.x - 1.8, center.y + 4.3),
        ],
        stroke,
    ));
}

/// Renders the faceted metallic silver Pro diamond badge (`rect` around 14×10.5pt).
pub fn draw_pro_diamond_icon(painter: &Painter, rect: Rect) {
    let top_l = point_in(rect, 0.22, 0.00);
    let top_r = point_in(rect, 0.78, 0.00);
    let mid_ll = point_in(rect, 0.00, 0.34);
    let mid_cl = point_in(rect, 0.33, 0.34);
    let mid_cr = point_in(rect, 0.67, 0.34);
    let mid_rr = point_in(rect, 1.00, 0.34);
    let tip = point_in(rect, 0.50, 1.00);

    let facets = [
        (vec![top_l, mid_cl, mid_ll], Color32::from_rgb(196, 198, 200)),
        (
            vec![top_l, top_r, mid_cr, mid_cl],
            Color32::from_rgb(186, 188, 190),
        ),
        (
            vec![top_r, mid_rr, mid_cr],
            Color32::from_rgb(248, 250, 252),
        ),
        (vec![mid_ll, mid_cl, tip], Color32::from_rgb(160, 162, 165)),
        (vec![mid_cl, mid_cr, tip], Color32::from_rgb(182, 184, 188)),
        (vec![mid_cr, mid_rr, tip], Color32::from_rgb(232, 234, 236)),
    ];

    for (pts, color) in facets {
        painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
    }

    // Crisp 4-pointed white sparkle accent on the upper-right facet, matching CapCut.
    let s = point_in(rect, 0.72, 0.24);
    let sparkle = Color32::WHITE;
    painter.line_segment(
        [Pos2::new(s.x - 2.1, s.y), Pos2::new(s.x + 2.1, s.y)],
        Stroke::new(1.0, sparkle),
    );
    painter.line_segment(
        [Pos2::new(s.x, s.y - 2.1), Pos2::new(s.x, s.y + 2.1)],
        Stroke::new(1.0, sparkle),
    );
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

/// Draws the CapCut-style Home house glyph (`filled` when active, `outline` when inactive).
pub fn draw_home_nav_icon(
    painter: &Painter,
    rect: Rect,
    color: Color32,
    cutout_color: Color32,
    active: bool,
) {
    let vertices = [
        point_in(rect, 0.50, 0.00),
        point_in(rect, 1.00, 0.36),
        point_in(rect, 1.00, 1.00),
        point_in(rect, 0.00, 1.00),
        point_in(rect, 0.00, 0.36),
    ];
    let radii = [1.0, 1.0, 1.2, 1.2, 1.0];
    if active {
        let outline = rounded_convex_polygon(&vertices, &radii);
        painter.add(Shape::convex_polygon(outline, color, Stroke::NONE));

        let door = Rect::from_min_max(point_in(rect, 0.42, 0.74), point_in(rect, 0.58, 1.02));
        painter.rect_filled(
            door,
            CornerRadius {
                nw: 2,
                ne: 2,
                sw: 0,
                se: 0,
            },
            cutout_color,
        );
    } else {
        let mut inset = rect.shrink(0.65);
        inset.max.y = inset.max.y.round() - 0.5;
        let inset_verts = [
            point_in(inset, 0.50, 0.00),
            point_in(inset, 1.00, 0.35),
            point_in(inset, 1.00, 1.00),
            point_in(inset, 0.00, 1.00),
            point_in(inset, 0.00, 0.35),
        ];
        let outline = rounded_convex_polygon(&inset_verts, &[1.1, 1.0, 0.6, 0.6, 1.0]);
        painter.add(Shape::closed_line(outline, Stroke::new(1.6, color)));

        let door_stem = Rect::from_min_max(point_in(inset, 0.43, 0.72), point_in(inset, 0.57, 0.99));
        painter.rect_filled(
            door_stem,
            CornerRadius {
                nw: 1,
                ne: 1,
                sw: 0,
                se: 0,
            },
            color,
        );
    }
}

fn rounded_convex_polygon(vertices: &[Pos2], radii: &[f32]) -> Vec<Pos2> {
    let n = vertices.len();
    let mut out = Vec::with_capacity(n * 5);
    for i in 0..n {
        let prev = vertices[(i + n - 1) % n];
        let curr = vertices[i];
        let next = vertices[(i + 1) % n];
        let r = radii[i];
        let in_dir = (prev - curr).normalized();
        let out_dir = (next - curr).normalized();
        let p0 = curr + in_dir * r;
        let p2 = curr + out_dir * r;
        for step in 0..=4 {
            let t = step as f32 / 4.0;
            let mt = 1.0 - t;
            let pt = p0 * (mt * mt) + curr.to_vec2() * (2.0 * mt * t) + p2.to_vec2() * (t * t);
            out.push(pt);
        }
    }
    out
}

/// Draws the stacked-cards Templates icon (`filled` when active, `outline` when inactive).
pub fn draw_templates_nav_icon(painter: &Painter, rect: Rect, color: Color32, active: bool) {
    let left = rect.min.x.round();
    let top = rect.min.y.round();
    let main_card = Rect::from_min_max(Pos2::new(left, top), Pos2::new(left + 8.8, top + 14.0));
    if active {
        painter.rect_filled(main_card, CornerRadius::same(1), color);
    } else {
        painter.rect_stroke(
            main_card,
            CornerRadius::same(2),
            Stroke::new(1.55, color),
            StrokeKind::Inside,
        );
    }
    let mid_bar = Rect::from_min_max(
        Pos2::new(left + 9.8, top + 2.0),
        Pos2::new(left + 11.1, top + 12.0),
    );
    painter.rect_filled(mid_bar, CornerRadius::ZERO, color);
    let back_bar = Rect::from_min_max(
        Pos2::new(left + 12.3, top + 3.0),
        Pos2::new(left + 13.8, top + 11.0),
    );
    painter.rect_filled(back_bar, CornerRadius::ZERO, color);
}

fn draw_open_sparkle_frame(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.45, color);
    let pts = vec![
        point_in(rect, 0.56, 0.06),
        point_in(rect, 0.14, 0.06),
        point_in(rect, 0.06, 0.14),
        point_in(rect, 0.06, 0.86),
        point_in(rect, 0.14, 0.94),
        point_in(rect, 0.86, 0.94),
        point_in(rect, 0.94, 0.86),
        point_in(rect, 0.94, 0.44),
    ];
    painter.add(Shape::line(pts, stroke));
    draw_four_point_sparkle(painter, point_in(rect, 0.82, 0.18), rect.width() * 0.18, color);
}

fn draw_four_point_sparkle(painter: &Painter, center: Pos2, radius: f32, color: Color32) {
    let inner = radius * 0.34;
    let pts = vec![
        Pos2::new(center.x, center.y - radius),
        Pos2::new(center.x + inner, center.y - inner),
        Pos2::new(center.x + radius, center.y),
        Pos2::new(center.x + inner, center.y + inner),
        Pos2::new(center.x, center.y + radius),
        Pos2::new(center.x - inner, center.y + inner),
        Pos2::new(center.x - radius, center.y),
        Pos2::new(center.x - inner, center.y - inner),
    ];
    painter.add(Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// Draws the Video Studio filmstrip + sparkle icon inside `rect` (~15×15pt).
pub fn draw_video_studio_icon(painter: &Painter, rect: Rect, color: Color32) {
    draw_open_sparkle_frame(painter, rect, color);
    let inner = Stroke::new(1.3, color);
    painter.line_segment(
        [point_in(rect, 0.28, 0.06), point_in(rect, 0.28, 0.94)],
        inner,
    );
    painter.line_segment(
        [point_in(rect, 0.06, 0.36), point_in(rect, 0.28, 0.36)],
        inner,
    );
    painter.line_segment(
        [point_in(rect, 0.06, 0.64), point_in(rect, 0.28, 0.64)],
        inner,
    );
    painter.line_segment(
        [point_in(rect, 0.72, 0.48), point_in(rect, 0.72, 0.94)],
        inner,
    );
    painter.line_segment(
        [point_in(rect, 0.72, 0.68), point_in(rect, 0.94, 0.68)],
        inner,
    );
}

/// Draws the Design Studio mountain-frame + sparkle icon inside `rect` (~15×15pt).
pub fn draw_design_studio_icon(painter: &Painter, rect: Rect, color: Color32) {
    draw_open_sparkle_frame(painter, rect, color);
    let inner = Stroke::new(1.4, color);
    painter.add(Shape::line(
        vec![
            point_in(rect, 0.08, 0.84),
            point_in(rect, 0.38, 0.48),
            point_in(rect, 0.72, 0.90),
        ],
        inner,
    ));
    painter.circle_filled(point_in(rect, 0.56, 0.42), 1.1, color);
}

fn circle_ring_points(center: Pos2, radius: f32, segments: usize) -> Vec<Pos2> {
    (0..segments)
        .map(|i| {
            let theta = std::f32::consts::TAU * (i as f32) / (segments as f32);
            Pos2::new(
                center.x + radius * theta.cos(),
                center.y + radius * theta.sin(),
            )
        })
        .collect()
}

/// Draws the 2×2 circular ring grid icon for More tools inside `rect` (~14×14pt).
pub fn draw_more_tools_icon(painter: &Painter, rect: Rect, color: Color32) {
    let size = rect.width().min(rect.height());
    // Use a 32-segment closed circle path with StrokeKind::Middle instead of `circle_stroke`,
    // because epaint's `circle_stroke` strokes outside the radius and drops to an 8-gon below 2pt.
    let mid_radius = size * (2.18 / 14.0);
    let stroke_width = (size * (1.52 / 14.0)).max(1.2);
    let stroke = Stroke::new(stroke_width, color);
    let centers = [
        (0.25, 0.25),
        (0.75, 0.25),
        (0.25, 0.75),
        (0.75, 0.75),
    ];
    for (cx, cy) in centers {
        let pts = circle_ring_points(point_in(rect, cx, cy), mid_radius, 32);
        painter.add(Shape::closed_line(pts, stroke));
    }
}

/// Draws the tilted 4-point sparkle/wand icon for the "Create with AI" submenu row.
pub fn draw_create_with_ai_sub_icon(painter: &Painter, rect: Rect, color: Color32) {
    let center = point_in(rect, 0.46, 0.52);
    let tips = [
        point_in(rect, 0.22, 0.12),
        point_in(rect, 0.88, 0.44),
        point_in(rect, 0.56, 0.88),
        point_in(rect, 0.10, 0.72),
    ];
    let mids = [
        point_in(rect, 0.52, 0.42),
        point_in(rect, 0.64, 0.64),
        point_in(rect, 0.34, 0.76),
        point_in(rect, 0.24, 0.48),
    ];
    for i in 0..4 {
        let next = (i + 1) % 4;
        painter.add(Shape::convex_polygon(
            vec![center, tips[i], mids[i], tips[next]],
            color,
            Stroke::NONE,
        ));
    }
}

/// Draws the rounded tag/bag icon with a small eyelet cutout for "Marketing tools".
pub fn draw_marketing_tools_icon(
    painter: &Painter,
    rect: Rect,
    color: Color32,
    cutout_color: Color32,
) {
    let body = Rect::from_min_max(point_in(rect, 0.18, 0.12), point_in(rect, 0.82, 0.90));
    painter.rect_filled(
        body,
        CornerRadius {
            nw: 3,
            ne: 1,
            sw: 2,
            se: 3,
        },
        color,
    );
    painter.circle_filled(point_in(rect, 0.48, 0.38), 1.8, cutout_color);
}

/// Draws the rounded folder outline icon with an inner accent line for "Library".
pub fn draw_library_icon(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.45, color);
    let outline = vec![
        point_in(rect, 0.08, 0.24),
        point_in(rect, 0.14, 0.16),
        point_in(rect, 0.39, 0.16),
        point_in(rect, 0.49, 0.28),
        point_in(rect, 0.86, 0.28),
        point_in(rect, 0.92, 0.35),
        point_in(rect, 0.92, 0.77),
        point_in(rect, 0.86, 0.84),
        point_in(rect, 0.14, 0.84),
        point_in(rect, 0.08, 0.77),
    ];
    painter.add(Shape::closed_line(outline, stroke));
    painter.line_segment(
        [point_in(rect, 0.26, 0.66), point_in(rect, 0.48, 0.66)],
        Stroke::new(1.35, color),
    );
}

/// Draws the cloud outline icon for "Spaces" inside `rect` (~15×13pt).
pub fn draw_spaces_icon(painter: &Painter, rect: Rect, color: Color32) {
    let mut pts = Vec::with_capacity(32);
    let mut push_arc = |cx: f32, cy: f32, rx: f32, ry: f32, start_deg: f32, end_deg: f32, steps: usize| {
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let rad = (start_deg + (end_deg - start_deg) * t).to_radians();
            pts.push(point_in(rect, cx + rx * rad.cos(), cy + ry * rad.sin()));
        }
    };
    // Left lobe -> top dome -> right lobe -> flat base.
    push_arc(0.28, 0.66, 0.19, 0.20, 90.0, 240.0, 7);
    push_arc(0.51, 0.42, 0.23, 0.26, 200.0, 345.0, 10);
    push_arc(0.75, 0.65, 0.17, 0.21, 290.0, 450.0, 7);
    painter.add(Shape::closed_line(pts, Stroke::new(1.45, color)));
}

/// Draws the paper-plane outline icon for "Invite friends" inside `rect` (~14×14pt).
pub fn draw_invite_friends_icon(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.4, color);
    let tip = point_in(rect, 0.90, 0.12);
    let left = point_in(rect, 0.08, 0.44);
    let fold = point_in(rect, 0.44, 0.56);
    let bottom = point_in(rect, 0.62, 0.90);
    painter.add(Shape::closed_line(vec![tip, left, fold, bottom], stroke));
    painter.line_segment([tip, fold], Stroke::new(1.25, color));
}

/// Draws the 4-petal cyan orbital mark for the "Omni Agent" card header.
pub fn draw_omni_agent_icon(painter: &Painter, rect: Rect) {
    let cyan = Color32::from_rgb(66, 224, 242);
    let soft = Color32::from_rgb(132, 238, 250);
    let r = rect.width().min(rect.height()) * 0.165;
    painter.circle_filled(point_in(rect, 0.50, 0.22), r, cyan);
    painter.circle_filled(point_in(rect, 0.50, 0.78), r, cyan);
    painter.circle_filled(point_in(rect, 0.22, 0.50), r, soft);
    painter.circle_filled(point_in(rect, 0.78, 0.50), r, soft);
    painter.circle_stroke(
        rect.center(),
        rect.width().min(rect.height()) * 0.22,
        Stroke::new(1.1, Color32::from_rgba_unmultiplied(120, 238, 250, 160)),
    );
}

/// Draws the rounded video frame with centered play triangle + sparkle for "AI video".
pub fn draw_ai_video_icon(painter: &Painter, rect: Rect, color: Color32) {
    draw_open_sparkle_frame(painter, rect, color);
    painter.add(Shape::convex_polygon(
        vec![
            point_in(rect, 0.40, 0.34),
            point_in(rect, 0.68, 0.52),
            point_in(rect, 0.40, 0.70),
        ],
        color,
        Stroke::NONE,
    ));
}

/// Draws the horizontal clip-extension icon (`|<>|`) for "Extend video".
pub fn draw_extend_video_icon(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.4, color);
    // Left and right clip edge bars
    painter.line_segment([point_in(rect, 0.14, 0.18), point_in(rect, 0.14, 0.82)], stroke);
    painter.line_segment([point_in(rect, 0.86, 0.18), point_in(rect, 0.86, 0.82)], stroke);
    // Center split stem
    painter.line_segment([point_in(rect, 0.50, 0.14), point_in(rect, 0.50, 0.86)], Stroke::new(1.2, color));
    // Left chevron (<)
    painter.add(Shape::line(
        vec![
            point_in(rect, 0.36, 0.36),
            point_in(rect, 0.24, 0.50),
            point_in(rect, 0.36, 0.64),
        ],
        stroke,
    ));
    // Right chevron (>)
    painter.add(Shape::line(
        vec![
            point_in(rect, 0.64, 0.36),
            point_in(rect, 0.76, 0.50),
            point_in(rect, 0.64, 0.64),
        ],
        stroke,
    ));
}

/// Draws the slanted magic pencil + sparkle icon for "AI edit".
pub fn draw_ai_edit_icon(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.4, color);
    let body = vec![
        point_in(rect, 0.22, 0.78),
        point_in(rect, 0.30, 0.56),
        point_in(rect, 0.70, 0.16),
        point_in(rect, 0.84, 0.30),
        point_in(rect, 0.44, 0.70),
    ];
    painter.add(Shape::closed_line(body, stroke));
    painter.line_segment([point_in(rect, 0.60, 0.26), point_in(rect, 0.74, 0.40)], Stroke::new(1.2, color));
    draw_four_point_sparkle(painter, point_in(rect, 0.24, 0.24), rect.width() * 0.14, color);
}

/// Draws the magnifying-glass search icon for the Projects toolbar.
pub fn draw_search_icon(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.35, color);
    let c = point_in(rect, 0.44, 0.44);
    let r = rect.width().min(rect.height()) * 0.28;
    let pts = circle_ring_points(c, r, 24);
    painter.add(Shape::closed_line(pts, stroke));
    painter.line_segment([point_in(rect, 0.65, 0.65), point_in(rect, 0.88, 0.88)], stroke);
}

/// Draws the 2×2 grid view switcher icon for the Projects toolbar.
pub fn draw_grid_view_icon(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.25, color);
    let cells = [
        (0.08, 0.08, 0.44, 0.44),
        (0.56, 0.08, 0.92, 0.44),
        (0.08, 0.56, 0.44, 0.92),
        (0.56, 0.56, 0.92, 0.92),
    ];
    for (x0, y0, x1, y1) in cells {
        let cell = Rect::from_min_max(point_in(rect, x0, y0), point_in(rect, x1, y1));
        painter.rect_stroke(cell, CornerRadius::same(1), stroke, StrokeKind::Inside);
    }
}

/// Draws the trash-can outline icon for the Projects "Trash" button.
pub fn draw_trash_icon(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.3, color);
    // Lid + handle
    painter.line_segment([point_in(rect, 0.14, 0.26), point_in(rect, 0.86, 0.26)], stroke);
    painter.add(Shape::line(
        vec![
            point_in(rect, 0.36, 0.26),
            point_in(rect, 0.36, 0.14),
            point_in(rect, 0.64, 0.14),
            point_in(rect, 0.64, 0.26),
        ],
        stroke,
    ));
    // Bin body
    painter.add(Shape::line(
        vec![
            point_in(rect, 0.24, 0.28),
            point_in(rect, 0.28, 0.86),
            point_in(rect, 0.72, 0.86),
            point_in(rect, 0.76, 0.28),
        ],
        stroke,
    ));
    painter.line_segment([point_in(rect, 0.42, 0.44), point_in(rect, 0.42, 0.72)], Stroke::new(1.1, color));
    painter.line_segment([point_in(rect, 0.58, 0.44), point_in(rect, 0.58, 0.72)], Stroke::new(1.1, color));
}

/// Draws the cloud-sync icon for the Projects "Project sync" button.
pub fn draw_project_sync_icon(painter: &Painter, rect: Rect, color: Color32) {
    draw_spaces_icon(painter, rect, color);
    // Small sync checkmark/dot inside cloud
    painter.add(Shape::line(
        vec![
            point_in(rect, 0.38, 0.60),
            point_in(rect, 0.48, 0.70),
            point_in(rect, 0.64, 0.50),
        ],
        Stroke::new(1.15, color),
    ));
}

/// Draws CapCut's centered timeline-playhead empty-state graphic for the Projects section.
pub fn draw_empty_projects_icon(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(1.8, color);
    // Rounded horizontal timeline clip bar
    let clip_rect = Rect::from_min_max(point_in(rect, 0.04, 0.30), point_in(rect, 0.96, 0.84));
    painter.rect_stroke(clip_rect, CornerRadius::same(7), stroke, StrokeKind::Middle);
    // Playhead pill handle at top center
    let handle_rect = Rect::from_min_max(point_in(rect, 0.44, 0.04), point_in(rect, 0.56, 0.22));
    painter.rect_stroke(handle_rect, CornerRadius::same(3), stroke, StrokeKind::Middle);
    // Vertical playhead needle cutting through the clip bar
    painter.line_segment([point_in(rect, 0.50, 0.22), point_in(rect, 0.50, 0.98)], stroke);
}
