//! CapCut 10.0 Panel 1 `Templates` tab (`MediaMainTab::Templates`):
//! Left navigation tree (`Yours`, `Templates` [23 categories]) and right-hand view dispatcher.

use capcut_core::editor::{
    EditorPalette, TemplateCategoryAccent, TemplateClipsFilter, TemplateDurationFilter,
    TemplateOrientationFilter, TemplatePanelMetrics, TemplateTreeChild, TemplateTreeGroup,
    TemplateTreeSelection,
};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense,
    Stroke, StrokeKind, Vec2,
};
use timeline::{
    EditorWorkspaceState, TemplateItemSpec, TemplateVisualStyle, all_template_presets,
    filter_templates_catalog, find_template_preset,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::media_import;
use super::template_thumbs::paint_template_raster_thumbnail;
use super::text_yours_ui::{
    fit_label_ellipsis, fit_label_middle_ellipsis, paint_catalog_card_overlay_controls_styled,
    paint_empty_search_reset_cta, paint_favorites_empty_with_cta, paint_left_tree_scrollbar,
    paint_panel_search_box, paint_sparkle_icon, paint_vertical_scroll_fade, update_grid_scroll,
    update_left_tree_scroll, CatalogProBadgeStyle,
};
use super::{paint_small_chevron, EditorIconTextures, EditorUiState};

/// Active dropdown popup inside CapCut 10.0 `Templates` filter row.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TemplatesFilterPopup {
    Orientation,
    Clips,
    Duration,
}

/// Persistent ephemeral UI state for CapCut 10.0 Panel 1 `Templates` tab.
#[derive(Clone)]
pub(super) struct TemplatesUiState {
    pub search_query: String,
    pub orientation: TemplateOrientationFilter,
    pub clips: TemplateClipsFilter,
    pub duration: TemplateDurationFilter,
    pub open_popup: Option<TemplatesFilterPopup>,
    pub custom_min_text: String,
    pub custom_max_text: String,
    pub cat_scroll_y: f32,
    pub yours_scroll_y: f32,
    pub selected_preview_id: Option<String>,
    pub last_synced_clip_id: Option<u64>,
    pub last_synced_template_id: Option<String>,
}

impl Default for TemplatesUiState {
    fn default() -> Self {
        Self {
            search_query: String::new(),
            orientation: TemplateOrientationFilter::All,
            clips: TemplateClipsFilter::NoLimit,
            duration: TemplateDurationFilter::NoLimit,
            open_popup: None,
            custom_min_text: "0".to_owned(),
            custom_max_text: "0".to_owned(),
            cat_scroll_y: 0.0,
            yours_scroll_y: 0.0,
            selected_preview_id: None,
            last_synced_clip_id: None,
            last_synced_template_id: None,
        }
    }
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
    let (tree_content_h, tree_max_scroll) = update_left_tree_scroll(
        ui,
        tree_rect,
        tree_row_count,
        &mut ui_state.template_tree_scroll_y,
    );

    ui.scope_builder(egui::UiBuilder::new().max_rect(tree_rect), |ui| {
        ui.set_clip_rect(tree_rect);
        let mut y = (tree_rect.min.y + TemplatePanelMetrics::TREE_TOP_PADDING
            - ui_state.template_tree_scroll_y)
            .round();
        let row_x = (tree_rect.min.x + 8.0).round();
        let row_w = (tree_rect.width() - 16.0).max(40.0);

        for &group in TemplateTreeGroup::ALL.iter() {
            let expanded = state.is_template_group_expanded(group);
            let group_rect = Rect::from_min_size(
                Pos2::new(row_x, y),
                Vec2::new(row_w, TemplatePanelMetrics::TREE_ROW_HEIGHT),
            );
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
                TemplatePanelMetrics::TREE_FONT_SIZE,
                weight,
                text_fg,
                group_bg,
                max_lbl_w,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(group_rect.min.x + 8.0, group_rect.center().y.round()),
                &disp_lbl,
                TemplatePanelMetrics::TREE_FONT_SIZE,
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

            y += TemplatePanelMetrics::TREE_ROW_PITCH;

            if expanded && group == TemplateTreeGroup::Templates {
                for &child in group.children() {
                    let child_rect = Rect::from_min_size(
                        Pos2::new(row_x, y),
                        Vec2::new(row_w, TemplatePanelMetrics::TREE_ROW_HEIGHT),
                    );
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
                        rgb(EditorPalette::TEXT_PRIMARY)
                    };
                    let cweight = if selected {
                        CtWeight::Medium
                    } else {
                        CtWeight::Regular
                    };
                    let accent = child.category_accent();
                    let right_pad = if matches!(
                        accent,
                        TemplateCategoryAccent::SparkleSuffix | TemplateCategoryAccent::FlameSuffix
                    ) {
                        22.0
                    } else {
                        10.0
                    };
                    let cmax_w = (child_rect.width() - 8.0 - right_pad).max(24.0);
                    let cdisp = fit_label_ellipsis(
                        ui,
                        cleartype_text,
                        child.label(),
                        TemplatePanelMetrics::TREE_FONT_SIZE,
                        cweight,
                        cfg,
                        cbg,
                        cmax_w,
                    );
                    if cdisp != child.label() {
                        cresp.on_hover_text(child.label());
                    }
                    let txt_w = cleartype_text.measure_width(
                        ui,
                        &cdisp,
                        TemplatePanelMetrics::TREE_FONT_SIZE,
                        cweight,
                        cfg,
                        cbg,
                    );
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(child_rect.min.x + 8.0, child_rect.center().y.round()),
                        &cdisp,
                        TemplatePanelMetrics::TREE_FONT_SIZE,
                        cweight,
                        cfg,
                        cbg,
                    );
                    match accent {
                        TemplateCategoryAccent::SparkleSuffix => {
                            let badge_x = (child_rect.min.x + 8.0 + txt_w + 10.0)
                                .min(child_rect.max.x - 10.0);
                            paint_sparkle_icon(
                                ui.painter(),
                                Pos2::new(badge_x, child_rect.center().y.round()),
                            );
                        }
                        TemplateCategoryAccent::FlameSuffix => {
                            let badge_x = (child_rect.min.x + 8.0 + txt_w + 9.0)
                                .min(child_rect.max.x - 10.0);
                            paint_template_flame_icon(
                                ui.painter(),
                                Pos2::new(badge_x, child_rect.center().y.round()),
                            );
                        }
                        TemplateCategoryAccent::ProSuffix | TemplateCategoryAccent::None => {}
                    }
                    y += TemplatePanelMetrics::TREE_ROW_PITCH;
                }
            }
        }

        if tree_max_scroll > 0.0 && ui_state.template_tree_scroll_y < tree_max_scroll - 0.5 {
            let fade_top = (tree_rect.max.y - TemplatePanelMetrics::TREE_SCROLL_FADE_HEIGHT)
                .max(tree_rect.min.y);
            paint_vertical_scroll_fade(
                ui.painter(),
                tree_rect.min.x,
                tree_rect.max.x,
                fade_top,
                tree_rect.max.y,
                6,
                235.0,
                panel_bg,
            );
        }

        if ui.rect_contains_pointer(tree_rect) || ui_state.template_tree_scroll_y > 0.5 {
            paint_left_tree_scrollbar(
                ui,
                tree_rect,
                tree_content_h,
                tree_max_scroll,
                ui_state.template_tree_scroll_y,
            );
        }
    });
}

/// Layered orange-gold flame vector glyph (`🔥`) rendered beside `Seedance 2.0`.
fn paint_template_flame_icon(painter: &egui::Painter, center: Pos2) {
    let outer = vec![
        Pos2::new(center.x + 0.5, center.y - 5.4),
        Pos2::new(center.x + 3.6, center.y - 1.6),
        Pos2::new(center.x + 4.0, center.y + 1.8),
        Pos2::new(center.x + 2.0, center.y + 4.6),
        Pos2::new(center.x - 1.6, center.y + 4.6),
        Pos2::new(center.x - 3.8, center.y + 2.0),
        Pos2::new(center.x - 3.4, center.y - 1.2),
        Pos2::new(center.x - 1.2, center.y - 3.2),
    ];
    painter.add(egui::Shape::convex_polygon(
        outer,
        Color32::from_rgb(246, 98, 36),
        Stroke::NONE,
    ));
    let inner = vec![
        Pos2::new(center.x + 0.2, center.y - 1.8),
        Pos2::new(center.x + 2.2, center.y + 1.0),
        Pos2::new(center.x + 1.2, center.y + 3.8),
        Pos2::new(center.x - 1.2, center.y + 3.8),
        Pos2::new(center.x - 2.0, center.y + 1.2),
    ];
    painter.add(egui::Shape::convex_polygon(
        inner,
        Color32::from_rgb(255, 206, 68),
        Stroke::NONE,
    ));
}

/// Synchronizes the `Templates` card grid preview highlight when the selected timeline clip
/// carries `ClipExtendedMeta::active_template`.
fn sync_template_preview_selection_with_selected_clip(
    state: &EditorWorkspaceState,
    tpl_ui: &mut TemplatesUiState,
) {
    let cur = state
        .selected_timeline_clip()
        .and_then(|c| c.meta.active_template.as_ref().map(|t| (c.id, t.template_id.clone())));
    match cur {
        Some((clip_id, tpl_id)) => {
            if tpl_ui.last_synced_clip_id != Some(clip_id)
                || tpl_ui.last_synced_template_id.as_deref() != Some(tpl_id.as_str())
            {
                tpl_ui.selected_preview_id = Some(tpl_id.clone());
                tpl_ui.last_synced_clip_id = Some(clip_id);
                tpl_ui.last_synced_template_id = Some(tpl_id);
            }
        }
        None => {
            if tpl_ui.last_synced_clip_id.is_some() {
                tpl_ui.selected_preview_id = None;
                tpl_ui.last_synced_clip_id = None;
                tpl_ui.last_synced_template_id = None;
            }
        }
    }
}

/// Top-level content dispatcher for CapCut 10.0 Panel 1 `Templates` tab.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_templates_panel_content(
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
    let id = templates_ui_state_id();
    let mut tpl_ui = ui
        .ctx()
        .data(|d| d.get_temp::<TemplatesUiState>(id))
        .unwrap_or_default();
    sync_template_preview_selection_with_selected_clip(state, &mut tpl_ui);

    let selection = state.selected_template_nav;
    let body = Rect::from_min_max(
        Pos2::new(
            content_rect.min.x + 14.0,
            content_rect.min.y + TemplatePanelMetrics::PANEL_TOP_PADDING,
        ),
        Pos2::new(content_rect.max.x - 14.0, content_rect.max.y - 12.0),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
        ui.set_clip_rect(content_rect);
        match selection {
            TemplateTreeSelection::Yours => {
                show_templates_yours_view(
                    ui,
                    body,
                    content_rect.max.y - 8.0,
                    state,
                    ui_state,
                    &mut tpl_ui,
                    editor_icons,
                    cleartype_text,
                    panel_bg,
                    uv,
                    now,
                );
            }
            TemplateTreeSelection::Category(child) => {
                show_templates_category_browser(
                    ui,
                    body,
                    content_rect.max.y - 8.0,
                    child,
                    state,
                    ui_state,
                    &mut tpl_ui,
                    editor_icons,
                    cleartype_text,
                    panel_bg,
                    uv,
                    now,
                );
            }
        }
    });

    ui.ctx().data_mut(|d| d.insert_temp(id, tpl_ui));
}

#[allow(clippy::too_many_arguments)]
fn show_templates_yours_view(
    ui: &mut egui::Ui,
    body: Rect,
    bottom_y: f32,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    tpl_ui: &mut TemplatesUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    let saved_items: Vec<&'static TemplateItemSpec> = all_template_presets()
        .filter(|spec| state.is_template_saved(spec.id))
        .collect();

    if saved_items.is_empty() {
        if paint_favorites_empty_with_cta(
            ui,
            body,
            cleartype_text,
            panel_bg,
            "View templates",
            "ed_tpl_yours_cta",
        ) {
            state.select_template_child(TemplateTreeChild::ForYou);
        }
        return;
    }

    let heading = format!("Yours ({})", saved_items.len());
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(body.min.x, body.min.y + 12.0),
        &heading,
        12.0,
        CtWeight::Medium,
        rgb(EditorPalette::TEXT_PRIMARY),
        panel_bg,
    );
    let grid_r = Rect::from_min_max(
        Pos2::new(body.min.x, body.min.y + 30.0),
        Pos2::new(body.max.x, bottom_y),
    );
    if grid_r.is_positive() {
        if let Some(clicked_id) = paint_template_card_grid(
            ui,
            grid_r,
            &saved_items,
            state,
            ui_state,
            editor_icons,
            cleartype_text,
            panel_bg,
            uv,
            now,
            &mut tpl_ui.yours_scroll_y,
            tpl_ui.selected_preview_id.as_deref(),
            "ed_tpl_yours_grid",
        ) {
            tpl_ui.selected_preview_id = Some(clicked_id);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn show_templates_category_browser(
    ui: &mut egui::Ui,
    body: Rect,
    bottom_y: f32,
    child: TemplateTreeChild,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    tpl_ui: &mut TemplatesUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    let search_r = Rect::from_min_size(
        body.min,
        Vec2::new(body.width(), TemplatePanelMetrics::SEARCH_BOX_HEIGHT),
    );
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

    let filters_bottom = show_templates_filter_row(
        ui,
        body,
        search_r.max.y + TemplatePanelMetrics::FILTER_ROW_TOP_GAP,
        tpl_ui,
        cleartype_text,
    );
    let q = tpl_ui.search_query.trim().to_owned();
    let items = filter_templates_catalog(
        if q.is_empty() { Some(child) } else { None },
        &q,
        tpl_ui.orientation,
        tpl_ui.clips,
        tpl_ui.duration,
    );

    let heading_y = filters_bottom + 14.0;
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

    let grid_right = (body.max.x - TemplatePanelMetrics::CARD_GRID_RIGHT_GAP)
        .max(body.min.x + 210.0)
        .min(body.max.x);
    let grid_r = Rect::from_min_max(
        Pos2::new(body.min.x, (heading_y + 14.0).round()),
        Pos2::new(grid_right, bottom_y),
    );
    if !grid_r.is_positive() {
        return;
    }

    if items.is_empty() {
        if paint_empty_search_reset_cta(
            ui,
            grid_r,
            "No matching templates. Clear search/filter",
            egui::Id::NULL.with(("ed_tpl_cat_empty_reset", child as usize)),
            cleartype_text,
            panel_bg,
        ) {
            tpl_ui.search_query.clear();
            tpl_ui.orientation = TemplateOrientationFilter::All;
            tpl_ui.clips = TemplateClipsFilter::NoLimit;
            tpl_ui.duration = TemplateDurationFilter::NoLimit;
            tpl_ui.open_popup = None;
            tpl_ui.cat_scroll_y = 0.0;
        }
    } else if let Some(clicked_id) = paint_template_card_grid(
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
        &mut tpl_ui.cat_scroll_y,
        tpl_ui.selected_preview_id.as_deref(),
        "ed_tpl_cat_grid",
    ) {
        tpl_ui.selected_preview_id = Some(clicked_id);
    }
}

/// Renders wrapped `Orientation`, `Clips`, and `Duration` filter dropdown pills matching `f_003.png`.
fn show_templates_filter_row(
    ui: &mut egui::Ui,
    body: Rect,
    top_y: f32,
    tpl_ui: &mut TemplatesUiState,
    cleartype_text: &mut ClearTypeTextCache,
) -> f32 {
    let ori_val = tpl_ui.orientation.label().to_owned();
    let clips_val = tpl_ui.clips.pill_value_label();
    let dur_val = tpl_ui.duration.label().to_owned();

    let ori_w = 108.0_f32;
    let clips_w = 104.0_f32;
    let dur_w = 124.0_f32;
    let pill_h = TemplatePanelMetrics::FILTER_PILL_HEIGHT;
    let pill_gap = TemplatePanelMetrics::FILTER_PILL_GAP;
    let row_step = pill_h + TemplatePanelMetrics::FILTER_ROW_WRAP_GAP;

    let ori_r = Rect::from_min_size(Pos2::new(body.min.x, top_y), Vec2::new(ori_w, pill_h));
    let clips_r = Rect::from_min_size(
        Pos2::new(ori_r.max.x + pill_gap, top_y),
        Vec2::new(clips_w, pill_h),
    );
    let dur_pos = if clips_r.max.x + pill_gap + dur_w <= body.max.x {
        Pos2::new(clips_r.max.x + pill_gap, top_y)
    } else {
        Pos2::new(body.min.x, top_y + row_step)
    };
    let dur_r = Rect::from_min_size(dur_pos, Vec2::new(dur_w, pill_h));

    let ori_open = tpl_ui.open_popup == Some(TemplatesFilterPopup::Orientation);
    let clips_open = tpl_ui.open_popup == Some(TemplatesFilterPopup::Clips);
    let dur_open = tpl_ui.open_popup == Some(TemplatesFilterPopup::Duration);

    if paint_template_filter_pill(
        ui,
        ori_r,
        "Orientation",
        &ori_val,
        tpl_ui.orientation != TemplateOrientationFilter::All,
        ori_open,
        cleartype_text,
        "ed_tpl_flt_ori",
    ) {
        tpl_ui.open_popup = if ori_open {
            None
        } else {
            Some(TemplatesFilterPopup::Orientation)
        };
    }

    if paint_template_filter_pill(
        ui,
        clips_r,
        "Clips",
        &clips_val,
        tpl_ui.clips != TemplateClipsFilter::NoLimit,
        clips_open,
        cleartype_text,
        "ed_tpl_flt_clips",
    ) {
        tpl_ui.open_popup = if clips_open {
            None
        } else {
            Some(TemplatesFilterPopup::Clips)
        };
    }

    if paint_template_filter_pill(
        ui,
        dur_r,
        "Duration",
        &dur_val,
        tpl_ui.duration != TemplateDurationFilter::NoLimit,
        dur_open,
        cleartype_text,
        "ed_tpl_flt_dur",
    ) {
        tpl_ui.open_popup = if dur_open {
            None
        } else {
            Some(TemplatesFilterPopup::Duration)
        };
    }

    match tpl_ui.open_popup {
        Some(TemplatesFilterPopup::Orientation) => {
            paint_orientation_popup(ui.ctx(), ori_r, tpl_ui, cleartype_text);
        }
        Some(TemplatesFilterPopup::Clips) => {
            paint_clips_popup(ui.ctx(), clips_r, tpl_ui, cleartype_text);
        }
        Some(TemplatesFilterPopup::Duration) => {
            paint_duration_popup(ui.ctx(), dur_r, tpl_ui, cleartype_text);
        }
        None => {}
    }

    dur_r.max.y
}

#[allow(clippy::too_many_arguments)]
fn paint_template_filter_pill(
    ui: &mut egui::Ui,
    rect: Rect,
    prefix: &str,
    value: &str,
    active: bool,
    open: bool,
    cleartype_text: &mut ClearTypeTextCache,
    salt: &'static str,
) -> bool {
    let resp = ui.interact(rect, egui::Id::NULL.with(salt), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if open || active {
        Color32::from_rgb(0x38, 0x38, 0x3F)
    } else if resp.hovered() {
        Color32::from_rgb(0x33, 0x33, 0x39)
    } else {
        Color32::from_rgb(0x2C, 0x2C, 0x30)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(5), bg);
    let prefix_col = Color32::from_rgb(0x8C, 0x8C, 0x94);
    let val_col = if active {
        rgb(EditorPalette::BRAND_CYAN)
    } else {
        rgb(EditorPalette::TEXT_PRIMARY)
    };
    let prefix_w = cleartype_text.measure_width(ui, prefix, 11.0, CtWeight::Regular, prefix_col, bg);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(rect.min.x + 8.0, rect.center().y.round()),
        prefix,
        11.0,
        CtWeight::Regular,
        prefix_col,
        bg,
    );
    let val_x = (rect.min.x + 8.0 + prefix_w + TemplatePanelMetrics::FILTER_VALUE_GAP).round();
    let max_val_w = (rect.max.x - 16.0 - val_x).max(16.0);
    let disp_val = fit_label_ellipsis(
        ui,
        cleartype_text,
        value,
        11.0,
        CtWeight::Regular,
        val_col,
        bg,
        max_val_w,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(val_x, rect.center().y.round()),
        &disp_val,
        11.0,
        CtWeight::Regular,
        val_col,
        bg,
    );
    paint_small_chevron(
        ui.painter(),
        Pos2::new(rect.max.x - 10.0, rect.center().y.round()),
        open,
        Color32::from_rgb(0xC2, 0xC2, 0xCA),
    );
    resp.clicked()
}

fn paint_template_dropdown_shell(
    ctx: &egui::Context,
    anchor: Rect,
    pop_w: f32,
    pop_h: f32,
    salt: &'static str,
    add_contents: impl FnOnce(&mut egui::Ui, Rect, Color32),
) {
    let pop_r = Rect::from_min_size(
        Pos2::new(anchor.min.x, (anchor.max.y + 4.0).round()),
        Vec2::new(pop_w, pop_h),
    );
    let bg = Color32::from_rgb(0x28, 0x28, 0x2D);
    egui::Area::new(egui::Id::NULL.with(salt))
        .order(egui::Order::Foreground)
        .fixed_pos(pop_r.min)
        .show(ctx, |ui| {
            ui.painter().rect(
                pop_r,
                CornerRadius::same(8),
                bg,
                Stroke::new(1.0, Color32::from_rgb(0x3C, 0x3C, 0x42)),
                StrokeKind::Inside,
            );
            add_contents(ui, pop_r, bg);
        });
}

fn paint_popup_option_row(
    ui: &mut egui::Ui,
    pop_r: Rect,
    idx: usize,
    label: &str,
    active: bool,
    bg: Color32,
    cleartype_text: &mut ClearTypeTextCache,
    salt: (&'static str, usize),
) -> bool {
    let row_r = Rect::from_min_size(
        Pos2::new(pop_r.min.x + 6.0, pop_r.min.y + 6.0 + (idx as f32) * 28.0),
        Vec2::new(pop_r.width() - 12.0, 26.0),
    );
    let resp = ui.interact(row_r, egui::Id::NULL.with(salt), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let row_bg = if resp.hovered() {
        Color32::from_rgb(0x38, 0x38, 0x3F)
    } else {
        bg
    };
    if resp.hovered() {
        ui.painter().rect_filled(row_r, CornerRadius::same(5), row_bg);
    }
    let cyan = rgb(EditorPalette::BRAND_CYAN);
    if active {
        ui.painter().text(
            Pos2::new(row_r.min.x + 10.0, row_r.center().y),
            Align2::CENTER_CENTER,
            "✓",
            FontId::new(11.0, FontFamily::Proportional),
            cyan,
        );
    }
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(row_r.min.x + 24.0, row_r.center().y.round()),
        label,
        11.0,
        if active { CtWeight::Medium } else { CtWeight::Regular },
        if active { cyan } else { Color32::from_rgb(0xE8, 0xEA, 0xEE) },
        row_bg,
    );
    resp.clicked()
}

fn paint_orientation_popup(
    ctx: &egui::Context,
    anchor: Rect,
    tpl_ui: &mut TemplatesUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    paint_template_dropdown_shell(ctx, anchor, 128.0, 94.0, "ed_tpl_ori_pop", |ui, pop_r, bg| {
        for (idx, &opt) in TemplateOrientationFilter::ALL.iter().enumerate() {
            if paint_popup_option_row(
                ui,
                pop_r,
                idx,
                opt.label(),
                tpl_ui.orientation == opt,
                bg,
                cleartype_text,
                ("ed_tpl_ori_opt", idx),
            ) {
                tpl_ui.orientation = opt;
                tpl_ui.cat_scroll_y = 0.0;
                tpl_ui.open_popup = None;
            }
        }
    });
}

fn paint_clips_popup(
    ctx: &egui::Context,
    anchor: Rect,
    tpl_ui: &mut TemplatesUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    paint_template_dropdown_shell(
        ctx,
        anchor,
        178.0,
        266.0,
        "ed_tpl_clips_pop",
        |ui, pop_r, bg| {
            for (idx, &opt) in TemplateClipsFilter::PRESETS.iter().enumerate() {
                if paint_popup_option_row(
                    ui,
                    pop_r,
                    idx,
                    opt.preset_label(),
                    tpl_ui.clips == opt,
                    bg,
                    cleartype_text,
                    ("ed_tpl_clips_opt", idx),
                ) {
                    tpl_ui.clips = opt;
                    tpl_ui.cat_scroll_y = 0.0;
                    tpl_ui.open_popup = None;
                }
            }

            // Custom range row (`Custom`, followed by `[ min ] to [ max ]`) matching `f_060.png`.
            let custom_y = pop_r.min.y + 6.0 + (TemplateClipsFilter::PRESETS.len() as f32) * 28.0;
            let is_custom = matches!(tpl_ui.clips, TemplateClipsFilter::Custom { .. });
            let cust_r = Rect::from_min_size(
                Pos2::new(pop_r.min.x + 6.0, custom_y),
                Vec2::new(pop_r.width() - 12.0, 24.0),
            );
            let cresp = ui.interact(
                cust_r,
                egui::Id::NULL.with("ed_tpl_clips_custom_lbl"),
                Sense::click(),
            );
            if cresp.clicked() {
                let lo = tpl_ui.custom_min_text.trim().parse::<u16>().unwrap_or(0);
                let hi = tpl_ui.custom_max_text.trim().parse::<u16>().unwrap_or(0);
                tpl_ui.clips = TemplateClipsFilter::Custom { min: lo, max: hi };
            }
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(cust_r.min.x + 24.0, cust_r.center().y.round()),
                "Custom",
                11.0,
                if is_custom { CtWeight::Medium } else { CtWeight::Regular },
                if is_custom {
                    rgb(EditorPalette::BRAND_CYAN)
                } else {
                    Color32::from_rgb(0xD8, 0xDA, 0xDE)
                },
                bg,
            );

            let input_y = custom_y + 26.0;
            let box_w = 56.0_f32;
            let min_box = Rect::from_min_size(Pos2::new(pop_r.min.x + 22.0, input_y), Vec2::new(box_w, 22.0));
            let max_box =
                Rect::from_min_size(Pos2::new(pop_r.max.x - 16.0 - box_w, input_y), Vec2::new(box_w, 22.0));
            let box_bg = Color32::from_rgb(0x1E, 0x1E, 0x22);
            ui.painter().rect_filled(min_box, CornerRadius::same(4), box_bg);
            ui.painter().rect_filled(max_box, CornerRadius::same(4), box_bg);

            let mut changed = false;
            changed |= ui
                .put(
                    min_box.shrink2(Vec2::new(4.0, 2.0)),
                    egui::TextEdit::singleline(&mut tpl_ui.custom_min_text)
                        .font(FontId::new(10.5, FontFamily::Proportional))
                        .text_color(Color32::WHITE)
                        .frame(egui::Frame::NONE)
                        .id_salt("ed_tpl_cust_min"),
                )
                .changed();
            cleartype_text.paint_center_w(
                ui,
                Pos2::new((min_box.max.x + max_box.min.x) * 0.5, min_box.center().y),
                "to",
                10.5,
                CtWeight::Regular,
                rgb(EditorPalette::TEXT_MUTED),
                bg,
            );
            changed |= ui
                .put(
                    max_box.shrink2(Vec2::new(4.0, 2.0)),
                    egui::TextEdit::singleline(&mut tpl_ui.custom_max_text)
                        .font(FontId::new(10.5, FontFamily::Proportional))
                        .text_color(Color32::WHITE)
                        .frame(egui::Frame::NONE)
                        .id_salt("ed_tpl_cust_max"),
                )
                .changed();
            if changed {
                let lo = tpl_ui.custom_min_text.trim().parse::<u16>().unwrap_or(0);
                let hi = tpl_ui.custom_max_text.trim().parse::<u16>().unwrap_or(0);
                tpl_ui.clips = TemplateClipsFilter::Custom { min: lo, max: hi };
                tpl_ui.cat_scroll_y = 0.0;
            }
        },
    );
}

fn paint_duration_popup(
    ctx: &egui::Context,
    anchor: Rect,
    tpl_ui: &mut TemplatesUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    paint_template_dropdown_shell(ctx, anchor, 148.0, 180.0, "ed_tpl_dur_pop", |ui, pop_r, bg| {
        for (idx, &opt) in TemplateDurationFilter::ALL.iter().enumerate() {
            if paint_popup_option_row(
                ui,
                pop_r,
                idx,
                opt.label(),
                tpl_ui.duration == opt,
                bg,
                cleartype_text,
                ("ed_tpl_dur_opt", idx),
            ) {
                tpl_ui.duration = opt;
                tpl_ui.cat_scroll_y = 0.0;
                tpl_ui.open_popup = None;
            }
        }
    });
}

/// Renders CapCut 10.0 2-column portrait `Templates` card grid (`Featured` badge,
/// `☆/★` bookmark into `Yours`, `[⬇]` / cyan `[+]` apply trigger, clip/duration metadata).
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_template_card_grid(
    ui: &mut egui::Ui,
    body_r: Rect,
    items: &[&'static TemplateItemSpec],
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
    let gap = TemplatePanelMetrics::CARD_GAP;
    let cols = 2usize;
    let card_w = (((body_r.width() - gap * ((cols - 1) as f32)) / (cols as f32)).floor()).clamp(
        TemplatePanelMetrics::CARD_MIN_WIDTH,
        TemplatePanelMetrics::CARD_MAX_WIDTH,
    );
    let card_h = (card_w * TemplatePanelMetrics::CARD_HEIGHT_RATIO).round();
    let row_pitch = card_h
        + TemplatePanelMetrics::CARD_TITLE_TOP_GAP
        + TemplatePanelMetrics::CARD_TITLE_HEIGHT
        + TemplatePanelMetrics::CARD_ROW_SPACING;
    let rows = items.len().div_ceil(cols);
    let total_h = (rows as f32) * row_pitch + 4.0;
    let max_scroll = (total_h - body_r.height()).max(0.0);
    update_grid_scroll(ui, body_r, total_h, scroll_y);

    let mut preview_clicked: Option<String> = None;
    let mut toggle_save: Option<&'static TemplateItemSpec> = None;
    let mut apply_spec: Option<&'static TemplateItemSpec> = None;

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
                Pos2::new(
                    thumb_r.min.x,
                    thumb_r.max.y + TemplatePanelMetrics::CARD_TITLE_TOP_GAP,
                ),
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

            let card_hit = thumb_r.intersect(body_r);
            let resp = if card_hit.is_positive() {
                ui.interact(card_hit, egui::Id::NULL.with((id_salt, spec.id)), Sense::click())
            } else {
                ui.interact(
                    Rect::NOTHING,
                    egui::Id::NULL.with((id_salt, spec.id)),
                    Sense::hover(),
                )
            };
            let star_hit = star_r.intersect(body_r);
            let sresp = if star_hit.is_positive() {
                ui.interact(
                    star_hit,
                    egui::Id::NULL.with((id_salt, "star", spec.id)),
                    Sense::click(),
                )
            } else {
                ui.interact(
                    Rect::NOTHING,
                    egui::Id::NULL.with((id_salt, "star", spec.id)),
                    Sense::hover(),
                )
            };
            let act_hit = act_r.intersect(body_r);
            let aresp = if act_hit.is_positive() {
                ui.interact(
                    act_hit,
                    egui::Id::NULL.with((id_salt, "act", spec.id)),
                    Sense::click(),
                )
            } else {
                ui.interact(
                    Rect::NOTHING,
                    egui::Id::NULL.with((id_salt, "act", spec.id)),
                    Sense::hover(),
                )
            };

            let hovered = resp.hovered() || sresp.hovered() || aresp.hovered();
            if hovered {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if sresp.clicked() {
                toggle_save = Some(spec);
            } else if aresp.clicked() {
                apply_spec = Some(spec);
            } else if resp.clicked() {
                state.mark_template_downloaded(spec.id);
                preview_clicked = Some(spec.id.to_owned());
            }

            paint_template_raster_thumbnail(ui, thumb_r, spec, uv);
            paint_template_poster_text_and_badges(ui.painter(), thumb_r, spec);

            let is_selected = selected_id == Some(spec.id);
            let is_saved = state.is_template_saved(spec.id);
            let downloaded = state.is_template_downloaded(spec.id);
            if hovered || is_selected {
                ui.painter().rect_stroke(
                    thumb_r,
                    CornerRadius::same(TemplatePanelMetrics::CARD_CORNER_RADIUS),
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
                hovered || is_saved,
                is_saved,
                downloaded,
                hovered,
                is_selected,
                aresp.hovered(),
            );

            // Title + metadata below portrait card.
            let title_fg = if is_selected {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                Color32::from_rgb(0xE2, 0xE2, 0xE6)
            };
            let disp_title = fit_label_middle_ellipsis(
                ui,
                cleartype_text,
                spec.title,
                TemplatePanelMetrics::CARD_CAPTION_FONT_SIZE,
                CtWeight::Regular,
                title_fg,
                panel_bg,
                card_w - 42.0,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(title_r.min.x + 1.0, title_r.center().y.round()),
                &disp_title,
                TemplatePanelMetrics::CARD_CAPTION_FONT_SIZE,
                CtWeight::Regular,
                title_fg,
                panel_bg,
            );
            let meta_txt = format!("{}c {}s", spec.clip_count, spec.duration_secs.round() as u32);
            let muted = rgb(EditorPalette::TEXT_MUTED);
            let meta_w = cleartype_text.measure_width(
                ui,
                &meta_txt,
                9.5,
                CtWeight::Regular,
                muted,
                panel_bg,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((title_r.max.x - 1.0 - meta_w).max(title_r.min.x), title_r.center().y.round()),
                &meta_txt,
                9.5,
                CtWeight::Regular,
                muted,
                panel_bg,
            );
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

    if max_scroll > 0.0 && (ui.rect_contains_pointer(body_r) || *scroll_y > 0.5) {
        let track_h = (body_r.height() - 10.0).max(20.0);
        let thumb_h = (track_h * (body_r.height() / total_h)).max(24.0);
        let ratio = (*scroll_y / max_scroll).clamp(0.0, 1.0);
        let ty = body_r.min.y + 5.0 + (track_h - thumb_h) * ratio;
        ui.painter().rect_filled(
            Rect::from_min_size(Pos2::new(body_r.max.x + 6.0, ty), Vec2::new(3.0, thumb_h)),
            CornerRadius::same(2),
            Color32::from_rgb(0x4C, 0x4C, 0x52),
        );
    }

    if let Some(spec) = toggle_save {
        let added = state.toggle_saved_template(spec.id);
        let msg = if added {
            format!("Saved \"{}\" to Templates > Yours", spec.title)
        } else {
            format!("Removed \"{}\" from Yours", spec.title)
        };
        ui_state.show_toast(msg, now);
    } else if let Some(spec) = apply_spec {
        if let Some((_clip_id, slots)) = state.apply_template_to_timeline(
            spec.id,
            state.timeline_playhead_secs,
            media_import::local_time_hms(),
        ) {
            ui_state.show_toast(
                format!("Applied template \"{}\" ({slots} slots)", spec.title),
                now,
            );
        }
        preview_clicked = Some(spec.id.to_owned());
    }

    preview_clicked
}

/// Paints portrait poster typography and `Featured` pill overlay on top of the rasterized
/// CapCut 10.0 `Templates` thumbnail.
fn paint_template_poster_text_and_badges(
    painter: &egui::Painter,
    rect: Rect,
    spec: &TemplateItemSpec,
) {
    let c = rect.center();
    let [ar, ag, ab] = spec.accent_rgb;
    let accent = Color32::from_rgb(ar, ag, ab);

    if matches!(spec.style, TemplateVisualStyle::TransitSplitThree) {
        let strip_h = rect.height() / 3.0;
        for (i, word) in ["ONE", "TWO", "THREE"].iter().enumerate() {
            let cy = rect.min.y + strip_h * (i as f32 + 0.56);
            painter.text(
                Pos2::new(c.x + 1.0, cy + 1.0),
                Align2::CENTER_CENTER,
                *word,
                FontId::new(13.5, FontFamily::Proportional),
                Color32::from_rgba_unmultiplied(10, 12, 16, 175),
            );
            painter.text(
                Pos2::new(c.x, cy),
                Align2::CENTER_CENTER,
                *word,
                FontId::new(13.5, FontFamily::Proportional),
                Color32::WHITE,
            );
        }
    } else if !matches!(spec.style, TemplateVisualStyle::SplitHipHopCats) {
        painter.text(
            Pos2::new(c.x, rect.max.y - 34.0),
            Align2::CENTER_CENTER,
            spec.overlay_text,
            FontId::new(10.5, FontFamily::Proportional),
            accent,
        );
    }

    if spec.featured {
        let badge_x = if spec.pro { rect.min.x + 21.0 } else { rect.min.x + 6.0 };
        let feat_r = Rect::from_min_size(Pos2::new(badge_x, rect.min.y + 6.0), Vec2::new(48.0, 15.0));
        painter.rect_filled(
            feat_r,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(18, 20, 24, 195),
        );
        painter.text(
            feat_r.center(),
            Align2::CENTER_CENTER,
            "Featured",
            FontId::new(8.5, FontFamily::Proportional),
            Color32::from_rgb(0xE8, 0xEA, 0xEE),
        );
    }
}

/// Renders active CapCut 10.0 `Templates` frame composition, stylized headline, and
/// slot indicator pill in the Player preview when a template slot clip is active at `playhead_secs`.
pub(super) fn paint_player_active_template_overlay(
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
    let mut active: Option<(String, u16, u16, String, [u8; 3], [u8; 3], TemplateVisualStyle)> =
        None;
    for (clip, _asset) in state.active_visible_video_clips_at(playhead_secs) {
        if let Some(tpl) = &clip.meta.active_template {
            let spec = find_template_preset(&tpl.template_id);
            let bg = spec.map_or([24, 28, 40], |s| s.bg_rgb);
            let accent = spec.map_or([0, 224, 240], |s| s.accent_rgb);
            let style = spec.map_or(TemplateVisualStyle::EpicTransition, |s| s.style);
            active = Some((
                tpl.title.clone(),
                tpl.slot_index,
                tpl.total_slots,
                tpl.overlay_text.clone(),
                bg,
                accent,
                style,
            ));
        }
    }
    let Some((title, slot_idx, total_slots, overlay_text, [br, bg_c, bb], [ar, ag, ab], style)) =
        active
    else {
        return;
    };

    canvas_painter.rect_filled(
        base_rect,
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(br, bg_c, bb, 44),
    );
    canvas_painter.rect_stroke(
        base_rect.shrink(4.0),
        CornerRadius::same(4),
        Stroke::new(2.0, Color32::from_rgba_unmultiplied(ar, ag, ab, 175)),
        StrokeKind::Inside,
    );

    let guide_stroke = Stroke::new(1.2, Color32::from_rgba_unmultiplied(ar, ag, ab, 92));
    match style {
        TemplateVisualStyle::TransitSplitThree => {
            let y1 = base_rect.min.y + base_rect.height() / 3.0;
            let y2 = base_rect.min.y + (base_rect.height() * 2.0) / 3.0;
            canvas_painter.line_segment(
                [Pos2::new(base_rect.min.x + 6.0, y1), Pos2::new(base_rect.max.x - 6.0, y1)],
                guide_stroke,
            );
            canvas_painter.line_segment(
                [Pos2::new(base_rect.min.x + 6.0, y2), Pos2::new(base_rect.max.x - 6.0, y2)],
                guide_stroke,
            );
        }
        TemplateVisualStyle::SplitHipHopCats => {
            let mid_x = base_rect.center().x;
            canvas_painter.line_segment(
                [Pos2::new(mid_x, base_rect.min.y + 8.0), Pos2::new(mid_x, base_rect.max.y - 8.0)],
                guide_stroke,
            );
        }
        TemplateVisualStyle::PolaroidCollage => {
            canvas_painter.rect_stroke(
                base_rect.shrink2(Vec2::new(18.0, 14.0)),
                CornerRadius::same(3),
                guide_stroke,
                StrokeKind::Inside,
            );
        }
        TemplateVisualStyle::SeedanceMotion | TemplateVisualStyle::VelocitySync => {
            canvas_painter.circle_stroke(
                base_rect.center(),
                base_rect.width().min(base_rect.height()) * 0.34,
                guide_stroke,
            );
        }
        TemplateVisualStyle::RetroCinema => {
            let bar_h = (base_rect.height() * 0.11).clamp(8.0, 22.0);
            canvas_painter.rect_filled(
                Rect::from_min_size(base_rect.min, Vec2::new(base_rect.width(), bar_h)),
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(8, 10, 12, 165),
            );
            canvas_painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(base_rect.min.x, base_rect.max.y - bar_h),
                    Vec2::new(base_rect.width(), bar_h),
                ),
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(8, 10, 12, 165),
            );
        }
        TemplateVisualStyle::EpicTransition
        | TemplateVisualStyle::UrbanBeat
        | TemplateVisualStyle::DailyVlog
        | TemplateVisualStyle::CuteBeat => {}
    }

    if !overlay_text.is_empty() {
        let fg = Color32::from_rgb(ar, ag, ab);
        canvas_painter.text(
            Pos2::new(base_rect.center().x, base_rect.max.y - 42.0),
            Align2::CENTER_CENTER,
            &overlay_text,
            FontId::new(15.0, FontFamily::Proportional),
            fg,
        );
    }

    let badge = format!("TPL: {} ({slot_idx}/{total_slots})", title);
    let pill_bg = Color32::from_rgba_unmultiplied(16, 20, 26, 215);
    let fg = rgb(EditorPalette::BRAND_CYAN);
    let tw = cleartype_text.measure_width(ui, &badge, 10.0, CtWeight::Medium, fg, pill_bg);
    let badge_w = (tw + 14.0).min(base_rect.width() - 16.0).max(40.0);
    let badge_r = Rect::from_min_size(
        Pos2::new(
            (base_rect.max.x - badge_w - 8.0).max(base_rect.min.x + 8.0),
            (base_rect.max.y - 26.0).max(base_rect.min.y + 8.0),
        ),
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

/// Renders an inline `Template` strip inside the right-hand Video Inspector when the selected
/// clip belongs to an active template slot, allowing one-click detach (`×`) with undo/redo.
pub(crate) fn render_active_template_inspector_strip(
    ui: &mut egui::Ui,
    body_rect: Rect,
    state: &mut EditorWorkspaceState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
) -> Rect {
    let Some((clip_id, title, slot_idx, total_slots)) = state
        .selected_timeline_clip()
        .and_then(|c| {
            c.meta
                .active_template
                .as_ref()
                .map(|t| (c.id, t.title.clone(), t.slot_index, t.total_slots))
        })
    else {
        return body_rect;
    };
    if body_rect.height() < 54.0 {
        return body_rect;
    }

    let card_r = Rect::from_min_size(
        Pos2::new((body_rect.min.x + 12.0).round(), (body_rect.min.y + 8.0).round()),
        Vec2::new((body_rect.width() - 24.0).max(80.0).round(), 36.0),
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
    let row_y = card_r.center().y.round();
    let tag_txt = "Template";
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(card_r.min.x + 10.0, row_y),
        tag_txt,
        10.5,
        CtWeight::SemiBold,
        cyan,
        card_bg,
    );
    let tag_w = cleartype_text.measure_width(ui, tag_txt, 10.5, CtWeight::SemiBold, cyan, card_bg);

    let rm_r = Rect::from_min_size(
        Pos2::new((card_r.max.x - 24.0).round(), (row_y - 9.0).round()),
        Vec2::splat(18.0),
    );
    let rm_resp = ui.interact(rm_r, egui::Id::NULL.with("ed_insp_tpl_remove"), Sense::click());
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

    let label_txt = format!("{title} ({slot_idx}/{total_slots})");
    let title_x = (card_r.min.x + 10.0 + tag_w + 8.0).round();
    let max_title_w = (rm_r.min.x - 6.0 - title_x).max(24.0);
    let disp = fit_label_ellipsis(
        ui,
        cleartype_text,
        &label_txt,
        10.5,
        CtWeight::Medium,
        rgb(EditorPalette::TEXT_PRIMARY),
        card_bg,
        max_title_w,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(title_x, row_y),
        &disp,
        10.5,
        CtWeight::Medium,
        rgb(EditorPalette::TEXT_PRIMARY),
        card_bg,
    );

    if rm_resp.clicked() {
        state.remove_template_from_clip(clip_id);
    }

    let _ = panel_bg;
    Rect::from_min_max(Pos2::new(body_rect.min.x, (card_r.max.y + 4.0).round()), body_rect.max)
}
