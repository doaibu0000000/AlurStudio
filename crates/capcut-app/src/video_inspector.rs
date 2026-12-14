//! CapCut 9.9-matched Video Clip Inspector (`DraftInspectorVideo.qml` +
//! `VideoBasicSettingSubView.qml` + `SegmentTransformView.qml`).
//!
//! Shown automatically in the center-top panel whenever a Timeline video clip is selected
//! (replacing `Details`), with live interactive Transform controls (`Scale`, `Uniform scale`,
//! `Position X/Y`, `Rotate` + dial, and alignment buttons).

use capcut_core::editor::{
    EditorLayoutMetrics, EditorPalette, VideoBasicSubTab, VideoInspectorTab, VideoTransform,
};
use timeline::EditorWorkspaceState;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;

/// Renders CapCut's Video Clip Inspector panel inside `rect` for the currently selected Timeline clip.
#[allow(clippy::too_many_arguments)]
pub fn show_video_inspector_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    scroll_y: &mut f32,
    tab_scroll_x: &mut f32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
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

    // Panel shell (`#252527` header + `#242426` body, rounded 8px corners).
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
            Pos2::new(rect.min.x, (rect.min.y + header_h - 1.0).round()),
            Vec2::new(rect.width(), 1.0),
        ),
        CornerRadius::ZERO,
        Color32::from_rgb(0x1C, 0x1C, 0x1E),
    );

    // --- Top Inspector Tabs ---
    // CapCut 10.0 multi-clip selection (`frame_09..21`): hides `Animation` & `AI`, keeping
    // `[Video, Audio, Speed, Adjust]`, and under `Video` keeps `[Basic, Retouch]`.
    let multi_select = state.selected_timeline_clip_ids_effective().len() > 1;
    let visible_tabs = visible_video_inspector_tabs(multi_select);
    if !visible_tabs.contains(&state.video_inspector_tab) {
        state.video_inspector_tab = VideoInspectorTab::Video;
    }
    let visible_sub_tabs = visible_video_basic_sub_tabs(multi_select);
    if !visible_sub_tabs.contains(&state.video_sub_tab) {
        state.video_sub_tab = VideoBasicSubTab::Basic;
    }
    let tab_widths: Vec<f32> = visible_tabs
        .iter()
        .map(|tab| {
            cleartype_text.measure_width(
                ui,
                tab.label(),
                12.0,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_PRIMARY),
                header_bg,
            )
        })
        .collect();
    let tab_gap = 22.0;
    let total_tabs_w: f32 =
        tab_widths.iter().sum::<f32>() + tab_gap * (tab_widths.len().saturating_sub(1) as f32) + 8.0;
    let tabs_outer = Rect::from_min_max(
        Pos2::new(header_rect.min.x + 8.0, header_rect.min.y),
        Pos2::new((header_rect.max.x - 8.0).max(header_rect.min.x + 40.0), header_rect.max.y),
    );
    let max_tab_scroll = (total_tabs_w - tabs_outer.width()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| header_rect.contains(p))) {
        let delta = ui.input(|i| {
            let s = i.smooth_scroll_delta;
            if s.x.abs() > 0.1 { -s.x } else { -s.y }
        });
        if delta.abs() > 0.1 {
            *tab_scroll_x = (*tab_scroll_x + delta).clamp(0.0, max_tab_scroll);
        }
    } else {
        *tab_scroll_x = tab_scroll_x.clamp(0.0, max_tab_scroll);
    }

    let show_left_arrow = *tab_scroll_x > 0.5;
    let show_right_arrow = max_tab_scroll > 0.5 && *tab_scroll_x < max_tab_scroll - 0.5;
    let arrow_btn_w = 18.0;
    let tabs_clip = Rect::from_min_max(
        Pos2::new(
            tabs_outer.min.x + if show_left_arrow { arrow_btn_w + 2.0 } else { 0.0 },
            header_rect.min.y,
        ),
        Pos2::new(
            (tabs_outer.max.x - if show_right_arrow { arrow_btn_w + 2.0 } else { 0.0 })
                .max(tabs_outer.min.x + 24.0),
            header_rect.max.y,
        ),
    );
    let tab_cy = header_rect.center().y.round();
    ui.scope_builder(egui::UiBuilder::new().max_rect(tabs_clip), |ui| {
        ui.set_clip_rect(tabs_clip);
        let mut tx = tabs_outer.min.x + 4.0 - *tab_scroll_x;
        for (i, &tab) in visible_tabs.iter().enumerate() {
            let active = state.video_inspector_tab == tab;
            let label = tab.label();
            let tw = tab_widths[i];
            let trect = Rect::from_min_size(
                Pos2::new((tx - 4.0).round(), header_rect.min.y + 4.0),
                Vec2::new((tw + 8.0).round(), header_rect.height() - 8.0),
            );
            let hit = trect.intersect(tabs_clip);
            let resp = if hit.is_positive() {
                ui.interact(hit, egui::Id::NULL.with(("ed_vinsp_tab", tab as u8)), Sense::click())
            } else {
                ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_vinsp_tab", tab as u8)), Sense::hover())
            };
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
                Pos2::new(tx.round(), tab_cy),
                label,
                12.0,
                if active { CtWeight::SemiBold } else { CtWeight::Regular },
                fg,
                header_bg,
            );
            if resp.clicked() {
                state.video_inspector_tab = tab;
            }
            tx += tw + tab_gap;
        }
    });

    // Interactive `<` / `>` scroll buttons matching CapCut 9.9 (`Media`/`Inspector` tab strip).
    if show_left_arrow {
        let l_rect = Rect::from_min_size(
            Pos2::new((header_rect.min.x + 6.0).round(), (header_rect.center().y - 11.0).round()),
            Vec2::new(arrow_btn_w, 22.0),
        );
        let l_resp = ui.interact(l_rect, egui::Id::NULL.with("ed_vinsp_tab_prev"), Sense::click());
        let l_bg = if l_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::from_rgb(0x4A, 0x4A, 0x50)
        } else {
            Color32::from_rgb(0x3A, 0x3A, 0x3F)
        };
        ui.painter().rect_filled(l_rect, CornerRadius::same(4), l_bg);
        let cx = l_rect.center().x.round();
        let cy = l_rect.center().y.round();
        let stroke = Stroke::new(1.3, Color32::from_rgb(0xE0, 0xE0, 0xE4));
        ui.painter().line_segment([Pos2::new(cx + 1.5, cy - 3.5), Pos2::new(cx - 2.0, cy)], stroke);
        ui.painter().line_segment([Pos2::new(cx - 2.0, cy), Pos2::new(cx + 1.5, cy + 3.5)], stroke);
        if l_resp.clicked() {
            *tab_scroll_x = (*tab_scroll_x - max_tab_scroll.max(80.0)).clamp(0.0, max_tab_scroll);
        }
    }
    if show_right_arrow {
        let r_rect = Rect::from_min_size(
            Pos2::new((header_rect.max.x - 6.0 - arrow_btn_w).round(), (header_rect.center().y - 11.0).round()),
            Vec2::new(arrow_btn_w, 22.0),
        );
        let r_resp = ui.interact(r_rect, egui::Id::NULL.with("ed_vinsp_tab_next"), Sense::click());
        let r_bg = if r_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::from_rgb(0x4A, 0x4A, 0x50)
        } else {
            Color32::from_rgb(0x3A, 0x3A, 0x3F)
        };
        ui.painter().rect_filled(r_rect, CornerRadius::same(4), r_bg);
        let cx = r_rect.center().x.round();
        let cy = r_rect.center().y.round();
        let stroke = Stroke::new(1.3, Color32::from_rgb(0xE0, 0xE0, 0xE4));
        ui.painter().line_segment([Pos2::new(cx - 1.5, cy - 3.5), Pos2::new(cx + 2.0, cy)], stroke);
        ui.painter().line_segment([Pos2::new(cx + 2.0, cy), Pos2::new(cx - 1.5, cy + 3.5)], stroke);
        if r_resp.clicked() {
            *tab_scroll_x = (*tab_scroll_x + max_tab_scroll.max(80.0)).clamp(0.0, max_tab_scroll);
        }
    }

    if state.video_inspector_tab == VideoInspectorTab::Audio {
        let clip_vol = state.selected_timeline_clip_mut().map(|c| &mut c.volume_db);
        crate::inspector_audio::render_audio_inspector_tab(
            ui,
            body_rect,
            scroll_y,
            clip_vol,
            panel_bg,
            editor_icons,
            cleartype_text,
            uv,
        );
        return;
    }
    if state.video_inspector_tab == VideoInspectorTab::Speed {
        crate::inspector_speed::render_speed_inspector_tab(
            ui,
            body_rect,
            panel_bg,
            editor_icons,
            cleartype_text,
            uv,
        );
        return;
    }
    if state.video_inspector_tab == VideoInspectorTab::Animation {
        crate::inspector_animation::render_animation_inspector_tab(
            ui,
            body_rect,
            panel_bg,
            editor_icons,
            cleartype_text,
            uv,
        );
        return;
    }
    if state.video_inspector_tab == VideoInspectorTab::Adjust {
        crate::inspector_adjust::render_adjust_inspector_tab(
            ui,
            body_rect,
            panel_bg,
            editor_icons,
            cleartype_text,
            uv,
        );
        return;
    }
    if state.video_inspector_tab == VideoInspectorTab::Ai {
        crate::inspector_ai::render_ai_stylize_inspector_tab(
            ui,
            body_rect,
            panel_bg,
            editor_icons,
            cleartype_text,
            uv,
        );
        return;
    }

    // --- Sub-tab segmented pill bar (`Basic | Remove BG | Mask | Retouch`) ---
    let mut content_top = body_rect.min.y + 10.0;
    if state.video_inspector_tab == VideoInspectorTab::Video {
        let seg_rect = Rect::from_min_size(
            Pos2::new((body_rect.min.x + 12.0).round(), content_top.round()),
            Vec2::new((body_rect.width() - 24.0).max(80.0).round(), 26.0),
        );
        let seg_bg = Color32::from_rgb(0x1D, 0x1D, 0x1F);
        ui.painter().rect_filled(seg_rect, CornerRadius::same(5), seg_bg);
        let cell_w = seg_rect.width() / (visible_sub_tabs.len() as f32);
        for (i, &sub) in visible_sub_tabs.iter().enumerate() {
            let cell = Rect::from_min_size(
                Pos2::new(seg_rect.min.x + (i as f32) * cell_w, seg_rect.min.y),
                Vec2::new(cell_w, seg_rect.height()),
            );
            let resp = ui.interact(
                cell,
                egui::Id::NULL.with(("ed_vinsp_sub", sub as u8)),
                Sense::click(),
            );
            let active = state.video_sub_tab == sub;
            let cbg = if active {
                let pill = cell.shrink(2.0);
                let fill = Color32::from_rgb(0x38, 0x38, 0x3C);
                ui.painter().rect_filled(pill, CornerRadius::same(4), fill);
                fill
            } else {
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                seg_bg
            };
            let fg = if active || resp.hovered() {
                rgb(EditorPalette::TEXT_PRIMARY)
            } else {
                Color32::from_rgb(0xA4, 0xA4, 0xAC)
            };
            cleartype_text.paint_center_w(
                ui,
                cell.center().round(),
                sub.label(),
                11.0,
                if active { CtWeight::Medium } else { CtWeight::Regular },
                fg,
                cbg,
            );
            if resp.clicked() {
                state.video_sub_tab = sub;
            }
        }
        let sep_y = (seg_rect.max.y + 10.0).round();
        ui.painter().rect_filled(
            Rect::from_min_size(
                Pos2::new(body_rect.min.x + 12.0, sep_y),
                Vec2::new((body_rect.width() - 24.0).max(0.0), 1.0),
            ),
            CornerRadius::ZERO,
            Color32::from_rgb(0x2D, 0x2D, 0x31),
        );
        content_top = sep_y + 1.0;
    }

    let scroll_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x, content_top),
        Pos2::new(body_rect.max.x, (body_rect.max.y - 4.0).max(content_top)),
    );

    if state.video_inspector_tab == VideoInspectorTab::Video
        && state.video_sub_tab == VideoBasicSubTab::RemoveBg
    {
        let left_x = (scroll_rect.min.x + 12.0).round();
        let right_x = (scroll_rect.max.x - 12.0).round();
        let content_w = (right_x - left_x).max(120.0);
        ui.scope_builder(egui::UiBuilder::new().max_rect(scroll_rect), |ui| {
            ui.set_clip_rect(scroll_rect);
            let mut y = (scroll_rect.min.y + 4.0).round();
            render_inspector_section_rows(
                ui,
                "ed_vremovebg",
                &VIDEO_REMOVE_BG_SECTIONS,
                false,
                scroll_rect,
                left_x,
                right_x,
                content_w,
                &mut y,
                panel_bg,
                editor_icons,
                cleartype_text,
                uv,
            );
        });
        return;
    }

    if state.video_inspector_tab == VideoInspectorTab::Video
        && state.video_sub_tab == VideoBasicSubTab::Mask
    {
        render_mask_sub_tab(
            ui,
            scroll_rect,
            scroll_y,
            panel_bg,
            editor_icons,
            cleartype_text,
            uv,
        );
        return;
    }

    if state.video_inspector_tab == VideoInspectorTab::Video
        && state.video_sub_tab == VideoBasicSubTab::Retouch
    {
        crate::video_retouch::render_retouch_sub_tab(
            ui,
            Rect::from_min_max(scroll_rect.min, body_rect.max),
            scroll_y,
            panel_bg,
            editor_icons,
            cleartype_text,
            uv,
        );
        return;
    }

    if state.video_inspector_tab != VideoInspectorTab::Video
        || state.video_sub_tab != VideoBasicSubTab::Basic
    {
        let title = if state.video_inspector_tab != VideoInspectorTab::Video {
            format!("{} controls ready", state.video_inspector_tab.label())
        } else {
            format!("{} tools ready", state.video_sub_tab.label())
        };
        cleartype_text.paint_center_w(
            ui,
            scroll_rect.center().round(),
            &title,
            11.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            panel_bg,
        );
        return;
    }

    let Some(mut tf) = state.selected_timeline_clip().map(|c| c.transform) else {
        return;
    };

    // Estimate scrollable content height for `Transform` + all 17 collapsible `Video > Basic` rows.
    let tf_h = if state.transform_expanded {
        let extra_y_scale = if tf.uniform_scale { 0.0 } else { 44.0 };
        248.0 + extra_y_scale
    } else {
        36.0
    };
    const BASIC_ROW_H: f32 = 44.0;
    let total_h = 14.0 + tf_h + (VIDEO_BASIC_SECTIONS.len() as f32) * BASIC_ROW_H + 12.0;
    let max_scroll = (total_h - scroll_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| scroll_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            *scroll_y = (*scroll_y - dy).clamp(0.0, max_scroll);
        }
    } else {
        *scroll_y = scroll_y.clamp(0.0, max_scroll);
    }

    let left_x = (scroll_rect.min.x + 12.0).round();
    let right_x = (scroll_rect.max.x - 12.0).round();
    let content_w = (right_x - left_x).max(120.0);
    let mut transform_changed = false;

    ui.scope_builder(egui::UiBuilder::new().max_rect(scroll_rect), |ui| {
        ui.set_clip_rect(scroll_rect);
        let mut y = (scroll_rect.min.y + 14.0 - *scroll_y).round();

        // --- Section Header: `Transform ▲` + Reset (`↺`) + Keyframe (`< ◇ >`) ---
        let hdr_rect = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 22.0));
        let hdr_cy = hdr_rect.center().y.round();
        let fold_hit = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(96.0, 22.0));
        let fold_resp = ui.interact(fold_hit, egui::Id::NULL.with("ed_tf_fold"), Sense::click());
        if fold_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let tf_label = "Transform";
        let tf_w = cleartype_text.measure_width(
            ui,
            tf_label,
            12.0,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_PRIMARY),
            panel_bg,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, hdr_cy),
            tf_label,
            12.0,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_PRIMARY),
            panel_bg,
        );
        paint_small_caret(
            ui.painter(),
            Pos2::new((left_x + tf_w + 8.0).round(), hdr_cy),
            state.transform_expanded,
            Color32::from_rgb(0xA4, 0xA4, 0xAC),
        );
        if fold_resp.clicked() {
            state.transform_expanded = !state.transform_expanded;
        }

        // Right-aligned `< ◇ >` keyframe indicator + `↺` reset button.
        let kf_w = 34.0;
        let kf_rect = Rect::from_min_size(Pos2::new(right_x - kf_w, y), Vec2::new(kf_w, 22.0));
        paint_keyframe_cluster(ui.painter(), kf_rect);

        let reset_rect = Rect::from_min_size(
            Pos2::new((kf_rect.min.x - 24.0).round(), (hdr_cy - 9.0).round()),
            Vec2::splat(18.0),
        );
        let reset_resp = ui.interact(reset_rect, egui::Id::NULL.with("ed_tf_reset"), Sense::click());
        let reset_tint = if reset_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::WHITE
        } else {
            Color32::from_rgb(0xC8, 0xC8, 0xCE)
        };
        ui.painter()
            .image(editor_icons.insp_reset.id(), reset_rect, uv, reset_tint);
        if reset_resp.clicked() {
            tf.reset();
            transform_changed = true;
        }

        y += 34.0;

        if state.transform_expanded {
            // --- 1. Scale Slider (`ParamSettingSliderViewEx`: label above, slider + `100% ↕` + `< ◇ >`) ---
            let scale_lbl = if tf.uniform_scale { "Scale" } else { "Scale X" };
            if paint_scale_slider_row(
                ui,
                "ed_tf_scale_x",
                left_x,
                right_x,
                y,
                scale_lbl,
                &mut tf.scale_x,
                panel_bg,
                cleartype_text,
            ) {
                if tf.uniform_scale {
                    tf.scale_y = tf.scale_x;
                }
                transform_changed = true;
            }
            y += 44.0;

            if !tf.uniform_scale {
                if paint_scale_slider_row(
                    ui,
                    "ed_tf_scale_y",
                    left_x,
                    right_x,
                    y,
                    "Scale Y",
                    &mut tf.scale_y,
                    panel_bg,
                    cleartype_text,
                ) {
                    transform_changed = true;
                }
                y += 44.0;
            }

            // --- 2. Uniform scale toggle (`VESwitchButton`, cyan `#00C1CD` pill) ---
            let uni_cy = (y + 11.0).round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(left_x, uni_cy),
                "Uniform scale",
                11.0,
                CtWeight::Regular,
                rgb(EditorPalette::TEXT_SECONDARY),
                panel_bg,
            );
            let sw_rect = Rect::from_min_size(
                Pos2::new((right_x - 32.0).round(), (uni_cy - 8.0).round()),
                Vec2::new(32.0, 16.0),
            );
            let sw_resp = ui.interact(sw_rect, egui::Id::NULL.with("ed_tf_uniform"), Sense::click());
            if sw_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let sw_fill = if tf.uniform_scale {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                Color32::from_rgb(0x4A, 0x4A, 0x4F)
            };
            ui.painter().rect_filled(sw_rect, CornerRadius::same(8), sw_fill);
            let thumb_x = if tf.uniform_scale {
                sw_rect.max.x - 8.0
            } else {
                sw_rect.min.x + 8.0
            };
            ui.painter()
                .circle_filled(Pos2::new(thumb_x, sw_rect.center().y), 6.0, Color32::WHITE);
            if sw_resp.clicked() {
                tf.uniform_scale = !tf.uniform_scale;
                if tf.uniform_scale {
                    tf.scale_y = tf.scale_x;
                }
                transform_changed = true;
            }
            y += 38.0;

            // --- 3. Position (`X [ 0 ↕ ]  Y [ 0 ↕ ]` + `< ◇ >`) ---
            let pos_cy = (y + 11.0).round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(left_x, pos_cy),
                "Position",
                11.0,
                CtWeight::Regular,
                rgb(EditorPalette::TEXT_SECONDARY),
                panel_bg,
            );
            let kf_pos = Rect::from_min_size(Pos2::new(right_x - kf_w, y), Vec2::new(kf_w, 22.0));
            paint_keyframe_cluster(ui.painter(), kf_pos);

            let boxes_left = (left_x + 92.0).min(kf_pos.min.x - 130.0).max(left_x + 56.0);
            let avail_boxes = (kf_pos.min.x - 8.0 - boxes_left).max(96.0);
            let half_w = ((avail_boxes - 12.0) * 0.5).floor().max(44.0);
            // X label + stepper box
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(boxes_left.round(), pos_cy),
                "X",
                10.5,
                CtWeight::Regular,
                Color32::from_rgb(0x98, 0x98, 0xA0),
                panel_bg,
            );
            let x_box = Rect::from_min_size(
                Pos2::new((boxes_left + 13.0).round(), y),
                Vec2::new((half_w - 13.0).max(34.0), 22.0),
            );
            let pos_x_label = format!("{}", tf.pos_x.round() as i32);
            if paint_numeric_stepper_box(
                ui,
                "ed_tf_pos_x",
                x_box,
                &mut tf.pos_x,
                -9999.0..=9999.0,
                5.0,
                &pos_x_label,
                cleartype_text,
            ) {
                transform_changed = true;
            }
            let y_lbl_x = (x_box.max.x + 10.0).round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(y_lbl_x, pos_cy),
                "Y",
                10.5,
                CtWeight::Regular,
                Color32::from_rgb(0x98, 0x98, 0xA0),
                panel_bg,
            );
            let y_box = Rect::from_min_size(
                Pos2::new((y_lbl_x + 13.0).round(), y),
                Vec2::new((kf_pos.min.x - 8.0 - (y_lbl_x + 13.0)).max(34.0), 22.0),
            );
            let pos_y_label = format!("{}", tf.pos_y.round() as i32);
            if paint_numeric_stepper_box(
                ui,
                "ed_tf_pos_y",
                y_box,
                &mut tf.pos_y,
                -9999.0..=9999.0,
                5.0,
                &pos_y_label,
                cleartype_text,
            ) {
                transform_changed = true;
            }
            y += 38.0;

            // --- 4. Rotate (`[ 0.00° ↕ ]` + `VERotatingDial` `22×22` + `< ◇ >`) ---
            let rot_cy = (y + 11.0).round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(left_x, rot_cy),
                "Rotate",
                11.0,
                CtWeight::Regular,
                rgb(EditorPalette::TEXT_SECONDARY),
                panel_bg,
            );
            let kf_rot = Rect::from_min_size(Pos2::new(right_x - kf_w, y), Vec2::new(kf_w, 22.0));
            paint_keyframe_cluster(ui.painter(), kf_rot);

            let rot_box = Rect::from_min_size(
                Pos2::new((boxes_left + 13.0).round(), y),
                Vec2::new(72.0, 22.0),
            );
            let rot_label = format!("{:.2}°", tf.rotate_deg);
            if paint_numeric_stepper_box(
                ui,
                "ed_tf_rot",
                rot_box,
                &mut tf.rotate_deg,
                -360.0..=360.0,
                1.0,
                &rot_label,
                cleartype_text,
            ) {
                transform_changed = true;
            }
            // `VERotatingDial` (`22×22`, `#1C1C1E` fill, `#444347` ring, white angle spoke).
            let dial_rect = Rect::from_min_size(
                Pos2::new((rot_box.max.x + 26.0).round(), y),
                Vec2::splat(22.0),
            );
            let dial_resp =
                ui.interact(dial_rect, egui::Id::NULL.with("ed_tf_rot_dial"), Sense::click_and_drag());
            if dial_resp.hovered() || dial_resp.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if dial_resp.dragged() {
                if let Some(p) = dial_resp.interact_pointer_pos() {
                    let d = p - dial_rect.center();
                    if d.length() > 2.0 {
                        let deg = d.y.atan2(d.x).to_degrees() + 90.0;
                        tf.rotate_deg = ((deg + 180.0).rem_euclid(360.0) - 180.0).round();
                        transform_changed = true;
                    }
                }
            }
            let dc = dial_rect.center();
            ui.painter().circle(
                dc,
                10.5,
                Color32::from_rgb(0x1C, 0x1C, 0x1E),
                Stroke::new(1.0, Color32::from_rgb(0x44, 0x43, 0x47)),
            );
            let rad = (tf.rotate_deg - 90.0).to_radians();
            let spoke_end = Pos2::new(dc.x + rad.cos() * 7.5, dc.y + rad.sin() * 7.5);
            ui.painter().line_segment(
                [dc, spoke_end],
                Stroke::new(1.5, Color32::from_rgb(0xE8, 0xE8, 0xEC)),
            );
            y += 38.0;

            // --- 5. Alignment Bar (`segAlignItem`, `SegmentTransformView.qml` L313-505) ---
            let align_bar = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 24.0));
            ui.painter().rect_filled(
                align_bar,
                CornerRadius::same(4),
                Color32::from_rgb(0x2C, 0x2C, 0x30),
            );
            let icons: [(&egui::TextureHandle, u8); 8] = [
                (&editor_icons.insp_align_left, 0),
                (&editor_icons.insp_align_hcenter, 1),
                (&editor_icons.insp_align_right, 2),
                (&editor_icons.insp_align_top, 3),
                (&editor_icons.insp_align_vcenter, 4),
                (&editor_icons.insp_align_bottom, 5),
                (&editor_icons.insp_dist_h, 6),
                (&editor_icons.insp_dist_v, 7),
            ];
            let slot_w = (align_bar.width() - 12.0) / 8.0;
            for (idx, (tex, code)) in icons.into_iter().enumerate() {
                if idx == 6 {
                    let sx = (align_bar.min.x + 6.0 + 6.0 * slot_w).round();
                    ui.painter().rect_filled(
                        Rect::from_min_size(Pos2::new(sx, align_bar.min.y + 3.0), Vec2::new(1.0, 18.0)),
                        CornerRadius::ZERO,
                        Color32::from_rgb(0x44, 0x44, 0x48),
                    );
                }
                let bx = (align_bar.min.x + 6.0 + (idx as f32) * slot_w).round();
                let brect = Rect::from_min_size(
                    Pos2::new(bx, align_bar.min.y + 1.0),
                    Vec2::new(slot_w.min(28.0), 22.0),
                );
                let bresp = ui.interact(
                    brect,
                    egui::Id::NULL.with(("ed_tf_align", code)),
                    Sense::click(),
                );
                if idx < 6 && bresp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter()
                        .rect_filled(brect, CornerRadius::same(3), Color32::from_rgb(0x3E, 0x3E, 0x42));
                }
                let icon_rect = Rect::from_center_size(brect.center(), Vec2::new(24.0, 20.0));
                ui.painter().image(tex.id(), icon_rect, uv, Color32::WHITE);
                if bresp.clicked() && idx < 6 {
                    apply_segment_alignment(&mut tf, code);
                    transform_changed = true;
                }
            }
            y += 38.0;
        }

        // --- All 17 collapsible `Video > Basic` sections below `Transform` (`VideoBasicSettingSubView.qml`) ---
        render_inspector_section_rows(
            ui,
            "ed_vbasic",
            &VIDEO_BASIC_SECTIONS,
            true,
            scroll_rect,
            left_x,
            right_x,
            content_w,
            &mut y,
            panel_bg,
            editor_icons,
            cleartype_text,
            uv,
        );

        // Floating right-edge overlay scrollbar when content overflows.
        if max_scroll > 0.5 {
            let track_h = (scroll_rect.height() - 16.0).max(20.0);
            let ratio = (scroll_rect.height() / total_h).clamp(0.12, 0.9);
            let thumb_h = (track_h * ratio).max(24.0);
            let t = (*scroll_y / max_scroll).clamp(0.0, 1.0);
            let thumb_y = scroll_rect.min.y + 8.0 + t * (track_h - thumb_h);
            let thumb = Rect::from_min_size(
                Pos2::new(scroll_rect.max.x - 6.0, thumb_y),
                Vec2::new(4.0, thumb_h),
            );
            ui.painter().rect_filled(
                thumb,
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 76),
            );
        }
    });

    if transform_changed {
        if let Some(clip) = state.selected_timeline_clip_mut() {
            clip.transform = tf;
        }
    }
}

/// Applies one of CapCut's 6 single-clip transform alignment shortcuts (`SegmentTransformView.qml`).
fn apply_segment_alignment(tf: &mut VideoTransform, code: u8) {
    match code {
        0 => tf.pos_x = -120.0, // Align Left
        1 => tf.pos_x = 0.0,    // Align Horizontal Center
        2 => tf.pos_x = 120.0,  // Align Right
        3 => tf.pos_y = -120.0, // Align Top
        4 => tf.pos_y = 0.0,    // Align Vertical Center
        5 => tf.pos_y = 120.0,  // Align Bottom
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_scale_slider_row(
    ui: &mut egui::Ui,
    id: &str,
    left_x: f32,
    right_x: f32,
    y: f32,
    label: &str,
    value: &mut f32,
    panel_bg: Color32,
    cleartype_text: &mut ClearTypeTextCache,
) -> bool {
    let mut changed = false;
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(left_x, (y + 6.0).round()),
        label,
        11.0,
        CtWeight::Regular,
        rgb(EditorPalette::TEXT_SECONDARY),
        panel_bg,
    );

    let row_y = (y + 18.0).round();
    let kf_w = 34.0;
    let kf_rect = Rect::from_min_size(Pos2::new(right_x - kf_w, row_y), Vec2::new(kf_w, 22.0));
    paint_keyframe_cluster(ui.painter(), kf_rect);

    let box_w = 56.0;
    let box_rect = Rect::from_min_size(
        Pos2::new((kf_rect.min.x - 8.0 - box_w).round(), row_y),
        Vec2::new(box_w, 22.0),
    );
    let scale_label = format!("{}%", value.round() as i32);
    if paint_numeric_stepper_box(
        ui,
        id,
        box_rect,
        value,
        1.0..=500.0,
        5.0,
        &scale_label,
        cleartype_text,
    ) {
        changed = true;
    }

    let slider_rect = Rect::from_min_size(
        Pos2::new(left_x, row_y),
        Vec2::new((box_rect.min.x - 10.0 - left_x).max(40.0), 22.0),
    );
    let sresp = ui.interact(
        slider_rect,
        egui::Id::NULL.with((id, "slider")),
        Sense::click_and_drag(),
    );
    if sresp.hovered() || sresp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    // Non-linear CapCut feel: 0..0.25 -> 1%..100%, 0.25..1.0 -> 100%..500% (so default 100% sits at ~22%).
    let val_to_t = |v: f32| -> f32 {
        if v <= 100.0 {
            ((v - 1.0) / 99.0).clamp(0.0, 1.0) * 0.22
        } else {
            0.22 + ((v - 100.0) / 400.0).clamp(0.0, 1.0) * 0.78
        }
    };
    let t_to_val = |t: f32| -> f32 {
        let t = t.clamp(0.0, 1.0);
        if t <= 0.22 {
            (1.0 + (t / 0.22) * 99.0).round()
        } else {
            (100.0 + ((t - 0.22) / 0.78) * 400.0).round()
        }
    };
    if sresp.clicked() || sresp.dragged() {
        if let Some(p) = sresp.interact_pointer_pos() {
            let t = ((p.x - (slider_rect.min.x + 5.0)) / (slider_rect.width() - 10.0).max(1.0))
                .clamp(0.0, 1.0);
            let nv = t_to_val(t);
            if (nv - *value).abs() > 0.01 {
                *value = nv;
                changed = true;
            }
        }
    }

    let cy = slider_rect.center().y.round();
    let track = Rect::from_min_size(
        Pos2::new(slider_rect.min.x, cy - 1.0),
        Vec2::new(slider_rect.width(), 2.0),
    );
    ui.painter()
        .rect_filled(track, CornerRadius::same(1), Color32::from_rgb(0x46, 0x46, 0x4A));
    let frac = val_to_t(*value);
    let knob_x = (slider_rect.min.x + 5.0 + frac * (slider_rect.width() - 10.0)).round();
    ui.painter().rect_filled(
        Rect::from_min_max(track.min, Pos2::new(knob_x, track.max.y)),
        CornerRadius::same(1),
        Color32::from_rgb(0xD8, 0xD8, 0xDE),
    );
    ui.painter()
        .circle_filled(Pos2::new(knob_x, cy), 5.0, Color32::WHITE);

    changed
}

#[allow(clippy::too_many_arguments)]
fn paint_numeric_stepper_box(
    ui: &mut egui::Ui,
    id: &str,
    rect: Rect,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
    display: &str,
    cleartype_text: &mut ClearTypeTextCache,
) -> bool {
    let mut changed = false;
    let resp = ui.interact(rect, egui::Id::NULL.with((id, "box")), Sense::click_and_drag());
    let bg = if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        Color32::from_rgb(0x34, 0x34, 0x39)
    } else {
        Color32::from_rgb(0x2C, 0x2C, 0x30)
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(4),
        bg,
        Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3A, 0x3F)),
        StrokeKind::Inside,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((rect.min.x + 6.0).round(), rect.center().y.round()),
        display,
        10.5,
        CtWeight::Regular,
        rgb(EditorPalette::TEXT_PRIMARY),
        bg,
    );

    // Subtle right-side up/down stepper carets (`VENamedSpinBox`).
    let cx = (rect.max.x - 7.0).round();
    let cy = rect.center().y.round();
    let caret_fg = Color32::from_rgb(0x88, 0x88, 0x90);
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(cx, cy - 4.5),
            Pos2::new(cx - 2.5, cy - 1.5),
            Pos2::new(cx + 2.5, cy - 1.5),
        ],
        caret_fg,
        Stroke::NONE,
    ));
    ui.painter().add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(cx, cy + 4.5),
            Pos2::new(cx - 2.5, cy + 1.5),
            Pos2::new(cx + 2.5, cy + 1.5),
        ],
        caret_fg,
        Stroke::NONE,
    ));

    if resp.dragged() {
        let dx = resp.drag_delta().x;
        if dx.abs() > 0.1 {
            *value = (*value + dx * (step * 0.25)).clamp(*range.start(), *range.end());
            changed = true;
        }
    } else if resp.clicked() {
        if let Some(p) = resp.interact_pointer_pos() {
            if p.x >= rect.max.x - 14.0 {
                let delta = if p.y < rect.center().y { step } else { -step };
                *value = (*value + delta).clamp(*range.start(), *range.end());
                changed = true;
            }
        }
    }
    changed
}

fn paint_small_caret(painter: &egui::Painter, center: Pos2, up: bool, color: Color32) {
    let pts = if up {
        vec![
            Pos2::new(center.x, center.y - 2.5),
            Pos2::new(center.x - 3.5, center.y + 2.0),
            Pos2::new(center.x + 3.5, center.y + 2.0),
        ]
    } else {
        vec![
            Pos2::new(center.x, center.y + 2.5),
            Pos2::new(center.x - 3.5, center.y - 2.0),
            Pos2::new(center.x + 3.5, center.y - 2.0),
        ]
    };
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

/// Paints CapCut's `< ◇ >` keyframe indicator cluster (`VEKeyFrame.qml`).
fn paint_keyframe_cluster(painter: &egui::Painter, rect: Rect) {
    let cy = rect.center().y.round();
    let cx = rect.center().x.round();
    let chevron_c = Color32::from_rgb(0x64, 0x64, 0x6C);
    let stroke = Stroke::new(1.1, chevron_c);
    // Left `<`
    painter.line_segment([Pos2::new(cx - 10.0, cy - 3.0), Pos2::new(cx - 13.0, cy)], stroke);
    painter.line_segment([Pos2::new(cx - 13.0, cy), Pos2::new(cx - 10.0, cy + 3.0)], stroke);
    // Right `>`
    painter.line_segment([Pos2::new(cx + 10.0, cy - 3.0), Pos2::new(cx + 13.0, cy)], stroke);
    painter.line_segment([Pos2::new(cx + 13.0, cy), Pos2::new(cx + 10.0, cy + 3.0)], stroke);
    // Center hollow diamond `◇`
    let d = 3.8;
    let d_stroke = Stroke::new(1.2, Color32::from_rgb(0xA4, 0xA4, 0xAE));
    let pts = [
        Pos2::new(cx, cy - d),
        Pos2::new(cx + d, cy),
        Pos2::new(cx, cy + d),
        Pos2::new(cx - d, cy),
    ];
    for i in 0..4 {
        painter.line_segment([pts[i], pts[(i + 1) % 4]], d_stroke);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BasicBadge {
    None,
    Pro,
    Free,
    TryFree,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BasicRight {
    None,
    ResetAndKeyframe,
    KeyframeOnly,
    ResetMuted,
    ApplyToAll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct VideoBasicSectionSpec {
    label: &'static str,
    default_checked: bool,
    has_help: bool,
    badge: BasicBadge,
    has_caret: bool,
    right: BasicRight,
}

/// Shared CapCut 9.9 `44px` collapsible section row renderer used by `Video > Basic` and `Video > Remove BG`.
#[allow(clippy::too_many_arguments)]
fn render_inspector_section_rows(
    ui: &mut egui::Ui,
    id_prefix: &str,
    sections: &[VideoBasicSectionSpec],
    divider_before_first: bool,
    scroll_rect: Rect,
    left_x: f32,
    right_x: f32,
    content_w: f32,
    y: &mut f32,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) {
    const ROW_H: f32 = 44.0;
    let kf_w = 34.0;
    let div_color = Color32::from_rgb(0x37, 0x37, 0x37);
    for (idx, sec) in sections.iter().enumerate() {
        if divider_before_first || idx > 0 {
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(left_x, y.round()), Vec2::new(content_w, 1.0)),
                CornerRadius::ZERO,
                div_color,
            );
        }

        let row_rect = Rect::from_min_size(Pos2::new(left_x, y.round()), Vec2::new(content_w, ROW_H));
        let row_cy = row_rect.center().y.round();
        let chk_id = egui::Id::NULL.with((id_prefix, "chk", idx));
        let mut checked = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(chk_id))
            .unwrap_or(sec.default_checked);

        let chk_rect = Rect::from_min_size(
            Pos2::new(left_x, (row_cy - 6.0).round()),
            Vec2::splat(12.0),
        );
        let chk_hit = chk_rect.expand(4.0).intersect(scroll_rect);
        if chk_hit.is_positive() {
            let chk_resp = ui.interact(chk_hit, egui::Id::NULL.with((id_prefix, "chk_btn", idx)), Sense::click());
            if chk_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if chk_resp.clicked() {
                checked = !checked;
                ui.ctx().data_mut(|d| d.insert_temp(chk_id, checked));
            }
        }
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

        let mut tx = (chk_rect.max.x + 8.0).round();
        let lbl_fg = rgb(EditorPalette::TEXT_PRIMARY);
        let lbl_w = cleartype_text.measure_width(ui, sec.label, 11.5, CtWeight::Medium, lbl_fg, panel_bg);
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(tx, row_cy),
            sec.label,
            11.5,
            CtWeight::Medium,
            lbl_fg,
            panel_bg,
        );
        tx += lbl_w + 6.0;

        if sec.has_help {
            ui.painter().image(
                editor_icons.help_tip.id(),
                Rect::from_min_size(Pos2::new(tx.round(), (row_cy - 5.0).round()), Vec2::splat(10.0)),
                uv,
                Color32::from_rgb(0x88, 0x88, 0x90),
            );
            tx += 15.0;
        }

        match sec.badge {
            BasicBadge::None => {}
            BasicBadge::Pro => {
                ui.painter().image(
                    editor_icons.proj_vip_diamond.id(),
                    Rect::from_min_size(Pos2::new(tx.round(), (row_cy - 7.0).round()), Vec2::splat(14.0)),
                    uv,
                    Color32::WHITE,
                );
                tx += 18.0;
            }
            BasicBadge::Free | BasicBadge::TryFree => {
                let btxt = if matches!(sec.badge, BasicBadge::Free) { "Free" } else { "Try free" };
                let bfill = Color32::from_rgb(0x87, 0x7B, 0xF4);
                let bw = cleartype_text.measure_width(ui, btxt, 9.5, CtWeight::SemiBold, Color32::WHITE, bfill) + 10.0;
                let brect = Rect::from_min_size(
                    Pos2::new(tx.round(), (row_cy - 7.0).round()),
                    Vec2::new(bw.round(), 14.0),
                );
                ui.painter().rect_filled(brect, CornerRadius::same(4), bfill);
                cleartype_text.paint_center_w(
                    ui,
                    brect.center().round(),
                    btxt,
                    9.5,
                    CtWeight::SemiBold,
                    Color32::WHITE,
                    bfill,
                );
                tx += brect.width() + 5.0;
            }
        }

        if sec.has_caret {
            paint_small_caret(
                ui.painter(),
                Pos2::new((tx + 2.0).round(), row_cy),
                false,
                Color32::from_rgb(0x98, 0x98, 0xA0),
            );
        }

        match sec.right {
            BasicRight::None => {}
            BasicRight::ResetAndKeyframe => {
                let kfr = Rect::from_min_size(Pos2::new(right_x - kf_w, (row_cy - 11.0).round()), Vec2::new(kf_w, 22.0));
                paint_keyframe_cluster(ui.painter(), kfr);
                let rr = Rect::from_min_size(Pos2::new((kfr.min.x - 24.0).round(), (row_cy - 9.0).round()), Vec2::splat(18.0));
                let tint = if checked { Color32::from_rgb(0xC8, 0xC8, 0xCE) } else { Color32::from_rgba_unmultiplied(0xC8, 0xC8, 0xCE, 95) };
                ui.painter().image(editor_icons.insp_reset.id(), rr, uv, tint);
            }
            BasicRight::KeyframeOnly => {
                let kfr = Rect::from_min_size(Pos2::new(right_x - kf_w, (row_cy - 11.0).round()), Vec2::new(kf_w, 22.0));
                paint_keyframe_cluster(ui.painter(), kfr);
            }
            BasicRight::ResetMuted => {
                let rr = Rect::from_min_size(Pos2::new((right_x - 20.0).round(), (row_cy - 9.0).round()), Vec2::splat(18.0));
                let tint = if checked { Color32::from_rgb(0xC8, 0xC8, 0xCE) } else { Color32::from_rgba_unmultiplied(0xC8, 0xC8, 0xCE, 95) };
                ui.painter().image(editor_icons.insp_reset.id(), rr, uv, tint);
            }
            BasicRight::ApplyToAll => {
                let blbl = "Apply to all";
                let enabled = checked;
                let bfill = if enabled {
                    Color32::from_rgb(0x4F, 0x4F, 0x4F)
                } else {
                    Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 10)
                };
                let bfg = if enabled {
                    Color32::from_rgb(0xEB, 0xEB, 0xEB)
                } else {
                    Color32::from_rgb(0x62, 0x62, 0x68)
                };
                let bw = cleartype_text.measure_width(ui, blbl, 10.5, CtWeight::Regular, bfg, bfill) + 14.0;
                let brect = Rect::from_min_size(
                    Pos2::new((right_x - bw).round(), (row_cy - 11.0).round()),
                    Vec2::new(bw.round(), 22.0),
                );
                ui.painter().rect_filled(brect, CornerRadius::same(4), bfill);
                cleartype_text.paint_center_w(
                    ui,
                    brect.center().round(),
                    blbl,
                    10.5,
                    CtWeight::Regular,
                    bfg,
                    if enabled { bfill } else { Color32::from_rgb(0x2E, 0x2E, 0x30) },
                );
            }
        }

        *y += ROW_H;
    }
}

/// Exact CapCut 9.9 `Video > Mask` preset grid items (`label`, `is_pro`).
const VIDEO_MASK_PRESETS: [(&str, bool); 9] = [
    ("Split", false),
    ("Filmstrip", false),
    ("Circle", false),
    ("Rectangle", false),
    ("Stars", false),
    ("Heart", false),
    ("Text", false),
    ("Brush", true),
    ("Pen", true),
];

/// Renders CapCut 9.9 `Video > Mask` (`Mask ▲`, `+ Add mask` pill, and scrollable 4-column preset grid).
#[allow(clippy::too_many_arguments)]
fn render_mask_sub_tab(
    ui: &mut egui::Ui,
    scroll_rect: Rect,
    scroll_y: &mut f32,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) {
    let left_x = (scroll_rect.min.x + 12.0).round();
    let tile_sz = 52.0_f32;
    let col_gap = 12.0_f32;
    let row_gap = 28.0_f32;
    let cols = 4usize;
    let rows = VIDEO_MASK_PRESETS.len().div_ceil(cols);

    let chk_id = egui::Id::NULL.with("ed_vmask_enabled");
    let exp_id = egui::Id::NULL.with("ed_vmask_expanded");
    let sel_id = egui::Id::NULL.with("ed_vmask_selected");
    let mut enabled = ui.ctx().data(|d| d.get_temp::<bool>(chk_id)).unwrap_or(true);
    let mut expanded = ui.ctx().data(|d| d.get_temp::<bool>(exp_id)).unwrap_or(true);
    let mut selected = ui.ctx().data(|d| d.get_temp::<Option<usize>>(sel_id)).flatten();

    let total_h = if expanded {
        12.0 + 24.0 + 14.0 + 24.0 + 18.0 + (rows as f32) * (tile_sz + row_gap) + 8.0
    } else {
        48.0
    };
    let max_scroll = (total_h - scroll_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| scroll_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            *scroll_y = (*scroll_y - dy).clamp(0.0, max_scroll);
        }
    } else {
        *scroll_y = scroll_y.clamp(0.0, max_scroll);
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(scroll_rect), |ui| {
        ui.set_clip_rect(scroll_rect);
        let mut y = (scroll_rect.min.y + 12.0 - *scroll_y).round();

        // 1. Header row: `[✓] Mask ▲`
        let row_cy = (y + 11.0).round();
        let chk_rect = Rect::from_min_size(Pos2::new(left_x, (row_cy - 6.0).round()), Vec2::splat(12.0));
        let chk_hit = chk_rect.expand(4.0).intersect(scroll_rect);
        if chk_hit.is_positive() {
            let chk_resp = ui.interact(chk_hit, egui::Id::NULL.with("ed_vmask_chk_btn"), Sense::click());
            if chk_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if chk_resp.clicked() {
                enabled = !enabled;
                ui.ctx().data_mut(|d| d.insert_temp(chk_id, enabled));
            }
        }
        if enabled {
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

        let lbl_x = (chk_rect.max.x + 8.0).round();
        let lbl_w = cleartype_text.measure_width(ui, "Mask", 11.5, CtWeight::SemiBold, rgb(EditorPalette::TEXT_PRIMARY), panel_bg);
        let fold_hit = Rect::from_min_size(Pos2::new(lbl_x, y), Vec2::new(lbl_w + 20.0, 22.0)).intersect(scroll_rect);
        if fold_hit.is_positive() {
            let fold_resp = ui.interact(fold_hit, egui::Id::NULL.with("ed_vmask_fold"), Sense::click());
            if fold_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if fold_resp.clicked() {
                expanded = !expanded;
                ui.ctx().data_mut(|d| d.insert_temp(exp_id, expanded));
            }
        }
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(lbl_x, row_cy),
            "Mask",
            11.5,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_PRIMARY),
            panel_bg,
        );
        paint_small_caret(
            ui.painter(),
            Pos2::new((lbl_x + lbl_w + 8.0).round(), row_cy),
            expanded,
            Color32::from_rgb(0xA4, 0xA4, 0xAC),
        );
        y += 38.0;

        if !expanded {
            return;
        }

        // 2. `+ Add mask` rounded pill button.
        let btn_lbl = "Add mask";
        let btn_fill = Color32::from_rgb(0x38, 0x38, 0x3B);
        let btn_tw = cleartype_text.measure_width(ui, btn_lbl, 11.0, CtWeight::Medium, Color32::from_rgb(0xE8, 0xE8, 0xEC), btn_fill);
        let btn_w = (12.0 + 12.0 + 6.0 + btn_tw + 14.0).round();
        let btn_rect = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(btn_w, 24.0));
        let btn_hit = btn_rect.intersect(scroll_rect);
        let btn_bg = if btn_hit.is_positive() {
            let resp = ui.interact(btn_hit, egui::Id::NULL.with("ed_vmask_add"), Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x42, 0x42, 0x46)
            } else {
                btn_fill
            }
        } else {
            btn_fill
        };
        ui.painter().rect_filled(btn_rect, CornerRadius::same(12), btn_bg);
        let pc = Pos2::new((btn_rect.min.x + 15.0).round(), btn_rect.center().y.round());
        let p_stroke = Stroke::new(1.5, Color32::from_rgb(0xE8, 0xE8, 0xEC));
        ui.painter().line_segment([Pos2::new(pc.x - 4.0, pc.y), Pos2::new(pc.x + 4.0, pc.y)], p_stroke);
        ui.painter().line_segment([Pos2::new(pc.x, pc.y - 4.0), Pos2::new(pc.x, pc.y + 4.0)], p_stroke);
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((btn_rect.min.x + 27.0).round(), btn_rect.center().y.round()),
            btn_lbl,
            11.0,
            CtWeight::Medium,
            Color32::from_rgb(0xE8, 0xE8, 0xEC),
            btn_bg,
        );
        y += 40.0;

        // 3. 4-column grid of 9 mask presets (`Split`, `Filmstrip`, `Circle`, `Rectangle`, `Stars`, `Heart`, `Text`, `Brush`, `Pen`).
        for (idx, &(label, is_pro)) in VIDEO_MASK_PRESETS.iter().enumerate() {
            let col = idx % cols;
            let row = idx / cols;
            let tx = (left_x + (col as f32) * (tile_sz + col_gap)).round();
            let ty = (y + (row as f32) * (tile_sz + row_gap)).round();
            let tile_rect = Rect::from_min_size(Pos2::new(tx, ty), Vec2::splat(tile_sz));
            let is_sel = selected == Some(idx);

            let hit = tile_rect.intersect(scroll_rect);
            let mut hovered = false;
            if hit.is_positive() {
                let resp = ui.interact(hit, egui::Id::NULL.with(("ed_vmask_tile", idx)), Sense::click());
                hovered = resp.hovered();
                if hovered && enabled {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if resp.clicked() && enabled {
                    selected = if is_sel { None } else { Some(idx) };
                    ui.ctx().data_mut(|d| d.insert_temp(sel_id, selected));
                }
            }

            let card_bg = if is_sel {
                Color32::from_rgb(0x32, 0x36, 0x38)
            } else if hovered && enabled {
                Color32::from_rgb(0x33, 0x33, 0x36)
            } else {
                Color32::from_rgb(0x2C, 0x2C, 0x2E)
            };
            ui.painter().rect_filled(tile_rect, CornerRadius::same(8), card_bg);
            if is_sel {
                ui.painter().rect_stroke(
                    tile_rect,
                    CornerRadius::same(8),
                    Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN)),
                    StrokeKind::Inside,
                );
            }

            // Crisp vector mask glyph (`#525256` muted matching CapCut dimmed tiles, brighter when selected).
            let glyph_c = if is_sel {
                rgb(EditorPalette::BRAND_CYAN)
            } else if enabled && hovered {
                Color32::from_rgb(0x90, 0x90, 0x98)
            } else {
                Color32::from_rgb(0x52, 0x52, 0x56)
            };
            paint_mask_glyph(ui.painter(), tile_rect.center(), idx, glyph_c);

            // Tiny dimmed Pro diamond badge at top-left for `Brush` and `Pen`.
            if is_pro {
                ui.painter().image(
                    editor_icons.proj_vip_diamond.id(),
                    Rect::from_min_size(Pos2::new(tile_rect.min.x + 3.0, tile_rect.min.y + 3.0), Vec2::splat(11.0)),
                    uv,
                    Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, if is_sel { 255 } else { 95 }),
                );
            }

            // Label centered below tile.
            let lbl_c = if is_sel {
                rgb(EditorPalette::BRAND_CYAN)
            } else if enabled && hovered {
                Color32::from_rgb(0x9E, 0x9E, 0xA6)
            } else {
                Color32::from_rgb(0x56, 0x56, 0x5B)
            };
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(tile_rect.center().x.round(), (tile_rect.max.y + 11.0).round()),
                label,
                10.5,
                CtWeight::Regular,
                lbl_c,
                panel_bg,
            );
        }
    });
}

/// Paints crisp CapCut 9.9-matched vector outline glyphs inside each `52×52` mask tile.
fn paint_mask_glyph(painter: &egui::Painter, center: Pos2, idx: usize, color: Color32) {
    let frame = Rect::from_center_size(center, Vec2::splat(26.0));
    let s = Stroke::new(1.5, color);
    if idx != 6 {
        painter.rect_stroke(frame, CornerRadius::same(2), s, StrokeKind::Inside);
    }
    match idx {
        // 0: Split — horizontal center divider
        0 => {
            painter.line_segment([Pos2::new(frame.min.x, center.y), Pos2::new(frame.max.x, center.y)], s);
        }
        // 1: Filmstrip — two inner horizontal bars
        1 => {
            painter.line_segment([Pos2::new(frame.min.x, center.y - 5.0), Pos2::new(frame.max.x, center.y - 5.0)], s);
            painter.line_segment([Pos2::new(frame.min.x, center.y + 5.0), Pos2::new(frame.max.x, center.y + 5.0)], s);
        }
        // 2: Circle
        2 => {
            painter.circle_stroke(center, 7.5, s);
        }
        // 3: Rectangle
        3 => {
            painter.rect_stroke(Rect::from_center_size(center, Vec2::new(16.0, 12.0)), CornerRadius::same(1), s, StrokeKind::Inside);
        }
        // 4: Stars (5-point outline)
        4 => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let ang = -std::f32::consts::FRAC_PI_2 + (i as f32) * std::f32::consts::PI / 5.0;
                let r = if i % 2 == 0 { 8.5 } else { 3.6 };
                pts.push(Pos2::new(center.x + ang.cos() * r, center.y + ang.sin() * r));
            }
            for i in 0..10 {
                painter.line_segment([pts[i], pts[(i + 1) % 10]], s);
            }
        }
        // 5: Heart outline
        5 => {
            let pts = [
                Pos2::new(center.x, center.y + 7.0),
                Pos2::new(center.x - 7.0, center.y),
                Pos2::new(center.x - 7.0, center.y - 4.0),
                Pos2::new(center.x - 3.5, center.y - 6.5),
                Pos2::new(center.x, center.y - 3.5),
                Pos2::new(center.x + 3.5, center.y - 6.5),
                Pos2::new(center.x + 7.0, center.y - 4.0),
                Pos2::new(center.x + 7.0, center.y),
            ];
            for i in 0..pts.len() {
                painter.line_segment([pts[i], pts[(i + 1) % pts.len()]], s);
            }
        }
        // 6: Text (`T` outline)
        6 => {
            let t_stroke = Stroke::new(2.0, color);
            painter.line_segment([Pos2::new(center.x - 9.0, center.y - 9.0), Pos2::new(center.x + 9.0, center.y - 9.0)], t_stroke);
            painter.line_segment([Pos2::new(center.x - 9.0, center.y - 9.0), Pos2::new(center.x - 9.0, center.y - 5.0)], t_stroke);
            painter.line_segment([Pos2::new(center.x + 9.0, center.y - 9.0), Pos2::new(center.x + 9.0, center.y - 5.0)], t_stroke);
            painter.line_segment([Pos2::new(center.x, center.y - 9.0), Pos2::new(center.x, center.y + 10.0)], t_stroke);
            painter.line_segment([Pos2::new(center.x - 4.0, center.y + 10.0), Pos2::new(center.x + 4.0, center.y + 10.0)], t_stroke);
        }
        // 7: Brush (diagonal brush + tip)
        7 => {
            painter.line_segment([Pos2::new(center.x + 7.0, center.y - 7.0), Pos2::new(center.x - 1.0, center.y + 1.0)], Stroke::new(2.2, color));
            painter.circle_stroke(Pos2::new(center.x - 4.0, center.y + 4.0), 3.6, s);
        }
        // 8: Pen (fountain nib outline)
        _ => {
            let pts = [
                Pos2::new(center.x - 6.0, center.y - 6.0),
                Pos2::new(center.x + 5.0, center.y - 1.0),
                Pos2::new(center.x + 1.0, center.y + 5.0),
            ];
            for i in 0..3 {
                painter.line_segment([pts[i], pts[(i + 1) % 3]], s);
            }
            painter.line_segment([Pos2::new(center.x - 6.0, center.y - 6.0), center], s);
            painter.circle_filled(Pos2::new(center.x + 1.5, center.y + 1.5), 1.4, color);
        }
    }
}

/// Exact CapCut 9.9 `Video > Remove BG` collapsible sections.
const VIDEO_REMOVE_BG_SECTIONS: [VideoBasicSectionSpec; 3] = [
    VideoBasicSectionSpec { label: "Auto removal", default_checked: false, has_help: false, badge: BasicBadge::Pro, has_caret: false, right: BasicRight::None },
    VideoBasicSectionSpec { label: "Custom removal", default_checked: false, has_help: false, badge: BasicBadge::None, has_caret: true, right: BasicRight::ResetMuted },
    VideoBasicSectionSpec { label: "Chroma key", default_checked: false, has_help: false, badge: BasicBadge::None, has_caret: true, right: BasicRight::ResetAndKeyframe },
];

/// Exact CapCut 9.9 `Video > Basic` collapsible section stack below `Transform`.
const VIDEO_BASIC_SECTIONS: [VideoBasicSectionSpec; 17] = [
    VideoBasicSectionSpec { label: "Blend", default_checked: true, has_help: false, badge: BasicBadge::None, has_caret: true, right: BasicRight::ResetAndKeyframe },
    VideoBasicSectionSpec { label: "Stabilize", default_checked: false, has_help: false, badge: BasicBadge::Pro, has_caret: true, right: BasicRight::None },
    VideoBasicSectionSpec { label: "Enhance quality", default_checked: false, has_help: false, badge: BasicBadge::Pro, has_caret: true, right: BasicRight::None },
    VideoBasicSectionSpec { label: "Reduce image noise", default_checked: false, has_help: false, badge: BasicBadge::Pro, has_caret: true, right: BasicRight::None },
    VideoBasicSectionSpec { label: "Optical flow", default_checked: false, has_help: false, badge: BasicBadge::Pro, has_caret: true, right: BasicRight::ApplyToAll },
    VideoBasicSectionSpec { label: "AI remove", default_checked: false, has_help: false, badge: BasicBadge::Pro, has_caret: true, right: BasicRight::ResetMuted },
    VideoBasicSectionSpec { label: "AI expand", default_checked: false, has_help: false, badge: BasicBadge::Free, has_caret: true, right: BasicRight::ResetMuted },
    VideoBasicSectionSpec { label: "AI remix", default_checked: false, has_help: false, badge: BasicBadge::TryFree, has_caret: true, right: BasicRight::ResetMuted },
    VideoBasicSectionSpec { label: "Eye contact", default_checked: false, has_help: true, badge: BasicBadge::Free, has_caret: false, right: BasicRight::None },
    VideoBasicSectionSpec { label: "Lip sync", default_checked: false, has_help: false, badge: BasicBadge::TryFree, has_caret: true, right: BasicRight::None },
    VideoBasicSectionSpec { label: "Relight", default_checked: false, has_help: false, badge: BasicBadge::Pro, has_caret: true, right: BasicRight::KeyframeOnly },
    VideoBasicSectionSpec { label: "Auto reframe", default_checked: false, has_help: false, badge: BasicBadge::Pro, has_caret: true, right: BasicRight::None },
    VideoBasicSectionSpec { label: "Remove flickers", default_checked: false, has_help: false, badge: BasicBadge::Pro, has_caret: true, right: BasicRight::None },
    VideoBasicSectionSpec { label: "AI movement", default_checked: false, has_help: false, badge: BasicBadge::Pro, has_caret: true, right: BasicRight::ResetMuted },
    VideoBasicSectionSpec { label: "Camera tracking", default_checked: false, has_help: false, badge: BasicBadge::Pro, has_caret: true, right: BasicRight::ResetMuted },
    VideoBasicSectionSpec { label: "Motion blur", default_checked: false, has_help: true, badge: BasicBadge::Pro, has_caret: true, right: BasicRight::ResetMuted },
    VideoBasicSectionSpec { label: "Canvas", default_checked: true, has_help: false, badge: BasicBadge::None, has_caret: true, right: BasicRight::ApplyToAll },
];

/// CapCut 10.0 top Video Inspector tabs: single selection shows all 6 (`Video..AI`),
/// whereas multi-clip selection hides `Animation` & `AI` (`[Video, Audio, Speed, Adjust]`).
pub fn visible_video_inspector_tabs(multi_select: bool) -> &'static [VideoInspectorTab] {
    if multi_select {
        &[
            VideoInspectorTab::Video,
            VideoInspectorTab::Audio,
            VideoInspectorTab::Speed,
            VideoInspectorTab::Adjust,
        ]
    } else {
        &VideoInspectorTab::ALL
    }
}

/// CapCut 10.0 `Video` sub-tab bar: single selection shows `[Basic, Remove BG, Mask, Retouch]`,
/// whereas multi-clip selection shows `[Basic, Retouch]` (50%/50% segmented bar).
pub fn visible_video_basic_sub_tabs(multi_select: bool) -> &'static [VideoBasicSubTab] {
    if multi_select {
        &[VideoBasicSubTab::Basic, VideoBasicSubTab::Retouch]
    } else {
        &VideoBasicSubTab::ALL
    }
}

#[cfg(test)]
mod tests {
    use super::{
        visible_video_basic_sub_tabs, visible_video_inspector_tabs, BasicBadge, BasicRight,
        VideoBasicSubTab, VideoInspectorTab, VIDEO_BASIC_SECTIONS, VIDEO_MASK_PRESETS,
        VIDEO_REMOVE_BG_SECTIONS,
    };

    #[test]
    fn video_basic_sections_match_capcut_rea_order_and_badges() {
        assert_eq!(VIDEO_BASIC_SECTIONS.len(), 17);
        assert_eq!(VIDEO_BASIC_SECTIONS[0].label, "Blend");
        assert!(VIDEO_BASIC_SECTIONS[0].default_checked);
        assert_eq!(VIDEO_BASIC_SECTIONS[0].right, BasicRight::ResetAndKeyframe);
        assert_eq!(VIDEO_BASIC_SECTIONS[6].label, "AI expand");
        assert_eq!(VIDEO_BASIC_SECTIONS[6].badge, BasicBadge::Free);
        assert_eq!(VIDEO_BASIC_SECTIONS[7].label, "AI remix");
        assert_eq!(VIDEO_BASIC_SECTIONS[7].badge, BasicBadge::TryFree);
        assert_eq!(VIDEO_BASIC_SECTIONS[8].label, "Eye contact");
        assert!(VIDEO_BASIC_SECTIONS[8].has_help);
        assert!(!VIDEO_BASIC_SECTIONS[8].has_caret);
        assert_eq!(VIDEO_BASIC_SECTIONS[15].label, "Motion blur");
        assert!(VIDEO_BASIC_SECTIONS[15].has_help);
        assert_eq!(VIDEO_BASIC_SECTIONS[16].label, "Canvas");
        assert!(VIDEO_BASIC_SECTIONS[16].default_checked);
        assert_eq!(VIDEO_BASIC_SECTIONS[16].right, BasicRight::ApplyToAll);

        assert_eq!(VIDEO_REMOVE_BG_SECTIONS.len(), 3);
        assert_eq!(VIDEO_REMOVE_BG_SECTIONS[0].label, "Auto removal");
        assert_eq!(VIDEO_REMOVE_BG_SECTIONS[0].badge, BasicBadge::Pro);
        assert!(!VIDEO_REMOVE_BG_SECTIONS[0].has_caret);
        assert_eq!(VIDEO_REMOVE_BG_SECTIONS[1].label, "Custom removal");
        assert_eq!(VIDEO_REMOVE_BG_SECTIONS[1].right, BasicRight::ResetMuted);
        assert_eq!(VIDEO_REMOVE_BG_SECTIONS[2].label, "Chroma key");
        assert_eq!(VIDEO_REMOVE_BG_SECTIONS[2].right, BasicRight::ResetAndKeyframe);

        assert_eq!(VIDEO_MASK_PRESETS.len(), 9);
        assert_eq!(VIDEO_MASK_PRESETS[0], ("Split", false));
        assert_eq!(VIDEO_MASK_PRESETS[6], ("Text", false));
        assert_eq!(VIDEO_MASK_PRESETS[7], ("Brush", true));
        assert_eq!(VIDEO_MASK_PRESETS[8], ("Pen", true));

        // Multi-clip selection hides `Animation`/`AI` and `Remove BG`/`Mask` (CapCut 10.0 REA).
        assert_eq!(visible_video_inspector_tabs(false).len(), 6);
        assert_eq!(
            visible_video_inspector_tabs(true),
            &[
                VideoInspectorTab::Video,
                VideoInspectorTab::Audio,
                VideoInspectorTab::Speed,
                VideoInspectorTab::Adjust,
            ]
        );
        assert_eq!(visible_video_basic_sub_tabs(false).len(), 4);
        assert_eq!(
            visible_video_basic_sub_tabs(true),
            &[VideoBasicSubTab::Basic, VideoBasicSubTab::Retouch]
        );
    }
}
