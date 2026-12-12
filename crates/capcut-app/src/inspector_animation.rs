//! CapCut 9.9-matched `Animation` inspector tab (`In | Out | Combo`).
//!
//! Renders the segmented sub-tab bar (`In`, `Out`, `Combo`), search box
//! (`People are searching Rock Vertically`), `1px` `#373737` divider, horizontally scrollable
//! category pill strip (`★`, `Trending`, `Basic`, `Light`, `Glitch`, `Mask`), and the
//! centered favorites empty state icon + `"No favorites yet"`.

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, Vec2,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;

const ANIM_SUB_TABS: [&str; 3] = ["In", "Out", "Combo"];
const ANIM_CAT_PILLS: [&str; 5] = ["Trending", "Basic", "Light", "Glitch", "Mask"];

/// Renders CapCut 9.9 `Animation` inspector body inside `body_rect`.
pub fn render_animation_inspector_tab(
    ui: &mut egui::Ui,
    body_rect: Rect,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) {
    let sub_id = egui::Id::NULL.with("ed_anim_sub_tab");
    let cat_id = egui::Id::NULL.with("ed_anim_cat_idx");
    let pill_scroll_id = egui::Id::NULL.with("ed_anim_pill_scroll_x");

    let mut active_sub = ui.ctx().data(|d| d.get_temp::<usize>(sub_id)).unwrap_or(0);
    let mut active_cat = ui.ctx().data(|d| d.get_temp::<usize>(cat_id)).unwrap_or(0); // 0 = ★
    let mut pill_scroll_x = ui.ctx().data(|d| d.get_temp::<f32>(pill_scroll_id)).unwrap_or(0.0);

    let left_x = (body_rect.min.x + 12.0).round();
    let right_x = (body_rect.max.x - 12.0).round();
    let content_w = (right_x - left_x).max(120.0);

    // 1. Segmented sub-tab pill bar: `In | Out | Combo`.
    let seg_rect = Rect::from_min_size(
        Pos2::new(left_x, (body_rect.min.y + 10.0).round()),
        Vec2::new(content_w, 26.0),
    );
    let seg_bg = Color32::from_rgb(0x1D, 0x1D, 0x1F);
    ui.painter().rect_filled(seg_rect, CornerRadius::same(5), seg_bg);
    let cell_w = seg_rect.width() / (ANIM_SUB_TABS.len() as f32);
    for (i, &lbl) in ANIM_SUB_TABS.iter().enumerate() {
        let cell = Rect::from_min_size(
            Pos2::new(seg_rect.min.x + (i as f32) * cell_w, seg_rect.min.y),
            Vec2::new(cell_w, seg_rect.height()),
        );
        let resp = ui.interact(cell, egui::Id::NULL.with(("ed_anim_sub", i)), Sense::click());
        let active = active_sub == i;
        let cbg = if active {
            let fill = Color32::from_rgb(0x38, 0x38, 0x3C);
            ui.painter().rect_filled(cell.shrink(2.0), CornerRadius::same(4), fill);
            fill
        } else {
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            seg_bg
        };
        let fg = if active || resp.hovered() {
            rgb(EditorPalette::TEXT_PRIMARY)
        } else {
            Color32::from_rgb(0xB8, 0xB8, 0xC0)
        };
        cleartype_text.paint_center_w(
            ui,
            cell.center().round(),
            lbl,
            11.0,
            if active { CtWeight::Medium } else { CtWeight::Regular },
            fg,
            cbg,
        );
        if resp.clicked() {
            active_sub = i;
            ui.ctx().data_mut(|d| d.insert_temp(sub_id, active_sub));
        }
    }

    // 2. Search input box (`People are searching Rock Vertically`).
    let mut y = (seg_rect.max.y + 12.0).round();
    let s_rect = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 26.0));
    let s_bg = Color32::from_rgb(0x1E, 0x1E, 0x20);
    ui.painter().rect(
        s_rect,
        CornerRadius::same(4),
        s_bg,
        Stroke::new(1.0, Color32::from_rgb(0x38, 0x38, 0x3C)),
        egui::StrokeKind::Inside,
    );
    ui.painter().image(
        editor_icons.media_bar_search.id(),
        Rect::from_min_size(
            Pos2::new((s_rect.min.x + 7.0).round(), (s_rect.center().y - 7.0).round()),
            Vec2::splat(14.0),
        ),
        uv,
        Color32::from_rgb(0x78, 0x78, 0x7E),
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((s_rect.min.x + 26.0).round(), s_rect.center().y.round()),
        "People are searching Rock Vertically",
        10.5,
        CtWeight::Regular,
        Color32::from_rgb(0x7E, 0x7E, 0x84),
        s_bg,
    );
    y += 40.0;

    // 3. `1px` `#373737` divider.
    ui.painter().rect_filled(
        Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 1.0)),
        CornerRadius::ZERO,
        Color32::from_rgb(0x37, 0x37, 0x37),
    );
    y += 14.0;

    // 4. Horizontally scrollable category pill strip (`★`, `Trending`, `Basic`, `Light`, `Glitch`, `Mask`).
    let strip_rect = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 26.0));
    let mut total_pills_w = 34.0 + 8.0; // star pill + gap
    let mut widths = [0.0f32; 5];
    for (i, &lbl) in ANIM_CAT_PILLS.iter().enumerate() {
        let tw = cleartype_text.measure_width(ui, lbl, 10.5, CtWeight::Medium, Color32::WHITE, Color32::from_rgb(0x3A, 0x3A, 0x3E));
        widths[i] = (tw + 22.0).round();
        total_pills_w += widths[i] + 8.0;
    }
    let max_pill_scroll = (total_pills_w - strip_rect.width()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| strip_rect.contains(p))) {
        let dx = ui.input(|i| i.smooth_scroll_delta.x - i.smooth_scroll_delta.y);
        if dx.abs() > 0.1 {
            pill_scroll_x = (pill_scroll_x + dx).clamp(0.0, max_pill_scroll);
        }
    }
    pill_scroll_x = pill_scroll_x.clamp(0.0, max_pill_scroll);
    ui.ctx().data_mut(|d| d.insert_temp(pill_scroll_id, pill_scroll_x));

    ui.scope_builder(egui::UiBuilder::new().max_rect(strip_rect), |ui| {
        ui.set_clip_rect(strip_rect);
        let mut px = (strip_rect.min.x - pill_scroll_x).round();

        // Star pill (`0`).
        let star_r = Rect::from_min_size(Pos2::new(px, strip_rect.min.y + 1.0), Vec2::new(34.0, 24.0));
        let s_hit = star_r.intersect(strip_rect);
        if s_hit.is_positive() {
            let r = ui.interact(s_hit, egui::Id::NULL.with("ed_anim_cat_star"), Sense::click());
            if r.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if r.clicked() {
                active_cat = 0;
                ui.ctx().data_mut(|d| d.insert_temp(cat_id, active_cat));
            }
        }
        let s_active = active_cat == 0;
        let s_bg = if s_active { Color32::from_rgb(0x46, 0x46, 0x4B) } else { Color32::from_rgb(0x33, 0x33, 0x36) };
        ui.painter().rect_filled(star_r, CornerRadius::same(12), s_bg);
        paint_filled_star(
            ui.painter(),
            star_r.center(),
            5.2,
            2.3,
            if s_active { Color32::from_rgb(0xF0, 0xF0, 0xF4) } else { Color32::from_rgb(0xB8, 0xB8, 0xBE) },
        );
        px += star_r.width() + 8.0;

        for (i, &lbl) in ANIM_CAT_PILLS.iter().enumerate() {
            let pr = Rect::from_min_size(Pos2::new(px.round(), strip_rect.min.y + 1.0), Vec2::new(widths[i], 24.0));
            let hit = pr.intersect(strip_rect);
            if hit.is_positive() {
                let r = ui.interact(hit, egui::Id::NULL.with(("ed_anim_cat_p", i)), Sense::click());
                if r.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if r.clicked() {
                    active_cat = i + 1;
                    ui.ctx().data_mut(|d| d.insert_temp(cat_id, active_cat));
                }
            }
            let active = active_cat == i + 1;
            let bg = if active { Color32::from_rgb(0x46, 0x46, 0x4B) } else { Color32::from_rgb(0x33, 0x33, 0x36) };
            let fg = if active { Color32::from_rgb(0xF0, 0xF0, 0xF4) } else { Color32::from_rgb(0xB8, 0xB8, 0xBE) };
            ui.painter().rect_filled(pr, CornerRadius::same(12), bg);
            cleartype_text.paint_center_w(ui, pr.center().round(), lbl, 10.5, CtWeight::Medium, fg, bg);
            px += pr.width() + 8.0;
        }
    });

    // 5. Centered empty state (`★` box icon + `"No favorites yet"`).
    let empty_top = strip_rect.max.y + 12.0;
    let empty_cy = (empty_top + 46.0).min(body_rect.max.y - 40.0);
    let cx = body_rect.center().x.round();
    if active_cat == 0 {
        let icon_c = Color32::from_rgb(0x5E, 0x5E, 0x62);
        let box_r = Rect::from_center_size(Pos2::new(cx, empty_cy - 10.0), Vec2::new(26.0, 20.0));
        ui.painter().rect_stroke(box_r, CornerRadius::same(4), Stroke::new(1.5, icon_c), egui::StrokeKind::Inside);
        // Subtle top folder flap bar.
        ui.painter().line_segment(
            [Pos2::new(box_r.min.x + 1.0, box_r.min.y + 6.0), Pos2::new(box_r.max.x - 1.0, box_r.min.y + 6.0)],
            Stroke::new(1.3, icon_c),
        );
        // Tiny centered star inside the box.
        paint_filled_star(ui.painter(), Pos2::new(cx, box_r.min.y + 13.0), 3.4, 1.5, icon_c);
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(cx, (box_r.max.y + 18.0).round()),
            "No favorites yet",
            11.0,
            CtWeight::Regular,
            Color32::from_rgb(0x88, 0x88, 0x90),
            panel_bg,
        );
    } else {
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(cx, empty_cy.round()),
            "No animations loaded",
            11.0,
            CtWeight::Regular,
            Color32::from_rgb(0x7E, 0x7E, 0x84),
            panel_bg,
        );
    }
}

/// Draws a crisp concave 5-point filled star using a triangle-fan `egui::Mesh`.
fn paint_filled_star(painter: &egui::Painter, center: Pos2, outer_r: f32, inner_r: f32, color: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, color);
    for k in 0..10 {
        let ang = -std::f32::consts::FRAC_PI_2 + (k as f32) * std::f32::consts::PI / 5.0;
        let rad = if k % 2 == 0 { outer_r } else { inner_r };
        mesh.colored_vertex(Pos2::new(center.x + ang.cos() * rad, center.y + ang.sin() * rad), color);
    }
    for k in 0..10u32 {
        mesh.add_triangle(0, 1 + k, 1 + (k + 1) % 10);
    }
    painter.add(egui::Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_tab_sections_match_capcut_screenshots() {
        assert_eq!(ANIM_SUB_TABS, ["In", "Out", "Combo"]);
        assert_eq!(ANIM_CAT_PILLS, ["Trending", "Basic", "Light", "Glitch", "Mask"]);
    }
}
