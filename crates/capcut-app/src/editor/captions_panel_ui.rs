//! `Captions` tab left tree & workspace panels (`captions_panel_ui.rs`).
//!
//! Renders the 4-item left navigation tree (`Auto captions`, `Templates v`, `Auto lyrics`,
//! `Add captions`), `Auto captions` (`Spoken language`, `Bilingual captions ◆`,
//! `Identify filler words ◆`, `[ ] Delete current captions` + `Generate ◆ Pro`),
//! `Auto lyrics` (`Lyrics language` = `English`, `[ ] Delete current lyrics` + `Generate lyrics ◆ Pro`),
//! and `Add captions` (`Import file` dropzone for SRT, LRC, and ASS files).

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use timeline::EditorWorkspaceState;

use super::EditorUiState;
use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;

const CAPTION_NAV_ITEMS: [&str; 4] = [
    "Auto captions",
    "Templates",
    "Auto lyrics",
    "Add captions",
];

const CAPTION_TEMPLATE_CATEGORIES: [&str; 4] = ["Trending", "Basic", "Cute", "Vlog"];

const SPOKEN_LANGUAGES: [&str; 20] = [
    "Auto detect",
    "English",
    "Indonesian",
    "Japanese",
    "Korean",
    "Chinese",
    "Spanish",
    "French",
    "German",
    "Arabic",
    "Hindi",
    "Malay",
    "Portuguese",
    "Russian",
    "Thai",
    "Vietnamese",
    "Italian",
    "Turkish",
    "Dutch",
    "Polish",
];

const LYRICS_LANGUAGES: [&str; 19] = [
    "English",
    "Indonesian",
    "Japanese",
    "Korean",
    "Chinese",
    "Spanish",
    "French",
    "German",
    "Arabic",
    "Hindi",
    "Malay",
    "Portuguese",
    "Russian",
    "Thai",
    "Vietnamese",
    "Italian",
    "Turkish",
    "Dutch",
    "Polish",
];

const BILINGUAL_LANGUAGES: [&str; 17] = [
    "None",
    "English",
    "Indonesian",
    "Japanese",
    "Korean",
    "Chinese",
    "Spanish",
    "French",
    "German",
    "Arabic",
    "Hindi",
    "Malay",
    "Portuguese",
    "Russian",
    "Thai",
    "Vietnamese",
    "Italian",
];

/// Renders the left navigation tree when `MediaMainTab::Captions` is active.
pub(super) fn render_captions_left_tree(
    ui: &mut egui::Ui,
    tree_rect: Rect,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let nav_id = egui::Id::NULL.with("ed_cap_nav_idx");
    let tpl_exp_id = egui::Id::NULL.with("ed_cap_tpl_exp");
    let tpl_sub_id = egui::Id::NULL.with("ed_cap_tpl_sub");
    let scroll_id = egui::Id::NULL.with("ed_cap_tree_scroll");

    let mut active_nav = ui.ctx().data(|d| d.get_temp::<usize>(nav_id)).unwrap_or(0).min(3);
    let mut tpl_exp = ui.ctx().data(|d| d.get_temp::<bool>(tpl_exp_id)).unwrap_or(false);
    let mut tpl_sub = ui.ctx().data(|d| d.get_temp::<usize>(tpl_sub_id)).unwrap_or(0).min(3);
    let mut scroll_y = ui.ctx().data(|d| d.get_temp::<f32>(scroll_id)).unwrap_or(0.0);

    let extra_rows = if tpl_exp { CAPTION_TEMPLATE_CATEGORIES.len() } else { 0 };
    let total_h = 15.0 + ((CAPTION_NAV_ITEMS.len() + extra_rows) as f32) * 32.0;
    let max_scroll = (total_h - tree_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| tree_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            scroll_y = (scroll_y - dy).clamp(0.0, max_scroll);
        }
    } else {
        scroll_y = scroll_y.clamp(0.0, max_scroll);
    }
    ui.ctx().data_mut(|d| d.insert_temp(scroll_id, scroll_y));

    ui.scope_builder(egui::UiBuilder::new().max_rect(tree_rect), |ui| {
        ui.set_clip_rect(tree_rect);
        let mut y = (tree_rect.min.y + 15.0 - scroll_y).round();
        let row_x = (tree_rect.min.x + 8.0).round();
        let row_w = (tree_rect.width() - 16.0).max(40.0);

        for (idx, &label) in CAPTION_NAV_ITEMS.iter().enumerate() {
            let row_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
            let hit = row_rect.intersect(tree_rect);
            let resp = if hit.is_positive() {
                ui.interact(hit, egui::Id::NULL.with(("ed_cap_nav", idx)), Sense::click())
            } else {
                ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_cap_nav", idx)), Sense::hover())
            };
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                if idx == 1 {
                    tpl_exp = !tpl_exp;
                    ui.ctx().data_mut(|d| d.insert_temp(tpl_exp_id, tpl_exp));
                }
                active_nav = idx;
                ui.ctx().data_mut(|d| d.insert_temp(nav_id, active_nav));
            }

            let is_active = active_nav == idx;
            let bg = if resp.hovered() {
                Color32::from_rgb(0x45, 0x45, 0x48)
            } else {
                rgb(EditorPalette::TREE_GROUP_BG)
            };
            ui.painter().rect_filled(row_rect, CornerRadius::same(4), bg);
            let fg = if is_active {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                rgb(EditorPalette::TEXT_PRIMARY)
            };
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(row_rect.min.x + 8.0, row_rect.center().y.round()),
                label,
                11.0,
                if is_active { CtWeight::Medium } else { CtWeight::Regular },
                fg,
                bg,
            );
            if idx == 1 {
                paint_chevron(
                    ui.painter(),
                    Pos2::new(row_rect.max.x - 11.0, row_rect.center().y.round()),
                    tpl_exp,
                    if is_active {
                        rgb(EditorPalette::BRAND_CYAN)
                    } else {
                        Color32::from_rgb(0x8E, 0x8E, 0x94)
                    },
                );
            }
            y += 32.0;

            if idx == 1 && tpl_exp {
                for (si, &sub) in CAPTION_TEMPLATE_CATEGORIES.iter().enumerate() {
                    let s_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
                    let s_hit = s_rect.intersect(tree_rect);
                    let s_resp = if s_hit.is_positive() {
                        ui.interact(s_hit, egui::Id::NULL.with(("ed_cap_tpl_c", si)), Sense::click())
                    } else {
                        ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_cap_tpl_c", si)), Sense::hover())
                    };
                    if s_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if s_resp.clicked() {
                        active_nav = 1;
                        tpl_sub = si;
                        ui.ctx().data_mut(|d| {
                            d.insert_temp(nav_id, active_nav);
                            d.insert_temp(tpl_sub_id, tpl_sub);
                        });
                    }
                    let sub_active = active_nav == 1 && tpl_sub == si;
                    let sbg = if sub_active {
                        let c = if s_resp.hovered() {
                            Color32::from_rgb(0x45, 0x45, 0x48)
                        } else {
                            rgb(EditorPalette::TREE_ACTIVE_BG)
                        };
                        ui.painter().rect_filled(s_rect, CornerRadius::same(4), c);
                        c
                    } else if s_resp.hovered() {
                        let c = Color32::from_rgb(0x2A, 0x2A, 0x2E);
                        ui.painter().rect_filled(s_rect, CornerRadius::same(4), c);
                        c
                    } else {
                        rgb(EditorPalette::PANEL_BG)
                    };
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(s_rect.min.x + 16.0, s_rect.center().y.round()),
                        sub,
                        11.0,
                        if sub_active { CtWeight::Medium } else { CtWeight::Regular },
                        if sub_active {
                            rgb(EditorPalette::BRAND_CYAN)
                        } else {
                            Color32::from_rgb(0xC0, 0xC0, 0xC6)
                        },
                        sbg,
                    );
                    y += 32.0;
                }
            }
        }
    });
}

/// Renders the right-hand `Captions` panel content inside `content_rect`.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_captions_panel_content(
    ui: &mut egui::Ui,
    content_rect: Rect,
    _state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    let nav_id = egui::Id::NULL.with("ed_cap_nav_idx");
    let active_nav = ui.ctx().data(|d| d.get_temp::<usize>(nav_id)).unwrap_or(0).min(3);

    let left_x = (content_rect.min.x + 14.0).round();
    let right_x = (content_rect.max.x - 14.0).round();
    let inner_w = (right_x - left_x).max(160.0);

    if active_nav == 1 {
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(content_rect.center().x.round(), (content_rect.center().y - 6.0).round()),
            "Caption templates",
            12.5,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_SECONDARY),
            panel_bg,
        );
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(content_rect.center().x.round(), (content_rect.center().y + 14.0).round()),
            "Select a template preset to apply",
            11.0,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            panel_bg,
        );
        return;
    }
    if active_nav == 3 {
        let drop_rect = Rect::from_min_size(Pos2::new(left_x, (content_rect.min.y + 15.0).round()), Vec2::new(inner_w, 138.0));
        if render_import_dropzone(
            ui,
            drop_rect,
            "ed_cap_import_dropzone",
            "Import file",
            "Supported file formats: SRT, LRC, and ASS",
            editor_icons,
            cleartype_text,
            uv,
        ) {
            if let Some(path) = super::media_context_menu::pick_single_file_win32(
                "Import caption file",
                "Caption Files (*.srt;*.lrc;*.ass)\0*.srt;*.lrc;*.ass\0All Files (*.*)\0*.*\0\0",
            ) {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("captions");
                ui_state.show_toast(format!("Imported caption file: {name}"), now);
            }
        }
        return;
    }

    let is_lyrics = active_nav == 2;
    let spoken_id = egui::Id::NULL.with("ed_cap_spoken_idx");
    let lyrics_id = egui::Id::NULL.with("ed_cap_lyrics_idx");
    let bilingual_id = egui::Id::NULL.with("ed_cap_bilingual_idx");
    let filler_id = egui::Id::NULL.with("ed_cap_filler");
    let delete_id = egui::Id::NULL.with(if is_lyrics { "ed_cap_del_lyrics" } else { "ed_cap_delete_cur" });
    let open_pop_id = egui::Id::NULL.with("ed_cap_open_pop");
    let last_nav_id = egui::Id::NULL.with("ed_cap_last_nav");

    let spoken_idx = ui.ctx().data(|d| d.get_temp::<usize>(spoken_id)).unwrap_or(0).min(SPOKEN_LANGUAGES.len() - 1);
    let lyrics_idx = ui.ctx().data(|d| d.get_temp::<usize>(lyrics_id)).unwrap_or(0).min(LYRICS_LANGUAGES.len() - 1);
    let bilingual_idx = ui.ctx().data(|d| d.get_temp::<usize>(bilingual_id)).unwrap_or(0).min(BILINGUAL_LANGUAGES.len() - 1);
    let mut filler_on = ui.ctx().data(|d| d.get_temp::<bool>(filler_id)).unwrap_or(false);
    let mut delete_cur = ui.ctx().data(|d| d.get_temp::<bool>(delete_id)).unwrap_or(false);
    let last_nav = ui.ctx().data(|d| d.get_temp::<usize>(last_nav_id)).unwrap_or(active_nav);
    let mut open_pop = if last_nav != active_nav {
        ui.ctx().data_mut(|d| {
            d.insert_temp(last_nav_id, active_nav);
            d.insert_temp(open_pop_id, 0usize);
        });
        0
    } else {
        ui.ctx().data(|d| d.get_temp::<usize>(open_pop_id)).unwrap_or(0)
    };

    let (lang_label, lang_opts, lang_idx, lang_state_id, chk_lbl, gen_lbl, gen_w): (
        &str,
        &[&str],
        usize,
        egui::Id,
        &str,
        &str,
        f32,
    ) = if is_lyrics {
        (
            "Lyrics language",
            &LYRICS_LANGUAGES,
            lyrics_idx,
            lyrics_id,
            "Delete current lyrics",
            "Generate lyrics",
            114.0,
        )
    } else {
        (
            "Spoken language",
            &SPOKEN_LANGUAGES,
            spoken_idx,
            spoken_id,
            "Delete current captions",
            "Generate",
            88.0,
        )
    };

    let footer_h = 48.0;
    let body_rect = Rect::from_min_max(
        content_rect.min,
        Pos2::new(content_rect.max.x, (content_rect.max.y - footer_h).max(content_rect.min.y)),
    );
    let footer_rect = Rect::from_min_max(Pos2::new(content_rect.min.x, body_rect.max.y), content_rect.max);

    let mut spoken_rect = Rect::NOTHING;
    let mut bilingual_rect = Rect::NOTHING;

    ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
        ui.set_clip_rect(body_rect);
        let mut y = (body_rect.min.y + 14.0).round();
        let lbl_fg = Color32::from_rgb(0xDC, 0xDC, 0xE2);

        // 1. `Spoken language` / `Lyrics language` + full-width combo (`Auto detect` / `English`).
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, (y + 9.0).round()),
            lang_label,
            12.0,
            CtWeight::Medium,
            lbl_fg,
            panel_bg,
        );
        y += 24.0;
        let sp_r = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(inner_w, 28.0));
        spoken_rect = sp_r;
        let sp_resp = ui.interact(sp_r, egui::Id::NULL.with(("ed_cap_sp_combo", is_lyrics)), Sense::click());
        if sp_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if sp_resp.clicked() {
            open_pop = if open_pop == 1 { 0 } else { 1 };
            ui.ctx().data_mut(|d| d.insert_temp(open_pop_id, open_pop));
        }
        let sp_bg = if sp_resp.hovered() || open_pop == 1 {
            Color32::from_rgb(0x37, 0x37, 0x3C)
        } else {
            Color32::from_rgb(0x2E, 0x2E, 0x32)
        };
        ui.painter().rect_filled(sp_r, CornerRadius::same(6), sp_bg);
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(sp_r.min.x + 12.0, sp_r.center().y.round()),
            lang_opts[lang_idx],
            11.5,
            CtWeight::Regular,
            Color32::from_rgb(0xE0, 0xE0, 0xE6),
            sp_bg,
        );
        paint_chevron(
            ui.painter(),
            Pos2::new(sp_r.max.x - 14.0, sp_r.center().y.round()),
            open_pop == 1,
            Color32::from_rgb(0xC8, 0xC8, 0xD0),
        );
        y += 46.0;

        if !is_lyrics {
            // 2. `Bilingual captions ◆` + full-width combo (`None v`).
            let bi_cy = (y + 9.0).round();
            let bw = cleartype_text.measure_width(ui, "Bilingual captions", 12.0, CtWeight::Medium, lbl_fg, panel_bg);
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(left_x, bi_cy),
                "Bilingual captions",
                12.0,
                CtWeight::Medium,
                lbl_fg,
                panel_bg,
            );
            ui.painter().image(
                editor_icons.proj_vip_diamond.id(),
                Rect::from_min_size(Pos2::new((left_x + bw + 7.0).round(), (bi_cy - 6.5).round()), Vec2::splat(13.0)),
                uv,
                Color32::WHITE,
            );
            y += 24.0;
            let bi_r = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(inner_w, 28.0));
            bilingual_rect = bi_r;
            let bi_resp = ui.interact(bi_r, egui::Id::NULL.with("ed_cap_bi_combo"), Sense::click());
            if bi_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if bi_resp.clicked() {
                open_pop = if open_pop == 2 { 0 } else { 2 };
                ui.ctx().data_mut(|d| d.insert_temp(open_pop_id, open_pop));
            }
            let bi_bg = if bi_resp.hovered() || open_pop == 2 {
                Color32::from_rgb(0x37, 0x37, 0x3C)
            } else {
                Color32::from_rgb(0x2E, 0x2E, 0x32)
            };
            ui.painter().rect_filled(bi_r, CornerRadius::same(6), bi_bg);
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(bi_r.min.x + 12.0, bi_r.center().y.round()),
                BILINGUAL_LANGUAGES[bilingual_idx],
                11.5,
                CtWeight::Regular,
                Color32::from_rgb(0xE0, 0xE0, 0xE6),
                bi_bg,
            );
            paint_chevron(
                ui.painter(),
                Pos2::new(bi_r.max.x - 14.0, bi_r.center().y.round()),
                open_pop == 2,
                Color32::from_rgb(0xC8, 0xC8, 0xD0),
            );
            y += 48.0;

            // 3. `Identify filler words ◆` + toggle switch (`OFF` by default).
            let fl_cy = (y + 11.0).round();
            let fw = cleartype_text.measure_width(ui, "Identify filler words", 12.0, CtWeight::Medium, lbl_fg, panel_bg);
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(left_x, fl_cy),
                "Identify filler words",
                12.0,
                CtWeight::Medium,
                lbl_fg,
                panel_bg,
            );
            ui.painter().image(
                editor_icons.proj_vip_diamond.id(),
                Rect::from_min_size(Pos2::new((left_x + fw + 7.0).round(), (fl_cy - 6.5).round()), Vec2::splat(13.0)),
                uv,
                Color32::WHITE,
            );
            let sw_r = Rect::from_min_size(Pos2::new((right_x - 32.0).round(), (fl_cy - 8.0).round()), Vec2::new(32.0, 16.0));
            let sw_resp = ui.interact(sw_r, egui::Id::NULL.with("ed_cap_filler_sw"), Sense::click());
            if sw_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if sw_resp.clicked() {
                filler_on = !filler_on;
                ui.ctx().data_mut(|d| d.insert_temp(filler_id, filler_on));
            }
            ui.painter().rect_filled(
                sw_r,
                CornerRadius::same(8),
                if filler_on { rgb(EditorPalette::BRAND_CYAN) } else { Color32::from_rgb(0x48, 0x48, 0x4C) },
            );
            ui.painter().circle_filled(
                Pos2::new(if filler_on { sw_r.max.x - 8.0 } else { sw_r.min.x + 8.0 }, sw_r.center().y),
                4.8,
                Color32::WHITE,
            );
        }
    });

    // 4. Fixed bottom footer: `1px` top hairline + `[ ] Delete current captions/lyrics` + CTA (`◆ Pro`).
    ui.painter().rect_filled(footer_rect, CornerRadius::ZERO, panel_bg);
    ui.painter().rect_filled(
        Rect::from_min_size(footer_rect.min, Vec2::new(footer_rect.width(), 1.0)),
        CornerRadius::ZERO,
        Color32::from_rgb(0x2A, 0x2A, 0x2E),
    );
    let fy = (footer_rect.center().y + 1.0).round();

    let chk_r = Rect::from_min_size(Pos2::new(left_x, (fy - 6.0).round()), Vec2::splat(12.0));
    let chk_w = cleartype_text.measure_width(ui, chk_lbl, 11.5, CtWeight::Regular, Color32::from_rgb(0xD4, 0xD4, 0xDC), panel_bg);
    let chk_hit = Rect::from_min_size(Pos2::new(left_x, (fy - 10.0).round()), Vec2::new(20.0 + chk_w, 20.0));
    let chk_resp = ui.interact(chk_hit, egui::Id::NULL.with(("ed_cap_del_chk", is_lyrics)), Sense::click());
    if chk_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if chk_resp.clicked() {
        delete_cur = !delete_cur;
        ui.ctx().data_mut(|d| d.insert_temp(delete_id, delete_cur));
    }
    if delete_cur {
        ui.painter().rect_filled(chk_r, CornerRadius::same(3), rgb(EditorPalette::BRAND_CYAN));
        let c = chk_r.center();
        ui.painter().line_segment([Pos2::new(c.x - 2.6, c.y + 0.2), Pos2::new(c.x - 0.6, c.y + 2.2)], Stroke::new(1.4, Color32::WHITE));
        ui.painter().line_segment([Pos2::new(c.x - 0.6, c.y + 2.2), Pos2::new(c.x + 3.0, c.y - 1.6)], Stroke::new(1.4, Color32::WHITE));
    } else {
        ui.painter().rect_filled(chk_r, CornerRadius::same(3), Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 58));
    }
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((chk_r.max.x + 8.0).round(), fy),
        chk_lbl,
        11.5,
        CtWeight::Regular,
        Color32::from_rgb(0xD4, 0xD4, 0xDC),
        panel_bg,
    );

    let gen_h = 28.0;
    let gen_r = Rect::from_min_size(
        Pos2::new((right_x - gen_w).round(), (fy - gen_h * 0.5 + 1.0).round()),
        Vec2::new(gen_w, gen_h),
    );
    let gen_resp = ui.interact(gen_r, egui::Id::NULL.with(("ed_cap_generate", is_lyrics)), Sense::click());
    let gen_bg = if gen_resp.is_pointer_button_down_on() {
        Color32::from_rgb(0x00, 0x8C, 0x96)
    } else if gen_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::BRAND_CYAN_HOVER)
    } else {
        rgb(EditorPalette::BRAND_CYAN)
    };
    ui.painter().rect_filled(gen_r, CornerRadius::same(4), gen_bg);
    cleartype_text.paint_center_w(
        ui,
        gen_r.center().round(),
        gen_lbl,
        12.0,
        CtWeight::SemiBold,
        Color32::WHITE,
        gen_bg,
    );
    if gen_resp.clicked() {
        let kind = if is_lyrics { "Auto lyrics" } else { "Auto captions" };
        ui_state.show_toast(format!("Generating {kind} ({})...", lang_opts[lang_idx]), now);
    }

    // Floating dark `◆ Pro` pill overlapping top-right corner of Generate button.
    let pro_r = Rect::from_min_size(Pos2::new((gen_r.max.x - 42.0).round(), (gen_r.min.y - 7.0).round()), Vec2::new(40.0, 15.0));
    let pro_bg = Color32::from_rgb(0x20, 0x20, 0x24);
    ui.painter().rect(pro_r, CornerRadius::same(4), pro_bg, Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3A, 0x40)), StrokeKind::Inside);
    ui.painter().image(
        editor_icons.proj_vip_diamond.id(),
        Rect::from_min_size(Pos2::new(pro_r.min.x + 4.0, (pro_r.center().y - 5.0).round()), Vec2::splat(10.0)),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(pro_r.min.x + 16.0, pro_r.center().y.round()),
        "Pro",
        9.0,
        CtWeight::SemiBold,
        Color32::from_rgb(0xEC, 0xEC, 0xF0),
        pro_bg,
    );

    // 5. Language selector dropdown popup (`open_pop == 1` Spoken/Lyrics, `open_pop == 2` Bilingual).
    let (anchor_rect, opts, selected_ref, target_id): (Rect, &[&str], usize, egui::Id) = match open_pop {
        1 => (spoken_rect, lang_opts, lang_idx, lang_state_id),
        2 => (bilingual_rect, &BILINGUAL_LANGUAGES, bilingual_idx, bilingual_id),
        _ => return,
    };
    if !anchor_rect.is_positive() {
        return;
    }
    let pop_pos = Pos2::new(anchor_rect.min.x, anchor_rect.max.y + 4.0);
    let pop_w = anchor_rect.width().max(180.0);
    let pop_h = ((opts.len() as f32) * 28.0 + 10.0).min(240.0);
    let pop_rect = Rect::from_min_size(pop_pos, Vec2::new(pop_w, pop_h));
    let pop_bg = Color32::from_rgb(0x28, 0x28, 0x2B);
    let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));

    if ui.input(|i| i.pointer.any_pressed()) {
        if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
            if !pop_rect.contains(pos) && !anchor_rect.contains(pos) {
                close = true;
            }
        }
    }

    egui::Area::new(egui::Id::NULL.with("ed_cap_lang_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(pop_pos)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(pop_w, pop_h), Sense::click());
            ui.painter().add(
                egui::Shadow {
                    offset: [0, 6],
                    blur: 18,
                    spread: 0,
                    color: Color32::from_rgba_unmultiplied(0, 0, 0, 150),
                }
                .as_shape(rect, CornerRadius::same(8)),
            );
            ui.painter().rect_filled(rect, CornerRadius::same(8), pop_bg);
            ui.painter().rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x42)), StrokeKind::Inside);

            let pop_scroll_id = egui::Id::NULL.with(("ed_cap_lang_scroll", open_pop));
            let mut l_scroll = ui.ctx().data(|d| d.get_temp::<f32>(pop_scroll_id)).unwrap_or(0.0);
            let total_lh = (opts.len() as f32) * 28.0;
            let l_max = (total_lh - (pop_h - 10.0)).max(0.0);
            if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| rect.contains(p))) {
                let dy = ui.input(|i| i.smooth_scroll_delta.y);
                if dy.abs() > 0.1 {
                    l_scroll = (l_scroll - dy).clamp(0.0, l_max);
                }
            } else {
                l_scroll = l_scroll.clamp(0.0, l_max);
            }
            ui.ctx().data_mut(|d| d.insert_temp(pop_scroll_id, l_scroll));

            let inner_p = rect.shrink(5.0);
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner_p), |ui| {
                ui.set_clip_rect(inner_p);
                let mut ly = (inner_p.min.y - l_scroll).round();
                for (oi, &opt) in opts.iter().enumerate() {
                    let rr = Rect::from_min_size(Pos2::new(inner_p.min.x, ly), Vec2::new(inner_p.width(), 28.0));
                    let rhit = rr.intersect(inner_p);
                    let hov = if rhit.is_positive() {
                        let r = ui.interact(rhit, egui::Id::NULL.with(("ed_cap_opt", open_pop, oi)), Sense::click());
                        if r.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        if r.clicked() {
                            ui.ctx().data_mut(|d| d.insert_temp(target_id, oi));
                            close = true;
                        }
                        r.hovered()
                    } else {
                        false
                    };
                    let rbg = if hov {
                        ui.painter().rect_filled(rr, CornerRadius::same(5), Color32::from_rgb(0x36, 0x36, 0x3B));
                        Color32::from_rgb(0x36, 0x36, 0x3B)
                    } else {
                        pop_bg
                    };
                    if oi == selected_ref {
                        let c = Pos2::new(rr.min.x + 12.0, rr.center().y.round());
                        let cst = Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN));
                        ui.painter().line_segment([Pos2::new(c.x - 3.0, c.y), Pos2::new(c.x - 0.5, c.y + 2.5)], cst);
                        ui.painter().line_segment([Pos2::new(c.x - 0.5, c.y + 2.5), Pos2::new(c.x + 4.0, c.y - 2.5)], cst);
                    }
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(rr.min.x + 26.0, rr.center().y.round()),
                        opt,
                        11.5,
                        CtWeight::Regular,
                        if oi == selected_ref { Color32::WHITE } else { Color32::from_rgb(0xD4, 0xD4, 0xDC) },
                        rbg,
                    );
                    ly += 28.0;
                }
            });
        });

    if close {
        ui.ctx().data_mut(|d| d.insert_temp(open_pop_id, 0usize));
    }
}

pub(super) fn paint_chevron(painter: &egui::Painter, center: Pos2, up: bool, color: Color32) {
    let st = Stroke::new(1.3, color);
    if up {
        painter.line_segment([Pos2::new(center.x - 3.2, center.y + 1.6), Pos2::new(center.x, center.y - 1.6)], st);
        painter.line_segment([Pos2::new(center.x, center.y - 1.6), Pos2::new(center.x + 3.2, center.y + 1.6)], st);
    } else {
        painter.line_segment([Pos2::new(center.x - 3.2, center.y - 1.6), Pos2::new(center.x, center.y + 1.6)], st);
        painter.line_segment([Pos2::new(center.x, center.y + 1.6), Pos2::new(center.x + 3.2, center.y - 1.6)], st);
    }
}

/// Renders the shared CapCut 10.0 dashed import dropzone card and returns `true` if clicked.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_import_dropzone(
    ui: &mut egui::Ui,
    drop_rect: Rect,
    id_salt: &str,
    title: &str,
    subtitle: &str,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) -> bool {
    let resp = ui.interact(drop_rect, egui::Id::NULL.with(id_salt), Sense::click());
    let bg = if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        Color32::from_rgb(0x4F, 0x4F, 0x4F)
    } else {
        rgb(EditorPalette::IMPORT_BOX_BG)
    };
    ui.painter().rect_filled(drop_rect, CornerRadius::same(8), bg);
    super::paint_dashed_rounded_rect(
        ui.painter(),
        drop_rect.shrink(0.5),
        7.5,
        1.0,
        Color32::from_rgb(0x46, 0x46, 0x49),
        1.0,
        2.0,
    );

    let title_fg = Color32::from_rgb(0xE0, 0xE0, 0xE0);
    let tw = cleartype_text.measure_width(ui, title, 14.0, CtWeight::SemiBold, title_fg, bg);
    let row_w = 18.0 + 9.0 + tw;
    let row_cy = (drop_rect.center().y - 12.0).round();
    let circle_c = Pos2::new((drop_rect.center().x - row_w * 0.5 + 9.0).round(), row_cy);
    ui.painter().circle_filled(circle_c, 9.0, rgb(EditorPalette::BRAND_CYAN));
    ui.painter().image(
        editor_icons.import_plus.id(),
        Rect::from_center_size(circle_c, Vec2::splat(18.0)),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((circle_c.x + 18.0).round(), row_cy),
        title,
        14.0,
        CtWeight::SemiBold,
        title_fg,
        bg,
    );
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(drop_rect.center().x.round(), (row_cy + 24.0).round()),
        subtitle,
        11.0,
        CtWeight::Regular,
        Color32::from_rgb(0x94, 0x94, 0x94),
        bg,
    );

    resp.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captions_tab_nav_and_lyrics_defaults_match_capcut_10() {
        assert_eq!(CAPTION_NAV_ITEMS, ["Auto captions", "Templates", "Auto lyrics", "Add captions"]);
        assert_eq!(SPOKEN_LANGUAGES[0], "Auto detect");
        assert_eq!(LYRICS_LANGUAGES[0], "English");
        assert_eq!(BILINGUAL_LANGUAGES[0], "None");
    }
}
