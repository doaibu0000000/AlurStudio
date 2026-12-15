//! CapCut 9.9-matched `Video > Retouch` inspector sub-tab.
//!
//! Renders the complete scrollable `Face` retouch layout: category pill chips, `Single face`
//! selector, `Auto styles` grid, `Skin` sliders + 10 tone swatches, `Face` reshape sliders,
//! `Features` (`Eyes | Nose | Mouth | Eyebrow`), `Makeup` category pills + `Looks` grid,
//! collapsed `Manual` section, floating overlay scrollbar, and fixed `Save as preset` footer.

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Badge {
    None,
    Pro,
    Free,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct RetouchSlider {
    label: &'static str,
    badge: Badge,
    centered: bool,
}

const BODY_AUTO_SLIDERS: [RetouchSlider; 13] = [
    RetouchSlider { label: "Head", badge: Badge::None, centered: false },
    RetouchSlider { label: "Neck", badge: Badge::Free, centered: false },
    RetouchSlider { label: "Arms", badge: Badge::Free, centered: false },
    RetouchSlider { label: "Straight shoulders", badge: Badge::Pro, centered: false },
    RetouchSlider { label: "Wide shoulders", badge: Badge::Pro, centered: true },
    RetouchSlider { label: "Body", badge: Badge::None, centered: false },
    RetouchSlider { label: "Waist", badge: Badge::None, centered: false },
    RetouchSlider { label: "Slim legs", badge: Badge::None, centered: false },
    RetouchSlider { label: "Long legs", badge: Badge::None, centered: false },
    RetouchSlider { label: "Chest", badge: Badge::Free, centered: true },
    RetouchSlider { label: "Hips", badge: Badge::Pro, centered: true },
    RetouchSlider { label: "Smooth", badge: Badge::None, centered: false },
    RetouchSlider { label: "Brighten", badge: Badge::None, centered: false },
];

const BODY_MANUAL_TABS: [&str; 3] = ["Stretch", "Slim", "Resize"];

const TOP_PILLS: [&str; 5] = ["Face", "Body", "Hair", "Face presets", "Body presets"];

const AUTO_STYLE_PRESETS: [(&str, [u8; 3]); 14] = [
    ("None", [0x26, 0x26, 0x28]),
    ("Dolly Classic", [0x8C, 0x7A, 0x6A]),
    ("Cherry Snow", [0x76, 0x6B, 0x6D]),
    ("Soda blue", [0x6E, 0x74, 0x73]),
    ("Holly... Game", [0x5B, 0x52, 0x4E]),
    ("Native", [0x72, 0x6A, 0x64]),
    ("Americano", [0x7A, 0x68, 0x5C]),
    ("Highlighter", [0x6D, 0x6D, 0x72]),
    ("Soft Glam", [0x6F, 0x63, 0x5D]),
    ("Foxy Eyes", [0x6B, 0x66, 0x74]),
    ("Diamo... Gray", [0x5A, 0x5E, 0x62]),
    ("Chic Eyes", [0x78, 0x76, 0x77]),
    ("Gentlemanly", [0x6E, 0x60, 0x57]),
    ("Deep Eyes", [0x78, 0x66, 0x66]),
];

const SKIN_SLIDERS: [RetouchSlider; 8] = [
    RetouchSlider { label: "Clear", badge: Badge::None, centered: false },
    RetouchSlider { label: "Smooth", badge: Badge::None, centered: false },
    RetouchSlider { label: "Whitening", badge: Badge::None, centered: false },
    RetouchSlider { label: "Clear blemishes", badge: Badge::Pro, centered: false },
    RetouchSlider { label: "Even", badge: Badge::Pro, centered: false },
    RetouchSlider { label: "Plump", badge: Badge::Pro, centered: false },
    RetouchSlider { label: "Smile lines", badge: Badge::Free, centered: false },
    RetouchSlider { label: "Dark circles", badge: Badge::Free, centered: false },
];

const SKIN_TONES: [[u8; 3]; 9] = [
    [0xB5, 0x97, 0x8B],
    [0xB8, 0x9C, 0x84],
    [0xA6, 0x80, 0x5F],
    [0x86, 0x5D, 0x3E],
    [0x73, 0x54, 0x40],
    [0x6A, 0x4A, 0x39],
    [0x65, 0x42, 0x34],
    [0x72, 0x56, 0x40],
    [0x4C, 0x3E, 0x39],
];

const FACE_SLIDERS: [RetouchSlider; 12] = [
    RetouchSlider { label: "Small Face", badge: Badge::Pro, centered: false },
    RetouchSlider { label: "Slim", badge: Badge::None, centered: true },
    RetouchSlider { label: "Width", badge: Badge::Pro, centered: true },
    RetouchSlider { label: "Jaw", badge: Badge::Pro, centered: false },
    RetouchSlider { label: "Cheekbones", badge: Badge::Pro, centered: false },
    RetouchSlider { label: "Shorten", badge: Badge::None, centered: false },
    RetouchSlider { label: "V shape", badge: Badge::Pro, centered: false },
    RetouchSlider { label: "Chin Length", badge: Badge::None, centered: true },
    RetouchSlider { label: "Lower", badge: Badge::Pro, centered: true },
    RetouchSlider { label: "Middle", badge: Badge::Pro, centered: true },
    RetouchSlider { label: "Upper", badge: Badge::Pro, centered: true },
    RetouchSlider { label: "Hairline", badge: Badge::Pro, centered: true },
];

const FEATURE_TABS: [&str; 4] = ["Eyes", "Nose", "Mouth", "Eyebrow"];

const FEATURE_EYE_SLIDERS: [RetouchSlider; 6] = [
    RetouchSlider { label: "Size", badge: Badge::None, centered: false },
    RetouchSlider { label: "Bright Eye", badge: Badge::Free, centered: false },
    RetouchSlider { label: "Distance", badge: Badge::None, centered: true },
    RetouchSlider { label: "Inner", badge: Badge::Pro, centered: false },
    RetouchSlider { label: "Position", badge: Badge::Pro, centered: true },
    RetouchSlider { label: "Slant", badge: Badge::Pro, centered: true },
];

const MAKEUP_TABS: [&str; 11] = [
    "Looks",
    "Eyelashes",
    "Eye shadow",
    "Eyeliner",
    "Eyebrow",
    "Lipstick",
    "Blush",
    "Trimming",
    "Highlights",
    "Freckles",
    "Eye Color",
];

const MAKEUP_LOOK_PRESETS: [(&str, bool, [u8; 3]); 12] = [
    ("None", false, [0x26, 0x26, 0x28]),
    ("Party Tipsy", true, [0x8B, 0x5C, 0x5A]),
    ("Ancient Kor...", true, [0x62, 0x5B, 0x5C]),
    ("Summer Br...", true, [0x94, 0x73, 0x62]),
    ("Eileen Mak...", false, [0x8C, 0x76, 0x67]),
    ("Peppermint", false, [0x7B, 0x80, 0x88]),
    ("After School", true, [0x8F, 0x70, 0x74]),
    ("Killer Smoke", true, [0x75, 0x64, 0x58]),
    ("", true, [0x7E, 0x62, 0x5C]),
    ("", false, [0x8A, 0x6F, 0x68]),
    ("", false, [0x6E, 0x4A, 0x48]),
    ("", true, [0x7F, 0x62, 0x62]),
];

/// Renders CapCut 9.9 `Video > Retouch` inside `rect` with a fixed bottom `Save as preset` footer.
#[allow(clippy::too_many_arguments)]
pub fn render_retouch_sub_tab(
    ui: &mut egui::Ui,
    rect: Rect,
    scroll_y: &mut f32,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) {
    let top_sel_id = egui::Id::NULL.with("ed_vret_top_pill");
    let top_sel_initial = ui.ctx().data(|d| d.get_temp::<usize>(top_sel_id)).unwrap_or(0);
    let show_save_footer = !matches!(top_sel_initial, 3 | 4);
    let footer_h = if show_save_footer { 36.0 } else { 0.0 };
    let scroll_rect = Rect::from_min_max(rect.min, Pos2::new(rect.max.x, (rect.max.y - footer_h).max(rect.min.y)));
    let footer_rect = Rect::from_min_max(Pos2::new(rect.min.x, scroll_rect.max.y), rect.max);

    let left_x = (scroll_rect.min.x + 12.0).round();
    let right_x = (scroll_rect.max.x - 12.0).round();
    let content_w = (right_x - left_x).max(120.0);

    let total_h = match top_sel_initial {
        1 => 760.0,
        3 | 4 => 220.0,
        _ => 1600.0,
    };
    let max_scroll = (total_h - scroll_rect.height()).max(0.0);
    let focus_auto_id = egui::Id::NULL.with("ed_vret_focus_auto");
    let focus_auto = ui.ctx().data(|d| d.get_temp::<bool>(focus_auto_id)).unwrap_or(false);
    if focus_auto {
        let mut px = left_x;
        let mut rows = 1usize;
        for &lbl in &TOP_PILLS {
            let tw = cleartype_text.measure_width(
                ui,
                lbl,
                10.5,
                CtWeight::Medium,
                Color32::WHITE,
                Color32::from_rgb(0x3A, 0x3A, 0x3E),
            );
            let pw = (tw + 20.0).round();
            if px + pw > right_x + 1.0 && px > left_x {
                px = left_x;
                rows += 1;
            }
            px += pw + 6.0;
        }
        let pills_h = (rows as f32) * 22.0 + ((rows - 1) as f32) * 6.0 + 8.0;
        *scroll_y = (pills_h + 8.0 + 38.0).clamp(0.0, max_scroll);
        ui.ctx().data_mut(|d| d.insert_temp(focus_auto_id, false));
    } else if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| scroll_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            *scroll_y = (*scroll_y - dy).clamp(0.0, max_scroll);
        }
    } else {
        *scroll_y = scroll_y.clamp(0.0, max_scroll);
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(scroll_rect), |ui| {
        ui.set_clip_rect(scroll_rect);
        let mut y = (scroll_rect.min.y + 12.0 - *scroll_y).round();

        // 1. Wrapped top pills: `Face | Body | Hair | Face presets` / `Body presets`.
        let mut top_sel = top_sel_initial;
        paint_pill_group(ui, "ed_vret_top", &TOP_PILLS, &mut top_sel, true, left_x, right_x, &mut y, scroll_rect, cleartype_text);
        ui.ctx().data_mut(|d| d.insert_temp(top_sel_id, top_sel));
        y += 8.0;

        if top_sel == 1 {
            // --- `Retouch > Body` ---
            let auto_on = paint_retouch_section_header(ui, "ed_vret_b_auto", "Auto", false, true, left_x, right_x, y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);
            y += 30.0;
            for (i, sl) in BODY_AUTO_SLIDERS.iter().enumerate() {
                paint_retouch_slider(ui, "ed_vret_ba", i, sl, auto_on, left_x, right_x, &mut y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);
            }
            y += 4.0;

            let man_on = paint_retouch_section_header(ui, "ed_vret_b_man", "Manual", false, true, left_x, right_x, y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);
            y += 30.0;
            let bm_id = egui::Id::NULL.with("ed_vret_bm_pill");
            let mut bm_sel = ui.ctx().data(|d| d.get_temp::<usize>(bm_id)).unwrap_or(0);
            paint_pill_group(ui, "ed_vret_bm", &BODY_MANUAL_TABS, &mut bm_sel, man_on, left_x, right_x, &mut y, scroll_rect, cleartype_text);
            ui.ctx().data_mut(|d| d.insert_temp(bm_id, bm_sel));
            y += 4.0;
            let active_lbl = BODY_MANUAL_TABS[bm_sel.min(BODY_MANUAL_TABS.len() - 1)];
            let manual_sl = RetouchSlider { label: active_lbl, badge: Badge::None, centered: true };
            paint_retouch_slider(ui, "ed_vret_bm_sl", bm_sel, &manual_sl, man_on, left_x, right_x, &mut y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);

            if max_scroll > 0.5 {
                let track_h = (scroll_rect.height() - 16.0).max(20.0);
                let ratio = (scroll_rect.height() / total_h).clamp(0.12, 0.85);
                let thumb_h = (track_h * ratio).max(24.0);
                let t = (*scroll_y / max_scroll).clamp(0.0, 1.0);
                let ty = scroll_rect.min.y + 8.0 + t * (track_h - thumb_h);
                ui.painter().rect_filled(
                    Rect::from_min_size(Pos2::new(scroll_rect.max.x - 6.0, ty), Vec2::new(4.0, thumb_h)),
                    CornerRadius::same(2),
                    Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 76),
                );
            }
            return;
        }

        if matches!(top_sel, 3 | 4) {
            // --- `Retouch > Face presets` / `Body presets` empty state (`No presets`) ---
            // Exact pixel-measured CapCut 9.9 icon geometry (`40×40` logical, `stroke: 2.6px`, `#5E5E60`).
            let empty_top = y;
            let empty_h = (scroll_rect.max.y - empty_top).max(120.0);
            let center = Pos2::new(scroll_rect.center().x.round(), (empty_top + empty_h * 0.44).round());
            let icon_c = Color32::from_rgb(0x5E, 0x5E, 0x60);
            let stroke_w = 2.6_f32;
            let stroke = Stroke::new(stroke_w, icon_c);

            // Person head circle (diameter ~22px outer, r_mid = 9.8px, centered slightly left of total box).
            let head_c = Pos2::new(center.x - 1.5, center.y - 9.0);
            ui.painter().circle_stroke(head_c, 9.8, stroke);

            // Left shoulder: smooth 90° quarter-circle arc dropping straight down at the bottom-left.
            let arc_cx = center.x - 9.0;
            let arc_cy = center.y + 18.0;
            let arc_r = 9.8_f32;
            let mut shoulder = Vec::with_capacity(28);
            shoulder.push(Pos2::new(arc_cx - arc_r, center.y + 20.0));
            for i in 0..=24 {
                let a = std::f32::consts::PI + (i as f32 / 24.0) * std::f32::consts::FRAC_PI_2;
                shoulder.push(Pos2::new(arc_cx + a.cos() * arc_r, arc_cy + a.sin() * arc_r));
            }
            shoulder.push(Pos2::new(center.x + 1.0, arc_cy - arc_r));
            ui.painter().add(egui::Shape::line(shoulder, stroke));

            // Two right-hand horizontal flat bars (exact `stroke_w` tall, flat square caps).
            let top_bar_y = arc_cy - arc_r;
            let bot_bar_y = center.y + 18.7;
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(center.x + 8.0, top_bar_y - stroke_w * 0.5),
                    Pos2::new(center.x + 17.0, top_bar_y + stroke_w * 0.5),
                ),
                CornerRadius::ZERO,
                icon_c,
            );
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(center.x + 7.2, bot_bar_y - stroke_w * 0.5),
                    Pos2::new(center.x + 21.0, bot_bar_y + stroke_w * 0.5),
                ),
                CornerRadius::ZERO,
                icon_c,
            );

            cleartype_text.paint_center_w(
                ui,
                Pos2::new(center.x, (center.y + 39.0).round()),
                "No presets",
                11.0,
                CtWeight::Regular,
                Color32::from_rgb(0x70, 0x70, 0x75),
                panel_bg,
            );
            return;
        }

        // 2. `Single face` dropdown box.
        let combo = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(content_w, 24.0));
        ui.painter().rect_filled(combo, CornerRadius::same(4), Color32::from_rgb(0x2E, 0x2E, 0x31));
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(combo.min.x + 8.0, combo.center().y.round()),
            "Single face",
            11.0,
            CtWeight::Regular,
            Color32::from_rgb(0x90, 0x90, 0x96),
            Color32::from_rgb(0x2E, 0x2E, 0x31),
        );
        let cx = combo.max.x - 10.0;
        let cy = combo.center().y;
        let cs = Stroke::new(1.2, Color32::from_rgb(0x90, 0x90, 0x96));
        ui.painter().line_segment([Pos2::new(cx - 3.0, cy - 1.5), Pos2::new(cx, cy + 1.5)], cs);
        ui.painter().line_segment([Pos2::new(cx, cy + 1.5), Pos2::new(cx + 3.0, cy - 1.5)], cs);
        y += 38.0;

        // 3. `Auto styles` section + 4-column thumbnail grid.
        let auto_on = paint_retouch_section_header(ui, "ed_vret_auto", "Auto styles", true, true, left_x, right_x, y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);
        y += 30.0;
        let auto_sel_id = egui::Id::NULL.with("ed_vret_auto_sel");
        let mut auto_sel = ui.ctx().data(|d| d.get_temp::<usize>(auto_sel_id)).unwrap_or(0);
        paint_portrait_grid(ui, "ed_vret_ag", &AUTO_STYLE_PRESETS.iter().map(|(l, c)| (*l, false, *c)).collect::<Vec<_>>(), &mut auto_sel, left_x, content_w, &mut y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv, true);
        ui.ctx().data_mut(|d| d.insert_temp(auto_sel_id, auto_sel));
        y += 8.0;

        // 4. `Skin` section + 8 sliders + 10 tone swatches.
        let skin_on = paint_retouch_section_header(ui, "ed_vret_skin", "Skin", false, true, left_x, right_x, y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);
        y += 30.0;
        for (i, sl) in SKIN_SLIDERS.iter().enumerate() {
            paint_retouch_slider(ui, "ed_vret_sk", i, sl, skin_on || auto_on, left_x, right_x, &mut y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);
        }
        cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, y + 6.0), "Skin tone", 11.0, CtWeight::Regular, Color32::from_rgb(0x70, 0x70, 0x76), panel_bg);
        y += 22.0;
        let tone_sel_id = egui::Id::NULL.with("ed_vret_tone_sel");
        let mut tone_sel = ui.ctx().data(|d| d.get_temp::<usize>(tone_sel_id)).unwrap_or(0);
        let swatch_sz = 20.0;
        let sw_gap = 10.0;
        let sw_cols = ((content_w + sw_gap) / (swatch_sz + sw_gap)).floor().max(1.0) as usize;
        for i in 0..=SKIN_TONES.len() {
            let col = i % sw_cols;
            let row = i / sw_cols;
            let sx = left_x + (col as f32) * (swatch_sz + sw_gap);
            let sy = y + (row as f32) * (swatch_sz + 8.0);
            let sr = Rect::from_min_size(Pos2::new(sx, sy), Vec2::splat(swatch_sz));
            if sr.intersect(scroll_rect).is_positive() {
                let r = ui.interact(sr, egui::Id::NULL.with(("ed_vret_sw", i)), Sense::click());
                if r.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
                if r.clicked() { tone_sel = i; ui.ctx().data_mut(|d| d.insert_temp(tone_sel_id, tone_sel)); }
            }
            if i == 0 {
                ui.painter().circle_stroke(sr.center(), 9.0, Stroke::new(1.0, Color32::from_rgb(0x60, 0x60, 0x66)));
                ui.painter().line_segment([Pos2::new(sr.center().x - 6.0, sr.center().y - 6.0), Pos2::new(sr.center().x + 6.0, sr.center().y + 6.0)], Stroke::new(1.0, Color32::from_rgb(0x60, 0x60, 0x66)));
            } else {
                let c = SKIN_TONES[i - 1];
                ui.painter().circle_filled(sr.center(), 9.5, Color32::from_rgb(c[0], c[1], c[2]));
                if tone_sel == i {
                    ui.painter().circle_stroke(sr.center(), 10.5, Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN)));
                }
            }
        }
        let sw_rows = (SKIN_TONES.len() + 1).div_ceil(sw_cols);
        y += (sw_rows as f32) * (swatch_sz + 8.0) + 8.0;

        // 5. `Face` reshape section + 12 sliders.
        let face_on = paint_retouch_section_header(ui, "ed_vret_face", "Face", false, true, left_x, right_x, y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);
        y += 30.0;
        for (i, sl) in FACE_SLIDERS.iter().enumerate() {
            paint_retouch_slider(ui, "ed_vret_fc", i, sl, face_on, left_x, right_x, &mut y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);
        }
        y += 4.0;

        // 6. `Features` section + `Eyes | Nose | Mouth | Eyebrow` pills + 6 sliders.
        let feat_on = paint_retouch_section_header(ui, "ed_vret_feat", "Features", false, true, left_x, right_x, y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);
        y += 30.0;
        let f_sel_id = egui::Id::NULL.with("ed_vret_ft_pill");
        let mut f_sel = ui.ctx().data(|d| d.get_temp::<usize>(f_sel_id)).unwrap_or(0);
        paint_pill_group(ui, "ed_vret_ft", &FEATURE_TABS, &mut f_sel, feat_on, left_x, right_x, &mut y, scroll_rect, cleartype_text);
        ui.ctx().data_mut(|d| d.insert_temp(f_sel_id, f_sel));
        y += 6.0;
        for (i, sl) in FEATURE_EYE_SLIDERS.iter().enumerate() {
            paint_retouch_slider(ui, "ed_vret_fe", i, sl, feat_on, left_x, right_x, &mut y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);
        }
        y += 4.0;

        // 7. `Makeup` section + wrapped category pills + `Looks` grid + expand chevron.
        let mk_on = paint_retouch_section_header(ui, "ed_vret_mk", "Makeup", false, true, left_x, right_x, y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);
        y += 30.0;
        let mk_tab_id = egui::Id::NULL.with("ed_vret_mk_pill");
        let mut mk_tab = ui.ctx().data(|d| d.get_temp::<usize>(mk_tab_id)).unwrap_or(0);
        paint_pill_group(ui, "ed_vret_mt", &MAKEUP_TABS, &mut mk_tab, mk_on, left_x, right_x, &mut y, scroll_rect, cleartype_text);
        ui.ctx().data_mut(|d| d.insert_temp(mk_tab_id, mk_tab));
        y += 6.0;
        let mk_sel_id = egui::Id::NULL.with("ed_vret_mk_sel");
        let mut mk_sel = ui.ctx().data(|d| d.get_temp::<usize>(mk_sel_id)).unwrap_or(0);
        paint_portrait_grid(ui, "ed_vret_mg", &MAKEUP_LOOK_PRESETS, &mut mk_sel, left_x, content_w, &mut y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv, true);
        ui.ctx().data_mut(|d| d.insert_temp(mk_sel_id, mk_sel));
        // Centered small expand chevron `▼` below `Makeup` grid.
        let mc = Pos2::new(scroll_rect.center().x, y - 4.0);
        ui.painter().add(egui::Shape::convex_polygon(
            vec![Pos2::new(mc.x, mc.y + 3.0), Pos2::new(mc.x - 4.0, mc.y - 2.0), Pos2::new(mc.x + 4.0, mc.y - 2.0)],
            Color32::from_rgb(0x90, 0x90, 0x96),
            Stroke::NONE,
        ));
        y += 18.0;

        // 8. Collapsed `Manual` section at the bottom.
        let _ = paint_retouch_section_header(ui, "ed_vret_man", "Manual", false, false, left_x, right_x, y, scroll_rect, panel_bg, editor_icons, cleartype_text, uv);

        // Floating right-edge overlay scrollbar.
        if max_scroll > 0.5 {
            let track_h = (scroll_rect.height() - 16.0).max(20.0);
            let ratio = (scroll_rect.height() / total_h).clamp(0.08, 0.85);
            let thumb_h = (track_h * ratio).max(24.0);
            let t = (*scroll_y / max_scroll).clamp(0.0, 1.0);
            let ty = scroll_rect.min.y + 8.0 + t * (track_h - thumb_h);
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(scroll_rect.max.x - 6.0, ty), Vec2::new(4.0, thumb_h)),
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 76),
            );
        }
    });

    // Fixed bottom footer: `Save as preset` (hidden on `Face presets` / `Body presets`).
    if show_save_footer {
        ui.painter().rect_filled(footer_rect, CornerRadius { nw: 0, ne: 0, sw: 8, se: 8 }, panel_bg);
        let save_lbl = "Save as preset";
        let save_bg = Color32::from_rgb(0x32, 0x32, 0x35);
        let save_fg = Color32::from_rgb(0x64, 0x64, 0x6A);
        let sw = cleartype_text.measure_width(ui, save_lbl, 11.0, CtWeight::Regular, save_fg, save_bg) + 18.0;
        let sr = Rect::from_min_size(
            Pos2::new((footer_rect.max.x - 12.0 - sw).round(), (footer_rect.center().y - 11.0).round()),
            Vec2::new(sw.round(), 22.0),
        );
        ui.painter().rect_filled(sr, CornerRadius::same(4), save_bg);
        cleartype_text.paint_center_w(ui, sr.center().round(), save_lbl, 11.0, CtWeight::Regular, save_fg, save_bg);
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_pill_group(
    ui: &mut egui::Ui,
    prefix: &str,
    labels: &[&str],
    selected: &mut usize,
    bright: bool,
    left_x: f32,
    right_x: f32,
    y: &mut f32,
    clip: Rect,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let mut px = left_x;
    let h = 22.0;
    let gap = 6.0;
    for (i, &lbl) in labels.iter().enumerate() {
        let tw = cleartype_text.measure_width(ui, lbl, 10.5, CtWeight::Medium, Color32::WHITE, Color32::from_rgb(0x3A, 0x3A, 0x3E));
        let pw = (tw + 20.0).round();
        if px + pw > right_x + 1.0 && px > left_x {
            px = left_x;
            *y += h + 6.0;
        }
        let pr = Rect::from_min_size(Pos2::new(px.round(), y.round()), Vec2::new(pw, h));
        let active = *selected == i;
        let bg = if active { Color32::from_rgb(0x46, 0x46, 0x4B) } else { Color32::from_rgb(0x33, 0x33, 0x36) };
        let fg = if active && bright {
            Color32::from_rgb(0xF0, 0xF0, 0xF4)
        } else if bright {
            Color32::from_rgb(0xB8, 0xB8, 0xBE)
        } else {
            Color32::from_rgb(0x68, 0x68, 0x6E)
        };
        if pr.intersect(clip).is_positive() {
            let r = ui.interact(pr.intersect(clip), egui::Id::NULL.with((prefix, i)), Sense::click());
            if r.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
            if r.clicked() { *selected = i; }
        }
        ui.painter().rect_filled(pr, CornerRadius::same(11), bg);
        cleartype_text.paint_center_w(ui, pr.center().round(), lbl, 10.5, CtWeight::Medium, fg, bg);
        px += pw + gap;
    }
    *y += h + 8.0;
}

#[allow(clippy::too_many_arguments)]
fn paint_retouch_section_header(
    ui: &mut egui::Ui,
    id_key: &str,
    label: &str,
    is_pro: bool,
    expanded: bool,
    left_x: f32,
    right_x: f32,
    y: f32,
    clip: Rect,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) -> bool {
    let chk_id = egui::Id::NULL.with((id_key, "chk"));
    let default_checked = id_key == "ed_vret_auto";
    let mut checked = ui.ctx().data(|d| d.get_temp::<bool>(chk_id)).unwrap_or(default_checked);
    let cy = (y + 11.0).round();
    let chk = Rect::from_min_size(Pos2::new(left_x, (cy - 6.0).round()), Vec2::splat(12.0));
    if chk.expand(4.0).intersect(clip).is_positive() {
        let r = ui.interact(chk.expand(4.0).intersect(clip), egui::Id::NULL.with((id_key, "btn")), Sense::click());
        if r.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
        if r.clicked() { checked = !checked; ui.ctx().data_mut(|d| d.insert_temp(chk_id, checked)); }
    }
    if checked {
        ui.painter().rect_filled(chk, CornerRadius::same(3), rgb(EditorPalette::BRAND_CYAN));
        let c = chk.center();
        ui.painter().line_segment([Pos2::new(c.x - 2.6, c.y + 0.2), Pos2::new(c.x - 0.6, c.y + 2.2)], Stroke::new(1.4, Color32::WHITE));
        ui.painter().line_segment([Pos2::new(c.x - 0.6, c.y + 2.2), Pos2::new(c.x + 3.0, c.y - 1.6)], Stroke::new(1.4, Color32::WHITE));
    } else {
        ui.painter().rect_filled(chk, CornerRadius::same(3), Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 58));
    }
    let mut tx = chk.max.x + 8.0;
    let lw = cleartype_text.measure_width(ui, label, 11.5, CtWeight::SemiBold, rgb(EditorPalette::TEXT_PRIMARY), panel_bg);
    cleartype_text.paint_left_center_w(ui, Pos2::new(tx.round(), cy), label, 11.5, CtWeight::SemiBold, rgb(EditorPalette::TEXT_PRIMARY), panel_bg);
    tx += lw + 6.0;
    if is_pro {
        ui.painter().image(editor_icons.proj_vip_diamond.id(), Rect::from_min_size(Pos2::new(tx.round(), (cy - 7.0).round()), Vec2::splat(14.0)), uv, Color32::WHITE);
        tx += 18.0;
    }
    let pts = if expanded {
        vec![Pos2::new(tx + 2.0, cy - 2.0), Pos2::new(tx - 1.5, cy + 2.0), Pos2::new(tx + 5.5, cy + 2.0)]
    } else {
        vec![Pos2::new(tx + 2.0, cy + 2.0), Pos2::new(tx - 1.5, cy - 2.0), Pos2::new(tx + 5.5, cy - 2.0)]
    };
    ui.painter().add(egui::Shape::convex_polygon(pts, Color32::from_rgb(0xA4, 0xA4, 0xAC), Stroke::NONE));
    let rr = Rect::from_min_size(Pos2::new((right_x - 18.0).round(), (cy - 9.0).round()), Vec2::splat(18.0));
    ui.painter().image(editor_icons.insp_reset.id(), rr, uv, Color32::from_rgba_unmultiplied(0xC8, 0xC8, 0xCE, if checked { 220 } else { 95 }));
    checked
}

#[allow(clippy::too_many_arguments)]
fn paint_portrait_grid(
    ui: &mut egui::Ui,
    prefix: &str,
    items: &[(&str, bool, [u8; 3])],
    selected: &mut usize,
    left_x: f32,
    content_w: f32,
    y: &mut f32,
    clip: Rect,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
    show_labels: bool,
) {
    let cols = 4usize;
    let gap = 10.0;
    let sz = ((content_w - gap * (cols as f32 - 1.0)) / cols as f32).clamp(48.0, 62.0).floor();
    let row_gap = if show_labels { 22.0 } else { 10.0 };
    for (i, &(label, is_pro, col)) in items.iter().enumerate() {
        let c = i % cols;
        let r = i / cols;
        let tx = (left_x + (c as f32) * (sz + gap)).round();
        let ty = (*y + (r as f32) * (sz + row_gap)).round();
        let rect = Rect::from_min_size(Pos2::new(tx, ty), Vec2::splat(sz));
        let is_sel = *selected == i;
        if rect.intersect(clip).is_positive() {
            let resp = ui.interact(rect.intersect(clip), egui::Id::NULL.with((prefix, i)), Sense::click());
            if resp.hovered() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
            if resp.clicked() { *selected = i; }
        }
        let fill = Color32::from_rgb(col[0], col[1], col[2]);
        ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
        if i == 0 {
            ui.painter().circle_stroke(rect.center(), 10.0, Stroke::new(1.3, Color32::from_rgb(0x60, 0x60, 0x66)));
            ui.painter().line_segment([Pos2::new(rect.center().x - 7.0, rect.center().y - 7.0), Pos2::new(rect.center().x + 7.0, rect.center().y + 7.0)], Stroke::new(1.3, Color32::from_rgb(0x60, 0x60, 0x66)));
        }
        if is_sel {
            ui.painter().rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN)), StrokeKind::Inside);
        }
        if is_pro {
            ui.painter().image(editor_icons.proj_vip_diamond.id(), Rect::from_min_size(Pos2::new(rect.min.x + 3.0, rect.min.y + 3.0), Vec2::splat(11.0)), uv, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 165));
        }
        if show_labels && !label.is_empty() {
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(rect.center().x.round(), (rect.max.y + 10.0).round()),
                label,
                10.0,
                CtWeight::Regular,
                Color32::from_rgb(0x9C, 0x9C, 0xA4),
                panel_bg,
            );
        }
    }
    let rows = items.len().div_ceil(cols);
    *y += (rows as f32) * (sz + row_gap);
}

#[allow(clippy::too_many_arguments)]
fn paint_retouch_slider(
    ui: &mut egui::Ui,
    prefix: &str,
    idx: usize,
    sl: &RetouchSlider,
    enabled: bool,
    left_x: f32,
    right_x: f32,
    y: &mut f32,
    clip: Rect,
    panel_bg: Color32,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) {
    let val_id = egui::Id::NULL.with((prefix, "val", idx));
    let mut val = ui.ctx().data(|d| d.get_temp::<f32>(val_id)).unwrap_or(0.0);
    let fg = if enabled { Color32::from_rgb(0xC8, 0xC8, 0xCE) } else { Color32::from_rgb(0x64, 0x64, 0x6A) };
    let mut lx = left_x;
    let lw = cleartype_text.measure_width(ui, sl.label, 10.5, CtWeight::Regular, fg, panel_bg);
    cleartype_text.paint_left_center_w(ui, Pos2::new(lx, *y + 6.0), sl.label, 10.5, CtWeight::Regular, fg, panel_bg);
    lx += lw + 5.0;
    match sl.badge {
        Badge::None => {}
        Badge::Pro => {
            ui.painter().image(editor_icons.proj_vip_diamond.id(), Rect::from_min_size(Pos2::new(lx.round(), *y), Vec2::splat(12.0)), uv, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, if enabled { 255 } else { 110 }));
        }
        Badge::Free => {
            let bf = Color32::from_rgba_unmultiplied(0x87, 0x7B, 0xF4, if enabled { 255 } else { 95 });
            let bw = 28.0;
            let br = Rect::from_min_size(Pos2::new(lx.round(), *y), Vec2::new(bw, 13.0));
            ui.painter().rect_filled(br, CornerRadius::same(3), bf);
            cleartype_text.paint_center_w(ui, br.center().round(), "Free", 9.0, CtWeight::SemiBold, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, if enabled { 255 } else { 130 }), Color32::from_rgb(0x46, 0x42, 0x66));
        }
    }

    let sy = *y + 22.0;
    let box_w = 56.0;
    let box_rect = Rect::from_min_size(Pos2::new((right_x - box_w).round(), (sy - 10.0).round()), Vec2::new(box_w, 20.0));
    let track_min = left_x + 4.0;
    let track_max = (box_rect.min.x - 14.0).max(track_min + 30.0);
    let hit = Rect::from_min_max(Pos2::new(track_min - 4.0, sy - 8.0), Pos2::new(track_max + 4.0, sy + 8.0)).intersect(clip);
    if enabled && hit.is_positive() {
        let r = ui.interact(hit, egui::Id::NULL.with((prefix, "sl", idx)), Sense::click_and_drag());
        if r.hovered() || r.dragged() { ui.ctx().set_cursor_icon(CursorIcon::PointingHand); }
        if (r.clicked() || r.dragged()) && r.interact_pointer_pos().is_some() {
            let p = r.interact_pointer_pos().unwrap();
            let t = ((p.x - track_min) / (track_max - track_min)).clamp(0.0, 1.0);
            val = if sl.centered { (t * 100.0 - 50.0).round() } else { (t * 100.0).round() };
            ui.ctx().data_mut(|d| d.insert_temp(val_id, val));
        }
    }
    ui.painter().hline(track_min..=track_max, sy, Stroke::new(2.0, Color32::from_rgb(0x42, 0x42, 0x46)));
    let t = if sl.centered { (val + 50.0) / 100.0 } else { val / 100.0 }.clamp(0.0, 1.0);
    let kx = track_min + t * (track_max - track_min);
    let knob_c = if enabled { Color32::from_rgb(0xE0, 0xE0, 0xE4) } else { Color32::from_rgb(0x64, 0x64, 0x6A) };
    ui.painter().rect_filled(Rect::from_center_size(Pos2::new(kx, sy), Vec2::new(7.0, 11.0)), CornerRadius::same(3), knob_c);

    let box_bg = Color32::from_rgb(0x2E, 0x2E, 0x31);
    ui.painter().rect_filled(box_rect, CornerRadius::same(4), box_bg);
    let vtxt = format!("{}", val.round() as i32);
    cleartype_text.paint_center_w(ui, Pos2::new(box_rect.min.x + 21.0, box_rect.center().y.round()), &vtxt, 10.5, CtWeight::Regular, fg, box_bg);
    ui.painter().rect_filled(Rect::from_min_size(Pos2::new(box_rect.max.x - 14.0, box_rect.min.y), Vec2::new(14.0, box_rect.height())), CornerRadius { nw: 0, sw: 0, ne: 4, se: 4 }, Color32::from_rgb(0x36, 0x36, 0x3A));
    let ax = box_rect.max.x - 7.0;
    let ay = box_rect.center().y;
    let sc = Color32::from_rgb(0x76, 0x76, 0x7C);
    ui.painter().line_segment([Pos2::new(ax - 2.0, ay - 2.0), Pos2::new(ax, ay - 4.0)], Stroke::new(1.1, sc));
    ui.painter().line_segment([Pos2::new(ax, ay - 4.0), Pos2::new(ax + 2.0, ay - 2.0)], Stroke::new(1.1, sc));
    ui.painter().line_segment([Pos2::new(ax - 2.0, ay + 2.0), Pos2::new(ax, ay + 4.0)], Stroke::new(1.1, sc));
    ui.painter().line_segment([Pos2::new(ax, ay + 4.0), Pos2::new(ax + 2.0, ay + 2.0)], Stroke::new(1.1, sc));

    *y += 40.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retouch_tab_sections_match_capcut_screenshots() {
        assert_eq!(TOP_PILLS, ["Face", "Body", "Hair", "Face presets", "Body presets"]);
        assert_eq!(AUTO_STYLE_PRESETS.len(), 14);
        assert_eq!(SKIN_SLIDERS.len(), 8);
        assert_eq!(SKIN_TONES.len(), 9);
        assert_eq!(FACE_SLIDERS.len(), 12);
        assert_eq!(FEATURE_TABS, ["Eyes", "Nose", "Mouth", "Eyebrow"]);
        assert_eq!(FEATURE_EYE_SLIDERS.len(), 6);
        assert_eq!(MAKEUP_TABS.len(), 11);
        assert_eq!(MAKEUP_LOOK_PRESETS.len(), 12);
        assert_eq!(BODY_AUTO_SLIDERS.len(), 13);
        assert_eq!(BODY_AUTO_SLIDERS[0].label, "Head");
        assert_eq!(BODY_AUTO_SLIDERS[1].badge, Badge::Free);
        assert_eq!(BODY_AUTO_SLIDERS[4].label, "Wide shoulders");
        assert!(BODY_AUTO_SLIDERS[4].centered);
        assert_eq!(BODY_AUTO_SLIDERS[12].label, "Brighten");
        assert_eq!(BODY_MANUAL_TABS, ["Stretch", "Slim", "Resize"]);
    }
}
