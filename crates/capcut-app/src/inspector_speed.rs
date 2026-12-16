//! CapCut 9.9-matched `Speed` inspector tab (`Standard | Curve | Velocity effects`).
//!
//! Renders the complete `Speed > Standard` layout: segmented sub-tab bar with Pro diamond on
//! `Velocity effects`, `Speed` piecewise-tick slider with `1.00x` stepper, `Duration` dashed
//! arrow track with `20.2s` stepper, `Change audio pitch` pill toggle, `Smooth slow-mo`
//! slow-speed row, and fixed bottom `Reset` button footer.

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, Vec2,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;

const SPEED_SUB_TABS: [&str; 3] = ["Standard", "Curve", "Velocity effects"];
const SPEED_CURVE_PRESETS: [&str; 8] = [
    "None", "Custom", "Montage", "Hero", "Bullet", "Jump cut", "Flash in", "Flash out",
];
const VELOCITY_EFFECTS: [(&str, bool); 6] = [
    ("None", false),
    ("Flash", false),
    ("Blur shake", true),
    ("Fade blur", true),
    ("Retro zoom", true),
    ("Rainbow", true),
];
/// Tick anchors along the Speed slider (6 evenly-spaced vertical tick marks matching CapCut 9.9).
const SPEED_TICKS: [f32; 6] = [0.1, 1.0, 2.0, 5.0, 10.0, 100.0];
const DEFAULT_BASE_DURATION_S: f32 = 20.2;

fn speed_to_t(speed: f32) -> f32 {
    let s = speed.clamp(SPEED_TICKS[0], SPEED_TICKS[5]);
    for i in 0..5 {
        let a = SPEED_TICKS[i];
        let b = SPEED_TICKS[i + 1];
        if s <= b {
            let local = (s - a) / (b - a).max(0.0001);
            return (i as f32 + local) / 5.0;
        }
    }
    1.0
}

fn t_to_speed(t: f32) -> f32 {
    let clamped = t.clamp(0.0, 1.0) * 5.0;
    let idx = (clamped.floor() as usize).min(4);
    let local = clamped - idx as f32;
    let raw = SPEED_TICKS[idx] + local * (SPEED_TICKS[idx + 1] - SPEED_TICKS[idx]);
    (raw * 100.0).round() / 100.0
}

/// Renders CapCut 9.9 `Speed` inspector body inside `body_rect`.
#[allow(clippy::too_many_arguments)]
pub fn render_speed_inspector_tab(
    ui: &mut egui::Ui,
    body_rect: Rect,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) {
    let sub_id = egui::Id::NULL.with("ed_speed_sub_tab");
    let mut active_sub = ui.ctx().data(|d| d.get_temp::<usize>(sub_id)).unwrap_or(0);

    // --- 1. Sub-tab segmented pill bar: `Standard | Curve | [◆] Velocity effects` ---
    let seg_rect = Rect::from_min_size(
        Pos2::new((body_rect.min.x + 12.0).round(), (body_rect.min.y + 10.0).round()),
        Vec2::new((body_rect.width() - 24.0).max(120.0).round(), 26.0),
    );
    let seg_bg = Color32::from_rgb(0x1D, 0x1D, 0x1F);
    ui.painter().rect_filled(seg_rect, CornerRadius::same(5), seg_bg);

    let frac = [0.33_f32, 0.27_f32, 0.40_f32];
    let mut cx = seg_rect.min.x;
    for (i, &lbl) in SPEED_SUB_TABS.iter().enumerate() {
        let cw = if i == 2 {
            seg_rect.max.x - cx
        } else {
            (seg_rect.width() * frac[i]).round()
        };
        let cell = Rect::from_min_size(Pos2::new(cx, seg_rect.min.y), Vec2::new(cw, seg_rect.height()));
        cx += cw;

        let resp = ui.interact(cell, egui::Id::NULL.with(("ed_speed_sub", i)), Sense::click());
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
        if i == 2 {
            let tw = cleartype_text.measure_width(ui, lbl, 10.5, CtWeight::Medium, fg, cbg);
            let icon_sz = 13.0;
            let gap = 5.0;
            let start_x = (cell.center().x - (icon_sz + gap + tw) * 0.5).round();
            ui.painter().image(
                editor_icons.proj_vip_diamond.id(),
                Rect::from_min_size(Pos2::new(start_x, (cell.center().y - icon_sz * 0.5).round()), Vec2::splat(icon_sz)),
                uv,
                Color32::WHITE,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(start_x + icon_sz + gap, cell.center().y.round()),
                lbl,
                10.5,
                if active { CtWeight::Medium } else { CtWeight::Regular },
                fg,
                cbg,
            );
        } else {
            cleartype_text.paint_center_w(
                ui,
                cell.center().round(),
                lbl,
                10.5,
                if active { CtWeight::Medium } else { CtWeight::Regular },
                fg,
                cbg,
            );
        }
        if resp.clicked() {
            active_sub = i;
            ui.ctx().data_mut(|d| d.insert_temp(sub_id, active_sub));
        }
    }

    let sep_y = (seg_rect.max.y + 10.0).round();
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(body_rect.min.x + 12.0, sep_y),
            Vec2::new((body_rect.width() - 24.0).max(0.0), 1.0),
        ),
        CornerRadius::ZERO,
        Color32::from_rgb(0x2D, 0x2D, 0x31),
    );

    // Fixed bottom footer (`Reset` button) — shown on `Standard` only, matching CapCut 9.9.
    let footer_h = if active_sub == 0 { 38.0 } else { 0.0 };
    let footer_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x, (body_rect.max.y - footer_h).max(sep_y + 1.0)),
        body_rect.max,
    );
    let content_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x, sep_y + 1.0),
        Pos2::new(body_rect.max.x, footer_rect.min.y),
    );

    let speed_id = egui::Id::NULL.with("ed_speed_val");
    let pitch_id = egui::Id::NULL.with("ed_speed_pitch");
    let slowmo_id = egui::Id::NULL.with("ed_speed_slowmo");
    let scroll_id = egui::Id::NULL.with("ed_speed_scroll_y");
    let mut speed = ui.ctx().data(|d| d.get_temp::<f32>(speed_id)).unwrap_or(1.0);
    let mut pitch = ui.ctx().data(|d| d.get_temp::<bool>(pitch_id)).unwrap_or(false);
    let mut slowmo = ui.ctx().data(|d| d.get_temp::<bool>(slowmo_id)).unwrap_or(false);
    let mut scroll_y = ui.ctx().data(|d| d.get_temp::<f32>(scroll_id)).unwrap_or(0.0);

    if active_sub == 1 {
        render_speed_curve_sub_tab(ui, content_rect, panel_bg, cleartype_text);
        return;
    }
    if active_sub != 0 {
        render_velocity_effects_sub_tab(ui, content_rect, panel_bg, editor_icons, cleartype_text, uv);
        return;
    } else {
        let total_h = 212.0;
        let max_scroll = (total_h - content_rect.height()).max(0.0);
        if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| content_rect.contains(p))) {
            let dy = ui.input(|i| i.smooth_scroll_delta.y);
            if dy.abs() > 0.1 {
                scroll_y = (scroll_y - dy).clamp(0.0, max_scroll);
            }
        }
        scroll_y = scroll_y.clamp(0.0, max_scroll);
        ui.ctx().data_mut(|d| d.insert_temp(scroll_id, scroll_y));

        let left_x = (content_rect.min.x + 12.0).round();
        let right_x = (content_rect.max.x - 12.0).round();
        let text_primary = rgb(EditorPalette::TEXT_PRIMARY);
        let box_w = 72.0;
        let box_h = 22.0;

        ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
            ui.set_clip_rect(content_rect);
            let mut y = (content_rect.min.y + 14.0 - scroll_y).round();

            // --- 2. `Speed` row (6-tick slider + `1.00x` stepper box) ---
            cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, y + 6.0), "Speed", 11.5, CtWeight::Regular, text_primary, panel_bg);
            y += 28.0;

            let speed_box = Rect::from_min_size(Pos2::new(right_x - box_w, (y - box_h * 0.5).round()), Vec2::new(box_w, box_h));
            let track_min = left_x + 2.0;
            let track_max = (speed_box.min.x - 16.0).max(track_min + 60.0);
            let hit = Rect::from_min_max(Pos2::new(track_min - 4.0, y - 10.0), Pos2::new(track_max + 4.0, y + 10.0)).intersect(content_rect);
            if hit.is_positive() {
                let r = ui.interact(hit, egui::Id::NULL.with("ed_speed_slider"), Sense::click_and_drag());
                if r.hovered() || r.dragged() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if let Some(p) = r.interact_pointer_pos().filter(|_| r.clicked() || r.dragged()) {
                    let t = ((p.x - track_min) / (track_max - track_min)).clamp(0.0, 1.0);
                    speed = t_to_speed(t);
                    ui.ctx().data_mut(|d| d.insert_temp(speed_id, speed));
                }
            }

            let t = speed_to_t(speed);
            let knob_x = track_min + t * (track_max - track_min);
            // Inactive gray line + active white left segment.
            ui.painter().hline(track_min..=track_max, y, Stroke::new(2.0, Color32::from_rgb(0x4E, 0x4E, 0x52)));
            ui.painter().hline(track_min..=knob_x, y, Stroke::new(2.0, Color32::from_rgb(0xEC, 0xEC, 0xF0)));
            // 6 vertical tick marks.
            for ti in 0..6 {
                let tx = (track_min + (ti as f32 / 5.0) * (track_max - track_min)).round();
                ui.painter().line_segment(
                    [Pos2::new(tx, y - 4.5), Pos2::new(tx, y + 4.5)],
                    Stroke::new(1.2, Color32::from_rgb(0xE8, 0xE8, 0xEC)),
                );
            }
            // Pill knob.
            ui.painter().rect_filled(
                Rect::from_center_size(Pos2::new(knob_x, y), Vec2::new(7.5, 12.5)),
                CornerRadius::same(3),
                Color32::from_rgb(0xF4, 0xF4, 0xF8),
            );

            let speed_txt = format!("{speed:.2}x");
            if let Some(delta) = paint_stepper_box(ui, "ed_speed_st", speed_box, content_rect, &speed_txt, cleartype_text) {
                speed = (speed + delta * 0.1).clamp(SPEED_TICKS[0], SPEED_TICKS[5]);
                speed = (speed * 100.0).round() / 100.0;
                ui.ctx().data_mut(|d| d.insert_temp(speed_id, speed));
            }
            y += 30.0;

            // --- 3. `Duration` row (`20.2s` + dashed arrow track + `20.2s` stepper box) ---
            cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, y + 6.0), "Duration", 11.5, CtWeight::Regular, text_primary, panel_bg);
            y += 28.0;

            let dur_s = (DEFAULT_BASE_DURATION_S / speed.max(0.1)).clamp(0.1, 999.9);
            let dur_txt = format!("{dur_s:.1}s");
            let dur_box = Rect::from_min_size(Pos2::new(right_x - box_w, (y - box_h * 0.5).round()), Vec2::new(box_w, box_h));
            cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, y), &dur_txt, 11.0, CtWeight::Regular, Color32::from_rgb(0xD4, 0xD4, 0xDA), panel_bg);

            let dash_start = (left_x + 36.0).round();
            let dash_end = (dur_box.min.x - 16.0).max(dash_start + 30.0);
            let dash_col = Color32::from_rgb(0x5A, 0x5A, 0x60);
            ui.painter().line_segment([Pos2::new(dash_start, y - 4.5), Pos2::new(dash_start, y + 4.5)], Stroke::new(1.3, dash_col));
            let mut dx = dash_start + 3.0;
            while dx < dash_end - 8.0 {
                let seg_end = (dx + 5.0).min(dash_end - 6.0);
                ui.painter().line_segment([Pos2::new(dx, y), Pos2::new(seg_end, y)], Stroke::new(1.4, dash_col));
                dx += 8.0;
            }
            // Right triangle arrowhead.
            let ax = dash_end - 2.0;
            ui.painter().add(egui::Shape::convex_polygon(
                vec![Pos2::new(ax, y), Pos2::new(ax - 5.5, y - 3.8), Pos2::new(ax - 5.5, y + 3.8)],
                dash_col,
                Stroke::NONE,
            ));

            if let Some(delta) = paint_stepper_box(ui, "ed_dur_st", dur_box, content_rect, &dur_txt, cleartype_text) {
                let target_dur = (dur_s + delta * 0.5).clamp(0.2, 200.0);
                speed = ((DEFAULT_BASE_DURATION_S / target_dur) * 100.0).round() / 100.0;
                speed = speed.clamp(SPEED_TICKS[0], SPEED_TICKS[5]);
                ui.ctx().data_mut(|d| d.insert_temp(speed_id, speed));
            }
            y += 32.0;

            // --- 4. `Change audio pitch` pill toggle switch ---
            let p_cy = y + 8.0;
            cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, p_cy), "Change audio pitch", 11.5, CtWeight::Regular, text_primary, panel_bg);
            let sw_rect = Rect::from_min_size(Pos2::new(right_x - 32.0, (p_cy - 8.0).round()), Vec2::new(32.0, 16.0));
            let sw_hit = sw_rect.intersect(content_rect);
            if sw_hit.is_positive() {
                let r = ui.interact(sw_hit, egui::Id::NULL.with("ed_speed_pitch_sw"), Sense::click());
                if r.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if r.clicked() {
                    pitch = !pitch;
                    ui.ctx().data_mut(|d| d.insert_temp(pitch_id, pitch));
                }
            }
            let sw_bg = if pitch { rgb(EditorPalette::BRAND_CYAN) } else { Color32::from_rgb(0x48, 0x48, 0x4C) };
            ui.painter().rect_filled(sw_rect, CornerRadius::same(8), sw_bg);
            let thumb_x = if pitch { sw_rect.max.x - 8.0 } else { sw_rect.min.x + 8.0 };
            ui.painter().circle_filled(Pos2::new(thumb_x, sw_rect.center().y), 4.6, Color32::WHITE);
            y += 42.0;

            // --- 5. `Smooth slow-mo` row (enabled when speed < 1.0x) ---
            let slowmo_enabled = speed < 1.0;
            let sm_cy = y + 8.0;
            let chk = Rect::from_min_size(Pos2::new(left_x, (sm_cy - 6.0).round()), Vec2::splat(12.0));
            let chk_hit = chk.expand(4.0).intersect(content_rect);
            if slowmo_enabled && chk_hit.is_positive() {
                let r = ui.interact(chk_hit, egui::Id::NULL.with("ed_speed_sm_chk"), Sense::click());
                if r.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if r.clicked() {
                    slowmo = !slowmo;
                    ui.ctx().data_mut(|d| d.insert_temp(slowmo_id, slowmo));
                }
            }
            if slowmo_enabled && slowmo {
                ui.painter().rect_filled(chk, CornerRadius::same(3), rgb(EditorPalette::BRAND_CYAN));
                let cc = chk.center();
                ui.painter().line_segment([Pos2::new(cc.x - 2.6, cc.y + 0.2), Pos2::new(cc.x - 0.6, cc.y + 2.2)], Stroke::new(1.4, Color32::WHITE));
                ui.painter().line_segment([Pos2::new(cc.x - 0.6, cc.y + 2.2), Pos2::new(cc.x + 3.0, cc.y - 1.6)], Stroke::new(1.4, Color32::WHITE));
            } else {
                let alpha = if slowmo_enabled { 72 } else { 32 };
                ui.painter().rect_filled(chk, CornerRadius::same(3), Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, alpha));
            }
            let lbl_col = if slowmo_enabled { text_primary } else { Color32::from_rgb(0x6C, 0x6C, 0x72) };
            let mut tx = (chk.max.x + 8.0).round();
            let sm_w = cleartype_text.measure_width(ui, "Smooth slow-mo", 11.0, CtWeight::Medium, lbl_col, panel_bg);
            cleartype_text.paint_left_center_w(ui, Pos2::new(tx, sm_cy), "Smooth slow-mo", 11.0, CtWeight::Medium, lbl_col, panel_bg);
            tx += sm_w + 6.0;
            ui.painter().image(
                editor_icons.proj_vip_diamond.id(),
                Rect::from_min_size(Pos2::new(tx.round(), (sm_cy - 6.5).round()), Vec2::splat(13.0)),
                uv,
                if slowmo_enabled { Color32::WHITE } else { Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 110) },
            );
            tx += 17.0;
            let hint_w = cleartype_text.measure_width(ui, "Only slow-speed videos are supported.", 10.5, CtWeight::Regular, Color32::from_rgb(0x6E, 0x6E, 0x74), panel_bg);
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(tx.round(), sm_cy),
                "Only slow-speed videos are supported.",
                10.5,
                CtWeight::Regular,
                Color32::from_rgb(0x6E, 0x6E, 0x74),
                panel_bg,
            );
            let caret_x = (tx + hint_w + 7.0).min(right_x - 3.0);
            let caret_c = if slowmo_enabled { Color32::from_rgb(0xA4, 0xA4, 0xAC) } else { Color32::from_rgb(0x62, 0x62, 0x68) };
            ui.painter().add(egui::Shape::convex_polygon(
                vec![Pos2::new(caret_x, sm_cy + 2.2), Pos2::new(caret_x - 3.2, sm_cy - 1.8), Pos2::new(caret_x + 3.2, sm_cy - 1.8)],
                caret_c,
                Stroke::NONE,
            ));
        });
    }

    // --- 6. Fixed bottom `Reset` button footer ---
    ui.painter().rect_filled(
        footer_rect,
        crate::editor::panel_footer_corner_radius(true, true),
        panel_bg,
    );
    let rst_rect = Rect::from_min_size(
        Pos2::new((body_rect.max.x - 12.0 - 64.0).round(), (footer_rect.center().y - 12.0).round()),
        Vec2::new(64.0, 24.0),
    );
    let r_resp = ui.interact(rst_rect, egui::Id::NULL.with("ed_speed_reset_btn"), Sense::click());
    let r_bg = if r_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        Color32::from_rgb(0x52, 0x52, 0x58)
    } else {
        Color32::from_rgb(0x46, 0x46, 0x4B)
    };
    ui.painter().rect_filled(rst_rect, CornerRadius::same(4), r_bg);
    cleartype_text.paint_center_w(ui, rst_rect.center().round(), "Reset", 11.0, CtWeight::Medium, rgb(EditorPalette::TEXT_PRIMARY), r_bg);
    if r_resp.clicked() {
        ui.ctx().data_mut(|d| {
            d.insert_temp(speed_id, 1.0_f32);
            d.insert_temp(pitch_id, false);
            d.insert_temp(slowmo_id, false);
        });
    }
}

/// Renders CapCut 9.9 `Speed > Curve` 4×2 grid (`None`, `Custom`, `Montage`, `Hero`,
/// `Bullet`, `Jump cut`, `Flash in`, `Flash out`).
fn render_speed_curve_sub_tab(
    ui: &mut egui::Ui,
    rect: Rect,
    panel_bg: Color32,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let sel_id = egui::Id::NULL.with("ed_speed_curve_sel");
    let mut selected = ui.ctx().data(|d| d.get_temp::<usize>(sel_id)).unwrap_or(0);

    let left_x = (rect.min.x + 12.0).round();
    let right_x = (rect.max.x - 12.0).round();
    let content_w = (right_x - left_x).max(120.0);
    let cols = 4usize;
    let gap_x = 12.0;
    let gap_y = 14.0;
    let tile_sz = ((content_w - (cols as f32 - 1.0) * gap_x) / cols as f32).floor().clamp(44.0, 62.0);
    let row_h = tile_sz + 20.0;
    let total_grid_w = cols as f32 * tile_sz + (cols as f32 - 1.0) * gap_x;
    let gx0 = (left_x + ((content_w - total_grid_w) * 0.5).max(0.0)).round();
    let gy0 = (rect.min.y + 12.0).round();
    let yellow = Color32::from_rgb(0xF6, 0xCC, 0x2A);

    for (idx, &label) in SPEED_CURVE_PRESETS.iter().enumerate() {
        let row = idx / cols;
        let col = idx % cols;
        let tx = (gx0 + (col as f32) * (tile_sz + gap_x)).round();
        let ty = (gy0 + (row as f32) * (row_h + gap_y)).round();
        let tile = Rect::from_min_size(Pos2::new(tx, ty), Vec2::splat(tile_sz));
        let hit = tile.union(Rect::from_min_size(Pos2::new(tx, tile.max.y), Vec2::new(tile_sz, 18.0))).intersect(rect);
        let hovered = if hit.is_positive() {
            let r = ui.interact(hit, egui::Id::NULL.with(("ed_speed_curve_tile", idx)), Sense::click());
            if r.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if r.clicked() {
                selected = idx;
                ui.ctx().data_mut(|d| d.insert_temp(sel_id, selected));
            }
            r.hovered()
        } else {
            false
        };

        let is_sel = selected == idx;
        let bg = if hovered && !is_sel {
            Color32::from_rgb(0x3B, 0x3B, 0x3F)
        } else {
            Color32::from_rgb(0x34, 0x34, 0x38)
        };
        ui.painter().rect_filled(tile, CornerRadius::same(7), bg);
        if is_sel {
            ui.painter().rect_stroke(
                tile,
                CornerRadius::same(7),
                Stroke::new(1.6, rgb(EditorPalette::BRAND_CYAN)),
                egui::StrokeKind::Inside,
            );
        }

        let inner = tile.shrink(7.0);
        if idx == 0 {
            // `None` circle-slash icon.
            let cc = tile.center();
            let r = 10.5;
            let st = Stroke::new(1.5, Color32::from_rgb(0xA4, 0xA4, 0xAE));
            ui.painter().circle_stroke(cc, r, st);
            let d = r * std::f32::consts::FRAC_1_SQRT_2;
            ui.painter().line_segment([Pos2::new(cc.x - d, cc.y - d), Pos2::new(cc.x + d, cc.y + d)], st);
        } else if idx == 1 {
            // `Custom` 3 horizontal yellow slider bars with hollow knobs.
            let ratios = [0.28_f32, 0.50, 0.72];
            for (ri, &kr) in ratios.iter().enumerate() {
                let ly = (inner.min.y + inner.height() * (0.24 + ri as f32 * 0.26)).round();
                let kx = inner.min.x + inner.width() * kr;
                ui.painter().hline(inner.min.x + 2.0..=inner.max.x - 2.0, ly, Stroke::new(1.5, yellow));
                ui.painter().circle_filled(Pos2::new(kx, ly), 3.4, bg);
                ui.painter().circle_stroke(Pos2::new(kx, ly), 3.4, Stroke::new(1.5, yellow));
            }
        } else {
            // Subtle horizontal gridlines: top dashed, mid solid, bottom dashed.
            let gy_top = inner.min.y + inner.height() * 0.20;
            let gy_mid = inner.center().y;
            let gy_bot = inner.max.y - inner.height() * 0.20;
            let grid_c = Color32::from_rgb(0x4E, 0x4E, 0x54);
            ui.painter().hline(tile.min.x..=tile.max.x, gy_mid, Stroke::new(0.8, grid_c));
            for &dy in &[gy_top, gy_bot] {
                let mut dx = tile.min.x + 2.0;
                while dx < tile.max.x - 2.0 {
                    let end = (dx + 3.0).min(tile.max.x - 2.0);
                    ui.painter().line_segment([Pos2::new(dx, dy), Pos2::new(end, dy)], Stroke::new(0.8, grid_c));
                    dx += 6.0;
                }
            }
            // Smooth yellow speed curve polyline.
            let x0 = tile.min.x + 3.0;
            let x1 = tile.max.x - 3.0;
            let steps = 28usize;
            let mut pts = Vec::with_capacity(steps + 1);
            for s in 0..=steps {
                let u = s as f32 / steps as f32;
                let v = curve_preset_value(idx, u); // -1.0 (bottom) .. +1.0 (top)
                let py = gy_mid - v * (gy_mid - gy_top);
                pts.push(Pos2::new(x0 + u * (x1 - x0), py));
            }
            ui.painter().add(egui::Shape::line(pts, Stroke::new(1.6, yellow)));
        }

        cleartype_text.paint_center_w(
            ui,
            Pos2::new(tile.center().x.round(), (tile.max.y + 10.0).round()),
            label,
            10.5,
            CtWeight::Regular,
            Color32::from_rgb(0xD8, 0xD8, 0xDE),
            panel_bg,
        );
    }
}

/// Returns normalized vertical curve offset in `[-1.0, +1.0]` for `Speed > Curve` preset `idx`.
fn curve_preset_value(idx: usize, u: f32) -> f32 {
    let pi = std::f32::consts::PI;
    match idx {
        // Montage: mid -> high peak -> deep valley -> mid.
        2 => {
            if u < 0.14 { 0.0 }
            else if u < 0.56 {
                let t = (u - 0.14) / 0.42;
                (t * pi).sin().powf(0.85) * 0.96
            } else if u < 0.84 {
                let t = (u - 0.56) / 0.28;
                -(t * pi).sin().powf(0.85) * 1.05
            } else { 0.0 }
        }
        // Hero: mid -> left bump -> deep center dip -> right bump -> mid.
        3 => {
            let b1 = 0.85 * (-((u - 0.28) / 0.13).powi(2)).exp();
            let b2 = 0.85 * (-((u - 0.72) / 0.13).powi(2)).exp();
            let dip = -1.25 * (-((u - 0.50) / 0.10).powi(2)).exp();
            (b1 + b2 + dip).clamp(-1.05, 0.95)
        }
        // Bullet: high -> deep center valley -> high.
        4 => {
            0.88 - 1.72 * (-((u - 0.50) / 0.14).powi(2)).exp()
        }
        // Jump cut: low -> sharp center peak -> low.
        5 => {
            -0.55 + 1.55 * (-((u - 0.50) / 0.10).powi(2)).exp()
        }
        // Flash in: high -> smooth drop to mid.
        6 => {
            let t = ((u - 0.30) / 0.34).clamp(0.0, 1.0);
            let s = t * t * (3.0 - 2.0 * t);
            0.88 * (1.0 - s)
        }
        // Flash out: mid -> smooth rise to high.
        7 => {
            let t = ((u - 0.34) / 0.34).clamp(0.0, 1.0);
            let s = t * t * (3.0 - 2.0 * t);
            0.88 * s
        }
        _ => 0.0,
    }
}

/// Renders CapCut 9.9 `Speed > Velocity effects` collapsible section (`[✓] Velocity effects ▲ ↺`)
/// and 6-card grid (`None`, `Flash`, `Blur shake`, `Fade blur`, `Retro zoom`, `Rainbow`).
fn render_velocity_effects_sub_tab(
    ui: &mut egui::Ui,
    rect: Rect,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) {
    let chk_id = egui::Id::NULL.with("ed_speed_vel_chk");
    let exp_id = egui::Id::NULL.with("ed_speed_vel_exp");
    let sel_id = egui::Id::NULL.with("ed_speed_vel_sel");
    let mut enabled = ui.ctx().data(|d| d.get_temp::<bool>(chk_id)).unwrap_or(true);
    let mut expanded = ui.ctx().data(|d| d.get_temp::<bool>(exp_id)).unwrap_or(true);
    let mut selected = ui.ctx().data(|d| d.get_temp::<usize>(sel_id)).unwrap_or(0);

    let left_x = (rect.min.x + 12.0).round();
    let right_x = (rect.max.x - 12.0).round();
    let content_w = (right_x - left_x).max(120.0);
    let hdr_cy = (rect.min.y + 22.0).round();

    // 1. Header row: cyan checkbox + `Velocity effects ▲` + right `↺` reset.
    let chk_r = Rect::from_min_size(Pos2::new(left_x, (hdr_cy - 6.0).round()), Vec2::splat(12.0));
    let chk_hit = chk_r.expand(4.0).intersect(rect);
    if chk_hit.is_positive() {
        let r = ui.interact(chk_hit, egui::Id::NULL.with("ed_speed_vel_c"), Sense::click());
        if r.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if r.clicked() {
            enabled = !enabled;
            ui.ctx().data_mut(|d| d.insert_temp(chk_id, enabled));
        }
    }
    if enabled {
        ui.painter().rect_filled(chk_r, CornerRadius::same(3), rgb(EditorPalette::BRAND_CYAN));
        let cc = chk_r.center();
        ui.painter().line_segment([Pos2::new(cc.x - 2.6, cc.y + 0.2), Pos2::new(cc.x - 0.6, cc.y + 2.2)], Stroke::new(1.4, Color32::WHITE));
        ui.painter().line_segment([Pos2::new(cc.x - 0.6, cc.y + 2.2), Pos2::new(cc.x + 3.0, cc.y - 1.6)], Stroke::new(1.4, Color32::WHITE));
    } else {
        ui.painter().rect_filled(chk_r, CornerRadius::same(3), Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 58));
    }

    let lbl_x = (chk_r.max.x + 8.0).round();
    let lbl_c = rgb(EditorPalette::TEXT_PRIMARY);
    let lbl_w = cleartype_text.measure_width(ui, "Velocity effects", 11.5, CtWeight::SemiBold, lbl_c, panel_bg);
    let fold_hit = Rect::from_min_size(Pos2::new(lbl_x, hdr_cy - 11.0), Vec2::new(lbl_w + 18.0, 22.0)).intersect(rect);
    if fold_hit.is_positive() {
        let r = ui.interact(fold_hit, egui::Id::NULL.with("ed_speed_vel_fold"), Sense::click());
        if r.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if r.clicked() {
            expanded = !expanded;
            ui.ctx().data_mut(|d| d.insert_temp(exp_id, expanded));
        }
    }
    cleartype_text.paint_left_center_w(ui, Pos2::new(lbl_x, hdr_cy), "Velocity effects", 11.5, CtWeight::SemiBold, lbl_c, panel_bg);
    let cx = (lbl_x + lbl_w + 8.0).round();
    let caret_pts = if expanded {
        vec![Pos2::new(cx, hdr_cy - 2.5), Pos2::new(cx - 3.5, hdr_cy + 2.0), Pos2::new(cx + 3.5, hdr_cy + 2.0)]
    } else {
        vec![Pos2::new(cx, hdr_cy + 2.5), Pos2::new(cx - 3.5, hdr_cy - 2.0), Pos2::new(cx + 3.5, hdr_cy - 2.0)]
    };
    ui.painter().add(egui::Shape::convex_polygon(caret_pts, Color32::from_rgb(0xA4, 0xA4, 0xAC), Stroke::NONE));

    let rr = Rect::from_min_size(Pos2::new((right_x - 20.0).round(), (hdr_cy - 9.0).round()), Vec2::splat(18.0));
    let r_resp = ui.interact(rr.intersect(rect), egui::Id::NULL.with("ed_speed_vel_rst"), Sense::click());
    if r_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if r_resp.clicked() {
        ui.ctx().data_mut(|d| {
            d.insert_temp(chk_id, true);
            d.insert_temp(sel_id, 0_usize);
        });
    }
    ui.painter().image(
        editor_icons.insp_reset.id(),
        rr,
        uv,
        if enabled { Color32::from_rgb(0xD4, 0xD4, 0xDA) } else { Color32::from_rgba_unmultiplied(0xC8, 0xC8, 0xCE, 95) },
    );

    if !expanded {
        return;
    }

    // 2. 4-column grid of 6 cards (`None`, `Flash`, `Blur shake`, `Fade blur`, `Retro zoom`, `Rainbow`).
    let cols = 4usize;
    let gap_x = 12.0;
    let gap_y = 14.0;
    let tile_sz = ((content_w - (cols as f32 - 1.0) * gap_x) / cols as f32).floor().clamp(44.0, 62.0);
    let row_h = tile_sz + 20.0;
    let total_grid_w = cols as f32 * tile_sz + (cols as f32 - 1.0) * gap_x;
    let gx0 = (left_x + ((content_w - total_grid_w) * 0.5).max(0.0)).round();
    let gy0 = (hdr_cy + 26.0).round();

    for (idx, &(label, pro)) in VELOCITY_EFFECTS.iter().enumerate() {
        let row = idx / cols;
        let col = idx % cols;
        let tx = (gx0 + (col as f32) * (tile_sz + gap_x)).round();
        let ty = (gy0 + (row as f32) * (row_h + gap_y)).round();
        let tile = Rect::from_min_size(Pos2::new(tx, ty), Vec2::splat(tile_sz));
        let hit = tile.union(Rect::from_min_size(Pos2::new(tx, tile.max.y), Vec2::new(tile_sz, 18.0))).intersect(rect);
        if hit.is_positive() {
            let r = ui.interact(hit, egui::Id::NULL.with(("ed_speed_vel_tile", idx)), Sense::click());
            if r.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if r.clicked() {
                selected = idx;
                ui.ctx().data_mut(|d| d.insert_temp(sel_id, selected));
            }
        }

        let is_sel = selected == idx;
        if idx == 0 {
            ui.painter().rect_filled(tile, CornerRadius::same(7), Color32::from_rgb(0x34, 0x34, 0x38));
            let cc = tile.center();
            let rad = 10.5;
            let st = Stroke::new(1.5, Color32::from_rgb(0xA4, 0xA4, 0xAE));
            ui.painter().circle_stroke(cc, rad, st);
            let d = rad * std::f32::consts::FRAC_1_SQRT_2;
            ui.painter().line_segment([Pos2::new(cc.x - d, cc.y - d), Pos2::new(cc.x + d, cc.y + d)], st);
        } else {
            paint_velocity_preview_tile(ui.painter(), tile, idx);
        }

        if pro {
            ui.painter().image(
                editor_icons.proj_vip_diamond.id(),
                Rect::from_min_size(Pos2::new(tile.max.x - 16.0, tile.min.y + 4.0), Vec2::splat(12.0)),
                uv,
                Color32::WHITE,
            );
        }
        if is_sel {
            ui.painter().rect_stroke(
                tile,
                CornerRadius::same(7),
                Stroke::new(1.6, rgb(EditorPalette::BRAND_CYAN)),
                egui::StrokeKind::Inside,
            );
        }

        cleartype_text.paint_center_w(
            ui,
            Pos2::new(tile.center().x.round(), (tile.max.y + 10.0).round()),
            label,
            10.5,
            CtWeight::Regular,
            if is_sel { Color32::from_rgb(0xE8, 0xE8, 0xEC) } else { Color32::from_rgb(0xA4, 0xA4, 0xAC) },
            panel_bg,
        );
    }
}

/// Draws a clean stylized speed-motion preview card (sky + horizon road + effect tint)
/// matching each CapCut `Velocity effects` preset without bundling third-party stock imagery.
fn paint_velocity_preview_tile(painter: &egui::Painter, rect: Rect, idx: usize) {
    let sky = match idx {
        1 => Color32::from_rgb(0xB8, 0xDC, 0xF8), // Flash: bright crisp sky
        2 => Color32::from_rgb(0x9C, 0xC6, 0xEE), // Blur shake: cool blue-cyan
        3 => Color32::from_rgb(0x88, 0xA4, 0xC4), // Fade blur: soft muted haze
        4 => Color32::from_rgb(0xB4, 0xAA, 0xA0), // Retro zoom: warm film tint
        5 => Color32::from_rgb(0xC8, 0xBC, 0xD8), // Rainbow: pastel prism sky
        _ => Color32::from_rgb(0x40, 0x40, 0x44),
    };
    let ground = match idx {
        1 => Color32::from_rgb(0x88, 0x74, 0x62),
        2 => Color32::from_rgb(0x6C, 0x6A, 0x72),
        3 => Color32::from_rgb(0x62, 0x60, 0x64),
        4 => Color32::from_rgb(0x78, 0x62, 0x52),
        5 => Color32::from_rgb(0x86, 0x66, 0x74),
        _ => Color32::from_rgb(0x32, 0x32, 0x36),
    };
    painter.rect_filled(rect, CornerRadius::same(7), sky);
    let mid_y = rect.min.y + rect.height() * 0.56;
    let bot_rect = Rect::from_min_max(Pos2::new(rect.min.x, mid_y), rect.max);
    painter.rect_filled(bot_rect, CornerRadius { nw: 0, ne: 0, sw: 7, se: 7 }, ground);
    // Warm horizon band.
    painter.rect_filled(
        Rect::from_min_size(Pos2::new(rect.min.x, mid_y - 3.0), Vec2::new(rect.width(), 6.0)),
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(0xE8, 0xAE, 0x68, 170),
    );
    // Perspective lane stripes echoing motion energy.
    let vp = Pos2::new(rect.center().x, mid_y - 1.0);
    let left_col = match idx {
        5 => Color32::from_rgba_unmultiplied(0xF6, 0x64, 0x78, 180),
        _ => Color32::from_rgba_unmultiplied(0x3C, 0xA4, 0xE8, 175),
    };
    let right_col = match idx {
        5 => Color32::from_rgba_unmultiplied(0xF6, 0xC4, 0x42, 180),
        _ => Color32::from_rgba_unmultiplied(0xE8, 0x64, 0x52, 170),
    };
    painter.line_segment([vp, Pos2::new(rect.min.x + rect.width() * 0.14, rect.max.y - 1.0)], Stroke::new(1.5, left_col));
    painter.line_segment([vp, Pos2::new(rect.max.x - rect.width() * 0.14, rect.max.y - 1.0)], Stroke::new(1.5, right_col));
    // Stylized dynamic green jacket silhouette accent centered in frame.
    let body_c = match idx {
        3 => Color32::from_rgba_unmultiplied(0x18, 0xB8, 0x54, 210),
        _ => Color32::from_rgb(0x10, 0xCE, 0x4C),
    };
    let bx = rect.center().x + 2.0;
    let by = rect.min.y + rect.height() * 0.40;
    painter.rect_filled(Rect::from_center_size(Pos2::new(bx, by), Vec2::new(12.0, 17.0)), CornerRadius::same(4), body_c);
    painter.circle_filled(Pos2::new(bx + 1.0, by - 12.0), 4.0, Color32::from_rgb(0xA8, 0x8E, 0x76));
    painter.line_segment([Pos2::new(bx - 1.5, by + 8.0), Pos2::new(bx + 2.0, by + 20.0)], Stroke::new(3.2, Color32::from_rgb(0x1C, 0x1E, 0x24)));
    // Subtle effect overlay wash.
    let wash = match idx {
        1 => Some(Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 42)),
        2 => Some(Color32::from_rgba_unmultiplied(0x70, 0xC8, 0xFF, 28)),
        4 => Some(Color32::from_rgba_unmultiplied(0x52, 0x3A, 0x24, 34)),
        5 => Some(Color32::from_rgba_unmultiplied(0xE8, 0x62, 0x8C, 30)),
        _ => None,
    };
    if let Some(c) = wash {
        painter.rect_filled(rect, CornerRadius::same(7), c);
    }
}

fn paint_stepper_box(
    ui: &mut egui::Ui,
    id_key: &str,
    rect: Rect,
    clip: Rect,
    text: &str,
    cleartype_text: &mut ClearTypeTextCache,
) -> Option<f32> {
    let box_bg = Color32::from_rgb(0x2E, 0x2E, 0x31);
    ui.painter().rect_filled(rect, CornerRadius::same(4), box_bg);
    let strip_w = 15.0;
    cleartype_text.paint_center_w(
        ui,
        Pos2::new((rect.min.x + (rect.width() - strip_w) * 0.5).round(), rect.center().y.round()),
        text,
        11.0,
        CtWeight::Regular,
        rgb(EditorPalette::TEXT_PRIMARY),
        box_bg,
    );
    let strip = Rect::from_min_size(Pos2::new(rect.max.x - strip_w, rect.min.y), Vec2::new(strip_w, rect.height()));
    ui.painter().rect_filled(strip, CornerRadius { nw: 0, sw: 0, ne: 4, se: 4 }, Color32::from_rgb(0x36, 0x36, 0x3A));

    let up_r = Rect::from_min_max(strip.min, Pos2::new(strip.max.x, strip.center().y)).intersect(clip);
    let dn_r = Rect::from_min_max(Pos2::new(strip.min.x, strip.center().y), strip.max).intersect(clip);
    let mut delta = None;
    if up_r.is_positive() {
        let ru = ui.interact(up_r, egui::Id::NULL.with((id_key, "u")), Sense::click());
        if ru.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if ru.clicked() {
            delta = Some(1.0);
        }
    }
    if dn_r.is_positive() {
        let rd = ui.interact(dn_r, egui::Id::NULL.with((id_key, "d")), Sense::click());
        if rd.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if rd.clicked() {
            delta = Some(-1.0);
        }
    }
    let ax = strip.center().x;
    let ay = strip.center().y;
    let sc = Color32::from_rgb(0xC8, 0xC8, 0xCE);
    ui.painter().line_segment([Pos2::new(ax - 2.3, ay - 2.0), Pos2::new(ax, ay - 4.3)], Stroke::new(1.2, sc));
    ui.painter().line_segment([Pos2::new(ax, ay - 4.3), Pos2::new(ax + 2.3, ay - 2.0)], Stroke::new(1.2, sc));
    ui.painter().line_segment([Pos2::new(ax - 2.3, ay + 2.0), Pos2::new(ax, ay + 4.3)], Stroke::new(1.2, sc));
    ui.painter().line_segment([Pos2::new(ax, ay + 4.3), Pos2::new(ax + 2.3, ay + 2.0)], Stroke::new(1.2, sc));
    delta
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_tab_defaults_and_tick_mapping_match_capcut() {
        assert_eq!(SPEED_SUB_TABS, ["Standard", "Curve", "Velocity effects"]);
        assert_eq!(SPEED_CURVE_PRESETS, ["None", "Custom", "Montage", "Hero", "Bullet", "Jump cut", "Flash in", "Flash out"]);
        assert_eq!(VELOCITY_EFFECTS.len(), 6);
        assert_eq!(VELOCITY_EFFECTS[0], ("None", false));
        assert_eq!(VELOCITY_EFFECTS[1], ("Flash", false));
        assert_eq!(VELOCITY_EFFECTS[5], ("Rainbow", true));
        assert!((speed_to_t(1.0) - 0.2).abs() < 0.001);
        assert!((t_to_speed(0.2) - 1.0).abs() < 0.001);
        assert!((t_to_speed(0.0) - 0.1).abs() < 0.001);
        assert!((t_to_speed(1.0) - 100.0).abs() < 0.001);
    }
}
