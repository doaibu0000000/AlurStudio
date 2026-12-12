//! CapCut 9.9-matched `AI stylize` inspector tab.
//!
//! Renders the scrollable `AI effects` section (`Prompt`, `✦ Showcase ›`, prompt box with
//! `⤨ Random`, `Generate` button) and the `Style` section (12 wrapped category pills,
//! 4-column grid of 7 style cards with `✦ 82` credit + Pro badges, and floating overlay scrollbar).

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, Vec2,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;

const AI_STYLE_PILLS: [&str; 12] = [
    "Trending",
    "AI painting",
    "AI Photo",
    "Particle",
    "Expressions",
    "Hair Salon",
    "Motion",
    "Split",
    "Portrait",
    "Face swap",
    "Scene swap",
    "Video effects",
];

#[derive(Clone, Copy, Debug)]
struct AiStyleCardSpec {
    label: &'static str,
    pro: bool,
    credits: Option<u16>,
    tone: u8,
}

const AI_STYLE_CARDS: [AiStyleCardSpec; 7] = [
    AiStyleCardSpec { label: "None", pro: false, credits: None, tone: 0 },
    AiStyleCardSpec { label: "Surreal", pro: false, credits: None, tone: 1 },
    AiStyleCardSpec { label: "Transcende...", pro: true, credits: Some(82), tone: 2 },
    AiStyleCardSpec { label: "Cyber Future", pro: true, credits: Some(82), tone: 3 },
    AiStyleCardSpec { label: "Doll", pro: true, credits: Some(82), tone: 4 },
    AiStyleCardSpec { label: "Camera Sh...", pro: false, credits: None, tone: 5 },
    AiStyleCardSpec { label: "3D Zoom Pro", pro: false, credits: None, tone: 6 },
];

/// Renders CapCut 9.9 `AI stylize` inspector body inside `body_rect`.
pub fn render_ai_stylize_inspector_tab(
    ui: &mut egui::Ui,
    body_rect: Rect,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) {
    let fx_chk_id = egui::Id::NULL.with("ed_ai_fx_chk");
    let fx_exp_id = egui::Id::NULL.with("ed_ai_fx_exp");
    let st_chk_id = egui::Id::NULL.with("ed_ai_st_chk");
    let st_exp_id = egui::Id::NULL.with("ed_ai_st_exp");
    let pill_id = egui::Id::NULL.with("ed_ai_st_pill");
    let sel_id = egui::Id::NULL.with("ed_ai_st_sel");
    let scroll_id = egui::Id::NULL.with("ed_ai_scroll_y");

    let mut fx_on = ui.ctx().data(|d| d.get_temp::<bool>(fx_chk_id)).unwrap_or(false);
    let mut fx_exp = ui.ctx().data(|d| d.get_temp::<bool>(fx_exp_id)).unwrap_or(true);
    let mut st_on = ui.ctx().data(|d| d.get_temp::<bool>(st_chk_id)).unwrap_or(false);
    let mut st_exp = ui.ctx().data(|d| d.get_temp::<bool>(st_exp_id)).unwrap_or(true);
    let mut active_pill = ui.ctx().data(|d| d.get_temp::<usize>(pill_id)).unwrap_or(0);
    let mut selected_card = ui.ctx().data(|d| d.get_temp::<usize>(sel_id)).unwrap_or(0);
    let mut scroll_y = ui.ctx().data(|d| d.get_temp::<f32>(scroll_id)).unwrap_or(0.0);

    let scroll_rect = Rect::from_min_max(
        body_rect.min,
        Pos2::new(body_rect.max.x, (body_rect.max.y - 4.0).max(body_rect.min.y)),
    );
    let left_x = (scroll_rect.min.x + 12.0).round();
    let right_x = (scroll_rect.max.x - 12.0).round();
    let content_w = (right_x - left_x).max(120.0);

    // Measure wrapped category pill rows.
    let mut pill_rows = 1usize;
    let mut px_m = left_x;
    let mut pill_widths = [0.0f32; 12];
    for (i, &lbl) in AI_STYLE_PILLS.iter().enumerate() {
        let tw = cleartype_text.measure_width(ui, lbl, 10.5, CtWeight::Medium, Color32::WHITE, Color32::from_rgb(0x36, 0x36, 0x3A));
        let pw = (tw + 20.0).round();
        pill_widths[i] = pw;
        if px_m + pw > right_x && px_m > left_x {
            px_m = left_x;
            pill_rows += 1;
        }
        px_m += pw + 6.0;
    }

    let cols = 4usize;
    let gap_x = 10.0;
    let gap_y = 14.0;
    let tile_sz = ((content_w - (cols as f32 - 1.0) * gap_x) / cols as f32).floor().clamp(44.0, 62.0);
    let row_h = tile_sz + 18.0;
    let card_rows = AI_STYLE_CARDS.len().div_ceil(cols);

    let fx_h = if fx_exp { 196.0 } else { 38.0 };
    let st_h = if st_exp {
        38.0 + (pill_rows as f32) * 30.0 + 10.0 + (card_rows as f32) * row_h + (card_rows.saturating_sub(1) as f32) * gap_y + 16.0
    } else {
        38.0
    };
    let total_h = 12.0 + fx_h + 12.0 + st_h;
    let max_scroll = (total_h - scroll_rect.height()).max(0.0);

    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| scroll_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            scroll_y = (scroll_y - dy).clamp(0.0, max_scroll);
        }
    }
    scroll_y = scroll_y.clamp(0.0, max_scroll);
    ui.ctx().data_mut(|d| d.insert_temp(scroll_id, scroll_y));

    let text_primary = rgb(EditorPalette::TEXT_PRIMARY);
    ui.scope_builder(egui::UiBuilder::new().max_rect(scroll_rect), |ui| {
        ui.set_clip_rect(scroll_rect);
        let mut y = (scroll_rect.min.y + 14.0 - scroll_y).round();

        // --- 1. `AI effects ▲` section ---
        let fx_cy = (y + 10.0).round();
        let fx_chk = Rect::from_min_size(Pos2::new(left_x, (fx_cy - 6.0).round()), Vec2::splat(12.0));
        paint_checkbox_hit(ui, "ed_ai_fx_c", fx_chk, scroll_rect, &mut fx_on);
        ui.ctx().data_mut(|d| d.insert_temp(fx_chk_id, fx_on));
        let fx_lx = (fx_chk.max.x + 8.0).round();
        let fx_lw = cleartype_text.measure_width(ui, "AI effects", 11.5, CtWeight::SemiBold, text_primary, panel_bg);
        let fx_fold = Rect::from_min_size(Pos2::new(fx_lx, fx_cy - 11.0), Vec2::new(fx_lw + 18.0, 22.0)).intersect(scroll_rect);
        if fx_fold.is_positive() {
            let r = ui.interact(fx_fold, egui::Id::NULL.with("ed_ai_fx_fold"), Sense::click());
            if r.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if r.clicked() {
                fx_exp = !fx_exp;
                ui.ctx().data_mut(|d| d.insert_temp(fx_exp_id, fx_exp));
            }
        }
        cleartype_text.paint_left_center_w(ui, Pos2::new(fx_lx, fx_cy), "AI effects", 11.5, CtWeight::SemiBold, text_primary, panel_bg);
        paint_caret(ui.painter(), Pos2::new((fx_lx + fx_lw + 8.0).round(), fx_cy), fx_exp, Color32::from_rgb(0xA4, 0xA4, 0xAC));
        y += 32.0;

        if fx_exp {
            // `Prompt` + `✦ Showcase ›` row.
            let pr_cy = (y + 8.0).round();
            let prompt_fg = if fx_on { Color32::from_rgb(0xD4, 0xD4, 0xDA) } else { Color32::from_rgb(0x66, 0x66, 0x6C) };
            cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, pr_cy), "Prompt", 11.0, CtWeight::Regular, prompt_fg, panel_bg);
            let sc_fg = if fx_on { Color32::from_rgb(0x4E, 0xBA, 0xD8) } else { Color32::from_rgb(0x36, 0x6E, 0x7A) };
            let sc_w = cleartype_text.measure_width(ui, "Showcase", 11.0, CtWeight::Medium, sc_fg, panel_bg);
            let sc_x = (right_x - 10.0 - sc_w).round();
            // Tiny 4-point sparkle icon.
            let sp = Pos2::new(sc_x - 10.0, pr_cy);
            ui.painter().line_segment([Pos2::new(sp.x, sp.y - 4.5), Pos2::new(sp.x, sp.y + 4.5)], Stroke::new(1.2, sc_fg));
            ui.painter().line_segment([Pos2::new(sp.x - 4.5, sp.y), Pos2::new(sp.x + 4.5, sp.y)], Stroke::new(1.2, sc_fg));
            cleartype_text.paint_left_center_w(ui, Pos2::new(sc_x, pr_cy), "Showcase", 11.0, CtWeight::Medium, sc_fg, panel_bg);
            let ax = right_x - 3.0;
            ui.painter().line_segment([Pos2::new(ax - 2.0, pr_cy - 3.0), Pos2::new(ax + 1.0, pr_cy)], Stroke::new(1.2, sc_fg));
            ui.painter().line_segment([Pos2::new(ax + 1.0, pr_cy), Pos2::new(ax - 2.0, pr_cy + 3.0)], Stroke::new(1.2, sc_fg));
            y += 26.0;

            // Prompt input box with `⤨ Random` pill inside bottom-right.
            let box_r = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 68.0));
            let box_bg = Color32::from_rgb(0x1E, 0x1E, 0x20);
            ui.painter().rect_filled(box_r, CornerRadius::same(6), box_bg);
            let rnd_r = Rect::from_min_size(Pos2::new(box_r.max.x - 74.0, box_r.max.y - 28.0), Vec2::new(66.0, 20.0));
            let rnd_bg = Color32::from_rgb(0x28, 0x28, 0x2B);
            ui.painter().rect_filled(rnd_r, CornerRadius::same(4), rnd_bg);
            let rnd_fg = if fx_on { Color32::from_rgb(0xC8, 0xC8, 0xCE) } else { Color32::from_rgb(0x5E, 0x5E, 0x64) };
            // Tiny shuffle cross lines.
            let sx = rnd_r.min.x + 11.0;
            let sy = rnd_r.center().y;
            ui.painter().line_segment([Pos2::new(sx - 3.0, sy - 2.5), Pos2::new(sx + 3.0, sy + 2.5)], Stroke::new(1.0, rnd_fg));
            ui.painter().line_segment([Pos2::new(sx - 3.0, sy + 2.5), Pos2::new(sx + 3.0, sy - 2.5)], Stroke::new(1.0, rnd_fg));
            cleartype_text.paint_left_center_w(ui, Pos2::new(rnd_r.min.x + 20.0, rnd_r.center().y.round()), "Random", 10.0, CtWeight::Regular, rnd_fg, rnd_bg);
            y += 100.0;

            // Right-aligned `Generate` button.
            let gen_r = Rect::from_min_size(Pos2::new(right_x - 74.0, y), Vec2::new(74.0, 24.0));
            let gen_bg = if fx_on { rgb(EditorPalette::BRAND_CYAN) } else { Color32::from_rgb(0x54, 0x54, 0x58) };
            let gen_fg = if fx_on { Color32::WHITE } else { Color32::from_rgb(0x20, 0x20, 0x24) };
            ui.painter().rect_filled(gen_r, CornerRadius::same(4), gen_bg);
            cleartype_text.paint_center_w(ui, gen_r.center().round(), "Generate", 11.0, CtWeight::Medium, gen_fg, gen_bg);
            y += 42.0;
        }

        // --- 2. `Style ▲` section ---
        let st_cy = (y + 10.0).round();
        let st_chk = Rect::from_min_size(Pos2::new(left_x, (st_cy - 6.0).round()), Vec2::splat(12.0));
        paint_checkbox_hit(ui, "ed_ai_st_c", st_chk, scroll_rect, &mut st_on);
        ui.ctx().data_mut(|d| d.insert_temp(st_chk_id, st_on));
        let st_lx = (st_chk.max.x + 8.0).round();
        let st_lw = cleartype_text.measure_width(ui, "Style", 11.5, CtWeight::SemiBold, text_primary, panel_bg);
        let st_fold = Rect::from_min_size(Pos2::new(st_lx, st_cy - 11.0), Vec2::new(st_lw + 18.0, 22.0)).intersect(scroll_rect);
        if st_fold.is_positive() {
            let r = ui.interact(st_fold, egui::Id::NULL.with("ed_ai_st_fold"), Sense::click());
            if r.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if r.clicked() {
                st_exp = !st_exp;
                ui.ctx().data_mut(|d| d.insert_temp(st_exp_id, st_exp));
            }
        }
        cleartype_text.paint_left_center_w(ui, Pos2::new(st_lx, st_cy), "Style", 11.5, CtWeight::SemiBold, text_primary, panel_bg);
        paint_caret(ui.painter(), Pos2::new((st_lx + st_lw + 8.0).round(), st_cy), st_exp, Color32::from_rgb(0xA4, 0xA4, 0xAC));
        y += 34.0;

        if !st_exp {
            return;
        }

        // Wrapped 12 category pills.
        let mut px = left_x;
        for (i, &lbl) in AI_STYLE_PILLS.iter().enumerate() {
            let pw = pill_widths[i];
            if px + pw > right_x && px > left_x {
                px = left_x;
                y += 30.0;
            }
            let pr = Rect::from_min_size(Pos2::new(px.round(), y), Vec2::new(pw, 24.0));
            let hit = pr.intersect(scroll_rect);
            if hit.is_positive() {
                let r = ui.interact(hit, egui::Id::NULL.with(("ed_ai_pill", i)), Sense::click());
                if r.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if r.clicked() {
                    active_pill = i;
                    ui.ctx().data_mut(|d| d.insert_temp(pill_id, active_pill));
                }
            }
            let active = active_pill == i;
            let bg = if active { Color32::from_rgb(0x3A, 0x3A, 0x3E) } else { Color32::from_rgb(0x2F, 0x2F, 0x33) };
            let fg = if st_on && active {
                Color32::from_rgb(0xEC, 0xEC, 0xF0)
            } else if active {
                Color32::from_rgb(0x7E, 0x7E, 0x86)
            } else if st_on {
                Color32::from_rgb(0xA8, 0xA8, 0xB0)
            } else {
                Color32::from_rgb(0x64, 0x64, 0x6C)
            };
            ui.painter().rect_filled(pr, CornerRadius::same(12), bg);
            cleartype_text.paint_center_w(ui, pr.center().round(), lbl, 10.5, CtWeight::Medium, fg, bg);
            px += pw + 6.0;
        }
        y += 38.0;

        // 4-column grid of 7 style cards (`None` + 6 cards).
        let total_grid_w = cols as f32 * tile_sz + (cols as f32 - 1.0) * gap_x;
        let gx0 = (left_x + ((content_w - total_grid_w) * 0.5).max(0.0)).round();
        for (idx, item) in AI_STYLE_CARDS.iter().enumerate() {
            let row = idx / cols;
            let col = idx % cols;
            let tx = (gx0 + (col as f32) * (tile_sz + gap_x)).round();
            let ty = (y + (row as f32) * (row_h + gap_y)).round();
            let tile = Rect::from_min_size(Pos2::new(tx, ty), Vec2::splat(tile_sz));
            let hit = tile.intersect(scroll_rect);
            if hit.is_positive() {
                let r = ui.interact(hit, egui::Id::NULL.with(("ed_ai_card", idx)), Sense::click());
                if r.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if r.clicked() {
                    selected_card = idx;
                    ui.ctx().data_mut(|d| d.insert_temp(sel_id, selected_card));
                }
            }

            if item.tone == 0 {
                ui.painter().rect_filled(tile, CornerRadius::same(7), Color32::from_rgb(0x2D, 0x2D, 0x30));
                let cc = tile.center();
                let rad = 10.5;
                let sc = if st_on { Color32::from_rgb(0xA4, 0xA4, 0xAE) } else { Color32::from_rgb(0x5A, 0x5A, 0x60) };
                ui.painter().circle_stroke(cc, rad, Stroke::new(1.5, sc));
                let d = rad * std::f32::consts::FRAC_1_SQRT_2;
                ui.painter().line_segment([Pos2::new(cc.x - d, cc.y - d), Pos2::new(cc.x + d, cc.y + d)], Stroke::new(1.5, sc));
            } else {
                let base = match item.tone {
                    1 => Color32::from_rgb(0x3E, 0x54, 0x64),
                    2 => Color32::from_rgb(0x38, 0x38, 0x3A),
                    3 => Color32::from_rgb(0x46, 0x42, 0x3E),
                    4 => Color32::from_rgb(0x4C, 0x48, 0x46),
                    5 => Color32::from_rgb(0x48, 0x42, 0x44),
                    _ => Color32::from_rgb(0x42, 0x4A, 0x52),
                };
                let dim_alpha = if st_on { 255 } else { 155 };
                ui.painter().rect_filled(tile, CornerRadius::same(7), Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), dim_alpha));
                // Subtle stylized portrait accent circle.
                ui.painter().circle_filled(
                    Pos2::new(tile.center().x, tile.center().y - 2.0),
                    tile.width() * 0.24,
                    Color32::from_rgba_unmultiplied(0xA8, 0x98, 0x90, if st_on { 90 } else { 42 }),
                );

                // Credit badge `✦ 82` (top-left).
                if let Some(cr) = item.credits {
                    let cb = Rect::from_min_size(Pos2::new(tile.min.x + 4.0, tile.min.y + 4.0), Vec2::new(28.0, 13.0));
                    ui.painter().rect_filled(cb, CornerRadius::same(4), Color32::from_rgba_unmultiplied(0x16, 0x16, 0x18, 175));
                    cleartype_text.paint_center_w(
                        ui,
                        cb.center().round(),
                        &format!("✦ {cr}"),
                        8.5,
                        CtWeight::Medium,
                        Color32::from_rgba_unmultiplied(0xD8, 0xD8, 0xDE, if st_on { 240 } else { 145 }),
                        Color32::from_rgb(0x1E, 0x1E, 0x22),
                    );
                }
                // Pro diamond badge (top-right).
                if item.pro {
                    ui.painter().image(
                        editor_icons.proj_vip_diamond.id(),
                        Rect::from_min_size(Pos2::new(tile.max.x - 16.0, tile.min.y + 4.0), Vec2::splat(12.0)),
                        uv,
                        Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, if st_on { 240 } else { 115 }),
                    );
                }
            }

            if selected_card == idx {
                let border_c = if st_on {
                    rgb(EditorPalette::BRAND_CYAN)
                } else {
                    Color32::from_rgb(0x1C, 0x6E, 0x74)
                };
                ui.painter().rect_stroke(tile, CornerRadius::same(7), Stroke::new(1.5, border_c), egui::StrokeKind::Inside);
            }

            cleartype_text.paint_center_w(
                ui,
                Pos2::new(tile.center().x.round(), (tile.max.y + 9.5).round()),
                item.label,
                9.5,
                CtWeight::Regular,
                if st_on { Color32::from_rgb(0xB8, 0xB8, 0xC0) } else { Color32::from_rgb(0x5A, 0x5A, 0x62) },
                panel_bg,
            );
        }

        // Floating right-edge overlay scrollbar when content overflows.
        if max_scroll > 0.5 {
            let track_h = (scroll_rect.height() - 16.0).max(20.0);
            let ratio = (scroll_rect.height() / total_h).clamp(0.14, 0.9);
            let thumb_h = (track_h * ratio).max(26.0);
            let t = (scroll_y / max_scroll).clamp(0.0, 1.0);
            let ty = scroll_rect.min.y + 8.0 + t * (track_h - thumb_h);
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(scroll_rect.max.x - 5.5, ty), Vec2::new(4.0, thumb_h)),
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 76),
            );
        }
    });
}

fn paint_checkbox_hit(ui: &mut egui::Ui, id_key: &str, rect: Rect, clip: Rect, checked: &mut bool) {
    let hit = rect.expand(4.0).intersect(clip);
    if hit.is_positive() {
        let resp = ui.interact(hit, egui::Id::NULL.with(id_key), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            *checked = !*checked;
        }
    }
    if *checked {
        ui.painter().rect_filled(rect, CornerRadius::same(3), rgb(EditorPalette::BRAND_CYAN));
        let c = rect.center();
        ui.painter().line_segment([Pos2::new(c.x - 2.6, c.y + 0.2), Pos2::new(c.x - 0.6, c.y + 2.2)], Stroke::new(1.4, Color32::WHITE));
        ui.painter().line_segment([Pos2::new(c.x - 0.6, c.y + 2.2), Pos2::new(c.x + 3.0, c.y - 1.6)], Stroke::new(1.4, Color32::WHITE));
    } else {
        ui.painter().rect_filled(rect, CornerRadius::same(3), Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 58));
    }
}

fn paint_caret(painter: &egui::Painter, center: Pos2, up: bool, color: Color32) {
    let pts = if up {
        vec![Pos2::new(center.x, center.y - 2.5), Pos2::new(center.x - 3.5, center.y + 2.0), Pos2::new(center.x + 3.5, center.y + 2.0)]
    } else {
        vec![Pos2::new(center.x, center.y + 2.5), Pos2::new(center.x - 3.5, center.y - 2.0), Pos2::new(center.x + 3.5, center.y - 2.0)]
    };
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ai_stylize_tab_sections_match_capcut_screenshots() {
        assert_eq!(AI_STYLE_PILLS.len(), 12);
        assert_eq!(AI_STYLE_PILLS[0], "Trending");
        assert_eq!(AI_STYLE_PILLS[11], "Video effects");
        assert_eq!(AI_STYLE_CARDS.len(), 7);
        assert_eq!(AI_STYLE_CARDS[0].label, "None");
        assert_eq!(AI_STYLE_CARDS[2].credits, Some(82));
        assert!(AI_STYLE_CARDS[2].pro);
        assert_eq!(AI_STYLE_CARDS[6].label, "3D Zoom Pro");
    }
}
