//! CapCut 10.0 Panel 1 `AI avatar` tab (`MediaMainTab::AiAvatar`):
//! Left tool selector (`Avatar library`, `Photo to avatar`, `Video to avatar`,
//! `Fashion model`, `Video translator`, `AI dialogue scene`) and right view dispatcher.

use capcut_core::editor::{AiAvatarTreeItem, EditorPalette};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense, Vec2,
};
use timeline::{CustomAiAvatarSource, EditorWorkspaceState};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::media_import;
use super::text_yours_ui::fit_label_ellipsis;
use super::{EditorIconTextures, EditorUiState};

/// Persistent ephemeral UI state for CapCut 10.0 Panel 1 `AI avatar` Pro studio views.
#[derive(Clone)]
pub(super) struct AiAvatarPanelUiState {
    pub photo_avatar_name: String,
    pub photo_path: String,
    pub photo_sing_mode: bool,
    pub video_avatar_name: String,
    pub video_path: String,
    pub video_consent_checked: bool,
}

impl Default for AiAvatarPanelUiState {
    fn default() -> Self {
        Self {
            photo_avatar_name: "Photo Avatar".to_owned(),
            photo_path: "C:/Media/portrait.png".to_owned(),
            photo_sing_mode: false,
            video_avatar_name: "Video Avatar".to_owned(),
            video_path: "C:/Media/calibration_10s.mp4".to_owned(),
            video_consent_checked: true,
        }
    }
}

/// Temp storage ID for `AiAvatarPanelUiState`.
pub(super) fn ai_avatar_panel_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_ai_avatar_panel_ui_state")
}

/// Renders CapCut 10.0 Panel 1 `AI avatar` left navigation column (`vid_722`).
#[allow(clippy::too_many_arguments)]
pub(super) fn show_ai_avatar_left_tree(
    ui: &mut egui::Ui,
    tree_rect: Rect,
    state: &mut EditorWorkspaceState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
) {
    ui.scope_builder(egui::UiBuilder::new().max_rect(tree_rect), |ui| {
        ui.set_clip_rect(tree_rect);
        let mut y = (tree_rect.min.y + 15.0).round();
        let row_x = (tree_rect.min.x + 8.0).round();
        let row_w = (tree_rect.width() - 16.0).max(40.0);

        for &item in AiAvatarTreeItem::ALL.iter() {
            let row_r = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 28.0));
            let hit = row_r.intersect(tree_rect);
            let resp = if hit.is_positive() {
                ui.interact(
                    hit,
                    egui::Id::NULL.with(("ed_ai_av_tree", item as usize)),
                    Sense::click(),
                )
            } else {
                ui.interact(
                    Rect::NOTHING,
                    egui::Id::NULL.with(("ed_ai_av_tree", item as usize)),
                    Sense::hover(),
                )
            };
            let selected = state.selected_ai_avatar_tool == item;
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                state.selected_ai_avatar_tool = item;
            }

            let bg = if selected {
                if resp.hovered() {
                    Color32::from_rgb(0x45, 0x45, 0x48)
                } else {
                    rgb(EditorPalette::TREE_ACTIVE_BG)
                }
            } else if resp.hovered() {
                Color32::from_rgb(0x34, 0x34, 0x39)
            } else {
                Color32::from_rgb(0x27, 0x27, 0x2B)
            };
            ui.painter().rect_filled(row_r, CornerRadius::same(6), bg);

            let fg = if selected {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                rgb(EditorPalette::TEXT_PRIMARY)
            };
            let weight = if selected {
                CtWeight::Medium
            } else {
                CtWeight::Regular
            };
            let max_lbl_w = (row_r.width() - if item.is_pro() { 24.0 } else { 14.0 }).max(24.0);
            let disp = fit_label_ellipsis(
                ui,
                cleartype_text,
                item.label(),
                11.0,
                weight,
                fg,
                bg,
                max_lbl_w,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(row_r.min.x + 8.0, row_r.center().y.round()),
                &disp,
                11.0,
                weight,
                fg,
                bg,
            );
            if disp != item.label() {
                resp.on_hover_text(item.label());
            }

            if item.is_pro() {
                let badge_r = Rect::from_min_size(
                    Pos2::new((row_r.max.x - 13.0).round(), (row_r.min.y + 2.0).round()),
                    Vec2::splat(11.0),
                );
                ui.painter()
                    .image(editor_icons.proj_vip_diamond.id(), badge_r, uv, Color32::WHITE);
            }

            y += 34.0;
        }
        let _ = panel_bg;
    });
}

/// Top-level content dispatcher for CapCut 10.0 Panel 1 `AI avatar` tab.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_ai_avatar_panel_content(
    ui: &mut egui::Ui,
    content_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    now: f64,
) {
    match state.selected_ai_avatar_tool {
        AiAvatarTreeItem::AvatarLibrary => {
            super::text_ai_avatar_ui::show_caption_ai_avatar_tab(
                ui,
                content_rect,
                state,
                ui_state,
                cleartype_text,
                panel_bg,
                now,
            );
        }
        tool => {
            let st_id = ai_avatar_panel_ui_state_id();
            let mut av_panel = ui
                .ctx()
                .data(|d| d.get_temp::<AiAvatarPanelUiState>(st_id))
                .unwrap_or_default();
            let body = content_rect.shrink2(Vec2::new(14.0, 12.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
                ui.set_clip_rect(content_rect);
                match tool {
                    AiAvatarTreeItem::PhotoToAvatar => show_photo_to_avatar_view(
                        ui,
                        body,
                        state,
                        ui_state,
                        &mut av_panel,
                        cleartype_text,
                        panel_bg,
                        now,
                    ),
                    AiAvatarTreeItem::VideoToAvatar => show_video_to_avatar_view(
                        ui,
                        body,
                        state,
                        ui_state,
                        &mut av_panel,
                        cleartype_text,
                        panel_bg,
                        now,
                    ),
                    _ => {
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(body.min.x, body.min.y + 12.0),
                            tool.label(),
                            12.5,
                            CtWeight::SemiBold,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            panel_bg,
                        );
                    }
                }
            });
            ui.ctx().data_mut(|d| d.insert_temp(st_id, av_panel));
        }
    }
}

fn paint_input_box(
    ui: &mut egui::Ui,
    rect: Rect,
    text: &mut String,
    salt: &'static str,
) {
    let bg = Color32::from_rgb(0x23, 0x23, 0x27);
    ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
    ui.put(
        rect.shrink2(Vec2::new(8.0, 4.0)),
        egui::TextEdit::singleline(text)
            .font(FontId::new(11.0, FontFamily::Proportional))
            .text_color(Color32::WHITE)
            .frame(egui::Frame::NONE)
            .id_salt(salt),
    );
}

#[allow(clippy::too_many_arguments)]
fn show_photo_to_avatar_view(
    ui: &mut egui::Ui,
    body: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    av_panel: &mut AiAvatarPanelUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    now: f64,
) {
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(body.min.x, body.min.y + 12.0),
        "Photo to avatar",
        12.5,
        CtWeight::SemiBold,
        rgb(EditorPalette::TEXT_PRIMARY),
        panel_bg,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(body.min.x, body.min.y + 32.0),
        "Make your photo talk or sing.",
        10.5,
        CtWeight::Regular,
        rgb(EditorPalette::TEXT_MUTED),
        panel_bg,
    );

    let name_r = Rect::from_min_size(Pos2::new(body.min.x, body.min.y + 52.0), Vec2::new(body.width(), 28.0));
    paint_input_box(ui, name_r, &mut av_panel.photo_avatar_name, "ed_av_photo_name");

    let path_r = Rect::from_min_size(Pos2::new(body.min.x, name_r.max.y + 10.0), Vec2::new(body.width(), 28.0));
    paint_input_box(ui, path_r, &mut av_panel.photo_path, "ed_av_photo_path");

    // Talk vs Sing toggle pills
    let pill_y = path_r.max.y + 12.0;
    let half_w = ((body.width() - 8.0) * 0.5).max(60.0);
    for (idx, (lbl, is_sing)) in [("Talking photo", false), ("Singing photo", true)]
        .into_iter()
        .enumerate()
    {
        let pr = Rect::from_min_size(
            Pos2::new(body.min.x + (idx as f32) * (half_w + 8.0), pill_y),
            Vec2::new(half_w, 26.0),
        );
        let resp = ui.interact(pr, egui::Id::NULL.with(("ed_av_photo_mode", idx)), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let active = av_panel.photo_sing_mode == is_sing;
        let bg = if active {
            rgb(EditorPalette::TREE_ACTIVE_BG)
        } else {
            Color32::from_rgb(0x28, 0x28, 0x2D)
        };
        ui.painter().rect_filled(pr, CornerRadius::same(6), bg);
        cleartype_text.paint_center_w(
            ui,
            pr.center(),
            lbl,
            10.5,
            if active { CtWeight::Medium } else { CtWeight::Regular },
            if active {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                rgb(EditorPalette::TEXT_PRIMARY)
            },
            bg,
        );
        if resp.clicked() {
            av_panel.photo_sing_mode = is_sing;
        }
    }

    let cta_r = Rect::from_min_size(
        Pos2::new(body.min.x, (body.max.y - 32.0).max(pill_y + 38.0)),
        Vec2::new(body.width(), 30.0),
    );
    let cta_resp = ui.interact(cta_r, egui::Id::NULL.with("ed_av_photo_create_cta"), Sense::click());
    if cta_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let cyan = if cta_resp.hovered() {
        rgb(EditorPalette::BRAND_CYAN_HOVER)
    } else {
        rgb(EditorPalette::BRAND_CYAN)
    };
    ui.painter().rect_filled(cta_r, CornerRadius::same(6), cyan);
    cleartype_text.paint_center_w(
        ui,
        cta_r.center(),
        "Create photo avatar",
        11.0,
        CtWeight::Medium,
        Color32::from_rgb(0x0B, 0x16, 0x18),
        cyan,
    );
    if cta_resp.clicked() {
        let name = av_panel.photo_avatar_name.clone();
        let path = av_panel.photo_path.clone();
        let created_id = state.add_custom_ai_avatar(
            name,
            CustomAiAvatarSource::Photo,
            path,
            media_import::local_time_hms(),
        );
        ui_state.show_toast(
            format!(
                "Created {} ({})",
                created_id,
                if av_panel.photo_sing_mode { "Singing" } else { "Talking" }
            ),
            now,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn show_video_to_avatar_view(
    ui: &mut egui::Ui,
    body: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    av_panel: &mut AiAvatarPanelUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    now: f64,
) {
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(body.min.x, body.min.y + 12.0),
        "Video to avatar",
        12.5,
        CtWeight::SemiBold,
        rgb(EditorPalette::TEXT_PRIMARY),
        panel_bg,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(body.min.x, body.min.y + 32.0),
        "Create your AI avatar with a 10s video.",
        10.5,
        CtWeight::Regular,
        rgb(EditorPalette::TEXT_MUTED),
        panel_bg,
    );

    let name_r = Rect::from_min_size(Pos2::new(body.min.x, body.min.y + 52.0), Vec2::new(body.width(), 28.0));
    paint_input_box(ui, name_r, &mut av_panel.video_avatar_name, "ed_av_vid_name");

    let path_r = Rect::from_min_size(Pos2::new(body.min.x, name_r.max.y + 10.0), Vec2::new(body.width(), 28.0));
    paint_input_box(ui, path_r, &mut av_panel.video_path, "ed_av_vid_path");

    let cons_r = Rect::from_min_size(Pos2::new(body.min.x, path_r.max.y + 12.0), Vec2::new(body.width(), 22.0));
    let cresp = ui.interact(cons_r, egui::Id::NULL.with("ed_av_vid_consent"), Sense::click());
    if cresp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if cresp.clicked() {
        av_panel.video_consent_checked = !av_panel.video_consent_checked;
    }
    let chk_r = Rect::from_min_size(Pos2::new(cons_r.min.x, cons_r.center().y - 7.0), Vec2::splat(14.0));
    let chk_bg = if av_panel.video_consent_checked {
        rgb(EditorPalette::BRAND_CYAN)
    } else {
        Color32::from_rgb(0x2A, 0x2A, 0x30)
    };
    ui.painter().rect_filled(chk_r, CornerRadius::same(3), chk_bg);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(chk_r.max.x + 8.0, cons_r.center().y.round()),
        "Authorize likeness calibration (10s clip)",
        10.5,
        CtWeight::Regular,
        rgb(EditorPalette::TEXT_PRIMARY),
        panel_bg,
    );

    let cta_r = Rect::from_min_size(
        Pos2::new(body.min.x, (body.max.y - 32.0).max(cons_r.max.y + 16.0)),
        Vec2::new(body.width(), 30.0),
    );
    let cta_resp = ui.interact(cta_r, egui::Id::NULL.with("ed_av_vid_create_cta"), Sense::click());
    if cta_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let cyan = if cta_resp.hovered() {
        rgb(EditorPalette::BRAND_CYAN_HOVER)
    } else {
        rgb(EditorPalette::BRAND_CYAN)
    };
    ui.painter().rect_filled(cta_r, CornerRadius::same(6), cyan);
    cleartype_text.paint_center_w(
        ui,
        cta_r.center(),
        "Create video avatar",
        11.0,
        CtWeight::Medium,
        Color32::from_rgb(0x0B, 0x16, 0x18),
        cyan,
    );
    if cta_resp.clicked() && av_panel.video_consent_checked {
        state.ai_avatar_notice_accepted = true;
        let created_id = state.add_custom_ai_avatar(
            av_panel.video_avatar_name.clone(),
            CustomAiAvatarSource::Video,
            av_panel.video_path.clone(),
            media_import::local_time_hms(),
        );
        ui_state.show_toast(format!("Created video avatar {created_id}"), now);
    }
}
