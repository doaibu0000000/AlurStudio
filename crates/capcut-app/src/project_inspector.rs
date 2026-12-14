//! CapCut 9.9-matched `Project | Details` Inspector (`FunctionAssistantIndependentView.qml`,
//! `FunctionAssistantAIRecommendWelcomeView.qml`, `FunctionAssistantFixedRecommendView.qml`,
//! and `FixedFunctionAssistantItem.qml`).
//!
//! Shown in Panel 2 whenever the Timeline contains clips and no clip is currently selected.

use capcut_core::editor::{EditorLayoutMetrics, EditorPalette, ProjectInspectorTab};
use timeline::EditorWorkspaceState;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;

/// Renders the `Project | Details` header tab strip and, when `Project` is active, CapCut's
/// `Smart suggestions` + `Global edits` body (`FunctionAssistantIndependentView.qml`).
///
/// Returns `Some(body_rect)` when `state.project_inspector_tab == ProjectInspectorTab::Details`
/// so the caller can render the standard Project Details metadata body + `Modify` footer inside it.
#[allow(clippy::too_many_arguments)]
pub fn show_project_inspector_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    scroll_y: &mut f32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    on_toast: &mut Option<String>,
) -> Option<Rect> {
    let header_h = EditorLayoutMetrics::PANEL_HEADER_HEIGHT;
    let r = EditorLayoutMetrics::PANEL_RADIUS;
    let header_bg = rgb(EditorPalette::PANEL_HEADER_BG);
    let panel_bg = rgb(EditorPalette::PANEL_BG);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

    let header_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), header_h));
    let body_rect = Rect::from_min_max(
        Pos2::new(rect.min.x, (rect.min.y + header_h).min(rect.max.y)),
        rect.max,
    );

    let is_project_tab = state.project_inspector_tab == ProjectInspectorTab::Project;

    // Panel shell: keep the `32px` tab header flat dark (`PANEL_HEADER_BG`) with a `1px` `HAIRLINE_DARK`
    // divider below it; start the soft `#00BFFF` radial ambient glow strictly inside `body_rect`
    // so it matches CapCut 9.9 (`Project | Details`) and shows subtly behind the top `Global edits` cards.
    ui.painter().rect_filled(
        header_rect,
        CornerRadius { nw: r, ne: r, sw: 0, se: 0 },
        header_bg,
    );
    ui.painter().rect_filled(
        body_rect,
        CornerRadius { nw: 0, ne: 0, sw: r, se: r },
        panel_bg,
    );
    if is_project_tab {
        paint_smart_suggestions_glow(ui.painter(), body_rect);
    }
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(rect.min.x, (header_rect.max.y - 1.0).round()),
            Vec2::new(rect.width(), 1.0),
        ),
        CornerRadius::ZERO,
        rgb(EditorPalette::HAIRLINE_DARK),
    );

    // Header tabs: `Project` | `Details` (`VESettingPanelMainTabControl.qml`).
    let tab_bg = header_bg;
    let tab_cy = header_rect.center().y.round();
    let mut tx = (header_rect.min.x + 12.0).round();
    for (tab, label) in [
        (ProjectInspectorTab::Project, "Project"),
        (ProjectInspectorTab::Details, "Details"),
    ] {
        let active = state.project_inspector_tab == tab;
        let base_fg = if active {
            rgb(EditorPalette::BRAND_CYAN)
        } else {
            rgb(EditorPalette::TEXT_SECONDARY)
        };
        let tw = cleartype_text.measure_width(ui, label, 12.0, CtWeight::SemiBold, base_fg, tab_bg);
        let trect = Rect::from_min_size(
            Pos2::new(tx - 4.0, header_rect.min.y + 4.0),
            Vec2::new((tw + 8.0).round(), header_rect.height() - 8.0),
        );
        let resp = ui.interact(trect, egui::Id::NULL.with(("ed_pinsp_tab", tab as u8)), Sense::click());
        let fg = if active {
            rgb(EditorPalette::BRAND_CYAN)
        } else if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            rgb(EditorPalette::TEXT_PRIMARY)
        } else {
            rgb(EditorPalette::TEXT_PRIMARY)
        };
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(tx, tab_cy),
            label,
            12.0,
            if active { CtWeight::SemiBold } else { CtWeight::Regular },
            fg,
            tab_bg,
        );
        if resp.clicked() {
            state.project_inspector_tab = tab;
        }
        tx += tw + 22.0;
    }

    if !is_project_tab {
        return Some(body_rect);
    }

    // --- `Project` Tab: `FunctionAssistantIndependentView.qml` ---

    let items: [(&str, &egui::TextureHandle, bool); 6] = [
        (GLOBAL_EDIT_ROWS[0].0, &editor_icons.proj_auto_adjust, GLOBAL_EDIT_ROWS[0].1),
        (GLOBAL_EDIT_ROWS[1].0, &editor_icons.proj_color_match, GLOBAL_EDIT_ROWS[1].1),
        (GLOBAL_EDIT_ROWS[2].0, &editor_icons.proj_loudness, GLOBAL_EDIT_ROWS[2].1),
        (GLOBAL_EDIT_ROWS[3].0, &editor_icons.proj_enhance_voice, GLOBAL_EDIT_ROWS[3].1),
        (GLOBAL_EDIT_ROWS[4].0, &editor_icons.proj_enhance_quality, GLOBAL_EDIT_ROWS[4].1),
        (GLOBAL_EDIT_ROWS[5].0, &editor_icons.proj_retouch, GLOBAL_EDIT_ROWS[5].1),
    ];

    let total_h = 34.0 + 24.0 + 34.0 + 58.0 + 20.0 + 26.0 + (items.len() as f32) * 44.0 + 12.0;
    let max_scroll = (total_h - body_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| body_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            *scroll_y = (*scroll_y - dy).clamp(0.0, max_scroll);
        }
    } else {
        *scroll_y = scroll_y.clamp(0.0, max_scroll);
    }

    let left_x = (body_rect.min.x + 12.0).round();
    let right_x = (body_rect.max.x - 12.0).round();
    let content_w = (right_x - left_x).max(120.0);
    let glow_blend_bg = Color32::from_rgb(0x21, 0x33, 0x39);

    ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
        ui.set_clip_rect(body_rect);
        let mut y = (body_rect.min.y + 34.0 - *scroll_y).round();

        // 1. `Smart suggestions` + purple Pro diamond (`FunctionAssistantAIRecommendWelcomeView.qml` L25-56).
        let ss_label = "Smart suggestions";
        let ss_fg = Color32::from_rgb(0x88, 0x90, 0x95);
        let ss_w = cleartype_text.measure_width(ui, ss_label, 13.5, CtWeight::SemiBold, ss_fg, glow_blend_bg);
        let ss_cy = (y + 8.0).round();
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, ss_cy),
            ss_label,
            13.5,
            CtWeight::SemiBold,
            ss_fg,
            glow_blend_bg,
        );
        ui.painter().image(
            editor_icons.proj_vip_diamond.id(),
            Rect::from_min_size(Pos2::new((left_x + ss_w + 6.0).round(), (ss_cy - 7.0).round()), Vec2::splat(14.0)),
            uv,
            Color32::WHITE,
        );
        y += 24.0;

        // 2. Headline (`"Find out how your video can be improved"`, `LVFont.H5Headline16`).
        let headline = "Find out how your video can be improved";
        let head_fg = Color32::from_rgb(0xF2, 0xF2, 0xF5);
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, (y + 10.0).round()),
            headline,
            14.5,
            CtWeight::SemiBold,
            head_fg,
            glow_blend_bg,
        );
        y += 34.0;

        // 3. Rounded `✦ Analyze` pill (`radius: 16, height: 32, #0FFFFFFF, 1px #FFFFFF14`).
        let btn_label = "Analyze";
        let btn_fg = Color32::from_rgb(0x28, 0xE2, 0xE8);
        let btn_tw = cleartype_text.measure_width(ui, btn_label, 12.0, CtWeight::SemiBold, btn_fg, glow_blend_bg);
        let btn_w = (12.0 + 16.0 + 5.0 + btn_tw + 14.0).round();
        let btn_rect = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(btn_w, 32.0));
        let btn_resp = ui.interact(btn_rect, egui::Id::NULL.with("ed_proj_analyze_btn"), Sense::click());
        let btn_fill = if btn_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 28)
        } else {
            Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 16)
        };
        ui.painter().rect(
            btn_rect,
            CornerRadius::same(16),
            btn_fill,
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 20)),
            StrokeKind::Inside,
        );
        ui.painter().image(
            editor_icons.proj_analyze_star.id(),
            Rect::from_min_size(
                Pos2::new((btn_rect.min.x + 12.0).round(), (btn_rect.center().y - 8.0).round()),
                Vec2::splat(16.0),
            ),
            uv,
            Color32::WHITE,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((btn_rect.min.x + 33.0).round(), btn_rect.center().y.round()),
            btn_label,
            12.0,
            CtWeight::SemiBold,
            btn_fg,
            Color32::from_rgb(0x2A, 0x3C, 0x42),
        );
        if btn_resp.clicked() {
            *on_toast = Some("Analyzing timeline for smart suggestions...".to_owned());
        }
        y += 58.0;

        // 4. `1px` `Line_Level2` separator (`FunctionAssistantFixedRecommendView.qml` L133).
        ui.painter().rect_filled(
            Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 1.0)),
            CornerRadius::ZERO,
            Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 22),
        );
        y += 20.0;

        // 5. `Global edits` + purple Pro diamond.
        let ge_label = "Global edits";
        let ge_fg = Color32::from_rgb(0x9E, 0x9E, 0xA4);
        let ge_w = cleartype_text.measure_width(ui, ge_label, 13.5, CtWeight::Medium, ge_fg, panel_bg);
        let ge_cy = (y + 8.0).round();
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, ge_cy),
            ge_label,
            13.5,
            CtWeight::Medium,
            ge_fg,
            panel_bg,
        );
        ui.painter().image(
            editor_icons.proj_vip_diamond.id(),
            Rect::from_min_size(Pos2::new((left_x + ge_w + 6.0).round(), (ge_cy - 7.0).round()), Vec2::splat(14.0)),
            uv,
            Color32::WHITE,
        );
        y += 26.0;

        // 6. Global edits cards (`FixedFunctionAssistantItem.qml`: `height: 40`, `radius: 8`, `spacing: 4`,
        //    translucent `rgba(255,255,255,11)` fill + crisp `1px` `rgba(255,255,255,21)` border).
        for (idx, &(label, icon_tex, has_chevron)) in items.iter().enumerate() {
            let card_rect = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 40.0));
            let hit = card_rect.intersect(body_rect);
            let resp = if hit.is_positive() {
                ui.interact(hit, egui::Id::NULL.with(("ed_proj_ge", idx)), Sense::click())
            } else {
                ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_proj_ge", idx)), Sense::hover())
            };
            let card_fill = if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 22)
            } else {
                Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 11)
            };
            let text_blend_bg = if resp.hovered() {
                Color32::from_rgb(0x36, 0x3A, 0x3C)
            } else {
                Color32::from_rgb(0x2E, 0x31, 0x33)
            };
            ui.painter().rect(
                card_rect,
                CornerRadius::same(8),
                card_fill,
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 21)),
                StrokeKind::Inside,
            );
            ui.painter().image(
                icon_tex.id(),
                Rect::from_min_size(
                    Pos2::new((card_rect.min.x + 12.0).round(), (card_rect.center().y - 12.0).round()),
                    Vec2::splat(24.0),
                ),
                uv,
                Color32::WHITE,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((card_rect.min.x + 48.0).round(), card_rect.center().y.round()),
                label,
                12.0,
                CtWeight::Medium,
                rgb(EditorPalette::TEXT_PRIMARY),
                text_blend_bg,
            );

            if has_chevron {
                // Submenu row (`Retouch face`): right-pointing chevron `>` instead of checkbox.
                let cx = (card_rect.max.x - 18.0).round();
                let cy = card_rect.center().y.round();
                let chev_stroke = Stroke::new(1.3, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 150));
                ui.painter().line_segment([Pos2::new(cx - 2.0, cy - 3.5), Pos2::new(cx + 1.5, cy)], chev_stroke);
                ui.painter().line_segment([Pos2::new(cx + 1.5, cy), Pos2::new(cx - 2.0, cy + 3.5)], chev_stroke);
                if resp.clicked() {
                    *on_toast = Some("Retouch face options opened".to_owned());
                }
            } else {
                // Right `12×12` rounded (`r=3`) checkbox (`CheckButtonOff` `#FFFFFF33` / `CheckButtonOn` `#00C1CD`).
                let chk_rect = Rect::from_min_size(
                    Pos2::new((card_rect.max.x - 12.0 - 12.0).round(), (card_rect.center().y - 6.0).round()),
                    Vec2::splat(12.0),
                );
                let checked = state.global_edits[idx];
                if checked {
                    ui.painter().rect_filled(chk_rect, CornerRadius::same(3), rgb(EditorPalette::BRAND_CYAN));
                    let c = chk_rect.center();
                    ui.painter().line_segment(
                        [Pos2::new(c.x - 2.6, c.y + 0.2), Pos2::new(c.x - 0.6, c.y + 2.2)],
                        Stroke::new(1.4, Color32::WHITE),
                    );
                    ui.painter().line_segment(
                        [Pos2::new(c.x - 0.6, c.y + 2.2), Pos2::new(c.x + 3.0, c.y - 1.6)],
                        Stroke::new(1.4, Color32::WHITE),
                    );
                } else {
                    ui.painter().rect_filled(
                        chk_rect,
                        CornerRadius::same(3),
                        Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 58),
                    );
                }
                if resp.clicked() {
                    state.global_edits[idx] = !checked;
                    *on_toast = Some(if state.global_edits[idx] {
                        format!("{label} applied")
                    } else {
                        format!("{label} removed")
                    });
                }
            }
            y += 44.0;
        }
    });

    None
}

/// Exact CapCut 9.9 `Global edits` row order and right-side affordance (`false` = checkbox, `true` = `>` chevron).
const GLOBAL_EDIT_ROWS: [(&str, bool); 6] = [
    ("Make colors better", false),
    ("Make colors consistent", false),
    ("Make volume consistent", false),
    ("Make voice clearer", false),
    ("Make video clearer", false),
    ("Retouch face", true),
];

/// Paints CapCut's soft radial `#00BFFF` ambient glow (`background.svg`) starting cleanly at the top
/// edge of `body_rect` (below the flat dark `Project | Details` header bar).
fn paint_smart_suggestions_glow(painter: &egui::Painter, body_rect: Rect) {
    let glow_h = 260.0_f32.min(body_rect.height());
    let glow_rect = Rect::from_min_size(body_rect.min, Vec2::new(body_rect.width(), glow_h));
    let mut mesh = egui::Mesh::default();
    let cx = body_rect.min.x + body_rect.width() * 0.28;
    let cy = body_rect.min.y;
    let c_peak = Color32::from_rgba_unmultiplied(0x00, 0xBF, 0xFF, 44);
    let c_left = Color32::from_rgba_unmultiplied(0x00, 0xBF, 0xFF, 32);
    let c_right = Color32::from_rgba_unmultiplied(0x00, 0xBF, 0xFF, 10);
    let c_mid = Color32::from_rgba_unmultiplied(0x00, 0xBF, 0xFF, 18);
    let c_zero = Color32::from_rgba_unmultiplied(0x00, 0xBF, 0xFF, 0);

    let y0 = glow_rect.min.y;
    let ym = glow_rect.min.y + glow_h * 0.48;
    let y2 = glow_rect.max.y;

    let verts = [
        // Row 0 (top edge of body, flush below header hairline): 0, 1, 2
        (Pos2::new(glow_rect.min.x, y0), c_left),
        (Pos2::new(cx, cy), c_peak),
        (Pos2::new(glow_rect.max.x, y0), c_right),
        // Row 1 (mid fade behind upper Global edits cards): 3, 4, 5
        (Pos2::new(glow_rect.min.x, ym), Color32::from_rgba_unmultiplied(0x00, 0xBF, 0xFF, 10)),
        (Pos2::new(cx, ym), c_mid),
        (Pos2::new(glow_rect.max.x, ym), Color32::from_rgba_unmultiplied(0x00, 0xBF, 0xFF, 4)),
        // Row 2 (bottom fade to 0): 6, 7, 8
        (Pos2::new(glow_rect.min.x, y2), c_zero),
        (Pos2::new(cx, y2), c_zero),
        (Pos2::new(glow_rect.max.x, y2), c_zero),
    ];
    for (p, c) in verts {
        mesh.colored_vertex(p, c);
    }
    for (a, b, c, d) in [
        (0, 1, 4, 3),
        (1, 2, 5, 4),
        (3, 4, 7, 6),
        (4, 5, 8, 7),
    ] {
        mesh.add_triangle(a, b, c);
        mesh.add_triangle(a, c, d);
    }
    painter.with_clip_rect(body_rect).add(Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::GLOBAL_EDIT_ROWS;

    #[test]
    fn global_edits_order_and_retouch_chevron_match_capcut() {
        assert_eq!(
            GLOBAL_EDIT_ROWS,
            [
                ("Make colors better", false),
                ("Make colors consistent", false),
                ("Make volume consistent", false),
                ("Make voice clearer", false),
                ("Make video clearer", false),
                ("Retouch face", true),
            ]
        );
    }
}
