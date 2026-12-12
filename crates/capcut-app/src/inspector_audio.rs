//! CapCut 9.9-matched `Audio` inspector tab (`Basic | Voice changer`).
//!
//! Renders the complete scrollable `Audio > Basic` layout: `Basic` section (`Volume`,
//! `Fade in`, `Fade out` sliders with `< ◇ >` keyframes), `Normalize loudness` with description,
//! and the 5 collapsible rows (`Enhance voice`, `Video translator`, `Reduce noise`,
//! `Isolate voice`, `Fill channel`).

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, Vec2,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AudioBadge {
    None,
    Pro,
    Free,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AudioRight {
    None,
    ResetMuted,
    ResetAndKeyframe,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AudioSectionSpec {
    label: &'static str,
    has_help: bool,
    badge: AudioBadge,
    has_caret: bool,
    right: AudioRight,
}

const AUDIO_SUB_TABS: [&str; 2] = ["Basic", "Voice changer"];

const AUDIO_SECTIONS: [AudioSectionSpec; 5] = [
    AudioSectionSpec { label: "Enhance voice", has_help: true, badge: AudioBadge::Pro, has_caret: true, right: AudioRight::ResetMuted },
    AudioSectionSpec { label: "Video translator", has_help: true, badge: AudioBadge::Pro, has_caret: true, right: AudioRight::ResetMuted },
    AudioSectionSpec { label: "Reduce noise", has_help: false, badge: AudioBadge::Pro, has_caret: false, right: AudioRight::None },
    AudioSectionSpec { label: "Isolate voice", has_help: false, badge: AudioBadge::Free, has_caret: true, right: AudioRight::None },
    AudioSectionSpec { label: "Fill channel", has_help: true, badge: AudioBadge::None, has_caret: true, right: AudioRight::ResetAndKeyframe },
];

/// Renders CapCut 9.9 `Audio` inspector body inside `body_rect`.
#[allow(clippy::too_many_arguments)]
pub fn render_audio_inspector_tab(
    ui: &mut egui::Ui,
    body_rect: Rect,
    scroll_y: &mut f32,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) {
    // --- Sub-tab segmented pill bar: `Basic | Voice changer` ---
    let sub_id = egui::Id::NULL.with("ed_ainsp_sub_tab");
    let mut active_sub = ui.ctx().data(|d| d.get_temp::<usize>(sub_id)).unwrap_or(0);
    let seg_rect = Rect::from_min_size(
        Pos2::new((body_rect.min.x + 12.0).round(), (body_rect.min.y + 10.0).round()),
        Vec2::new((body_rect.width() - 24.0).max(80.0).round(), 26.0),
    );
    let seg_bg = Color32::from_rgb(0x1D, 0x1D, 0x1F);
    ui.painter().rect_filled(seg_rect, CornerRadius::same(5), seg_bg);
    let cell_w = seg_rect.width() / (AUDIO_SUB_TABS.len() as f32);
    for (i, &lbl) in AUDIO_SUB_TABS.iter().enumerate() {
        let cell = Rect::from_min_size(
            Pos2::new(seg_rect.min.x + (i as f32) * cell_w, seg_rect.min.y),
            Vec2::new(cell_w, seg_rect.height()),
        );
        let resp = ui.interact(cell, egui::Id::NULL.with(("ed_ainsp_sub", i)), Sense::click());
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
            Color32::from_rgb(0xA4, 0xA4, 0xAC)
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
    let sep_y = (seg_rect.max.y + 10.0).round();
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(body_rect.min.x + 12.0, sep_y),
            Vec2::new((body_rect.width() - 24.0).max(0.0), 1.0),
        ),
        CornerRadius::ZERO,
        Color32::from_rgb(0x2D, 0x2D, 0x31),
    );

    let scroll_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x, sep_y + 1.0),
        Pos2::new(body_rect.max.x, (body_rect.max.y - 4.0).max(sep_y + 1.0)),
    );

    if active_sub != 0 {
        render_voice_changer_sub_tab(ui, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);
        return;
    }

    // --- `Audio > Basic` scrollable content ---
    let basic_chk_id = egui::Id::NULL.with("ed_audio_basic_chk");
    let basic_exp_id = egui::Id::NULL.with("ed_audio_basic_exp");
    let mut basic_on = ui.ctx().data(|d| d.get_temp::<bool>(basic_chk_id)).unwrap_or(true);
    let mut basic_exp = ui.ctx().data(|d| d.get_temp::<bool>(basic_exp_id)).unwrap_or(true);

    let total_h = 12.0 + if basic_exp { 166.0 } else { 36.0 } + 62.0 + (AUDIO_SECTIONS.len() as f32) * 46.0 + 12.0;
    let max_scroll = (total_h - scroll_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| scroll_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            *scroll_y = (*scroll_y - dy).clamp(0.0, max_scroll);
        }
    } else {
        *scroll_y = scroll_y.clamp(0.0, max_scroll);
    }

    let left_x = (scroll_rect.min.x + 12.0).round();
    let right_x = (scroll_rect.max.x - 12.0).round();
    let content_w = (right_x - left_x).max(120.0);
    let div_color = Color32::from_rgb(0x37, 0x37, 0x37);
    let kf_w = 34.0;

    ui.scope_builder(egui::UiBuilder::new().max_rect(scroll_rect), |ui| {
        ui.set_clip_rect(scroll_rect);
        let mut y = (scroll_rect.min.y + 12.0 - *scroll_y).round();

        // 1. `Basic ▲` header with cyan checkbox, reset `↺`, and `< ◇ >` keyframe.
        let hdr_cy = (y + 11.0).round();
        let chk_rect = Rect::from_min_size(Pos2::new(left_x, (hdr_cy - 6.0).round()), Vec2::splat(12.0));
        paint_checkbox_hit(ui, "ed_audio_basic_c", chk_rect, scroll_rect, &mut basic_on);
        ui.ctx().data_mut(|d| d.insert_temp(basic_chk_id, basic_on));

        let lbl_x = (chk_rect.max.x + 8.0).round();
        let lbl_w = cleartype_text.measure_width(ui, "Basic", 11.5, CtWeight::SemiBold, rgb(EditorPalette::TEXT_PRIMARY), panel_bg);
        let fold_hit = Rect::from_min_size(Pos2::new(lbl_x, y), Vec2::new(lbl_w + 18.0, 22.0)).intersect(scroll_rect);
        if fold_hit.is_positive() {
            let r = ui.interact(fold_hit, egui::Id::NULL.with("ed_audio_basic_fold"), Sense::click());
            if r.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if r.clicked() {
                basic_exp = !basic_exp;
                ui.ctx().data_mut(|d| d.insert_temp(basic_exp_id, basic_exp));
            }
        }
        cleartype_text.paint_left_center_w(ui, Pos2::new(lbl_x, hdr_cy), "Basic", 11.5, CtWeight::SemiBold, rgb(EditorPalette::TEXT_PRIMARY), panel_bg);
        paint_caret(ui.painter(), Pos2::new((lbl_x + lbl_w + 8.0).round(), hdr_cy), basic_exp, Color32::from_rgb(0xA4, 0xA4, 0xAC));

        let kfr = Rect::from_min_size(Pos2::new(right_x - kf_w, (hdr_cy - 11.0).round()), Vec2::new(kf_w, 22.0));
        paint_keyframe_cluster(ui.painter(), kfr);
        let rr = Rect::from_min_size(Pos2::new((kfr.min.x - 24.0).round(), (hdr_cy - 9.0).round()), Vec2::splat(18.0));
        let r_resp = ui.interact(rr.intersect(scroll_rect), egui::Id::NULL.with("ed_audio_basic_rst"), Sense::click());
        if r_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if r_resp.clicked() {
            ui.ctx().data_mut(|d| {
                d.insert_temp(egui::Id::NULL.with("ed_audio_vol"), 0.0_f32);
                d.insert_temp(egui::Id::NULL.with("ed_audio_fade_in"), 0.0_f32);
                d.insert_temp(egui::Id::NULL.with("ed_audio_fade_out"), 0.0_f32);
            });
        }
        ui.painter().image(
            editor_icons.insp_reset.id(),
            rr,
            uv,
            if basic_on { Color32::from_rgb(0xC8, 0xC8, 0xCE) } else { Color32::from_rgba_unmultiplied(0xC8, 0xC8, 0xCE, 95) },
        );
        y += 32.0;

        if basic_exp {
            // `Volume` (-60..+20 dB, default 0.0dB -> ~75% along track matching CapCut).
            paint_audio_slider(ui, "ed_audio_vol", "Volume", -60.0, 20.0, 0.0, "dB", basic_on, left_x, right_x, &mut y, scroll_rect, panel_bg, cleartype_text);
            paint_audio_slider(ui, "ed_audio_fade_in", "Fade in", 0.0, 10.0, 0.0, "s", basic_on, left_x, right_x, &mut y, scroll_rect, panel_bg, cleartype_text);
            paint_audio_slider(ui, "ed_audio_fade_out", "Fade out", 0.0, 10.0, 0.0, "s", basic_on, left_x, right_x, &mut y, scroll_rect, panel_bg, cleartype_text);
            y += 6.0;
        }

        // 2. `Normalize loudness` (Pro diamond, no caret) + subtitle description.
        ui.painter().rect_filled(Rect::from_min_size(Pos2::new(left_x, y.round()), Vec2::new(content_w, 1.0)), CornerRadius::ZERO, div_color);
        y += 12.0;
        let norm_id = egui::Id::NULL.with("ed_audio_norm_chk");
        let mut norm_on = ui.ctx().data(|d| d.get_temp::<bool>(norm_id)).unwrap_or(false);
        let n_cy = (y + 10.0).round();
        let n_chk = Rect::from_min_size(Pos2::new(left_x, (n_cy - 6.0).round()), Vec2::splat(12.0));
        paint_checkbox_hit(ui, "ed_audio_norm_c", n_chk, scroll_rect, &mut norm_on);
        ui.ctx().data_mut(|d| d.insert_temp(norm_id, norm_on));
        let n_lbl_x = (n_chk.max.x + 8.0).round();
        let n_lbl_w = cleartype_text.measure_width(ui, "Normalize loudness", 11.5, CtWeight::Medium, rgb(EditorPalette::TEXT_PRIMARY), panel_bg);
        cleartype_text.paint_left_center_w(ui, Pos2::new(n_lbl_x, n_cy), "Normalize loudness", 11.5, CtWeight::Medium, rgb(EditorPalette::TEXT_PRIMARY), panel_bg);
        ui.painter().image(
            editor_icons.proj_vip_diamond.id(),
            Rect::from_min_size(Pos2::new((n_lbl_x + n_lbl_w + 6.0).round(), (n_cy - 7.0).round()), Vec2::splat(14.0)),
            uv,
            Color32::WHITE,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, (n_cy + 20.0).round()),
            "Normalize the loudness of the selected clip or clips to a target level.",
            10.5,
            CtWeight::Regular,
            Color32::from_rgb(0x80, 0x80, 0x86),
            panel_bg,
        );
        y += 50.0;

        // 3. 5 collapsible rows below `Normalize loudness`.
        for (idx, sec) in AUDIO_SECTIONS.iter().enumerate() {
            ui.painter().rect_filled(Rect::from_min_size(Pos2::new(left_x, y.round()), Vec2::new(content_w, 1.0)), CornerRadius::ZERO, div_color);
            let row_cy = (y + 23.0).round();
            let cid = egui::Id::NULL.with(("ed_audio_sec_chk", idx));
            let mut checked = ui.ctx().data(|d| d.get_temp::<bool>(cid)).unwrap_or(false);
            let cr = Rect::from_min_size(Pos2::new(left_x, (row_cy - 6.0).round()), Vec2::splat(12.0));
            paint_checkbox_hit(ui, &format!("ed_audio_s_{idx}"), cr, scroll_rect, &mut checked);
            ui.ctx().data_mut(|d| d.insert_temp(cid, checked));

            let mut tx = (cr.max.x + 8.0).round();
            let lw = cleartype_text.measure_width(ui, sec.label, 11.5, CtWeight::Medium, rgb(EditorPalette::TEXT_PRIMARY), panel_bg);
            cleartype_text.paint_left_center_w(ui, Pos2::new(tx, row_cy), sec.label, 11.5, CtWeight::Medium, rgb(EditorPalette::TEXT_PRIMARY), panel_bg);
            tx += lw + 6.0;

            if sec.has_help {
                ui.painter().image(
                    editor_icons.help_tip.id(),
                    Rect::from_min_size(Pos2::new(tx.round(), (row_cy - 5.0).round()), Vec2::splat(10.0)),
                    uv,
                    Color32::from_rgb(0x88, 0x88, 0x90),
                );
                tx += 15.0;
            }
            match sec.badge {
                AudioBadge::None => {}
                AudioBadge::Pro => {
                    ui.painter().image(
                        editor_icons.proj_vip_diamond.id(),
                        Rect::from_min_size(Pos2::new(tx.round(), (row_cy - 7.0).round()), Vec2::splat(14.0)),
                        uv,
                        Color32::WHITE,
                    );
                    tx += 18.0;
                }
                AudioBadge::Free => {
                    let bfill = Color32::from_rgb(0x87, 0x7B, 0xF4);
                    let bw = cleartype_text.measure_width(ui, "Free", 9.5, CtWeight::SemiBold, Color32::WHITE, bfill) + 10.0;
                    let br = Rect::from_min_size(Pos2::new(tx.round(), (row_cy - 7.0).round()), Vec2::new(bw.round(), 14.0));
                    ui.painter().rect_filled(br, CornerRadius::same(4), bfill);
                    cleartype_text.paint_center_w(ui, br.center().round(), "Free", 9.5, CtWeight::SemiBold, Color32::WHITE, bfill);
                    tx += br.width() + 5.0;
                }
            }
            if sec.has_caret {
                paint_caret(ui.painter(), Pos2::new((tx + 2.0).round(), row_cy), false, Color32::from_rgb(0x98, 0x98, 0xA0));
            }
            match sec.right {
                AudioRight::None => {}
                AudioRight::ResetMuted => {
                    let rr = Rect::from_min_size(Pos2::new((right_x - 20.0).round(), (row_cy - 9.0).round()), Vec2::splat(18.0));
                    let tint = if checked { Color32::from_rgb(0xC8, 0xC8, 0xCE) } else { Color32::from_rgba_unmultiplied(0xC8, 0xC8, 0xCE, 95) };
                    ui.painter().image(editor_icons.insp_reset.id(), rr, uv, tint);
                }
                AudioRight::ResetAndKeyframe => {
                    let kfr = Rect::from_min_size(Pos2::new(right_x - kf_w, (row_cy - 11.0).round()), Vec2::new(kf_w, 22.0));
                    paint_keyframe_cluster(ui.painter(), kfr);
                    let rr = Rect::from_min_size(Pos2::new((kfr.min.x - 24.0).round(), (row_cy - 9.0).round()), Vec2::splat(18.0));
                    let tint = if checked { Color32::from_rgb(0xC8, 0xC8, 0xCE) } else { Color32::from_rgba_unmultiplied(0xC8, 0xC8, 0xCE, 95) };
                    ui.painter().image(editor_icons.insp_reset.id(), rr, uv, tint);
                }
            }
            y += 46.0;
        }

        // Floating right-edge overlay scrollbar when content overflows.
        if max_scroll > 0.5 {
            let track_h = (scroll_rect.height() - 16.0).max(20.0);
            let ratio = (scroll_rect.height() / total_h).clamp(0.14, 0.9);
            let thumb_h = (track_h * ratio).max(24.0);
            let t = (*scroll_y / max_scroll).clamp(0.0, 1.0);
            let ty = scroll_rect.min.y + 8.0 + t * (track_h - thumb_h);
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(scroll_rect.max.x - 6.0, ty), Vec2::new(4.0, thumb_h)),
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 76),
            );
        }
    });
}

/// Renders CapCut 9.9 `Audio > Voice changer` (`Apply to all`, search box, category pills + filter,
/// `★ | All` sub-pills, `Favorites` heading, and `No favorites yet` empty state).
fn render_voice_changer_sub_tab(
    ui: &mut egui::Ui,
    rect: Rect,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) {
    let left_x = (rect.min.x + 12.0).round();
    let right_x = (rect.max.x - 12.0).round();
    let content_w = (right_x - left_x).max(120.0);
    let mut y = (rect.min.y + 12.0).round();

    // 1. `[ ] Apply to all` checkbox row.
    let apply_id = egui::Id::NULL.with("ed_vc_apply_all");
    let mut apply_all = ui.ctx().data(|d| d.get_temp::<bool>(apply_id)).unwrap_or(false);
    let c_cy = (y + 9.0).round();
    let chk_rect = Rect::from_min_size(Pos2::new(left_x, (c_cy - 6.0).round()), Vec2::splat(12.0));
    paint_checkbox_hit(ui, "ed_vc_apply_c", chk_rect, rect, &mut apply_all);
    ui.ctx().data_mut(|d| d.insert_temp(apply_id, apply_all));
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((chk_rect.max.x + 8.0).round(), c_cy),
        "Apply to all",
        11.0,
        CtWeight::Regular,
        rgb(EditorPalette::TEXT_PRIMARY),
        panel_bg,
    );
    y += 28.0;

    // 2. Search input box (`People are searching Podcast`).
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
        Rect::from_min_size(Pos2::new((s_rect.min.x + 7.0).round(), (s_rect.center().y - 7.0).round()), Vec2::splat(14.0)),
        uv,
        Color32::from_rgb(0x78, 0x78, 0x7E),
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((s_rect.min.x + 26.0).round(), s_rect.center().y.round()),
        "People are searching Podcast",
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

    // 4. Category pills (`Voice filters`, `Voice characters`, `Speech to song`) + right filter button.
    let cat_id = egui::Id::NULL.with("ed_vc_cat");
    let mut active_cat = ui.ctx().data(|d| d.get_temp::<usize>(cat_id)).unwrap_or(0);
    let filter_btn = Rect::from_min_size(Pos2::new((right_x - 24.0).round(), y), Vec2::splat(24.0));
    let f_resp = ui.interact(filter_btn, egui::Id::NULL.with("ed_vc_filter"), Sense::click());
    let f_bg = if f_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        Color32::from_rgb(0x46, 0x46, 0x4B)
    } else {
        Color32::from_rgb(0x38, 0x38, 0x3C)
    };
    ui.painter().rect_filled(filter_btn, CornerRadius::same(4), f_bg);
    ui.painter().image(
        editor_icons.filter_funnel_bars.id(),
        Rect::from_center_size(filter_btn.center(), Vec2::splat(14.0)),
        uv,
        Color32::from_rgb(0xE0, 0xE0, 0xE4),
    );

    let max_pill_x = filter_btn.min.x - 8.0;
    let mut px = left_x;
    for (i, &lbl) in ["Voice filters", "Voice characters", "Speech to song"].iter().enumerate() {
        let tw = cleartype_text.measure_width(ui, lbl, 10.5, CtWeight::Medium, Color32::WHITE, Color32::from_rgb(0x3A, 0x3A, 0x3E));
        let pw = (tw + 22.0).round();
        if px + pw > max_pill_x && px > left_x {
            px = left_x;
            y += 30.0;
        }
        let pr = Rect::from_min_size(Pos2::new(px.round(), y), Vec2::new(pw, 24.0));
        let resp = ui.interact(pr, egui::Id::NULL.with(("ed_vc_cat_p", i)), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            active_cat = i;
            ui.ctx().data_mut(|d| d.insert_temp(cat_id, active_cat));
        }
        let active = active_cat == i;
        let bg = if active { Color32::from_rgb(0x46, 0x46, 0x4B) } else { Color32::from_rgb(0x33, 0x33, 0x36) };
        let fg = if active { Color32::from_rgb(0xF0, 0xF0, 0xF4) } else { Color32::from_rgb(0xB8, 0xB8, 0xBE) };
        ui.painter().rect_filled(pr, CornerRadius::same(12), bg);
        cleartype_text.paint_center_w(ui, pr.center().round(), lbl, 10.5, CtWeight::Medium, fg, bg);
        px += pw + 6.0;
    }
    y += 36.0;

    // 5. Sub-filter pills: `★` (active) | `All`.
    let sub_id = egui::Id::NULL.with("ed_vc_sub");
    let mut active_fav = ui.ctx().data(|d| d.get_temp::<bool>(sub_id)).unwrap_or(true);
    let star_r = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(34.0, 22.0));
    let s_resp = ui.interact(star_r, egui::Id::NULL.with("ed_vc_star"), Sense::click());
    if s_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if s_resp.clicked() {
        active_fav = true;
        ui.ctx().data_mut(|d| d.insert_temp(sub_id, true));
    }
    let st_bg = if active_fav { Color32::from_rgb(0x46, 0x46, 0x4B) } else { Color32::from_rgb(0x33, 0x33, 0x36) };
    ui.painter().rect_filled(star_r, CornerRadius::same(11), st_bg);
    // Crisp 5-point filled star (triangle fan so concave valleys render accurately).
    let sc = star_r.center();
    let star_fg = if active_fav { Color32::from_rgb(0xF0, 0xF0, 0xF4) } else { Color32::from_rgb(0xB8, 0xB8, 0xBE) };
    let mut star_mesh = egui::Mesh::default();
    star_mesh.colored_vertex(sc, star_fg);
    for k in 0..10 {
        let ang = -std::f32::consts::FRAC_PI_2 + (k as f32) * std::f32::consts::PI / 5.0;
        let rad = if k % 2 == 0 { 5.2 } else { 2.3 };
        star_mesh.colored_vertex(Pos2::new(sc.x + ang.cos() * rad, sc.y + ang.sin() * rad), star_fg);
    }
    for k in 0..10u32 {
        let next = (k + 1) % 10;
        star_mesh.add_triangle(0, 1 + k, 1 + next);
    }
    ui.painter().add(egui::Shape::mesh(star_mesh));

    let all_r = Rect::from_min_size(Pos2::new(star_r.max.x + 6.0, y), Vec2::new(36.0, 22.0));
    let a_resp = ui.interact(all_r, egui::Id::NULL.with("ed_vc_all"), Sense::click());
    if a_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if a_resp.clicked() {
        active_fav = false;
        ui.ctx().data_mut(|d| d.insert_temp(sub_id, false));
    }
    let all_bg = if !active_fav { Color32::from_rgb(0x46, 0x46, 0x4B) } else { Color32::from_rgb(0x33, 0x33, 0x36) };
    let all_fg = if !active_fav { Color32::from_rgb(0xF0, 0xF0, 0xF4) } else { Color32::from_rgb(0xB8, 0xB8, 0xBE) };
    ui.painter().rect_filled(all_r, CornerRadius::same(11), all_bg);
    cleartype_text.paint_center_w(ui, all_r.center().round(), "All", 10.5, CtWeight::Medium, all_fg, all_bg);
    y += 36.0;

    // 6. Heading + empty state.
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(left_x, y + 6.0),
        if active_fav { "Favorites" } else { "All voices" },
        11.5,
        CtWeight::Medium,
        rgb(EditorPalette::TEXT_PRIMARY),
        panel_bg,
    );
    let empty_y = (y + 38.0).min(rect.max.y - 16.0);
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(rect.center().x.round(), empty_y.round()),
        if active_fav { "No favorites yet" } else { "No voice filters loaded" },
        11.0,
        CtWeight::Regular,
        Color32::from_rgb(0x7E, 0x7E, 0x84),
        panel_bg,
    );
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

#[allow(clippy::too_many_arguments)]
fn paint_audio_slider(
    ui: &mut egui::Ui,
    id_key: &str,
    label: &str,
    min_val: f32,
    max_val: f32,
    default_val: f32,
    unit: &str,
    enabled: bool,
    left_x: f32,
    right_x: f32,
    y: &mut f32,
    clip: Rect,
    panel_bg: Color32,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let val_id = egui::Id::NULL.with(id_key);
    let mut val = ui.ctx().data(|d| d.get_temp::<f32>(val_id)).unwrap_or(default_val);
    let fg = if enabled { Color32::from_rgb(0xC8, 0xC8, 0xCE) } else { Color32::from_rgb(0x68, 0x68, 0x6E) };
    cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, *y + 6.0), label, 11.0, CtWeight::Regular, fg, panel_bg);

    let sy = *y + 24.0;
    let kf_w = 34.0;
    let kfr = Rect::from_min_size(Pos2::new(right_x - kf_w, (sy - 11.0).round()), Vec2::new(kf_w, 22.0));
    paint_keyframe_cluster(ui.painter(), kfr);

    let box_w = 62.0;
    let box_rect = Rect::from_min_size(Pos2::new((kfr.min.x - 8.0 - box_w).round(), (sy - 10.0).round()), Vec2::new(box_w, 20.0));
    let track_min = left_x + 4.0;
    let track_max = (box_rect.min.x - 14.0).max(track_min + 30.0);
    let hit = Rect::from_min_max(Pos2::new(track_min - 4.0, sy - 8.0), Pos2::new(track_max + 4.0, sy + 8.0)).intersect(clip);
    if enabled && hit.is_positive() {
        let r = ui.interact(hit, egui::Id::NULL.with((id_key, "sl")), Sense::click_and_drag());
        if r.hovered() || r.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if let Some(p) = r.interact_pointer_pos().filter(|_| r.clicked() || r.dragged()) {
            let t = ((p.x - track_min) / (track_max - track_min)).clamp(0.0, 1.0);
            val = ((min_val + t * (max_val - min_val)) * 10.0).round() / 10.0;
            ui.ctx().data_mut(|d| d.insert_temp(val_id, val));
        }
    }
    ui.painter().hline(track_min..=track_max, sy, Stroke::new(2.0, Color32::from_rgb(0x46, 0x46, 0x4A)));
    let t = ((val - min_val) / (max_val - min_val).max(0.001)).clamp(0.0, 1.0);
    let kx = track_min + t * (track_max - track_min);
    let knob_c = if enabled { Color32::from_rgb(0xF0, 0xF0, 0xF4) } else { Color32::from_rgb(0x6A, 0x6A, 0x70) };
    ui.painter().rect_filled(Rect::from_center_size(Pos2::new(kx, sy), Vec2::new(7.0, 11.0)), CornerRadius::same(3), knob_c);

    let box_bg = Color32::from_rgb(0x2E, 0x2E, 0x31);
    ui.painter().rect_filled(box_rect, CornerRadius::same(4), box_bg);
    let txt = format!("{val:.1}{unit}");
    cleartype_text.paint_center_w(ui, Pos2::new(box_rect.min.x + 24.0, box_rect.center().y.round()), &txt, 10.5, CtWeight::Regular, fg, box_bg);
    ui.painter().rect_filled(
        Rect::from_min_size(Pos2::new(box_rect.max.x - 14.0, box_rect.min.y), Vec2::new(14.0, box_rect.height())),
        CornerRadius { nw: 0, sw: 0, ne: 4, se: 4 },
        Color32::from_rgb(0x36, 0x36, 0x3A),
    );
    let ax = box_rect.max.x - 7.0;
    let ay = box_rect.center().y;
    let sc = Color32::from_rgb(0xA0, 0xA0, 0xA6);
    ui.painter().line_segment([Pos2::new(ax - 2.0, ay - 2.0), Pos2::new(ax, ay - 4.0)], Stroke::new(1.1, sc));
    ui.painter().line_segment([Pos2::new(ax, ay - 4.0), Pos2::new(ax + 2.0, ay - 2.0)], Stroke::new(1.1, sc));
    ui.painter().line_segment([Pos2::new(ax - 2.0, ay + 2.0), Pos2::new(ax, ay + 4.0)], Stroke::new(1.1, sc));
    ui.painter().line_segment([Pos2::new(ax, ay + 4.0), Pos2::new(ax + 2.0, ay + 2.0)], Stroke::new(1.1, sc));

    *y += 42.0;
}

fn paint_caret(painter: &egui::Painter, center: Pos2, up: bool, color: Color32) {
    let pts = if up {
        vec![Pos2::new(center.x, center.y - 2.5), Pos2::new(center.x - 3.5, center.y + 2.0), Pos2::new(center.x + 3.5, center.y + 2.0)]
    } else {
        vec![Pos2::new(center.x, center.y + 2.5), Pos2::new(center.x - 3.5, center.y - 2.0), Pos2::new(center.x + 3.5, center.y - 2.0)]
    };
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

fn paint_keyframe_cluster(painter: &egui::Painter, rect: Rect) {
    let cy = rect.center().y.round();
    let cx = rect.center().x.round();
    let stroke = Stroke::new(1.1, Color32::from_rgb(0x64, 0x64, 0x6C));
    painter.line_segment([Pos2::new(cx - 10.0, cy - 3.0), Pos2::new(cx - 13.0, cy)], stroke);
    painter.line_segment([Pos2::new(cx - 13.0, cy), Pos2::new(cx - 10.0, cy + 3.0)], stroke);
    painter.line_segment([Pos2::new(cx + 10.0, cy - 3.0), Pos2::new(cx + 13.0, cy)], stroke);
    painter.line_segment([Pos2::new(cx + 13.0, cy), Pos2::new(cx + 10.0, cy + 3.0)], stroke);
    let d = 3.8;
    let ds = Stroke::new(1.2, Color32::from_rgb(0xA4, 0xA4, 0xAE));
    let pts = [Pos2::new(cx, cy - d), Pos2::new(cx + d, cy), Pos2::new(cx, cy + d), Pos2::new(cx - d, cy)];
    for i in 0..4 {
        painter.line_segment([pts[i], pts[(i + 1) % 4]], ds);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_tab_sections_match_capcut_screenshots() {
        assert_eq!(AUDIO_SUB_TABS, ["Basic", "Voice changer"]);
        assert_eq!(AUDIO_SECTIONS.len(), 5);
        assert_eq!(AUDIO_SECTIONS[0].label, "Enhance voice");
        assert!(AUDIO_SECTIONS[0].has_help);
        assert_eq!(AUDIO_SECTIONS[0].badge, AudioBadge::Pro);
        assert_eq!(AUDIO_SECTIONS[1].label, "Video translator");
        assert_eq!(AUDIO_SECTIONS[2].label, "Reduce noise");
        assert!(!AUDIO_SECTIONS[2].has_caret);
        assert_eq!(AUDIO_SECTIONS[3].label, "Isolate voice");
        assert_eq!(AUDIO_SECTIONS[3].badge, AudioBadge::Free);
        assert_eq!(AUDIO_SECTIONS[4].label, "Fill channel");
        assert_eq!(AUDIO_SECTIONS[4].right, AudioRight::ResetAndKeyframe);
    }
}
