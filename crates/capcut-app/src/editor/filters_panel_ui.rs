//! CapCut 10.0 Panel 1 `Filters` tab (`MediaMainTab::Filters`):
//! Left navigation tree (`Favorites`, `Filters` [32 categories]) and right-hand view dispatcher.

use capcut_core::editor::{
    EditorPalette, FilterCategoryAccent, FilterPanelMetrics, FilterTreeChild, FilterTreeGroup,
    FilterTreeSelection,
};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use timeline::{
    EditorWorkspaceState, FilterColorGradeKind, FilterItemSpec, all_filter_presets,
    filter_filters_catalog, find_filter_preset,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::filter_thumbs::paint_filter_raster_thumbnail;
use super::media_import;
use super::text_yours_ui::{
    fit_label_ellipsis, fit_label_middle_ellipsis, paint_catalog_card_overlay_controls_styled,
    paint_commercial_filter_button_with_flag, paint_commercial_filter_popup,
    paint_empty_search_reset_cta, paint_favorites_empty_with_cta, paint_left_tree_scrollbar,
    paint_panel_search_box, paint_vertical_scroll_fade, update_grid_scroll,
    update_left_tree_scroll, CatalogProBadgeStyle,
};
use super::{paint_small_chevron, EditorIconTextures, EditorUiState};

/// Persistent ephemeral UI state for CapCut 10.0 Panel 1 `Filters` tab.
#[derive(Clone, Default)]
pub(super) struct FiltersUiState {
    pub search_query: String,
    pub cat_scroll_y: f32,
    pub cat_commercial_only: bool,
    pub cat_filter_open: bool,
    pub fav_scroll_y: f32,
    pub fav_commercial_only: bool,
    pub fav_filter_open: bool,
    pub selected_preview_id: Option<String>,
    pub last_synced_clip_id: Option<u64>,
    pub last_synced_preset_id: Option<String>,
}

/// Temp storage ID for `FiltersUiState` (used by editor & deterministic UI tests).
pub(super) fn filters_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_filters_ui_state")
}

/// Clipped left-tree row hit-test helper shared between group and child entries.
fn interact_clipped_tree_row(
    ui: &mut egui::Ui,
    row_rect: Rect,
    clip_rect: Rect,
    id: egui::Id,
) -> egui::Response {
    let hit = row_rect.intersect(clip_rect);
    let resp = if hit.is_positive() {
        ui.interact(hit, id, Sense::click())
    } else {
        ui.interact(Rect::NOTHING, id, Sense::hover())
    };
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    resp
}

/// Renders CapCut 10.0 Panel 1 `Filters` left navigation tree (`Favorites`, `Filters`).
pub(super) fn show_filters_left_tree(
    ui: &mut egui::Ui,
    tree_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
) {
    let mut tree_row_count: usize = 0;
    for &g in FilterTreeGroup::ALL {
        tree_row_count += 1;
        if state.is_filter_group_expanded(g) {
            tree_row_count += g.children().len();
        }
    }
    let (tree_content_h, tree_max_scroll) = update_left_tree_scroll(
        ui,
        tree_rect,
        tree_row_count,
        &mut ui_state.filter_tree_scroll_y,
    );

    ui.scope_builder(egui::UiBuilder::new().max_rect(tree_rect), |ui| {
        ui.set_clip_rect(tree_rect);
        let mut y = (tree_rect.min.y + FilterPanelMetrics::TREE_TOP_PADDING
            - ui_state.filter_tree_scroll_y)
            .round();
        let row_x = (tree_rect.min.x + 8.0).round();
        let row_w = (tree_rect.width() - 16.0).max(40.0);

        for &group in FilterTreeGroup::ALL {
            let expanded = state.is_filter_group_expanded(group);
            let group_rect = Rect::from_min_size(
                Pos2::new(row_x, y),
                Vec2::new(row_w, FilterPanelMetrics::TREE_ROW_HEIGHT),
            );
            let resp = interact_clipped_tree_row(
                ui,
                group_rect,
                tree_rect,
                egui::Id::NULL.with(("ed_flt_grp", group as usize)),
            );
            if resp.clicked() {
                state.click_filter_group(group);
            }
            let group_bg = if resp.hovered() {
                Color32::from_rgb(0x45, 0x45, 0x48)
            } else {
                rgb(EditorPalette::TREE_GROUP_BG)
            };
            ui.painter()
                .rect_filled(group_rect, CornerRadius::same(4), group_bg);
            let is_group_active = state.is_filter_group_active(group);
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
                FilterPanelMetrics::TREE_FONT_SIZE,
                weight,
                text_fg,
                group_bg,
                max_lbl_w,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(group_rect.min.x + 8.0, group_rect.center().y.round()),
                &disp_lbl,
                FilterPanelMetrics::TREE_FONT_SIZE,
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

            y += FilterPanelMetrics::TREE_ROW_PITCH;

            if expanded {
                for &child in group.children() {
                    let child_rect = Rect::from_min_size(
                        Pos2::new(row_x, y),
                        Vec2::new(row_w, FilterPanelMetrics::TREE_ROW_HEIGHT),
                    );
                    let cresp = interact_clipped_tree_row(
                        ui,
                        child_rect,
                        tree_rect,
                        egui::Id::NULL.with(("ed_flt_child", child as usize)),
                    );
                    let selected =
                        state.selected_filter_nav == FilterTreeSelection::Category(child);
                    if cresp.clicked() {
                        state.select_filter_child(child);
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
                        rgb(EditorPalette::TEXT_PRIMARY)
                    };
                    let cweight = if selected {
                        CtWeight::Medium
                    } else {
                        CtWeight::Regular
                    };
                    let accent = child.category_accent();
                    let has_accent = !matches!(accent, FilterCategoryAccent::None);
                    let right_pad = if has_accent { 20.0 } else { 10.0 };
                    let cmax_w = (child_rect.width() - 8.0 - right_pad).max(24.0);
                    let cdisp = fit_label_ellipsis(
                        ui,
                        cleartype_text,
                        child.label(),
                        FilterPanelMetrics::TREE_FONT_SIZE,
                        cweight,
                        cfg,
                        cbg,
                        cmax_w,
                    );
                    let txt_w = cleartype_text.measure_width(
                        ui,
                        &cdisp,
                        FilterPanelMetrics::TREE_FONT_SIZE,
                        cweight,
                        cfg,
                        cbg,
                    );
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(child_rect.min.x + 8.0, child_rect.center().y.round()),
                        &cdisp,
                        FilterPanelMetrics::TREE_FONT_SIZE,
                        cweight,
                        cfg,
                        cbg,
                    );
                    if has_accent {
                        let badge_x =
                            (child_rect.min.x + 8.0 + txt_w + 8.0).min(child_rect.max.x - 12.0);
                        paint_filter_category_accent(
                            ui.painter(),
                            Pos2::new(badge_x, child_rect.center().y.round()),
                            accent,
                        );
                    }
                    y += FilterPanelMetrics::TREE_ROW_PITCH;
                }
            }
        }

        if tree_max_scroll > 0.0 && ui_state.filter_tree_scroll_y < tree_max_scroll - 0.5 {
            let fade_start = (tree_rect.max.y - 12.0).max(tree_rect.min.y);
            paint_vertical_scroll_fade(
                ui.painter(),
                tree_rect.min.x,
                tree_rect.max.x,
                fade_start,
                tree_rect.max.y,
                5,
                230.0,
                panel_bg,
            );
        }

        if ui.rect_contains_pointer(tree_rect) || ui_state.filter_tree_scroll_y > 0.5 {
            paint_left_tree_scrollbar(
                ui,
                tree_rect,
                tree_content_h,
                tree_max_scroll,
                ui_state.filter_tree_scroll_y,
            );
        }
    });
}

/// Paints crisp CapCut 10.0 vector tree suffix glyphs beside `Christmas` (`🎄`) and `New Year` (`🎇`).
fn paint_filter_category_accent(
    painter: &egui::Painter,
    center: Pos2,
    accent: FilterCategoryAccent,
) {
    match accent {
        FilterCategoryAccent::None => {}
        FilterCategoryAccent::ChristmasTree => {
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(center.x, center.y + 4.4), Vec2::new(2.2, 2.6)),
                CornerRadius::ZERO,
                Color32::from_rgb(138, 86, 48),
            );
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(center.x, center.y - 5.4),
                    Pos2::new(center.x - 2.8, center.y - 1.8),
                    Pos2::new(center.x + 2.8, center.y - 1.8),
                ],
                Color32::from_rgb(80, 202, 104),
                Stroke::NONE,
            ));
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(center.x, center.y - 3.3),
                    Pos2::new(center.x - 3.8, center.y + 0.6),
                    Pos2::new(center.x + 3.8, center.y + 0.6),
                ],
                Color32::from_rgb(60, 178, 82),
                Stroke::NONE,
            ));
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(center.x, center.y - 1.2),
                    Pos2::new(center.x - 4.7, center.y + 3.3),
                    Pos2::new(center.x + 4.7, center.y + 3.3),
                ],
                Color32::from_rgb(46, 150, 66),
                Stroke::NONE,
            ));
            painter.circle_filled(Pos2::new(center.x, center.y - 5.5), 1.2, Color32::from_rgb(250, 210, 66));
            painter.circle_filled(Pos2::new(center.x - 1.6, center.y + 0.1), 0.9, Color32::from_rgb(236, 88, 88));
            painter.circle_filled(Pos2::new(center.x + 1.8, center.y + 1.8), 0.9, Color32::from_rgb(246, 200, 70));
        }
        FilterCategoryAccent::Fireworks => {
            let badge = Rect::from_center_size(center, Vec2::splat(12.0));
            painter.rect_filled(badge, CornerRadius::same(3), Color32::from_rgb(104, 44, 126));
            painter.rect_stroke(
                badge,
                CornerRadius::same(3),
                Stroke::new(0.7, Color32::from_rgb(148, 72, 168)),
                StrokeKind::Inside,
            );
            let gold = Color32::from_rgb(248, 194, 78);
            let rose = Color32::from_rgb(242, 122, 156);
            for angle_deg in [0.0_f32, 45.0, 90.0, 135.0] {
                let rad = angle_deg.to_radians();
                let dx = rad.cos() * 4.0;
                let dy = rad.sin() * 4.0;
                painter.line_segment(
                    [Pos2::new(center.x - dx, center.y - dy), Pos2::new(center.x + dx, center.y + dy)],
                    Stroke::new(1.0, if angle_deg as i32 % 90 == 0 { gold } else { rose }),
                );
            }
            painter.circle_filled(center, 1.5, Color32::from_rgb(255, 236, 152));
        }
    }
}

/// Top-level content dispatcher for CapCut 10.0 Panel 1 `Filters` tab.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_filters_panel_content(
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
    let id = filters_ui_state_id();
    let mut flt_ui = ui
        .ctx()
        .data(|d| d.get_temp::<FiltersUiState>(id))
        .unwrap_or_default();

    let clip_id_now = state.selected_timeline_clip().map(|c| c.id);
    let clip_flt_now = state
        .selected_timeline_clip()
        .and_then(|c| c.meta.active_filter.as_ref().map(|f| f.preset_id.clone()));
    if clip_id_now != flt_ui.last_synced_clip_id || clip_flt_now != flt_ui.last_synced_preset_id {
        flt_ui.selected_preview_id = clip_flt_now.clone();
        flt_ui.last_synced_clip_id = clip_id_now;
        flt_ui.last_synced_preset_id = clip_flt_now;
    }

    let selection = state.selected_filter_nav;
    let pad_x = 12.0_f32;
    let top_y = (content_rect.min.y + FilterPanelMetrics::PANEL_TOP_PADDING).round();
    let body = Rect::from_min_max(
        Pos2::new((content_rect.min.x + pad_x).round(), top_y),
        Pos2::new(
            (content_rect.max.x - pad_x).round(),
            (content_rect.max.y - 8.0).max(top_y + 120.0),
        ),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
        ui.set_clip_rect(content_rect);
        match selection {
            FilterTreeSelection::Favorites => {
                show_filters_favorites_view(
                    ui,
                    body,
                    state,
                    ui_state,
                    &mut flt_ui,
                    editor_icons,
                    cleartype_text,
                    panel_bg,
                    uv,
                    now,
                );
            }
            FilterTreeSelection::Category(child) => {
                show_filters_category_browser(
                    ui,
                    body,
                    content_rect.max.y - 8.0,
                    child,
                    state,
                    ui_state,
                    &mut flt_ui,
                    editor_icons,
                    cleartype_text,
                    panel_bg,
                    uv,
                    now,
                );
            }
        }
    });

    ui.ctx().data_mut(|d| d.insert_temp(id, flt_ui));
}

#[allow(clippy::too_many_arguments)]
fn show_filters_category_browser(
    ui: &mut egui::Ui,
    body: Rect,
    bottom_y: f32,
    child: FilterTreeChild,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    flt_ui: &mut FiltersUiState,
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
        flt_ui.cat_commercial_only,
        &mut flt_ui.cat_filter_open,
        "ed_flt_cat_flt_btn",
    );
    let search_w = (flt_r.min.x - 6.0 - body.min.x).max(80.0);
    let search_r = Rect::from_min_size(
        body.min,
        Vec2::new(search_w, FilterPanelMetrics::SEARCH_BOX_HEIGHT),
    );
    paint_panel_search_box(
        ui,
        search_r,
        &mut flt_ui.search_query,
        "People are searching 8k",
        editor_icons.media_bar_search.id(),
        cleartype_text,
        uv,
        "ed_flt_cat_search",
    );
    if flt_ui.cat_filter_open {
        paint_commercial_filter_popup(
            ui.ctx(),
            flt_r,
            &mut flt_ui.cat_commercial_only,
            &mut flt_ui.cat_filter_open,
            cleartype_text,
            "ed_flt_cat_flt_pop",
        );
    }

    let q = flt_ui.search_query.trim().to_owned();
    let category_filter = if q.is_empty() { Some(child) } else { None };
    let items = filter_filters_catalog(category_filter, &q, flt_ui.cat_commercial_only);

    let grid_top_y = if q.is_empty() {
        (search_r.max.y + FilterPanelMetrics::GRID_TOP_SPACING).round()
    } else {
        let heading_y = (search_r.max.y + 14.0).round();
        let heading_txt = format!("Search \"{q}\" ({})", items.len());
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(body.min.x, heading_y),
            &heading_txt,
            12.0,
            CtWeight::Medium,
            rgb(EditorPalette::TEXT_PRIMARY),
            panel_bg,
        );
        (heading_y + 14.0).round()
    };

    let grid_r = Rect::from_min_max(
        Pos2::new(body.min.x, grid_top_y),
        Pos2::new(search_r.max.x.max(body.min.x + 80.0), bottom_y),
    );
    if !grid_r.is_positive() {
        return;
    }

    if items.is_empty() {
        if paint_empty_search_reset_cta(
            ui,
            grid_r,
            "No matching filters. Clear search/filter",
            egui::Id::NULL.with(("ed_flt_cat_empty_reset", child as usize)),
            cleartype_text,
            panel_bg,
        ) {
            flt_ui.search_query.clear();
            flt_ui.cat_commercial_only = false;
            flt_ui.cat_scroll_y = 0.0;
        }
    } else if let Some(clicked_id) = paint_filter_card_grid(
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
        &mut flt_ui.cat_scroll_y,
        flt_ui.selected_preview_id.as_deref(),
        "ed_flt_cat_grid",
    ) {
        flt_ui.selected_preview_id = Some(clicked_id);
    }
}

#[allow(clippy::too_many_arguments)]
fn show_filters_favorites_view(
    ui: &mut egui::Ui,
    body: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    flt_ui: &mut FiltersUiState,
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
        flt_ui.fav_commercial_only,
        &mut flt_ui.fav_filter_open,
        "ed_flt_fav_flt_btn",
    );
    if flt_ui.fav_filter_open {
        paint_commercial_filter_popup(
            ui.ctx(),
            flt_r,
            &mut flt_ui.fav_commercial_only,
            &mut flt_ui.fav_filter_open,
            cleartype_text,
            "ed_flt_fav_flt_pop",
        );
    }

    let fav_items: Vec<&'static FilterItemSpec> = all_filter_presets()
        .filter(|spec| {
            state.is_filter_favorite(spec.id)
                && (!flt_ui.fav_commercial_only || spec.commercial_free)
        })
        .collect();

    if fav_items.is_empty() {
        if paint_favorites_empty_with_cta(
            ui,
            body,
            cleartype_text,
            panel_bg,
            "View filters",
            "ed_flt_fav_cta",
        ) {
            state.select_filter_child(FilterTreeChild::Featured);
        }
    } else {
        let list_max_x = (body.max.x - FilterPanelMetrics::CARD_GRID_RIGHT_GAP).max(body.min.x + 80.0);
        let list_r = Rect::from_min_max(
            Pos2::new(body.min.x, body.min.y + 30.0),
            Pos2::new(list_max_x, body.max.y),
        );
        if list_r.is_positive() {
            if let Some(clicked_id) = paint_filter_card_grid(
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
                &mut flt_ui.fav_scroll_y,
                flt_ui.selected_preview_id.as_deref(),
                "ed_flt_fav_grid",
            ) {
                flt_ui.selected_preview_id = Some(clicked_id);
            }
        }
    }
}

/// Shared 3-column CapCut `Filters` thumbnail grid with graded preview artwork,
/// title row below card, `Pro` badge, `☆/★` favorite toggle, and `[⬇]` / `[+]` apply trigger.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_filter_card_grid(
    ui: &mut egui::Ui,
    body_r: Rect,
    items: &[&'static FilterItemSpec],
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
    let gap = FilterPanelMetrics::GRID_ALIGNED_GAP;
    let title_h = FilterPanelMetrics::CARD_TITLE_HEIGHT;
    let cols = 3usize;
    let card_w = (((body_r.width() - gap * ((cols - 1) as f32)) / (cols as f32)).floor())
        .clamp(FilterPanelMetrics::CARD_MIN_SIZE, FilterPanelMetrics::CARD_MAX_SIZE);
    let card_h = (card_w * FilterPanelMetrics::CARD_HEIGHT_RATIO).round();
    let row_pitch = card_h + title_h + FilterPanelMetrics::CARD_ROW_SPACING;
    let rows = items.len().div_ceil(cols);
    let total_h = (rows as f32) * row_pitch + 4.0;
    let max_scroll = (total_h - body_r.height()).max(0.0);
    update_grid_scroll(ui, body_r, total_h, scroll_y);

    let mut preview_clicked: Option<String> = None;
    let mut toggle_fav: Option<&'static FilterItemSpec> = None;
    let mut apply_spec: Option<&'static FilterItemSpec> = None;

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
                Vec2::new(card_w, card_h),
            );
            let title_r = Rect::from_min_size(
                Pos2::new(thumb_r.min.x, thumb_r.max.y + FilterPanelMetrics::CARD_TITLE_TOP_GAP),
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
            paint_filter_raster_thumbnail(ui, thumb_r, spec, uv);

            if hovered || is_selected {
                ui.painter().rect_stroke(
                    thumb_r,
                    CornerRadius::same(FilterPanelMetrics::CARD_CORNER_RADIUS),
                    Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN)),
                    StrokeKind::Inside,
                );
            }

            paint_catalog_card_overlay_controls_styled(
                ui.painter(),
                thumb_r,
                star_r,
                act_r,
                editor_icons,
                uv,
                spec.pro,
                CatalogProBadgeStyle::SoftPeriwinkle,
                true,
                state.is_filter_favorite(spec.id),
                state.is_filter_downloaded(spec.id),
                hovered,
                is_selected,
                act_resp.hovered(),
            );

            let title_fg = if is_selected {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                rgb(EditorPalette::TEXT_SECONDARY)
            };
            let title_disp = fit_label_middle_ellipsis(
                ui,
                cleartype_text,
                spec.title,
                FilterPanelMetrics::CARD_CAPTION_FONT_SIZE,
                CtWeight::Regular,
                title_fg,
                panel_bg,
                card_w,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(title_r.min.x, title_r.center().y.round()),
                &title_disp,
                FilterPanelMetrics::CARD_CAPTION_FONT_SIZE,
                CtWeight::Regular,
                title_fg,
                panel_bg,
            );

            if star_resp.clicked() {
                toggle_fav = Some(spec);
            } else if act_resp.clicked() || card_resp.double_clicked() {
                apply_spec = Some(spec);
            } else if card_resp.clicked() {
                state.mark_filter_downloaded(spec.id);
                preview_clicked = Some(spec.id.to_owned());
            }
        }

        if max_scroll > 0.0 && *scroll_y < max_scroll - 0.5 {
            let fade_start = (body_r.max.y - 10.0).max(body_r.min.y);
            paint_vertical_scroll_fade(
                ui.painter(),
                body_r.min.x,
                body_r.max.x,
                fade_start,
                body_r.max.y,
                4,
                196.0,
                panel_bg,
            );
        }
    });

    paint_filters_grid_scrollbar(ui, body_r, total_h, max_scroll, *scroll_y);

    if let Some(spec) = toggle_fav {
        state.toggle_favorite_filter(spec.id);
    } else if let Some(spec) = apply_spec {
        let playhead = state.timeline_playhead_secs;
        let saved = media_import::local_time_hms();
        if let Some((_cid, spawned)) = state.apply_filter_to_timeline(spec.id, playhead, saved) {
            let msg = if spawned {
                format!("Added filter layer: {}", spec.title)
            } else {
                format!("Applied filter: {}", spec.title)
            };
            ui_state.show_toast(msg, now);
        }
        preview_clicked = Some(spec.id.to_owned());
    }

    preview_clicked
}

fn paint_filters_grid_scrollbar(
    ui: &egui::Ui,
    body_r: Rect,
    total_h: f32,
    max_scroll: f32,
    scroll_y: f32,
) {
    if max_scroll <= 0.0 || (!ui.rect_contains_pointer(body_r) && scroll_y <= 0.5) {
        return;
    }
    let track_h = (body_r.height() - 12.0).max(20.0);
    let thumb_h = (track_h * (body_r.height() / total_h)).max(20.0);
    let ratio = (scroll_y / max_scroll).clamp(0.0, 1.0);
    let ty = body_r.min.y + 6.0 + (track_h - thumb_h) * ratio;
    let sb = Rect::from_min_size(Pos2::new(body_r.max.x + 4.0, ty), Vec2::new(3.0, thumb_h));
    ui.painter()
        .rect_filled(sb, CornerRadius::same(2), Color32::from_rgb(0x4C, 0x4C, 0x52));
}

/// Renders live color-grade tint/vignette/contrast wash and `FLT` pill on the Player
/// preview when an active clip at `playhead_secs` carries `ClipExtendedMeta::active_filter`.
pub(super) fn paint_player_active_filter_overlay(
    ui: &mut egui::Ui,
    canvas_painter: &egui::Painter,
    base_rect: Rect,
    playhead_secs: f64,
    state: &EditorWorkspaceState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    if !base_rect.is_positive() {
        return;
    }
    let mut active: Option<(String, f32, FilterColorGradeKind, [u8; 3])> = None;
    for (clip, _asset) in state.active_visible_video_clips_at(playhead_secs) {
        if let Some(flt) = &clip.meta.active_filter {
            let spec = find_filter_preset(&flt.preset_id);
            let grade = spec.map_or(FilterColorGradeKind::TealFilm, |s| s.grade);
            let tint = spec.map_or([0, 212, 224], |s| s.tint_rgb);
            active = Some((flt.title.clone(), flt.intensity_pct, grade, tint));
        }
    }
    let Some((title, intensity_pct, grade, [tr, tg, tb])) = active else {
        return;
    };

    let norm = (intensity_pct / 100.0).clamp(0.0, 1.0);
    if norm <= 0.001 {
        return;
    }
    let tint_a = (48.0 * norm).round().max(10.0) as u8;
    let edge_a = (72.0 * norm).round().max(14.0) as u8;

    match grade {
        FilterColorGradeKind::Monochrome | FilterColorGradeKind::DigitalNoir => {
            canvas_painter.rect_filled(
                base_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(112, 114, 120, tint_a),
            );
            canvas_painter.rect_stroke(
                base_rect.shrink(1.0),
                CornerRadius::ZERO,
                Stroke::new(3.0, Color32::from_rgba_unmultiplied(12, 12, 16, edge_a)),
                StrokeKind::Inside,
            );
        }
        FilterColorGradeKind::WarmSun
        | FilterColorGradeKind::WarmCream
        | FilterColorGradeKind::VintageGrain
        | FilterColorGradeKind::RetroCcd => {
            canvas_painter.rect_filled(
                base_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(tr, tg, tb, tint_a),
            );
            let warm_band = Rect::from_min_max(
                base_rect.min,
                Pos2::new(base_rect.max.x, base_rect.min.y + base_rect.height() * 0.28),
            );
            canvas_painter.rect_filled(
                warm_band,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(248, 206, 132, (tint_a / 2).max(8)),
            );
        }
        FilterColorGradeKind::LowKeyStark | FilterColorGradeKind::NightNeon => {
            canvas_painter.rect_filled(
                base_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(tr, tg, tb, (tint_a / 2).max(10)),
            );
            canvas_painter.rect_stroke(
                base_rect.shrink(2.0),
                CornerRadius::ZERO,
                Stroke::new(4.0, Color32::from_rgba_unmultiplied(8, 12, 22, edge_a)),
                StrokeKind::Inside,
            );
        }
        FilterColorGradeKind::TealFilm | FilterColorGradeKind::CoolMint => {
            // Split-tone teal shadow wash + airy cool sky highlight band
            canvas_painter.rect_filled(
                base_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(tr, tg, tb, (tint_a / 2).max(10)),
            );
            let bottom_shadow = Rect::from_min_max(
                Pos2::new(base_rect.min.x, base_rect.min.y + base_rect.height() * 0.58),
                base_rect.max,
            );
            canvas_painter.rect_filled(
                bottom_shadow,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(18, 56, 62, (tint_a / 2).max(10)),
            );
        }
        FilterColorGradeKind::VibrantPop => {
            canvas_painter.rect_filled(
                base_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(tr, tg, tb, tint_a),
            );
            canvas_painter.circle_filled(
                base_rect.center(),
                base_rect.width().min(base_rect.height()) * 0.34,
                Color32::from_rgba_unmultiplied(255, 240, 210, (tint_a / 3).max(6)),
            );
        }
        FilterColorGradeKind::Early2000s | FilterColorGradeKind::FlashStudio => {
            canvas_painter.rect_filled(
                base_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(tr, tg, tb, (tint_a / 2).max(10)),
            );
            canvas_painter.circle_filled(
                Pos2::new(
                    base_rect.center().x - base_rect.width() * 0.14,
                    base_rect.center().y - base_rect.height() * 0.12,
                ),
                base_rect.width().min(base_rect.height()) * 0.30,
                Color32::from_rgba_unmultiplied(255, 244, 250, (tint_a / 2).max(10)),
            );
            canvas_painter.rect_stroke(
                base_rect.shrink(1.0),
                CornerRadius::ZERO,
                Stroke::new(3.0, Color32::from_rgba_unmultiplied(20, 22, 34, (edge_a / 2).max(10))),
                StrokeKind::Inside,
            );
        }
    }

    let badge = format!("FLT: {} {}%", title, intensity_pct.round() as i32);
    let pill_bg = Color32::from_rgba_unmultiplied(16, 20, 26, 215);
    let fg = rgb(EditorPalette::BRAND_CYAN);
    let tw = cleartype_text.measure_width(ui, &badge, 10.0, CtWeight::Medium, fg, pill_bg);
    let badge_w = (tw + 14.0).min(base_rect.width() - 16.0).max(40.0);
    let badge_r = Rect::from_min_size(
        Pos2::new((base_rect.max.x - badge_w - 8.0).max(base_rect.min.x + 8.0), base_rect.min.y + 8.0),
        Vec2::new(badge_w, 18.0),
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

/// Renders an inline active-filter strength/reset/remove card above the Adjust inspector
/// whenever the selected timeline clip carries `ClipExtendedMeta::active_filter`.
/// Returns the remaining `body_rect` for subsequent adjustment controls.
pub(crate) fn render_active_filter_inspector_strip(
    ui: &mut egui::Ui,
    body_rect: Rect,
    state: &mut EditorWorkspaceState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
) -> Rect {
    let Some((clip_id, preset_id, title, intensity_pct)) = state
        .selected_timeline_clip()
        .and_then(|c| {
            c.meta
                .active_filter
                .as_ref()
                .map(|f| (c.id, f.preset_id.clone(), f.title.clone(), f.intensity_pct))
        })
    else {
        return body_rect;
    };
    if body_rect.height() < 70.0 {
        return body_rect;
    }

    let card_r = Rect::from_min_size(
        Pos2::new((body_rect.min.x + 12.0).round(), (body_rect.min.y + 8.0).round()),
        Vec2::new((body_rect.width() - 24.0).max(80.0).round(), 54.0),
    );
    let card_bg = Color32::from_rgb(0x2E, 0x2E, 0x32);
    ui.painter().rect(
        card_r,
        CornerRadius::same(6),
        card_bg,
        Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x42)),
        StrokeKind::Inside,
    );

    let cyan = rgb(EditorPalette::BRAND_CYAN);
    let row1_y = (card_r.min.y + 16.0).round();
    let tag_txt = "Filter";
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(card_r.min.x + 10.0, row1_y),
        tag_txt,
        10.5,
        CtWeight::SemiBold,
        cyan,
        card_bg,
    );
    let tag_w = cleartype_text.measure_width(ui, tag_txt, 10.5, CtWeight::SemiBold, cyan, card_bg);

    let rm_r = Rect::from_min_size(
        Pos2::new((card_r.max.x - 24.0).round(), (row1_y - 9.0).round()),
        Vec2::splat(18.0),
    );
    let rm_resp = ui.interact(rm_r, egui::Id::NULL.with("ed_insp_flt_remove"), Sense::click());
    if rm_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let rm_col = if rm_resp.hovered() {
        Color32::WHITE
    } else {
        Color32::from_rgb(0xA6, 0xA6, 0xB0)
    };
    let rc = rm_r.center();
    ui.painter().line_segment(
        [Pos2::new(rc.x - 3.5, rc.y - 3.5), Pos2::new(rc.x + 3.5, rc.y + 3.5)],
        Stroke::new(1.3, rm_col),
    );
    ui.painter().line_segment(
        [Pos2::new(rc.x + 3.5, rc.y - 3.5), Pos2::new(rc.x - 3.5, rc.y + 3.5)],
        Stroke::new(1.3, rm_col),
    );

    let rst_r = Rect::from_min_size(
        Pos2::new((rm_r.min.x - 42.0).round(), (row1_y - 9.0).round()),
        Vec2::new(38.0, 18.0),
    );
    let rst_resp = ui.interact(rst_r, egui::Id::NULL.with("ed_insp_flt_reset"), Sense::click());
    if rst_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let rst_col = if rst_resp.hovered() {
        cyan
    } else {
        rgb(EditorPalette::TEXT_SECONDARY)
    };
    cleartype_text.paint_center_w(
        ui,
        rst_r.center().round(),
        "Reset",
        10.0,
        CtWeight::Regular,
        rst_col,
        card_bg,
    );

    let title_x = (card_r.min.x + 10.0 + tag_w + 8.0).round();
    let max_title_w = (rst_r.min.x - 6.0 - title_x).max(24.0);
    let title_disp = fit_label_ellipsis(
        ui,
        cleartype_text,
        &title,
        11.0,
        CtWeight::Medium,
        rgb(EditorPalette::TEXT_PRIMARY),
        card_bg,
        max_title_w,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(title_x, row1_y),
        &title_disp,
        11.0,
        CtWeight::Medium,
        rgb(EditorPalette::TEXT_PRIMARY),
        card_bg,
    );

    let row2_y = (card_r.max.y - 14.0).round();
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(card_r.min.x + 10.0, row2_y),
        "Strength",
        10.5,
        CtWeight::Regular,
        rgb(EditorPalette::TEXT_SECONDARY),
        card_bg,
    );
    let pct_label = format!("{}%", intensity_pct.round() as i32);
    let pct_w = cleartype_text.measure_width(
        ui,
        &pct_label,
        10.5,
        CtWeight::Medium,
        rgb(EditorPalette::TEXT_PRIMARY),
        card_bg,
    );
    let pct_x = (card_r.max.x - 10.0 - pct_w).round();
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(pct_x, row2_y),
        &pct_label,
        10.5,
        CtWeight::Medium,
        rgb(EditorPalette::TEXT_PRIMARY),
        card_bg,
    );

    let track_r = Rect::from_min_max(
        Pos2::new((card_r.min.x + 62.0).round(), row2_y - 2.0),
        Pos2::new((card_r.max.x - 46.0).max(card_r.min.x + 92.0), row2_y + 2.0),
    );
    let hit_r = track_r.expand2(Vec2::new(4.0, 8.0));
    let sresp = ui.interact(hit_r, egui::Id::NULL.with("ed_insp_flt_strength"), Sense::click_and_drag());
    if sresp.hovered() || sresp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let norm = (intensity_pct / 100.0).clamp(0.0, 1.0);
    let knob_x = track_r.min.x + track_r.width() * norm;
    ui.painter()
        .rect_filled(track_r, CornerRadius::same(2), Color32::from_rgb(0x46, 0x46, 0x4C));
    let fill_r = Rect::from_min_max(track_r.min, Pos2::new(knob_x, track_r.max.y));
    if fill_r.width() > 0.5 {
        ui.painter().rect_filled(fill_r, CornerRadius::same(2), cyan);
    }
    ui.painter()
        .circle_filled(Pos2::new(knob_x, track_r.center().y), 5.5, Color32::WHITE);

    if (sresp.clicked() || sresp.dragged()) && sresp.interact_pointer_pos().is_some() {
        if let Some(pos) = sresp.interact_pointer_pos() {
            let new_norm = ((pos.x - track_r.min.x) / track_r.width().max(1.0)).clamp(0.0, 1.0);
            state.set_clip_filter_intensity(clip_id, (new_norm * 100.0).round());
        }
    } else if rst_resp.clicked() {
        let def = find_filter_preset(&preset_id).map_or(75.0, |s| s.default_intensity_pct);
        state.set_clip_filter_intensity(clip_id, def);
    } else if rm_resp.clicked() {
        state.remove_clip_filter(clip_id);
    }

    let _ = panel_bg;
    Rect::from_min_max(Pos2::new(body_rect.min.x, (card_r.max.y + 4.0).round()), body_rect.max)
}
