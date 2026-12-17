//! CapCut 10.0 `Text > Tracking` Inspector tab (`text_tracking_ui.rs`).
//!
//! Renders the `[✓] Tracking [◆]` header toggle, `None` (`⊘`) and `Motion tracking` (`[🚶]`)
//! selector cards, directional controls (`Forward`, `Backward`, `Both`), and target-lock runner.

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use timeline::{EditorWorkspaceState, TextTrackingMode};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::text_effects_ui::paint_pro_diamond;

/// Renders CapCut 10.0 `Text > Tracking` tab body inside `body_rect`.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_caption_tracking_tab(
    ui: &mut egui::Ui,
    body_rect: Rect,
    state: &mut EditorWorkspaceState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
) {
    let pad_x = 14.0;
    let left_x = (body_rect.min.x + pad_x).round();

    let mut cur_style = state
        .selected_text_clip()
        .map(|c| c.effective_style(&state.caption_style).clone())
        .unwrap_or_else(::timeline::CaptionClip::default_text_style);
    let mut style_changed = false;

    // 1. `[✓] Tracking [◆]` header row matching `media_1797477531175_e6c6db03.png`.
    let header_y = (body_rect.min.y + 18.0).round();
    let chk_r = Rect::from_min_size(Pos2::new(left_x, header_y), Vec2::splat(14.0));
    let chk_hit = Rect::from_min_size(Pos2::new(left_x, header_y - 4.0), Vec2::new(82.0, 22.0));
    let chk_resp = ui.interact(
        chk_hit,
        egui::Id::NULL.with("ed_cap_tracking_enable_chk"),
        Sense::click(),
    );
    if chk_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    paint_cyan_checkbox(ui.painter(), chk_r, cur_style.tracking_enabled, chk_resp.hovered());
    let title_col = if cur_style.tracking_enabled {
        Color32::from_rgb(0xEC, 0xEC, 0xF2)
    } else {
        Color32::from_rgb(0x88, 0x88, 0x92)
    };
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((chk_r.max.x + 8.0).round(), chk_r.center().y.round()),
        "Tracking",
        11.5,
        CtWeight::Medium,
        title_col,
        panel_bg,
    );
    // Pro diamond + tiny checkmark overlay next to `"Tracking"`.
    let pro_c = Pos2::new((chk_r.max.x + 70.0).round(), chk_r.center().y);
    paint_pro_diamond(ui.painter(), pro_c);
    ui.painter().line_segment(
        [pro_c + Vec2::new(3.0, 1.5), pro_c + Vec2::new(4.3, 2.9)],
        Stroke::new(1.1, Color32::WHITE),
    );
    ui.painter().line_segment(
        [pro_c + Vec2::new(4.3, 2.9), pro_c + Vec2::new(6.8, -0.2)],
        Stroke::new(1.1, Color32::WHITE),
    );
    if chk_resp.clicked() {
        cur_style.tracking_enabled = !cur_style.tracking_enabled;
        style_changed = true;
    }

    // 2. Two `66x66` mode selector cards: `None` (`⊘`) & `Motion tracking` (`[🚶]`).
    let cards_y = (chk_r.max.y + 18.0).round();
    let card_sz = 66.0;
    let card_gap = 14.0;
    let none_r = Rect::from_min_size(Pos2::new(left_x, cards_y), Vec2::splat(card_sz));
    let motion_r = Rect::from_min_size(
        Pos2::new((left_x + card_sz + card_gap).round(), cards_y),
        Vec2::splat(card_sz),
    );

    let none_resp = ui.interact(
        none_r,
        egui::Id::NULL.with("ed_cap_tracking_card_none"),
        Sense::click(),
    );
    let motion_resp = ui.interact(
        motion_r,
        egui::Id::NULL.with("ed_cap_tracking_card_motion"),
        Sense::click(),
    );
    if none_resp.hovered() || motion_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let is_none = cur_style.tracking_mode == TextTrackingMode::None;
    let is_motion = cur_style.tracking_mode == TextTrackingMode::MotionTracking;

    paint_tracking_mode_card(ui.painter(), none_r, is_none, none_resp.hovered());
    paint_none_slash_glyph(ui.painter(), none_r.center(), is_none);
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(none_r.center().x.round(), (none_r.max.y + 12.0).round()),
        "None",
        10.5,
        CtWeight::Regular,
        if is_none {
            Color32::from_rgb(0xE8, 0xE8, 0xEE)
        } else {
            Color32::from_rgb(0x9C, 0x9C, 0xA6)
        },
        panel_bg,
    );

    paint_tracking_mode_card(ui.painter(), motion_r, is_motion, motion_resp.hovered());
    paint_motion_tracking_reticle_icon(ui.painter(), motion_r.center(), is_motion);
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(motion_r.center().x.round(), (motion_r.max.y + 12.0).round()),
        "Motion tracking",
        10.5,
        CtWeight::Regular,
        if is_motion {
            Color32::from_rgb(0xE8, 0xE8, 0xEE)
        } else {
            Color32::from_rgb(0x9C, 0x9C, 0xA6)
        },
        panel_bg,
    );

    if none_resp.clicked() {
        cur_style.set_motion_tracking_mode(TextTrackingMode::None);
        style_changed = true;
    } else if motion_resp.clicked() {
        cur_style.set_motion_tracking_mode(TextTrackingMode::MotionTracking);
        style_changed = true;
    }

    if style_changed && let Some(clip) = state.selected_text_clip_mut() {
        clip.text_style = Some(cur_style);
    }
}

pub(super) fn paint_cyan_checkbox(
    painter: &egui::Painter,
    rect: Rect,
    checked: bool,
    hovered: bool,
) {
    if checked {
        let fill = if hovered {
            rgb(EditorPalette::BRAND_CYAN_HOVER)
        } else {
            rgb(EditorPalette::BRAND_CYAN)
        };
        painter.rect_filled(rect, CornerRadius::same(4), fill);
        let c = rect.center();
        let st = Stroke::new(1.8, Color32::from_rgb(0x10, 0x12, 0x14));
        painter.line_segment([c + Vec2::new(-3.5, 0.2), c + Vec2::new(-0.8, 3.0)], st);
        painter.line_segment([c + Vec2::new(-0.8, 3.0), c + Vec2::new(4.0, -2.6)], st);
    } else {
        let bg = if hovered {
            Color32::from_rgb(0x36, 0x36, 0x3B)
        } else {
            Color32::from_rgb(0x28, 0x28, 0x2C)
        };
        painter.rect(
            rect,
            CornerRadius::same(4),
            bg,
            Stroke::new(1.0, Color32::from_rgb(0x5A, 0x5A, 0x62)),
            StrokeKind::Inside,
        );
    }
}

fn paint_tracking_mode_card(painter: &egui::Painter, cr: Rect, selected: bool, hovered: bool) {
    let bg = if hovered {
        Color32::from_rgb(0x3D, 0x3D, 0x42)
    } else {
        Color32::from_rgb(0x34, 0x34, 0x38)
    };
    let border = if selected {
        Stroke::new(2.0, rgb(EditorPalette::BRAND_CYAN))
    } else if hovered {
        Stroke::new(1.0, Color32::from_rgb(0x64, 0x64, 0x6E))
    } else {
        Stroke::new(1.0, Color32::from_rgb(0x3C, 0x3C, 0x40))
    };
    painter.rect(cr, CornerRadius::same(9), bg, border, StrokeKind::Inside);
}

fn paint_none_slash_glyph(painter: &egui::Painter, c: Pos2, selected: bool) {
    let col = if selected {
        Color32::from_rgb(0xDA, 0xDA, 0xE2)
    } else {
        Color32::from_rgb(0x98, 0x98, 0xA0)
    };
    let r = 12.5;
    painter.circle_stroke(c, r, Stroke::new(1.6, col));
    let d = r * 0.68;
    painter.line_segment(
        [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
        Stroke::new(1.6, col),
    );
}

/// Bespoke `[ 🚶 ]` Motion tracking reticle + walking person silhouette matching `e6c6db03.png`.
pub(super) fn paint_motion_tracking_reticle_icon(
    painter: &egui::Painter,
    c: Pos2,
    highlighted: bool,
) {
    let col = if highlighted {
        Color32::WHITE
    } else {
        Color32::from_rgb(0xEA, 0xEA, 0xF0)
    };
    let br = 14.0;
    let arm = 5.0;
    let b_st = Stroke::new(1.9, col);
    for (sx, sy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let corner = Pos2::new(c.x + sx * br, c.y + sy * br);
        painter.line_segment([corner, Pos2::new(corner.x - sx * arm, corner.y)], b_st);
        painter.line_segment([corner, Pos2::new(corner.x, corner.y - sy * arm)], b_st);
    }

    // Crisp walking person silhouette inside reticle.
    painter.circle_filled(Pos2::new(c.x + 1.0, c.y - 6.8), 2.3, col);
    let body_st = Stroke::new(2.2, col);
    let limb_st = Stroke::new(1.9, col);
    let neck = Pos2::new(c.x + 0.5, c.y - 3.6);
    let hip = Pos2::new(c.x - 0.5, c.y + 2.6);
    painter.line_segment([neck, hip], body_st);
    // Swinging arms
    painter.line_segment([neck, Pos2::new(c.x - 4.2, c.y + 0.2)], limb_st);
    painter.line_segment([neck, Pos2::new(c.x + 4.8, c.y - 0.4)], limb_st);
    // Striding legs
    painter.line_segment([hip, Pos2::new(c.x - 4.4, c.y + 9.2)], limb_st);
    painter.line_segment([hip, Pos2::new(c.x + 4.2, c.y + 8.8)], limb_st);
}
