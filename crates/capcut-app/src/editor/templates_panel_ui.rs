//! CapCut 10.0 Panel 1 `Templates` tab (`MediaMainTab::Templates`):
//! Left navigation tree (`Yours`, `Templates` [23 categories]) and right-hand view dispatcher.

use capcut_core::editor::{
    EditorPalette, TemplateTreeChild, TemplateTreeGroup, TemplateTreeSelection,
};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense, Vec2,
};
use timeline::EditorWorkspaceState;

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::text_yours_ui::{fit_label_ellipsis, paint_panel_search_box};
use super::{paint_small_chevron, EditorIconTextures, EditorUiState};

/// Persistent ephemeral UI state for CapCut 10.0 Panel 1 `Templates` tab.
#[derive(Clone, Default)]
pub(super) struct TemplatesUiState {
    pub search_query: String,
}

/// Temp storage ID for `TemplatesUiState`.
pub(super) fn templates_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_templates_ui_state")
}

/// Renders CapCut 10.0 Panel 1 `Templates` left navigation tree (`Yours`, `Templates`).
pub(super) fn show_templates_left_tree(
    ui: &mut egui::Ui,
    tree_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
) {
    let mut tree_row_count: usize = 0;
    for &g in TemplateTreeGroup::ALL.iter() {
        tree_row_count += 1;
        if state.is_template_group_expanded(g) {
            tree_row_count += g.children().len();
        }
    }
    let tree_content_h = 15.0 + (tree_row_count as f32) * 32.0 + 8.0;
    let tree_max_scroll = (tree_content_h - tree_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| tree_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            ui_state.template_tree_scroll_y =
                (ui_state.template_tree_scroll_y - dy).clamp(0.0, tree_max_scroll);
        }
    } else {
        ui_state.template_tree_scroll_y =
            ui_state.template_tree_scroll_y.clamp(0.0, tree_max_scroll);
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(tree_rect), |ui| {
        ui.set_clip_rect(tree_rect);
        let mut y = (tree_rect.min.y + 15.0 - ui_state.template_tree_scroll_y).round();
        let row_x = (tree_rect.min.x + 8.0).round();
        let row_w = (tree_rect.width() - 16.0).max(40.0);

        for &group in TemplateTreeGroup::ALL.iter() {
            let expanded = state.is_template_group_expanded(group);
            let group_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
            let hit = group_rect.intersect(tree_rect);
            let resp = if hit.is_positive() {
                ui.interact(
                    hit,
                    egui::Id::NULL.with(("ed_tpl_grp", group as usize)),
                    Sense::click(),
                )
            } else {
                ui.interact(
                    Rect::NOTHING,
                    egui::Id::NULL.with(("ed_tpl_grp", group as usize)),
                    Sense::hover(),
                )
            };
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                state.click_template_group(group);
            }
            let group_bg = if resp.hovered() {
                Color32::from_rgb(0x45, 0x45, 0x48)
            } else {
                rgb(EditorPalette::TREE_GROUP_BG)
            };
            ui.painter()
                .rect_filled(group_rect, CornerRadius::same(4), group_bg);
            let is_group_active = state.is_template_group_active(group);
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
            let max_lbl_w = (group_rect.width() - 22.0).max(24.0);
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

            y += 32.0;

            if expanded && group == TemplateTreeGroup::Templates {
                for &child in group.children() {
                    let child_rect =
                        Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
                    let chit = child_rect.intersect(tree_rect);
                    let cresp = if chit.is_positive() {
                        ui.interact(
                            chit,
                            egui::Id::NULL.with(("ed_tpl_child", child as usize)),
                            Sense::click(),
                        )
                    } else {
                        ui.interact(
                            Rect::NOTHING,
                            egui::Id::NULL.with(("ed_tpl_child", child as usize)),
                            Sense::hover(),
                        )
                    };
                    let selected =
                        state.selected_template_nav == TemplateTreeSelection::Category(child);
                    if cresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if cresp.clicked() {
                        state.select_template_child(child);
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
                    let has_tag = child.badge_tag().is_some();
                    let right_pad = if has_tag { 22.0 } else { 10.0 };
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
                    if cdisp != child.label() {
                        cresp.on_hover_text(child.label());
                    }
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
                    if child.badge_tag().is_some() {
                        let [r, g, b] = child.category_accent_rgb().unwrap_or([0xFF, 0xCA, 0x3A]);
                        let badge_x = (child_rect.min.x + 8.0 + txt_w + 10.0)
                            .min(child_rect.max.x - 10.0);
                        let cy = child_rect.center().y.round();
                        if child == TemplateTreeChild::Spark {
                            ui.painter().text(
                                Pos2::new(badge_x, cy),
                                Align2::CENTER_CENTER,
                                "✦",
                                FontId::new(10.0, FontFamily::Proportional),
                                Color32::from_rgb(r, g, b),
                            );
                        } else {
                            ui.painter().circle_filled(
                                Pos2::new(badge_x, cy),
                                3.8,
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
            let ratio = ui_state.template_tree_scroll_y / tree_max_scroll;
            let ty = tree_rect.min.y + 8.0 + (track_h - thumb_h) * ratio;
            let sb = Rect::from_min_size(
                Pos2::new(tree_rect.max.x - 4.0, ty),
                Vec2::new(3.0, thumb_h),
            );
            ui.painter()
                .rect_filled(sb, CornerRadius::same(2), Color32::from_rgb(0x4C, 0x4C, 0x52));
        }
    });
}

/// Top-level content dispatcher for CapCut 10.0 Panel 1 `Templates` tab.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_templates_panel_content(
    ui: &mut egui::Ui,
    content_rect: Rect,
    state: &mut EditorWorkspaceState,
    _ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    _now: f64,
) {
    let id = templates_ui_state_id();
    let mut tpl_ui = ui
        .ctx()
        .data(|d| d.get_temp::<TemplatesUiState>(id))
        .unwrap_or_default();

    let selection = state.selected_template_nav;
    let body = content_rect.shrink2(Vec2::new(14.0, 12.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
        ui.set_clip_rect(content_rect);
        match selection {
            TemplateTreeSelection::Yours => {
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(body.min.x, body.min.y + 12.0),
                    "Yours",
                    12.0,
                    CtWeight::Medium,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    panel_bg,
                );
            }
            TemplateTreeSelection::Category(child) => {
                let search_r = Rect::from_min_size(body.min, Vec2::new(body.width(), 28.0));
                paint_panel_search_box(
                    ui,
                    search_r,
                    &mut tpl_ui.search_query,
                    "Search for templates",
                    editor_icons.media_bar_search.id(),
                    cleartype_text,
                    uv,
                    "ed_tpl_cat_search",
                );
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(body.min.x, search_r.max.y + 18.0),
                    child.label(),
                    12.0,
                    CtWeight::Medium,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    panel_bg,
                );
            }
        }
    });

    ui.ctx().data_mut(|d| d.insert_temp(id, tpl_ui));
}
