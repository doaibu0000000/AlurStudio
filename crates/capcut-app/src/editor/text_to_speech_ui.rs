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
use timeline::{
    EditorWorkspaceState, TEXT_TO_SPEECH_CATEGORIES, TTS_FILTER_LANGUAGES, TextToSpeechFilter,
    TtsAccentFilter, TtsAgeFilter, TtsCommercialFilter, TtsGenderFilter, TtsStyleFilter,
    TtsToneFilter, TtsVoiceCategory,
};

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
    pub filter: TextToSpeechFilter,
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
            filter: TextToSpeechFilter::default(),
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
            if tts_st.filter_popover_open || tts_st.filter.active_count() > 0 {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                Color32::from_rgb(0xD0, 0xD0, 0xD6)
            },
        );
        if tts_st.filter.active_count() > 0 {
            ui.painter().circle_filled(
                Pos2::new(filter_btn_r.max.x - 4.0, filter_btn_r.min.y + 4.0),
                2.5,
                rgb(EditorPalette::BRAND_CYAN),
            );
        }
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

        if tts_st.filter_popover_open {
            show_tts_filter_popover(
                ui.ctx(),
                filter_btn_r,
                &mut tts_st,
                cleartype_text,
            );
        }
    }

    ui.ctx().data_mut(|d| d.insert_temp(st_id, tts_st));
}

/// Renders CapCut 10.0 `Text to speech` Filter popover (`full_157.png`, `full_170.png`):
/// `Commercial` (`All | Commercial`), `Age`, `Gender`, `Style`, `Tone`, `Language`, `Accent`.
fn show_tts_filter_popover(
    ctx: &egui::Context,
    anchor_btn: Rect,
    tts_st: &mut TextToSpeechUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    const POP_W: f32 = 204.0;
    const POP_H: f32 = 342.0;
    let screen = ctx.content_rect();
    let pop_x = (anchor_btn.max.x - POP_W + 26.0)
        .clamp(screen.min.x + 6.0, (screen.max.x - POP_W - 6.0).max(screen.min.x + 6.0))
        .round();
    let pop_y = (anchor_btn.max.y + 4.0)
        .clamp(screen.min.y + 6.0, (screen.max.y - POP_H - 6.0).max(screen.min.y + 6.0))
        .round();
    let pop_bg = Color32::from_rgb(0x28, 0x28, 0x2B);
    let pop_rect = Rect::from_min_size(Pos2::new(pop_x, pop_y), Vec2::new(POP_W, POP_H));
    let mut dropdown_anchor: Option<(usize, Rect, Vec<(String, bool)>)> = None;

    egui::Area::new(egui::Id::NULL.with("ed_tts_filter_popover"))
        .order(egui::Order::Foreground)
        .fixed_pos(pop_rect.min)
        .show(ctx, |ui| {
            ui.painter().rect_filled(pop_rect, CornerRadius::same(8), pop_bg);
            ui.painter().rect_stroke(
                pop_rect,
                CornerRadius::same(8),
                Stroke::new(1.0, Color32::from_rgb(0x3B, 0x3B, 0x41)),
                StrokeKind::Inside,
            );
            let px0 = pop_rect.min.x + 12.0;
            let px1 = pop_rect.max.x - 12.0;
            let inner_w = px1 - px0;

            // Header row: `Commercial` + optional `Reset` when filters are active.
            let mut y = (pop_rect.min.y + 12.0).round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(px0, y + 6.0),
                "Commercial",
                11.0,
                CtWeight::Regular,
                Color32::from_rgb(0xB4, 0xB4, 0xBC),
                pop_bg,
            );
            if tts_st.filter.active_count() > 0 {
                let rst_r = Rect::from_min_size(Pos2::new(px1 - 38.0, y - 2.0), Vec2::new(38.0, 18.0));
                let rst_resp = ui.interact(
                    rst_r,
                    egui::Id::NULL.with("ed_tts_flt_reset"),
                    Sense::click(),
                );
                if rst_resp.hovered() {
                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                }
                cleartype_text.paint_center_w(
                    ui,
                    rst_r.center(),
                    "Reset",
                    10.5,
                    CtWeight::SemiBold,
                    rgb(EditorPalette::BRAND_CYAN),
                    pop_bg,
                );
                if rst_resp.clicked() {
                    tts_st.filter.reset();
                    tts_st.open_filter_dropdown = None;
                    tts_st.grid_scroll_y = 0.0;
                }
            }

            // `All | Commercial` pill toggles (`full_157.png`).
            y += 18.0;
            let pill_w = ((inner_w - 8.0) * 0.5).floor();
            for (i, mode) in [TtsCommercialFilter::All, TtsCommercialFilter::Commercial]
                .into_iter()
                .enumerate()
            {
                let pr = Rect::from_min_size(
                    Pos2::new(px0 + (i as f32) * (pill_w + 8.0), y),
                    Vec2::new(pill_w, 24.0),
                );
                let resp = ui.interact(
                    pr,
                    egui::Id::NULL.with(("ed_tts_flt_comm", i)),
                    Sense::click(),
                );
                if resp.hovered() {
                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                }
                let active = tts_st.filter.commercial == mode;
                let bg = if active {
                    Color32::from_rgb(0x4E, 0x4E, 0x54)
                } else if resp.hovered() {
                    Color32::from_rgb(0x36, 0x36, 0x3B)
                } else {
                    Color32::from_rgb(0x31, 0x31, 0x36)
                };
                ui.painter().rect_filled(pr, CornerRadius::same(12), bg);
                cleartype_text.paint_center_w(
                    ui,
                    pr.center(),
                    mode.label(),
                    11.0,
                    if active { CtWeight::SemiBold } else { CtWeight::Regular },
                    if active {
                        Color32::WHITE
                    } else {
                        Color32::from_rgb(0xC6, 0xC6, 0xCE)
                    },
                    bg,
                );
                if resp.clicked() {
                    tts_st.filter.commercial = mode;
                    tts_st.open_filter_dropdown = None;
                    tts_st.grid_scroll_y = 0.0;
                }
            }
            y += 32.0;

            let lang_val = tts_st
                .filter
                .language
                .as_deref()
                .unwrap_or("All")
                .to_owned();
            let combos: [(&str, &str); 6] = [
                ("Age", tts_st.filter.age.label()),
                ("Gender", tts_st.filter.gender.label()),
                ("Style", tts_st.filter.style.label()),
                ("Tone", tts_st.filter.tone.label()),
                ("Language", lang_val.as_str()),
                ("Accent", tts_st.filter.accent.label()),
            ];

            for (idx, (label, current_val)) in combos.iter().enumerate() {
                let is_open = tts_st.open_filter_dropdown == Some(idx);
                let combo_r = paint_filter_combo_row(
                    ui,
                    idx,
                    px0,
                    y,
                    inner_w,
                    label,
                    current_val,
                    is_open,
                    pop_bg,
                    cleartype_text,
                );
                if let Some(click_resp) = combo_r.1 {
                    if click_resp {
                        tts_st.open_filter_dropdown = if is_open { None } else { Some(idx) };
                    }
                }
                if tts_st.open_filter_dropdown == Some(idx) {
                    let items: Vec<(String, bool)> = match idx {
                        0 => TtsAgeFilter::ALL
                            .iter()
                            .map(|a| (a.label().to_owned(), tts_st.filter.age == *a))
                            .collect(),
                        1 => TtsGenderFilter::ALL
                            .iter()
                            .map(|g| (g.label().to_owned(), tts_st.filter.gender == *g))
                            .collect(),
                        2 => TtsStyleFilter::ALL
                            .iter()
                            .map(|s| (s.label().to_owned(), tts_st.filter.style == *s))
                            .collect(),
                        3 => TtsToneFilter::ALL
                            .iter()
                            .map(|t| (t.label().to_owned(), tts_st.filter.tone == *t))
                            .collect(),
                        4 => TTS_FILTER_LANGUAGES
                            .iter()
                            .map(|l| ((*l).to_owned(), lang_val == *l))
                            .collect(),
                        _ => TtsAccentFilter::ALL
                            .iter()
                            .map(|ac| (ac.label().to_owned(), tts_st.filter.accent == *ac))
                            .collect(),
                    };
                    dropdown_anchor = Some((idx, combo_r.0, items));
                }
                y += 47.0;
            }
        });

    if let Some((dd_idx, anchor_r, items)) = dropdown_anchor {
        let item_h = 24.0_f32;
        let vis_h = ((items.len() as f32) * item_h + 8.0).min(164.0);
        let max_y = (screen.max.y - vis_h - 4.0).max(screen.min.y + 4.0);
        let dd_y = (anchor_r.max.y + 2.0).min(max_y);
        let dd_rect = Rect::from_min_size(Pos2::new(anchor_r.min.x, dd_y), Vec2::new(anchor_r.width(), vis_h));
        let dd_bg = Color32::from_rgb(0x22, 0x22, 0x25);
        let mut chosen: Option<usize> = None;

        egui::Area::new(egui::Id::NULL.with("ed_tts_filter_dropdown_menu"))
            .order(egui::Order::Tooltip)
            .fixed_pos(dd_rect.min)
            .show(ctx, |ui| {
                ui.painter().rect_filled(dd_rect, CornerRadius::same(6), dd_bg);
                ui.painter().rect_stroke(
                    dd_rect,
                    CornerRadius::same(6),
                    Stroke::new(1.0, Color32::from_rgb(0x42, 0x42, 0x48)),
                    StrokeKind::Inside,
                );
                let inner_dd = dd_rect.shrink2(Vec2::new(4.0, 4.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(inner_dd), |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt(("ed_tts_flt_dd_scroll", dd_idx))
                        .max_height(inner_dd.height())
                        .show(ui, |ui| {
                            for (opt_idx, (txt, selected)) in items.iter().enumerate() {
                                let (ir, iresp) = ui.allocate_exact_size(
                                    Vec2::new(inner_dd.width(), item_h),
                                    Sense::click(),
                                );
                                if iresp.hovered() {
                                    ctx.set_cursor_icon(CursorIcon::PointingHand);
                                }
                                let row_bg = if *selected || iresp.hovered() {
                                    Color32::from_rgb(0x34, 0x34, 0x3A)
                                } else {
                                    dd_bg
                                };
                                if *selected || iresp.hovered() {
                                    ui.painter().rect_filled(ir, CornerRadius::same(4), row_bg);
                                }
                                if *selected {
                                    let cp = Pos2::new(ir.min.x + 9.0, ir.center().y);
                                    let cyan = rgb(EditorPalette::BRAND_CYAN);
                                    ui.painter().line_segment(
                                        [Pos2::new(cp.x - 3.0, cp.y), Pos2::new(cp.x - 0.5, cp.y + 2.8)],
                                        Stroke::new(1.5, cyan),
                                    );
                                    ui.painter().line_segment(
                                        [Pos2::new(cp.x - 0.5, cp.y + 2.8), Pos2::new(cp.x + 4.0, cp.y - 2.6)],
                                        Stroke::new(1.5, cyan),
                                    );
                                }
                                cleartype_text.paint_left_center_w(
                                    ui,
                                    Pos2::new(ir.min.x + 20.0, ir.center().y),
                                    txt,
                                    11.0,
                                    if *selected { CtWeight::SemiBold } else { CtWeight::Regular },
                                    if *selected { Color32::WHITE } else { Color32::from_rgb(0xD2, 0xD2, 0xD8) },
                                    row_bg,
                                );
                                if iresp.clicked() {
                                    chosen = Some(opt_idx);
                                }
                            }
                        });
                });
            });

        if let Some(opt_idx) = chosen {
            match dd_idx {
                0 => tts_st.filter.age = TtsAgeFilter::ALL[opt_idx],
                1 => tts_st.filter.gender = TtsGenderFilter::ALL[opt_idx],
                2 => tts_st.filter.style = TtsStyleFilter::ALL[opt_idx],
                3 => tts_st.filter.tone = TtsToneFilter::ALL[opt_idx],
                4 => {
                    let chosen_lang = TTS_FILTER_LANGUAGES[opt_idx];
                    tts_st.filter.language = if chosen_lang == "All" {
                        None
                    } else {
                        Some(chosen_lang.to_owned())
                    };
                }
                _ => tts_st.filter.accent = TtsAccentFilter::ALL[opt_idx],
            }
            tts_st.open_filter_dropdown = None;
            tts_st.grid_scroll_y = 0.0;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_filter_combo_row(
    ui: &mut egui::Ui,
    idx: usize,
    px0: f32,
    y: f32,
    inner_w: f32,
    label: &str,
    current_val: &str,
    is_open: bool,
    pop_bg: Color32,
    cleartype_text: &mut ClearTypeTextCache,
) -> (Rect, Option<bool>) {
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(px0, y + 6.0),
        label,
        11.0,
        CtWeight::Regular,
        Color32::from_rgb(0xB4, 0xB4, 0xBC),
        pop_bg,
    );
    let combo_r = Rect::from_min_size(Pos2::new(px0, y + 16.0), Vec2::new(inner_w, 24.0));
    let resp = ui.interact(
        combo_r,
        egui::Id::NULL.with(("ed_tts_flt_combo", idx)),
        Sense::click(),
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if is_open {
        Color32::from_rgb(0x3A, 0x3A, 0x40)
    } else if resp.hovered() {
        Color32::from_rgb(0x36, 0x36, 0x3B)
    } else {
        Color32::from_rgb(0x32, 0x32, 0x37)
    };
    ui.painter().rect_filled(combo_r, CornerRadius::same(5), bg);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(combo_r.min.x + 10.0, combo_r.center().y),
        current_val,
        11.0,
        CtWeight::Regular,
        Color32::WHITE,
        bg,
    );
    let chev_c = Pos2::new(combo_r.max.x - 11.0, combo_r.center().y);
    let s = if is_open { -1.0 } else { 1.0 };
    let col = Color32::from_rgb(0xA6, 0xA6, 0xB0);
    ui.painter().line_segment(
        [Pos2::new(chev_c.x - 3.2, chev_c.y - 1.5 * s), Pos2::new(chev_c.x, chev_c.y + 1.8 * s)],
        Stroke::new(1.3, col),
    );
    ui.painter().line_segment(
        [Pos2::new(chev_c.x, chev_c.y + 1.8 * s), Pos2::new(chev_c.x + 3.2, chev_c.y - 1.5 * s)],
        Stroke::new(1.3, col),
    );
    (combo_r, Some(resp.clicked()))
}
