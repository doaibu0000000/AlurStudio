//! CapCut 10.0 Caption / Text Inspector Panel (`caption_inspector_ui.rs`).
//!
//! Matches Panel 2 (`frame_032.png`, `frame_038.png`, `frame_046.png`) shown automatically
//! when one or more caption clips on the Timeline are selected:
//! - Header tabs: `Captions` | `Text` (default cyan) | `Animation` | `Text to speech` | `AI...`
//! - `Text` sub-tabs: `Basic` | `Templates` | `Bubble` | `Effects`
//! - `Basic` controls: `[✓] Apply to all`, `Font` (`System` combo + stepper), `Font size`
//!   (`4..=36` slider + numeric box `10` + stepper), `Pattern` (`B` `U` `I`), `Case`
//!   (`TT` `tt` `Tt`), and fixed footer `Save as preset`.
//! - `Captions` tab: scrollable batch list of all generated/imported caption clips with live
//!   inline text editing synced immediately to Timeline and Player preview.

use capcut_core::editor::{EditorLayoutMetrics, EditorPalette};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use timeline::{CaptionCaseMode, EditorWorkspaceState};

use super::captions_panel_ui::paint_chevron;
use super::{paint_panel_shell, EditorUiState};
use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

const CAPTION_INSPECTOR_TABS: [&str; 5] = [
    "Captions",
    "Text",
    "Animation",
    "Text to speech",
    "AI stylize",
];
const TEXT_SUBTABS: [&str; 4] = ["Basic", "Templates", "Bubble", "Effects"];
const FONT_FAMILIES: [&str; 7] = [
    "System",
    "CapCut Sans",
    "Segoe UI",
    "Arial",
    "Georgia",
    "Consolas",
    "Impact",
];

/// Renders CapCut 10.0's Caption/Text Inspector inside Panel 2 (`rects.details`).
pub(super) fn show_caption_inspector_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let now = ui.input(|i| i.time);
    let panel_bg = rgb(EditorPalette::PANEL_BG);
    let header_bg = rgb(EditorPalette::PANEL_HEADER_BG);
    let (header_rect, body_rect) =
        paint_panel_shell(ui.painter(), rect, EditorLayoutMetrics::PANEL_HEADER_HEIGHT);

    // 1. Top tab bar (`Captions | Text | Animation | Text to speech | AI...` + `>` scroll arrow).
    let tab_scroll_id = egui::Id::NULL.with("ed_cap_insp_tab_scroll");
    let mut tab_scroll = ui.ctx().data(|d| d.get_temp::<f32>(tab_scroll_id)).unwrap_or(0.0);
    let arrow_w = 22.0;
    let tab_area = Rect::from_min_max(
        header_rect.min,
        Pos2::new((header_rect.max.x - arrow_w).max(header_rect.min.x + 40.0), header_rect.max.y),
    );
    let mut tab_widths = Vec::with_capacity(CAPTION_INSPECTOR_TABS.len());
    for &lbl in &CAPTION_INSPECTOR_TABS {
        let w = cleartype_text.measure_width(ui, lbl, 12.0, CtWeight::SemiBold, Color32::WHITE, header_bg);
        tab_widths.push(w + 22.0);
    }
    let total_w: f32 = tab_widths.iter().sum::<f32>() + 8.0;
    let max_tab_scroll = (total_w - tab_area.width()).max(0.0);
    tab_scroll = tab_scroll.clamp(0.0, max_tab_scroll);

    ui.scope_builder(egui::UiBuilder::new().max_rect(tab_area), |ui| {
        ui.set_clip_rect(tab_area);
        let mut x = (tab_area.min.x + 6.0 - tab_scroll).round();
        let cy = tab_area.center().y.round();
        for (idx, (&lbl, &tw)) in CAPTION_INSPECTOR_TABS.iter().zip(tab_widths.iter()).enumerate() {
            let tr = Rect::from_min_size(Pos2::new(x, tab_area.min.y), Vec2::new(tw, tab_area.height()));
            let hit = tr.intersect(tab_area);
            let resp = if hit.is_positive() {
                ui.interact(hit, egui::Id::NULL.with(("ed_cap_insp_tab", idx)), Sense::click())
            } else {
                ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_cap_insp_tab", idx)), Sense::hover())
            };
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                state.caption_inspector_tab = idx;
            }
            let active = state.caption_inspector_tab == idx;
            let fg = if active {
                rgb(EditorPalette::BRAND_CYAN)
            } else if resp.hovered() {
                Color32::WHITE
            } else {
                Color32::from_rgb(0xC6, 0xC6, 0xCE)
            };
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(tr.center().x.round(), cy),
                lbl,
                12.0,
                if active { CtWeight::SemiBold } else { CtWeight::Medium },
                fg,
                header_bg,
            );
            x += tw;
        }
    });

    // Right scroll chevron pill (`>`).
    let arrow_r = Rect::from_min_size(
        Pos2::new(header_rect.max.x - 18.0, (header_rect.center().y - 10.0).round()),
        Vec2::new(16.0, 20.0),
    );
    let a_resp = ui.interact(arrow_r, egui::Id::NULL.with("ed_cap_insp_scroll_btn"), Sense::click());
    let a_bg = if a_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        Color32::from_rgb(0x46, 0x46, 0x4C)
    } else {
        Color32::from_rgb(0x32, 0x32, 0x36)
    };
    ui.painter().rect_filled(arrow_r, CornerRadius::same(4), a_bg);
    let ac = arrow_r.center();
    let ast = Stroke::new(1.3, Color32::from_rgb(0xC8, 0xC8, 0xD0));
    if tab_scroll >= max_tab_scroll - 1.0 && max_tab_scroll > 0.5 {
        ui.painter().line_segment([Pos2::new(ac.x + 1.8, ac.y - 3.2), Pos2::new(ac.x - 1.8, ac.y)], ast);
        ui.painter().line_segment([Pos2::new(ac.x - 1.8, ac.y), Pos2::new(ac.x + 1.8, ac.y + 3.2)], ast);
    } else {
        ui.painter().line_segment([Pos2::new(ac.x - 1.8, ac.y - 3.2), Pos2::new(ac.x + 1.8, ac.y)], ast);
        ui.painter().line_segment([Pos2::new(ac.x + 1.8, ac.y), Pos2::new(ac.x - 1.8, ac.y + 3.2)], ast);
    }
    if a_resp.clicked() && max_tab_scroll > 0.5 {
        tab_scroll = if tab_scroll >= max_tab_scroll - 1.0 { 0.0 } else { max_tab_scroll };
    }
    ui.ctx().data_mut(|d| d.insert_temp(tab_scroll_id, tab_scroll));

    // 2. Body dispatch (`0 = Captions`, `1 = Text`, others = clean category placeholder).
    match state.caption_inspector_tab {
        0 => show_captions_batch_list_tab(ui, body_rect, state, cleartype_text, panel_bg),
        1 => show_caption_text_tab(ui, body_rect, state, ui_state, cleartype_text, panel_bg, now),
        other => {
            let title = CAPTION_INSPECTOR_TABS.get(other).copied().unwrap_or("Text");
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(body_rect.center().x.round(), (body_rect.center().y - 6.0).round()),
                title,
                12.5,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_SECONDARY),
                panel_bg,
            );
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(body_rect.center().x.round(), (body_rect.center().y + 14.0).round()),
                "Select a preset to apply to captions",
                11.0,
                CtWeight::Regular,
                rgb(EditorPalette::TEXT_MUTED),
                panel_bg,
            );
        }
    }
}

/// `Captions` batch editor tab: lists every caption clip with timestamp & live inline `TextEdit`.
fn show_captions_batch_list_tab(
    ui: &mut egui::Ui,
    body_rect: Rect,
    state: &mut EditorWorkspaceState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
) {
    if state.caption_clips.is_empty() {
        cleartype_text.paint_center_w(
            ui,
            body_rect.center().round(),
            "No captions on timeline",
            11.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            panel_bg,
        );
        return;
    }
    let inner = body_rect.shrink2(Vec2::new(12.0, 10.0));
    let scroll_id = egui::Id::NULL.with("ed_cap_batch_scroll");
    let mut scroll_y = ui.ctx().data(|d| d.get_temp::<f32>(scroll_id)).unwrap_or(0.0);
    let row_h = 34.0;
    let total_h = (state.caption_clips.len() as f32) * (row_h + 6.0);
    let max_scroll = (total_h - inner.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| inner.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            scroll_y = (scroll_y - dy).clamp(0.0, max_scroll);
        }
    } else {
        scroll_y = scroll_y.clamp(0.0, max_scroll);
    }
    ui.ctx().data_mut(|d| d.insert_temp(scroll_id, scroll_y));

    let mut select_and_seek: Option<(u64, f64)> = None;
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.set_clip_rect(inner);
        let mut y = (inner.min.y - scroll_y).round();
        let locked = state.caption_track_locked;
        let selected_id = state.selected_caption_clip_id;
        for clip in &mut state.caption_clips {
            let rr = Rect::from_min_size(Pos2::new(inner.min.x, y), Vec2::new(inner.width(), row_h));
            if rr.max.y >= inner.min.y && rr.min.y <= inner.max.y {
                let is_sel = selected_id == Some(clip.id);
                let rbg = if is_sel {
                    Color32::from_rgb(0x32, 0x32, 0x38)
                } else {
                    Color32::from_rgb(0x27, 0x27, 0x2A)
                };
                ui.painter().rect(
                    rr,
                    CornerRadius::same(5),
                    rbg,
                    Stroke::new(
                        1.0,
                        if is_sel {
                            rgb(EditorPalette::BRAND_CYAN)
                        } else {
                            Color32::from_rgb(0x33, 0x33, 0x38)
                        },
                    ),
                    StrokeKind::Inside,
                );
                let ts = format_mm_ss(clip.start_secs);
                let ts_r = Rect::from_min_size(rr.min, Vec2::new(48.0, rr.height()));
                let ts_resp = ui.interact(ts_r.intersect(inner), egui::Id::NULL.with(("ed_cap_row_ts", clip.id)), Sense::click());
                if ts_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if ts_resp.clicked() {
                    select_and_seek = Some((clip.id, clip.start_secs));
                }
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(rr.min.x + 8.0, rr.center().y.round()),
                    &ts,
                    10.5,
                    CtWeight::Regular,
                    Color32::from_rgb(0x9A, 0x9A, 0xA4),
                    rbg,
                );

                let edit_r = Rect::from_min_max(
                    Pos2::new(rr.min.x + 50.0, rr.min.y + 4.0),
                    Pos2::new(rr.max.x - 8.0, rr.max.y - 4.0),
                );
                ui.scope_builder(egui::UiBuilder::new().max_rect(edit_r), |ui| {
                    let resp = ui.add_enabled(
                        !locked,
                        egui::TextEdit::singleline(&mut clip.text)
                            .frame(egui::Frame::NONE)
                            .desired_width(edit_r.width()),
                    );
                    if resp.gained_focus() {
                        select_and_seek = Some((clip.id, clip.start_secs));
                    }
                });
            }
            y += row_h + 6.0;
        }
    });

    if let Some((cid, t)) = select_and_seek {
        state.select_single_caption_clip(cid);
        state.timeline_playhead_secs = t;
    }
}

/// `Text` tab matching `frame_032.png` & `frame_038.png` (`Basic | Templates | Bubble | Effects`).
fn show_caption_text_tab(
    ui: &mut egui::Ui,
    body_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    now: f64,
) {
    let footer_h = 38.0;
    let main_rect = Rect::from_min_max(
        body_rect.min,
        Pos2::new(body_rect.max.x, (body_rect.max.y - footer_h).max(body_rect.min.y)),
    );
    let footer_rect = Rect::from_min_max(Pos2::new(body_rect.min.x, main_rect.max.y), body_rect.max);

    let pad_x = 12.0;
    let left_x = (main_rect.min.x + pad_x).round();
    let right_x = (main_rect.max.x - pad_x).round();
    let inner_w = (right_x - left_x).max(160.0);

    // Sub-tab pill bar (`Basic | Templates | Bubble | Effects`).
    let sub_bar = Rect::from_min_size(Pos2::new(left_x, (main_rect.min.y + 10.0).round()), Vec2::new(inner_w, 26.0));
    let sub_bar_bg = Color32::from_rgb(0x25, 0x25, 0x28);
    ui.painter().rect_filled(sub_bar, CornerRadius::same(5), sub_bar_bg);
    let seg_w = sub_bar.width() / (TEXT_SUBTABS.len() as f32);
    for (idx, &lbl) in TEXT_SUBTABS.iter().enumerate() {
        let sr = Rect::from_min_size(
            Pos2::new((sub_bar.min.x + idx as f32 * seg_w).round(), sub_bar.min.y),
            Vec2::new(seg_w.round(), sub_bar.height()),
        );
        let resp = ui.interact(sr, egui::Id::NULL.with(("ed_cap_txt_sub", idx)), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            state.caption_text_subtab = idx;
        }
        let active = state.caption_text_subtab == idx;
        let bg = if active {
            let c = Color32::from_rgb(0x38, 0x38, 0x3D);
            ui.painter().rect_filled(sr.shrink(2.0), CornerRadius::same(4), c);
            c
        } else {
            sub_bar_bg
        };
        let fg = if active || resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(0xB8, 0xB8, 0xC2)
        };
        cleartype_text.paint_center_w(ui, sr.center().round(), lbl, 11.5, CtWeight::Medium, fg, bg);
    }

    let mut font_combo_rect = Rect::NOTHING;
    let font_pop_id = egui::Id::NULL.with("ed_cap_font_pop_open");
    let mut font_pop_open = ui.ctx().data(|d| d.get_temp::<bool>(font_pop_id)).unwrap_or(false);

    if state.caption_text_subtab == 0 {
        let mut y = (sub_bar.max.y + 12.0).round();
        let lbl_fg = Color32::from_rgb(0xCC, 0xCC, 0xD4);

        // 1. `[✓] Apply to all` checkbox (`frame_032.png`).
        let chk_r = Rect::from_min_size(Pos2::new(left_x, (y + 2.0).round()), Vec2::splat(13.0));
        let chk_hit = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(96.0, 18.0));
        let chk_resp = ui.interact(chk_hit, egui::Id::NULL.with("ed_cap_apply_all"), Sense::click());
        if chk_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if chk_resp.clicked() {
            state.caption_style.apply_to_all = !state.caption_style.apply_to_all;
        }
        if state.caption_style.apply_to_all {
            ui.painter().rect_filled(chk_r, CornerRadius::same(3), rgb(EditorPalette::BRAND_CYAN));
            let c = chk_r.center();
            ui.painter().line_segment([Pos2::new(c.x - 3.0, c.y + 0.2), Pos2::new(c.x - 0.6, c.y + 2.6)], Stroke::new(1.5, Color32::WHITE));
            ui.painter().line_segment([Pos2::new(c.x - 0.6, c.y + 2.6), Pos2::new(c.x + 3.4, c.y - 2.0)], Stroke::new(1.5, Color32::WHITE));
        } else {
            ui.painter().rect_filled(chk_r, CornerRadius::same(3), Color32::from_rgb(0x42, 0x42, 0x47));
        }
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(chk_r.max.x + 7.0, chk_r.center().y.round()),
            "Apply to all",
            11.5,
            CtWeight::Regular,
            Color32::from_rgb(0xDC, 0xDC, 0xE2),
            panel_bg,
        );
        y += 26.0;

        // Horizontal subtle separator hairline.
        ui.painter().rect_filled(
            Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(inner_w, 1.0)),
            CornerRadius::ZERO,
            Color32::from_rgb(0x2C, 0x2C, 0x30),
        );
        y += 14.0;

        // 2. `Font` row (`System` combo + up/down stepper).
        let ctrl_x = (left_x + 86.0).round();
        let step_w = 18.0;
        let row_h = 24.0;
        let cy = (y + row_h * 0.5).round();
        cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, cy), "Font", 11.5, CtWeight::Regular, lbl_fg, panel_bg);

        let f_box = Rect::from_min_size(Pos2::new(ctrl_x, y), Vec2::new((right_x - ctrl_x - step_w - 4.0).max(80.0), row_h));
        font_combo_rect = f_box;
        let f_resp = ui.interact(f_box, egui::Id::NULL.with("ed_cap_font_combo"), Sense::click());
        let f_bg = if f_resp.hovered() || font_pop_open {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::from_rgb(0x3B, 0x3B, 0x40)
        } else {
            Color32::from_rgb(0x30, 0x30, 0x34)
        };
        ui.painter().rect(f_box, CornerRadius::same(4), f_bg, Stroke::new(1.0, Color32::from_rgb(0x3C, 0x3C, 0x42)), StrokeKind::Inside);
        cleartype_text.paint_center_w(ui, f_box.center().round(), &state.caption_style.font_family, 11.5, CtWeight::Regular, Color32::from_rgb(0xE2, 0xE2, 0xE8), f_bg);
        if f_resp.clicked() {
            font_pop_open = !font_pop_open;
            ui.ctx().data_mut(|d| d.insert_temp(font_pop_id, font_pop_open));
        }

        let f_step = Rect::from_min_size(Pos2::new(right_x - step_w, y), Vec2::new(step_w, row_h));
        if let Some(dir) = paint_up_down_stepper(ui, f_step, "ed_cap_font_step") {
            let cur_idx = FONT_FAMILIES
                .iter()
                .position(|&f| f == state.caption_style.font_family)
                .unwrap_or(0);
            let next_idx = if dir > 0 {
                (cur_idx + FONT_FAMILIES.len() - 1) % FONT_FAMILIES.len()
            } else {
                (cur_idx + 1) % FONT_FAMILIES.len()
            };
            state.caption_style.font_family = FONT_FAMILIES[next_idx].to_owned();
        }
        y += 38.0;

        // 3. `Font size` row (label + thin slider + white circular thumb + numeric pill `10` + stepper).
        cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, (y + 6.0).round()), "Font size", 11.5, CtWeight::Regular, lbl_fg, panel_bg);
        y += 18.0;
        let num_w = 42.0;
        let slider_r = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new((right_x - left_x - num_w - step_w - 14.0).max(60.0), row_h));
        let sl_resp = ui.interact(slider_r, egui::Id::NULL.with("ed_cap_fontsize_sl"), Sense::click_and_drag());
        if sl_resp.hovered() || sl_resp.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if sl_resp.clicked() || sl_resp.dragged() {
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                let t = ((pos.x - slider_r.min.x) / slider_r.width().max(1.0)).clamp(0.0, 1.0);
                state.caption_style.font_size = (4.0 + t * 32.0).round().clamp(4.0, 36.0);
            }
        }
        let sl_cy = slider_r.center().y.round();
        let t_norm = ((state.caption_style.font_size - 4.0) / 32.0).clamp(0.0, 1.0);
        let thumb_x = (slider_r.min.x + t_norm * slider_r.width()).round();
        ui.painter().rect_filled(
            Rect::from_min_size(Pos2::new(slider_r.min.x, sl_cy - 1.0), Vec2::new(slider_r.width(), 2.0)),
            CornerRadius::same(1),
            Color32::from_rgb(0x45, 0x45, 0x4A),
        );
        ui.painter().rect_filled(
            Rect::from_min_size(Pos2::new(slider_r.min.x, sl_cy - 1.0), Vec2::new((thumb_x - slider_r.min.x).max(0.0), 2.0)),
            CornerRadius::same(1),
            Color32::from_rgb(0xC8, 0xC8, 0xD0),
        );
        ui.painter().circle_filled(Pos2::new(thumb_x, sl_cy), 5.0, Color32::WHITE);

        let num_r = Rect::from_min_size(Pos2::new(right_x - step_w - 4.0 - num_w, y), Vec2::new(num_w, row_h));
        let num_bg = Color32::from_rgb(0x28, 0x28, 0x2C);
        ui.painter().rect(num_r, CornerRadius::same(4), num_bg, Stroke::new(1.0, Color32::from_rgb(0x36, 0x36, 0x3C)), StrokeKind::Inside);
        let size_str = format!("{}", state.caption_style.font_size.round() as i32);
        cleartype_text.paint_center_w(ui, num_r.center().round(), &size_str, 11.5, CtWeight::Regular, Color32::WHITE, num_bg);

        let sz_step = Rect::from_min_size(Pos2::new(right_x - step_w, y), Vec2::new(step_w, row_h));
        if let Some(dir) = paint_up_down_stepper(ui, sz_step, "ed_cap_sz_step") {
            state.caption_style.font_size = (state.caption_style.font_size + dir as f32).clamp(4.0, 36.0);
        }
        y += 38.0;

        // 4. `Pattern` row (`B`, `U`, `I` toggle buttons matching `frame_032.png`).
        let pat_cy = (y + row_h * 0.5).round();
        cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, pat_cy), "Pattern", 11.5, CtWeight::Regular, lbl_fg, panel_bg);
        let pat_items: [(&str, bool, usize); 3] = [
            ("B", state.caption_style.bold, 0),
            ("U", state.caption_style.underline, 1),
            ("I", state.caption_style.italic, 2),
        ];
        for (i, (sym, is_on, code)) in pat_items.into_iter().enumerate() {
            let br = Rect::from_min_size(Pos2::new(ctrl_x + (i as f32) * 34.0, y), Vec2::new(26.0, row_h));
            let resp = ui.interact(br, egui::Id::NULL.with(("ed_cap_pat", code)), Sense::click());
            let bg = if is_on {
                Color32::from_rgb(0x16, 0x42, 0x47)
            } else if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x3B, 0x3B, 0x40)
            } else {
                Color32::from_rgb(0x2E, 0x2E, 0x32)
            };
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let border = if is_on {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                Color32::from_rgb(0x3A, 0x3A, 0x40)
            };
            ui.painter().rect(br, CornerRadius::same(4), bg, Stroke::new(1.0, border), StrokeKind::Inside);
            let fg = if is_on { rgb(EditorPalette::BRAND_CYAN) } else { Color32::WHITE };
            cleartype_text.paint_center_w(
                ui,
                br.center().round(),
                sym,
                12.0,
                if code == 0 { CtWeight::SemiBold } else { CtWeight::Medium },
                fg,
                bg,
            );
            if code == 1 {
                ui.painter().line_segment(
                    [Pos2::new(br.center().x - 4.0, br.center().y + 6.0), Pos2::new(br.center().x + 4.0, br.center().y + 6.0)],
                    Stroke::new(1.0, fg),
                );
            }
            if resp.clicked() {
                match code {
                    0 => state.caption_style.bold = !state.caption_style.bold,
                    1 => state.caption_style.underline = !state.caption_style.underline,
                    _ => state.caption_style.italic = !state.caption_style.italic,
                }
            }
        }
        y += 38.0;

        // 5. `Case` row (`TT`, `tt`, `Tt` segmented toggles matching `frame_032.png`).
        let case_cy = (y + row_h * 0.5).round();
        cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, case_cy), "Case", 11.5, CtWeight::Regular, lbl_fg, panel_bg);
        let case_bg = Color32::from_rgb(0x2E, 0x2E, 0x32);
        let case_bar = Rect::from_min_size(Pos2::new(ctrl_x, y), Vec2::new(96.0, row_h));
        ui.painter().rect_filled(case_bar, CornerRadius::same(4), case_bg);
        let case_modes = [
            ("TT", CaptionCaseMode::Upper),
            ("tt", CaptionCaseMode::Lower),
            ("Tt", CaptionCaseMode::Title),
        ];
        for (i, (sym, mode)) in case_modes.into_iter().enumerate() {
            let cr = Rect::from_min_size(Pos2::new(case_bar.min.x + (i as f32) * 32.0, y), Vec2::new(32.0, row_h));
            let resp = ui.interact(cr, egui::Id::NULL.with(("ed_cap_case", i)), Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let active = state.caption_style.case_mode == mode;
            let bg = if active {
                let c = Color32::from_rgb(0x16, 0x42, 0x47);
                ui.painter().rect(cr, CornerRadius::same(4), c, Stroke::new(1.0, rgb(EditorPalette::BRAND_CYAN)), StrokeKind::Inside);
                c
            } else if resp.hovered() {
                let c = Color32::from_rgb(0x3B, 0x3B, 0x40);
                ui.painter().rect_filled(cr, CornerRadius::same(4), c);
                c
            } else {
                case_bg
            };
            let fg = if active { rgb(EditorPalette::BRAND_CYAN) } else { Color32::WHITE };
            cleartype_text.paint_center_w(ui, cr.center().round(), sym, 11.0, CtWeight::Medium, fg, bg);
            if resp.clicked() {
                state.caption_style.case_mode = if active { CaptionCaseMode::Original } else { mode };
            }
        }
    } else {
        let sub_lbl = TEXT_SUBTABS.get(state.caption_text_subtab).copied().unwrap_or("Templates");
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(main_rect.center().x.round(), (main_rect.center().y + 10.0).round()),
            sub_lbl,
            12.0,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_SECONDARY),
            panel_bg,
        );
    }

    // Fixed bottom footer (`Save as preset` button matching `frame_032.png`).
    ui.painter().rect_filled(footer_rect, CornerRadius::ZERO, panel_bg);
    ui.painter().rect_filled(
        Rect::from_min_size(footer_rect.min, Vec2::new(footer_rect.width(), 1.0)),
        CornerRadius::ZERO,
        Color32::from_rgb(0x2A, 0x2A, 0x2E),
    );
    let save_r = Rect::from_min_size(
        Pos2::new((right_x - 86.0).round(), (footer_rect.center().y - 11.0).round()),
        Vec2::new(86.0, 22.0),
    );
    let save_resp = ui.interact(save_r, egui::Id::NULL.with("ed_cap_save_preset"), Sense::click());
    let save_bg = if save_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        Color32::from_rgb(0x38, 0x38, 0x3E)
    } else {
        Color32::from_rgb(0x28, 0x28, 0x2C)
    };
    ui.painter().rect_filled(save_r, CornerRadius::same(4), save_bg);
    cleartype_text.paint_center_w(
        ui,
        save_r.center().round(),
        "Save as preset",
        10.5,
        CtWeight::Medium,
        Color32::from_rgb(0x7C, 0x7C, 0x84),
        save_bg,
    );
    if save_resp.clicked() {
        ui_state.show_toast("Saved text preset", now);
    }

    // Optional Font family dropdown popup.
    if font_pop_open && font_combo_rect.is_positive() {
        let pop_pos = Pos2::new(font_combo_rect.min.x, font_combo_rect.max.y + 4.0);
        let pop_w = font_combo_rect.width().max(130.0);
        let pop_h = (FONT_FAMILIES.len() as f32) * 26.0 + 8.0;
        let pop_rect = Rect::from_min_size(pop_pos, Vec2::new(pop_w, pop_h));
        let pop_bg = Color32::from_rgb(0x28, 0x28, 0x2B);
        let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if ui.input(|i| i.pointer.any_pressed()) {
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                if !pop_rect.contains(pos) && !font_combo_rect.contains(pos) {
                    close = true;
                }
            }
        }
        egui::Area::new(egui::Id::NULL.with("ed_cap_font_popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(pop_pos)
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(pop_w, pop_h), Sense::click());
                ui.painter().rect(rect, CornerRadius::same(6), pop_bg, Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x42)), StrokeKind::Inside);
                let inner_p = rect.shrink(4.0);
                for (fi, &fam) in FONT_FAMILIES.iter().enumerate() {
                    let rr = Rect::from_min_size(Pos2::new(inner_p.min.x, inner_p.min.y + fi as f32 * 26.0), Vec2::new(inner_p.width(), 26.0));
                    let resp = ui.interact(rr, egui::Id::NULL.with(("ed_cap_fam_opt", fi)), Sense::click());
                    let bg = if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        let c = Color32::from_rgb(0x36, 0x36, 0x3C);
                        ui.painter().rect_filled(rr, CornerRadius::same(4), c);
                        c
                    } else {
                        pop_bg
                    };
                    let sel = state.caption_style.font_family == fam;
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(rr.min.x + 10.0, rr.center().y.round()),
                        fam,
                        11.5,
                        CtWeight::Regular,
                        if sel { rgb(EditorPalette::BRAND_CYAN) } else { Color32::from_rgb(0xDC, 0xDC, 0xE2) },
                        bg,
                    );
                    if resp.clicked() {
                        state.caption_style.font_family = fam.to_owned();
                        close = true;
                    }
                }
            });
        if close {
            ui.ctx().data_mut(|d| d.insert_temp(font_pop_id, false));
        }
    }
}

/// Paints a compact stacked up/down chevron stepper pill (`18×24`) and returns `Some(+1)` or `Some(-1)`.
fn paint_up_down_stepper(ui: &mut egui::Ui, rect: Rect, id_salt: &str) -> Option<i32> {
    let top_r = Rect::from_min_max(rect.min, Pos2::new(rect.max.x, rect.center().y));
    let bot_r = Rect::from_min_max(Pos2::new(rect.min.x, rect.center().y), rect.max);
    let tr = ui.interact(top_r, egui::Id::NULL.with((id_salt, 0)), Sense::click());
    let br = ui.interact(bot_r, egui::Id::NULL.with((id_salt, 1)), Sense::click());
    if tr.hovered() || br.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    paint_chevron(
        ui.painter(),
        Pos2::new(rect.center().x, top_r.center().y + 1.0),
        true,
        if tr.hovered() { Color32::WHITE } else { Color32::from_rgb(0xA6, 0xA6, 0xAE) },
    );
    paint_chevron(
        ui.painter(),
        Pos2::new(rect.center().x, bot_r.center().y - 1.0),
        false,
        if br.hovered() { Color32::WHITE } else { Color32::from_rgb(0xA6, 0xA6, 0xAE) },
    );
    if tr.clicked() {
        Some(1)
    } else if br.clicked() {
        Some(-1)
    } else {
        None
    }
}

fn format_mm_ss(secs: f64) -> String {
    let total = secs.max(0.0).floor() as u64;
    let m = total / 60;
    let s = total % 60;
    format!("{m:02}:{s:02}")
}
