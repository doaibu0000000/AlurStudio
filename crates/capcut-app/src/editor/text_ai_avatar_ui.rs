//! CapCut 10.0 `Text > AI avatars [◆]` Inspector tab (`text_ai_avatar_ui.rs`).
//!
//! Renders the 2-step wizard `(1) Choose avatar — (2) Add speech`, collapsible `AI avatar`
//! section with 21 category pills & wrap drawer, 3-column avatar cards, `My avatars > Create`,
//! `Frame` & `Background` sections, and live Player avatar composition.

use std::collections::HashSet;

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use timeline::{
    AI_AVATAR_CATEGORIES, AI_AVATAR_PRESETS, AiAvatarCategory, AiAvatarFrameMode,
    AiAvatarPresetSpec, EditorWorkspaceState, filter_ai_avatars_by_category, find_ai_avatar,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::text_effects_ui::{paint_download_badge, paint_drawer_chevron};
use super::EditorUiState;

/// Active step inside CapCut 10.0 `AI avatars` wizard (`ins_001.png`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum AiAvatarWizardStep {
    #[default]
    ChooseAvatar,
    AddSpeech,
}

/// Persistent ephemeral UI state for CapCut 10.0 `Text > AI avatars`.
#[derive(Clone)]
pub(super) struct TextAiAvatarUiState {
    pub step: AiAvatarWizardStep,
    pub ai_avatar_expanded: bool,
    pub active_category: AiAvatarCategory,
    pub category_scroll_x: f32,
    pub category_drawer_open: bool,
    pub grid_expanded: bool,
    pub frame_expanded: bool,
    pub downloaded_ids: HashSet<String>,
    pub grid_scroll_y: f32,
}

impl Default for TextAiAvatarUiState {
    fn default() -> Self {
        Self {
            step: AiAvatarWizardStep::ChooseAvatar,
            ai_avatar_expanded: true,
            active_category: AiAvatarCategory::Trending,
            category_scroll_x: 0.0,
            category_drawer_open: false,
            grid_expanded: false,
            frame_expanded: false,
            downloaded_ids: HashSet::new(),
            grid_scroll_y: 0.0,
        }
    }
}

/// Temp storage ID for `TextAiAvatarUiState` (exposed for deterministic UI tests).
pub(super) fn text_ai_avatar_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_cap_text_ai_avatar_ui_state")
}

/// Renders CapCut 10.0 `Text > AI avatars` tab body inside `body_rect`.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_caption_ai_avatar_tab(
    ui: &mut egui::Ui,
    body_rect: Rect,
    state: &mut EditorWorkspaceState,
    _ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    _now: f64,
) {
    let pad_x = 14.0;
    let left_x = (body_rect.min.x + pad_x).round();
    let right_x = (body_rect.max.x - pad_x).round();
    let inner_w = (right_x - left_x).max(160.0);

    let st_id = text_ai_avatar_ui_state_id();
    let mut av_st = ui
        .ctx()
        .data(|d| d.get_temp::<TextAiAvatarUiState>(st_id))
        .unwrap_or_default();

    // 1. Top 2-step wizard bar (`(1) Choose avatar  —  (2) Add speech`, `ins_001.png`).
    let step_y = (body_rect.min.y + 14.0).round();
    let s1_active = av_st.step == AiAvatarWizardStep::ChooseAvatar;
    let s2_active = av_st.step == AiAvatarWizardStep::AddSpeech;
    let cyan = rgb(EditorPalette::BRAND_CYAN);

    let s1_r = Rect::from_min_size(Pos2::new(left_x, step_y), Vec2::new(112.0, 20.0));
    let s1_resp = ui.interact(s1_r, egui::Id::NULL.with("ed_av_step1"), Sense::click());
    if s1_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    paint_step_badge(ui, cleartype_text, s1_r.min, "1", "Choose avatar", s1_active, panel_bg);
    if s1_resp.clicked() {
        av_st.step = AiAvatarWizardStep::ChooseAvatar;
    }

    let line_x0 = s1_r.max.x + 4.0;
    let line_x1 = line_x0 + 22.0;
    ui.painter().line_segment(
        [
            Pos2::new(line_x0, s1_r.center().y),
            Pos2::new(line_x1, s1_r.center().y),
        ],
        Stroke::new(1.0, Color32::from_rgb(0x45, 0x45, 0x4D)),
    );

    let s2_r = Rect::from_min_size(Pos2::new(line_x1 + 10.0, step_y), Vec2::new(98.0, 20.0));
    let s2_resp = ui.interact(s2_r, egui::Id::NULL.with("ed_av_step2"), Sense::click());
    if s2_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    paint_step_badge(ui, cleartype_text, s2_r.min, "2", "Add speech", s2_active, panel_bg);
    if s2_resp.clicked() {
        av_st.step = AiAvatarWizardStep::AddSpeech;
        av_st.category_drawer_open = false;
    }

    let sep_y = (step_y + 28.0).round();
    ui.painter().line_segment(
        [Pos2::new(left_x, sep_y), Pos2::new(right_x, sep_y)],
        Stroke::new(1.0, Color32::from_rgb(0x2C, 0x2C, 0x30)),
    );

    // Reserve fixed footer bar (`Next` / `Generate` CTA, `ins_001.png`).
    let footer_h = 40.0_f32;
    let footer_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x, (body_rect.max.y - footer_h).round()),
        body_rect.max,
    );

    let content_top = sep_y + 10.0;
    if av_st.step == AiAvatarWizardStep::ChooseAvatar {
        // Collapsible `AI avatar` section header (`ins_001.png`).
        let hdr_r = Rect::from_min_size(Pos2::new(left_x, content_top), Vec2::new(92.0, 20.0));
        let hdr_resp = ui.interact(hdr_r, egui::Id::NULL.with("ed_av_sec_hdr"), Sense::click());
        if hdr_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let lbl_col = if av_st.ai_avatar_expanded || hdr_resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(0xD2, 0xD2, 0xD8)
        };
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, hdr_r.center().y),
            "AI avatar",
            11.5,
            CtWeight::SemiBold,
            lbl_col,
            panel_bg,
        );
        let tw = cleartype_text.measure_width(ui, "AI avatar", 11.5, CtWeight::SemiBold, lbl_col, panel_bg);
        paint_drawer_chevron(
            ui.painter(),
            Pos2::new(left_x + tw + 10.0, hdr_r.center().y),
            av_st.ai_avatar_expanded,
            lbl_col,
        );
        if hdr_resp.clicked() {
            av_st.ai_avatar_expanded = !av_st.ai_avatar_expanded;
            av_st.category_drawer_open = false;
        }

        if av_st.ai_avatar_expanded {
            let row_y = (hdr_r.max.y + 8.0).round();
            let drw_btn_r = Rect::from_min_size(Pos2::new(right_x - 22.0, row_y), Vec2::new(22.0, 24.0));
            let drw_resp = ui.interact(
                drw_btn_r,
                egui::Id::NULL.with("ed_av_cat_drawer_btn"),
                Sense::click(),
            );
            if drw_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let drw_bg = if av_st.category_drawer_open {
                Color32::from_rgb(0x44, 0x44, 0x49)
            } else if drw_resp.hovered() {
                Color32::from_rgb(0x34, 0x34, 0x38)
            } else {
                Color32::from_rgb(0x2B, 0x2B, 0x2F)
            };
            ui.painter().rect_filled(drw_btn_r, CornerRadius::same(5), drw_bg);
            paint_drawer_chevron(
                ui.painter(),
                drw_btn_r.center(),
                av_st.category_drawer_open,
                Color32::from_rgb(0xD0, 0xD0, 0xD6),
            );
            if drw_resp.clicked() {
                av_st.category_drawer_open = !av_st.category_drawer_open;
            }

            // Scrollable horizontal category pill strip (`My avatars | Trending | Marketing | Gaming`).
            let strip_r = Rect::from_min_max(
                Pos2::new(left_x, row_y),
                Pos2::new((drw_btn_r.min.x - 6.0).max(left_x + 40.0), row_y + 24.0),
            );
            let pill_gap = 6.0_f32;
            let mut pill_widths = Vec::with_capacity(AI_AVATAR_CATEGORIES.len());
            let mut total_w = 0.0_f32;
            for &cat in &AI_AVATAR_CATEGORIES {
                let w = cleartype_text.measure_width(
                    ui,
                    cat.label(),
                    11.0,
                    CtWeight::Regular,
                    Color32::WHITE,
                    panel_bg,
                );
                let pw = (w + 18.0).ceil();
                pill_widths.push(pw);
                total_w += pw + pill_gap;
            }
            let max_sx = (total_w - strip_r.width()).max(0.0);
            if ui.rect_contains_pointer(strip_r) {
                let wy = ui.input(|i| i.smooth_scroll_delta.y - i.smooth_scroll_delta.x);
                if wy.abs() > 0.1 {
                    av_st.category_scroll_x = (av_st.category_scroll_x - wy * 0.6).clamp(0.0, max_sx);
                }
            }
            av_st.category_scroll_x = av_st.category_scroll_x.clamp(0.0, max_sx);

            ui.scope_builder(egui::UiBuilder::new().max_rect(strip_r), |ui| {
                ui.set_clip_rect(strip_r);
                let mut px = (strip_r.min.x - av_st.category_scroll_x).round();
                for (idx, &cat) in AI_AVATAR_CATEGORIES.iter().enumerate() {
                    let pw = pill_widths[idx];
                    let pr = Rect::from_min_size(Pos2::new(px, row_y), Vec2::new(pw, 24.0));
                    px += pw + pill_gap;
                    if pr.max.x < strip_r.min.x || pr.min.x > strip_r.max.x {
                        continue;
                    }
                    let resp = ui.interact(
                        pr.intersect(strip_r),
                        egui::Id::NULL.with(("ed_av_cat_pill", idx)),
                        Sense::click(),
                    );
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    let active = av_st.active_category == cat;
                    let bg = if active {
                        Color32::from_rgb(0x4A, 0x4A, 0x50)
                    } else if resp.hovered() {
                        Color32::from_rgb(0x34, 0x34, 0x38)
                    } else {
                        Color32::from_rgb(0x2B, 0x2B, 0x2F)
                    };
                    ui.painter().rect_filled(pr, CornerRadius::same(12), bg);
                    cleartype_text.paint_center_w(
                        ui,
                        pr.center(),
                        cat.label(),
                        11.0,
                        if active { CtWeight::SemiBold } else { CtWeight::Regular },
                        if active { Color32::WHITE } else { Color32::from_rgb(0xC8, 0xC8, 0xCE) },
                        bg,
                    );
                    if resp.clicked() {
                        av_st.active_category = cat;
                        av_st.grid_scroll_y = 0.0;
                    }
                }
            });

            if av_st.category_drawer_open {
                paint_ai_avatar_category_drawer(
                    ui.ctx(),
                    Rect::from_min_max(Pos2::new(left_x, row_y + 28.0), Pos2::new(right_x, footer_rect.min.y)),
                    &pill_widths,
                    &mut av_st,
                    cleartype_text,
                );
            }

            // 2. Scrollable sections area below category strip (`AI avatar` grid + `Frame` section).
            let grid_viewport = Rect::from_min_max(
                Pos2::new(left_x, (row_y + 34.0).round()),
                Pos2::new(right_x, (footer_rect.min.y - 6.0).max(row_y + 90.0)),
            );
            paint_ai_avatar_choose_body(
                ui,
                grid_viewport,
                inner_w,
                state,
                &mut av_st,
                cleartype_text,
                panel_bg,
            );
        } else {
            let collapsed_vp = Rect::from_min_max(
                Pos2::new(left_x, (hdr_r.max.y + 8.0).round()),
                Pos2::new(right_x, (footer_rect.min.y - 6.0).max(hdr_r.max.y + 60.0)),
            );
            let mut next_y = collapsed_vp.min.y - av_st.grid_scroll_y;
            next_y = paint_frame_section(
                ui,
                collapsed_vp,
                next_y,
                inner_w,
                state,
                &mut av_st,
                cleartype_text,
                panel_bg,
            );
            let max_s = (next_y + av_st.grid_scroll_y - collapsed_vp.max.y + 12.0).max(0.0);
            if ui.rect_contains_pointer(collapsed_vp) {
                let wy = ui.input(|i| i.smooth_scroll_delta.y);
                if wy.abs() > 0.1 {
                    av_st.grid_scroll_y = (av_st.grid_scroll_y - wy * 0.85).clamp(0.0, max_s);
                }
            }
            av_st.grid_scroll_y = av_st.grid_scroll_y.clamp(0.0, max_s);
        }
    } else {
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, content_top + 10.0),
            "Speech script & voice",
            11.5,
            CtWeight::SemiBold,
            Color32::WHITE,
            panel_bg,
        );
    }

    // Bottom footer separator + cyan CTA (`Next` / `Generate`, `ins_001.png`).
    ui.painter().rect_filled(footer_rect, CornerRadius::ZERO, panel_bg);
    ui.painter().line_segment(
        [footer_rect.min, Pos2::new(footer_rect.max.x, footer_rect.min.y)],
        Stroke::new(1.0, Color32::from_rgb(0x2C, 0x2C, 0x30)),
    );
    let cta_r = Rect::from_min_size(
        Pos2::new((right_x - 68.0).round(), (footer_rect.center().y - 13.0).round()),
        Vec2::new(68.0, 26.0),
    );
    let cta_resp = ui.interact(cta_r, egui::Id::NULL.with("ed_av_footer_cta"), Sense::click());
    if cta_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let cta_bg = if cta_resp.hovered() {
        rgb(EditorPalette::BRAND_CYAN_HOVER)
    } else {
        cyan
    };
    ui.painter().rect_filled(cta_r, CornerRadius::same(6), cta_bg);
    cleartype_text.paint_center_w(
        ui,
        cta_r.center(),
        if av_st.step == AiAvatarWizardStep::ChooseAvatar { "Next" } else { "Generate" },
        11.0,
        CtWeight::SemiBold,
        Color32::from_rgb(0x0E, 0x16, 0x18),
        cta_bg,
    );
    if cta_resp.clicked() && av_st.step == AiAvatarWizardStep::ChooseAvatar {
        av_st.step = AiAvatarWizardStep::AddSpeech;
        av_st.category_drawer_open = false;
    }

    ui.ctx().data_mut(|d| d.insert_temp(st_id, av_st));
}

fn paint_step_badge(
    ui: &mut egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    pos: Pos2,
    num: &str,
    label: &str,
    active: bool,
    panel_bg: Color32,
) {
    let cyan = rgb(EditorPalette::BRAND_CYAN);
    let circle_c = Pos2::new(pos.x + 8.0, pos.y + 10.0);
    let c_bg = if active { cyan } else { Color32::from_rgb(0x3D, 0x3D, 0x43) };
    ui.painter().circle_filled(circle_c, 7.5, c_bg);
    cleartype_text.paint_center_w(
        ui,
        circle_c,
        num,
        10.0,
        CtWeight::SemiBold,
        if active { Color32::from_rgb(0x0E, 0x16, 0x18) } else { Color32::from_rgb(0xA8, 0xA8, 0xB0) },
        c_bg,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(pos.x + 21.0, circle_c.y),
        label,
        11.5,
        CtWeight::SemiBold,
        if active { cyan } else { Color32::from_rgb(0x88, 0x88, 0x90) },
        panel_bg,
    );
}

fn paint_ai_avatar_category_drawer(
    ctx: &egui::Context,
    anchor: Rect,
    pill_widths: &[f32],
    av_st: &mut TextAiAvatarUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let pop_bg = Color32::from_rgb(0x28, 0x28, 0x2C);
    let pop_w = anchor.width().max(240.0);
    let mut rows = 1_usize;
    let mut rx = 0.0_f32;
    let inner_w = pop_w - 20.0;
    for &pw in pill_widths {
        if rx + pw > inner_w && rx > 0.0 {
            rows += 1;
            rx = 0.0;
        }
        rx += pw + 6.0;
    }
    let pop_h = ((rows as f32) * 30.0 + 14.0).round();
    let pop_rect = Rect::from_min_size(anchor.min, Vec2::new(pop_w, pop_h));

    egui::Area::new(egui::Id::NULL.with("ed_av_cat_drawer_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(pop_rect.min)
        .show(ctx, |ui| {
            ui.painter().rect_filled(pop_rect, CornerRadius::same(8), pop_bg);
            ui.painter().rect_stroke(
                pop_rect,
                CornerRadius::same(8),
                Stroke::new(1.0, Color32::from_rgb(0x3C, 0x3C, 0x42)),
                StrokeKind::Inside,
            );
            let mut dx = pop_rect.min.x + 10.0;
            let mut dy = pop_rect.min.y + 10.0;
            let max_x = pop_rect.max.x - 10.0;
            for (idx, &cat) in AI_AVATAR_CATEGORIES.iter().enumerate() {
                let pw = pill_widths[idx];
                if dx + pw > max_x && dx > pop_rect.min.x + 10.0 {
                    dx = pop_rect.min.x + 10.0;
                    dy += 30.0;
                }
                let pr = Rect::from_min_size(Pos2::new(dx, dy), Vec2::new(pw, 24.0));
                let resp = ui.interact(
                    pr,
                    egui::Id::NULL.with(("ed_av_drawer_pill", idx)),
                    Sense::click(),
                );
                if resp.hovered() {
                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                }
                let active = av_st.active_category == cat;
                let bg = if active {
                    Color32::from_rgb(0x4C, 0x4C, 0x52)
                } else if resp.hovered() {
                    Color32::from_rgb(0x38, 0x38, 0x3E)
                } else {
                    Color32::from_rgb(0x31, 0x31, 0x36)
                };
                ui.painter().rect_filled(pr, CornerRadius::same(12), bg);
                cleartype_text.paint_center_w(
                    ui,
                    pr.center(),
                    cat.label(),
                    11.0,
                    if active { CtWeight::SemiBold } else { CtWeight::Regular },
                    if active { Color32::WHITE } else { Color32::from_rgb(0xCC, 0xCC, 0xD2) },
                    bg,
                );
                if resp.clicked() {
                    av_st.active_category = cat;
                    av_st.category_drawer_open = false;
                    av_st.grid_scroll_y = 0.0;
                }
                dx += pw + 6.0;
            }
        });
}

fn active_ai_avatar_ids(state: &EditorWorkspaceState) -> (Option<String>, Option<String>) {
    let s = state
        .selected_text_clip()
        .map(|c| c.effective_style(&state.caption_style));
    (
        s.and_then(|st| st.ai_avatar_id.clone()),
        s.and_then(|st| st.ai_avatar_custom_id.clone()),
    )
}

fn apply_selected_ai_avatar(state: &mut EditorWorkspaceState, avatar_id: &str) {
    if let Some(clip) = state.selected_text_clip_mut() {
        let st = clip
            .text_style
            .get_or_insert_with(::timeline::CaptionClip::default_text_style);
        st.set_ai_avatar(Some(avatar_id));
    }
}

fn paint_ai_avatar_choose_body(
    ui: &mut egui::Ui,
    viewport: Rect,
    inner_w: f32,
    state: &mut EditorWorkspaceState,
    av_st: &mut TextAiAvatarUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
) {
    let presets = filter_ai_avatars_by_category(av_st.active_category);
    let show_create_card = av_st.active_category == AiAvatarCategory::Trending;
    let total_cards = presets.len() + usize::from(show_create_card);

    let col_gap = 8.0_f32;
    let row_gap = 10.0_f32;
    let col_w = ((inner_w - col_gap * 2.0) / 3.0).floor().max(62.0);
    let thumb_h = (col_w * 1.18).round();
    let cell_h = thumb_h + 18.0;
    let all_rows = total_cards.div_ceil(3);
    let visible_rows = if av_st.grid_expanded {
        all_rows
    } else {
        all_rows.min(2)
    };

    let grid_h = if total_cards == 0 {
        0.0
    } else {
        (visible_rows as f32) * cell_h + ((visible_rows.saturating_sub(1)) as f32) * row_gap
    };
    let exp_btn_h = if all_rows > 2 { 22.0 } else { 0.0 };

    // Estimate height including Frame section so wheel scroll covers Frame cards cleanly.
    let frame_col_w = ((inner_w - 24.0) / 4.0).floor().max(46.0);
    let frame_card_h = (frame_col_w * 1.32).round();
    let frame_h = 26.0 + if av_st.frame_expanded { frame_card_h + 26.0 } else { 6.0 };
    let total_h = grid_h + exp_btn_h + 10.0 + frame_h + 10.0;
    let max_scroll = (total_h - viewport.height()).max(0.0);
    if ui.rect_contains_pointer(viewport) {
        let wy = ui.input(|i| i.smooth_scroll_delta.y);
        if wy.abs() > 0.1 {
            av_st.grid_scroll_y = (av_st.grid_scroll_y - wy * 0.85).clamp(0.0, max_scroll);
        }
    }
    av_st.grid_scroll_y = av_st.grid_scroll_y.clamp(0.0, max_scroll);

    let (selected_id, _) = active_ai_avatar_ids(state);
    let mut clicked_create = false;
    let mut clicked_preset: Option<&'static str> = None;
    let mut toggle_expand = false;

    ui.scope_builder(egui::UiBuilder::new().max_rect(viewport), |ui| {
        ui.set_clip_rect(viewport);
        if total_cards > 0 {
            let max_slots = visible_rows * 3;
            for slot in 0..total_cards.min(max_slots) {
                let col = slot % 3;
                let row = slot / 3;
                let cx = (viewport.min.x + (col as f32) * (col_w + col_gap)).round();
                let cy = (viewport.min.y + (row as f32) * (cell_h + row_gap) - av_st.grid_scroll_y).round();
                let card_r = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(col_w, thumb_h));
                let label_y = (card_r.max.y + 9.0).round();
                if cy + cell_h < viewport.min.y || cy > viewport.max.y {
                    continue;
                }
                let hit = card_r.intersect(viewport);
                let resp = ui.interact(
                    hit,
                    egui::Id::NULL.with(("ed_av_card", av_st.active_category as u8, slot)),
                    Sense::click(),
                );
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }

                if show_create_card && slot == 0 {
                    let cbg = if resp.hovered() {
                        Color32::from_rgb(0x34, 0x34, 0x39)
                    } else {
                        Color32::from_rgb(0x2B, 0x2B, 0x30)
                    };
                    ui.painter().rect_filled(card_r, CornerRadius::same(8), cbg);
                    paint_add_portrait_glyph(ui.painter(), card_r.center(), Color32::from_rgb(0xE2, 0xE2, 0xE8));
                    cleartype_text.paint_center_w(
                        ui,
                        Pos2::new(card_r.center().x, label_y),
                        "Create",
                        10.0,
                        CtWeight::Regular,
                        Color32::from_rgb(0xD8, 0xD8, 0xDE),
                        panel_bg,
                    );
                    if resp.clicked() {
                        clicked_create = true;
                    }
                    continue;
                }

                let preset_idx = slot - usize::from(show_create_card);
                let preset = presets[preset_idx];
                let is_sel = selected_id.as_deref() == Some(preset.id);
                let is_dl = av_st.downloaded_ids.contains(preset.id) || is_sel;

                paint_avatar_portrait(ui.painter(), card_r, preset, false);
                if !is_dl {
                    let dl_c = Pos2::new(card_r.max.x - 13.0, card_r.max.y - 13.0);
                    ui.painter().circle_filled(dl_c, 9.0, Color32::from_rgba_unmultiplied(18, 18, 22, 185));
                    paint_download_badge(ui.painter(), dl_c);
                }
                if is_sel {
                    ui.painter().rect_stroke(
                        card_r,
                        CornerRadius::same(8),
                        Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN)),
                        StrokeKind::Inside,
                    );
                } else if resp.hovered() {
                    ui.painter().rect_stroke(
                        card_r,
                        CornerRadius::same(8),
                        Stroke::new(1.0, Color32::from_rgb(0x78, 0x78, 0x82)),
                        StrokeKind::Inside,
                    );
                }

                let fitted_name = truncate_label(ui, cleartype_text, preset.name, 10.0, col_w - 2.0, panel_bg);
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(cx, label_y),
                    &fitted_name,
                    10.0,
                    CtWeight::Regular,
                    if is_sel { Color32::WHITE } else { Color32::from_rgb(0xCC, 0xCC, 0xD2) },
                    panel_bg,
                );
                if resp.clicked() {
                    clicked_preset = Some(preset.id);
                }
            }

            if all_rows > 2 {
                let chev_y = (viewport.min.y + grid_h + 2.0 - av_st.grid_scroll_y).round();
                let chev_r = Rect::from_center_size(
                    Pos2::new(viewport.center().x, chev_y + 8.0),
                    Vec2::new(36.0, 18.0),
                );
                if chev_r.max.y >= viewport.min.y && chev_r.min.y <= viewport.max.y {
                    let cresp = ui.interact(
                        chev_r.intersect(viewport),
                        egui::Id::NULL.with("ed_av_grid_expand_btn"),
                        Sense::click(),
                    );
                    if cresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    paint_drawer_chevron(
                        ui.painter(),
                        chev_r.center(),
                        av_st.grid_expanded,
                        if cresp.hovered() {
                            Color32::WHITE
                        } else {
                            Color32::from_rgb(0xB8, 0xB8, 0xC2)
                        },
                    );
                    if cresp.clicked() {
                        toggle_expand = true;
                    }
                }
            }
        }

        // Collapsible `Frame` section directly below AI avatar grid (`ins_004.png`, `ins_066.png`, `ins_067.png`).
        let frame_start_y = (viewport.min.y + grid_h + exp_btn_h + 8.0 - av_st.grid_scroll_y).round();
        let _next_y = paint_frame_section(
            ui,
            viewport,
            frame_start_y,
            inner_w,
            state,
            av_st,
            cleartype_text,
            panel_bg,
        );
    });

    if clicked_create {
        av_st.active_category = AiAvatarCategory::MyAvatars;
        av_st.grid_scroll_y = 0.0;
    } else if let Some(pid) = clicked_preset {
        av_st.downloaded_ids.insert(pid.to_owned());
        apply_selected_ai_avatar(state, pid);
    } else if toggle_expand {
        av_st.grid_expanded = !av_st.grid_expanded;
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_frame_section(
    ui: &mut egui::Ui,
    viewport: Rect,
    start_y: f32,
    inner_w: f32,
    state: &mut EditorWorkspaceState,
    av_st: &mut TextAiAvatarUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
) -> f32 {
    let hdr_r = Rect::from_min_size(Pos2::new(viewport.min.x, start_y), Vec2::new(72.0, 20.0));
    if hdr_r.max.y >= viewport.min.y && hdr_r.min.y <= viewport.max.y {
        let resp = ui.interact(
            hdr_r.intersect(viewport),
            egui::Id::NULL.with("ed_av_frame_sec_hdr"),
            Sense::click(),
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let col = if av_st.frame_expanded || resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(0xCC, 0xCC, 0xD2)
        };
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(hdr_r.min.x, hdr_r.center().y),
            "Frame",
            11.5,
            CtWeight::SemiBold,
            col,
            panel_bg,
        );
        let tw = cleartype_text.measure_width(ui, "Frame", 11.5, CtWeight::SemiBold, col, panel_bg);
        paint_drawer_chevron(
            ui.painter(),
            Pos2::new(hdr_r.min.x + tw + 10.0, hdr_r.center().y),
            av_st.frame_expanded,
            col,
        );
        if resp.hovered() {
            let tip_pos = Pos2::new(hdr_r.min.x + tw + 14.0, hdr_r.max.y + 4.0);
            let tip_bg = Color32::from_rgb(0x20, 0x20, 0x23);
            let tip_r = Rect::from_min_size(tip_pos, Vec2::new(40.0, 20.0));
            ui.painter().rect_filled(tip_r, CornerRadius::same(4), tip_bg);
            ui.painter().rect_stroke(
                tip_r,
                CornerRadius::same(4),
                Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x43)),
                StrokeKind::Inside,
            );
            cleartype_text.paint_center_w(
                ui,
                tip_r.center(),
                if av_st.frame_expanded { "Hide" } else { "Show" },
                10.0,
                CtWeight::Regular,
                Color32::WHITE,
                tip_bg,
            );
        }
        if resp.clicked() {
            av_st.frame_expanded = !av_st.frame_expanded;
        }
    }

    let mut cur_y = start_y + 24.0;
    if !av_st.frame_expanded {
        return cur_y;
    }

    let cur_frame = state
        .selected_text_clip()
        .map(|c| c.effective_style(&state.caption_style).ai_avatar_frame)
        .unwrap_or_default();
    let preview_preset = active_ai_avatar_ids(state)
        .0
        .as_deref()
        .and_then(find_ai_avatar)
        .unwrap_or(&AI_AVATAR_PRESETS[0]);

    let gap = 8.0_f32;
    let cw = ((inner_w - gap * 3.0) / 4.0).floor().max(46.0);
    let ch = (cw * 1.32).round();
    let mut picked_frame: Option<AiAvatarFrameMode> = None;

    for (i, &mode) in AiAvatarFrameMode::ALL.iter().enumerate() {
        let cx = (viewport.min.x + (i as f32) * (cw + gap)).round();
        let card_r = Rect::from_min_size(Pos2::new(cx, cur_y), Vec2::new(cw, ch));
        let lbl_y = (card_r.max.y + 9.0).round();
        if card_r.max.y < viewport.min.y || card_r.min.y > viewport.max.y {
            continue;
        }
        let resp = ui.interact(
            card_r.intersect(viewport),
            egui::Id::NULL.with(("ed_av_frame_card", i)),
            Sense::click(),
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let is_sel = cur_frame == mode;
        let card_bg = Color32::from_rgb(0x46, 0x46, 0x4C);
        ui.painter().rect_filled(card_r, CornerRadius::same(8), card_bg);

        paint_frame_card_preview(ui.painter(), card_r, mode, preview_preset);

        let dl_c = Pos2::new(card_r.max.x - 11.0, card_r.max.y - 11.0);
        if !av_st.downloaded_ids.contains(&format!("frame_{i}")) && !is_sel {
            ui.painter().circle_filled(dl_c, 7.5, Color32::from_rgba_unmultiplied(18, 18, 22, 185));
            paint_download_badge(ui.painter(), dl_c);
        }
        if is_sel {
            ui.painter().rect_stroke(
                card_r,
                CornerRadius::same(8),
                Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN)),
                StrokeKind::Inside,
            );
        } else if resp.hovered() {
            ui.painter().rect_stroke(
                card_r,
                CornerRadius::same(8),
                Stroke::new(1.0, Color32::from_rgb(0x88, 0x88, 0x92)),
                StrokeKind::Inside,
            );
        }
        let fitted = truncate_label(ui, cleartype_text, mode.label(), 9.5, cw + 4.0, panel_bg);
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(card_r.center().x, lbl_y),
            &fitted,
            9.5,
            CtWeight::Regular,
            if is_sel { Color32::WHITE } else { Color32::from_rgb(0xCC, 0xCC, 0xD2) },
            panel_bg,
        );
        if resp.clicked() {
            picked_frame = Some(mode);
            av_st.downloaded_ids.insert(format!("frame_{i}"));
        }
    }

    if let Some(mode) = picked_frame {
        if let Some(clip) = state.selected_text_clip_mut() {
            let st = clip
                .text_style
                .get_or_insert_with(::timeline::CaptionClip::default_text_style);
            st.ai_avatar_frame = mode;
        }
    }

    cur_y += ch + 22.0;
    cur_y
}

fn paint_frame_card_preview(
    painter: &egui::Painter,
    card_r: Rect,
    mode: AiAvatarFrameMode,
    preset: &AiAvatarPresetSpec,
) {
    let crop_r = match mode {
        AiAvatarFrameMode::FullBody => card_r.shrink2(Vec2::new(6.0, 6.0)),
        AiAvatarFrameMode::HalfBody => Rect::from_min_max(
            Pos2::new(card_r.min.x + 2.0, card_r.min.y + 4.0),
            Pos2::new(card_r.max.x - 2.0, card_r.max.y + 24.0),
        ),
        AiAvatarFrameMode::CloseUp => Rect::from_min_max(
            Pos2::new(card_r.min.x - 4.0, card_r.min.y + 2.0),
            Pos2::new(card_r.max.x + 4.0, card_r.max.y + 44.0),
        ),
        AiAvatarFrameMode::CircleFrame => Rect::from_center_size(
            card_r.center(),
            Vec2::splat(card_r.width() * 0.72),
        ),
    };
    paint_avatar_portrait(painter, crop_r.intersect(card_r), preset, true);
    let guide_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(215, 215, 224, 150));
    match mode {
        AiAvatarFrameMode::CircleFrame => {
            let r = card_r.width() * 0.36;
            let pts: Vec<Pos2> = (0..=24)
                .map(|k| {
                    let a = (k as f32 / 24.0) * std::f32::consts::TAU;
                    Pos2::new(card_r.center().x + r * a.cos(), card_r.center().y + r * a.sin())
                })
                .collect();
            painter.add(egui::Shape::dashed_line(&pts, guide_stroke, 2.5, 2.5));
        }
        _ => {
            let g = card_r.shrink(4.0);
            let pts = [g.left_top(), g.right_top(), g.right_bottom(), g.left_bottom(), g.left_top()];
            for seg in pts.windows(2) {
                painter.add(egui::Shape::dashed_line(seg, guide_stroke, 2.5, 2.5));
            }
        }
    }
}

fn paint_add_portrait_glyph(painter: &egui::Painter, center: Pos2, color: Color32) {
    let box_r = Rect::from_center_size(Pos2::new(center.x - 1.0, center.y), Vec2::new(15.0, 14.0));
    painter.rect_stroke(box_r, CornerRadius::same(2), Stroke::new(1.3, color), StrokeKind::Inside);
    painter.circle_stroke(Pos2::new(box_r.center().x, box_r.center().y - 1.8), 2.5, Stroke::new(1.2, color));
    painter.line_segment(
        [Pos2::new(box_r.min.x + 3.0, box_r.max.y - 2.0), Pos2::new(box_r.max.x - 3.0, box_r.max.y - 2.0)],
        Stroke::new(1.2, color),
    );
    let pc = Pos2::new(box_r.max.x + 1.5, box_r.max.y - 2.0);
    painter.circle_filled(pc, 4.2, Color32::from_rgb(0x2B, 0x2B, 0x30));
    painter.line_segment([Pos2::new(pc.x - 2.6, pc.y), Pos2::new(pc.x + 2.6, pc.y)], Stroke::new(1.3, color));
    painter.line_segment([Pos2::new(pc.x, pc.y - 2.6), Pos2::new(pc.x, pc.y + 2.6)], Stroke::new(1.3, color));
}

/// Paints a stylized CapCut studio presenter illustration inside `rect` (used in grid & Player).
pub(super) fn paint_avatar_portrait(
    painter: &egui::Painter,
    rect: Rect,
    preset: &AiAvatarPresetSpec,
    transparent_bg: bool,
) {
    let corner = CornerRadius::same(if transparent_bg { 0 } else { 8 });
    if !transparent_bg {
        let bg = Color32::from_rgb(preset.bg_rgb[0], preset.bg_rgb[1], preset.bg_rgb[2]);
        painter.rect_filled(rect, corner, bg);
    }
    let w = rect.width();
    let h = rect.height();
    let cx = rect.center().x;

    let outfit = Color32::from_rgb(preset.outfit_rgb[0], preset.outfit_rgb[1], preset.outfit_rgb[2]);
    let skin = Color32::from_rgb(preset.skin_rgb[0], preset.skin_rgb[1], preset.skin_rgb[2]);
    let hair = Color32::from_rgb(preset.hair_rgb[0], preset.hair_rgb[1], preset.hair_rgb[2]);

    // Torso / blazer shoulders.
    let torso_r = Rect::from_min_max(
        Pos2::new(cx - w * 0.34, rect.min.y + h * 0.56),
        Pos2::new(cx + w * 0.34, rect.max.y),
    );
    painter.rect_filled(torso_r.intersect(rect), CornerRadius::same((w * 0.16) as u8), outfit);

    // Collar / undershirt accent.
    let collar_r = Rect::from_min_max(
        Pos2::new(cx - w * 0.10, rect.min.y + h * 0.56),
        Pos2::new(cx + w * 0.10, rect.min.y + h * 0.78),
    );
    painter.rect_filled(
        collar_r.intersect(rect),
        CornerRadius::same(3),
        Color32::from_rgb(0xEC, 0xEE, 0xF2),
    );

    // Neck.
    let neck_r = Rect::from_center_size(
        Pos2::new(cx, rect.min.y + h * 0.53),
        Vec2::new(w * 0.13, h * 0.12),
    );
    painter.rect_filled(neck_r, CornerRadius::same(3), skin);

    // Hair / Hijab silhouette back layer.
    let head_c = Pos2::new(cx, rect.min.y + h * 0.35);
    let head_r = (w.min(h) * 0.21).max(6.0);
    if preset.has_hijab {
        painter.circle_filled(head_c, head_r * 1.32, hair);
        let drape_r = Rect::from_center_size(
            Pos2::new(cx, head_c.y + head_r * 1.05),
            Vec2::new(head_r * 2.5, head_r * 1.9),
        );
        painter.rect_filled(drape_r.intersect(rect), CornerRadius::same(8), hair);
    } else if preset.female {
        painter.circle_filled(Pos2::new(cx, head_c.y + head_r * 0.2), head_r * 1.24, hair);
    } else {
        painter.circle_filled(Pos2::new(cx, head_c.y - head_r * 0.28), head_r * 1.12, hair);
    }

    // Face.
    painter.circle_filled(head_c, head_r, skin);

    // Top hair bangs / cap detail.
    if !preset.has_hijab {
        painter.rect_filled(
            Rect::from_center_size(
                Pos2::new(cx, head_c.y - head_r * 0.72),
                Vec2::new(head_r * 1.95, head_r * 0.62),
            ),
            CornerRadius::same(5),
            hair,
        );
    }

    // Eyes & smile.
    let eye_col = Color32::from_rgb(0x20, 0x1E, 0x22);
    painter.circle_filled(
        Pos2::new(head_c.x - head_r * 0.34, head_c.y - head_r * 0.05),
        (head_r * 0.11).max(1.2),
        eye_col,
    );
    painter.circle_filled(
        Pos2::new(head_c.x + head_r * 0.34, head_c.y - head_r * 0.05),
        (head_r * 0.11).max(1.2),
        eye_col,
    );
    painter.line_segment(
        [
            Pos2::new(head_c.x - head_r * 0.24, head_c.y + head_r * 0.38),
            Pos2::new(head_c.x + head_r * 0.24, head_c.y + head_r * 0.38),
        ],
        Stroke::new((head_r * 0.09).max(1.0), Color32::from_rgb(0xB4, 0x6A, 0x64)),
    );

    // Optional stylish glasses (`Leo-Student`, `James-Game`, `Devon`).
    if preset.has_glasses {
        let g_stroke = Stroke::new((head_r * 0.10).max(1.1), Color32::from_rgb(0x18, 0x1A, 0x20));
        let l_r = Rect::from_center_size(
            Pos2::new(head_c.x - head_r * 0.36, head_c.y - head_r * 0.05),
            Vec2::new(head_r * 0.54, head_r * 0.44),
        );
        let r_r = Rect::from_center_size(
            Pos2::new(head_c.x + head_r * 0.36, head_c.y - head_r * 0.05),
            Vec2::new(head_r * 0.54, head_r * 0.44),
        );
        painter.rect_stroke(l_r, CornerRadius::same(2), g_stroke, StrokeKind::Inside);
        painter.rect_stroke(r_r, CornerRadius::same(2), g_stroke, StrokeKind::Inside);
        painter.line_segment([l_r.right_center(), r_r.left_center()], g_stroke);
    }
}

fn truncate_label(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    s: &str,
    size: f32,
    max_w: f32,
    bg: Color32,
) -> String {
    if cleartype_text.measure_width(ui, s, size, CtWeight::Regular, Color32::WHITE, bg) <= max_w {
        return s.to_owned();
    }
    let mut out = String::new();
    for ch in s.chars() {
        out.push(ch);
        let probe = format!("{out}...");
        if cleartype_text.measure_width(ui, &probe, size, CtWeight::Regular, Color32::WHITE, bg) > max_w {
            out.pop();
            return format!("{out}...");
        }
    }
    out
}
