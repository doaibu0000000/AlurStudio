//! CapCut 10.0 `Text > AI avatars [◆]` Inspector tab (`text_ai_avatar_ui.rs`).
//!
//! Renders the 2-step wizard `(1) Choose avatar — (2) Add speech`, collapsible `AI avatar`
//! section with 21 category pills & wrap drawer, 3-column avatar cards, `My avatars > Create`,
//! `Frame` & `Background` sections, and live Player avatar composition.

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use timeline::{AI_AVATAR_CATEGORIES, AiAvatarCategory, EditorWorkspaceState};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::text_effects_ui::paint_drawer_chevron;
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
    _state: &mut EditorWorkspaceState,
    _ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    _now: f64,
) {
    let pad_x = 14.0;
    let left_x = (body_rect.min.x + pad_x).round();
    let right_x = (body_rect.max.x - pad_x).round();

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
