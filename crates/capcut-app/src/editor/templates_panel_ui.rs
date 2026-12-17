//! CapCut 10.0 Panel 1 `Templates` tab (`MediaMainTab::Templates`):
//! Left navigation tree (`Yours`, `Templates` [23 categories]) and right-hand view dispatcher.

use capcut_core::editor::{
    EditorPalette, TemplateClipsFilter, TemplateDurationFilter, TemplateOrientationFilter,
    TemplateTreeChild, TemplateTreeGroup, TemplateTreeSelection,
};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense,
    Stroke, StrokeKind, Vec2,
};
use timeline::{
    EditorWorkspaceState, TemplateItemSpec, TemplateVisualStyle, filter_templates_catalog,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::media_import;
use super::text_yours_ui::{
    fit_label_ellipsis, paint_catalog_card_overlay_controls, paint_panel_search_box,
    update_grid_scroll,
};
use super::{paint_small_chevron, EditorIconTextures, EditorUiState};

/// Persistent ephemeral UI state for CapCut 10.0 Panel 1 `Templates` tab.
#[derive(Clone, Default)]
pub(super) struct TemplatesUiState {
    pub search_query: String,
    pub cat_scroll_y: f32,
    pub selected_preview_id: Option<String>,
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
    let tree_content_h = 15.0 + (tree_row_count as f32) * 32.0 + 8.0;
    let tree_max_scroll = (tree_content_h - tree_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| tree_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            ui_state.template_tree_scroll_y =
                (ui_state.template_tree_scroll_y - dy).clamp(0.0, tree_max_scroll);
        }
    } else {
        ui_state.template_tree_scroll_y =
            ui_state.template_tree_scroll_y.clamp(0.0, tree_max_scroll);
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(tree_rect), |ui| {
        ui.set_clip_rect(tree_rect);
        let mut y = (tree_rect.min.y + 15.0 - ui_state.template_tree_scroll_y).round();
        let row_x = (tree_rect.min.x + 8.0).round();
        let row_w = (tree_rect.width() - 16.0).max(40.0);

        for &group in TemplateTreeGroup::ALL.iter() {
            let expanded = state.is_template_group_expanded(group);
            let group_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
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

            y += 32.0;

            if expanded && group == TemplateTreeGroup::Templates {
                for &child in group.children() {
                    let child_rect =
                        Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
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
                        rgb(EditorPalette::TEXT_SECONDARY)
                    };
                    let cweight = if selected {
                        CtWeight::Medium
                    } else {
                        CtWeight::Regular
                    };
                    let has_tag = child.badge_tag().is_some();
                    let right_pad = if has_tag { 22.0 } else { 10.0 };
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
                    if cdisp != child.label() {
                        cresp.on_hover_text(child.label());
                    }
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
                    if child.badge_tag().is_some() {
                        let [r, g, b] = child.category_accent_rgb().unwrap_or([0xFF, 0xCA, 0x3A]);
                        let badge_x = (child_rect.min.x + 8.0 + txt_w + 10.0)
                            .min(child_rect.max.x - 10.0);
                        let cy = child_rect.center().y.round();
                        if child == TemplateTreeChild::Spark {
                            ui.painter().text(
                                Pos2::new(badge_x, cy),
                                Align2::CENTER_CENTER,
                                "✦",
                                FontId::new(10.0, FontFamily::Proportional),
                                Color32::from_rgb(r, g, b),
                            );
                        } else {
                            ui.painter().circle_filled(
                                Pos2::new(badge_x, cy),
                                3.8,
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
            let ratio = ui_state.template_tree_scroll_y / tree_max_scroll;
            let ty = tree_rect.min.y + 8.0 + (track_h - thumb_h) * ratio;
            let sb = Rect::from_min_size(
                Pos2::new(tree_rect.max.x - 4.0, ty),
                Vec2::new(3.0, thumb_h),
            );
            ui.painter()
                .rect_filled(sb, CornerRadius::same(2), Color32::from_rgb(0x4C, 0x4C, 0x52));
        }
    });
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

    let selection = state.selected_template_nav;
    let body = content_rect.shrink2(Vec2::new(14.0, 12.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
        ui.set_clip_rect(content_rect);
        match selection {
            TemplateTreeSelection::Yours => {
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(body.min.x, body.min.y + 12.0),
                    "Yours",
                    12.0,
                    CtWeight::Medium,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    panel_bg,
                );
            }
            TemplateTreeSelection::Category(child) => {
                let search_r = Rect::from_min_size(body.min, Vec2::new(body.width(), 28.0));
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
                let heading_y = search_r.max.y + 18.0;
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(body.min.x, heading_y),
                    child.label(),
                    12.0,
                    CtWeight::Medium,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    panel_bg,
                );

                let grid_r = Rect::from_min_max(
                    Pos2::new(body.min.x, heading_y + 14.0),
                    Pos2::new(body.max.x, content_rect.max.y - 8.0),
                );
                let q = tpl_ui.search_query.trim();
                let items = filter_templates_catalog(
                    if q.is_empty() { Some(child) } else { None },
                    q,
                    TemplateOrientationFilter::All,
                    TemplateClipsFilter::NoLimit,
                    TemplateDurationFilter::NoLimit,
                );
                if grid_r.is_positive() {
                    if let Some(clicked_id) = paint_template_card_grid(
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
            }
        }
    });

    ui.ctx().data_mut(|d| d.insert_temp(id, tpl_ui));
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
    let gap = 12.0_f32;
    let title_h = 22.0_f32;
    let cols = 2usize;
    let card_w =
        (((body_r.width() - gap * ((cols - 1) as f32)) / (cols as f32)).floor()).clamp(96.0, 148.0);
    let card_h = (card_w * 1.48).round();
    let row_pitch = card_h + title_h + 8.0;
    let rows = items.len().div_ceil(cols);
    let total_h = (rows as f32) * row_pitch + 4.0;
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
                Pos2::new(thumb_r.min.x, thumb_r.max.y + 4.0),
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

            paint_template_thumbnail(ui.painter(), thumb_r, spec);

            let is_selected = selected_id == Some(spec.id);
            let is_saved = state.is_template_saved(spec.id);
            let downloaded = state.is_template_downloaded(spec.id);
            paint_catalog_card_overlay_controls(
                ui.painter(),
                thumb_r,
                star_r,
                act_r,
                editor_icons,
                uv,
                spec.pro,
                hovered || is_saved,
                is_saved,
                downloaded,
                hovered,
                is_selected,
                aresp.hovered(),
            );

            // Title + metadata below portrait card.
            let disp_title = fit_label_ellipsis(
                ui,
                cleartype_text,
                spec.title,
                10.5,
                CtWeight::Regular,
                Color32::from_rgb(0xE2, 0xE2, 0xE6),
                panel_bg,
                card_w - 42.0,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(title_r.min.x + 1.0, title_r.center().y.round()),
                &disp_title,
                10.5,
                CtWeight::Regular,
                Color32::from_rgb(0xE2, 0xE2, 0xE6),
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

        if total_h > body_r.height() {
            let max_s = (total_h - body_r.height()).max(1.0);
            let track_h = (body_r.height() - 8.0).max(20.0);
            let thumb_h = (track_h * (body_r.height() / total_h)).max(24.0);
            let ty = body_r.min.y + 4.0 + (track_h - thumb_h) * (*scroll_y / max_s);
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(body_r.max.x + 4.0, ty), Vec2::new(3.0, thumb_h)),
                CornerRadius::same(2),
                Color32::from_rgb(0x4C, 0x4C, 0x52),
            );
        }
    });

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

/// Paints stylized CapCut 10.0 portrait template poster artwork + `Featured` pill badge.
fn paint_template_thumbnail(painter: &egui::Painter, rect: Rect, spec: &TemplateItemSpec) {
    let [br, bg_c, bb] = spec.bg_rgb;
    let [ar, ag, ab] = spec.accent_rgb;
    let base = Color32::from_rgb(br, bg_c, bb);
    let accent = Color32::from_rgb(ar, ag, ab);
    painter.rect_filled(rect, CornerRadius::same(8), base);

    let c = rect.center();
    let w = rect.width();
    let h = rect.height();

    match spec.style {
        TemplateVisualStyle::PolaroidCollage => {
            for (dx, dy, bw, bh) in [
                (-0.22, -0.18, 0.36, 0.32),
                (0.14, -0.10, 0.36, 0.32),
                (-0.14, 0.14, 0.38, 0.32),
            ] {
                let frame = Rect::from_center_size(
                    Pos2::new(c.x + w * dx, c.y + h * dy),
                    Vec2::new(w * bw, h * bh),
                );
                painter.rect_filled(frame, CornerRadius::same(3), Color32::from_rgb(238, 236, 230));
                painter.rect_filled(
                    frame.shrink(3.5),
                    CornerRadius::same(2),
                    Color32::from_rgba_unmultiplied(ar, ag, ab, 175),
                );
            }
        }
        TemplateVisualStyle::SeedanceMotion | TemplateVisualStyle::VelocitySync => {
            painter.circle_filled(
                c,
                w * 0.28,
                Color32::from_rgba_unmultiplied(ar, ag, ab, 95),
            );
            painter.circle_stroke(c, w * 0.34, Stroke::new(1.8, accent));
            painter.line_segment(
                [Pos2::new(rect.min.x + 10.0, c.y), Pos2::new(rect.max.x - 10.0, c.y)],
                Stroke::new(2.0, accent),
            );
        }
        TemplateVisualStyle::EpicTransition | TemplateVisualStyle::UrbanBeat => {
            painter.rect_filled(
                Rect::from_center_size(Pos2::new(c.x, c.y - h * 0.12), Vec2::new(w * 0.72, h * 0.42)),
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(ar, ag, ab, 110),
            );
            painter.rect_stroke(
                rect.shrink(6.0),
                CornerRadius::same(5),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(ar, ag, ab, 150)),
                StrokeKind::Inside,
            );
        }
        _ => {
            painter.circle_filled(
                Pos2::new(c.x, c.y - h * 0.08),
                w * 0.25,
                Color32::from_rgba_unmultiplied(ar, ag, ab, 130),
            );
            painter.rect_filled(
                Rect::from_min_max(Pos2::new(rect.min.x, c.y + h * 0.18), rect.max),
                CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: 8,
                    se: 8,
                },
                Color32::from_rgba_unmultiplied(10, 12, 16, 110),
            );
        }
    }

    // Center-bottom stylized template overlay headline matching `f_003.png`.
    painter.text(
        Pos2::new(c.x, rect.max.y - 34.0),
        Align2::CENTER_CENTER,
        spec.overlay_text,
        FontId::new(10.5, FontFamily::Proportional),
        accent,
    );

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
