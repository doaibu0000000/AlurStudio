//! CapCut 10.0 `Video > Basic > Lip sync` inspector section & `Select voice` popup.

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use timeline::{EditorWorkspaceState, UniformScaleCheckState};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;
use crate::video_blend_ui::{paint_four_point_sparkle, paint_section_checkbox};
use crate::video_transform_ui::{paint_small_caret, VideoBasicAction, VideoInspectorFeedback};

struct VoicePreset {
    name: &'static str,
    tag: &'static str,
    pro: bool,
    lang: &'static str,
    avatar_rgb: [u8; 3],
}

const VOICE_PRESETS: [VoicePreset; 8] = [
    VoicePreset { name: "Furious Miser", tag: "Expressive", pro: true, lang: "English", avatar_rgb: [0xC9, 0x5B, 0x38] },
    VoicePreset { name: "Big Mouth", tag: "Joyful", pro: true, lang: "English", avatar_rgb: [0xC8, 0x3C, 0x3C] },
    VoicePreset { name: "Ms. Gu", tag: "Serious", pro: true, lang: "Chinese", avatar_rgb: [0x4B, 0x52, 0x62] },
    VoicePreset { name: "Rumbling Clo...", tag: "Flat", pro: true, lang: "Chinese", avatar_rgb: [0xD9, 0x7E, 0x8A] },
    VoicePreset { name: "Calm Creator", tag: "Friendly", pro: true, lang: "Chinese", avatar_rgb: [0x6A, 0x73, 0x7D] },
    VoicePreset { name: "Angry Coach", tag: "Excited", pro: false, lang: "Chinese", avatar_rgb: [0x3E, 0x45, 0x52] },
    VoicePreset { name: "Lani", tag: "Magnetic", pro: true, lang: "Chinese", avatar_rgb: [0x9C, 0x7E, 0x66] },
    VoicePreset { name: "Energetic Girl", tag: "Joyful", pro: true, lang: "Chinese", avatar_rgb: [0x58, 0x7A, 0x9E] },
];

/// Estimates vertical height of the `Lip sync` section for scroll clamping.
#[must_use]
pub fn estimate_lip_sync_section_height(expanded: bool, tab: u8) -> f32 {
    if !expanded {
        44.0
    } else if tab == 0 {
        328.0
    } else {
        196.0
    }
}

/// Renders CapCut 10.0 `Video > Basic > Lip sync`.
#[allow(clippy::too_many_arguments)]
pub fn render_lip_sync_section(
    ui: &mut egui::Ui,
    state: &mut EditorWorkspaceState,
    scroll_rect: Rect,
    left_x: f32,
    right_x: f32,
    content_w: f32,
    y: &mut f32,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
    feedback: &mut VideoInspectorFeedback,
) {
    let text_primary = rgb(EditorPalette::TEXT_PRIMARY);
    let div_color = Color32::from_rgb(0x37, 0x37, 0x37);

    ui.painter().rect_filled(
        Rect::from_min_size(Pos2::new(left_x, y.round()), Vec2::new(content_w, 1.0)),
        CornerRadius::ZERO,
        div_color,
    );

    let hdr_h = if state.lip_sync_expanded { 40.0 } else { 44.0 };
    let hdr_rect = Rect::from_min_size(Pos2::new(left_x, y.round()), Vec2::new(content_w, hdr_h));
    let hdr_cy = hdr_rect.center().y.round();

    let fx = state.selected_basic_fx().cloned().unwrap_or_default();
    let chk_rect = Rect::from_min_size(Pos2::new(left_x, (hdr_cy - 6.0).round()), Vec2::splat(12.0));
    let chk_state = if fx.lip_sync_enabled {
        UniformScaleCheckState::Checked
    } else {
        UniformScaleCheckState::Unchecked
    };
    if let Some(next_enabled) =
        paint_section_checkbox(ui, "ed_vlipsync_chk", chk_rect, scroll_rect, chk_state)
    {
        state.lip_sync_enabled = next_enabled;
        state.mutate_selected_basic_fx(true, |b| b.lip_sync_enabled = next_enabled);
        if next_enabled {
            state.lip_sync_expanded = true;
        }
        feedback.pause_playback = true;
    }

    let lbl_x = (chk_rect.max.x + 8.0).round();
    let lbl_w = cleartype_text.measure_width(ui, "Lip sync", 11.5, CtWeight::Medium, text_primary, panel_bg);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(lbl_x, hdr_cy),
        "Lip sync",
        11.5,
        CtWeight::Medium,
        text_primary,
        panel_bg,
    );
    let badge_x = (lbl_x + lbl_w + 6.0).round();
    let bfill = Color32::from_rgb(0x87, 0x7B, 0xF4);
    let bw = cleartype_text.measure_width(ui, "Try free", 9.5, CtWeight::SemiBold, Color32::WHITE, bfill) + 10.0;
    let brect = Rect::from_min_size(Pos2::new(badge_x, (hdr_cy - 7.0).round()), Vec2::new(bw.round(), 14.0));
    ui.painter().rect_filled(brect, CornerRadius::same(4), bfill);
    cleartype_text.paint_center_w(ui, brect.center(), "Try free", 9.5, CtWeight::SemiBold, Color32::WHITE, bfill);

    let caret_x = (brect.max.x + 8.0).round();
    paint_small_caret(
        ui.painter(),
        Pos2::new(caret_x, hdr_cy),
        state.lip_sync_expanded,
        Color32::from_rgb(0xA4, 0xA4, 0xAC),
    );
    let fold_hit = Rect::from_min_max(
        Pos2::new(lbl_x - 2.0, hdr_rect.min.y + 6.0),
        Pos2::new(caret_x + 12.0, hdr_rect.max.y - 6.0),
    )
    .intersect(scroll_rect);
    if fold_hit.is_positive() {
        let fold_resp = ui.interact(fold_hit, egui::Id::NULL.with("ed_vlipsync_fold"), Sense::click());
        if fold_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if fold_resp.clicked() {
            state.lip_sync_expanded = !state.lip_sync_expanded;
        }
    }

    *y += hdr_h;
    if !state.lip_sync_expanded {
        return;
    }

    let fx = state.selected_basic_fx().cloned().unwrap_or_default();
    let controls_enabled = fx.lip_sync_enabled;
    let fg_color = if controls_enabled {
        text_primary
    } else {
        Color32::from_rgba_unmultiplied(text_primary.r(), text_primary.g(), text_primary.b(), 90)
    };

    // --- 1. Mode pills: `Enter text` | `Add audio` ---
    let pill_y = y.round();
    for (idx, label, w) in [(0u8, "Enter text", 76.0_f32), (1u8, "Add audio", 80.0_f32)] {
        let px = if idx == 0 { left_x } else { left_x + 84.0 };
        let prect = Rect::from_min_size(Pos2::new(px, pill_y), Vec2::new(w, 26.0));
        let active = fx.lip_sync_tab == idx;
        let phit = prect.intersect(scroll_rect);
        let presp = if controls_enabled && phit.is_positive() {
            Some(ui.interact(phit, egui::Id::NULL.with(("ed_vlipsync_tab", idx)), Sense::click()))
        } else {
            None
        };
        if presp.as_ref().is_some_and(egui::Response::hovered) {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let pbg = if active {
            Color32::from_rgb(0x46, 0x46, 0x4C)
        } else {
            Color32::from_rgb(0x2E, 0x2E, 0x33)
        };
        ui.painter().rect_filled(prect, CornerRadius::same(13), pbg);
        let pfg = if active { fg_color } else { Color32::from_rgb(0x98, 0x98, 0xA0) };
        cleartype_text.paint_center_w(ui, prect.center(), label, 11.0, CtWeight::Medium, pfg, pbg);
        if presp.is_some_and(|r| r.clicked()) {
            state.lip_sync_tab = idx;
            state.mutate_selected_basic_fx(false, |b| b.lip_sync_tab = idx);
            feedback.pause_playback = true;
        }
    }
    *y += 36.0;

    if fx.lip_sync_tab == 0 {
        // --- 2a. Multiline speech text ---
        let prompt_rect = Rect::from_min_size(Pos2::new(left_x, y.round()), Vec2::new(content_w, 86.0));
        let prompt_bg = Color32::from_rgb(0x18, 0x18, 0x1A);
        ui.painter().rect_filled(prompt_rect, CornerRadius::same(6), prompt_bg);
        let inner_prompt = prompt_rect.shrink2(Vec2::new(10.0, 8.0));
        let mut speech_buf = fx.lip_sync_text.clone();
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner_prompt), |ui| {
            let te = ui.add_enabled(
                controls_enabled,
                egui::TextEdit::multiline(&mut speech_buf)
                    .desired_width(inner_prompt.width())
                    .desired_rows(4)
                    .frame(egui::Frame::NONE)
                    .hint_text(
                        egui::RichText::new("Enter what you want the person to say")
                            .size(11.5)
                            .color(Color32::from_rgb(0x64, 0x64, 0x6C)),
                    )
                    .font(egui::FontId::proportional(11.5))
                    .text_color(fg_color),
            );
            if te.changed() {
                state.lip_sync_text = speech_buf.clone();
                state.mutate_selected_basic_fx(false, |b| b.lip_sync_text = speech_buf.clone());
            }
        });
        *y += 96.0;

        // --- 2b. `Select voice ?` + `More voices ∨` ---
        let sv_y = y.round();
        let sv_cy = (sv_y + 12.0).round();
        let sv_w = cleartype_text.measure_width(ui, "Select voice", 11.0, CtWeight::Regular, fg_color, panel_bg);
        cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, sv_cy), "Select voice", 11.0, CtWeight::Regular, fg_color, panel_bg);
        ui.painter().image(
            editor_icons.help_tip.id(),
            Rect::from_min_size(Pos2::new((left_x + sv_w + 5.0).round(), (sv_cy - 5.0).round()), Vec2::splat(10.0)),
            uv,
            Color32::from_rgb(0x88, 0x88, 0x90),
        );

        let popup_id = egui::Id::NULL.with("ed_vlipsync_voices_open");
        let mut voices_open = controls_enabled && ui.ctx().data(|d| d.get_temp::<bool>(popup_id)).unwrap_or(false);
        let mv_w = 96.0;
        let mv_rect = Rect::from_min_size(Pos2::new((right_x - mv_w).round(), sv_y), Vec2::new(mv_w, 24.0));
        let mv_hit = mv_rect.intersect(scroll_rect);
        let mv_resp = if controls_enabled && mv_hit.is_positive() {
            Some(ui.interact(mv_hit, egui::Id::NULL.with("ed_vlipsync_mv_btn"), Sense::click()))
        } else {
            None
        };
        if mv_resp.as_ref().is_some_and(egui::Response::hovered) {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if mv_resp.as_ref().is_some_and(egui::Response::clicked) {
            voices_open = !voices_open;
            ui.ctx().data_mut(|d| d.insert_temp(popup_id, voices_open));
        }
        let mv_bg = if voices_open || mv_resp.as_ref().is_some_and(egui::Response::hovered) {
            Color32::from_rgb(0x3B, 0x3B, 0x40)
        } else {
            Color32::from_rgb(0x33, 0x33, 0x37)
        };
        ui.painter().rect_filled(mv_rect, CornerRadius::same(4), mv_bg);
        cleartype_text.paint_left_center_w(ui, Pos2::new(mv_rect.min.x + 8.0, mv_rect.center().y.round()), "More voices", 11.0, CtWeight::Medium, fg_color, mv_bg);
        let cx = mv_rect.max.x - 11.0;
        let cy = mv_rect.center().y;
        let st = Stroke::new(1.3, Color32::from_rgb(0xC0, 0xC0, 0xC6));
        if voices_open {
            ui.painter().line_segment([Pos2::new(cx - 3.0, cy + 1.5), Pos2::new(cx, cy - 1.8)], st);
            ui.painter().line_segment([Pos2::new(cx, cy - 1.8), Pos2::new(cx + 3.0, cy + 1.5)], st);
        } else {
            ui.painter().line_segment([Pos2::new(cx - 3.0, cy - 1.5), Pos2::new(cx, cy + 1.8)], st);
            ui.painter().line_segment([Pos2::new(cx, cy + 1.8), Pos2::new(cx + 3.0, cy - 1.5)], st);
        }

        if voices_open {
            paint_more_voices_popup(ui, state, mv_rect, popup_id, text_primary, editor_icons, cleartype_text, uv, feedback);
        }
        *y += 32.0;

        // --- 2c. 2 quick voice cards (`Furious Miser`, `Big Mouth`) ---
        let card_gap = 8.0;
        let card_w = ((content_w - card_gap) * 0.5).floor();
        for col in 0..2usize {
            let cx0 = left_x + (col as f32) * (card_w + card_gap);
            let crect = Rect::from_min_size(Pos2::new(cx0, y.round()), Vec2::new(card_w, 50.0));
            paint_voice_card(ui, state, col, crect, Some(scroll_rect), text_primary, editor_icons, cleartype_text, uv, controls_enabled, feedback);
        }
        *y += 62.0;
    } else {
        // --- `Add audio` placeholder ---
        let box_rect = Rect::from_min_size(Pos2::new(left_x, y.round()), Vec2::new(content_w, 48.0));
        ui.painter().rect_filled(box_rect, CornerRadius::same(6), Color32::from_rgb(0x18, 0x18, 0x1A));
        cleartype_text.paint_center_w(
            ui,
            box_rect.center(),
            "Select an audio clip on the timeline",
            11.0,
            CtWeight::Regular,
            Color32::from_rgb(0x78, 0x78, 0x80),
            Color32::from_rgb(0x18, 0x18, 0x1A),
        );
        *y += 60.0;
    }

    // --- 3. `Keep background sound` toggle ---
    let kbs_cy = (*y + 10.0).round();
    cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, kbs_cy), "Keep background sound", 11.0, CtWeight::Regular, fg_color, panel_bg);
    let sw_rect = Rect::from_min_size(Pos2::new((right_x - 30.0).round(), (kbs_cy - 8.0).round()), Vec2::new(30.0, 16.0));
    let sw_hit = sw_rect.intersect(scroll_rect);
    let sw_resp = if controls_enabled && sw_hit.is_positive() {
        Some(ui.interact(sw_hit, egui::Id::NULL.with("ed_vlipsync_kbs"), Sense::click()))
    } else {
        None
    };
    if sw_resp.as_ref().is_some_and(egui::Response::hovered) {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let sw_bg = if fx.lip_sync_keep_bg_sound { rgb(EditorPalette::BRAND_CYAN) } else { Color32::from_rgb(0x4A, 0x4A, 0x50) };
    ui.painter().rect_filled(sw_rect, CornerRadius::same(8), sw_bg);
    let thumb_x = if fx.lip_sync_keep_bg_sound { sw_rect.max.x - 8.0 } else { sw_rect.min.x + 8.0 };
    ui.painter().circle_filled(Pos2::new(thumb_x, sw_rect.center().y), 5.5, Color32::WHITE);
    if sw_resp.is_some_and(|r| r.clicked()) {
        let next = !fx.lip_sync_keep_bg_sound;
        state.lip_sync_keep_bg_sound = next;
        state.mutate_selected_basic_fx(true, |b| b.lip_sync_keep_bg_sound = next);
        feedback.pause_playback = true;
    }
    *y += 30.0;

    // --- 4. Credits row + `✦ Generate` (`1 use`) ---
    let cred_cy = (*y + 10.0).round();
    let est_txt = "Estimated credits needed";
    let est_w = cleartype_text.measure_width(ui, est_txt, 11.0, CtWeight::Regular, fg_color, panel_bg);
    cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, cred_cy), est_txt, 11.0, CtWeight::Regular, fg_color, panel_bg);
    let sp_x = (left_x + est_w + 10.0).round();
    paint_four_point_sparkle(ui.painter(), Pos2::new(sp_x, cred_cy), 4.5, rgb(EditorPalette::BRAND_CYAN));
    cleartype_text.paint_left_center_w(ui, Pos2::new(sp_x + 8.0, cred_cy), "0", 11.0, CtWeight::Regular, fg_color, panel_bg);
    let old_x = sp_x + 20.0;
    cleartype_text.paint_left_center_w(ui, Pos2::new(old_x, cred_cy), "2", 11.0, CtWeight::Regular, Color32::from_rgb(0x78, 0x78, 0x80), panel_bg);
    ui.painter().line_segment([Pos2::new(old_x - 1.0, cred_cy), Pos2::new(old_x + 7.0, cred_cy)], Stroke::new(1.0, Color32::from_rgb(0x78, 0x78, 0x80)));
    ui.painter().image(
        editor_icons.help_tip.id(),
        Rect::from_min_size(Pos2::new(old_x + 12.0, (cred_cy - 5.0).round()), Vec2::splat(10.0)),
        uv,
        Color32::from_rgb(0x88, 0x88, 0x90),
    );

    let left_num = format!("{}", state.credits_balance);
    let num_w = cleartype_text.measure_width(ui, &left_num, 11.0, CtWeight::Regular, Color32::from_rgb(0x90, 0x90, 0x98), panel_bg);
    let clbl_w = cleartype_text.measure_width(ui, "Credits left", 11.0, CtWeight::Regular, Color32::from_rgb(0x90, 0x90, 0x98), panel_bg);
    ui.painter().line_segment([Pos2::new(right_x - 5.0, cred_cy - 3.0), Pos2::new(right_x - 2.0, cred_cy)], Stroke::new(1.2, Color32::from_rgb(0x90, 0x90, 0x98)));
    ui.painter().line_segment([Pos2::new(right_x - 2.0, cred_cy), Pos2::new(right_x - 5.0, cred_cy + 3.0)], Stroke::new(1.2, Color32::from_rgb(0x90, 0x90, 0x98)));
    cleartype_text.paint_left_center_w(ui, Pos2::new((right_x - 8.0 - num_w - 2.0).round(), cred_cy), &left_num, 11.0, CtWeight::Regular, Color32::from_rgb(0x90, 0x90, 0x98), panel_bg);
    cleartype_text.paint_left_center_w(ui, Pos2::new((right_x - 8.0 - num_w - clbl_w - 8.0).round(), cred_cy), "Credits left", 11.0, CtWeight::Regular, Color32::from_rgb(0x90, 0x90, 0x98), panel_bg);
    *y += 26.0;

    let btn_w = 96.0;
    let btn_rect = Rect::from_min_size(Pos2::new((right_x - btn_w).round(), y.round()), Vec2::new(btn_w, 26.0));
    let btn_hit = btn_rect.intersect(scroll_rect);
    let btn_resp = if controls_enabled && btn_hit.is_positive() {
        Some(ui.interact(btn_hit, egui::Id::NULL.with("ed_vlipsync_go"), Sense::click()))
    } else {
        None
    };
    let hovered = btn_resp.as_ref().is_some_and(egui::Response::hovered);
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let btn_bg = if !controls_enabled {
        Color32::from_rgb(0x0B, 0x5C, 0x62)
    } else if hovered {
        Color32::from_rgb(0x16, 0xD4, 0xE0)
    } else {
        rgb(EditorPalette::BRAND_CYAN)
    };
    ui.painter().rect_filled(btn_rect, CornerRadius::same(5), btn_bg);
    let dark_fg = if controls_enabled { Color32::from_rgb(0x10, 0x10, 0x12) } else { Color32::from_rgb(0x40, 0x40, 0x46) };
    paint_four_point_sparkle(ui.painter(), Pos2::new(btn_rect.min.x + 18.0, btn_rect.center().y), 4.5, dark_fg);
    cleartype_text.paint_left_center_w(ui, Pos2::new(btn_rect.min.x + 28.0, btn_rect.center().y.round()), "Generate", 11.5, CtWeight::SemiBold, dark_fg, btn_bg);
    let pill_rect = Rect::from_min_size(Pos2::new(btn_rect.max.x - 34.0, btn_rect.min.y - 7.0), Vec2::new(34.0, 14.0));
    let pill_bg = Color32::from_rgb(0x28, 0x28, 0x2D);
    ui.painter().rect(pill_rect, CornerRadius::same(4), pill_bg, Stroke::new(1.0, Color32::from_rgb(0x48, 0x48, 0x50)), StrokeKind::Inside);
    cleartype_text.paint_center_w(ui, pill_rect.center(), "1 use", 9.0, CtWeight::Medium, text_primary, pill_bg);
    if btn_resp.is_some_and(|r| r.clicked()) {
        feedback.pause_playback = true;
        feedback.action = Some(VideoBasicAction::RunLipSync);
    }
    *y += 38.0;
}

#[allow(clippy::too_many_arguments)]
fn paint_voice_card(
    ui: &mut egui::Ui,
    state: &mut EditorWorkspaceState,
    idx: usize,
    rect: Rect,
    clip_opt: Option<Rect>,
    text_primary: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
    enabled: bool,
    feedback: &mut VideoInspectorFeedback,
) {
    let v = &VOICE_PRESETS[idx];
    let selected = state.selected_basic_fx().map_or(state.lip_sync_voice_idx, |b| b.lip_sync_voice_idx) == idx;
    let hit = clip_opt.map_or(rect, |c| rect.intersect(c));
    let resp = if enabled && hit.is_positive() {
        Some(ui.interact(hit, egui::Id::NULL.with(("ed_vlipsync_vcard", idx, rect.min.y as i32)), Sense::click()))
    } else {
        None
    };
    if resp.as_ref().is_some_and(egui::Response::hovered) {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if resp.as_ref().is_some_and(egui::Response::hovered) {
        Color32::from_rgb(0x36, 0x36, 0x3B)
    } else {
        Color32::from_rgb(0x2C, 0x2C, 0x30)
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(6),
        bg,
        if selected { Stroke::new(1.2, rgb(EditorPalette::BRAND_CYAN)) } else { Stroke::NONE },
        StrokeKind::Inside,
    );
    let av = Rect::from_min_size(Pos2::new(rect.min.x + 8.0, rect.min.y + 8.0), Vec2::splat(34.0));
    ui.painter().rect_filled(av, CornerRadius::same(4), Color32::from_rgb(v.avatar_rgb[0], v.avatar_rgb[1], v.avatar_rgb[2]));
    ui.painter().circle_filled(Pos2::new(av.center().x, av.center().y - 3.0), 6.0, Color32::from_rgb(0xEB, 0xC8, 0xA8));

    let tx = av.max.x + 8.0;
    let nw = cleartype_text.measure_width(ui, v.name, 11.0, CtWeight::Medium, text_primary, bg);
    cleartype_text.paint_left_center_w(ui, Pos2::new(tx, rect.min.y + 17.0), v.name, 11.0, CtWeight::Medium, text_primary, bg);
    if v.pro {
        ui.painter().image(
            editor_icons.proj_vip_diamond.id(),
            Rect::from_min_size(Pos2::new((tx + nw + 4.0).min(rect.max.x - 16.0), rect.min.y + 11.0), Vec2::splat(12.0)),
            uv,
            Color32::WHITE,
        );
    }
    cleartype_text.paint_left_center_w(ui, Pos2::new(tx, rect.min.y + 34.0), v.tag, 10.0, CtWeight::Regular, Color32::from_rgb(0x90, 0x90, 0x98), bg);
    if resp.is_some_and(|r| r.clicked()) {
        state.lip_sync_voice_idx = idx;
        state.mutate_selected_basic_fx(false, |b| b.lip_sync_voice_idx = idx);
        feedback.pause_playback = true;
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_more_voices_popup(
    ui: &mut egui::Ui,
    state: &mut EditorWorkspaceState,
    anchor: Rect,
    popup_id: egui::Id,
    text_primary: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
    feedback: &mut VideoInspectorFeedback,
) {
    let screen = ui.ctx().content_rect();
    let pw = 336.0;
    let ph = 356.0;
    let px = (anchor.max.x - pw).max(screen.min.x + 8.0);
    let py = if anchor.max.y + 6.0 + ph <= screen.max.y - 8.0 {
        anchor.max.y + 6.0
    } else {
        (anchor.min.y - 6.0 - ph).max(screen.min.y + 8.0)
    };
    let popup_rect = Rect::from_min_size(Pos2::new(px, py), Vec2::new(pw, ph));
    let bg = Color32::from_rgb(0x24, 0x24, 0x28);

    if ui.input(|i| i.key_pressed(egui::Key::Escape))
        || ui.input(|i| {
            i.pointer.primary_pressed()
                && i.pointer.interact_pos().is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
        })
    {
        ui.ctx().data_mut(|d| d.insert_temp(popup_id, false));
        return;
    }

    let search_id = egui::Id::NULL.with("ed_vlipsync_vsearch");
    let lang_id = egui::Id::NULL.with("ed_vlipsync_vlang");
    let vtab_id = egui::Id::NULL.with("ed_vlipsync_vtab");
    let mut query = ui.ctx().data(|d| d.get_temp::<String>(search_id)).unwrap_or_default();
    let mut active_lang = ui.ctx().data(|d| d.get_temp::<usize>(lang_id)).unwrap_or(3usize);
    let mut active_vtab = ui.ctx().data(|d| d.get_temp::<usize>(vtab_id)).unwrap_or(1usize);

    egui::Area::new(egui::Id::NULL.with("ed_vlipsync_vpopup"))
        .order(egui::Order::Debug)
        .fixed_pos(popup_rect.min)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_rect.size(), Sense::click());
            ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
            ui.painter().rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, Color32::from_rgb(0x3E, 0x3E, 0x44)), StrokeKind::Inside);

            cleartype_text.paint_center_w(ui, Pos2::new(rect.center().x, rect.min.y + 18.0), "Select voice", 12.0, CtWeight::Medium, text_primary, bg);
            let close_r = Rect::from_center_size(Pos2::new(rect.max.x - 18.0, rect.min.y + 18.0), Vec2::splat(16.0));
            let close_resp = ui.interact(close_r, egui::Id::NULL.with("ed_vlipsync_vclose"), Sense::click());
            let xcol = if close_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::WHITE
            } else {
                Color32::from_rgb(0x98, 0x98, 0xA0)
            };
            ui.painter().line_segment([Pos2::new(close_r.center().x - 4.0, close_r.center().y - 4.0), Pos2::new(close_r.center().x + 4.0, close_r.center().y + 4.0)], Stroke::new(1.3, xcol));
            ui.painter().line_segment([Pos2::new(close_r.center().x + 4.0, close_r.center().y - 4.0), Pos2::new(close_r.center().x - 4.0, close_r.center().y + 4.0)], Stroke::new(1.3, xcol));
            if close_resp.clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(popup_id, false));
            }
            ui.painter().rect_filled(Rect::from_min_size(Pos2::new(rect.min.x, rect.min.y + 35.0), Vec2::new(rect.width(), 1.0)), CornerRadius::ZERO, Color32::from_rgb(0x37, 0x37, 0x3C));

            let pad = 14.0;
            let iw = rect.width() - pad * 2.0;
            // Tabs: `Custom voices 💎` | `Text-to-speech`
            let tab_r = Rect::from_min_size(Pos2::new(rect.min.x + pad, rect.min.y + 46.0), Vec2::new(iw, 26.0));
            let tab_bg_idle = Color32::from_rgb(0x1B, 0x1B, 0x1E);
            let tab_bg_act = Color32::from_rgb(0x3A, 0x3A, 0x40);
            ui.painter().rect_filled(tab_r, CornerRadius::same(5), tab_bg_idle);
            let t_left = Rect::from_min_size(Pos2::new(tab_r.min.x + 1.0, tab_r.min.y + 1.0), Vec2::new(iw * 0.5 - 1.0, 24.0));
            let t_right = Rect::from_min_size(Pos2::new(tab_r.center().x, tab_r.min.y + 1.0), Vec2::new(iw * 0.5 - 1.0, 24.0));
            for (ti, tr) in [(0usize, t_left), (1usize, t_right)] {
                let tresp = ui.interact(tr, egui::Id::NULL.with(("ed_vlipsync_vtab_btn", ti)), Sense::click());
                if tresp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if tresp.clicked() {
                    active_vtab = ti;
                    ui.ctx().data_mut(|d| d.insert_temp(vtab_id, active_vtab));
                }
                if active_vtab == ti {
                    ui.painter().rect_filled(tr, CornerRadius::same(4), tab_bg_act);
                }
            }
            cleartype_text.paint_center_w(
                ui,
                t_left.center(),
                "Custom voices",
                11.0,
                if active_vtab == 0 { CtWeight::Medium } else { CtWeight::Regular },
                if active_vtab == 0 { text_primary } else { Color32::from_rgb(0xA8, 0xA8, 0xB0) },
                if active_vtab == 0 { tab_bg_act } else { tab_bg_idle },
            );
            ui.painter().image(
                editor_icons.proj_vip_diamond.id(),
                Rect::from_min_size(Pos2::new(t_left.max.x - 14.0, t_left.center().y - 6.0), Vec2::splat(12.0)),
                uv,
                Color32::WHITE,
            );
            cleartype_text.paint_center_w(
                ui,
                t_right.center(),
                "Text-to-speech",
                11.0,
                if active_vtab == 1 { CtWeight::Medium } else { CtWeight::Regular },
                if active_vtab == 1 { text_primary } else { Color32::from_rgb(0xA8, 0xA8, 0xB0) },
                if active_vtab == 1 { tab_bg_act } else { tab_bg_idle },
            );

            // Search bar
            let srect = Rect::from_min_size(Pos2::new(rect.min.x + pad, rect.min.y + 82.0), Vec2::new(iw, 26.0));
            ui.painter().rect(srect, CornerRadius::same(4), Color32::from_rgb(0x1A, 0x1A, 0x1D), Stroke::new(1.0, Color32::from_rgb(0x38, 0x38, 0x3E)), StrokeKind::Inside);
            let inner_s = Rect::from_min_max(Pos2::new(srect.min.x + 24.0, srect.min.y + 4.0), Pos2::new(srect.max.x - 8.0, srect.max.y - 4.0));
            ui.painter().circle_stroke(Pos2::new(srect.min.x + 12.0, srect.center().y - 1.0), 4.0, Stroke::new(1.2, Color32::from_rgb(0x88, 0x88, 0x90)));
            ui.scope_builder(egui::UiBuilder::new().max_rect(inner_s), |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut query)
                        .desired_width(inner_s.width())
                        .frame(egui::Frame::NONE)
                        .hint_text(egui::RichText::new("People are searching Adam").size(11.0).color(Color32::from_rgb(0x64, 0x64, 0x6C)))
                        .font(egui::FontId::proportional(11.0))
                        .text_color(text_primary),
                );
            });
            ui.ctx().data_mut(|d| d.insert_temp(search_id, query.clone()));

            if active_vtab == 0 {
                // `Custom voices` empty CTA card
                ui.painter().rect_filled(Rect::from_min_size(Pos2::new(rect.min.x + pad, rect.min.y + 116.0), Vec2::new(iw, 1.0)), CornerRadius::ZERO, Color32::from_rgb(0x37, 0x37, 0x3C));
                let card_r = Rect::from_min_size(Pos2::new(rect.min.x + pad, rect.min.y + 130.0), Vec2::new(iw, 68.0));
                let card_bg = Color32::from_rgb(0x28, 0x28, 0x2D);
                ui.painter().rect(card_r, CornerRadius::same(6), card_bg, Stroke::new(1.0, Color32::from_rgb(0x42, 0x42, 0x4A)), StrokeKind::Inside);
                let msg = "Create your custom voice with 10 seconds of audio.";
                let cta = "Create";
                let mw = cleartype_text.measure_width(ui, msg, 11.0, CtWeight::Regular, text_primary, card_bg);
                let cw = cleartype_text.measure_width(ui, cta, 11.0, CtWeight::Medium, rgb(EditorPalette::BRAND_CYAN), card_bg);
                let total_w = mw + 5.0 + cw;
                let sx = (card_r.center().x - total_w * 0.5).round();
                let cy = card_r.center().y.round();
                cleartype_text.paint_left_center_w(ui, Pos2::new(sx, cy), msg, 11.0, CtWeight::Regular, text_primary, card_bg);
                let cta_r = Rect::from_min_size(Pos2::new((sx + mw + 5.0).round(), cy - 9.0), Vec2::new(cw + 4.0, 18.0));
                let cta_resp = ui.interact(cta_r, egui::Id::NULL.with("ed_vlipsync_vcreate"), Sense::click());
                if cta_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                cleartype_text.paint_left_center_w(ui, Pos2::new((sx + mw + 5.0).round(), cy), cta, 11.0, CtWeight::Medium, rgb(EditorPalette::BRAND_CYAN), card_bg);
            } else {
                // Language pills
                let langs = ["English", "Japanese", "Korean", "Chinese"];
                let mut lx = rect.min.x + pad;
                let ly = rect.min.y + 120.0;
                for (li, ltxt) in langs.into_iter().enumerate() {
                    let lw = cleartype_text.measure_width(ui, ltxt, 10.5, CtWeight::Regular, text_primary, bg) + 18.0;
                    let lr = Rect::from_min_size(Pos2::new(lx, ly), Vec2::new(lw, 22.0));
                    let lresp = ui.interact(lr, egui::Id::NULL.with(("ed_vlipsync_lang", li)), Sense::click());
                    if lresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    let lbg = if active_lang == li { Color32::from_rgb(0x46, 0x46, 0x4C) } else { Color32::from_rgb(0x30, 0x30, 0x35) };
                    ui.painter().rect_filled(lr, CornerRadius::same(11), lbg);
                    cleartype_text.paint_center_w(ui, lr.center(), ltxt, 10.5, CtWeight::Regular, text_primary, lbg);
                    if lresp.clicked() {
                        active_lang = li;
                        ui.ctx().data_mut(|d| d.insert_temp(lang_id, active_lang));
                    }
                    lx += lw + 6.0;
                }

                let lang_name = langs[active_lang];
                cleartype_text.paint_left_center_w(ui, Pos2::new(rect.min.x + pad, rect.min.y + 156.0), lang_name, 11.0, CtWeight::Medium, text_primary, bg);

                // 2-column grid of voices
                let q = query.trim().to_ascii_lowercase();
                let filtered: Vec<usize> = VOICE_PRESETS
                    .iter()
                    .enumerate()
                    .filter(|(_, v)| (v.lang == lang_name || !q.is_empty()) && (q.is_empty() || v.name.to_ascii_lowercase().contains(&q)))
                    .map(|(i, _)| i)
                    .take(6)
                    .collect();
                let cw = (iw - 8.0) * 0.5;
                for (slot, vi) in filtered.into_iter().enumerate() {
                    let row = slot / 2;
                    let col = slot % 2;
                    let cr = Rect::from_min_size(
                        Pos2::new(rect.min.x + pad + (col as f32) * (cw + 8.0), rect.min.y + 170.0 + (row as f32) * 56.0),
                        Vec2::new(cw, 48.0),
                    );
                    paint_voice_card(ui, state, vi, cr, None, text_primary, editor_icons, cleartype_text, uv, true, feedback);
                }
            }

            // Bottom-right `OK` button
            let ok_r = Rect::from_min_size(Pos2::new(rect.max.x - pad - 60.0, rect.max.y - 34.0), Vec2::new(60.0, 24.0));
            let ok_resp = ui.interact(ok_r, egui::Id::NULL.with("ed_vlipsync_vok"), Sense::click());
            if ok_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let ok_bg = if ok_resp.hovered() { Color32::from_rgb(0x4C, 0x4C, 0x54) } else { Color32::from_rgb(0x3D, 0x3D, 0x44) };
            ui.painter().rect_filled(ok_r, CornerRadius::same(4), ok_bg);
            cleartype_text.paint_center_w(ui, ok_r.center(), "OK", 11.0, CtWeight::Medium, text_primary, ok_bg);
            if ok_resp.clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(popup_id, false));
            }
        });
}
