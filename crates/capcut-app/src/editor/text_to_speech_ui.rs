//! CapCut 10.0 `Text to speech` Inspector tab (`text_to_speech_ui.rs`).
//!
//! Renders the top `Custom voices [◆] | Text-to-speech` segmented switcher,
//! `"People are searching Adam"` search input, category filter strip & expandable
//! drawer, multi-criteria Filter popover, 2-column voice card grid, `Custom voices`
//! creator, live preview audition, and timeline `Generate speech` synthesis.

use std::sync::{Arc, Mutex};

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense, Stroke,
    StrokeKind, Vec2,
};
use timeline::{
    EditorWorkspaceState, TEXT_TO_SPEECH_CATEGORIES, TTS_FILTER_LANGUAGES, TextToSpeechFilter,
    TextToSpeechVoiceSpec, TtsAccentFilter, TtsAgeFilter, TtsCommercialFilter, TtsGenderFilter,
    TtsStyleFilter, TtsToneFilter, TtsVoiceCategory, filter_text_to_speech_voices,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::text_effects_ui::{
    paint_commercial_funnel, paint_drawer_chevron, paint_empty_favorites_state, paint_pro_diamond,
    paint_search_loupe, paint_star_glyph,
};
use super::tts_worker::{
    paint_audition_equalizer, poll_generate_tts_speech, poll_voice_audition,
    resolve_audition_sample_text, start_generate_tts_speech, start_voice_audition,
    stop_voice_audition,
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
    pub custom_creator_open: bool,
    pub custom_voice_name: String,
    pub custom_sample_path: String,
    pub custom_sample_duration_secs: f64,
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
            custom_creator_open: false,
            custom_voice_name: String::new(),
            custom_sample_path: String::new(),
            custom_sample_duration_secs: 10.0,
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
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    now: f64,
    is_text: bool,
) {
    let pad_x = 14.0;
    let left_x = (body_rect.min.x + pad_x).round();
    let right_x = (body_rect.max.x - pad_x).round();
    let inner_w = (right_x - left_x).max(160.0);

    let playing_voice_id = poll_voice_audition(ui.ctx());
    let generating_tts = poll_generate_tts_speech(ui.ctx(), state, ui_state, now);
    if playing_voice_id.is_some() || generating_tts {
        ui.ctx().request_repaint();
    }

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

    let mut content_y = (sep_y + 10.0).round();

    // Reserve fixed footer bar (`Generate speech` CTA, `full_001.png`).
    let footer_h = 40.0_f32;
    let footer_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x, (body_rect.max.y - footer_h).round()),
        body_rect.max,
    );

    if tts_st.sub_tab == TtsSubTab::TextToSpeech {
        // 3. Category strip (`★` + `Trending | English | Japanese | ...` + Filter funnel + Drawer `v`/`^`).
        let row_y = content_y;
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
        content_y = row_y + 24.0 + 10.0;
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

        let grid_rect = Rect::from_min_max(
            Pos2::new(left_x, (content_y + 22.0).round()),
            Pos2::new(right_x, (footer_rect.min.y - 4.0).max(content_y + 44.0)),
        );
        let filtered = filter_text_to_speech_voices(
            tts_st.active_category,
            &tts_st.search_query,
            &tts_st.filter,
            &state.favorite_tts_voice_ids,
        );
        paint_voice_card_grid(
            ui,
            grid_rect,
            &filtered,
            state,
            &mut tts_st,
            cleartype_text,
            panel_bg,
            playing_voice_id.as_deref(),
            now,
            is_text,
        );

        if tts_st.filter_popover_open {
            show_tts_filter_popover(
                ui.ctx(),
                filter_btn_r,
                &mut tts_st,
                cleartype_text,
            );
        }
    } else {
        paint_custom_voices_tab(
            ui,
            Rect::from_min_max(
                Pos2::new(left_x, content_y),
                Pos2::new(right_x, (footer_rect.min.y - 4.0).max(content_y + 120.0)),
            ),
            state,
            &mut tts_st,
            cleartype_text,
            panel_bg,
            is_text,
        );
    }

    // Footer separator + `Generate speech` button (`full_001.png`).
    paint_tts_footer_bar(
        ui,
        footer_rect,
        left_x,
        right_x,
        state,
        ui_state,
        cleartype_text,
        panel_bg,
        now,
        generating_tts,
        is_text,
    );

    ui.ctx().data_mut(|d| d.insert_temp(st_id, tts_st));
}

#[derive(Default)]
struct CustomSamplePickState {
    picking: bool,
    picked: Option<(String, f64)>,
}

fn custom_sample_pick_handle(ctx: &egui::Context) -> Arc<Mutex<CustomSamplePickState>> {
    let id = egui::Id::NULL.with("ed_tts_custom_sample_pick_arc");
    ctx.data(|d| d.get_temp::<Arc<Mutex<CustomSamplePickState>>>(id))
        .unwrap_or_else(|| {
            let arc = Arc::new(Mutex::new(CustomSamplePickState::default()));
            ctx.data_mut(|d| d.insert_temp(id, arc.clone()));
            arc
        })
}

fn apply_selected_custom_tts_voice(
    state: &mut EditorWorkspaceState,
    is_text: bool,
    custom_id: &str,
) {
    if is_text {
        if let Some(clip) = state.selected_text_clip_mut() {
            let st = clip
                .text_style
                .get_or_insert_with(::timeline::CaptionClip::default_text_style);
            st.set_custom_tts_voice(Some(custom_id));
        }
    } else {
        state.caption_style.set_custom_tts_voice(Some(custom_id));
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_custom_voices_tab(
    ui: &mut egui::Ui,
    area_rect: Rect,
    state: &mut EditorWorkspaceState,
    tts_st: &mut TextToSpeechUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    is_text: bool,
) {
    let pick_arc = custom_sample_pick_handle(ui.ctx());
    if let Ok(mut guard) = pick_arc.lock() {
        if let Some((path, dur)) = guard.picked.take() {
            tts_st.custom_sample_path = path;
            tts_st.custom_sample_duration_secs = dur.max(10.0);
            guard.picking = false;
        }
    }

    // 1. CapCut 10.0 dashed CTA banner: `Create your custom voice with 10 seconds of audio. Create` (`full_144.png`).
    let box_r = Rect::from_min_size(area_rect.min, Vec2::new(area_rect.width(), 68.0));
    let box_bg = Color32::from_rgb(0x22, 0x22, 0x25);
    ui.painter().rect_filled(box_r, CornerRadius::same(8), box_bg);
    let dash_stroke = Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x43));
    let corners = [
        box_r.left_top(),
        box_r.right_top(),
        box_r.right_bottom(),
        box_r.left_bottom(),
        box_r.left_top(),
    ];
    for seg in corners.windows(2) {
        ui.painter().add(egui::Shape::dashed_line(seg, dash_stroke, 3.0, 3.0));
    }

    let prompt = "Create your custom voice with 10 seconds of audio.";
    let link = "Create";
    let pw = cleartype_text.measure_width(
        ui,
        prompt,
        10.5,
        CtWeight::Regular,
        Color32::from_rgb(0xD8, 0xD8, 0xDE),
        box_bg,
    );
    let lw = cleartype_text.measure_width(
        ui,
        link,
        10.5,
        CtWeight::SemiBold,
        rgb(EditorPalette::BRAND_CYAN),
        box_bg,
    );
    let total_w = pw + 4.0 + lw;
    let start_x = (box_r.center().x - total_w * 0.5).round();
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(start_x, box_r.center().y),
        prompt,
        10.5,
        CtWeight::Regular,
        Color32::from_rgb(0xD8, 0xD8, 0xDE),
        box_bg,
    );
    let create_r = Rect::from_min_size(
        Pos2::new(start_x + pw + 2.0, box_r.center().y - 10.0),
        Vec2::new(lw + 8.0, 20.0),
    );
    let create_resp = ui.interact(
        create_r,
        egui::Id::NULL.with("ed_tts_custom_create_link"),
        Sense::click(),
    );
    if create_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(start_x + pw + 4.0, box_r.center().y),
        link,
        10.5,
        CtWeight::SemiBold,
        if create_resp.hovered() {
            rgb(EditorPalette::BRAND_CYAN_HOVER)
        } else {
            rgb(EditorPalette::BRAND_CYAN)
        },
        box_bg,
    );
    if create_resp.clicked() {
        tts_st.custom_creator_open = !tts_st.custom_creator_open;
    }

    let mut list_top = box_r.max.y + 12.0;

    // 2. Inline Custom Voice creator card when opened.
    if tts_st.custom_creator_open {
        let cr_bg = Color32::from_rgb(0x28, 0x28, 0x2C);
        let cr_r = Rect::from_min_size(
            Pos2::new(area_rect.min.x, list_top),
            Vec2::new(area_rect.width(), 102.0),
        );
        ui.painter().rect_filled(cr_r, CornerRadius::same(8), cr_bg);
        ui.painter().rect_stroke(
            cr_r,
            CornerRadius::same(8),
            Stroke::new(1.0, Color32::from_rgb(0x3B, 0x3B, 0x41)),
            StrokeKind::Inside,
        );
        let ix0 = cr_r.min.x + 10.0;
        let ix1 = cr_r.max.x - 10.0;

        let name_r = Rect::from_min_size(Pos2::new(ix0, cr_r.min.y + 10.0), Vec2::new(ix1 - ix0, 24.0));
        ui.painter()
            .rect_filled(name_r, CornerRadius::same(5), Color32::from_rgb(0x1E, 0x1E, 0x21));
        ui.scope_builder(egui::UiBuilder::new().max_rect(name_r.shrink2(Vec2::new(6.0, 2.0))), |ui| {
            ui.add_sized(
                name_r.shrink2(Vec2::new(6.0, 2.0)).size(),
                egui::TextEdit::singleline(&mut tts_st.custom_voice_name)
                    .id(egui::Id::NULL.with("ed_tts_custom_name_input"))
                    .frame(egui::Frame::NONE)
                    .hint_text("Voice name (e.g. Studio Narrator)")
                    .font(FontId::new(11.0, FontFamily::Proportional))
                    .text_color(Color32::WHITE),
            );
        });

        // Audio sample picker row (`>= 10s` WAV/MP3).
        let pick_r = Rect::from_min_size(Pos2::new(ix0, name_r.max.y + 8.0), Vec2::new(124.0, 22.0));
        let pick_resp = ui.interact(
            pick_r,
            egui::Id::NULL.with("ed_tts_custom_browse_btn"),
            Sense::click(),
        );
        if pick_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let pbg = Color32::from_rgb(0x34, 0x34, 0x3A);
        ui.painter().rect_filled(pick_r, CornerRadius::same(5), pbg);
        cleartype_text.paint_center_w(
            ui,
            pick_r.center(),
            "Choose 10s audio...",
            10.5,
            CtWeight::Regular,
            Color32::WHITE,
            pbg,
        );
        if pick_resp.clicked() {
            let arc = custom_sample_pick_handle(ui.ctx());
            let mut started = false;
            if let Ok(mut guard) = arc.lock() {
                if !guard.picking {
                    guard.picking = true;
                    started = true;
                }
            }
            if started {
                let ctx_clone = ui.ctx().clone();
                std::thread::spawn(move || {
                    let picked = super::media_context_menu::pick_single_file_win32(
                        "Choose 10+ second voice sample",
                        "Audio/Video files (*.wav;*.mp3;*.m4a;*.aac;*.flac;*.mp4)\0*.wav;*.mp3;*.m4a;*.aac;*.flac;*.mp4\0All files (*.*)\0*.*\0\0",
                    );
                    if let Ok(mut guard) = arc.lock() {
                        guard.picking = false;
                        if let Some(p) = picked {
                            let (dur, _, _, _) = media::probe_with_ffprobe(&p);
                            guard.picked = Some((p.to_string_lossy().replace('\\', "/"), dur));
                        }
                    }
                    ctx_clone.request_repaint();
                });
            }
        }
        let sample_lbl = if tts_st.custom_sample_path.trim().is_empty() {
            "Default 10s studio sample".to_owned()
        } else {
            tts_st
                .custom_sample_path
                .rsplit('/')
                .next()
                .unwrap_or(&tts_st.custom_sample_path)
                .to_owned()
        };
        let fitted_sample = truncate_fit(
            ui,
            cleartype_text,
            &sample_lbl,
            10.0,
            CtWeight::Regular,
            Color32::from_rgb(0x9C, 0x9C, 0xA4),
            cr_bg,
            (ix1 - pick_r.max.x - 10.0).max(40.0),
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(pick_r.max.x + 8.0, pick_r.center().y),
            &fitted_sample,
            10.0,
            CtWeight::Regular,
            Color32::from_rgb(0x9C, 0x9C, 0xA4),
            cr_bg,
        );

        let save_r = Rect::from_min_size(Pos2::new(ix1 - 140.0, cr_r.max.y - 30.0), Vec2::new(72.0, 22.0));
        let can_r = Rect::from_min_size(Pos2::new(ix1 - 62.0, cr_r.max.y - 30.0), Vec2::new(62.0, 22.0));
        let save_resp = ui.interact(
            save_r,
            egui::Id::NULL.with("ed_tts_custom_save_btn"),
            Sense::click(),
        );
        let can_resp = ui.interact(
            can_r,
            egui::Id::NULL.with("ed_tts_custom_cancel_btn"),
            Sense::click(),
        );
        if save_resp.hovered() || can_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let cyan = rgb(EditorPalette::BRAND_CYAN);
        ui.painter().rect_filled(save_r, CornerRadius::same(5), cyan);
        cleartype_text.paint_center_w(
            ui,
            save_r.center(),
            "Save voice",
            10.5,
            CtWeight::SemiBold,
            Color32::from_rgb(0x0E, 0x16, 0x18),
            cyan,
        );
        let cbg = Color32::from_rgb(0x35, 0x35, 0x3B);
        ui.painter().rect_filled(can_r, CornerRadius::same(5), cbg);
        cleartype_text.paint_center_w(ui, can_r.center(), "Cancel", 10.5, CtWeight::Regular, Color32::WHITE, cbg);

        if can_resp.clicked() {
            tts_st.custom_creator_open = false;
        } else if save_resp.clicked() {
            let cid = state.add_custom_tts_voice(
                tts_st.custom_voice_name.clone(),
                tts_st.custom_sample_path.clone(),
                tts_st.custom_sample_duration_secs.max(10.0),
                media::local_time_hms(),
            );
            apply_selected_custom_tts_voice(state, is_text, &cid);
            tts_st.custom_creator_open = false;
            tts_st.custom_voice_name.clear();
            tts_st.custom_sample_path.clear();
        }
        list_top = cr_r.max.y + 10.0;
    }

    // 3. Saved `Custom voices` card grid (2 columns matching built-in cards).
    let list_r = Rect::from_min_max(
        Pos2::new(area_rect.min.x, list_top),
        area_rect.max,
    );
    let q = tts_st.search_query.trim().to_ascii_lowercase();
    let custom_items: Vec<_> = state
        .custom_tts_voices
        .iter()
        .filter(|cv| q.is_empty() || cv.name.to_ascii_lowercase().contains(&q))
        .cloned()
        .collect();
    if custom_items.is_empty() {
        return;
    }
    let (_, selected_custom) = active_tts_voice_ids(state, is_text);
    let col_gap = 8.0_f32;
    let row_gap = 8.0_f32;
    let card_h = 54.0_f32;
    let col_w = ((list_r.width() - col_gap) * 0.5).floor().max(80.0);
    let mut select_custom_id: Option<String> = None;
    let mut delete_custom_id: Option<String> = None;

    ui.scope_builder(egui::UiBuilder::new().max_rect(list_r), |ui| {
        ui.set_clip_rect(list_r);
        for (idx, cv) in custom_items.iter().enumerate() {
            let col = idx % 2;
            let row = idx / 2;
            let cx = (list_r.min.x + (col as f32) * (col_w + col_gap)).round();
            let cy = (list_r.min.y + (row as f32) * (card_h + row_gap)).round();
            let card_r = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(col_w, card_h));
            if card_r.max.y < list_r.min.y || card_r.min.y > list_r.max.y {
                continue;
            }
            let del_r = Rect::from_center_size(
                Pos2::new(card_r.max.x - 14.0, card_r.center().y),
                Vec2::splat(18.0),
            );
            let card_resp = ui.interact(
                card_r.intersect(list_r),
                egui::Id::NULL.with(("ed_tts_custom_card", idx, &cv.id)),
                Sense::click(),
            );
            let del_resp = ui.interact(
                del_r.intersect(list_r),
                egui::Id::NULL.with(("ed_tts_custom_del", idx, &cv.id)),
                Sense::click(),
            );
            let hovered = card_resp.hovered() || del_resp.hovered();
            if hovered {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let is_sel = selected_custom.as_deref() == Some(cv.id.as_str());
            let card_bg = if is_sel {
                Color32::from_rgb(0x2F, 0x36, 0x3A)
            } else if hovered {
                Color32::from_rgb(0x34, 0x34, 0x39)
            } else {
                Color32::from_rgb(0x2C, 0x2C, 0x30)
            };
            ui.painter().rect_filled(card_r, CornerRadius::same(8), card_bg);
            if is_sel {
                ui.painter().rect_stroke(
                    card_r,
                    CornerRadius::same(8),
                    Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN)),
                    StrokeKind::Inside,
                );
            }
            let thumb_r = Rect::from_min_size(
                Pos2::new(card_r.min.x + 8.0, card_r.min.y + 8.0),
                Vec2::splat(38.0),
            );
            ui.painter()
                .rect_filled(thumb_r, CornerRadius::same(6), Color32::from_rgb(0x23, 0x45, 0x4B));
            cleartype_text.paint_center_w(
                ui,
                thumb_r.center(),
                "AI",
                12.0,
                CtWeight::SemiBold,
                rgb(EditorPalette::BRAND_CYAN),
                Color32::from_rgb(0x23, 0x45, 0x4B),
            );
            let tx = thumb_r.max.x + 9.0;
            let name_txt = truncate_fit(
                ui,
                cleartype_text,
                &cv.name,
                11.0,
                CtWeight::SemiBold,
                Color32::WHITE,
                card_bg,
                (card_r.max.x - tx - 24.0).max(20.0),
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(tx, (card_r.min.y + 18.0).round()),
                &name_txt,
                11.0,
                CtWeight::SemiBold,
                Color32::WHITE,
                card_bg,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(tx, (card_r.min.y + 36.0).round()),
                &format!("{:.1}s · {}", cv.duration_secs, cv.created_label),
                10.0,
                CtWeight::Regular,
                Color32::from_rgb(0x90, 0x90, 0x98),
                card_bg,
            );
            if hovered {
                cleartype_text.paint_center_w(
                    ui,
                    del_r.center(),
                    "×",
                    13.0,
                    CtWeight::SemiBold,
                    Color32::from_rgb(0xCC, 0xCC, 0xD2),
                    card_bg,
                );
            }
            if del_resp.clicked() {
                delete_custom_id = Some(cv.id.clone());
            } else if card_resp.clicked() {
                select_custom_id = Some(cv.id.clone());
            }
        }
    });

    if let Some(did) = delete_custom_id {
        state.remove_custom_tts_voice(&did);
    } else if let Some(sid) = select_custom_id {
        apply_selected_custom_tts_voice(state, is_text, &sid);
    }
    let _ = panel_bg;
}

fn active_tts_voice_ids(
    state: &EditorWorkspaceState,
    is_text: bool,
) -> (Option<String>, Option<String>) {
    if is_text {
        let s = state
            .selected_text_clip()
            .map(|c| c.effective_style(&state.caption_style));
        (
            s.and_then(|st| st.tts_voice_id.clone()),
            s.and_then(|st| st.tts_custom_voice_id.clone()),
        )
    } else {
        (
            state.caption_style.tts_voice_id.clone(),
            state.caption_style.tts_custom_voice_id.clone(),
        )
    }
}

fn apply_selected_tts_voice(state: &mut EditorWorkspaceState, is_text: bool, voice_id: &str) {
    if is_text {
        if let Some(clip) = state.selected_text_clip_mut() {
            let st = clip
                .text_style
                .get_or_insert_with(::timeline::CaptionClip::default_text_style);
            st.set_tts_voice(Some(voice_id));
        }
    } else {
        state.caption_style.set_tts_voice(Some(voice_id));
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_voice_card_grid(
    ui: &mut egui::Ui,
    grid_rect: Rect,
    voices: &[&'static TextToSpeechVoiceSpec],
    state: &mut EditorWorkspaceState,
    tts_st: &mut TextToSpeechUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    playing_voice_id: Option<&str>,
    now: f64,
    is_text: bool,
) {
    if voices.is_empty() {
        if tts_st.active_category == TtsVoiceCategory::Favorites
            && tts_st.search_query.trim().is_empty()
            && tts_st.filter.active_count() == 0
        {
            paint_empty_favorites_state(ui, grid_rect, cleartype_text, panel_bg, "No favorites yet");
        } else {
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(grid_rect.center().x.round(), (grid_rect.center().y - 6.0).round()),
                "No matching voices",
                11.5,
                CtWeight::Regular,
                Color32::from_rgb(0x88, 0x88, 0x92),
                panel_bg,
            );
        }
        return;
    }

    let (selected_builtin, _) = active_tts_voice_ids(state, is_text);
    let col_gap = 8.0_f32;
    let row_gap = 8.0_f32;
    let card_h = 54.0_f32;
    let col_w = ((grid_rect.width() - col_gap) * 0.5).floor().max(80.0);
    let rows = voices.len().div_ceil(2);
    let total_h = (rows as f32) * (card_h + row_gap);
    let max_scroll = (total_h - grid_rect.height()).max(0.0);
    if ui.rect_contains_pointer(grid_rect) {
        let wy = ui.input(|i| i.smooth_scroll_delta.y);
        if wy.abs() > 0.1 {
            tts_st.grid_scroll_y = (tts_st.grid_scroll_y - wy * 0.85).clamp(0.0, max_scroll);
        }
    }
    tts_st.grid_scroll_y = tts_st.grid_scroll_y.clamp(0.0, max_scroll);

    let mut toggle_fav_id: Option<&'static str> = None;
    let mut select_voice_id: Option<&'static str> = None;

    ui.scope_builder(egui::UiBuilder::new().max_rect(grid_rect), |ui| {
        ui.set_clip_rect(grid_rect);
        for (idx, voice) in voices.iter().enumerate() {
            let col = idx % 2;
            let row = idx / 2;
            let cx = (grid_rect.min.x + (col as f32) * (col_w + col_gap)).round();
            let cy = (grid_rect.min.y + (row as f32) * (card_h + row_gap) - tts_st.grid_scroll_y).round();
            let card_r = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(col_w, card_h));
            if card_r.max.y < grid_rect.min.y || card_r.min.y > grid_rect.max.y {
                continue;
            }

            let clip_hit = card_r.intersect(grid_rect);
            let is_selected = selected_builtin.as_deref() == Some(voice.id);
            let is_fav = state.is_tts_voice_favorite(voice.id);

            // Interact card base FIRST, then favorite star button on top so star clicks take priority.
            let star_r = Rect::from_center_size(
                Pos2::new(card_r.max.x - 16.0, card_r.center().y),
                Vec2::splat(20.0),
            );
            let star_hit = star_r.intersect(grid_rect);
            let card_resp = ui.interact(
                clip_hit,
                egui::Id::NULL.with(("ed_tts_card_sel", voice.id)),
                Sense::click(),
            );
            let star_resp = ui.interact(
                star_hit,
                egui::Id::NULL.with(("ed_tts_card_fav", voice.id)),
                Sense::click(),
            );
            let card_hovered = card_resp.hovered() || star_resp.hovered();
            if card_hovered {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }

            let card_bg = if is_selected {
                Color32::from_rgb(0x2F, 0x36, 0x3A)
            } else if card_hovered {
                Color32::from_rgb(0x34, 0x34, 0x39)
            } else {
                Color32::from_rgb(0x2C, 0x2C, 0x30)
            };
            ui.painter().rect_filled(card_r, CornerRadius::same(8), card_bg);
            if is_selected {
                ui.painter().rect_stroke(
                    card_r,
                    CornerRadius::same(8),
                    Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN)),
                    StrokeKind::Inside,
                );
            }

            // Thumbnail avatar / studio mic badge (`38x38px`).
            let thumb_r = Rect::from_min_size(
                Pos2::new(card_r.min.x + 8.0, card_r.min.y + 8.0),
                Vec2::splat(38.0),
            );
            paint_voice_thumbnail(ui.painter(), thumb_r, voice);
            if playing_voice_id == Some(voice.id) {
                paint_audition_equalizer(ui.painter(), thumb_r, now, rgb(EditorPalette::BRAND_CYAN));
            }

            // Title + optional Pro diamond + Subtitle (`Gentle`, `Angry`, `Multi-style`).
            let tx = thumb_r.max.x + 9.0;
            let max_title_x = (card_r.max.x - 28.0 - if voice.pro { 14.0 } else { 0.0 }).max(tx + 20.0);
            let title = truncate_fit(
                ui,
                cleartype_text,
                voice.name,
                11.0,
                CtWeight::SemiBold,
                Color32::from_rgb(0xEA, 0xEA, 0xEE),
                card_bg,
                max_title_x - tx,
            );
            let title_w = cleartype_text.measure_width(
                ui,
                &title,
                11.0,
                CtWeight::SemiBold,
                Color32::from_rgb(0xEA, 0xEA, 0xEE),
                card_bg,
            );
            let title_y = (card_r.min.y + 18.0).round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(tx, title_y),
                &title,
                11.0,
                CtWeight::SemiBold,
                Color32::from_rgb(0xEA, 0xEA, 0xEE),
                card_bg,
            );
            if voice.pro {
                paint_pro_diamond(
                    ui.painter(),
                    Pos2::new((tx + title_w + 9.0).min(card_r.max.x - 26.0), title_y),
                );
            }
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(tx, (card_r.min.y + 36.0).round()),
                voice.subtitle,
                10.0,
                CtWeight::Regular,
                Color32::from_rgb(0x90, 0x90, 0x98),
                card_bg,
            );

            // Favorite star circle (`full_001.png` visible on hover or when starred).
            if is_fav || card_hovered {
                ui.painter().circle_filled(
                    star_r.center(),
                    9.5,
                    Color32::from_rgb(0x21, 0x21, 0x24),
                );
                paint_star_glyph(
                    ui.painter(),
                    star_r.center(),
                    4.6,
                    if is_fav {
                        rgb(EditorPalette::BRAND_CYAN)
                    } else {
                        Color32::from_rgb(0xD8, 0xD8, 0xDE)
                    },
                    is_fav,
                );
            }

            if star_resp.clicked() {
                toggle_fav_id = Some(voice.id);
            } else if card_resp.clicked() {
                select_voice_id = Some(voice.id);
            }
        }
    });

    if let Some(vid) = toggle_fav_id {
        state.toggle_favorite_tts_voice(vid);
    }
    if let Some(vid) = select_voice_id {
        if playing_voice_id == Some(vid) {
            stop_voice_audition(ui.ctx());
        } else if let Some(spec) = voices.iter().find(|v| v.id == vid) {
            let sample = resolve_audition_sample_text(state, is_text);
            start_voice_audition(ui.ctx(), spec, sample);
        }
        apply_selected_tts_voice(state, is_text, vid);
    }
}

fn paint_voice_thumbnail(
    painter: &egui::Painter,
    thumb_r: Rect,
    voice: &TextToSpeechVoiceSpec,
) {
    let base = Color32::from_rgb(voice.avatar_rgb[0], voice.avatar_rgb[1], voice.avatar_rgb[2]);
    if voice.is_mic_icon {
        let mic_bg = Color32::from_rgb(
            voice.avatar_rgb[0] / 3 + 12,
            voice.avatar_rgb[1] / 3 + 12,
            voice.avatar_rgb[2] / 3 + 14,
        );
        painter.rect_filled(thumb_r, CornerRadius::same(6), mic_bg);
        let c = thumb_r.center();
        let fg = Color32::from_rgb(0xEB, 0xEB, 0xF0);
        // Condenser mic capsule + arc cradle + stand.
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(c.x, c.y - 3.5), Vec2::new(7.0, 11.0)),
            CornerRadius::same(3),
            fg,
        );
        painter.circle_stroke(Pos2::new(c.x, c.y - 1.5), 6.2, Stroke::new(1.3, fg));
        painter.rect_filled(
            Rect::from_min_max(Pos2::new(c.x - 6.8, c.y - 8.5), Pos2::new(c.x + 6.8, c.y - 2.0)),
            CornerRadius::ZERO,
            mic_bg,
        );
        painter.rect_filled(
            Rect::from_center_size(Pos2::new(c.x, c.y - 3.5), Vec2::new(7.0, 11.0)),
            CornerRadius::same(3),
            fg,
        );
        painter.line_segment([Pos2::new(c.x, c.y + 4.8), Pos2::new(c.x, c.y + 9.2)], Stroke::new(1.4, fg));
        painter.line_segment([Pos2::new(c.x - 4.5, c.y + 9.2), Pos2::new(c.x + 4.5, c.y + 9.2)], Stroke::new(1.4, fg));
    } else {
        painter.rect_filled(thumb_r, CornerRadius::same(6), base);
        let c = thumb_r.center();
        let shoulders = Rect::from_center_size(Pos2::new(c.x, thumb_r.max.y - 4.0), Vec2::new(24.0, 14.0));
        painter.rect_filled(
            shoulders.intersect(thumb_r),
            CornerRadius::same(7),
            Color32::from_rgb(0x28, 0x2B, 0x35),
        );
        painter.circle_filled(
            Pos2::new(c.x, c.y - 4.0),
            7.0,
            Color32::from_rgb(0xF1, 0xCC, 0xB8),
        );
        let hair_col = if voice.gender == TtsGenderFilter::Female {
            Color32::from_rgb(0x3B, 0x2A, 0x2E)
        } else {
            Color32::from_rgb(0x2A, 0x2A, 0x30)
        };
        painter.circle_filled(Pos2::new(c.x, c.y - 7.5), 5.6, hair_col);
        painter.circle_filled(
            Pos2::new(c.x, c.y - 3.5),
            6.1,
            Color32::from_rgb(0xF1, 0xCC, 0xB8),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn truncate_fit(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    s: &str,
    size: f32,
    weight: CtWeight,
    fg: Color32,
    bg: Color32,
    max_w: f32,
) -> String {
    if cleartype_text.measure_width(ui, s, size, weight, fg, bg) <= max_w {
        return s.to_owned();
    }
    let mut cur = String::new();
    for ch in s.chars() {
        cur.push(ch);
        let test = format!("{cur}...");
        if cleartype_text.measure_width(ui, &test, size, weight, fg, bg) > max_w {
            cur.pop();
            return format!("{cur}...");
        }
    }
    cur
}

#[allow(clippy::too_many_arguments)]
fn paint_tts_footer_bar(
    ui: &mut egui::Ui,
    footer_rect: Rect,
    _left_x: f32,
    right_x: f32,
    state: &EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    now: f64,
    generating: bool,
    is_text: bool,
) {
    ui.painter().rect_filled(footer_rect, CornerRadius::ZERO, panel_bg);
    ui.painter().line_segment(
        [footer_rect.min, Pos2::new(footer_rect.max.x, footer_rect.min.y)],
        Stroke::new(1.0, Color32::from_rgb(0x2C, 0x2C, 0x30)),
    );
    let (v_builtin, v_custom) = active_tts_voice_ids(state, is_text);
    let has_voice = v_builtin.is_some() || v_custom.is_some();
    let btn_r = Rect::from_min_size(
        Pos2::new((right_x - 106.0).round(), (footer_rect.center().y - 13.0).round()),
        Vec2::new(106.0, 26.0),
    );
    let resp = ui.interact(
        btn_r,
        egui::Id::NULL.with("ed_tts_generate_speech_btn"),
        Sense::click(),
    );
    let enabled = has_voice && !generating;
    let bg = if enabled {
        if resp.hovered() {
            rgb(EditorPalette::BRAND_CYAN_HOVER)
        } else {
            rgb(EditorPalette::BRAND_CYAN)
        }
    } else {
        Color32::from_rgb(0x1E, 0x3C, 0x3F)
    };
    if enabled && resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    ui.painter().rect_filled(btn_r, CornerRadius::same(6), bg);
    cleartype_text.paint_center_w(
        ui,
        btn_r.center(),
        if generating { "Generating..." } else { "Generate speech" },
        11.0,
        CtWeight::SemiBold,
        if enabled {
            Color32::from_rgb(0x0E, 0x16, 0x18)
        } else {
            Color32::from_rgb(0x5B, 0x7A, 0x7E)
        },
        bg,
    );
    if enabled && resp.clicked() {
        start_generate_tts_speech(ui.ctx(), state, ui_state, is_text, now);
    }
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
