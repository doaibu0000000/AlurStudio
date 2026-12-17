//! CapCut 10.0 Panel 1 `Transitions` tab (`MediaMainTab::Transitions`):
//! Left navigation tree (`Favorites`, `Transitions` [18 categories]) and right-hand view dispatcher.

use capcut_core::editor::{EditorPalette, TransitionTreeChild, TransitionTreeGroup, TransitionTreeSelection};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense,
    Stroke, StrokeKind, Vec2,
};
use timeline::{
    EditorWorkspaceState, TRANSITION_CATALOG, TransitionItemSpec, TransitionShaderKind,
    filter_transitions_catalog, find_transition_preset,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::media_import;
use super::text_yours_ui::{
    fit_label_ellipsis, paint_catalog_card_overlay_controls,
    paint_commercial_filter_button_with_flag, paint_commercial_filter_popup,
    paint_favorites_empty_with_cta, paint_panel_search_box, update_grid_scroll,
};
use super::{paint_small_chevron, EditorIconTextures, EditorUiState};

/// Persistent ephemeral UI state for CapCut 10.0 Panel 1 `Transitions` tab.
#[derive(Clone, Default)]
pub(super) struct TransitionsUiState {
    pub search_query: String,
    pub fav_commercial_only: bool,
    pub fav_filter_open: bool,
    pub fav_scroll_y: f32,
    pub cat_commercial_only: bool,
    pub cat_filter_open: bool,
    pub cat_scroll_y: f32,
    pub selected_preview_id: Option<String>,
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
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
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
                show_transitions_favorites_view(
                    ui,
                    body,
                    state,
                    ui_state,
                    &mut tr_ui,
                    editor_icons,
                    cleartype_text,
                    panel_bg,
                    uv,
                    now,
                );
            }
            TransitionTreeSelection::Category(child) => {
                show_transitions_category_browser(
                    ui,
                    body,
                    content_rect.max.y - 8.0,
                    child,
                    state,
                    ui_state,
                    &mut tr_ui,
                    editor_icons,
                    cleartype_text,
                    panel_bg,
                    uv,
                    now,
                );
            }
        }
    });

    ui.ctx().data_mut(|d| d.insert_temp(id, tr_ui));
}

#[allow(clippy::too_many_arguments)]
fn show_transitions_category_browser(
    ui: &mut egui::Ui,
    body: Rect,
    bottom_y: f32,
    child: TransitionTreeChild,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    tr_ui: &mut TransitionsUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    let search_r = Rect::from_min_size(body.min, Vec2::new(body.width(), 28.0));
    paint_panel_search_box(
        ui,
        search_r,
        &mut tr_ui.search_query,
        "People are searching pull in",
        editor_icons.media_bar_search.id(),
        cleartype_text,
        uv,
        "ed_tr_cat_search",
    );

    let q = tr_ui.search_query.trim().to_owned();
    let category_filter = if q.is_empty() { Some(child) } else { None };
    let items = filter_transitions_catalog(category_filter, &q, tr_ui.cat_commercial_only);

    let header_top = search_r.max.y + 8.0;
    let heading_y = header_top + 12.0;
    let heading_txt = if q.is_empty() {
        child.label().to_owned()
    } else {
        format!("Search \"{q}\" ({})", items.len())
    };
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(body.min.x, heading_y),
        &heading_txt,
        12.0,
        CtWeight::Medium,
        rgb(EditorPalette::TEXT_PRIMARY),
        panel_bg,
    );

    let flt_r = paint_commercial_filter_button_with_flag(
        ui,
        body.max.x,
        header_top,
        tr_ui.cat_commercial_only,
        &mut tr_ui.cat_filter_open,
        "ed_tr_cat_flt_btn",
    );
    if tr_ui.cat_filter_open {
        paint_commercial_filter_popup(
            ui.ctx(),
            flt_r,
            &mut tr_ui.cat_commercial_only,
            &mut tr_ui.cat_filter_open,
            cleartype_text,
            "ed_tr_cat_flt_pop",
        );
    }

    let grid_r = Rect::from_min_max(
        Pos2::new(body.min.x, header_top + 30.0),
        Pos2::new(body.max.x, bottom_y),
    );
    if !grid_r.is_positive() {
        return;
    }

    if items.is_empty() {
        let reset_r = Rect::from_center_size(grid_r.center(), Vec2::new(236.0, 26.0));
        let rresp = ui.interact(
            reset_r,
            egui::Id::NULL.with(("ed_tr_cat_empty_reset", child as usize)),
            Sense::click(),
        );
        if rresp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        cleartype_text.paint_center_w(
            ui,
            reset_r.center(),
            "No matching transitions. Clear search/filter",
            11.0,
            CtWeight::Regular,
            if rresp.hovered() {
                rgb(EditorPalette::BRAND_CYAN_HOVER)
            } else {
                rgb(EditorPalette::BRAND_CYAN)
            },
            panel_bg,
        );
        if rresp.clicked() {
            tr_ui.search_query.clear();
            tr_ui.cat_commercial_only = false;
            tr_ui.cat_scroll_y = 0.0;
        }
    } else if let Some(clicked_id) = paint_transition_card_grid(
        ui,
        grid_r,
        &items,
        state,
        ui_state,
        editor_icons,
        cleartype_text,
        panel_bg,
        uv,
        now,
        &mut tr_ui.cat_scroll_y,
        tr_ui.selected_preview_id.as_deref(),
        "ed_tr_cat_grid",
    ) {
        tr_ui.selected_preview_id = Some(clicked_id);
    }
}

#[allow(clippy::too_many_arguments)]
fn show_transitions_favorites_view(
    ui: &mut egui::Ui,
    body: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    tr_ui: &mut TransitionsUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    let flt_r = paint_commercial_filter_button_with_flag(
        ui,
        body.max.x,
        body.min.y,
        tr_ui.fav_commercial_only,
        &mut tr_ui.fav_filter_open,
        "ed_tr_fav_flt_btn",
    );
    if tr_ui.fav_filter_open {
        paint_commercial_filter_popup(
            ui.ctx(),
            flt_r,
            &mut tr_ui.fav_commercial_only,
            &mut tr_ui.fav_filter_open,
            cleartype_text,
            "ed_tr_fav_flt_pop",
        );
    }

    let fav_items: Vec<&'static TransitionItemSpec> = TRANSITION_CATALOG
        .iter()
        .filter(|spec| {
            state.is_transition_favorite(spec.id)
                && (!tr_ui.fav_commercial_only || spec.commercial_free)
        })
        .collect();

    if fav_items.is_empty() {
        if paint_favorites_empty_with_cta(
            ui,
            body,
            cleartype_text,
            panel_bg,
            "View transitions",
            "ed_tr_fav_cta",
        ) {
            state.select_transition_child(TransitionTreeChild::Trending);
        }
    } else {
        let list_r = Rect::from_min_max(Pos2::new(body.min.x, body.min.y + 30.0), body.max);
        if list_r.is_positive() {
            if let Some(clicked_id) = paint_transition_card_grid(
                ui,
                list_r,
                &fav_items,
                state,
                ui_state,
                editor_icons,
                cleartype_text,
                panel_bg,
                uv,
                now,
                &mut tr_ui.fav_scroll_y,
                tr_ui.selected_preview_id.as_deref(),
                "ed_tr_fav_grid",
            ) {
                tr_ui.selected_preview_id = Some(clicked_id);
            }
        }
    }
}

/// Shared 3-column CapCut `Transitions` thumbnail grid with cut artwork, title row,
/// `Pro` diamond badge, `☆/★` favorite star, and `[⬇]` / cyan `[+]` apply trigger.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_transition_card_grid(
    ui: &mut egui::Ui,
    body_r: Rect,
    items: &[&'static TransitionItemSpec],
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
    scroll_y: &mut f32,
    selected_id: Option<&str>,
    id_salt: &'static str,
) -> Option<String> {
    let gap = 10.0_f32;
    let title_h = 20.0_f32;
    let cols = 3usize;
    let card_w = (((body_r.width() - gap * ((cols - 1) as f32)) / (cols as f32)).floor())
        .clamp(68.0, 96.0);
    let row_pitch = card_w + title_h + 6.0;
    let rows = items.len().div_ceil(cols);
    let total_h = (rows as f32) * row_pitch + 4.0;
    update_grid_scroll(ui, body_r, total_h, scroll_y);

    let mut preview_clicked: Option<String> = None;
    let mut toggle_fav: Option<&'static TransitionItemSpec> = None;
    let mut apply_spec: Option<&'static TransitionItemSpec> = None;

    ui.scope_builder(egui::UiBuilder::new().max_rect(body_r), |ui| {
        ui.set_clip_rect(body_r);
        let grid_top = (body_r.min.y - *scroll_y).round();

        for (idx, &spec) in items.iter().enumerate() {
            let col = idx % cols;
            let row = idx / cols;
            let thumb_r = Rect::from_min_size(
                Pos2::new(
                    (body_r.min.x + (col as f32) * (card_w + gap)).round(),
                    (grid_top + (row as f32) * row_pitch).round(),
                ),
                Vec2::splat(card_w),
            );
            let title_r = Rect::from_min_size(
                Pos2::new(thumb_r.min.x, thumb_r.max.y + 3.0),
                Vec2::new(card_w, 16.0),
            );
            let act_r = Rect::from_min_size(
                Pos2::new((thumb_r.max.x - 22.0).round(), (thumb_r.max.y - 22.0).round()),
                Vec2::splat(18.0),
            );
            let star_r = Rect::from_min_size(
                Pos2::new((thumb_r.max.x - 22.0).round(), (thumb_r.min.y + 4.0).round()),
                Vec2::splat(18.0),
            );

            let card_resp = ui.interact(
                thumb_r.intersect(body_r),
                egui::Id::NULL.with((id_salt, "card", idx)),
                Sense::click(),
            );
            let act_resp = ui.interact(
                act_r.intersect(body_r),
                egui::Id::NULL.with((id_salt, "act", idx)),
                Sense::click(),
            );
            let star_resp = ui.interact(
                star_r.intersect(body_r),
                egui::Id::NULL.with((id_salt, "star", idx)),
                Sense::click(),
            );

            let hovered = card_resp.hovered() || act_resp.hovered() || star_resp.hovered();
            if hovered {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let is_selected = selected_id == Some(spec.id);
            paint_transition_thumbnail(ui.painter(), thumb_r, spec);

            if hovered || is_selected {
                ui.painter().rect_stroke(
                    thumb_r,
                    CornerRadius::same(8),
                    Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN)),
                    StrokeKind::Inside,
                );
            }

            paint_catalog_card_overlay_controls(
                ui.painter(),
                thumb_r,
                star_r,
                act_r,
                editor_icons,
                uv,
                spec.pro,
                true,
                state.is_transition_favorite(spec.id),
                state.is_transition_downloaded(spec.id),
                hovered,
                is_selected,
                act_resp.hovered(),
            );

            let title_fg = if is_selected {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                rgb(EditorPalette::TEXT_SECONDARY)
            };
            let title_disp = fit_label_ellipsis(
                ui,
                cleartype_text,
                spec.title,
                10.5,
                CtWeight::Regular,
                title_fg,
                panel_bg,
                card_w,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(title_r.min.x, title_r.center().y.round()),
                &title_disp,
                10.5,
                CtWeight::Regular,
                title_fg,
                panel_bg,
            );

            if star_resp.clicked() {
                toggle_fav = Some(spec);
            } else if act_resp.clicked() || card_resp.double_clicked() {
                apply_spec = Some(spec);
            } else if card_resp.clicked() {
                state.mark_transition_downloaded(spec.id);
                preview_clicked = Some(spec.id.to_owned());
            }
        }
    });

    if let Some(spec) = toggle_fav {
        state.toggle_favorite_transition(spec.id);
    } else if let Some(spec) = apply_spec {
        let playhead = state.timeline_playhead_secs;
        let saved = media_import::local_time_hms();
        if state
            .apply_transition_to_timeline(spec.id, playhead, saved)
            .is_some()
        {
            ui_state.show_toast(format!("Applied transition: {}", spec.title), now);
        } else {
            ui_state.show_toast("Add video clips to apply transition", now);
        }
        preview_clicked = Some(spec.id.to_owned());
    }

    preview_clicked
}

/// Paints stylized procedural thumbnail artwork matching CapCut 10.0 `TransitionShaderKind`.
fn paint_transition_thumbnail(painter: &egui::Painter, rect: Rect, spec: &TransitionItemSpec) {
    let [br, bg_c, bb] = spec.bg_rgb;
    let [ar, ag, ab] = spec.accent_rgb;
    let base = Color32::from_rgb(br, bg_c, bb);
    let accent = Color32::from_rgb(ar, ag, ab);
    painter.rect_filled(rect, CornerRadius::same(8), base);

    let c = rect.center();
    let w = rect.width();
    let h = rect.height();
    let r = w * 0.24;

    match spec.shader {
        TransitionShaderKind::CardSpin | TransitionShaderKind::PolaroidTilt | TransitionShaderKind::ZipFlip => {
            let inner = rect.shrink2(Vec2::new(w * 0.16, h * 0.14));
            painter.rect_filled(inner, CornerRadius::same(4), accent);
            painter.rect_stroke(
                inner.translate(Vec2::new(3.0, -3.0)),
                CornerRadius::same(4),
                Stroke::new(1.2, Color32::WHITE),
                StrokeKind::Inside,
            );
        }
        TransitionShaderKind::InterlaceFade | TransitionShaderKind::CrossMix => {
            for row in [-0.25, -0.05, 0.15] {
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(c.x, c.y + h * row), Vec2::new(w * 0.78, 5.0)),
                    CornerRadius::same(2),
                    Color32::from_rgba_unmultiplied(ar, ag, ab, 170),
                );
            }
        }
        TransitionShaderKind::PullIn | TransitionShaderKind::CameraZoom => {
            painter.circle_stroke(c, r * 1.15, Stroke::new(1.5, accent));
            painter.circle_stroke(c, r * 0.72, Stroke::new(1.3, Color32::WHITE));
            painter.circle_filled(c, r * 0.30, accent);
        }
        TransitionShaderKind::SplitSlide | TransitionShaderKind::GrayoutSwipe | TransitionShaderKind::SlashWipe => {
            painter.rect_filled(
                Rect::from_min_max(rect.min, Pos2::new(c.x, rect.max.y)),
                CornerRadius {
                    nw: 8,
                    sw: 8,
                    ne: 0,
                    se: 0,
                },
                Color32::from_rgba_unmultiplied(ar, ag, ab, 170),
            );
            painter.line_segment(
                [Pos2::new(c.x, rect.min.y + 4.0), Pos2::new(c.x, rect.max.y - 4.0)],
                Stroke::new(1.6, Color32::WHITE),
            );
        }
        TransitionShaderKind::LightFlash | TransitionShaderKind::ShadowOut => {
            painter.circle_filled(
                c,
                r * 1.25,
                Color32::from_rgba_unmultiplied(ar, ag, ab, 110),
            );
            painter.circle_filled(c, r * 0.55, accent);
        }
        TransitionShaderKind::Tunnel3d | TransitionShaderKind::SwirlWarp => {
            for k in 1..=3 {
                let rad = r * (0.45 * k as f32);
                painter.circle_stroke(c, rad, Stroke::new(1.3, accent));
            }
        }
        TransitionShaderKind::BlurMorph => {
            painter.circle_filled(c, r * 1.15, Color32::from_rgba_unmultiplied(ar, ag, ab, 85));
            painter.circle_filled(
                Pos2::new(c.x + 5.0, c.y - 3.0),
                r * 0.75,
                Color32::from_rgba_unmultiplied(255, 255, 255, 95),
            );
        }
        TransitionShaderKind::GlitchWeave => {
            for (dy, dx, col) in [
                (-0.20, -4.0, Color32::from_rgb(0, 224, 240)),
                (0.0, 5.0, Color32::from_rgb(246, 78, 138)),
                (0.20, -2.0, accent),
            ] {
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(c.x + dx, c.y + h * dy), Vec2::new(w * 0.65, 5.0)),
                    CornerRadius::same(2),
                    col,
                );
            }
        }
        TransitionShaderKind::RadialMask => {
            painter.circle_filled(c, r * 1.05, Color32::from_rgb(28, 30, 38));
            painter.circle_filled(c, r * 0.78, accent);
        }
    }

    // Bottom vignette for action controls + subtle center transition bowtie glyph.
    painter.rect_filled(
        Rect::from_min_max(Pos2::new(rect.min.x, rect.max.y - 24.0), rect.max),
        CornerRadius {
            nw: 0,
            ne: 0,
            sw: 8,
            se: 8,
        },
        Color32::from_rgba_unmultiplied(10, 10, 14, 72),
    );
}

/// Paints the CapCut 10.0 Timeline cut-boundary transition badge (`14x14` dark rounded box
/// with cyan border + inward bow-tie triangles) at the left edge of a clip segment.
pub(super) fn paint_timeline_transition_bowtie(painter: &egui::Painter, center: Pos2) {
    let badge = Rect::from_center_size(center, Vec2::splat(14.0));
    painter.rect_filled(badge, CornerRadius::same(3), Color32::from_rgb(0x1C, 0x20, 0x24));
    painter.rect_stroke(
        badge,
        CornerRadius::same(3),
        Stroke::new(1.1, rgb(EditorPalette::BRAND_CYAN)),
        StrokeKind::Inside,
    );
    let left_tri = vec![
        Pos2::new(center.x - 4.0, center.y - 3.5),
        Pos2::new(center.x - 4.0, center.y + 3.5),
        Pos2::new(center.x - 0.5, center.y),
    ];
    let right_tri = vec![
        Pos2::new(center.x + 4.0, center.y - 3.5),
        Pos2::new(center.x + 4.0, center.y + 3.5),
        Pos2::new(center.x + 0.5, center.y),
    ];
    painter.add(egui::Shape::convex_polygon(
        left_tri,
        Color32::WHITE,
        Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        right_tri,
        Color32::WHITE,
        Stroke::NONE,
    ));
}

/// Renders animated CapCut 10.0 cut transition overlays and status badge in the Player
/// viewport whenever `playhead_secs` falls inside a clip's active `in_transition` window.
pub(super) fn paint_player_active_transition_overlay(
    ui: &egui::Ui,
    canvas_painter: &egui::Painter,
    base_rect: Rect,
    playhead_secs: f64,
    state: &EditorWorkspaceState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    if !base_rect.is_positive() {
        return;
    }
    let mut active: Option<(String, TransitionShaderKind, [u8; 3], f32)> = None;
    for (clip, _asset) in state.active_visible_video_clips_at(playhead_secs) {
        if let Some((tr, progress)) = clip.transition_progress_at(playhead_secs) {
            let spec = find_transition_preset(&tr.preset_id);
            let shader = spec.map_or(TransitionShaderKind::CrossMix, |s| s.shader);
            let accent = spec.map_or([0, 212, 224], |s| s.accent_rgb);
            active = Some((tr.title.clone(), shader, accent, progress));
        }
    }
    let Some((title, shader, [ar, ag, ab], progress)) = active else {
        return;
    };

    let ease = 1.0 - (progress * 2.0 - 1.0).abs(); // peaks at mid-cut t = 0.5
    let alpha = (ease * 130.0).round() as u8;
    let w = base_rect.width();
    let h = base_rect.height();

    match shader {
        TransitionShaderKind::LightFlash | TransitionShaderKind::ShadowOut => {
            canvas_painter.rect_filled(
                base_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(ar, ag, ab, alpha),
            );
        }
        TransitionShaderKind::SplitSlide
        | TransitionShaderKind::GrayoutSwipe
        | TransitionShaderKind::SlashWipe => {
            let wipe_x = base_rect.min.x + w * progress;
            let bar_r = Rect::from_min_max(
                Pos2::new((wipe_x - 14.0).max(base_rect.min.x), base_rect.min.y),
                Pos2::new((wipe_x + 14.0).min(base_rect.max.x), base_rect.max.y),
            );
            canvas_painter.rect_filled(
                bar_r,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(ar, ag, ab, alpha.max(60)),
            );
            canvas_painter.line_segment(
                [Pos2::new(wipe_x, base_rect.min.y), Pos2::new(wipe_x, base_rect.max.y)],
                Stroke::new(2.0, Color32::WHITE),
            );
        }
        TransitionShaderKind::GlitchWeave => {
            for k in 0..4 {
                let fy = base_rect.min.y + h * (0.18 + k as f32 * 0.20);
                let col = if k % 2 == 0 {
                    Color32::from_rgba_unmultiplied(0, 224, 240, alpha.max(64))
                } else {
                    Color32::from_rgba_unmultiplied(246, 78, 138, alpha.max(64))
                };
                canvas_painter.rect_filled(
                    Rect::from_min_size(Pos2::new(base_rect.min.x, fy), Vec2::new(w, 8.0 * ease + 2.0)),
                    CornerRadius::ZERO,
                    col,
                );
            }
        }
        TransitionShaderKind::RadialMask => {
            let rad = (w.min(h) * 0.48) * (1.0 - progress).max(0.08);
            canvas_painter.circle_stroke(
                base_rect.center(),
                rad,
                Stroke::new(3.0, Color32::from_rgba_unmultiplied(ar, ag, ab, 190)),
            );
        }
        _ => {
            canvas_painter.rect_filled(
                base_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(ar, ag, ab, (alpha / 2).max(20)),
            );
            canvas_painter.rect_stroke(
                base_rect.shrink(3.0 * ease + 1.0),
                CornerRadius::same(2),
                Stroke::new(1.8, Color32::from_rgba_unmultiplied(ar, ag, ab, 165)),
                StrokeKind::Inside,
            );
        }
    }

    let badge = format!("TR: {} {}%", title, (progress * 100.0).round() as i32);
    let pill_bg = Color32::from_rgba_unmultiplied(16, 20, 26, 215);
    let fg = rgb(EditorPalette::BRAND_CYAN);
    let tw = cleartype_text.measure_width(ui, &badge, 10.0, CtWeight::Medium, fg, pill_bg);
    let badge_r = Rect::from_min_size(
        Pos2::new(base_rect.min.x + 8.0, (base_rect.max.y - 26.0).max(base_rect.min.y + 8.0)),
        Vec2::new((tw + 14.0).min(base_rect.width() - 16.0).max(40.0), 18.0),
    );
    canvas_painter.rect_filled(badge_r, CornerRadius::same(4), pill_bg);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(badge_r.min.x + 7.0, badge_r.center().y.round()),
        &badge,
        10.0,
        CtWeight::Medium,
        fg,
        pill_bg,
    );
}
