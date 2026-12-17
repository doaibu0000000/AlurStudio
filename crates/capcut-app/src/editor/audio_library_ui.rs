//! CapCut 10.0 Panel 1 `Audio` tab (`MediaMainTab::Audio`):
//! Left navigation tree (`Import`, `Yours`, `Generate [Seed Audio]`, `Music`,
//! `Sound effects`, `Copyright`) and right-hand view modules.

use capcut_core::editor::{
    AudioTreeChild, AudioTreeGroup, AudioTreeSelection, EditorPalette, MediaAssetKind,
};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense,
    Stroke, StrokeKind, Vec2,
};
use timeline::EditorWorkspaceState;

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::text_yours_ui::{
    paint_brand_hex_settings_glyph, paint_brand_kit_no_access_modal, paint_refresh_circle_glyph,
    update_grid_scroll,
};
use super::{media_import, paint_small_chevron, EditorIconTextures, EditorUiState};

/// Persistent ephemeral UI state for CapCut 10.0 Panel 1 `Audio` tab.
#[derive(Clone, Default)]
pub(super) struct AudioLibraryUiState {
    pub import_scroll_y: f32,
    pub brand_music_refresh_count: u32,
    pub no_access_modal_open: bool,
}

/// Temp storage ID for `AudioLibraryUiState` (used by editor & deterministic UI tests).
pub(super) fn audio_library_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_audio_library_ui_state")
}

fn fit_label_ellipsis(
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

/// Inserts an audio WAV/file path onto the dedicated timeline Audio track at playhead.
pub(super) fn add_audio_file_to_timeline_track(
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    path: String,
    file_name: String,
    duration_secs: f64,
    toast_title: &str,
    now: f64,
) {
    let was_empty = state.timeline_clips.is_empty();
    let ts = media_import::local_time_hms();
    if let Some((mid, _cid)) = state.add_recorded_voiceover(
        path.clone(),
        file_name,
        duration_secs,
        state.timeline_playhead_secs,
        ts,
    ) {
        if was_empty {
            let (vp_w, left_m) = ui_state.timeline_viewport_metrics();
            state.zoom_for_first_clip_in_empty_timeline(vp_w, left_m);
            ui_state.timeline_scroll_x = 0.0;
        }
        let peaks = audio::extract_audio_waveform_peaks(std::path::Path::new(&path));
        if !peaks.is_empty() {
            ui_state.media_waveforms.insert(mid, peaks);
        }
        super::sync_track_live_audio(state, ui_state);
        ui_state.reset_player_cache();
        ui_state.show_toast(format!("Added \"{toast_title}\" to track"), now);
    }
}

/// Renders CapCut 10.0 Panel 1 `Audio` left navigation tree (`Import`, `Yours`,
/// `Generate` + cyan `Seed Audio` badge, `Music`, `Sound effects`, `Copyright`).
pub(super) fn show_audio_left_tree(
    ui: &mut egui::Ui,
    tree_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
) {
    let mut tree_row_count: usize = 0;
    for g in AudioTreeGroup::ALL {
        tree_row_count += 1;
        if state.is_audio_group_expanded(g) {
            tree_row_count += g.children().len();
        }
    }
    let tree_content_h = 15.0 + (tree_row_count as f32) * 32.0 + 8.0;
    let tree_max_scroll = (tree_content_h - tree_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| tree_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            ui_state.audio_tree_scroll_y =
                (ui_state.audio_tree_scroll_y - dy).clamp(0.0, tree_max_scroll);
        }
    } else {
        ui_state.audio_tree_scroll_y = ui_state.audio_tree_scroll_y.clamp(0.0, tree_max_scroll);
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(tree_rect), |ui| {
        ui.set_clip_rect(tree_rect);
        let mut y = (tree_rect.min.y + 15.0 - ui_state.audio_tree_scroll_y).round();
        let row_x = (tree_rect.min.x + 8.0).round();
        let row_w = (tree_rect.width() - 16.0).max(40.0);

        for group in AudioTreeGroup::ALL {
            let expanded = state.is_audio_group_expanded(group);
            let group_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
            let hit = group_rect.intersect(tree_rect);
            let resp = if hit.is_positive() {
                ui.interact(
                    hit,
                    egui::Id::NULL.with(("ed_aud_grp", group as usize)),
                    Sense::click(),
                )
            } else {
                ui.interact(
                    Rect::NOTHING,
                    egui::Id::NULL.with(("ed_aud_grp", group as usize)),
                    Sense::hover(),
                )
            };
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                state.click_audio_group(group);
            }
            let group_bg = if resp.hovered() {
                Color32::from_rgb(0x45, 0x45, 0x48)
            } else {
                rgb(EditorPalette::TREE_GROUP_BG)
            };
            ui.painter()
                .rect_filled(group_rect, CornerRadius::same(4), group_bg);
            let is_group_active = state.is_audio_group_active(group);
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

            // Cyan `Seed Audio` badge anchored at top-right of `Generate` (`f_003.png`, `f_020.png`).
            if let Some(badge_txt) = group.badge_text() {
                let badge = Rect::from_min_size(
                    Pos2::new(
                        (group_rect.max.x - 45.0).round(),
                        (group_rect.min.y - 6.0).round(),
                    ),
                    Vec2::new(45.0, 11.0),
                );
                let badge_bg = Color32::from_rgb(0x00, 0xD6, 0xE2);
                ui.painter().rect_filled(badge, CornerRadius::same(3), badge_bg);
                ui.painter().text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    badge_txt,
                    FontId::new(7.5, FontFamily::Proportional),
                    Color32::from_rgb(0x0B, 0x18, 0x1A),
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
                            egui::Id::NULL.with(("ed_aud_child", child as usize)),
                            Sense::click(),
                        )
                    } else {
                        ui.interact(
                            Rect::NOTHING,
                            egui::Id::NULL.with(("ed_aud_child", child as usize)),
                            Sense::hover(),
                        )
                    };
                    let selected =
                        state.selected_audio_nav == AudioTreeSelection::GroupChild(group, child);
                    if cresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if cresp.clicked() {
                        state.select_audio_child(group, child);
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
                    let cmax_w = (child_rect.width() - 14.0).max(24.0);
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
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(child_rect.min.x + 8.0, child_rect.center().y.round()),
                        &cdisp,
                        11.0,
                        cweight,
                        cfg,
                        cbg,
                    );
                    y += 32.0;
                }
            }
        }

        if tree_max_scroll > 0.0 {
            let track_h = (tree_rect.height() - 16.0).max(20.0);
            let thumb_h = (track_h * (tree_rect.height() / tree_content_h)).max(20.0);
            let ratio = ui_state.audio_tree_scroll_y / tree_max_scroll;
            let ty = tree_rect.min.y + 8.0 + (track_h - thumb_h) * ratio;
            let sb = Rect::from_min_size(Pos2::new(tree_rect.max.x - 4.0, ty), Vec2::new(2.5, thumb_h));
            ui.painter()
                .rect_filled(sb, CornerRadius::same(2), Color32::from_rgb(0x4C, 0x4C, 0x52));
        }
    });
}

/// Renders the active Panel 1 `Audio` view corresponding to `state.selected_audio_nav`.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_audio_panel_content(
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
    match state.selected_audio_nav {
        AudioTreeSelection::Import => {
            show_audio_import_panel(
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
        AudioTreeSelection::GroupChild(AudioTreeGroup::Yours, AudioTreeChild::BrandMusic) => {
            show_audio_brand_music_panel(
                ui,
                content_rect,
                state,
                ui_state,
                cleartype_text,
                panel_bg,
                now,
            );
        }
        AudioTreeSelection::Copyright => {
            cleartype_text.paint_center_w(
                ui,
                content_rect.center(),
                "Audio · Copyright",
                12.5,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_SECONDARY),
                panel_bg,
            );
        }
        AudioTreeSelection::GroupChild(group, child) => {
            let lbl = format!("{} · {}", group.label(), child.label());
            cleartype_text.paint_center_w(
                ui,
                content_rect.center(),
                &lbl,
                12.5,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_SECONDARY),
                panel_bg,
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn show_audio_import_panel(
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
    let st_id = audio_library_ui_state_id();
    let mut ast = ui
        .ctx()
        .data(|d| d.get_temp::<AudioLibraryUiState>(st_id))
        .unwrap_or_default();

    let pad_x = 12.0;
    let left_x = (content_rect.min.x + pad_x).round();
    let right_x = (content_rect.max.x - pad_x).round();
    let card_w = (right_x - left_x).max(120.0);
    let top_y = (content_rect.min.y + 12.0).round();

    // Extract audio hero card (`f_005.png`).
    let card_r = Rect::from_min_size(Pos2::new(left_x, top_y), Vec2::new(card_w, 86.0));
    let card_bg = Color32::from_rgb(0x2B, 0x2B, 0x2F);
    ui.painter().rect_filled(card_r, CornerRadius::same(8), card_bg);

    let title_pos = Pos2::new(card_r.min.x + 14.0, card_r.min.y + 26.0);
    let title_w = cleartype_text.measure_width(
        ui,
        "Extract audio",
        13.0,
        CtWeight::SemiBold,
        Color32::WHITE,
        card_bg,
    );
    cleartype_text.paint_left_center_w(
        ui,
        title_pos,
        "Extract audio",
        13.0,
        CtWeight::SemiBold,
        Color32::WHITE,
        card_bg,
    );
    ui.painter().image(
        editor_icons.proj_vip_diamond.id(),
        Rect::from_min_size(
            Pos2::new((title_pos.x + title_w + 5.0).round(), (title_pos.y - 6.0).round()),
            Vec2::splat(12.0),
        ),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(card_r.min.x + 14.0, card_r.min.y + 48.0),
        "Extract audio from video",
        10.5,
        CtWeight::Regular,
        Color32::from_rgb(0x9C, 0x9C, 0xA6),
        card_bg,
    );

    let imp_r = Rect::from_min_size(
        Pos2::new((card_r.max.x - 80.0).round(), (card_r.center().y - 14.0).round()),
        Vec2::new(66.0, 28.0),
    );
    let imp_resp = ui.interact(imp_r, egui::Id::NULL.with("ed_aud_extract_import_btn"), Sense::click());
    if imp_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let imp_bg = if imp_resp.hovered() {
        Color32::from_rgb(0x4A, 0x4A, 0x52)
    } else {
        Color32::from_rgb(0x3B, 0x3B, 0x40)
    };
    ui.painter().rect_filled(imp_r, CornerRadius::same(6), imp_bg);
    cleartype_text.paint_center_w(
        ui,
        imp_r.center(),
        "Import",
        11.5,
        CtWeight::Medium,
        Color32::WHITE,
        imp_bg,
    );
    if imp_resp.clicked() {
        let tx = ui_state.media_import_sender();
        let existing_keys = state.imported_media_path_keys();
        media_import::open_media_file_dialog_async(tx, ui.ctx().clone(), existing_keys);
    }

    // List locally imported audio assets below card for 1-click insertion onto Audio Track.
    let audio_assets: Vec<_> = state
        .imported_media
        .iter()
        .filter(|m| m.kind == MediaAssetKind::Audio)
        .cloned()
        .collect();
    if !audio_assets.is_empty() {
        let list_r = Rect::from_min_max(
            Pos2::new(left_x, card_r.max.y + 14.0),
            Pos2::new(right_x, (content_rect.max.y - 6.0).max(card_r.max.y + 60.0)),
        );
        let row_pitch = 48.0_f32;
        let total_h = 22.0 + (audio_assets.len() as f32) * row_pitch;
        update_grid_scroll(ui, list_r, total_h, &mut ast.import_scroll_y);

        let mut add_item: Option<(String, String, f64)> = None;
        ui.scope_builder(egui::UiBuilder::new().max_rect(list_r), |ui| {
            ui.set_clip_rect(list_r);
            let mut ry = (list_r.min.y - ast.import_scroll_y).round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(left_x, ry + 8.0),
                "Imported audio",
                11.0,
                CtWeight::SemiBold,
                Color32::from_rgb(0xD8, 0xD8, 0xE0),
                panel_bg,
            );
            ry += 22.0;

            for (idx, item) in audio_assets.iter().enumerate() {
                let rr = Rect::from_min_size(Pos2::new(left_x, ry), Vec2::new(card_w, 42.0));
                let add_r = Rect::from_min_size(
                    Pos2::new((rr.max.x - 28.0).round(), (rr.center().y - 10.0).round()),
                    Vec2::splat(20.0),
                );
                let row_resp = ui.interact(
                    rr.intersect(list_r),
                    egui::Id::NULL.with(("ed_aud_imp_row", idx)),
                    Sense::click(),
                );
                let add_resp = ui.interact(
                    add_r.intersect(list_r),
                    egui::Id::NULL.with(("ed_aud_imp_add", idx)),
                    Sense::click(),
                );
                let hovered = row_resp.hovered() || add_resp.hovered();
                if hovered {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let rbg = if hovered {
                    Color32::from_rgb(0x30, 0x30, 0x35)
                } else {
                    Color32::from_rgb(0x25, 0x25, 0x29)
                };
                ui.painter().rect_filled(rr, CornerRadius::same(6), rbg);

                let icon_r = Rect::from_min_size(
                    Pos2::new(rr.min.x + 8.0, rr.min.y + 7.0),
                    Vec2::splat(28.0),
                );
                ui.painter()
                    .rect_filled(icon_r, CornerRadius::same(5), Color32::from_rgb(0x38, 0x3C, 0x46));
                ui.painter().text(
                    icon_r.center(),
                    Align2::CENTER_CENTER,
                    "♪",
                    FontId::new(14.0, FontFamily::Proportional),
                    rgb(EditorPalette::BRAND_CYAN),
                );

                let max_name_w = (rr.width() - 82.0).max(40.0);
                let name_disp = fit_label_ellipsis(
                    ui,
                    cleartype_text,
                    &item.file_name,
                    11.0,
                    CtWeight::Medium,
                    Color32::WHITE,
                    rbg,
                    max_name_w,
                );
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(icon_r.max.x + 10.0, rr.min.y + 14.0),
                    &name_disp,
                    11.0,
                    CtWeight::Medium,
                    Color32::WHITE,
                    rbg,
                );
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(icon_r.max.x + 10.0, rr.min.y + 29.0),
                    &item.format_card_duration(),
                    9.5,
                    CtWeight::Regular,
                    Color32::from_rgb(0x8E, 0x8E, 0x98),
                    rbg,
                );

                let bcol = if add_resp.hovered() {
                    rgb(EditorPalette::BRAND_CYAN_HOVER)
                } else {
                    rgb(EditorPalette::BRAND_CYAN)
                };
                ui.painter().circle_filled(add_r.center(), 9.0, bcol);
                ui.painter()
                    .image(editor_icons.media_card_add.id(), add_r, uv, Color32::WHITE);

                if add_resp.clicked() || row_resp.double_clicked() {
                    add_item = Some((
                        item.path.clone(),
                        item.file_name.clone(),
                        item.duration_secs.max(1.0),
                    ));
                }
                ry += row_pitch;
            }
        });

        if let Some((path, name, dur)) = add_item {
            add_audio_file_to_timeline_track(state, ui_state, path, name.clone(), dur, &name, now);
        }
    }

    ui.ctx().data_mut(|d| d.insert_temp(st_id, ast));
}

fn show_audio_brand_music_panel(
    ui: &mut egui::Ui,
    content_rect: Rect,
    state: &EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    now: f64,
) {
    let st_id = audio_library_ui_state_id();
    let mut ast = ui
        .ctx()
        .data(|d| d.get_temp::<AudioLibraryUiState>(st_id))
        .unwrap_or_default();

    let left_x = (content_rect.min.x + 13.0).round();
    let right_x = (content_rect.max.x - 14.0).round();
    let top_y = (content_rect.min.y + 10.0).round();

    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(left_x, top_y + 10.0),
        &state.brand_space_name,
        11.5,
        CtWeight::Regular,
        Color32::from_rgb(0xE0, 0xE0, 0xE8),
        panel_bg,
    );

    let gear_r = Rect::from_min_size(Pos2::new((right_x - 20.0).round(), top_y), Vec2::splat(20.0));
    let div_x = (gear_r.min.x - 8.0).round();
    let ref_r = Rect::from_min_size(Pos2::new((div_x - 26.0).round(), top_y), Vec2::splat(20.0));
    let ref_resp = ui.interact(ref_r, egui::Id::NULL.with("ed_aud_brand_refresh_btn"), Sense::click());
    let gear_resp = ui.interact(gear_r, egui::Id::NULL.with("ed_aud_brand_gear_btn"), Sense::click());
    if ref_resp.hovered() || gear_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    paint_refresh_circle_glyph(
        ui.painter(),
        ref_r.center(),
        if ref_resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(0xBC, 0xBC, 0xC6)
        },
    );
    ui.painter().line_segment(
        [Pos2::new(div_x, top_y + 4.0), Pos2::new(div_x, top_y + 16.0)],
        Stroke::new(1.0, Color32::from_rgb(0x40, 0x40, 0x46)),
    );
    paint_brand_hex_settings_glyph(
        ui.painter(),
        gear_r.center(),
        if gear_resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(0xBC, 0xBC, 0xC6)
        },
    );
    if ref_resp.clicked() {
        ast.brand_music_refresh_count += 1;
        ui_state.show_toast("Brand music synced", now);
    }
    if gear_resp.clicked() {
        ast.no_access_modal_open = true;
    }

    // Empty state wallet/brand folder icon + message (`f_018.png`).
    let cx = content_rect.center().x.round();
    let cy = (content_rect.center().y + 4.0).round();
    let icon_col = Color32::from_rgb(0x5C, 0x5C, 0x64);
    let st = Stroke::new(1.5, icon_col);
    let folder = Rect::from_center_size(Pos2::new(cx, cy - 22.0), Vec2::new(28.0, 20.0));
    ui.painter()
        .rect_stroke(folder, CornerRadius::same(4), st, StrokeKind::Inside);
    ui.painter().line_segment(
        [
            Pos2::new(folder.min.x + 3.0, folder.min.y - 3.5),
            Pos2::new(folder.center().x + 2.0, folder.min.y - 3.5),
        ],
        st,
    );
    ui.painter().circle_stroke(Pos2::new(folder.max.x - 7.0, folder.center().y), 2.5, st);

    let msg_col = Color32::from_rgb(0x78, 0x78, 0x82);
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(cx, cy + 6.0),
        "Your brand assets will appear here. Upload media in Brand",
        10.5,
        CtWeight::Regular,
        msg_col,
        panel_bg,
    );
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(cx, cy + 21.0),
        "kit.",
        10.5,
        CtWeight::Regular,
        msg_col,
        panel_bg,
    );

    if ast.no_access_modal_open {
        paint_brand_kit_no_access_modal(ui.ctx(), &mut ast.no_access_modal_open, cleartype_text);
    }

    ui.ctx().data_mut(|d| d.insert_temp(st_id, ast));
}
