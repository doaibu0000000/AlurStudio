//! CapCut 10.0 Panel 1 `Text > Yours` (`Favorites`, `Presets`, `AI fonts`) and
//! interconnected `Text effects` / `Text template` browsing views.

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use timeline::EditorWorkspaceState;

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::text_effects_ui::paint_drawer_chevron;
use super::{EditorIconTextures, EditorUiState};

/// Active filter tab inside CapCut 10.0 `Text > Yours > Favorites` (`Effects | Text template`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum FavoritesSubTab {
    #[default]
    Effects,
    TextTemplate,
}

/// Persistent ephemeral UI state for `Text > Yours`.
#[derive(Clone, Default)]
pub(super) struct TextYoursUiState {
    pub fav_tab: FavoritesSubTab,
    pub commercial_only: bool,
    pub filter_popup_open: bool,
}

/// Temp storage ID for `TextYoursUiState` (used by editor & deterministic UI tests).
pub(super) fn text_yours_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_txt_yours_ui_state")
}

/// Renders CapCut 10.0 `Text > Yours > Favorites` (`Effects | Text template`, `[Filter ▼]`,
/// empty state CTA links, and starred items grid).
#[allow(clippy::too_many_arguments)]
pub(super) fn show_text_yours_favorites_panel(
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
    let _ = (state, ui_state, editor_icons, uv, now);
    let pad_x = 12.0;
    let left_x = (content_rect.min.x + pad_x).round();
    let right_x = (content_rect.max.x - pad_x).round();
    let top_y = (content_rect.min.y + 10.0).round();

    let st_id = text_yours_ui_state_id();
    let mut yst = ui
        .ctx()
        .data(|d| d.get_temp::<TextYoursUiState>(st_id))
        .unwrap_or_default();

    // 1. Sub-tab pills (`Effects` | `Text template`) + Filter dropdown button (`ins/fav_001..003`).
    let eff_w = (cleartype_text.measure_width(ui, "Effects", 11.0, CtWeight::SemiBold, Color32::WHITE, panel_bg)
        + 22.0)
        .ceil();
    let eff_r = Rect::from_min_size(Pos2::new(left_x, top_y), Vec2::new(eff_w, 24.0));
    let eff_resp = ui.interact(eff_r, egui::Id::NULL.with("ed_txt_fav_tab_effects"), Sense::click());
    paint_pill_tab(
        ui,
        eff_r,
        "Effects",
        yst.fav_tab == FavoritesSubTab::Effects,
        eff_resp.hovered(),
        cleartype_text,
    );
    if eff_resp.clicked() {
        yst.fav_tab = FavoritesSubTab::Effects;
        yst.filter_popup_open = false;
    }

    let tpl_w = (cleartype_text.measure_width(
        ui,
        "Text template",
        11.0,
        CtWeight::SemiBold,
        Color32::WHITE,
        panel_bg,
    ) + 22.0)
        .ceil();
    let tpl_r = Rect::from_min_size(Pos2::new(eff_r.max.x + 8.0, top_y), Vec2::new(tpl_w, 24.0));
    let tpl_resp = ui.interact(tpl_r, egui::Id::NULL.with("ed_txt_fav_tab_template"), Sense::click());
    paint_pill_tab(
        ui,
        tpl_r,
        "Text template",
        yst.fav_tab == FavoritesSubTab::TextTemplate,
        tpl_resp.hovered(),
        cleartype_text,
    );
    if tpl_resp.clicked() {
        yst.fav_tab = FavoritesSubTab::TextTemplate;
        yst.filter_popup_open = false;
    }

    let flt_r = Rect::from_min_size(Pos2::new((right_x - 38.0).round(), top_y), Vec2::new(38.0, 24.0));
    let flt_resp = ui.interact(flt_r, egui::Id::NULL.with("ed_txt_fav_filter_btn"), Sense::click());
    if flt_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let flt_bg = if yst.filter_popup_open || yst.commercial_only {
        Color32::from_rgb(0x42, 0x42, 0x48)
    } else if flt_resp.hovered() {
        Color32::from_rgb(0x36, 0x36, 0x3C)
    } else {
        Color32::from_rgb(0x28, 0x28, 0x2C)
    };
    ui.painter().rect_filled(flt_r, CornerRadius::same(6), flt_bg);
    paint_filter_funnel_glyph(
        ui.painter(),
        Pos2::new(flt_r.min.x + 12.0, flt_r.center().y),
        if yst.commercial_only {
            rgb(EditorPalette::BRAND_CYAN)
        } else {
            Color32::from_rgb(0xD4, 0xD4, 0xDC)
        },
    );
    paint_drawer_chevron(
        ui.painter(),
        Pos2::new(flt_r.max.x - 10.0, flt_r.center().y),
        yst.filter_popup_open,
        Color32::from_rgb(0xB8, 0xB8, 0xC2),
    );
    if flt_resp.clicked() {
        yst.filter_popup_open = !yst.filter_popup_open;
    }

    let body_r = Rect::from_min_max(
        Pos2::new(left_x, (top_y + 32.0).round()),
        Pos2::new(right_x, (content_rect.max.y - 6.0).max(top_y + 80.0)),
    );
    let label = if yst.fav_tab == FavoritesSubTab::Effects {
        "Your favorite items will appear here."
    } else {
        "Your favorite templates will appear here."
    };
    cleartype_text.paint_center_w(
        ui,
        body_r.center(),
        label,
        11.0,
        CtWeight::Regular,
        rgb(EditorPalette::TEXT_MUTED),
        panel_bg,
    );

    if yst.filter_popup_open {
        paint_favorites_filter_popup(ui.ctx(), flt_r, &mut yst, cleartype_text);
    }
    ui.ctx().data_mut(|d| d.insert_temp(st_id, yst));
}

fn paint_pill_tab(
    ui: &mut egui::Ui,
    rect: Rect,
    label: &str,
    active: bool,
    hovered: bool,
    cleartype_text: &mut ClearTypeTextCache,
) {
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if active {
        Color32::from_rgb(0x46, 0x46, 0x4C)
    } else if hovered {
        Color32::from_rgb(0x34, 0x34, 0x39)
    } else {
        Color32::from_rgb(0x2A, 0x2A, 0x2E)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(12), bg);
    cleartype_text.paint_center_w(
        ui,
        rect.center(),
        label,
        11.0,
        if active { CtWeight::SemiBold } else { CtWeight::Regular },
        if active {
            Color32::WHITE
        } else {
            Color32::from_rgb(0xAA, 0xAA, 0xB4)
        },
        bg,
    );
}

fn paint_filter_funnel_glyph(painter: &egui::Painter, c: Pos2, col: Color32) {
    let st = Stroke::new(1.3, col);
    // Funnel trapezoid top + stem on left, 3 horizontal lines on right (matching CapCut filter icon).
    painter.line_segment([Pos2::new(c.x - 6.0, c.y - 4.0), Pos2::new(c.x, c.y - 4.0)], st);
    painter.line_segment([Pos2::new(c.x - 6.0, c.y - 4.0), Pos2::new(c.x - 3.6, c.y)], st);
    painter.line_segment([Pos2::new(c.x, c.y - 4.0), Pos2::new(c.x - 2.4, c.y)], st);
    painter.line_segment([Pos2::new(c.x - 3.0, c.y), Pos2::new(c.x - 3.0, c.y + 4.5)], st);
    painter.line_segment([Pos2::new(c.x + 1.5, c.y - 1.5), Pos2::new(c.x + 6.0, c.y - 1.5)], st);
    painter.line_segment([Pos2::new(c.x + 1.5, c.y + 1.5), Pos2::new(c.x + 5.0, c.y + 1.5)], st);
    painter.line_segment([Pos2::new(c.x + 1.5, c.y + 4.5), Pos2::new(c.x + 4.0, c.y + 4.5)], st);
}

fn paint_favorites_filter_popup(
    ctx: &egui::Context,
    anchor: Rect,
    yst: &mut TextYoursUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let pop_w = 132.0_f32;
    let pop_h = 66.0_f32;
    let pop_r = Rect::from_min_size(
        Pos2::new((anchor.max.x - pop_w).round(), (anchor.max.y + 4.0).round()),
        Vec2::new(pop_w, pop_h),
    );
    let bg = Color32::from_rgb(0x28, 0x28, 0x2D);
    let cyan = rgb(EditorPalette::BRAND_CYAN);

    egui::Area::new(egui::Id::NULL.with("ed_txt_fav_filter_popup"))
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
            let opts = [(false, "All"), (true, "Commercial")];
            for (idx, &(is_com, lbl)) in opts.iter().enumerate() {
                let row_r = Rect::from_min_size(
                    Pos2::new(pop_r.min.x + 6.0, pop_r.min.y + 6.0 + (idx as f32) * 27.0),
                    Vec2::new(pop_w - 12.0, 26.0),
                );
                let resp = ui.interact(row_r, egui::Id::NULL.with(("ed_txt_fav_flt_opt", idx)), Sense::click());
                if resp.hovered() {
                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                }
                let active = yst.commercial_only == is_com;
                let rbg = if resp.hovered() {
                    Color32::from_rgb(0x34, 0x34, 0x3A)
                } else {
                    bg
                };
                if resp.hovered() {
                    ui.painter().rect_filled(row_r, CornerRadius::same(5), rbg);
                }
                if active {
                    let cx = row_r.min.x + 12.0;
                    let cy = row_r.center().y;
                    ui.painter().line_segment(
                        [Pos2::new(cx - 3.0, cy), Pos2::new(cx - 0.5, cy + 3.0)],
                        Stroke::new(1.6, cyan),
                    );
                    ui.painter().line_segment(
                        [Pos2::new(cx - 0.5, cy + 3.0), Pos2::new(cx + 4.0, cy - 3.0)],
                        Stroke::new(1.6, cyan),
                    );
                }
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(row_r.min.x + 26.0, row_r.center().y),
                    lbl,
                    11.0,
                    if active { CtWeight::SemiBold } else { CtWeight::Regular },
                    Color32::WHITE,
                    rbg,
                );
                if resp.clicked() {
                    yst.commercial_only = is_com;
                    yst.filter_popup_open = false;
                }
            }
        });
}
