use eframe::egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke};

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
