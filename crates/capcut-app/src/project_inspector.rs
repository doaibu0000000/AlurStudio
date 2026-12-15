//! CapCut 9.9-matched `Project | Details` Inspector (`FunctionAssistantIndependentView.qml`,
//! `FunctionAssistantAIRecommendWelcomeView.qml`, `FunctionAssistantFixedRecommendView.qml`,
//! and `FixedFunctionAssistantItem.qml`).
//!
//! Shown in Panel 2 whenever the Timeline contains clips and no clip is currently selected.

use capcut_core::editor::{
    EditorLayoutMetrics, EditorPalette, MediaAssetKind, ProjectInspectorTab, VideoBasicSubTab,
    VideoInspectorTab,
};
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

    let extra_h = [0usize, 3].into_iter().filter(|&i| state.global_edits[i]).count() as f32 * 38.0;
    let total_h = 34.0 + 24.0 + 34.0 + 58.0 + 20.0 + 26.0 + (items.len() as f32) * 44.0 + extra_h + 12.0;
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
            let expanded = matches!(idx, 0 | 3) && state.global_edits[idx];
            let card_h = if expanded { 78.0 } else { 40.0 };
            let card_rect = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, card_h));
            let header_rect_row = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 40.0));
            let hit = header_rect_row.intersect(body_rect);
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
                    Pos2::new((header_rect_row.min.x + 12.0).round(), (header_rect_row.center().y - 12.0).round()),
                    Vec2::splat(24.0),
                ),
                uv,
                Color32::WHITE,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((header_rect_row.min.x + 48.0).round(), header_rect_row.center().y.round()),
                label,
                12.0,
                CtWeight::Medium,
                rgb(EditorPalette::TEXT_PRIMARY),
                text_blend_bg,
            );

            if has_chevron {
                // Submenu row (`Retouch face`): right-pointing chevron `>` instead of checkbox.
                let cx = (header_rect_row.max.x - 18.0).round();
                let cy = header_rect_row.center().y.round();
                let chev_stroke = Stroke::new(1.3, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 150));
                ui.painter().line_segment([Pos2::new(cx - 2.0, cy - 3.5), Pos2::new(cx + 1.5, cy)], chev_stroke);
                ui.painter().line_segment([Pos2::new(cx + 1.5, cy), Pos2::new(cx - 2.0, cy + 3.5)], chev_stroke);
                if resp.clicked() {
                    let playhead = state.timeline_playhead_secs;
                    let is_visual = |c: &&timeline::TimelineClip| {
                        state.effective_clip_kind(c) != Some(MediaAssetKind::Audio)
                    };
                    let target_clip_id = state
                        .timeline_clips
                        .iter()
                        .filter(is_visual)
                        .filter(|c| c.start_secs <= playhead && playhead <= c.end_secs())
                        .min_by_key(|c| c.track_index)
                        .or_else(|| state.timeline_clips.iter().find(is_visual))
                        .map(|c| c.id);
                    if let Some(clip_id) = target_clip_id {
                        state.select_single_timeline_clip(clip_id);
                        state.video_inspector_tab = VideoInspectorTab::Video;
                        state.video_sub_tab = VideoBasicSubTab::Retouch;
                        ui.ctx().data_mut(|d| {
                            d.insert_temp(egui::Id::NULL.with("ed_vret_top_pill"), 0usize);
                            d.insert_temp(egui::Id::NULL.with(("ed_vret_auto", "chk")), true);
                            d.insert_temp(egui::Id::NULL.with("ed_vret_focus_auto"), true);
                        });
                    } else {
                        *on_toast = Some("Add a video or image clip first".to_owned());
                    }
                }
            } else {
                // Right `12×12` rounded (`r=3`) checkbox (`CheckButtonOff` `#FFFFFF33` / `CheckButtonOn` `#00C1CD`).
                let chk_rect = Rect::from_min_size(
                    Pos2::new((header_rect_row.max.x - 12.0 - 12.0).round(), (header_rect_row.center().y - 6.0).round()),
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
                    if idx == 1 {
                        let clicked_on_chk = resp
                            .interact_pointer_pos()
                            .is_some_and(|p| chk_rect.expand(4.0).contains(p));
                        if checked && clicked_on_chk {
                            state.global_edits[1] = false;
                            *on_toast = Some("Make colors consistent removed".to_owned());
                        } else {
                            let playhead = state.timeline_playhead_secs;
                            let init_t = state
                                .timeline_clips
                                .iter()
                                .find(|c| {
                                    state.effective_clip_kind(c) != Some(MediaAssetKind::Audio)
                                        && c.start_secs <= playhead
                                        && playhead <= c.end_secs()
                                })
                                .or_else(|| {
                                    state.timeline_clips.iter().find(|c| {
                                        state.effective_clip_kind(c) != Some(MediaAssetKind::Audio)
                                    })
                                })
                                .map(|c| ((playhead - c.start_secs) / c.duration_secs()).clamp(0.0, 1.0) as f32)
                                .unwrap_or(0.25);
                            ui.ctx().data_mut(|d| {
                                d.insert_temp(egui::Id::NULL.with("ed_proj_src_frame_open"), true);
                                d.insert_temp(egui::Id::NULL.with("ed_proj_src_frame_tab"), 0usize);
                                d.insert_temp(egui::Id::NULL.with("ed_proj_src_frame_t"), init_t);
                            });
                        }
                    } else {
                        state.global_edits[idx] = !checked;
                        *on_toast = Some(if state.global_edits[idx] {
                            format!("{label} applied")
                        } else {
                            format!("{label} removed")
                        });
                    }
                }
            }

            if expanded {
                let (key_prefix, default_val, tick_count) = if idx == 3 {
                    ("ed_proj_ge_voice", 75.0_f32, 5usize)
                } else {
                    ("ed_proj_ge_colors", 52.0_f32, 1usize)
                };
                paint_global_edit_expanded_slider(
                    ui,
                    card_rect,
                    body_rect,
                    key_prefix,
                    default_val,
                    tick_count,
                    cleartype_text,
                );
            }

            y += card_h + 4.0;
        }
    });

    None
}

/// Paints the expanded divider + `0..=100` intensity slider + split spinbox inside a checked Global edits card.
#[allow(clippy::too_many_arguments)]
fn paint_global_edit_expanded_slider(
    ui: &mut egui::Ui,
    card_rect: Rect,
    body_rect: Rect,
    key_prefix: &str,
    default_val: f32,
    tick_count: usize,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let y = card_rect.min.y;
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new((card_rect.min.x + 12.0).round(), (y + 40.0).round()),
            Vec2::new((card_rect.width() - 24.0).max(20.0), 1.0),
        ),
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 18),
    );

    let val_id = egui::Id::NULL.with((key_prefix, "val"));
    let mut val = ui.ctx().data(|d| d.get_temp::<f32>(val_id)).unwrap_or(default_val);
    let sy = (y + 59.0).round();
    let box_w = 56.0;
    let box_rect = Rect::from_min_size(
        Pos2::new((card_rect.max.x - 12.0 - box_w).round(), (sy - 10.0).round()),
        Vec2::new(box_w, 20.0),
    );
    let track_min = (card_rect.min.x + 14.0).round();
    let track_max = (box_rect.min.x - 12.0).max(track_min + 30.0);

    let sl_hit = Rect::from_min_max(
        Pos2::new(track_min - 4.0, sy - 9.0),
        Pos2::new(track_max + 4.0, sy + 9.0),
    )
    .intersect(body_rect);
    if sl_hit.is_positive() {
        let s_resp = ui.interact(sl_hit, egui::Id::NULL.with((key_prefix, "sl")), Sense::click_and_drag());
        if s_resp.hovered() || s_resp.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if let Some(p) = s_resp
            .interact_pointer_pos()
            .filter(|_| s_resp.clicked() || s_resp.dragged())
        {
            let t = ((p.x - track_min) / (track_max - track_min)).clamp(0.0, 1.0);
            val = (t * 100.0).round();
            ui.ctx().data_mut(|d| d.insert_temp(val_id, val));
        }
    }

    let t = (val / 100.0).clamp(0.0, 1.0);
    let kx = track_min + t * (track_max - track_min);
    ui.painter().hline(
        track_min..=track_max,
        sy,
        Stroke::new(2.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 56)),
    );
    if tick_count > 1 {
        for ti in 0..tick_count {
            let frac = ti as f32 / (tick_count - 1) as f32;
            let tx = (track_min + frac * (track_max - track_min)).round();
            let tc = if frac <= t + 0.005 {
                Color32::from_rgb(0xE6, 0xE6, 0xE8)
            } else {
                Color32::from_rgb(0xD0, 0xD0, 0xD6)
            };
            ui.painter().line_segment(
                [Pos2::new(tx, sy - 3.2), Pos2::new(tx, sy + 3.2)],
                Stroke::new(1.4, tc),
            );
        }
    } else {
        ui.painter().line_segment(
            [Pos2::new(track_min, sy - 3.0), Pos2::new(track_min, sy + 3.0)],
            Stroke::new(1.5, Color32::from_rgb(0xE6, 0xE6, 0xE8)),
        );
    }
    if kx > track_min + 0.5 {
        ui.painter().hline(
            track_min..=kx,
            sy,
            Stroke::new(2.2, Color32::from_rgb(0xE6, 0xE6, 0xE8)),
        );
    }
    ui.painter().rect_filled(
        Rect::from_center_size(Pos2::new(kx, sy), Vec2::new(7.0, 13.0)),
        CornerRadius::same(3),
        Color32::from_rgb(0xF0, 0xF0, 0xF4),
    );

    let btn_w = 14.0;
    let gap = 3.0;
    let val_r = Rect::from_min_max(
        box_rect.min,
        Pos2::new((box_rect.max.x - btn_w - gap).round(), box_rect.max.y),
    );
    let btn_r = Rect::from_min_max(
        Pos2::new((box_rect.max.x - btn_w).round(), box_rect.min.y),
        box_rect.max,
    );
    let val_bg = Color32::from_rgb(0x18, 0x18, 0x1A);
    let btn_bg = Color32::from_rgb(0x3C, 0x3C, 0x40);
    ui.painter().rect_filled(val_r, CornerRadius::same(4), val_bg);
    ui.painter().rect_filled(btn_r, CornerRadius::same(4), btn_bg);
    let btn_hit = btn_r.intersect(body_rect);
    if btn_hit.is_positive() {
        let b_resp = ui.interact(btn_hit, egui::Id::NULL.with((key_prefix, "spin")), Sense::click_and_drag());
        if b_resp.hovered() || b_resp.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if b_resp.clicked() {
            let cy = btn_r.center().y;
            let py = b_resp.interact_pointer_pos().map_or(cy, |p| p.y);
            val = (val + if py < cy { 1.0 } else { -1.0 }).clamp(0.0, 100.0);
            ui.ctx().data_mut(|d| d.insert_temp(val_id, val));
        } else if b_resp.dragged() {
            let dy = b_resp.drag_delta().y;
            if dy.abs() > 0.5 {
                val = (val - dy * 0.5).round().clamp(0.0, 100.0);
                ui.ctx().data_mut(|d| d.insert_temp(val_id, val));
            }
        }
    }
    let txt = format!("{val:.0}");
    cleartype_text.paint_center_w(
        ui,
        val_r.center().round(),
        &txt,
        10.5,
        CtWeight::Regular,
        Color32::from_rgb(0xE0, 0xE0, 0xE6),
        val_bg,
    );
    let ax = btn_r.center().x;
    let ay = btn_r.center().y;
    let st = Stroke::new(1.35, Color32::from_rgb(0xE8, 0xE8, 0xEC));
    ui.painter().line_segment([Pos2::new(ax - 2.3, ay - 2.2), Pos2::new(ax, ay - 4.4)], st);
    ui.painter().line_segment([Pos2::new(ax, ay - 4.4), Pos2::new(ax + 2.3, ay - 2.2)], st);
    ui.painter().line_segment([Pos2::new(ax - 2.3, ay + 2.2), Pos2::new(ax, ay + 4.4)], st);
    ui.painter().line_segment([Pos2::new(ax, ay + 4.4), Pos2::new(ax + 2.3, ay + 2.2)], st);
}

/// Renders CapCut's `Select source frame` modal dialog triggered by
/// `Project > Global edits > Make colors consistent`.
#[allow(clippy::too_many_arguments)]
pub fn show_select_source_frame_dialog(
    ui: &mut egui::Ui,
    full: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut crate::editor::EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) -> Option<String> {
    let open_id = egui::Id::NULL.with("ed_proj_src_frame_open");
    let open = ui.ctx().data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if !open {
        return None;
    }

    let tab_id = egui::Id::NULL.with("ed_proj_src_frame_tab");
    let t_id = egui::Id::NULL.with("ed_proj_src_frame_t");
    let tex_id = egui::Id::NULL.with("ed_proj_src_frame_tex");
    let tex_key_id = egui::Id::NULL.with("ed_proj_src_frame_tex_key");
    let local_path_id = egui::Id::NULL.with("ed_proj_src_frame_local_path");
    let local_tex_id = egui::Id::NULL.with("ed_proj_src_frame_local_tex");
    let local_res_id = egui::Id::NULL.with("ed_proj_src_frame_local_res");

    let mut active_tab = ui.ctx().data(|d| d.get_temp::<usize>(tab_id)).unwrap_or(0);
    let mut t = ui.ctx().data(|d| d.get_temp::<f32>(t_id)).unwrap_or(0.25).clamp(0.0, 1.0);
    let mut local_path = ui
        .ctx()
        .data(|d| d.get_temp::<String>(local_path_id))
        .unwrap_or_default();
    let mut toast_out: Option<String> = None;

    type PendingLocalSlot =
        std::sync::Arc<std::sync::Mutex<Option<(String, Option<egui::ColorImage>)>>>;
    let pending_slot: PendingLocalSlot = ui
        .ctx()
        .data(|d| d.get_temp::<PendingLocalSlot>(local_res_id))
        .unwrap_or_else(|| {
            let arc = std::sync::Arc::new(std::sync::Mutex::new(None));
            ui.ctx().data_mut(|d| d.insert_temp(local_res_id, arc.clone()));
            arc
        });
    if let Ok(mut guard) = pending_slot.try_lock() {
        if let Some((picked_path, maybe_img)) = guard.take() {
            local_path = picked_path.clone();
            ui.ctx()
                .data_mut(|d| d.insert_temp(local_path_id, picked_path));
            if let Some(img) = maybe_img {
                let handle = ui.ctx().load_texture(
                    "ed_proj_src_frame_local_preview",
                    img,
                    egui::TextureOptions::LINEAR,
                );
                ui.ctx().data_mut(|d| d.insert_temp(local_tex_id, handle));
            }
        }
    }

    let playhead = state.timeline_playhead_secs;
    let target_clip = state
        .timeline_clips
        .iter()
        .find(|c| {
            state.effective_clip_kind(c) != Some(MediaAssetKind::Audio)
                && c.start_secs <= playhead
                && playhead <= c.end_secs()
        })
        .or_else(|| {
            state
                .timeline_clips
                .iter()
                .find(|c| state.effective_clip_kind(c) != Some(MediaAssetKind::Audio))
        })
        .cloned();
    let target_asset = target_clip
        .as_ref()
        .and_then(|c| state.media_by_id(c.media_id))
        .cloned();

    if let (Some(clip), Some(asset)) = (target_clip.as_ref(), target_asset.as_ref()) {
        if asset.kind == MediaAssetKind::Video {
            ui_state.scrub_cache.ensure_cached(
                asset,
                (asset.width.clamp(240, 720), asset.height.clamp(240, 720)),
                ui.ctx().clone(),
            );
            let sample_secs = (clip.trim_in_secs + f64::from(t) * clip.duration_secs())
                .clamp(0.0, asset.duration_secs.max(0.05));
            if let Some((cache_gen, frame_idx)) =
                ui_state.scrub_cache.lookup_nearest_key(asset.id, sample_secs, 2.0)
            {
                let prev_key = ui.ctx().data(|d| d.get_temp::<(u64, u64, usize)>(tex_key_id));
                if prev_key != Some((asset.id, cache_gen, frame_idx)) {
                    if let Some(img) = ui_state.scrub_cache.frame_image(asset.id, cache_gen, frame_idx) {
                        let existing: Option<egui::TextureHandle> =
                            ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(tex_id));
                        let handle = match existing {
                            Some(mut h) => {
                                h.set(img, egui::TextureOptions::LINEAR);
                                h
                            }
                            None => ui.ctx().load_texture(
                                "ed_proj_src_frame_preview",
                                img,
                                egui::TextureOptions::LINEAR,
                            ),
                        };
                        ui.ctx().data_mut(|d| {
                            d.insert_temp(tex_id, handle);
                            d.insert_temp(tex_key_id, (asset.id, cache_gen, frame_idx));
                        });
                    }
                }
            }
        }
    }

    let modal_w = (full.width() * 0.72).clamp(480.0, 720.0).round();
    let modal_h = (full.height() * 0.80).clamp(420.0, 580.0).round();
    let modal_rect = Rect::from_center_size(full.center().round(), Vec2::new(modal_w, modal_h));
    let modal_bg = Color32::from_rgb(0x28, 0x28, 0x2B);
    let border_c = Color32::from_rgb(0x38, 0x38, 0x3D);
    let div_c = Color32::from_rgb(0x34, 0x34, 0x38);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

    egui::Area::new(egui::Id::NULL.with("ed_select_source_frame_modal"))
        .order(egui::Order::Foreground)
        .fixed_pos(full.min)
        .show(ui.ctx(), |ui| {
            ui.set_min_size(full.size());
            ui.set_max_size(full.size());

            // 1. Dark backdrop scrim (blocks clicks to panels underneath).
            let scrim_resp = ui.interact(
                full,
                egui::Id::NULL.with("ed_src_frame_scrim"),
                Sense::click(),
            );
            ui.painter().rect_filled(
                full,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(0, 0, 0, 145),
            );
            if scrim_resp.clicked() && !modal_rect.contains(scrim_resp.interact_pointer_pos().unwrap_or_default()) {
                ui.ctx().data_mut(|d| d.insert_temp(open_id, false));
            }
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                ui.ctx().data_mut(|d| d.insert_temp(open_id, false));
            }

            // Consume pointer clicks inside the modal container.
            let _ = ui.interact(
                modal_rect,
                egui::Id::NULL.with("ed_src_frame_card"),
                Sense::click(),
            );
            ui.painter().rect(
                modal_rect,
                CornerRadius::same(10),
                modal_bg,
                Stroke::new(1.0, border_c),
                StrokeKind::Inside,
            );

            // 2. Title header (`Select source frame`).
            let header_h = 44.0;
            let header_rect = Rect::from_min_size(modal_rect.min, Vec2::new(modal_w, header_h));
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((header_rect.min.x + 18.0).round(), header_rect.center().y.round()),
                "Select source frame",
                13.5,
                CtWeight::Medium,
                Color32::from_rgb(0xEC, 0xEC, 0xF0),
                modal_bg,
            );
            ui.painter().rect_filled(
                Rect::from_min_size(
                    Pos2::new(modal_rect.min.x, header_rect.max.y.round()),
                    Vec2::new(modal_w, 1.0),
                ),
                CornerRadius::ZERO,
                div_c,
            );

            // 3. Bottom footer (`OK` cyan button + `Cancel` dark gray button).
            let footer_h = 52.0;
            let footer_rect = Rect::from_min_size(
                Pos2::new(modal_rect.min.x, (modal_rect.max.y - footer_h).round()),
                Vec2::new(modal_w, footer_h),
            );
            ui.painter().rect_filled(
                Rect::from_min_size(footer_rect.min, Vec2::new(modal_w, 1.0)),
                CornerRadius::ZERO,
                div_c,
            );

            let btn_w = 68.0;
            let btn_h = 26.0;
            let btn_y = (footer_rect.center().y - btn_h * 0.5).round();
            let cancel_r = Rect::from_min_size(
                Pos2::new((footer_rect.max.x - 18.0 - btn_w).round(), btn_y),
                Vec2::new(btn_w, btn_h),
            );
            let ok_r = Rect::from_min_size(
                Pos2::new((cancel_r.min.x - 8.0 - btn_w).round(), btn_y),
                Vec2::new(btn_w, btn_h),
            );

            let cancel_resp = ui.interact(
                cancel_r,
                egui::Id::NULL.with("ed_src_frame_cancel"),
                Sense::click(),
            );
            let cancel_bg = if cancel_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x4A, 0x4A, 0x50)
            } else {
                Color32::from_rgb(0x3C, 0x3C, 0x41)
            };
            ui.painter().rect_filled(cancel_r, CornerRadius::same(4), cancel_bg);
            cleartype_text.paint_center_w(
                ui,
                cancel_r.center().round(),
                "Cancel",
                11.5,
                CtWeight::Regular,
                Color32::from_rgb(0xDC, 0xDC, 0xE2),
                cancel_bg,
            );
            if cancel_resp.clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(open_id, false));
            }

            let ok_resp = ui.interact(
                ok_r,
                egui::Id::NULL.with("ed_src_frame_ok"),
                Sense::click(),
            );
            let ok_bg = if ok_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x18, 0xD2, 0xDE)
            } else {
                rgb(EditorPalette::BRAND_CYAN)
            };
            ui.painter().rect_filled(ok_r, CornerRadius::same(4), ok_bg);
            cleartype_text.paint_center_w(
                ui,
                ok_r.center().round(),
                "OK",
                11.5,
                CtWeight::SemiBold,
                Color32::WHITE,
                ok_bg,
            );
            if ok_resp.clicked() {
                state.global_edits[1] = true;
                ui.ctx().data_mut(|d| d.insert_temp(open_id, false));
                toast_out = Some("Make colors consistent applied".to_owned());
            }

            // 4. Body region between header and footer.
            let body_top = header_rect.max.y + 14.0;
            let body_bot = footer_rect.min.y - 12.0;
            let inner_l = (modal_rect.min.x + 22.0).round();
            let inner_r = (modal_rect.max.x - 22.0).round();
            let inner_w = (inner_r - inner_l).max(160.0);

            let strip_h = 44.0;
            let caption_h = 20.0;
            let pill_h = 26.0;
            let bottom_stack_h = pill_h + 14.0 + strip_h + 8.0 + caption_h;
            let preview_area_h = (body_bot - body_top - bottom_stack_h - 14.0).clamp(140.0, 340.0);
            let preview_box = Rect::from_min_size(
                Pos2::new(inner_l, body_top),
                Vec2::new(inner_w, preview_area_h),
            );

            // Segmented pill: `Select from video | Local`.
            let tab_y = (preview_box.max.y + 14.0).round();
            let w0 = cleartype_text.measure_width(
                ui,
                "Select from video",
                11.0,
                CtWeight::Medium,
                Color32::WHITE,
                modal_bg,
            ) + 20.0;
            let w1 = cleartype_text.measure_width(
                ui,
                "Local",
                11.0,
                CtWeight::Medium,
                Color32::WHITE,
                modal_bg,
            ) + 20.0;
            let pill_total_w = (w0 + w1 + 4.0).round();
            let pill_x = (modal_rect.center().x - pill_total_w * 0.5).round();
            let pill_rect = Rect::from_min_size(Pos2::new(pill_x, tab_y), Vec2::new(pill_total_w, pill_h));
            let pill_bg = Color32::from_rgb(0x1E, 0x1E, 0x21);
            ui.painter().rect_filled(pill_rect, CornerRadius::same(5), pill_bg);
            for (ti, &(lbl, tw)) in [("Select from video", w0), ("Local", w1)].iter().enumerate() {
                let tx = if ti == 0 { pill_rect.min.x + 2.0 } else { pill_rect.min.x + 2.0 + w0 };
                let tr = Rect::from_min_size(Pos2::new(tx.round(), pill_rect.min.y + 2.0), Vec2::new(tw, pill_h - 4.0));
                let tr_resp = ui.interact(tr, egui::Id::NULL.with(("ed_src_frame_tab", ti)), Sense::click());
                if tr_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if tr_resp.clicked() {
                    active_tab = ti;
                    ui.ctx().data_mut(|d| d.insert_temp(tab_id, active_tab));
                }
                let is_on = active_tab == ti;
                let bg = if is_on {
                    let f = Color32::from_rgb(0x46, 0x46, 0x4B);
                    ui.painter().rect_filled(tr, CornerRadius::same(4), f);
                    f
                } else {
                    pill_bg
                };
                let fg = if is_on || tr_resp.hovered() {
                    Color32::from_rgb(0xF0, 0xF0, 0xF4)
                } else {
                    Color32::from_rgb(0xB4, 0xB4, 0xBC)
                };
                cleartype_text.paint_center_w(
                    ui,
                    tr.center().round(),
                    lbl,
                    11.0,
                    if is_on { CtWeight::Medium } else { CtWeight::Regular },
                    fg,
                    bg,
                );
            }

            if active_tab == 0 {
                // Frame preview inside `preview_box` preserving clip aspect ratio.
                let preview_tex: Option<egui::TextureHandle> = ui
                    .ctx()
                    .data(|d| d.get_temp::<egui::TextureHandle>(tex_id))
                    .or_else(|| {
                        target_clip
                            .as_ref()
                            .and_then(|c| ui_state.timeline_clip_textures.get(&c.id).map(|(_, h)| h.clone()))
                    })
                    .or_else(|| {
                        target_asset
                            .as_ref()
                            .and_then(|a| ui_state.media_textures.get(&a.id).cloned())
                    })
                    .or_else(|| ui_state.player_live_texture.as_ref().map(|(_, h)| h.clone()));

                let (src_w, src_h) = target_asset
                    .as_ref()
                    .map(|a| (a.width.max(1) as f32, a.height.max(1) as f32))
                    .unwrap_or((16.0, 9.0));
                let aspect = (src_w / src_h).clamp(0.3, 3.0);
                let box_aspect = preview_box.width() / preview_box.height().max(1.0);
                let frame_sz = if aspect < box_aspect {
                    Vec2::new((preview_box.height() * aspect).round(), preview_box.height())
                } else {
                    Vec2::new(preview_box.width(), (preview_box.width() / aspect).round())
                };
                let frame_rect = Rect::from_center_size(preview_box.center().round(), frame_sz);
                ui.painter().rect_filled(frame_rect, CornerRadius::ZERO, Color32::from_rgb(0x10, 0x10, 0x12));
                if let Some(ref tex) = preview_tex {
                    ui.painter().image(tex.id(), frame_rect, uv, Color32::WHITE);
                } else if let Some(strip) = target_asset.as_ref().and_then(|a| ui_state.media_filmstrips.get(&a.id)) {
                    let count = ::media::VIDEO_FILMSTRIP_TILE_COUNT.max(1);
                    let idx = ((t * (count - 1) as f32).round() as usize).min(count - 1);
                    let u0 = idx as f32 / count as f32;
                    let u1 = (idx + 1) as f32 / count as f32;
                    ui.painter().image(
                        strip.id(),
                        frame_rect,
                        Rect::from_min_max(Pos2::new(u0, 0.0), Pos2::new(u1, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    cleartype_text.paint_center_w(
                        ui,
                        frame_rect.center().round(),
                        "No video frame available",
                        12.0,
                        CtWeight::Regular,
                        Color32::from_rgb(0x88, 0x88, 0x90),
                        Color32::from_rgb(0x10, 0x10, 0x12),
                    );
                }

                // Filmstrip scrubber bar.
                let strip_y = (pill_rect.max.y + 14.0).round();
                let strip_rect = Rect::from_min_size(Pos2::new(inner_l, strip_y), Vec2::new(inner_w, strip_h));
                let strip_hit = strip_rect.expand2(Vec2::new(0.0, 8.0));
                let strip_resp = ui.interact(
                    strip_hit,
                    egui::Id::NULL.with("ed_src_frame_strip"),
                    Sense::click_and_drag(),
                );
                if strip_resp.hovered() || strip_resp.dragged() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if let Some(pos) = strip_resp
                    .interact_pointer_pos()
                    .filter(|_| strip_resp.clicked() || strip_resp.dragged())
                {
                    t = ((pos.x - strip_rect.min.x) / strip_rect.width().max(1.0)).clamp(0.0, 1.0);
                    ui.ctx().data_mut(|d| d.insert_temp(t_id, t));
                }

                ui.painter().rect_filled(strip_rect, CornerRadius::same(4), Color32::from_rgb(0x18, 0x18, 0x1A));
                let tile_count = 16usize;
                let tile_w = strip_rect.width() / tile_count as f32;
                let sheet = target_asset
                    .as_ref()
                    .and_then(|a| ui_state.media_filmstrips.get(&a.id));
                let clipped = ui.painter().with_clip_rect(strip_rect);
                for ti in 0..tile_count {
                    let tr = Rect::from_min_size(
                        Pos2::new(strip_rect.min.x + ti as f32 * tile_w, strip_rect.min.y),
                        Vec2::new(tile_w + 0.5, strip_rect.height()),
                    );
                    if let Some(strip_tex) = sheet {
                        let n = ::media::VIDEO_FILMSTRIP_TILE_COUNT.max(1);
                        let si = (ti * n / tile_count).min(n - 1);
                        let u0 = si as f32 / n as f32;
                        let u1 = (si + 1) as f32 / n as f32;
                        clipped.image(
                            strip_tex.id(),
                            tr,
                            Rect::from_min_max(Pos2::new(u0, 0.0), Pos2::new(u1, 1.0)),
                            Color32::WHITE,
                        );
                    } else if let Some(ref tex) = preview_tex {
                        clipped.image(tex.id(), tr, uv, Color32::from_rgb(0xCC, 0xCC, 0xD2));
                    } else {
                        let shade = if ti % 2 == 0 { 0x20 } else { 0x24 };
                        clipped.rect_filled(tr, CornerRadius::ZERO, Color32::from_rgb(shade, shade, shade + 3));
                    }
                }

                // White vertical scrubber needle + top hollow pill handle.
                let hx = (strip_rect.min.x + t * strip_rect.width()).round();
                ui.painter().line_segment(
                    [Pos2::new(hx, strip_rect.min.y), Pos2::new(hx, strip_rect.max.y + 1.0)],
                    Stroke::new(2.0, Color32::WHITE),
                );
                let handle_r = Rect::from_center_size(
                    Pos2::new(hx, strip_rect.min.y - 4.5),
                    Vec2::new(7.0, 9.5),
                );
                ui.painter().rect(
                    handle_r,
                    CornerRadius::same(3),
                    modal_bg,
                    Stroke::new(1.5, Color32::WHITE),
                    StrokeKind::Inside,
                );

                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(strip_rect.min.x, (strip_rect.max.y + 14.0).round()),
                    "Select a frame as the color reference.",
                    11.0,
                    CtWeight::Regular,
                    Color32::from_rgb(0x78, 0x78, 0x80),
                    modal_bg,
                );
            } else {
                // `Local` image reference tab (`media_1797338714135_397b92c2.png`):
                // centered dashed dropzone + cyan `+` circle + bottom `Location` path input + folder button.
                let drop_w = (inner_w * 0.48).clamp(250.0, 310.0).round();
                let drop_h = (preview_box.height() * 0.72).clamp(170.0, 224.0).round();
                let drop_r = Rect::from_center_size(
                    preview_box.center().round(),
                    Vec2::new(drop_w, drop_h),
                );
                let drop_resp = ui.interact(drop_r, egui::Id::NULL.with("ed_src_frame_local"), Sense::click());
                let drop_bg = if drop_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    Color32::from_rgb(0x33, 0x33, 0x38)
                } else {
                    Color32::from_rgb(0x2D, 0x2D, 0x31)
                };
                ui.painter().rect_filled(drop_r, CornerRadius::same(10), drop_bg);
                paint_dashed_rounded_rect(
                    ui.painter(),
                    drop_r,
                    10.0,
                    Color32::from_rgb(0x46, 0x46, 0x4D),
                );

                let local_tex = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(local_tex_id));
                if let Some(ref tex) = local_tex {
                    let [tw, th] = tex.resolution();
                    let ar = (tw.max(1) as f32) / (th.max(1) as f32);
                    let box_ar = drop_r.width() / drop_r.height().max(1.0);
                    let fit = if ar < box_ar {
                        Vec2::new(((drop_r.height() - 12.0) * ar).round(), drop_r.height() - 12.0)
                    } else {
                        Vec2::new(drop_r.width() - 12.0, ((drop_r.width() - 12.0) / ar).round())
                    };
                    let img_r = Rect::from_center_size(drop_r.center().round(), fit);
                    ui.painter().image(tex.id(), img_r, uv, Color32::WHITE);
                } else {
                    let pc = Pos2::new(drop_r.center().x, (drop_r.center().y - 30.0).round());
                    ui.painter().circle_filled(pc, 13.5, rgb(EditorPalette::BRAND_CYAN));
                    let p_st = Stroke::new(2.0, Color32::WHITE);
                    ui.painter().line_segment([Pos2::new(pc.x - 5.5, pc.y), Pos2::new(pc.x + 5.5, pc.y)], p_st);
                    ui.painter().line_segment([Pos2::new(pc.x, pc.y - 5.5), Pos2::new(pc.x, pc.y + 5.5)], p_st);
                    cleartype_text.paint_center_w(
                        ui,
                        Pos2::new(drop_r.center().x, (drop_r.center().y + 12.0).round()),
                        "Click or drag image to this area",
                        13.0,
                        CtWeight::Medium,
                        Color32::from_rgb(0x9C, 0x9C, 0xA4),
                        drop_bg,
                    );
                    cleartype_text.paint_center_w(
                        ui,
                        Pos2::new(drop_r.center().x, (drop_r.center().y + 34.0).round()),
                        "Import an image as the color reference.",
                        11.0,
                        CtWeight::Regular,
                        Color32::from_rgb(0x6E, 0x6E, 0x76),
                        drop_bg,
                    );
                }

                // Dropped file support onto the Local dropzone.
                if let Some(dropped_path) = ui.input(|i| {
                    i.raw
                        .dropped_files
                        .iter()
                        .next()
                        .map(|f| f.path().to_string_lossy().into_owned())
                }) {
                    let slot = pending_slot.clone();
                    let ctx = ui.ctx().clone();
                    std::thread::spawn(move || {
                        let img = crate::cover_selector::decode_single_frame_png(
                            std::path::Path::new(&dropped_path),
                            0.0,
                            MediaAssetKind::Photo,
                            640,
                        );
                        if let Ok(mut g) = slot.lock() {
                            *g = Some((dropped_path, img));
                        }
                        ctx.request_repaint();
                    });
                }

                // Bottom `Location` row aligned across full inner width.
                let loc_y = (pill_rect.max.y + 22.0).round();
                let loc_h = 24.0;
                let loc_cy = (loc_y + loc_h * 0.5).round();
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(inner_l, loc_cy),
                    "Location",
                    11.5,
                    CtWeight::Regular,
                    Color32::from_rgb(0xA4, 0xA4, 0xAC),
                    modal_bg,
                );
                let btn_w = 28.0;
                let folder_r = Rect::from_min_size(
                    Pos2::new((inner_r - btn_w).round(), loc_y),
                    Vec2::new(btn_w, loc_h),
                );
                let folder_resp = ui.interact(
                    folder_r,
                    egui::Id::NULL.with("ed_src_frame_folder"),
                    Sense::click(),
                );
                let folder_bg = if folder_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    Color32::from_rgb(0x46, 0x46, 0x4C)
                } else {
                    Color32::from_rgb(0x38, 0x38, 0x3C)
                };
                ui.painter().rect_filled(folder_r, CornerRadius::same(4), folder_bg);
                let fc = folder_r.center();
                let fst = Stroke::new(1.2, Color32::from_rgb(0xDC, 0xDC, 0xE2));
                ui.painter().add(egui::Shape::closed_line(
                    vec![
                        Pos2::new(fc.x - 6.0, fc.y - 4.0),
                        Pos2::new(fc.x - 1.5, fc.y - 4.0),
                        Pos2::new(fc.x, fc.y - 2.3),
                        Pos2::new(fc.x + 6.0, fc.y - 2.3),
                        Pos2::new(fc.x + 6.0, fc.y + 4.5),
                        Pos2::new(fc.x - 6.0, fc.y + 4.5),
                    ],
                    fst,
                ));

                let field_x = (inner_l + 60.0).round();
                let field_r = Rect::from_min_max(
                    Pos2::new(field_x, loc_y),
                    Pos2::new((folder_r.min.x - 8.0).max(field_x + 80.0), loc_y + loc_h),
                );
                let field_bg = Color32::from_rgb(0x33, 0x33, 0x37);
                ui.painter().rect_filled(field_r, CornerRadius::same(4), field_bg);
                let disp_loc = if local_path.is_empty() {
                    "...".to_owned()
                } else {
                    local_path.clone()
                };
                let loc_fg = if local_path.is_empty() {
                    Color32::from_rgb(0x98, 0x98, 0xA0)
                } else {
                    Color32::from_rgb(0xE0, 0xE0, 0xE6)
                };
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((field_r.min.x + 10.0).round(), loc_cy),
                    &disp_loc,
                    11.0,
                    CtWeight::Regular,
                    loc_fg,
                    field_bg,
                );

                if drop_resp.clicked() || folder_resp.clicked() {
                    let slot = pending_slot.clone();
                    let ctx = ui.ctx().clone();
                    let init_dir = if !local_path.is_empty() {
                        std::path::Path::new(&local_path)
                            .parent()
                            .map(|p| p.to_string_lossy().into_owned())
                            .unwrap_or_default()
                    } else {
                        String::new()
                    };
                    #[cfg(target_os = "windows")]
                    let hwnd = crate::cover_selector::current_active_hwnd_win32();
                    std::thread::spawn(move || {
                        #[cfg(target_os = "windows")]
                        let picked =
                            crate::cover_selector::pick_cover_image_vista_win32(hwnd, &init_dir);
                        #[cfg(not(target_os = "windows"))]
                        let picked: Option<String> = {
                            let _ = init_dir;
                            None
                        };
                        if let Some(p) = picked {
                            let img = crate::cover_selector::decode_single_frame_png(
                                std::path::Path::new(&p),
                                0.0,
                                MediaAssetKind::Photo,
                                640,
                            );
                            if let Ok(mut g) = slot.lock() {
                                *g = Some((p, img));
                            }
                            ctx.request_repaint();
                        }
                    });
                }
            }
        });

    toast_out
}

/// Draws a crisp `1px` dashed rounded rectangle border matching CapCut's `Local` dropzone.
fn paint_dashed_rounded_rect(painter: &egui::Painter, rect: Rect, r: f32, color: Color32) {
    let st = Stroke::new(1.0, color);
    let dash = 4.0_f32;
    let gap = 4.0_f32;
    let draw_dashed = |p0: Pos2, p1: Pos2| {
        let dx = p1.x - p0.x;
        let dy = p1.y - p0.y;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1.0 {
            return;
        }
        let ux = dx / len;
        let uy = dy / len;
        let mut s = 0.0_f32;
        while s < len {
            let e = (s + dash).min(len);
            painter.line_segment(
                [
                    Pos2::new(p0.x + ux * s, p0.y + uy * s),
                    Pos2::new(p0.x + ux * e, p0.y + uy * e),
                ],
                st,
            );
            s += dash + gap;
        }
    };
    draw_dashed(Pos2::new(rect.min.x + r, rect.min.y), Pos2::new(rect.max.x - r, rect.min.y));
    draw_dashed(Pos2::new(rect.min.x + r, rect.max.y), Pos2::new(rect.max.x - r, rect.max.y));
    draw_dashed(Pos2::new(rect.min.x, rect.min.y + r), Pos2::new(rect.min.x, rect.max.y - r));
    draw_dashed(Pos2::new(rect.max.x, rect.min.y + r), Pos2::new(rect.max.x, rect.max.y - r));
    for (cx, cy, a0, a1) in [
        (rect.min.x + r, rect.min.y + r, std::f32::consts::PI, std::f32::consts::PI * 1.5),
        (rect.max.x - r, rect.min.y + r, std::f32::consts::PI * 1.5, std::f32::consts::TAU),
        (rect.max.x - r, rect.max.y - r, 0.0, std::f32::consts::FRAC_PI_2),
        (rect.min.x + r, rect.max.y - r, std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
    ] {
        let mid = (a0 + a1) * 0.5;
        painter.line_segment(
            [
                Pos2::new(cx + r * a0.cos(), cy + r * a0.sin()),
                Pos2::new(cx + r * mid.cos(), cy + r * mid.sin()),
            ],
            st,
        );
    }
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
