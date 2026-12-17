//! CapCut 10.0 Panel 1 `Stickers` tab (`MediaMainTab::Stickers`):
//! Left navigation tree (`Yours`, `Stickers` [35 categories], `Shapes`, `GIPHY`)
//! and right-hand view modules.

use capcut_core::editor::{EditorPalette, StickerTreeChild, StickerTreeGroup, StickerTreeSelection};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense,
    Stroke, StrokeKind, Vec2,
};
use timeline::{
    EditorWorkspaceState, GIPHY_CATALOG, SHAPE_CATALOG, STICKER_CATALOG, StickerCatalogKind,
    StickerItemSpec, StickerVisualMotif, filter_sticker_catalog,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::sticker_raster::{
    ensure_sticker_png, insert_sticker_png_to_overlay_track, paint_sticker_card_artwork,
};
use super::text_effects_ui::paint_star_glyph;
use super::text_yours_ui::{
    paint_brand_empty_space_panel, paint_commercial_filter_button_with_flag,
    paint_commercial_filter_popup, paint_favorites_empty_with_cta, paint_panel_search_box,
    update_grid_scroll,
};
use super::{paint_small_chevron, EditorIconTextures, EditorUiState};

/// Persistent ephemeral UI state for CapCut 10.0 Panel 1 `Stickers` tab.
#[derive(Clone, Default)]
pub(super) struct StickersUiState {
    pub commercial_only: bool,
    pub filter_popup_open: bool,
    pub fav_scroll_y: f32,
    pub cat_search: String,
    pub cat_commercial_only: bool,
    pub cat_filter_open: bool,
    pub cat_scroll_y: f32,
    pub shapes_scroll_y: f32,
    pub giphy_search: String,
    pub giphy_scroll_y: f32,
    pub brand_refresh_count: u32,
    pub no_access_modal_open: bool,
    pub selected_preview_id: Option<String>,
}

/// Temp storage ID for `StickersUiState` (used by editor & deterministic UI tests).
pub(super) fn stickers_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_stickers_ui_state")
}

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
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    match state.selected_sticker_nav {
        StickerTreeSelection::GroupChild(StickerTreeGroup::Yours, StickerTreeChild::Favorites) => {
            show_stickers_yours_favorites_panel(
                ui,
                content_rect,
                state,
                ui_state,
                editor_icons,
                cleartype_text,
                panel_bg,
                uv,
                now,
            );
        }
        StickerTreeSelection::GroupChild(
            StickerTreeGroup::Yours,
            StickerTreeChild::BrandStickers,
        ) => {
            show_stickers_brand_panel(
                ui,
                content_rect,
                state,
                ui_state,
                cleartype_text,
                panel_bg,
                now,
            );
        }
        StickerTreeSelection::GroupChild(StickerTreeGroup::Stickers, child)
            if child != StickerTreeChild::StickersAiGenerated =>
        {
            show_stickers_category_panel(
                ui,
                content_rect,
                child,
                state,
                ui_state,
                editor_icons,
                cleartype_text,
                panel_bg,
                uv,
                now,
            );
        }
        StickerTreeSelection::Shapes => {
            show_stickers_shapes_panel(
                ui,
                content_rect,
                state,
                ui_state,
                editor_icons,
                uv,
                now,
            );
        }
        StickerTreeSelection::GroupChild(StickerTreeGroup::Giphy, child) => {
            show_stickers_giphy_panel(
                ui,
                content_rect,
                child,
                state,
                ui_state,
                editor_icons,
                cleartype_text,
                panel_bg,
                uv,
                now,
            );
        }
        StickerTreeSelection::GroupChild(group, child) => {
            let lbl = format!("{} · {}", group.label(), child.label());
            let preview_r = Rect::from_center_size(
                Pos2::new(content_rect.center().x, content_rect.center().y - 18.0),
                Vec2::splat(64.0),
            );
            paint_sticker_card_artwork(
                ui.painter(),
                preview_r,
                StickerVisualMotif::PanahArrow,
                [0, 224, 232],
            );
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(content_rect.center().x, content_rect.center().y + 32.0),
                &lbl,
                12.0,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_SECONDARY),
                panel_bg,
            );
        }
    }
}

fn show_stickers_yours_favorites_panel(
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
    let pad_x = 12.0;
    let left_x = (content_rect.min.x + pad_x).round();
    let right_x = (content_rect.max.x - pad_x).round();
    let top_y = (content_rect.min.y + 10.0).round();

    let st_id = stickers_ui_state_id();
    let mut sst = ui
        .ctx()
        .data(|d| d.get_temp::<StickersUiState>(st_id))
        .unwrap_or_default();

    let flt_r = paint_commercial_filter_button_with_flag(
        ui,
        right_x,
        top_y,
        sst.commercial_only,
        &mut sst.filter_popup_open,
        "ed_stk_fav_filter_btn",
    );

    let body_r = Rect::from_min_max(
        Pos2::new(left_x, (top_y + 32.0).round()),
        Pos2::new(right_x, (content_rect.max.y - 6.0).max(top_y + 90.0)),
    );

    let fav_items: Vec<&'static StickerItemSpec> = STICKER_CATALOG
        .iter()
        .chain(SHAPE_CATALOG.iter())
        .chain(GIPHY_CATALOG.iter())
        .filter(|s| {
            state.is_sticker_favorite(s.id) && (!sst.commercial_only || s.commercial_free)
        })
        .collect();

    let preview_selected = sst.selected_preview_id.clone();
    if fav_items.is_empty() {
        if paint_favorites_empty_with_cta(
            ui,
            body_r,
            cleartype_text,
            panel_bg,
            "View stickers",
            "ed_stk_fav_view_stickers",
        ) {
            state.select_sticker_child(
                StickerTreeGroup::Stickers,
                StickerTreeChild::StickersTrending,
            );
        }
    } else {
        let clicked_preview = paint_sticker_card_grid(
            ui,
            body_r,
            &fav_items,
            state,
            ui_state,
            editor_icons,
            uv,
            now,
            &mut sst.fav_scroll_y,
            preview_selected.as_deref(),
            true,
            "ed_stk_fav_grid",
        );
        if clicked_preview.is_some() {
            sst.selected_preview_id = clicked_preview;
        }
    }

    if sst.filter_popup_open {
        paint_commercial_filter_popup(
            ui.ctx(),
            flt_r,
            &mut sst.commercial_only,
            &mut sst.filter_popup_open,
            cleartype_text,
            "ed_stk_fav_filter_popup",
        );
    }

    ui.ctx().data_mut(|d| d.insert_temp(st_id, sst));
}

fn show_stickers_brand_panel(
    ui: &mut egui::Ui,
    content_rect: Rect,
    state: &EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    now: f64,
) {
    let st_id = stickers_ui_state_id();
    let mut sst = ui
        .ctx()
        .data(|d| d.get_temp::<StickersUiState>(st_id))
        .unwrap_or_default();

    paint_brand_empty_space_panel(
        ui,
        content_rect,
        &state.brand_space_name,
        ui_state,
        cleartype_text,
        panel_bg,
        &mut sst.brand_refresh_count,
        &mut sst.no_access_modal_open,
        "Brand stickers synced",
        "ed_stk_brand",
        now,
    );

    ui.ctx().data_mut(|d| d.insert_temp(st_id, sst));
}

#[allow(clippy::too_many_arguments)]
fn show_stickers_category_panel(
    ui: &mut egui::Ui,
    content_rect: Rect,
    child: StickerTreeChild,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    let pad_x = 12.0;
    let left_x = (content_rect.min.x + pad_x).round();
    let right_x = (content_rect.max.x - pad_x).round();
    let top_y = (content_rect.min.y + 10.0).round();

    let st_id = stickers_ui_state_id();
    let mut sst = ui
        .ctx()
        .data(|d| d.get_temp::<StickersUiState>(st_id))
        .unwrap_or_default();

    let flt_r = paint_commercial_filter_button_with_flag(
        ui,
        right_x,
        top_y,
        sst.cat_commercial_only,
        &mut sst.cat_filter_open,
        "ed_stk_cat_filter_btn",
    );
    let search_r = Rect::from_min_max(
        Pos2::new(left_x, top_y),
        Pos2::new((flt_r.min.x - 6.0).max(left_x + 90.0), top_y + 24.0),
    );
    paint_panel_search_box(
        ui,
        search_r,
        &mut sst.cat_search,
        "People are searching panah",
        editor_icons.media_bar_search.id(),
        cleartype_text,
        uv,
        "ed_stk_cat_search",
    );

    let heading = if sst.cat_search.trim().is_empty() {
        child.label().to_owned()
    } else {
        format!("Results ({})", sst.cat_search.trim())
    };
    let head_y = (top_y + 36.0).round();
    let head_w = cleartype_text.measure_width(
        ui,
        &heading,
        11.5,
        CtWeight::Medium,
        Color32::from_rgb(0xD8, 0xD8, 0xE0),
        panel_bg,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(left_x, head_y),
        &heading,
        11.5,
        CtWeight::Medium,
        Color32::from_rgb(0xD8, 0xD8, 0xE0),
        panel_bg,
    );
    if sst.cat_search.trim().is_empty() {
        if let Some([r, g, b]) = child.category_accent_rgb() {
            let dot_x = left_x + head_w + 8.0;
            if child == StickerTreeChild::StickersNew {
                let nr = Rect::from_center_size(Pos2::new(dot_x + 6.0, head_y), Vec2::new(18.0, 10.0));
                ui.painter()
                    .rect_filled(nr, CornerRadius::same(2), Color32::from_rgb(r, g, b));
                ui.painter().text(
                    nr.center(),
                    Align2::CENTER_CENTER,
                    "NEW",
                    FontId::new(6.5, FontFamily::Proportional),
                    Color32::from_rgb(0x0B, 0x18, 0x1A),
                );
            } else {
                ui.painter()
                    .circle_filled(Pos2::new(dot_x, head_y), 3.8, Color32::from_rgb(r, g, b));
            }
        }
    }

    let items = filter_sticker_catalog(
        StickerCatalogKind::Sticker,
        Some(child),
        &sst.cat_search,
        sst.cat_commercial_only,
    );
    let body_r = Rect::from_min_max(
        Pos2::new(left_x, (top_y + 52.0).round()),
        Pos2::new(right_x, (content_rect.max.y - 6.0).max(top_y + 110.0)),
    );
    let preview_selected = sst.selected_preview_id.clone();
    if items.is_empty() {
        cleartype_text.paint_center_w(
            ui,
            body_r.center(),
            "No matching stickers found",
            11.0,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            panel_bg,
        );
    } else {
        let clicked = paint_sticker_card_grid(
            ui,
            body_r,
            &items,
            state,
            ui_state,
            editor_icons,
            uv,
            now,
            &mut sst.cat_scroll_y,
            preview_selected.as_deref(),
            true,
            "ed_stk_cat_grid",
        );
        if clicked.is_some() {
            sst.selected_preview_id = clicked;
        }
    }

    if sst.cat_filter_open {
        paint_commercial_filter_popup(
            ui.ctx(),
            flt_r,
            &mut sst.cat_commercial_only,
            &mut sst.cat_filter_open,
            cleartype_text,
            "ed_stk_cat_filter_popup",
        );
    }

    ui.ctx().data_mut(|d| d.insert_temp(st_id, sst));
}

fn show_stickers_shapes_panel(
    ui: &mut egui::Ui,
    content_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    uv: Rect,
    now: f64,
) {
    let st_id = stickers_ui_state_id();
    let mut sst = ui
        .ctx()
        .data(|d| d.get_temp::<StickersUiState>(st_id))
        .unwrap_or_default();

    let body_r = Rect::from_min_max(
        Pos2::new((content_rect.min.x + 12.0).round(), (content_rect.min.y + 12.0).round()),
        Pos2::new(
            (content_rect.max.x - 12.0).round(),
            (content_rect.max.y - 6.0).max(content_rect.min.y + 90.0),
        ),
    );
    let items: Vec<&'static StickerItemSpec> = SHAPE_CATALOG.iter().collect();
    let preview_selected = sst.selected_preview_id.clone();
    let clicked = paint_sticker_card_grid(
        ui,
        body_r,
        &items,
        state,
        ui_state,
        editor_icons,
        uv,
        now,
        &mut sst.shapes_scroll_y,
        preview_selected.as_deref(),
        false,
        "ed_stk_shapes_grid",
    );
    if clicked.is_some() {
        sst.selected_preview_id = clicked;
    }

    ui.ctx().data_mut(|d| d.insert_temp(st_id, sst));
}

#[allow(clippy::too_many_arguments)]
fn show_stickers_giphy_panel(
    ui: &mut egui::Ui,
    content_rect: Rect,
    child: StickerTreeChild,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    let pad_x = 12.0;
    let left_x = (content_rect.min.x + pad_x).round();
    let right_x = (content_rect.max.x - pad_x).round();
    let top_y = (content_rect.min.y + 10.0).round();

    let st_id = stickers_ui_state_id();
    let mut sst = ui
        .ctx()
        .data(|d| d.get_temp::<StickersUiState>(st_id))
        .unwrap_or_default();

    let search_r = Rect::from_min_max(Pos2::new(left_x, top_y), Pos2::new(right_x, top_y + 24.0));
    paint_panel_search_box(
        ui,
        search_r,
        &mut sst.giphy_search,
        "Search GIPHY",
        editor_icons.media_bar_search.id(),
        cleartype_text,
        uv,
        "ed_stk_giphy_search",
    );

    let items = filter_sticker_catalog(StickerCatalogKind::Giphy, Some(child), &sst.giphy_search, false);
    let body_r = Rect::from_min_max(
        Pos2::new(left_x, (top_y + 34.0).round()),
        Pos2::new(right_x, (content_rect.max.y - 6.0).max(top_y + 100.0)),
    );
    let preview_selected = sst.selected_preview_id.clone();
    if items.is_empty() {
        cleartype_text.paint_center_w(
            ui,
            body_r.center(),
            "No GIPHY results found",
            11.0,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            panel_bg,
        );
    } else {
        let clicked = paint_sticker_card_grid(
            ui,
            body_r,
            &items,
            state,
            ui_state,
            editor_icons,
            uv,
            now,
            &mut sst.giphy_scroll_y,
            preview_selected.as_deref(),
            false,
            "ed_stk_giphy_grid",
        );
        if clicked.is_some() {
            sst.selected_preview_id = clicked;
        }
    }

    ui.ctx().data_mut(|d| d.insert_temp(st_id, sst));
}

/// Shared 3-column sticker/shape/GIPHY card grid used across `Yours > Favorites`,
/// `Stickers` categories, `Shapes`, and `GIPHY`.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_sticker_card_grid(
    ui: &mut egui::Ui,
    body_r: Rect,
    items: &[&'static StickerItemSpec],
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    uv: Rect,
    now: f64,
    scroll_y: &mut f32,
    selected_id: Option<&str>,
    allow_star: bool,
    id_salt: &'static str,
) -> Option<String> {
    let gap = 10.0_f32;
    let cols = 3usize;
    let card_size = (((body_r.width() - gap * ((cols - 1) as f32)) / (cols as f32)).floor())
        .clamp(68.0, 92.0);
    let rows = items.len().div_ceil(cols);
    let total_h = (rows as f32) * (card_size + gap) + 6.0;
    update_grid_scroll(ui, body_r, total_h, scroll_y);

    let mut preview_clicked: Option<String> = None;
    let mut toggle_fav: Option<&'static StickerItemSpec> = None;
    let mut insert_spec: Option<&'static StickerItemSpec> = None;

    ui.scope_builder(egui::UiBuilder::new().max_rect(body_r), |ui| {
        ui.set_clip_rect(body_r);
        let grid_top = (body_r.min.y - *scroll_y).round();

        for (idx, &spec) in items.iter().enumerate() {
            let col = idx % cols;
            let row = idx / cols;
            let cr = Rect::from_min_size(
                Pos2::new(
                    (body_r.min.x + (col as f32) * (card_size + gap)).round(),
                    (grid_top + (row as f32) * (card_size + gap)).round(),
                ),
                Vec2::splat(card_size),
            );
            let act_r = Rect::from_min_size(
                Pos2::new((cr.max.x - 22.0).round(), (cr.max.y - 22.0).round()),
                Vec2::splat(18.0),
            );
            let star_r = Rect::from_min_size(
                Pos2::new((act_r.min.x - 22.0).round(), (cr.max.y - 22.0).round()),
                Vec2::splat(18.0),
            );

            let card_resp = ui.interact(
                cr.intersect(body_r),
                egui::Id::NULL.with((id_salt, "card", idx)),
                Sense::click(),
            );
            let act_resp = ui.interact(
                act_r.intersect(body_r),
                egui::Id::NULL.with((id_salt, "act", idx)),
                Sense::click(),
            );
            let star_resp = if allow_star {
                Some(ui.interact(
                    star_r.intersect(body_r),
                    egui::Id::NULL.with((id_salt, "star", idx)),
                    Sense::click(),
                ))
            } else {
                None
            };

            let hovered = card_resp.hovered()
                || act_resp.hovered()
                || star_resp.as_ref().is_some_and(egui::Response::hovered);
            if hovered {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let is_selected = selected_id == Some(spec.id);
            let [br, bg_c, bb] = spec.bg_rgb;
            let card_bg = Color32::from_rgb(br, bg_c, bb);
            ui.painter().rect_filled(cr, CornerRadius::same(8), card_bg);
            paint_sticker_card_artwork(ui.painter(), cr.shrink(10.0), spec.motif, spec.accent_rgb);

            if hovered || is_selected {
                ui.painter().rect_stroke(
                    cr,
                    CornerRadius::same(8),
                    Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN)),
                    StrokeKind::Inside,
                );
            }

            if spec.pro {
                ui.painter().image(
                    editor_icons.proj_vip_diamond.id(),
                    Rect::from_min_size(cr.min + Vec2::splat(5.0), Vec2::splat(12.0)),
                    uv,
                    Color32::WHITE,
                );
            }

            let is_fav = state.is_sticker_favorite(spec.id);
            if allow_star && (hovered || is_fav) {
                ui.painter()
                    .circle_filled(star_r.center(), 8.5, Color32::from_rgba_unmultiplied(20, 20, 24, 195));
                paint_star_glyph(
                    ui.painter(),
                    star_r.center(),
                    5.0,
                    if is_fav {
                        Color32::from_rgb(0xFF, 0xC8, 0x3D)
                    } else {
                        Color32::from_rgb(0xC0, 0xC0, 0xCC)
                    },
                    is_fav,
                );
            }

            let downloaded = state.is_sticker_downloaded(spec.id);
            if downloaded || hovered || is_selected {
                let bcol = if act_resp.hovered() {
                    rgb(EditorPalette::BRAND_CYAN_HOVER)
                } else {
                    rgb(EditorPalette::BRAND_CYAN)
                };
                ui.painter().circle_filled(act_r.center(), 9.0, bcol);
                ui.painter()
                    .image(editor_icons.media_card_add.id(), act_r, uv, Color32::WHITE);
            } else {
                ui.painter()
                    .circle_filled(act_r.center(), 8.5, Color32::from_rgba_unmultiplied(20, 20, 24, 195));
                let dc = act_r.center();
                let dst = Stroke::new(1.3, Color32::from_rgb(0xC0, 0xC0, 0xCC));
                ui.painter()
                    .line_segment([Pos2::new(dc.x, dc.y - 3.5), Pos2::new(dc.x, dc.y + 2.5)], dst);
                ui.painter()
                    .line_segment([Pos2::new(dc.x - 2.5, dc.y + 0.5), Pos2::new(dc.x, dc.y + 3.0)], dst);
                ui.painter()
                    .line_segment([Pos2::new(dc.x + 2.5, dc.y + 0.5), Pos2::new(dc.x, dc.y + 3.0)], dst);
            }

            if star_resp.as_ref().is_some_and(egui::Response::clicked) {
                toggle_fav = Some(spec);
            } else if act_resp.clicked() || card_resp.double_clicked() {
                insert_spec = Some(spec);
            } else if card_resp.clicked() {
                preview_clicked = Some(spec.id.to_owned());
            }
        }
    });

    if let Some(spec) = toggle_fav {
        state.toggle_favorite_sticker(spec.id);
    } else if let Some(spec) = insert_spec {
        state.mark_sticker_downloaded(spec.id);
        if let Some((png_path, w, h)) = ensure_sticker_png(spec.id, spec.motif, spec.accent_rgb) {
            let fname = format!("{}.png", spec.title);
            insert_sticker_png_to_overlay_track(
                state,
                ui_state,
                png_path,
                fname,
                spec.default_duration_secs,
                w,
                h,
                spec.title,
                now,
            );
        }
        preview_clicked = Some(spec.id.to_owned());
    }

    preview_clicked
}
