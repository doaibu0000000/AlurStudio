//! CapCut 10.0 Panel 1 `Effects` tab (`MediaMainTab::Effects`):
//! Left navigation tree (`Favorites`, `Video effects` [28 categories], `Body effects` [17 categories])
//! and right-hand view dispatcher.

use capcut_core::editor::{
    EditorPalette, EffectPanelMetrics, EffectsCategoryAccent, EffectsTreeChild, EffectsTreeGroup,
    EffectsTreeSelection,
};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use timeline::{
    EditorWorkspaceState, EffectItemSpec, EffectVisualMotif, EffectsCatalogKind,
    all_effect_presets, filter_effects_catalog,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::media_import;
use super::text_yours_ui::{
    fit_label_ellipsis, fit_label_middle_ellipsis, paint_catalog_card_overlay_controls_styled,
    paint_commercial_filter_button_with_flag, paint_commercial_filter_popup,
    paint_empty_search_reset_cta, paint_favorites_empty_with_cta, paint_panel_search_box,
    paint_vertical_scroll_fade, update_grid_scroll, CatalogProBadgeStyle,
};
use super::{paint_small_chevron, EditorIconTextures, EditorUiState};

/// Persistent ephemeral UI state for CapCut 10.0 Panel 1 `Effects` tab.
#[derive(Clone, Default)]
pub(super) struct EffectsUiState {
    pub search_query: String,
    pub fav_kind_tab: usize,
    pub fav_scroll_y: f32,
    pub fav_commercial_only: bool,
    pub fav_filter_open: bool,
    pub video_commercial_only: bool,
    pub video_filter_open: bool,
    pub video_scroll_y: f32,
    pub body_commercial_only: bool,
    pub body_filter_open: bool,
    pub body_scroll_y: f32,
    pub selected_preview_id: Option<String>,
    pub last_synced_clip_id: Option<u64>,
    pub last_synced_fx_title: Option<String>,
}

/// Temp storage ID for `EffectsUiState` (used by editor & deterministic UI tests).
pub(super) fn effects_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_effects_ui_state")
}

/// Renders CapCut 10.0 Panel 1 `Effects` left navigation tree (`Favorites`, `Video effects`, `Body effects`).
pub(super) fn show_effects_left_tree(
    ui: &mut egui::Ui,
    tree_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
) {
    let mut tree_row_count: usize = 0;
    for &g in EffectsTreeGroup::ALL {
        tree_row_count += 1;
        if state.is_effects_group_expanded(g) {
            tree_row_count += g.children().len();
        }
    }
    let tree_content_h = EffectPanelMetrics::TREE_TOP_PADDING
        + (tree_row_count as f32) * EffectPanelMetrics::TREE_ROW_PITCH
        + 8.0;
    let tree_max_scroll = (tree_content_h - tree_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| tree_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            ui_state.effects_tree_scroll_y =
                (ui_state.effects_tree_scroll_y - dy).clamp(0.0, tree_max_scroll);
        }
    } else {
        ui_state.effects_tree_scroll_y = ui_state.effects_tree_scroll_y.clamp(0.0, tree_max_scroll);
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(tree_rect), |ui| {
        ui.set_clip_rect(tree_rect);
        let row_x = (tree_rect.min.x + 8.0).round();
        let row_w = (tree_rect.width() - 16.0).max(40.0);
        let sticky_body_y = (tree_rect.max.y - EffectPanelMetrics::TREE_ROW_HEIGHT - 8.0).round();
        let pin_body_group = tree_max_scroll > 0.0
            && !state.is_effects_group_expanded(EffectsTreeGroup::BodyEffects);
        let list_clip_rect = if pin_body_group {
            Rect::from_min_max(tree_rect.min, Pos2::new(tree_rect.max.x, sticky_body_y - 2.0))
        } else {
            tree_rect
        };
        let mut y = (tree_rect.min.y + EffectPanelMetrics::TREE_TOP_PADDING
            - ui_state.effects_tree_scroll_y)
            .round();

        for &group in EffectsTreeGroup::ALL {
            let is_sticky_body = pin_body_group && group == EffectsTreeGroup::BodyEffects;
            let row_y = if is_sticky_body { sticky_body_y } else { y };
            let active_clip = if is_sticky_body { tree_rect } else { list_clip_rect };
            let expanded = state.is_effects_group_expanded(group);
            let group_rect = Rect::from_min_size(
                Pos2::new(row_x, row_y),
                Vec2::new(row_w, EffectPanelMetrics::TREE_ROW_HEIGHT),
            );
            let hit = group_rect.intersect(active_clip);
            let resp = if hit.is_positive() {
                ui.interact(
                    hit,
                    egui::Id::NULL.with(("ed_fx_grp", group as usize)),
                    Sense::click(),
                )
            } else {
                ui.interact(
                    Rect::NOTHING,
                    egui::Id::NULL.with(("ed_fx_grp", group as usize)),
                    Sense::hover(),
                )
            };
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                state.click_effects_group(group);
            }
            if is_sticky_body {
                let fade_top = (sticky_body_y - EffectPanelMetrics::TREE_SCROLL_FADE_HEIGHT)
                    .max(tree_rect.min.y);
                paint_vertical_scroll_fade(
                    ui.painter(),
                    tree_rect.min.x,
                    tree_rect.max.x,
                    fade_top,
                    sticky_body_y,
                    6,
                    245.0,
                    panel_bg,
                );
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        Pos2::new(tree_rect.min.x, sticky_body_y - 2.0),
                        tree_rect.max,
                    ),
                    CornerRadius::ZERO,
                    panel_bg,
                );
            }
            let group_bg = if resp.hovered() {
                Color32::from_rgb(0x45, 0x45, 0x48)
            } else {
                rgb(EditorPalette::TREE_GROUP_BG)
            };
            ui.painter()
                .rect_filled(group_rect, CornerRadius::same(4), group_bg);
            let is_group_active = state.is_effects_group_active(group);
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
                EffectPanelMetrics::TREE_FONT_SIZE,
                weight,
                text_fg,
                group_bg,
                max_lbl_w,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(group_rect.min.x + 8.0, group_rect.center().y.round()),
                &disp_lbl,
                EffectPanelMetrics::TREE_FONT_SIZE,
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

            if !is_sticky_body {
                y += EffectPanelMetrics::TREE_ROW_PITCH;
            }

            if expanded {
                for &child in group.children() {
                    let child_rect = Rect::from_min_size(
                        Pos2::new(row_x, y),
                        Vec2::new(row_w, EffectPanelMetrics::TREE_ROW_HEIGHT),
                    );
                    let chit = child_rect.intersect(list_clip_rect);
                    let cresp = if chit.is_positive() {
                        ui.interact(
                            chit,
                            egui::Id::NULL.with(("ed_fx_child", child as usize)),
                            Sense::click(),
                        )
                    } else {
                        ui.interact(
                            Rect::NOTHING,
                            egui::Id::NULL.with(("ed_fx_child", child as usize)),
                            Sense::hover(),
                        )
                    };
                    let selected =
                        state.selected_effects_nav == EffectsTreeSelection::GroupChild(group, child);
                    if cresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if cresp.clicked() {
                        state.select_effects_child(group, child);
                    }
                    let cbg = if cresp.hovered() {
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
                    let cy = child_rect.center().y.round();
                    let prefix_w = if matches!(accent, EffectsCategoryAccent::SparklePrefix) {
                        13.0
                    } else {
                        0.0
                    };
                    let suffix_pad = if matches!(
                        accent,
                        EffectsCategoryAccent::FireworksSuffix | EffectsCategoryAccent::ProGemSuffix
                    ) {
                        20.0
                    } else {
                        10.0
                    };
                    let label_x = child_rect.min.x + 8.0 + prefix_w;
                    let cmax_w = (child_rect.width() - 8.0 - prefix_w - suffix_pad).max(24.0);
                    let cdisp = fit_label_ellipsis(
                        ui,
                        cleartype_text,
                        child.label(),
                        EffectPanelMetrics::TREE_FONT_SIZE,
                        cweight,
                        cfg,
                        cbg,
                        cmax_w,
                    );
                    let txt_w = cleartype_text.measure_width(
                        ui,
                        &cdisp,
                        EffectPanelMetrics::TREE_FONT_SIZE,
                        cweight,
                        cfg,
                        cbg,
                    );
                    if matches!(accent, EffectsCategoryAccent::SparklePrefix) {
                        paint_effects_sparkle_prefix(
                            ui.painter(),
                            Pos2::new(child_rect.min.x + 12.5, cy),
                        );
                    }
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(label_x, cy),
                        &cdisp,
                        EffectPanelMetrics::TREE_FONT_SIZE,
                        cweight,
                        cfg,
                        cbg,
                    );
                    match accent {
                        EffectsCategoryAccent::FireworksSuffix => {
                            let badge_x =
                                (label_x + txt_w + 8.0).min(child_rect.max.x - 12.0);
                            paint_effects_fireworks_badge(ui.painter(), Pos2::new(badge_x, cy));
                        }
                        EffectsCategoryAccent::ProGemSuffix => {
                            let badge_x =
                                (label_x + txt_w + 8.0).min(child_rect.max.x - 12.0);
                            ui.painter().circle_filled(
                                Pos2::new(badge_x, cy),
                                3.4,
                                Color32::from_rgb(168, 116, 244),
                            );
                        }
                        EffectsCategoryAccent::None | EffectsCategoryAccent::SparklePrefix => {}
                    }
                    y += EffectPanelMetrics::TREE_ROW_PITCH;
                }
            }
        }

        if tree_max_scroll > 0.0 {
            let track_top = tree_rect.min.y + EffectPanelMetrics::TREE_TOP_PADDING;
            let track_bot = if pin_body_group {
                sticky_body_y - 6.0
            } else {
                tree_rect.max.y - 8.0
            };
            let track_h = (track_bot - track_top).max(24.0);
            let thumb_h = (track_h * (tree_rect.height() / tree_content_h)).max(36.0);
            let ratio = ui_state.effects_tree_scroll_y / tree_max_scroll;
            let ty = track_top + (track_h - thumb_h) * ratio;
            let sb = Rect::from_min_size(
                Pos2::new(tree_rect.max.x - 6.5, ty.round()),
                Vec2::new(5.0, thumb_h.round()),
            );
            ui.painter()
                .rect_filled(sb, CornerRadius::same(3), Color32::from_rgb(0x6C, 0x6C, 0x72));
        }
    });
}

/// Golden double-star sparkle prefix rendered left of `Magic cutout`.
fn paint_effects_sparkle_prefix(painter: &egui::Painter, center: Pos2) {
    let gold = Color32::from_rgb(248, 198, 66);
    let soft_gold = Color32::from_rgb(255, 224, 128);
    let main_pts = vec![
        Pos2::new(center.x + 1.0, center.y - 4.8),
        Pos2::new(center.x + 2.3, center.y - 1.2),
        Pos2::new(center.x + 5.6, center.y),
        Pos2::new(center.x + 2.3, center.y + 1.2),
        Pos2::new(center.x + 1.0, center.y + 4.8),
        Pos2::new(center.x - 0.3, center.y + 1.2),
        Pos2::new(center.x - 3.6, center.y),
        Pos2::new(center.x - 0.3, center.y - 1.2),
    ];
    painter.add(egui::Shape::convex_polygon(main_pts, gold, Stroke::NONE));
    painter.circle_filled(Pos2::new(center.x - 3.2, center.y - 3.0), 1.3, soft_gold);
    painter.circle_filled(Pos2::new(center.x - 3.0, center.y + 3.2), 1.0, gold);
}

/// Purple-gold square starburst icon rendered right of `New Year`.
fn paint_effects_fireworks_badge(painter: &egui::Painter, center: Pos2) {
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

/// Top-level content dispatcher for CapCut 10.0 Panel 1 `Effects` tab.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_effects_panel_content(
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
    let id = effects_ui_state_id();
    let mut fx_ui = ui
        .ctx()
        .data(|d| d.get_temp::<EffectsUiState>(id))
        .unwrap_or_default();
    sync_effects_preview_selection_with_selected_clip(state, &mut fx_ui);

    let selection = state.selected_effects_nav;
    let body = Rect::from_min_max(
        Pos2::new(
            content_rect.min.x + 14.0,
            content_rect.min.y + EffectPanelMetrics::PANEL_TOP_PADDING,
        ),
        Pos2::new(content_rect.max.x - 14.0, content_rect.max.y - 12.0),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
        ui.set_clip_rect(content_rect);
        match selection {
            EffectsTreeSelection::Favorites => {
                show_effects_favorites_view(
                    ui,
                    body,
                    state,
                    ui_state,
                    &mut fx_ui,
                    editor_icons,
                    cleartype_text,
                    panel_bg,
                    uv,
                    now,
                );
            }
            EffectsTreeSelection::GroupChild(EffectsTreeGroup::VideoEffects, child) => {
                show_video_effects_browser(
                    ui,
                    body,
                    content_rect.max.y - 8.0,
                    child,
                    state,
                    ui_state,
                    &mut fx_ui,
                    editor_icons,
                    cleartype_text,
                    panel_bg,
                    uv,
                    now,
                );
            }
            EffectsTreeSelection::GroupChild(EffectsTreeGroup::BodyEffects, child) => {
                show_body_effects_browser(
                    ui,
                    body,
                    content_rect.max.y - 8.0,
                    child,
                    state,
                    ui_state,
                    &mut fx_ui,
                    editor_icons,
                    cleartype_text,
                    panel_bg,
                    uv,
                    now,
                );
            }
            EffectsTreeSelection::GroupChild(EffectsTreeGroup::Favorites, _) => {}
        }
    });

    ui.ctx().data_mut(|d| d.insert_temp(id, fx_ui));
}

/// Renders the `Effects > Video effects` category grid with search bar, `Commercial` filter,
/// empty-filter reset CTA, and live effect cards.
#[allow(clippy::too_many_arguments)]
fn show_video_effects_browser(
    ui: &mut egui::Ui,
    body: Rect,
    bottom_y: f32,
    child: EffectsTreeChild,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    fx_ui: &mut EffectsUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    show_effects_catalog_browser(
        ui,
        body,
        bottom_y,
        EffectsCatalogKind::Video,
        child,
        state,
        ui_state,
        &mut fx_ui.search_query,
        &mut fx_ui.video_commercial_only,
        &mut fx_ui.video_filter_open,
        &mut fx_ui.video_scroll_y,
        &mut fx_ui.selected_preview_id,
        editor_icons,
        cleartype_text,
        panel_bg,
        uv,
        now,
        "ed_fx_video_search",
        "ed_fx_video_flt_btn",
        "ed_fx_video_flt_pop",
        "ed_fx_video_grid",
    );
}

/// Renders the `Effects > Body effects` category grid (`Trending` .. `Selfie` .. `Image`)
/// via the shared CapCut category browser with Commercial filter and live apply.
#[allow(clippy::too_many_arguments)]
fn show_body_effects_browser(
    ui: &mut egui::Ui,
    body: Rect,
    bottom_y: f32,
    child: EffectsTreeChild,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    fx_ui: &mut EffectsUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    show_effects_catalog_browser(
        ui,
        body,
        bottom_y,
        EffectsCatalogKind::Body,
        child,
        state,
        ui_state,
        &mut fx_ui.search_query,
        &mut fx_ui.body_commercial_only,
        &mut fx_ui.body_filter_open,
        &mut fx_ui.body_scroll_y,
        &mut fx_ui.selected_preview_id,
        editor_icons,
        cleartype_text,
        panel_bg,
        uv,
        now,
        "ed_fx_body_search",
        "ed_fx_body_flt_btn",
        "ed_fx_body_flt_pop",
        "ed_fx_body_grid",
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn show_effects_catalog_browser(
    ui: &mut egui::Ui,
    body: Rect,
    bottom_y: f32,
    kind: EffectsCatalogKind,
    child: EffectsTreeChild,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    search_query: &mut String,
    commercial_only: &mut bool,
    filter_open: &mut bool,
    scroll_y: &mut f32,
    selected_preview_id: &mut Option<String>,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
    search_salt: &'static str,
    filter_btn_salt: &'static str,
    filter_pop_salt: &'static str,
    grid_salt: &'static str,
) {
    let search_r = Rect::from_min_size(
        body.min,
        Vec2::new(body.width(), EffectPanelMetrics::SEARCH_BOX_HEIGHT),
    );
    paint_panel_search_box(
        ui,
        search_r,
        search_query,
        "People are searching Retro",
        editor_icons.media_bar_search.id(),
        cleartype_text,
        uv,
        search_salt,
    );

    let q = search_query.trim().to_owned();
    let category_filter = if q.is_empty() { Some(child) } else { None };
    let items = filter_effects_catalog(Some(kind), category_filter, &q, *commercial_only);

    let header_top = (search_r.max.y + EffectPanelMetrics::GRID_TOP_SPACING).round();
    let heading_y = (header_top + 11.0).round();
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
        *commercial_only,
        filter_open,
        filter_btn_salt,
    );
    if *filter_open {
        paint_commercial_filter_popup(
            ui.ctx(),
            flt_r,
            commercial_only,
            filter_open,
            cleartype_text,
            filter_pop_salt,
        );
    }

    let grid_right = (body.max.x - EffectPanelMetrics::CARD_GRID_RIGHT_GAP)
        .max(body.min.x + 220.0)
        .min(body.max.x);
    let grid_r = Rect::from_min_max(
        Pos2::new(body.min.x, (header_top + 26.0).round()),
        Pos2::new(grid_right, bottom_y),
    );
    if !grid_r.is_positive() {
        return;
    }

    if items.is_empty() {
        if paint_empty_search_reset_cta(
            ui,
            grid_r,
            "No matching effects. Clear search/filter",
            egui::Id::NULL.with((grid_salt, "empty_reset")),
            cleartype_text,
            panel_bg,
        ) {
            search_query.clear();
            *commercial_only = false;
            *scroll_y = 0.0;
        }
    } else if let Some(clicked_id) = paint_effect_card_grid(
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
        scroll_y,
        selected_preview_id.as_deref(),
        grid_salt,
    ) {
        *selected_preview_id = Some(clicked_id);
    }
}

#[allow(clippy::too_many_arguments)]
fn show_effects_favorites_view(
    ui: &mut egui::Ui,
    body: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    fx_ui: &mut EffectsUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    let pill_y = body.min.y;
    let mut px = body.min.x;
    for (idx, label) in [(0usize, "Video effects"), (1usize, "Body effects")] {
        let pill_r = Rect::from_min_size(Pos2::new(px, pill_y), Vec2::new(92.0, 24.0));
        let presp = ui.interact(
            pill_r,
            egui::Id::NULL.with(("ed_fx_fav_pill", idx)),
            Sense::click(),
        );
        if presp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if presp.clicked() {
            fx_ui.fav_kind_tab = idx;
            fx_ui.fav_scroll_y = 0.0;
        }
        let active = fx_ui.fav_kind_tab == idx;
        let bg = if active {
            Color32::from_rgb(0x36, 0x38, 0x3E)
        } else if presp.hovered() {
            Color32::from_rgb(0x2A, 0x2C, 0x31)
        } else {
            Color32::from_rgb(0x23, 0x25, 0x29)
        };
        let fg = if active {
            rgb(EditorPalette::TEXT_PRIMARY)
        } else {
            rgb(EditorPalette::TEXT_SECONDARY)
        };
        ui.painter().rect_filled(pill_r, CornerRadius::same(12), bg);
        cleartype_text.paint_center_w(
            ui,
            pill_r.center(),
            label,
            10.5,
            if active { CtWeight::Medium } else { CtWeight::Regular },
            fg,
            bg,
        );
        px += 100.0;
    }

    let flt_r = paint_commercial_filter_button_with_flag(
        ui,
        body.max.x,
        pill_y,
        fx_ui.fav_commercial_only,
        &mut fx_ui.fav_filter_open,
        "ed_fx_fav_flt_btn",
    );
    if fx_ui.fav_filter_open {
        paint_commercial_filter_popup(
            ui.ctx(),
            flt_r,
            &mut fx_ui.fav_commercial_only,
            &mut fx_ui.fav_filter_open,
            cleartype_text,
            "ed_fx_fav_flt_pop",
        );
    }

    let list_r = Rect::from_min_max(Pos2::new(body.min.x, pill_y + 34.0), body.max);
    let target_kind = if fx_ui.fav_kind_tab == 1 {
        EffectsCatalogKind::Body
    } else {
        EffectsCatalogKind::Video
    };
    let fav_items: Vec<&'static EffectItemSpec> = all_effect_presets()
        .filter(|spec| {
            spec.kind == target_kind
                && state.is_effect_favorite(spec.id)
                && (!fx_ui.fav_commercial_only || spec.commercial_free)
        })
        .collect();

    if fav_items.is_empty() {
        let cta_lbl = if fx_ui.fav_kind_tab == 1 {
            "View body effects"
        } else {
            "View video effects"
        };
        if paint_favorites_empty_with_cta(
            ui,
            list_r,
            cleartype_text,
            panel_bg,
            cta_lbl,
            "ed_fx_fav_cta",
        ) {
            if fx_ui.fav_kind_tab == 1 {
                state.select_effects_child(
                    EffectsTreeGroup::BodyEffects,
                    EffectsTreeChild::BodyTrending,
                );
            } else {
                state.select_effects_child(
                    EffectsTreeGroup::VideoEffects,
                    EffectsTreeChild::VideoTrending,
                );
            }
        }
    } else if list_r.is_positive() {
        if let Some(clicked_id) = paint_effect_card_grid(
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
            &mut fx_ui.fav_scroll_y,
            fx_ui.selected_preview_id.as_deref(),
            "ed_fx_fav_grid",
        ) {
            fx_ui.selected_preview_id = Some(clicked_id);
        }
    }
}

/// Synchronizes the `Effects` card grid preview highlight when the selected timeline clip's
/// primary active effect changes.
fn sync_effects_preview_selection_with_selected_clip(
    state: &EditorWorkspaceState,
    fx_ui: &mut EffectsUiState,
) {
    let cur = state.selected_timeline_clip().and_then(|c| {
        c.meta
            .active_effects
            .last()
            .map(|title| (c.id, title.clone()))
    });
    match cur {
        Some((clip_id, fx_title)) => {
            if fx_ui.last_synced_clip_id != Some(clip_id)
                || fx_ui.last_synced_fx_title.as_deref() != Some(fx_title.as_str())
            {
                if let Some(spec) =
                    all_effect_presets().find(|spec| spec.title.eq_ignore_ascii_case(&fx_title))
                {
                    fx_ui.selected_preview_id = Some(spec.id.to_owned());
                }
                fx_ui.last_synced_clip_id = Some(clip_id);
                fx_ui.last_synced_fx_title = Some(fx_title);
            }
        }
        None => {
            if fx_ui.last_synced_clip_id.is_some() {
                fx_ui.last_synced_clip_id = None;
                fx_ui.last_synced_fx_title = None;
            }
        }
    }
}

/// Shared 3-column CapCut `Effects` thumbnail grid with card artwork, title row,
/// `Pro` badge, hover `☆/★` favorite star, and `[⬇]` / cyan `[+]` apply trigger.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_effect_card_grid(
    ui: &mut egui::Ui,
    body_r: Rect,
    items: &[&'static EffectItemSpec],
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
    let gap = EffectPanelMetrics::GRID_ALIGNED_GAP;
    let cols = 3usize;
    let card_w = (((body_r.width() - gap * ((cols - 1) as f32)) / (cols as f32)).floor()).clamp(
        EffectPanelMetrics::CARD_MIN_SIZE,
        EffectPanelMetrics::CARD_MAX_SIZE,
    );
    let card_h = (card_w * EffectPanelMetrics::CARD_HEIGHT_RATIO).round();
    let row_pitch = card_h
        + EffectPanelMetrics::CARD_TITLE_TOP_GAP
        + EffectPanelMetrics::CARD_TITLE_HEIGHT
        + EffectPanelMetrics::CARD_ROW_SPACING;
    let rows = items.len().div_ceil(cols);
    let total_h = (rows as f32) * row_pitch + 4.0;
    let max_scroll = (total_h - body_r.height()).max(0.0);
    update_grid_scroll(ui, body_r, total_h, scroll_y);

    let mut preview_clicked: Option<String> = None;
    let mut toggle_fav: Option<&'static EffectItemSpec> = None;
    let mut apply_spec: Option<&'static EffectItemSpec> = None;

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
                    thumb_r.max.y + EffectPanelMetrics::CARD_TITLE_TOP_GAP,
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
            paint_effect_thumbnail(ui.painter(), thumb_r, spec);

            if hovered || is_selected {
                ui.painter().rect_stroke(
                    thumb_r,
                    CornerRadius::same(EffectPanelMetrics::CARD_CORNER_RADIUS),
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
                state.is_effect_favorite(spec.id),
                state.is_effect_downloaded(spec.id),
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
                EffectPanelMetrics::CARD_CAPTION_FONT_SIZE,
                CtWeight::Regular,
                title_fg,
                panel_bg,
                card_w,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(title_r.min.x, title_r.center().y.round()),
                &title_disp,
                EffectPanelMetrics::CARD_CAPTION_FONT_SIZE,
                CtWeight::Regular,
                title_fg,
                panel_bg,
            );

            if star_resp.clicked() {
                toggle_fav = Some(spec);
            } else if act_resp.clicked() || card_resp.double_clicked() {
                apply_spec = Some(spec);
            } else if card_resp.clicked() {
                state.mark_effect_downloaded(spec.id);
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

    if max_scroll > 0.0 && (ui.rect_contains_pointer(body_r) || *scroll_y > 0.5) {
        let track_h = (body_r.height() - 12.0).max(20.0);
        let thumb_h = (track_h * (body_r.height() / total_h)).max(20.0);
        let ratio = (*scroll_y / max_scroll).clamp(0.0, 1.0);
        let ty = body_r.min.y + 6.0 + (track_h - thumb_h) * ratio;
        let sb = Rect::from_min_size(Pos2::new(body_r.max.x + 6.0, ty), Vec2::new(3.0, thumb_h));
        ui.painter()
            .rect_filled(sb, CornerRadius::same(2), Color32::from_rgb(0x4C, 0x4C, 0x52));
    }

    if let Some(spec) = toggle_fav {
        state.toggle_favorite_effect(spec.id);
    } else if let Some(spec) = apply_spec {
        let playhead = state.timeline_playhead_secs;
        let saved = media_import::local_time_hms();
        if let Some((_clip_id, spawned_overlay)) =
            state.apply_effect_to_timeline(spec.id, None, playhead, saved)
        {
            let msg = if spawned_overlay {
                format!("Added FX: {}", spec.title)
            } else {
                format!("Applied effect: {}", spec.title)
            };
            ui_state.show_toast(msg, now);
        }
        preview_clicked = Some(spec.id.to_owned());
    }

    preview_clicked
}

/// Paints stylized procedural thumbnail artwork for each CapCut 10.0 `EffectVisualMotif`.
fn paint_effect_thumbnail(painter: &egui::Painter, rect: Rect, spec: &EffectItemSpec) {
    let [br, bg_c, bb] = spec.bg_rgb;
    let [ar, ag, ab] = spec.accent_rgb;
    let base = Color32::from_rgb(br, bg_c, bb);
    let accent = Color32::from_rgb(ar, ag, ab);
    painter.rect_filled(rect, CornerRadius::same(8), base);

    let c = rect.center();
    let w = rect.width();
    let h = rect.height();
    let r = w * 0.24;

    match spec.motif {
        EffectVisualMotif::PortraitGlow | EffectVisualMotif::CoolAuraBlur => {
            painter.circle_filled(
                Pos2::new(c.x, c.y - h * 0.08),
                r * 1.1,
                Color32::from_rgba_unmultiplied(ar, ag, ab, 70),
            );
            painter.circle_filled(
                Pos2::new(c.x, c.y - h * 0.1),
                r * 0.62,
                Color32::from_rgb(232, 200, 180),
            );
            painter.rect_filled(
                Rect::from_center_size(
                    Pos2::new(c.x, c.y + h * 0.25),
                    Vec2::new(w * 0.44, h * 0.34),
                ),
                CornerRadius::same(6),
                accent,
            );
        }
        EffectVisualMotif::GoldSparks | EffectVisualMotif::NeonSparkle => {
            for (dx, dy, rad) in [
                (-0.22, -0.20, 2.8),
                (0.20, -0.14, 3.2),
                (-0.10, 0.08, 2.2),
                (0.25, 0.16, 2.6),
                (0.02, -0.24, 2.0),
            ] {
                let p = Pos2::new(c.x + w * dx, c.y + h * dy);
                painter.circle_filled(p, rad * 2.1, Color32::from_rgba_unmultiplied(ar, ag, ab, 55));
                painter.circle_filled(p, rad, accent);
            }
            painter.circle_stroke(c, r * 0.75, Stroke::new(1.5, accent));
        }
        EffectVisualMotif::ButterbearFrame => {
            painter.rect_filled(
                rect.shrink(w * 0.12),
                CornerRadius::same(4),
                Color32::from_rgb(245, 224, 198),
            );
            painter.circle_filled(
                Pos2::new(rect.max.x - w * 0.20, rect.min.y + h * 0.22),
                r * 0.36,
                accent,
            );
        }
        EffectVisualMotif::CityscapeSunset => {
            painter.circle_filled(Pos2::new(c.x, c.y - h * 0.12), r * 0.9, accent);
            for (bx, bw, bh) in [(-0.28, 0.14, 0.38), (-0.08, 0.16, 0.52), (0.14, 0.18, 0.44)] {
                painter.rect_filled(
                    Rect::from_min_max(
                        Pos2::new(c.x + w * bx, rect.max.y - h * bh),
                        Pos2::new(c.x + w * (bx + bw), rect.max.y),
                    ),
                    CornerRadius::ZERO,
                    Color32::from_rgb(28, 30, 40),
                );
            }
        }
        EffectVisualMotif::EarthZoom | EffectVisualMotif::Zoom3d => {
            painter.circle_filled(c, r * 0.95, accent);
            painter.circle_stroke(c, r * 1.28, Stroke::new(1.2, Color32::from_rgba_unmultiplied(ar, ag, ab, 120)));
        }
        EffectVisualMotif::PinkBandSplit | EffectVisualMotif::ClockCloneSplit | EffectVisualMotif::RecolorSlash => {
            painter.rect_filled(
                Rect::from_center_size(c, Vec2::new(w * 0.94, h * 0.18)),
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(ar, ag, ab, 180),
            );
            painter.line_segment(
                [Pos2::new(c.x - w * 0.3, rect.min.y + 4.0), Pos2::new(c.x + w * 0.3, rect.max.y - 4.0)],
                Stroke::new(1.6, accent),
            );
        }
        EffectVisualMotif::GlowingBodyLines | EffectVisualMotif::ElectricStorm | EffectVisualMotif::StrokeOutline => {
            painter.circle_filled(Pos2::new(c.x, c.y - h * 0.14), r * 0.42, Color32::from_rgb(232, 224, 218));
            painter.circle_stroke(c, r * 1.05, Stroke::new(2.0, accent));
            painter.line_segment(
                [Pos2::new(c.x - w * 0.28, c.y + h * 0.12), Pos2::new(c.x + w * 0.26, c.y - h * 0.18)],
                Stroke::new(2.2, Color32::WHITE),
            );
        }
        EffectVisualMotif::SelfieFlash | EffectVisualMotif::SelfieHearts | EffectVisualMotif::SelfieLove => {
            painter.circle_filled(c, r * 0.85, Color32::from_rgb(228, 198, 182));
            painter.circle_filled(
                Pos2::new(c.x - r * 0.55, c.y - r * 0.72),
                r * 0.30,
                accent,
            );
            painter.circle_filled(
                Pos2::new(c.x + r * 0.58, c.y - r * 0.62),
                r * 0.26,
                accent,
            );
        }
        EffectVisualMotif::HallucinationSplit => {
            painter.circle_filled(
                Pos2::new(c.x - 7.0, c.y),
                r * 0.85,
                Color32::from_rgba_unmultiplied(0, 212, 224, 130),
            );
            painter.circle_filled(
                Pos2::new(c.x + 7.0, c.y),
                r * 0.85,
                Color32::from_rgba_unmultiplied(244, 92, 168, 130),
            );
            painter.circle_filled(c, r * 0.72, Color32::from_rgb(232, 232, 240));
        }
        EffectVisualMotif::SuperpowersEnergy => {
            painter.circle_filled(c, r * 1.15, Color32::from_rgba_unmultiplied(ar, ag, ab, 75));
            painter.circle_stroke(c, r * 0.95, Stroke::new(2.0, accent));
            painter.circle_filled(c, r * 0.44, Color32::from_rgb(255, 242, 204));
        }
        EffectVisualMotif::EmbarrassedFace
        | EffectVisualMotif::BigMouth
        | EffectVisualMotif::BigHead => {
            painter.circle_filled(c, r * 1.0, Color32::from_rgb(228, 194, 174));
            painter.circle_filled(
                Pos2::new(c.x - r * 0.36, c.y - r * 0.14),
                r * 0.14,
                Color32::from_rgb(36, 30, 28),
            );
            painter.circle_filled(
                Pos2::new(c.x + r * 0.36, c.y - r * 0.14),
                r * 0.14,
                Color32::from_rgb(36, 30, 28),
            );
            painter.rect_filled(
                Rect::from_center_size(
                    Pos2::new(c.x, c.y + r * 0.36),
                    Vec2::new(r * 0.92, r * 0.32),
                ),
                CornerRadius::same(4),
                accent,
            );
        }
        EffectVisualMotif::PugMask => {
            painter.circle_filled(Pos2::new(c.x - r * 0.85, c.y - r * 0.3), r * 0.42, Color32::from_rgb(42, 34, 30));
            painter.circle_filled(Pos2::new(c.x + r * 0.85, c.y - r * 0.3), r * 0.42, Color32::from_rgb(42, 34, 30));
            painter.circle_filled(c, r * 1.02, accent);
            painter.circle_filled(Pos2::new(c.x, c.y + r * 0.18), r * 0.44, Color32::from_rgb(56, 46, 42));
        }
        EffectVisualMotif::StylizedAvatarMan => {
            painter.circle_filled(Pos2::new(c.x, c.y - r * 0.34), r * 0.98, accent);
            painter.circle_filled(Pos2::new(c.x, c.y + r * 0.06), r * 0.88, Color32::from_rgb(232, 198, 178));
            painter.circle_filled(Pos2::new(c.x - r * 0.32, c.y), r * 0.13, Color32::from_rgb(32, 32, 42));
            painter.circle_filled(Pos2::new(c.x + r * 0.32, c.y), r * 0.13, Color32::from_rgb(32, 32, 42));
        }
        EffectVisualMotif::PiggyMask => {
            painter.circle_filled(Pos2::new(c.x - r * 0.68, c.y - r * 0.72), r * 0.36, accent);
            painter.circle_filled(Pos2::new(c.x + r * 0.68, c.y - r * 0.72), r * 0.36, accent);
            painter.circle_filled(c, r * 1.04, accent);
            painter.circle_filled(
                Pos2::new(c.x, c.y + r * 0.16),
                r * 0.36,
                Color32::from_rgb(228, 146, 154),
            );
        }
        EffectVisualMotif::SuperSpot | EffectVisualMotif::HaloBlur => {
            painter.circle_filled(
                c,
                r * 1.15,
                Color32::from_rgba_unmultiplied(ar, ag, ab, 65),
            );
            painter.circle_stroke(c, r * 0.9, Stroke::new(1.8, accent));
            painter.circle_filled(c, r * 0.42, Color32::from_rgba_unmultiplied(255, 255, 255, 165));
        }
        EffectVisualMotif::ColorizeBw => {
            painter.rect_filled(
                Rect::from_min_max(rect.min, Pos2::new(c.x, rect.max.y)),
                CornerRadius {
                    nw: 8,
                    sw: 8,
                    ne: 0,
                    se: 0,
                },
                Color32::from_rgb(42, 44, 48),
            );
            painter.circle_filled(c, r * 0.72, accent);
        }
        EffectVisualMotif::RetroFilmStrip
        | EffectVisualMotif::WarmFilmGrain
        | EffectVisualMotif::RetroMotion => {
            let strip = rect.shrink2(Vec2::new(w * 0.14, h * 0.10));
            painter.rect_stroke(strip, CornerRadius::same(4), Stroke::new(1.4, accent), StrokeKind::Inside);
            for slot in [-0.26, 0.0, 0.26] {
                let sy = c.y + h * slot;
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(strip.min.x + 5.0, sy), Vec2::splat(4.0)),
                    CornerRadius::same(1),
                    accent,
                );
                painter.rect_filled(
                    Rect::from_center_size(Pos2::new(strip.max.x - 5.0, sy), Vec2::splat(4.0)),
                    CornerRadius::same(1),
                    accent,
                );
            }
            painter.circle_filled(c, r * 0.45, Color32::from_rgba_unmultiplied(ar, ag, ab, 140));
        }
        EffectVisualMotif::AutoVelocity => {
            for k in 0..3 {
                let dy = (k as f32 - 1.0) * h * 0.16;
                painter.line_segment(
                    [Pos2::new(rect.min.x + 8.0, c.y + dy), Pos2::new(rect.max.x - 8.0, c.y - dy * 0.5)],
                    Stroke::new(2.0, accent),
                );
            }
        }
        EffectVisualMotif::GlitchScanlines => {
            for row in [-0.22, -0.06, 0.10, 0.24] {
                let bar = Rect::from_center_size(
                    Pos2::new(c.x + row * 18.0, c.y + h * row),
                    Vec2::new(w * 0.68, 5.0),
                );
                painter.rect_filled(
                    bar,
                    CornerRadius::same(2),
                    if row < 0.0 { Color32::from_rgb(246, 72, 128) } else { accent },
                );
            }
        }
        EffectVisualMotif::ComicHalftone => {
            for dx in [-0.22, 0.0, 0.22] {
                for dy in [-0.18, 0.06] {
                    painter.circle_filled(
                        Pos2::new(c.x + w * dx, c.y + h * dy),
                        4.2,
                        accent,
                    );
                }
            }
        }
        _ => {
            painter.circle_filled(
                c,
                r * 0.9,
                Color32::from_rgba_unmultiplied(ar, ag, ab, 95),
            );
            painter.circle_stroke(c, r * 0.9, Stroke::new(1.5, accent));
        }
    }

    // Soft bottom vignette for crisp action-button contrast.
    // Soft bottom vignette for crisp action-button contrast.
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

/// Renders live Player viewport shader/tint overlays and subtle FX badge for active `Effects`
/// presets attached to visible Timeline clips at `playhead_secs`.
pub(super) fn paint_player_active_fx_overlay(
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
    let mut active_labels: Vec<String> = Vec::new();
    for (clip, _asset) in state.active_visible_video_clips_at(playhead_secs) {
        for label in &clip.meta.active_effects {
            if !active_labels.iter().any(|existing| existing == label) {
                active_labels.push(label.clone());
            }
        }
    }
    if active_labels.is_empty() {
        return;
    }

    for label in &active_labels {
        if let Some(spec) = all_effect_presets().find(|s| s.title == label) {
            let [ar, ag, ab] = spec.accent_rgb;
            canvas_painter.rect_filled(
                base_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(ar, ag, ab, 24),
            );
            canvas_painter.rect_stroke(
                base_rect.shrink(2.0),
                CornerRadius::same(2),
                Stroke::new(1.5, Color32::from_rgba_unmultiplied(ar, ag, ab, 115)),
                StrokeKind::Inside,
            );
        }
    }

    let badge_label = if active_labels.len() == 1 {
        format!("FX: {}", active_labels[0])
    } else {
        format!("FX: {} +{}", active_labels[0], active_labels.len() - 1)
    };
    let pill_bg = Color32::from_rgba_unmultiplied(16, 20, 26, 210);
    let fg = rgb(EditorPalette::BRAND_CYAN);
    let tw = cleartype_text.measure_width(ui, &badge_label, 10.0, CtWeight::Medium, fg, pill_bg);
    let badge_r = Rect::from_min_size(
        Pos2::new(base_rect.min.x + 8.0, base_rect.min.y + 8.0),
        Vec2::new((tw + 14.0).min(base_rect.width() - 16.0).max(40.0), 18.0),
    );
    canvas_painter.rect_filled(badge_r, CornerRadius::same(4), pill_bg);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(badge_r.min.x + 7.0, badge_r.center().y.round()),
        &badge_label,
        10.0,
        CtWeight::Medium,
        fg,
        pill_bg,
    );
}
