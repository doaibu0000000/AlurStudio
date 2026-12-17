//! CapCut 10.0 Panel 1 `AI avatar` tab (`MediaMainTab::AiAvatar`):
//! Left tool selector (`Avatar library`, `Photo to avatar`, `Video to avatar`,
//! `Fashion model`, `Video translator`, `AI dialogue scene`) and right view dispatcher.

use capcut_core::editor::{AiAvatarTreeItem, EditorPalette};
use eframe::egui::{self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Vec2};
use timeline::EditorWorkspaceState;

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::text_yours_ui::fit_label_ellipsis;
use super::{EditorIconTextures, EditorUiState};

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
            let body = content_rect.shrink2(Vec2::new(14.0, 12.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
                ui.set_clip_rect(content_rect);
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(body.min.x, body.min.y + 12.0),
                    tool.label(),
                    12.5,
                    CtWeight::SemiBold,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    panel_bg,
                );
            });
        }
    }
}
