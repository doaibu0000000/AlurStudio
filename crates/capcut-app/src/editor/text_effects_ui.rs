//! CapCut 10.0 `Text > Effects` Inspector subtab (`text_effects_ui.rs`).
//!
//! Renders the search input (`Search for text effects/style`), `[★]` Favorites toggle & empty
//! state (`No favorites yet`), scrollable/expandable category pills (`Trending`, `Christmas`,
//! `New Year`, `Classic`, `NEW`, `Hits`), Commercial filter icon, and the 4-column stylized `ART`
//! effect gallery.

use std::collections::HashSet;

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use timeline::{EditorWorkspaceState, TextEffectCategory, text_effects_matching};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

/// Temp storage ID for `TextEffectsUiState` (exposed for deterministic Inspector UI tests).
pub(super) fn text_effects_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_cap_text_effects_ui_state")
}

/// Persistent UI state for CapCut 10.0 `Text > Effects` subtab.
#[derive(Clone)]
pub(super) struct TextEffectsUiState {
    pub search_query: String,
    pub active_category: TextEffectCategory,
    pub favorites_only: bool,
    pub commercial_only: bool,
    pub categories_expanded: bool,
    pub scroll_y: f32,
    pub favorites: HashSet<usize>,
}

impl Default for TextEffectsUiState {
    fn default() -> Self {
        Self {
            search_query: String::new(),
            active_category: TextEffectCategory::Trending,
            favorites_only: false,
            commercial_only: false,
            categories_expanded: false,
            scroll_y: 0.0,
            favorites: HashSet::new(),
        }
    }
}

/// Renders the CapCut 10.0 `Text > Effects` Inspector subtab inside `main_rect`.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_text_effects_subtab(
    ui: &mut egui::Ui,
    main_rect: Rect,
    sub_bar_bottom: f32,
    state: &mut EditorWorkspaceState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    is_text: bool,
) {
    let pad_x = 14.0;
    let left_x = (main_rect.min.x + pad_x).round();
    let right_x = (main_rect.max.x - pad_x).round();
    let inner_w = (right_x - left_x).max(160.0);

    let st_id = text_effects_ui_state_id();
    let mut fx_state = ui
        .ctx()
        .data(|d| d.get_temp::<TextEffectsUiState>(st_id))
        .unwrap_or_default();

    let cur_style = if is_text {
        state
            .selected_text_clip()
            .map(|c| c.effective_style(&state.caption_style).clone())
            .unwrap_or_else(::timeline::CaptionClip::default_text_style)
    } else {
        state.caption_style.clone()
    };
    let _active_effect_idx = cur_style.text_effect_index;

    // 1. Hairline below `Basic | Bubble | Effects` + `Search for text effects/style` box (`f_001.png`).
    let div_y = (sub_bar_bottom + 10.0).round();
    ui.painter().rect_filled(
        Rect::from_min_size(Pos2::new(left_x, div_y), Vec2::new(inner_w, 1.0)),
        CornerRadius::ZERO,
        Color32::from_rgb(0x37, 0x37, 0x37),
    );

    let search_rect = Rect::from_min_size(
        Pos2::new(left_x, (div_y + 10.0).round()),
        Vec2::new(inner_w, 28.0),
    );
    let search_bg = Color32::from_rgb(0x1D, 0x1D, 0x20);
    ui.painter().rect(
        search_rect,
        CornerRadius::same(6),
        search_bg,
        Stroke::new(1.0, Color32::from_rgb(0x32, 0x32, 0x36)),
        StrokeKind::Inside,
    );
    paint_search_loupe(
        ui.painter(),
        Pos2::new((search_rect.min.x + 14.0).round(), search_rect.center().y.round()),
        5.0,
        Color32::from_rgb(0x7C, 0x7C, 0x84),
    );

    let has_query = !fx_state.search_query.is_empty();
    let clear_reserve = if has_query { 22.0 } else { 8.0 };
    let text_edit_rect = Rect::from_min_max(
        Pos2::new(search_rect.min.x + 25.0, search_rect.min.y + 4.0),
        Pos2::new(search_rect.max.x - clear_reserve, search_rect.max.y - 4.0),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(text_edit_rect), |sub_ui| {
        sub_ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
        sub_ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
        sub_ui.visuals_mut().widgets.hovered.bg_fill = Color32::TRANSPARENT;
        sub_ui.visuals_mut().widgets.active.bg_fill = Color32::TRANSPARENT;
        sub_ui.add_sized(
            text_edit_rect.size(),
            egui::TextEdit::singleline(&mut fx_state.search_query)
                .id(egui::Id::NULL.with("ed_cap_text_effects_search_input"))
                .frame(egui::Frame::NONE)
                .font(egui::FontId::proportional(11.5))
                .text_color(Color32::from_rgb(0xE8, 0xE8, 0xEE))
                .hint_text(
                    egui::RichText::new("Search for text effects/style")
                        .size(11.0)
                        .color(Color32::from_rgb(0x72, 0x72, 0x7A)),
                ),
        );
    });
    if has_query {
        let clr_rect = Rect::from_center_size(
            Pos2::new(search_rect.max.x - 12.0, search_rect.center().y),
            Vec2::new(16.0, 16.0),
        );
        let clr_resp = ui.interact(
            clr_rect,
            egui::Id::NULL.with("ed_cap_text_effects_search_clear"),
            Sense::click(),
        );
        if clr_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let col = if clr_resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(0x88, 0x88, 0x90)
        };
        let r = 3.2;
        ui.painter().line_segment(
            [clr_rect.center() + Vec2::new(-r, -r), clr_rect.center() + Vec2::new(r, r)],
            Stroke::new(1.3, col),
        );
        ui.painter().line_segment(
            [clr_rect.center() + Vec2::new(-r, r), clr_rect.center() + Vec2::new(r, -r)],
            Stroke::new(1.3, col),
        );
        if clr_resp.clicked() {
            fx_state.search_query.clear();
            fx_state.scroll_y = 0.0;
        }
    }

    // 2. Category / Favorites / Commercial / Expand drawer toolbar (`f_001.png`, `f_039.png`, `f_042.png`).
    let bar_top = (search_rect.max.y + 12.0).round();
    let btn_sz = 22.0;
    let expand_rect = Rect::from_min_size(
        Pos2::new((right_x - btn_sz).round(), bar_top),
        Vec2::new(btn_sz, btn_sz),
    );
    let commercial_rect = Rect::from_min_size(
        Pos2::new((expand_rect.min.x - 6.0 - btn_sz).round(), bar_top),
        Vec2::new(btn_sz, btn_sz),
    );

    let comm_resp = ui.interact(
        commercial_rect,
        egui::Id::NULL.with("ed_cap_text_effects_commercial_btn"),
        Sense::click(),
    );
    if comm_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let comm_bg = if fx_state.commercial_only {
        Color32::from_rgb(0x1E, 0x35, 0x38)
    } else if comm_resp.hovered() {
        Color32::from_rgb(0x3B, 0x3B, 0x40)
    } else {
        Color32::from_rgb(0x2D, 0x2D, 0x31)
    };
    ui.painter()
        .rect_filled(commercial_rect, CornerRadius::same(5), comm_bg);
    let comm_fg = if fx_state.commercial_only {
        rgb(EditorPalette::BRAND_CYAN)
    } else {
        Color32::from_rgb(0xD8, 0xD8, 0xDE)
    };
    paint_commercial_funnel(ui.painter(), commercial_rect.center(), comm_fg);
    if comm_resp.clicked() {
        fx_state.commercial_only = !fx_state.commercial_only;
        fx_state.scroll_y = 0.0;
    }

    let exp_resp = ui.interact(
        expand_rect,
        egui::Id::NULL.with("ed_cap_text_effects_expand_btn"),
        Sense::click(),
    );
    if exp_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let exp_bg = if exp_resp.hovered() {
        Color32::from_rgb(0x3B, 0x3B, 0x40)
    } else {
        Color32::from_rgb(0x2D, 0x2D, 0x31)
    };
    ui.painter()
        .rect_filled(expand_rect, CornerRadius::same(5), exp_bg);
    paint_drawer_chevron(
        ui.painter(),
        expand_rect.center(),
        fx_state.categories_expanded,
        Color32::from_rgb(0xD8, 0xD8, 0xDE),
    );
    if exp_resp.clicked() {
        fx_state.categories_expanded = !fx_state.categories_expanded;
    }

    // Favorites `[★]` toggle pill at left of toolbar row.
    let fav_rect = Rect::from_min_size(Pos2::new(left_x, bar_top), Vec2::new(28.0, btn_sz));
    let fav_resp = ui.interact(
        fav_rect,
        egui::Id::NULL.with("ed_cap_text_effects_favorites_btn"),
        Sense::click(),
    );
    if fav_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let fav_bg = if fx_state.favorites_only {
        Color32::from_rgb(0x3D, 0x3D, 0x42)
    } else if fav_resp.hovered() {
        Color32::from_rgb(0x33, 0x33, 0x37)
    } else {
        Color32::from_rgb(0x2B, 0x2B, 0x2E)
    };
    ui.painter()
        .rect_filled(fav_rect, CornerRadius::same(11), fav_bg);
    if fx_state.favorites_only {
        ui.painter().rect_stroke(
            fav_rect,
            CornerRadius::same(11),
            Stroke::new(1.0, rgb(EditorPalette::BRAND_CYAN)),
            StrokeKind::Inside,
        );
    }
    let star_col = if fx_state.favorites_only {
        rgb(EditorPalette::BRAND_CYAN)
    } else {
        Color32::from_rgb(0xD0, 0xD0, 0xD6)
    };
    paint_star_glyph(ui.painter(), fav_rect.center(), 5.5, star_col, true);
    if fav_resp.clicked() {
        fx_state.favorites_only = !fx_state.favorites_only;
        fx_state.scroll_y = 0.0;
    }

    // Category pill summary & toolbar separator (full pill carousel added in PR 5).
    let active_pill_rect = Rect::from_min_size(
        Pos2::new(fav_rect.max.x + 8.0, bar_top),
        Vec2::new(72.0, btn_sz),
    );
    ui.painter().rect_filled(
        active_pill_rect,
        CornerRadius::same(11),
        Color32::from_rgb(0x38, 0x38, 0x3C),
    );
    cleartype_text.paint_center_w(
        ui,
        active_pill_rect.center().round(),
        fx_state.active_category.label(),
        10.5,
        CtWeight::Medium,
        Color32::WHITE,
        Color32::from_rgb(0x38, 0x38, 0x3C),
    );

    let toolbar_bottom = if fx_state.categories_expanded {
        bar_top + btn_sz + 30.0
    } else {
        bar_top + btn_sz + 8.0
    };
    let grid_div_y = toolbar_bottom.round();
    ui.painter().rect_filled(
        Rect::from_min_size(Pos2::new(left_x, grid_div_y), Vec2::new(inner_w, 1.0)),
        CornerRadius::ZERO,
        Color32::from_rgb(0x30, 0x30, 0x34),
    );

    // 3. Matching items & CapCut 10.0 empty Favorites / empty Search states (`f_073.png`).
    let cat_filter = if fx_state.favorites_only || !fx_state.search_query.trim().is_empty() {
        None
    } else {
        Some(fx_state.active_category)
    };
    let items: Vec<(usize, &'static timeline::TextEffectSpec)> =
        text_effects_matching(cat_filter, &fx_state.search_query, fx_state.commercial_only)
            .into_iter()
            .filter(|(idx, _)| !fx_state.favorites_only || fx_state.favorites.contains(idx))
            .collect();

    let body_rect = Rect::from_min_max(
        Pos2::new(left_x, grid_div_y + 8.0),
        Pos2::new(right_x, (main_rect.max.y - 4.0).max(grid_div_y + 60.0)),
    );
    if fx_state.favorites_only && items.is_empty() {
        paint_empty_favorites_state(ui, body_rect, cleartype_text, panel_bg, "No favorites yet");
    } else if items.is_empty() {
        paint_empty_favorites_state(ui, body_rect, cleartype_text, panel_bg, "No effects found");
    }

    ui.ctx().data_mut(|d| d.insert_temp(st_id, fx_state));
}

pub(super) fn paint_search_loupe(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    color: Color32,
) {
    let c = Pos2::new(center.x - 1.0, center.y - 1.0);
    painter.circle_stroke(c, radius * 0.72, Stroke::new(1.3, color));
    let handle_dir = Vec2::new(0.707, 0.707);
    painter.line_segment(
        [c + handle_dir * (radius * 0.68), c + handle_dir * (radius * 1.45)],
        Stroke::new(1.4, color),
    );
}

pub(super) fn paint_commercial_funnel(painter: &egui::Painter, center: Pos2, color: Color32) {
    let pts = vec![
        Pos2::new(center.x - 5.2, center.y - 4.2),
        Pos2::new(center.x + 1.8, center.y - 4.2),
        Pos2::new(center.x - 0.8, center.y - 0.5),
        Pos2::new(center.x - 0.8, center.y + 4.4),
        Pos2::new(center.x - 2.6, center.y + 3.2),
        Pos2::new(center.x - 2.6, center.y - 0.5),
    ];
    painter.add(egui::Shape::closed_line(pts, Stroke::new(1.15, color)));
    // Small horizontal lines badge (`≡`) to the bottom-right of funnel matching CapCut 10.0 `f_039`.
    for row in 0..3 {
        let y = center.y + (row as f32 - 0.5) * 2.4;
        painter.line_segment(
            [Pos2::new(center.x + 1.6, y), Pos2::new(center.x + 5.2, y)],
            Stroke::new(1.15, color),
        );
    }
}

pub(super) fn paint_drawer_chevron(
    painter: &egui::Painter,
    center: Pos2,
    pointing_up: bool,
    color: Color32,
) {
    let sign = if pointing_up { -1.0 } else { 1.0 };
    let pts = vec![
        Pos2::new(center.x - 3.6, center.y - 1.8 * sign),
        Pos2::new(center.x + 3.6, center.y - 1.8 * sign),
        Pos2::new(center.x, center.y + 2.4 * sign),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub(super) fn paint_star_glyph(
    painter: &egui::Painter,
    center: Pos2,
    outer_r: f32,
    color: Color32,
    filled: bool,
) {
    let inner_r = outer_r * 0.45;
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        let ang = -std::f32::consts::FRAC_PI_2 + (i as f32) * (std::f32::consts::PI / 5.0);
        pts.push(Pos2::new(center.x + r * ang.cos(), center.y + r * ang.sin()));
    }
    if filled {
        painter.add(egui::Shape::closed_line(pts.clone(), Stroke::new(1.0, color)));
        for tri_i in 0..5 {
            let a = pts[(tri_i * 2) % 10];
            let b = pts[(tri_i * 2 + 1) % 10];
            let p = pts[(tri_i * 2 + 9) % 10];
            painter.add(egui::Shape::convex_polygon(
                vec![center, p, a, b],
                color,
                Stroke::NONE,
            ));
        }
    } else {
        painter.add(egui::Shape::closed_line(pts, Stroke::new(1.15, color)));
    }
}

fn paint_empty_favorites_state(
    ui: &mut egui::Ui,
    body_rect: Rect,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    message: &str,
) {
    let c = Pos2::new(body_rect.center().x, body_rect.center().y - 12.0);
    let icon_col = Color32::from_rgb(0x62, 0x62, 0x6A);
    let box_r = Rect::from_center_size(Pos2::new(c.x, c.y - 10.0), Vec2::new(22.0, 20.0));
    ui.painter().rect_stroke(
        box_r,
        CornerRadius::same(3),
        Stroke::new(1.4, icon_col),
        StrokeKind::Inside,
    );
    ui.painter().line_segment(
        [
            Pos2::new(box_r.min.x + 1.0, box_r.min.y + 5.0),
            Pos2::new(box_r.max.x - 1.0, box_r.min.y + 5.0),
        ],
        Stroke::new(1.3, icon_col),
    );
    paint_star_glyph(
        ui.painter(),
        Pos2::new(c.x, box_r.center().y + 2.5),
        4.2,
        icon_col,
        true,
    );
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(c.x.round(), (c.y + 18.0).round()),
        message,
        11.0,
        CtWeight::Regular,
        Color32::from_rgb(0x78, 0x78, 0x80),
        panel_bg,
    );
}
