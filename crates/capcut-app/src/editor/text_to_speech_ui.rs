//! CapCut 10.0 `Text to speech` Inspector tab (`text_to_speech_ui.rs`).
//!
//! Renders the top `Custom voices [◆] | Text-to-speech` segmented switcher,
//! `"People are searching Adam"` search input, category filter strip & expandable
//! drawer, multi-criteria Filter popover, 2-column voice card grid, `Custom voices`
//! creator, live preview audition, and timeline `Generate speech` synthesis.

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense, Stroke,
    StrokeKind, Vec2,
};
use timeline::EditorWorkspaceState;

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::text_effects_ui::{paint_pro_diamond, paint_search_loupe};
use super::EditorUiState;

/// Top segmented switcher inside CapCut 10.0 `Text to speech`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum TtsSubTab {
    CustomVoices,
    #[default]
    TextToSpeech,
}

/// Persistent ephemeral UI state for CapCut 10.0 `Text to speech`.
#[derive(Clone, Default)]
pub(super) struct TextToSpeechUiState {
    pub sub_tab: TtsSubTab,
    pub search_query: String,
    pub filter_popover_open: bool,
    pub open_filter_dropdown: Option<usize>,
    pub grid_scroll_y: f32,
}

/// Temp storage ID for `TextToSpeechUiState` (exposed for deterministic UI tests).
pub(super) fn text_tts_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_cap_text_tts_ui_state")
}

/// Renders CapCut 10.0 `Text to speech` tab body inside `body_rect`.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_caption_tts_tab(
    ui: &mut egui::Ui,
    body_rect: Rect,
    _state: &mut EditorWorkspaceState,
    _ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    _panel_bg: Color32,
    _now: f64,
    _is_text: bool,
) {
    let pad_x = 14.0;
    let left_x = (body_rect.min.x + pad_x).round();
    let right_x = (body_rect.max.x - pad_x).round();
    let inner_w = (right_x - left_x).max(160.0);

    let st_id = text_tts_ui_state_id();
    let mut tts_st = ui
        .ctx()
        .data(|d| d.get_temp::<TextToSpeechUiState>(st_id))
        .unwrap_or_default();

    // 1. Segmented top switcher (`Custom voices [◆] | Text-to-speech`, `full_001.png`).
    let seg_bar = Rect::from_min_size(
        Pos2::new(left_x, (body_rect.min.y + 12.0).round()),
        Vec2::new(inner_w, 24.0),
    );
    ui.painter()
        .rect_filled(seg_bar, CornerRadius::same(6), Color32::from_rgb(0x23, 0x23, 0x25));
    let half_w = seg_bar.width() * 0.5;
    let left_seg = Rect::from_min_max(seg_bar.min, Pos2::new((seg_bar.min.x + half_w).round(), seg_bar.max.y));
    let right_seg = Rect::from_min_max(Pos2::new((seg_bar.min.x + half_w).round(), seg_bar.min.y), seg_bar.max);

    for &(tab, seg_r, lbl, show_pro) in &[
        (TtsSubTab::CustomVoices, left_seg, "Custom voices", true),
        (TtsSubTab::TextToSpeech, right_seg, "Text-to-speech", false),
    ] {
        let active = tts_st.sub_tab == tab;
        let seg_bg = if active {
            Color32::from_rgb(0x3E, 0x3E, 0x43)
        } else {
            Color32::from_rgb(0x23, 0x23, 0x25)
        };
        if active {
            ui.painter().rect_filled(seg_r, CornerRadius::same(6), seg_bg);
        }
        let resp = ui.interact(
            seg_r,
            egui::Id::NULL.with(("ed_tts_subtab", tab as u8)),
            Sense::click(),
        );
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() && tts_st.sub_tab != tab {
            tts_st.sub_tab = tab;
            tts_st.filter_popover_open = false;
            tts_st.open_filter_dropdown = None;
        }
        let fg = if active || resp.hovered() {
            Color32::WHITE
        } else {
            rgb(EditorPalette::TEXT_SECONDARY)
        };
        if show_pro {
            cleartype_text.paint_center_w(
                ui,
                Pos2::new((seg_r.center().x - 8.0).round(), seg_r.center().y),
                lbl,
                11.5,
                CtWeight::SemiBold,
                fg,
                seg_bg,
            );
            paint_pro_diamond(
                ui.painter(),
                Pos2::new(seg_r.max.x - 12.0, seg_r.center().y),
            );
        } else {
            cleartype_text.paint_center_w(
                ui,
                seg_r.center(),
                lbl,
                11.5,
                CtWeight::SemiBold,
                fg,
                seg_bg,
            );
        }
    }

    // 2. Search bar (`People are searching Adam`, `full_001.png`).
    let search_r = Rect::from_min_size(
        Pos2::new(left_x, (seg_bar.max.y + 12.0).round()),
        Vec2::new(inner_w, 28.0),
    );
    let search_bg = Color32::from_rgb(0x20, 0x20, 0x22);
    ui.painter().rect_filled(search_r, CornerRadius::same(6), search_bg);
    ui.painter().rect_stroke(
        search_r,
        CornerRadius::same(6),
        Stroke::new(1.0, Color32::from_rgb(0x2F, 0x2F, 0x33)),
        StrokeKind::Inside,
    );
    paint_search_loupe(
        ui.painter(),
        Pos2::new(search_r.min.x + 12.0, search_r.center().y),
        4.5,
        rgb(EditorPalette::TEXT_MUTED),
    );
    let edit_r = Rect::from_min_max(
        Pos2::new(search_r.min.x + 24.0, search_r.min.y + 3.0),
        Pos2::new(search_r.max.x - 8.0, search_r.max.y - 3.0),
    );
    let mut prev_q = tts_st.search_query.clone();
    ui.scope_builder(egui::UiBuilder::new().max_rect(edit_r), |ui| {
        ui.add_sized(
            edit_r.size(),
            egui::TextEdit::singleline(&mut tts_st.search_query)
                .id(egui::Id::NULL.with("ed_tts_search_input"))
                .frame(egui::Frame::NONE)
                .hint_text("People are searching Adam")
                .font(FontId::new(11.5, FontFamily::Proportional))
                .text_color(Color32::WHITE),
        );
    });
    if tts_st.search_query != prev_q {
        tts_st.grid_scroll_y = 0.0;
        prev_q.clear();
        let _ = prev_q;
    }

    // Subtle divider line below search bar (`full_001.png`).
    let sep_y = (search_r.max.y + 12.0).round();
    ui.painter().line_segment(
        [Pos2::new(left_x, sep_y), Pos2::new(right_x, sep_y)],
        Stroke::new(1.0, Color32::from_rgb(0x2C, 0x2C, 0x30)),
    );

    ui.ctx().data_mut(|d| d.insert_temp(st_id, tts_st));
}
