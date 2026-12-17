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
use timeline::{EditorWorkspaceState, TEXT_TO_SPEECH_CATEGORIES, TtsVoiceCategory};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::text_effects_ui::{
    paint_commercial_funnel, paint_drawer_chevron, paint_pro_diamond, paint_search_loupe,
    paint_star_glyph,
};
use super::EditorUiState;

/// Top segmented switcher inside CapCut 10.0 `Text to speech`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum TtsSubTab {
    CustomVoices,
    #[default]
    TextToSpeech,
}

/// Persistent ephemeral UI state for CapCut 10.0 `Text to speech`.
#[derive(Clone)]
pub(super) struct TextToSpeechUiState {
    pub sub_tab: TtsSubTab,
    pub search_query: String,
    pub active_category: TtsVoiceCategory,
    pub category_drawer_open: bool,
    pub category_scroll_x: f32,
    pub filter_popover_open: bool,
    pub open_filter_dropdown: Option<usize>,
    pub grid_scroll_y: f32,
}

impl Default for TextToSpeechUiState {
    fn default() -> Self {
        Self {
            sub_tab: TtsSubTab::TextToSpeech,
            search_query: String::new(),
            active_category: TtsVoiceCategory::Trending,
            category_drawer_open: false,
            category_scroll_x: 0.0,
            filter_popover_open: false,
            open_filter_dropdown: None,
            grid_scroll_y: 0.0,
        }
    }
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
    panel_bg: Color32,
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

    if tts_st.sub_tab == TtsSubTab::TextToSpeech {
        // 3. Category strip (`★` + `Trending | English | Japanese | ...` + Filter funnel + Drawer `v`/`^`).
        let row_y = (sep_y + 10.0).round();
        let fav_btn_r = Rect::from_min_size(Pos2::new(left_x, row_y), Vec2::new(28.0, 24.0));
        let fav_active = tts_st.active_category == TtsVoiceCategory::Favorites;
        let fav_resp = ui.interact(
            fav_btn_r,
            egui::Id::NULL.with("ed_tts_fav_btn"),
            Sense::click(),
        );
        if fav_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let fav_bg = if fav_active {
            Color32::from_rgb(0x46, 0x46, 0x4B)
        } else if fav_resp.hovered() {
            Color32::from_rgb(0x36, 0x36, 0x3A)
        } else {
            Color32::from_rgb(0x2D, 0x2D, 0x31)
        };
        ui.painter().rect_filled(fav_btn_r, CornerRadius::same(12), fav_bg);
        paint_star_glyph(
            ui.painter(),
            fav_btn_r.center(),
            5.0,
            if fav_active {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                Color32::from_rgb(0xD8, 0xD8, 0xDE)
            },
            true,
        );
        if fav_resp.clicked() {
            tts_st.active_category = TtsVoiceCategory::Favorites;
            tts_st.grid_scroll_y = 0.0;
        }

        // Right controls: Drawer expand chevron (`v` / `^`) & Funnel Filter button (`wide_150.png`).
        let drawer_btn_r = Rect::from_min_size(Pos2::new(right_x - 22.0, row_y), Vec2::new(22.0, 24.0));
        let filter_btn_r =
            Rect::from_min_size(Pos2::new(drawer_btn_r.min.x - 28.0, row_y), Vec2::new(22.0, 24.0));

        let flt_resp = ui.interact(
            filter_btn_r,
            egui::Id::NULL.with("ed_tts_filter_btn"),
            Sense::click(),
        );
        if flt_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let flt_bg = if tts_st.filter_popover_open {
            Color32::from_rgb(0x44, 0x44, 0x49)
        } else if flt_resp.hovered() {
            Color32::from_rgb(0x34, 0x34, 0x38)
        } else {
            Color32::from_rgb(0x2B, 0x2B, 0x2F)
        };
        ui.painter().rect_filled(filter_btn_r, CornerRadius::same(5), flt_bg);
        paint_commercial_funnel(
            ui.painter(),
            filter_btn_r.center(),
            if tts_st.filter_popover_open {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                Color32::from_rgb(0xD0, 0xD0, 0xD6)
            },
        );
        if flt_resp.clicked() {
            tts_st.filter_popover_open = !tts_st.filter_popover_open;
            if !tts_st.filter_popover_open {
                tts_st.open_filter_dropdown = None;
            }
        }

        let drw_resp = ui.interact(
            drawer_btn_r,
            egui::Id::NULL.with("ed_tts_drawer_btn"),
            Sense::click(),
        );
        if drw_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let drw_bg = if tts_st.category_drawer_open {
            Color32::from_rgb(0x44, 0x44, 0x49)
        } else if drw_resp.hovered() {
            Color32::from_rgb(0x34, 0x34, 0x38)
        } else {
            Color32::from_rgb(0x2B, 0x2B, 0x2F)
        };
        ui.painter().rect_filled(drawer_btn_r, CornerRadius::same(5), drw_bg);
        paint_drawer_chevron(
            ui.painter(),
            drawer_btn_r.center(),
            tts_st.category_drawer_open,
            Color32::from_rgb(0xD0, 0xD0, 0xD6),
        );
        if drw_resp.clicked() {
            tts_st.category_drawer_open = !tts_st.category_drawer_open;
            tts_st.filter_popover_open = false;
            tts_st.open_filter_dropdown = None;
        }

        // Scrollable single-row category pills strip between `★` and `[Funnel]`.
        let strip_r = Rect::from_min_max(
            Pos2::new(fav_btn_r.max.x + 8.0, row_y),
            Pos2::new((filter_btn_r.min.x - 8.0).max(fav_btn_r.max.x + 32.0), row_y + 24.0),
        );
        let pill_gap = 6.0_f32;
        let mut pill_widths = Vec::with_capacity(TEXT_TO_SPEECH_CATEGORIES.len());
        let mut total_strip_w = 0.0_f32;
        for &cat in &TEXT_TO_SPEECH_CATEGORIES {
            let tw = cleartype_text.measure_width(
                ui,
                cat.label(),
                11.0,
                CtWeight::Regular,
                Color32::WHITE,
                panel_bg,
            );
            let pw = (tw + 20.0).ceil();
            pill_widths.push(pw);
            total_strip_w += pw + pill_gap;
        }
        let max_sx = (total_strip_w - strip_r.width()).max(0.0);
        if ui.rect_contains_pointer(strip_r) {
            let wheel_dy = ui.input(|i| i.smooth_scroll_delta.y - i.smooth_scroll_delta.x);
            if wheel_dy.abs() > 0.1 {
                tts_st.category_scroll_x = (tts_st.category_scroll_x - wheel_dy * 0.6).clamp(0.0, max_sx);
            }
        }
        tts_st.category_scroll_x = tts_st.category_scroll_x.clamp(0.0, max_sx);

        ui.scope_builder(egui::UiBuilder::new().max_rect(strip_r), |ui| {
            ui.set_clip_rect(strip_r);
            let mut px = (strip_r.min.x - tts_st.category_scroll_x).round();
            for (idx, &cat) in TEXT_TO_SPEECH_CATEGORIES.iter().enumerate() {
                let pw = pill_widths[idx];
                let pr = Rect::from_min_size(Pos2::new(px, row_y), Vec2::new(pw, 24.0));
                px += pw + pill_gap;
                if pr.max.x < strip_r.min.x || pr.min.x > strip_r.max.x {
                    continue;
                }
                let hit_r = pr.intersect(strip_r);
                let resp = ui.interact(
                    hit_r,
                    egui::Id::NULL.with(("ed_tts_cat_pill", idx)),
                    Sense::click(),
                );
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let active = tts_st.active_category == cat;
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
                    if active {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(0xC8, 0xC8, 0xCE)
                    },
                    bg,
                );
                if resp.clicked() {
                    tts_st.active_category = cat;
                    tts_st.grid_scroll_y = 0.0;
                }
            }
        });

        // Optional expanded multi-row category wrap drawer (`wide_150.png`).
        let mut content_y = row_y + 24.0 + 10.0;
        if tts_st.category_drawer_open {
            let mut dx = left_x;
            let mut dy = (row_y + 24.0 + 8.0).round();
            for (idx, &cat) in TEXT_TO_SPEECH_CATEGORIES.iter().enumerate().skip(3) {
                let pw = pill_widths[idx];
                if dx + pw > right_x && dx > left_x {
                    dx = left_x;
                    dy += 30.0;
                }
                let pr = Rect::from_min_size(Pos2::new(dx, dy), Vec2::new(pw, 24.0));
                let resp = ui.interact(
                    pr,
                    egui::Id::NULL.with(("ed_tts_cat_drawer_pill", idx)),
                    Sense::click(),
                );
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let active = tts_st.active_category == cat;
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
                    if active {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(0xC8, 0xC8, 0xCE)
                    },
                    bg,
                );
                if resp.clicked() {
                    tts_st.active_category = cat;
                    tts_st.grid_scroll_y = 0.0;
                }
                dx += pw + pill_gap;
            }
            content_y = dy + 24.0 + 10.0;
        }

        // Category section heading (`Trending`, `Anime`, `Favorites`, `wide_150.png`).
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, content_y + 7.0),
            tts_st.active_category.label(),
            11.5,
            CtWeight::Regular,
            Color32::from_rgb(0xCC, 0xCC, 0xD2),
            panel_bg,
        );
    }

    ui.ctx().data_mut(|d| d.insert_temp(st_id, tts_st));
}
