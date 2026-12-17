//! CapCut 10.0 `Animation` Inspector tab (`In | Out | Loop`).
//!
//! Renders the `In | Out | Loop` segmented bar, `People are searching Typewriter` search box,
//! `[★]` Favorites & `[All]` pills (plus `"No favorites yet"` empty state), 4-column `ABC123`
//! animation gallery grid, and contextual `Duration` slider.

use std::collections::HashSet;

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use timeline::{EditorWorkspaceState, TextAnimationKind, text_animations_matching};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::text_effects_ui::{
    paint_empty_favorites_state, paint_search_loupe, paint_star_glyph,
};

/// Temp storage ID for `TextAnimationUiState` (exposed for deterministic Inspector UI tests).
pub(super) fn text_animation_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_cap_text_animation_ui_state")
}

/// Persistent UI state for CapCut 10.0 `Animation` Inspector tab.
#[derive(Clone)]
pub(super) struct TextAnimationUiState {
    pub active_kind: TextAnimationKind,
    pub search_query: String,
    pub favorites_only: bool,
    pub favorites: HashSet<String>,
}

impl Default for TextAnimationUiState {
    fn default() -> Self {
        Self {
            active_kind: TextAnimationKind::In,
            search_query: String::new(),
            favorites_only: false,
            favorites: HashSet::new(),
        }
    }
}

/// Renders the CapCut 10.0 `Animation` (`In | Out | Loop`) tab body inside `body_rect`.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_caption_animation_tab(
    ui: &mut egui::Ui,
    body_rect: Rect,
    _state: &mut EditorWorkspaceState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    _is_text: bool,
) {
    let pad_x = 14.0;
    let left_x = (body_rect.min.x + pad_x).round();
    let right_x = (body_rect.max.x - pad_x).round();
    let inner_w = (right_x - left_x).max(160.0);

    let st_id = text_animation_ui_state_id();
    let mut anim_st = ui
        .ctx()
        .data(|d| d.get_temp::<TextAnimationUiState>(st_id))
        .unwrap_or_default();

    // 1. Segmented subtab bar (`In | Out | Loop`, `f_001.png`).
    let sub_bar = Rect::from_min_size(
        Pos2::new(left_x, (body_rect.min.y + 12.0).round()),
        Vec2::new(inner_w, 24.0),
    );
    ui.painter()
        .rect_filled(sub_bar, CornerRadius::same(6), Color32::from_rgb(0x23, 0x23, 0x25));
    let seg_w = sub_bar.width() / (TextAnimationKind::ALL.len() as f32);
    for (idx, &kind) in TextAnimationKind::ALL.iter().enumerate() {
        let seg_x0 = (sub_bar.min.x + (idx as f32) * seg_w).round();
        let seg_x1 = if idx + 1 == TextAnimationKind::ALL.len() {
            sub_bar.max.x
        } else {
            (sub_bar.min.x + ((idx + 1) as f32) * seg_w).round()
        };
        let seg_r = Rect::from_min_max(Pos2::new(seg_x0, sub_bar.min.y), Pos2::new(seg_x1, sub_bar.max.y));
        let resp = ui.interact(
            seg_r,
            egui::Id::NULL.with(("ed_cap_anim_subtab", idx)),
            Sense::click(),
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let selected = anim_st.active_kind == kind;
        let bg = if selected {
            Color32::from_rgb(0x38, 0x38, 0x3A)
        } else if resp.hovered() {
            Color32::from_rgb(0x2C, 0x2C, 0x2F)
        } else {
            Color32::from_rgb(0x23, 0x23, 0x25)
        };
        if selected || resp.hovered() {
            ui.painter()
                .rect_filled(seg_r.shrink(1.0), CornerRadius::same(5), bg);
        }
        let txt_col = if selected {
            Color32::WHITE
        } else {
            Color32::from_rgb(0xB4, 0xB4, 0xBC)
        };
        cleartype_text.paint_center_w(
            ui,
            seg_r.center().round(),
            kind.label(),
            11.0,
            if selected { CtWeight::Medium } else { CtWeight::Regular },
            txt_col,
            bg,
        );
        if resp.clicked() {
            anim_st.active_kind = kind;
        }
    }

    // 2. Search input box (`People are searching Typewriter`, `f_001.png`).
    let search_rect = Rect::from_min_size(
        Pos2::new(left_x, (sub_bar.max.y + 10.0).round()),
        Vec2::new(inner_w, 28.0),
    );
    ui.painter().rect(
        search_rect,
        CornerRadius::same(6),
        Color32::from_rgb(0x1D, 0x1D, 0x20),
        Stroke::new(1.0, Color32::from_rgb(0x32, 0x32, 0x36)),
        StrokeKind::Inside,
    );
    paint_search_loupe(
        ui.painter(),
        Pos2::new((search_rect.min.x + 14.0).round(), search_rect.center().y.round()),
        5.0,
        Color32::from_rgb(0x7C, 0x7C, 0x84),
    );
    let has_query = !anim_st.search_query.is_empty();
    let edit_r = Rect::from_min_max(
        Pos2::new(search_rect.min.x + 25.0, search_rect.min.y + 4.0),
        Pos2::new(
            search_rect.max.x - if has_query { 22.0 } else { 8.0 },
            search_rect.max.y - 4.0,
        ),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(edit_r), |sub_ui| {
        sub_ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
        sub_ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
        sub_ui.visuals_mut().widgets.hovered.bg_fill = Color32::TRANSPARENT;
        sub_ui.visuals_mut().widgets.active.bg_fill = Color32::TRANSPARENT;
        sub_ui.add_sized(
            edit_r.size(),
            egui::TextEdit::singleline(&mut anim_st.search_query)
                .id(egui::Id::NULL.with("ed_cap_anim_search_input"))
                .frame(egui::Frame::NONE)
                .font(egui::FontId::proportional(11.5))
                .text_color(Color32::from_rgb(0xE8, 0xE8, 0xEE))
                .hint_text(
                    egui::RichText::new("People are searching Typewriter")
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
            egui::Id::NULL.with("ed_cap_anim_search_clear"),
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
            anim_st.search_query.clear();
        }
    }

    // 3. `[★]` Favorites & `[All]` filter pills row (`f_001.png`, `f_022.png`).
    let bar_top = (search_rect.max.y + 12.0).round();
    let pill_h = 22.0;
    let fav_rect = Rect::from_min_size(Pos2::new(left_x, bar_top), Vec2::new(28.0, pill_h));
    let fav_resp = ui.interact(
        fav_rect,
        egui::Id::NULL.with("ed_cap_anim_favorites_btn"),
        Sense::click(),
    );
    if fav_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let fav_bg = if anim_st.favorites_only {
        Color32::from_rgb(0x3D, 0x3D, 0x42)
    } else if fav_resp.hovered() {
        Color32::from_rgb(0x33, 0x33, 0x37)
    } else {
        Color32::from_rgb(0x2B, 0x2B, 0x2E)
    };
    ui.painter()
        .rect_filled(fav_rect, CornerRadius::same(11), fav_bg);
    if anim_st.favorites_only {
        ui.painter().rect_stroke(
            fav_rect,
            CornerRadius::same(11),
            Stroke::new(1.0, rgb(EditorPalette::BRAND_CYAN)),
            StrokeKind::Inside,
        );
    }
    paint_star_glyph(
        ui.painter(),
        fav_rect.center(),
        5.4,
        if anim_st.favorites_only {
            rgb(EditorPalette::BRAND_CYAN)
        } else {
            Color32::from_rgb(0xD0, 0xD0, 0xD6)
        },
        true,
    );
    if fav_resp.clicked() {
        anim_st.favorites_only = true;
    }

    let all_rect = Rect::from_min_size(
        Pos2::new((fav_rect.max.x + 8.0).round(), bar_top),
        Vec2::new(40.0, pill_h),
    );
    let all_resp = ui.interact(
        all_rect,
        egui::Id::NULL.with("ed_cap_anim_all_btn"),
        Sense::click(),
    );
    if all_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let all_selected = !anim_st.favorites_only;
    let all_bg = if all_selected {
        Color32::from_rgb(0x3B, 0x3B, 0x40)
    } else if all_resp.hovered() {
        Color32::from_rgb(0x32, 0x32, 0x36)
    } else {
        Color32::from_rgb(0x28, 0x28, 0x2B)
    };
    ui.painter()
        .rect_filled(all_rect, CornerRadius::same(11), all_bg);
    cleartype_text.paint_center_w(
        ui,
        all_rect.center().round(),
        "All",
        10.5,
        if all_selected { CtWeight::Medium } else { CtWeight::Regular },
        if all_selected {
            Color32::WHITE
        } else {
            Color32::from_rgb(0xB4, 0xB4, 0xBC)
        },
        all_bg,
    );
    if all_resp.clicked() {
        anim_st.favorites_only = false;
    }

    let matches: Vec<_> =
        text_animations_matching(anim_st.active_kind, &anim_st.search_query, false)
            .into_iter()
            .filter(|(_, s)| !anim_st.favorites_only || anim_st.favorites.contains(s.id))
            .collect();
    let grid_rect = Rect::from_min_max(
        Pos2::new(left_x, (all_rect.max.y + 12.0).round()),
        Pos2::new(right_x, (body_rect.max.y - 6.0).max(all_rect.max.y + 80.0)),
    );
    if anim_st.favorites_only && matches.is_empty() {
        paint_empty_favorites_state(ui, grid_rect, cleartype_text, panel_bg, "No favorites yet");
    } else if matches.is_empty() {
        paint_empty_favorites_state(ui, grid_rect, cleartype_text, panel_bg, "No animations found");
    }

    ui.ctx().data_mut(|d| d.insert_temp(st_id, anim_st));
}
