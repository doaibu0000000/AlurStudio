//! CapCut 10.0 Panel 1 `Transitions` tab (`MediaMainTab::Transitions`):
//! Left navigation tree (`Favorites`, `Transitions` [18 categories]) and right-hand view dispatcher.

use capcut_core::editor::{EditorPalette, TransitionTreeChild, TransitionTreeGroup, TransitionTreeSelection};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense, Vec2,
};
use timeline::EditorWorkspaceState;

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::text_yours_ui::{fit_label_ellipsis, paint_panel_search_box};
use super::{paint_small_chevron, EditorIconTextures, EditorUiState};

/// Persistent ephemeral UI state for CapCut 10.0 Panel 1 `Transitions` tab.
#[derive(Clone, Default)]
pub(super) struct TransitionsUiState {
    pub search_query: String,
}

/// Temp storage ID for `TransitionsUiState` (used by editor & deterministic UI tests).
pub(super) fn transitions_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_transitions_ui_state")
}

/// Renders CapCut 10.0 Panel 1 `Transitions` left navigation tree (`Favorites`, `Transitions`).
pub(super) fn show_transitions_left_tree(
    ui: &mut egui::Ui,
    tree_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
) {
    let mut tree_row_count: usize = 0;
    for &g in TransitionTreeGroup::ALL {
        tree_row_count += 1;
        if state.is_transition_group_expanded(g) {
            tree_row_count += g.children().len();
        }
    }
    let tree_content_h = 15.0 + (tree_row_count as f32) * 32.0 + 8.0;
    let tree_max_scroll = (tree_content_h - tree_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| tree_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            ui_state.transition_tree_scroll_y =
                (ui_state.transition_tree_scroll_y - dy).clamp(0.0, tree_max_scroll);
        }
    } else {
        ui_state.transition_tree_scroll_y =
            ui_state.transition_tree_scroll_y.clamp(0.0, tree_max_scroll);
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(tree_rect), |ui| {
        ui.set_clip_rect(tree_rect);
        let mut y = (tree_rect.min.y + 15.0 - ui_state.transition_tree_scroll_y).round();
        let row_x = (tree_rect.min.x + 8.0).round();
        let row_w = (tree_rect.width() - 16.0).max(40.0);

        for &group in TransitionTreeGroup::ALL {
            let expanded = state.is_transition_group_expanded(group);
            let group_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
            let hit = group_rect.intersect(tree_rect);
            let resp = if hit.is_positive() {
                ui.interact(
                    hit,
                    egui::Id::NULL.with(("ed_tr_grp", group as usize)),
                    Sense::click(),
                )
            } else {
                ui.interact(
                    Rect::NOTHING,
                    egui::Id::NULL.with(("ed_tr_grp", group as usize)),
                    Sense::hover(),
                )
            };
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                state.click_transition_group(group);
            }
            let group_bg = if resp.hovered() {
                Color32::from_rgb(0x45, 0x45, 0x48)
            } else {
                rgb(EditorPalette::TREE_GROUP_BG)
            };
            ui.painter()
                .rect_filled(group_rect, CornerRadius::same(4), group_bg);
            let is_group_active = state.is_transition_group_active(group);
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
                            egui::Id::NULL.with(("ed_tr_child", child as usize)),
                            Sense::click(),
                        )
                    } else {
                        ui.interact(
                            Rect::NOTHING,
                            egui::Id::NULL.with(("ed_tr_child", child as usize)),
                            Sense::hover(),
                        )
                    };
                    let selected = state.selected_transition_nav
                        == TransitionTreeSelection::Category(child);
                    if cresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if cresp.clicked() {
                        state.select_transition_child(child);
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
                        if child == TransitionTreeChild::New {
                            let nr = Rect::from_center_size(
                                Pos2::new(badge_x + 4.0, cy),
                                Vec2::new(16.0, 9.0),
                            );
                            ui.painter().rect_filled(
                                nr,
                                CornerRadius::same(2),
                                Color32::from_rgb(r, g, b),
                            );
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
            let ratio = ui_state.transition_tree_scroll_y / tree_max_scroll;
            let ty = tree_rect.min.y + 8.0 + (track_h - thumb_h) * ratio;
            let sb = Rect::from_min_size(
                Pos2::new(tree_rect.max.x - 4.0, ty),
                Vec2::new(2.5, thumb_h),
            );
            ui.painter()
                .rect_filled(sb, CornerRadius::same(2), Color32::from_rgb(0x4C, 0x4C, 0x52));
        }
    });
}

/// Top-level content dispatcher for CapCut 10.0 Panel 1 `Transitions` tab.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_transitions_panel_content(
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
    let id = transitions_ui_state_id();
    let mut tr_ui = ui
        .ctx()
        .data(|d| d.get_temp::<TransitionsUiState>(id))
        .unwrap_or_default();

    let selection = state.selected_transition_nav;
    let body = content_rect.shrink2(Vec2::new(14.0, 12.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
        ui.set_clip_rect(content_rect);
        match selection {
            TransitionTreeSelection::Favorites => {
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(body.min.x, body.min.y + 12.0),
                    "Favorites",
                    12.0,
                    CtWeight::Medium,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    panel_bg,
                );
            }
            TransitionTreeSelection::Category(child) => {
                let search_r = Rect::from_min_size(body.min, Vec2::new(body.width(), 28.0));
                paint_panel_search_box(
                    ui,
                    search_r,
                    &mut tr_ui.search_query,
                    "People are searching pull in",
                    editor_icons.media_bar_search.id(),
                    cleartype_text,
                    uv,
                    "ed_tr_search_box",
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

    ui.ctx().data_mut(|d| d.insert_temp(id, tr_ui));
}
