//! CapCut 10.0 Panel 1 `Stickers` tab (`MediaMainTab::Stickers`):
//! Left navigation tree (`Yours`, `Stickers` [35 categories], `Shapes`, `GIPHY`)
//! and right-hand content dispatcher.

use capcut_core::editor::{EditorPalette, StickerTreeChild, StickerTreeGroup, StickerTreeSelection};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense, Vec2,
};
use timeline::{EditorWorkspaceState, StickerVisualMotif};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::sticker_raster::{
    ensure_sticker_png, insert_sticker_png_to_overlay_track, paint_sticker_card_artwork,
};
use super::{paint_small_chevron, EditorIconTextures, EditorUiState};

pub(super) fn fit_label_ellipsis(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    raw: &str,
    size: f32,
    weight: CtWeight,
    fg: Color32,
    bg: Color32,
    max_w: f32,
) -> String {
    if cleartype_text.measure_width(ui, raw, size, weight, fg, bg) <= max_w {
        return raw.to_owned();
    }
    let mut out = String::new();
    for ch in raw.chars() {
        let cand = format!("{out}{ch}...");
        if cleartype_text.measure_width(ui, &cand, size, weight, fg, bg) > max_w {
            break;
        }
        out.push(ch);
    }
    format!("{out}...")
}

/// Renders CapCut 10.0 Panel 1 `Stickers` left navigation tree (`Yours`, `Stickers`, `Shapes`, `GIPHY`).
pub(super) fn show_stickers_left_tree(
    ui: &mut egui::Ui,
    tree_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
) {
    let mut tree_row_count: usize = 0;
    for g in StickerTreeGroup::ALL {
        tree_row_count += 1;
        if state.is_sticker_group_expanded(g) {
            tree_row_count += g.children().len();
        }
    }
    let tree_content_h = 15.0 + (tree_row_count as f32) * 32.0 + 8.0;
    let tree_max_scroll = (tree_content_h - tree_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| tree_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            ui_state.sticker_tree_scroll_y =
                (ui_state.sticker_tree_scroll_y - dy).clamp(0.0, tree_max_scroll);
        }
    } else {
        ui_state.sticker_tree_scroll_y = ui_state.sticker_tree_scroll_y.clamp(0.0, tree_max_scroll);
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(tree_rect), |ui| {
        ui.set_clip_rect(tree_rect);
        let mut y = (tree_rect.min.y + 15.0 - ui_state.sticker_tree_scroll_y).round();
        let row_x = (tree_rect.min.x + 8.0).round();
        let row_w = (tree_rect.width() - 16.0).max(40.0);

        for group in StickerTreeGroup::ALL {
            let expanded = state.is_sticker_group_expanded(group);
            let group_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
            let hit = group_rect.intersect(tree_rect);
            let resp = if hit.is_positive() {
                ui.interact(
                    hit,
                    egui::Id::NULL.with(("ed_stk_grp", group as usize)),
                    Sense::click(),
                )
            } else {
                ui.interact(
                    Rect::NOTHING,
                    egui::Id::NULL.with(("ed_stk_grp", group as usize)),
                    Sense::hover(),
                )
            };
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                state.click_sticker_group(group);
            }
            let group_bg = if resp.hovered() {
                Color32::from_rgb(0x45, 0x45, 0x48)
            } else {
                rgb(EditorPalette::TREE_GROUP_BG)
            };
            ui.painter()
                .rect_filled(group_rect, CornerRadius::same(4), group_bg);
            let is_group_active = state.is_sticker_group_active(group);
            let text_fg = if is_group_active {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                rgb(EditorPalette::TEXT_PRIMARY)
            };
            let weight = if is_group_active {
                CtWeight::Medium
            } else {
                CtWeight::Regular
            };
            let right_reserve = if group.has_children() { 22.0 } else { 10.0 };
            let max_lbl_w = (group_rect.width() - right_reserve).max(24.0);
            let disp_lbl = fit_label_ellipsis(
                ui,
                cleartype_text,
                group.label(),
                11.0,
                weight,
                text_fg,
                group_bg,
                max_lbl_w,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(group_rect.min.x + 8.0, group_rect.center().y.round()),
                &disp_lbl,
                11.0,
                weight,
                text_fg,
                group_bg,
            );

            if group.has_children() {
                paint_small_chevron(
                    ui.painter(),
                    Pos2::new(group_rect.max.x - 11.0, group_rect.center().y.round()),
                    expanded,
                    if is_group_active {
                        rgb(EditorPalette::BRAND_CYAN)
                    } else {
                        Color32::from_rgb(0xB8, 0xB8, 0xBE)
                    },
                );
            }

            y += 32.0;

            if expanded {
                for &child in group.children() {
                    let child_rect =
                        Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
                    let chit = child_rect.intersect(tree_rect);
                    let cresp = if chit.is_positive() {
                        ui.interact(
                            chit,
                            egui::Id::NULL.with(("ed_stk_child", child as usize)),
                            Sense::click(),
                        )
                    } else {
                        ui.interact(
                            Rect::NOTHING,
                            egui::Id::NULL.with(("ed_stk_child", child as usize)),
                            Sense::hover(),
                        )
                    };
                    let selected =
                        state.selected_sticker_nav == StickerTreeSelection::GroupChild(group, child);
                    if cresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if cresp.clicked() {
                        state.select_sticker_child(group, child);
                    }
                    let cbg = if selected {
                        let c = if cresp.hovered() {
                            Color32::from_rgb(0x45, 0x45, 0x48)
                        } else {
                            rgb(EditorPalette::TREE_ACTIVE_BG)
                        };
                        ui.painter().rect_filled(child_rect, CornerRadius::same(4), c);
                        c
                    } else if cresp.hovered() {
                        let c = Color32::from_rgb(0x2E, 0x2E, 0x32);
                        ui.painter().rect_filled(child_rect, CornerRadius::same(4), c);
                        c
                    } else {
                        panel_bg
                    };
                    let cfg = if selected {
                        rgb(EditorPalette::BRAND_CYAN)
                    } else {
                        rgb(EditorPalette::TEXT_SECONDARY)
                    };
                    let cweight = if selected {
                        CtWeight::Medium
                    } else {
                        CtWeight::Regular
                    };
                    let has_accent = child.category_accent_rgb().is_some();
                    let right_pad = if has_accent { 20.0 } else { 10.0 };
                    let cmax_w = (child_rect.width() - 8.0 - right_pad).max(24.0);
                    let cdisp = fit_label_ellipsis(
                        ui,
                        cleartype_text,
                        child.label(),
                        11.0,
                        cweight,
                        cfg,
                        cbg,
                        cmax_w,
                    );
                    let txt_w = cleartype_text.measure_width(ui, &cdisp, 11.0, cweight, cfg, cbg);
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(child_rect.min.x + 8.0, child_rect.center().y.round()),
                        &cdisp,
                        11.0,
                        cweight,
                        cfg,
                        cbg,
                    );
                    if let Some([r, g, b]) = child.category_accent_rgb() {
                        let badge_x = (child_rect.min.x + 8.0 + txt_w + 6.0)
                            .min(child_rect.max.x - 12.0);
                        let cy = child_rect.center().y.round();
                        if child == StickerTreeChild::StickersNew {
                            let nr = Rect::from_center_size(Pos2::new(badge_x + 4.0, cy), Vec2::new(16.0, 9.0));
                            ui.painter().rect_filled(nr, CornerRadius::same(2), Color32::from_rgb(r, g, b));
                            ui.painter().text(
                                nr.center(),
                                Align2::CENTER_CENTER,
                                "NEW",
                                FontId::new(6.0, FontFamily::Proportional),
                                Color32::from_rgb(0x0B, 0x18, 0x1A),
                            );
                        } else {
                            ui.painter().circle_filled(
                                Pos2::new(badge_x, cy),
                                3.2,
                                Color32::from_rgb(r, g, b),
                            );
                        }
                    }
                    y += 32.0;
                }
            }
        }

        if tree_max_scroll > 0.0 {
            let track_h = (tree_rect.height() - 16.0).max(20.0);
            let thumb_h = (track_h * (tree_rect.height() / tree_content_h)).max(20.0);
            let ratio = ui_state.sticker_tree_scroll_y / tree_max_scroll;
            let ty = tree_rect.min.y + 8.0 + (track_h - thumb_h) * ratio;
            let sb = Rect::from_min_size(Pos2::new(tree_rect.max.x - 4.0, ty), Vec2::new(2.5, thumb_h));
            ui.painter()
                .rect_filled(sb, CornerRadius::same(2), Color32::from_rgb(0x4C, 0x4C, 0x52));
        }
    });
}

/// Renders the active Panel 1 `Stickers` view corresponding to `state.selected_sticker_nav`.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_stickers_panel_content(
    ui: &mut egui::Ui,
    content_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    _editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    _uv: Rect,
    now: f64,
) {
    let section_label = match state.selected_sticker_nav {
        StickerTreeSelection::Shapes => "Stickers · Shapes".to_owned(),
        StickerTreeSelection::GroupChild(group, child) => {
            format!("{} · {}", group.label(), child.label())
        }
    };
    let preview_r = Rect::from_center_size(Pos2::new(content_rect.center().x, content_rect.center().y - 18.0), Vec2::splat(64.0));
    paint_sticker_card_artwork(ui.painter(), preview_r, StickerVisualMotif::PanahArrow, [0, 224, 232]);
    let add_r = Rect::from_center_size(Pos2::new(content_rect.center().x, content_rect.center().y + 30.0), Vec2::new(96.0, 24.0));
    let resp = ui.interact(add_r, egui::Id::NULL.with("ed_stk_quick_insert_btn"), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(content_rect.center().x, content_rect.center().y - 58.0),
        &section_label,
        12.0,
        CtWeight::SemiBold,
        rgb(EditorPalette::TEXT_SECONDARY),
        panel_bg,
    );
    cleartype_text.paint_center_w(
        ui,
        add_r.center(),
        "+ Add to track",
        11.0,
        CtWeight::Medium,
        rgb(EditorPalette::BRAND_CYAN),
        panel_bg,
    );
    if resp.clicked() {
        if let Some((png_path, w, h)) =
            ensure_sticker_png("stk_panah_neon_arrow", StickerVisualMotif::PanahArrow, [0, 224, 232])
        {
            insert_sticker_png_to_overlay_track(
                state,
                ui_state,
                png_path,
                "Panah Neon Arrow.png".to_owned(),
                3.0,
                w,
                h,
                "Panah Neon Arrow",
                now,
            );
        }
    }
}
