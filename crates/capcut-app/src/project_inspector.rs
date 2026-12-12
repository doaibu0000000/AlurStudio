//! CapCut 9.9-matched `Project | Details` Inspector (`FunctionAssistantIndependentView.qml`,
//! `FunctionAssistantAIRecommendWelcomeView.qml`, `FunctionAssistantFixedRecommendView.qml`,
//! and `FixedFunctionAssistantItem.qml`).
//!
//! Shown in Panel 2 whenever the Timeline contains clips and no clip is currently selected.

use capcut_core::editor::{
    EditorLayoutMetrics, EditorPalette, EditorWorkspaceState, ProjectInspectorTab,
};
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

    // Panel shell: when `Project` is active (`FunctionAssistantIndependentView.qml`), the `#00BFFF`
    // radial ambient glow flows seamlessly across both the `32px` tab header and the top of the body.
    if is_project_tab {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(r), panel_bg);
        paint_smart_suggestions_glow(ui.painter(), rect);
        ui.painter().rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.min.x, (header_rect.max.y - 1.0).round()),
                Vec2::new(rect.width(), 1.0),
            ),
            CornerRadius::ZERO,
            Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 12),
        );
    } else {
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
        ui.painter().rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.min.x, (header_rect.max.y - 1.0).round()),
                Vec2::new(rect.width(), 1.0),
            ),
            CornerRadius::ZERO,
            rgb(EditorPalette::HAIRLINE_DARK),
        );
    }

    // Header tabs: `Project` | `Details` (`VESettingPanelMainTabControl.qml`).
    let tab_bg = if is_project_tab {
        Color32::from_rgb(0x1E, 0x35, 0x3C)
    } else {
        header_bg
    };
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

    let items: [(&str, &egui::TextureHandle); 6] = [
        ("Make colors better", &editor_icons.proj_auto_adjust),
        ("Make colors consistent", &editor_icons.proj_color_match),
        ("Make volume consistent", &editor_icons.proj_loudness),
        ("Make voice clearer", &editor_icons.proj_enhance_voice),
        ("Retouch face", &editor_icons.proj_retouch),
        ("Make video clearer", &editor_icons.proj_enhance_quality),
    ];

    let total_h = 36.0 + 18.0 + 6.0 + 26.0 + 16.0 + 32.0 + 26.0 + 18.0 + 12.0 + (items.len() as f32) * 46.0 + 12.0;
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
        let mut y = (body_rect.min.y + 36.0 - *scroll_y).round();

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
        y += 60.0;

        // 4. `1px` `Line_Level2` separator (`FunctionAssistantFixedRecommendView.qml` L133).
        ui.painter().rect_filled(
            Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 1.0)),
            CornerRadius::ZERO,
            Color32::from_rgb(0x32, 0x35, 0x38),
        );
        y += 22.0;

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

        // 6. Global edits cards (`FixedFunctionAssistantItem.qml`: `height: 42`, `radius: 8`, `spacing: 4`).
        for (idx, &(label, icon_tex)) in items.iter().enumerate() {
            let card_rect = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 42.0));
            let hit = card_rect.intersect(body_rect);
            let resp = if hit.is_positive() {
                ui.interact(hit, egui::Id::NULL.with(("ed_proj_ge", idx)), Sense::click())
            } else {
                ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_proj_ge", idx)), Sense::hover())
            };
            let card_bg = if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x33, 0x33, 0x37)
            } else {
                Color32::from_rgb(0x2D, 0x2D, 0x30)
            };
            ui.painter().rect_filled(card_rect, CornerRadius::same(8), card_bg);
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
                card_bg,
            );

            // Right `12×12` rounded (`r=4`) checkbox (`CheckButtonOff` `#FFFFFF33` / `CheckButtonOn` `#00C1CD`).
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
                    Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 51),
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
            y += 46.0;
        }
    });

    None
}

/// Paints CapCut's soft radial `#00BFFF` ambient glow (`background.svg`) at the top of the `Project` tab,
/// chamfered inside the `8px` top panel corners so nothing bleeds outside the rounded panel shell.
fn paint_smart_suggestions_glow(painter: &egui::Painter, panel_rect: Rect) {
    let glow_h = 280.0_f32.min(panel_rect.height());
    let glow_rect = Rect::from_min_size(panel_rect.min, Vec2::new(panel_rect.width(), glow_h));
    let mut mesh = egui::Mesh::default();
    let cx = panel_rect.min.x + panel_rect.width() * 0.27;
    let cy = panel_rect.min.y;
    let c_peak = Color32::from_rgba_unmultiplied(0x00, 0xBF, 0xFF, 44);
    let c_mid = Color32::from_rgba_unmultiplied(0x00, 0xBF, 0xFF, 16);
    let c_top_r = Color32::from_rgba_unmultiplied(0x00, 0xBF, 0xFF, 10);
    let c_zero = Color32::from_rgba_unmultiplied(0x00, 0xBF, 0xFF, 0);

    let r_in = 6.0_f32.min(glow_rect.width() * 0.25);
    let y0 = glow_rect.min.y;
    let y1 = (glow_rect.min.y + r_in).min(glow_rect.max.y);
    let ym = glow_rect.min.y + glow_h * 0.50;
    let y2 = glow_rect.max.y;

    let verts = [
        // Row 0 (top edge inset inside rounded corners): 0, 1, 2
        (Pos2::new(glow_rect.min.x + r_in, y0), c_mid),
        (Pos2::new(cx, cy), c_peak),
        (Pos2::new(glow_rect.max.x - r_in, y0), c_top_r),
        // Row 1 (just below top corner radius, full width): 3, 4, 5
        (Pos2::new(glow_rect.min.x, y1), c_mid),
        (Pos2::new(cx, y1), c_peak),
        (Pos2::new(glow_rect.max.x, y1), c_top_r),
        // Row 2 (mid fade): 6, 7, 8
        (Pos2::new(glow_rect.min.x, ym), Color32::from_rgba_unmultiplied(0x00, 0xBF, 0xFF, 8)),
        (Pos2::new(cx, ym), c_mid),
        (Pos2::new(glow_rect.max.x, ym), Color32::from_rgba_unmultiplied(0x00, 0xBF, 0xFF, 4)),
        // Row 3 (bottom fade to 0): 9, 10, 11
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
        (6, 7, 10, 9),
        (7, 8, 11, 10),
    ] {
        mesh.add_triangle(a, b, c);
        mesh.add_triangle(a, c, d);
    }
    painter.with_clip_rect(panel_rect).add(Shape::mesh(mesh));
}
