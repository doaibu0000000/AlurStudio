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
    fit_label_ellipsis, fit_label_middle_ellipsis, paint_catalog_card_overlay_controls,
    paint_commercial_filter_button_with_flag, paint_commercial_filter_popup,
    paint_empty_search_reset_cta, paint_favorites_empty_with_cta, paint_left_tree_scrollbar,
    paint_panel_search_box, update_grid_scroll, update_left_tree_scroll,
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
}

/// Temp storage ID for `FiltersUiState` (used by editor & deterministic UI tests).
pub(super) fn filters_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_filters_ui_state")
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
            let group_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
            let hit = group_rect.intersect(tree_rect);
            let resp = if hit.is_positive() {
                ui.interact(
                    hit,
                    egui::Id::NULL.with(("ed_flt_grp", group as usize)),
                    Sense::click(),
                )
            } else {
                ui.interact(
                    Rect::NOTHING,
                    egui::Id::NULL.with(("ed_flt_grp", group as usize)),
                    Sense::hover(),
                )
            };
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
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

            y += FilterPanelMetrics::TREE_ROW_PITCH;

            if expanded {
                for &child in group.children() {
                    let child_rect =
                        Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
                    let chit = child_rect.intersect(tree_rect);
                    let cresp = if chit.is_positive() {
                        ui.interact(
                            chit,
                            egui::Id::NULL.with(("ed_flt_child", child as usize)),
                            Sense::click(),
                        )
                    } else {
                        ui.interact(
                            Rect::NOTHING,
                            egui::Id::NULL.with(("ed_flt_child", child as usize)),
                            Sense::hover(),
                        )
                    };
                    let selected =
                        state.selected_filter_nav == FilterTreeSelection::Category(child);
                    if cresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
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
                        rgb(EditorPalette::TEXT_SECONDARY)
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
            let fade_h = 12.0_f32;
            let fade_steps = 5usize;
            let fade_start = (tree_rect.max.y - fade_h).max(tree_rect.min.y);
            let band_h = (tree_rect.max.y - fade_start) / fade_steps as f32;
            for step in 0..fade_steps {
                let t = (step as f32 + 0.5) / fade_steps as f32;
                let alpha = (t * t * 230.0).round().clamp(0.0, 230.0) as u8;
                let y0 = fade_start + band_h * step as f32;
                let y1 = (y0 + band_h + 0.5).min(tree_rect.max.y);
                ui.painter().rect_filled(
                    Rect::from_min_max(Pos2::new(tree_rect.min.x, y0), Pos2::new(tree_rect.max.x, y1)),
                    CornerRadius::ZERO,
                    Color32::from_rgba_unmultiplied(panel_bg.r(), panel_bg.g(), panel_bg.b(), alpha),
                );
            }
        }

        paint_left_tree_scrollbar(
            ui,
            tree_rect,
            tree_content_h,
            tree_max_scroll,
            ui_state.filter_tree_scroll_y,
        );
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
                Rect::from_center_size(Pos2::new(center.x, center.y + 4.0), Vec2::new(2.2, 2.4)),
                CornerRadius::ZERO,
                Color32::from_rgb(138, 86, 48),
            );
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(center.x, center.y - 5.2),
                    Pos2::new(center.x - 3.6, center.y - 0.6),
                    Pos2::new(center.x + 3.6, center.y - 0.6),
                ],
                Color32::from_rgb(66, 178, 88),
                Stroke::NONE,
            ));
            painter.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(center.x, center.y - 2.6),
                    Pos2::new(center.x - 4.4, center.y + 3.0),
                    Pos2::new(center.x + 4.4, center.y + 3.0),
                ],
                Color32::from_rgb(52, 152, 74),
                Stroke::NONE,
            ));
            painter.circle_filled(Pos2::new(center.x, center.y - 5.2), 1.1, Color32::from_rgb(246, 206, 68));
        }
        FilterCategoryAccent::Fireworks => {
            let glow = Color32::from_rgb(246, 186, 78);
            let spark = Color32::from_rgb(228, 108, 148);
            for angle_deg in [0.0_f32, 45.0, 90.0, 135.0] {
                let rad = angle_deg.to_radians();
                let dx = rad.cos() * 4.4;
                let dy = rad.sin() * 4.4;
                painter.line_segment(
                    [Pos2::new(center.x - dx, center.y - dy), Pos2::new(center.x + dx, center.y + dy)],
                    Stroke::new(1.1, if angle_deg as i32 % 90 == 0 { glow } else { spark }),
                );
            }
            painter.circle_filled(center, 1.8, Color32::from_rgb(255, 224, 138));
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
        (search_r.max.y + 10.0).round()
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
        Pos2::new(body.max.x, bottom_y),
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
        let list_r = Rect::from_min_max(Pos2::new(body.min.x, body.min.y + 30.0), body.max);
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
    let gap = FilterPanelMetrics::CARD_GAP;
    let title_h = FilterPanelMetrics::CARD_TITLE_HEIGHT;
    let cols = 3usize;
    let card_w = (((body_r.width() - gap * ((cols - 1) as f32)) / (cols as f32)).floor())
        .clamp(FilterPanelMetrics::CARD_MIN_SIZE, FilterPanelMetrics::CARD_MAX_SIZE);
    let row_pitch = card_w + title_h + FilterPanelMetrics::CARD_ROW_SPACING;
    let rows = items.len().div_ceil(cols);
    let total_h = (rows as f32) * row_pitch + 4.0;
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
            paint_filter_raster_thumbnail(ui, thumb_r, spec, uv);

            let border_stroke = if hovered || is_selected {
                Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN))
            } else {
                Stroke::new(1.0, Color32::from_rgb(0x34, 0x34, 0x38))
            };
            ui.painter().rect_stroke(
                thumb_r,
                CornerRadius::same(FilterPanelMetrics::CARD_CORNER_RADIUS),
                border_stroke,
                StrokeKind::Inside,
            );

            paint_catalog_card_overlay_controls(
                ui.painter(),
                thumb_r,
                star_r,
                act_r,
                editor_icons,
                uv,
                spec.pro,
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
                state.mark_filter_downloaded(spec.id);
                preview_clicked = Some(spec.id.to_owned());
            }
        }
    });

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

/// Paints color-graded scenic/portrait card thumbnails per CapCut `FilterColorGradeKind`.
#[allow(dead_code)]
fn paint_filter_thumbnail(painter: &egui::Painter, rect: Rect, spec: &FilterItemSpec) {
    let [br, bg_c, bb] = spec.bg_rgb;
    let [tr, tg, tb] = spec.tint_rgb;
    let base = Color32::from_rgb(br, bg_c, bb);
    let tint = Color32::from_rgb(tr, tg, tb);
    painter.rect_filled(rect, CornerRadius::same(8), base);

    let c = rect.center();
    let w = rect.width();
    let h = rect.height();
    let r = w * 0.22;

    match spec.grade {
        FilterColorGradeKind::TealFilm | FilterColorGradeKind::CoolMint => {
            painter.rect_filled(
                Rect::from_min_max(rect.min, Pos2::new(rect.max.x, c.y + h * 0.08)),
                CornerRadius {
                    nw: 8,
                    ne: 8,
                    sw: 0,
                    se: 0,
                },
                Color32::from_rgba_unmultiplied(tr, tg, tb, 140),
            );
            painter.circle_filled(
                Pos2::new(c.x, c.y - h * 0.14),
                r * 0.55,
                Color32::from_rgb(232, 246, 248),
            );
        }
        FilterColorGradeKind::WarmSun | FilterColorGradeKind::WarmCream => {
            painter.circle_filled(
                Pos2::new(c.x - w * 0.14, c.y - h * 0.12),
                r * 1.15,
                Color32::from_rgba_unmultiplied(tr, tg, tb, 125),
            );
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(rect.min.x, c.y + h * 0.14), rect.max),
                CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: 8,
                    se: 8,
                },
                Color32::from_rgba_unmultiplied(84, 58, 42, 130),
            );
        }
        FilterColorGradeKind::Monochrome | FilterColorGradeKind::DigitalNoir => {
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(c.x, rect.min.y), rect.max),
                CornerRadius {
                    nw: 0,
                    sw: 0,
                    ne: 8,
                    se: 8,
                },
                Color32::from_rgb(42, 44, 48),
            );
            painter.circle_filled(
                Pos2::new(c.x, c.y - h * 0.06),
                r * 0.72,
                Color32::from_rgb(218, 220, 226),
            );
        }
        FilterColorGradeKind::NightNeon => {
            for (bx, bw, bh) in [(-0.26, 0.12, 0.44), (-0.04, 0.14, 0.62), (0.18, 0.14, 0.48)] {
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(c.x + w * bx, rect.max.y - h * bh),
                        Pos2::new(c.x + w * (bx + bw), rect.max.y),
                    ),
                    CornerRadius::ZERO,
                    Color32::from_rgb(16, 20, 26),
                );
            }
            painter.line_segment(
                [Pos2::new(rect.min.x + 8.0, c.y), Pos2::new(rect.max.x - 8.0, c.y)],
                Stroke::new(2.0, tint),
            );
        }
        FilterColorGradeKind::VintageGrain | FilterColorGradeKind::RetroCcd => {
            painter.rect_stroke(
                rect.shrink(6.0),
                CornerRadius::same(4),
                Stroke::new(1.2, tint),
                StrokeKind::Inside,
            );
            painter.circle_filled(c, r * 0.85, Color32::from_rgba_unmultiplied(tr, tg, tb, 110));
        }
        FilterColorGradeKind::Early2000s | FilterColorGradeKind::FlashStudio => {
            painter.circle_filled(c, r * 1.15, Color32::from_rgba_unmultiplied(tr, tg, tb, 115));
            painter.circle_filled(c, r * 0.55, Color32::from_rgb(252, 240, 248));
        }
        FilterColorGradeKind::LowKeyStark | FilterColorGradeKind::VibrantPop => {
            painter.circle_filled(c, r * 0.92, Color32::from_rgb(228, 198, 182));
            painter.circle_stroke(c, r * 1.25, Stroke::new(1.6, tint));
        }
    }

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
        _ => {
            canvas_painter.rect_filled(
                base_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(tr, tg, tb, tint_a),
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
