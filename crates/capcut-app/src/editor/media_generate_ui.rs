//! CapCut 10.0 `Media > Generate > AI image` workspace panel (`media_generate_ui.rs`).
//!
//! Renders the scrollable Prompt card (`+` reference image, multiline prompt, rewrite & expand
//! actions), `Model` selector card + 12-model scrollable dropdown (`Nano Banana 3`, `Seedream 5.5`,
//! `GPT Image 2.6`, etc.), `Settings` row + `Resolution` (`2k`/`4k`) & `Aspect ratio` (`16:9`..`9:16`)
//! popup, and the fixed bottom `✦ Generate` CTA with floating `Free` badge.

use capcut_core::editor::{EditorPalette, MediaAssetKind};
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
};
use timeline::EditorWorkspaceState;

use super::EditorUiState;
use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;

#[derive(Clone, Copy, PartialEq, Eq)]
enum AiModelBrand {
    Seedream,
    NanoBanana,
    GptImage,
    DreaminaStar,
    HappyWan,
}

#[derive(Clone, Copy)]
struct AiImageModelSpec {
    name: &'static str,
    desc: &'static str,
    brand: AiModelBrand,
    is_pro: bool,
}

const AI_IMAGE_MODELS: [AiImageModelSpec; 12] = [
    AiImageModelSpec {
        name: "Nano Banana 3",
        desc: "Precise edits, consistent subjects, up to 8K",
        brand: AiModelBrand::NanoBanana,
        is_pro: true,
    },
    AiImageModelSpec {
        name: "Seedream 5.5",
        desc: "Lower cost, better multi-image blending",
        brand: AiModelBrand::Seedream,
        is_pro: false,
    },
    AiImageModelSpec {
        name: "GPT Image 2.6",
        desc: "Better visual consistency, precise edits, GIF generation",
        brand: AiModelBrand::GptImage,
        is_pro: true,
    },
    AiImageModelSpec {
        name: "GPT Image 2.5",
        desc: "Sharper details, faster generation, more precise control",
        brand: AiModelBrand::GptImage,
        is_pro: true,
    },
    AiImageModelSpec {
        name: "Nano Banana 2.1",
        desc: "Enhanced quality and text rendering",
        brand: AiModelBrand::NanoBanana,
        is_pro: true,
    },
    AiImageModelSpec {
        name: "Seedream 5.0 Pro",
        desc: "High prompt adherence, improved cultural understanding.",
        brand: AiModelBrand::Seedream,
        is_pro: true,
    },
    AiImageModelSpec {
        name: "GPT Image 2",
        desc: "Nails complex prompts, cinematic framing.",
        brand: AiModelBrand::GptImage,
        is_pro: true,
    },
    AiImageModelSpec {
        name: "Seedream 5.0",
        desc: "Consistent characters, rich world knowledge",
        brand: AiModelBrand::Seedream,
        is_pro: true,
    },
    AiImageModelSpec {
        name: "Seedream 4.5",
        desc: "Consistent subjects, accurate multilingual text",
        brand: AiModelBrand::Seedream,
        is_pro: false,
    },
    AiImageModelSpec {
        name: "Seedream 4.3",
        desc: "Improved lighting and mood, lifelike portraits.",
        brand: AiModelBrand::Seedream,
        is_pro: false,
    },
    AiImageModelSpec {
        name: "Nano Banana Pro",
        desc: "Studio-quality control, enhanced world knowledge",
        brand: AiModelBrand::NanoBanana,
        is_pro: true,
    },
    AiImageModelSpec {
        name: "Seedream 4.0",
        desc: "Batch image creation",
        brand: AiModelBrand::Seedream,
        is_pro: false,
    },
];

const ASPECT_RATIOS: [(&str, f32, f32); 9] = [
    ("16:9", 15.0, 9.0),
    ("3:2", 14.0, 10.0),
    ("4:3", 13.0, 10.0),
    ("5:4", 13.0, 10.5),
    ("1:1", 12.0, 12.0),
    ("4:5", 10.5, 13.0),
    ("3:4", 10.0, 13.0),
    ("2:3", 10.0, 14.0),
    ("9:16", 8.5, 14.0),
];

/// Renders `Media > Generate > AI image` inside `content_rect` with fixed bottom footer.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_ai_image_generate_panel(
    ui: &mut egui::Ui,
    content_rect: Rect,
    _state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    let prompt_id = egui::Id::NULL.with("ed_gen_ai_img_prompt");
    let exp_id = egui::Id::NULL.with("ed_gen_ai_img_exp");
    let model_idx_id = egui::Id::NULL.with("ed_gen_ai_img_model");
    let model_open_id = egui::Id::NULL.with("ed_gen_ai_img_model_open");
    let model_scroll_id = egui::Id::NULL.with("ed_gen_ai_img_model_scroll");
    let res_idx_id = egui::Id::NULL.with("ed_gen_ai_img_res");
    let ratio_idx_id = egui::Id::NULL.with("ed_gen_ai_img_ratio");
    let settings_open_id = egui::Id::NULL.with("ed_gen_ai_img_settings_open");
    let scroll_id = egui::Id::NULL.with("ed_gen_ai_img_scroll");
    let ref_tex_id = egui::Id::NULL.with("ed_gen_ai_img_ref_tex");
    let ref_slot_id = egui::Id::NULL.with("ed_gen_ai_img_ref_slot");

    type PendingImgSlot = std::sync::Arc<std::sync::Mutex<Option<egui::ColorImage>>>;
    let ref_slot: PendingImgSlot = ui
        .ctx()
        .data(|d| d.get_temp::<PendingImgSlot>(ref_slot_id))
        .unwrap_or_else(|| {
            let arc = std::sync::Arc::new(std::sync::Mutex::new(None));
            ui.ctx().data_mut(|d| d.insert_temp(ref_slot_id, arc.clone()));
            arc
        });
    if let Ok(mut guard) = ref_slot.try_lock() {
        if let Some(img) = guard.take() {
            let tex = ui.ctx().load_texture(
                "ed_gen_ai_img_ref_preview",
                img,
                egui::TextureOptions::LINEAR,
            );
            ui.ctx().data_mut(|d| d.insert_temp(ref_tex_id, tex));
        }
    }

    let mut prompt = ui
        .ctx()
        .data(|d| d.get_temp::<String>(prompt_id))
        .unwrap_or_default();
    let mut expanded = ui.ctx().data(|d| d.get_temp::<bool>(exp_id)).unwrap_or(false);
    let mut model_idx = ui
        .ctx()
        .data(|d| d.get_temp::<usize>(model_idx_id))
        .unwrap_or(9)
        .min(AI_IMAGE_MODELS.len() - 1);
    let mut model_open = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(model_open_id))
        .unwrap_or(false);
    let mut res_idx = ui
        .ctx()
        .data(|d| d.get_temp::<usize>(res_idx_id))
        .unwrap_or(0)
        .min(1);
    let mut ratio_idx = ui
        .ctx()
        .data(|d| d.get_temp::<usize>(ratio_idx_id))
        .unwrap_or(0)
        .min(ASPECT_RATIOS.len() - 1);
    let mut settings_open = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(settings_open_id))
        .unwrap_or(false);
    let mut scroll_y = ui.ctx().data(|d| d.get_temp::<f32>(scroll_id)).unwrap_or(0.0);

    let footer_h = 44.0;
    let body_rect = Rect::from_min_max(
        content_rect.min,
        Pos2::new(
            content_rect.max.x,
            (content_rect.max.y - footer_h).max(content_rect.min.y),
        ),
    );
    let footer_rect = Rect::from_min_max(
        Pos2::new((content_rect.min.x + 1.0).min(content_rect.max.x), body_rect.max.y),
        content_rect.max,
    );

    let left_x = (body_rect.min.x + 14.0).round();
    let right_x = (body_rect.max.x - 14.0).round();
    let inner_w = (right_x - left_x).max(160.0);
    let prompt_box_h = if expanded { 216.0 } else { 156.0 };
    let total_h = 12.0 + 22.0 + prompt_box_h + 18.0 + 22.0 + 58.0 + 16.0 + 28.0 + 16.0;
    let max_scroll = (total_h - body_rect.height()).max(0.0);

    if !model_open && !settings_open
        && ui.input(|i| i.pointer.hover_pos().is_some_and(|p| body_rect.contains(p)))
    {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            scroll_y = (scroll_y - dy).clamp(0.0, max_scroll);
        }
    } else {
        scroll_y = scroll_y.clamp(0.0, max_scroll);
    }
    ui.ctx().data_mut(|d| d.insert_temp(scroll_id, scroll_y));

    let mut model_card_rect = Rect::NOTHING;
    let mut settings_pill_rect = Rect::NOTHING;

    ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
        ui.set_clip_rect(body_rect);
        let mut y = (body_rect.min.y + 10.0 - scroll_y).round();

        // 1. `Prompt (i)` + `Showcase >` header row.
        let hdr_cy = (y + 9.0).round();
        let prompt_fg = Color32::from_rgb(0xDC, 0xDC, 0xE2);
        let pw = cleartype_text.measure_width(ui, "Prompt", 11.5, CtWeight::Medium, prompt_fg, panel_bg);
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, hdr_cy),
            "Prompt",
            11.5,
            CtWeight::Medium,
            prompt_fg,
            panel_bg,
        );
        let ic = Pos2::new((left_x + pw + 11.0).round(), hdr_cy);
        ui.painter().circle_stroke(ic, 5.2, Stroke::new(1.0, Color32::from_rgb(0x76, 0x76, 0x7E)));
        ui.painter().circle_filled(Pos2::new(ic.x, ic.y - 2.0), 0.85, Color32::from_rgb(0x76, 0x76, 0x7E));
        ui.painter().line_segment(
            [Pos2::new(ic.x, ic.y - 0.3), Pos2::new(ic.x, ic.y + 2.6)],
            Stroke::new(1.1, Color32::from_rgb(0x76, 0x76, 0x7E)),
        );

        let sc_lbl = "Showcase";
        let sc_fg = Color32::from_rgb(0x8E, 0x8E, 0x96);
        let sc_w = cleartype_text.measure_width(ui, sc_lbl, 11.0, CtWeight::Regular, sc_fg, panel_bg);
        let sc_total_w = sc_w + 11.0;
        let sc_rect = Rect::from_min_size(
            Pos2::new((right_x - sc_total_w).round(), hdr_cy - 9.0),
            Vec2::new(sc_total_w, 18.0),
        );
        let sc_hov = sc_rect.intersect(body_rect).is_positive() && {
            let r = ui.interact(sc_rect.intersect(body_rect), egui::Id::NULL.with("ed_gen_sc"), Sense::click());
            if r.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if r.clicked() {
                ui_state.show_toast("AI image prompt showcase opened", now);
            }
            r.hovered()
        };
        let sc_color = if sc_hov { Color32::from_rgb(0xD0, 0xD0, 0xD8) } else { sc_fg };
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(sc_rect.min.x, hdr_cy),
            sc_lbl,
            11.0,
            CtWeight::Regular,
            sc_color,
            panel_bg,
        );
        let ax = (sc_rect.max.x - 4.0).round();
        let ast = Stroke::new(1.2, sc_color);
        ui.painter().line_segment([Pos2::new(ax - 2.2, hdr_cy - 3.2), Pos2::new(ax + 1.2, hdr_cy)], ast);
        ui.painter().line_segment([Pos2::new(ax + 1.2, hdr_cy), Pos2::new(ax - 2.2, hdr_cy + 3.2)], ast);
        y += 22.0;

        // 2. Prompt container box (`+` ref tile, multiline input, bottom template & expand buttons).
        let p_rect = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(inner_w, prompt_box_h));
        let p_bg = Color32::from_rgb(0x23, 0x23, 0x26);
        ui.painter().rect_filled(p_rect, CornerRadius::same(8), p_bg);

        // Top-left `+` reference image tile (`54×54`, `r=8`).
        let plus_r = Rect::from_min_size(Pos2::new(p_rect.min.x + 14.0, p_rect.min.y + 14.0), Vec2::splat(54.0));
        let plus_hit = plus_r.intersect(body_rect);
        let plus_hov = if plus_hit.is_positive() {
            let pr = ui.interact(plus_hit, egui::Id::NULL.with("ed_gen_ref_plus"), Sense::click());
            if pr.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if pr.clicked() {
                let slot = ref_slot.clone();
                let ctx = ui.ctx().clone();
                #[cfg(target_os = "windows")]
                let hwnd = crate::cover_selector::current_active_hwnd_win32();
                std::thread::spawn(move || {
                    #[cfg(target_os = "windows")]
                    let picked = crate::cover_selector::pick_cover_image_vista_win32(hwnd, "");
                    #[cfg(not(target_os = "windows"))]
                    let picked: Option<String> = None;
                    if let Some(path) = picked {
                        if let Some(img) = crate::cover_selector::decode_single_frame_png(
                            std::path::Path::new(&path),
                            0.0,
                            MediaAssetKind::Photo,
                            512,
                        ) {
                            if let Ok(mut g) = slot.lock() {
                                *g = Some(img);
                            }
                            ctx.request_repaint();
                        }
                    }
                });
            }
            pr.hovered()
        } else {
            false
        };
        let plus_bg = if plus_hov { Color32::from_rgb(0x32, 0x32, 0x37) } else { Color32::from_rgb(0x26, 0x26, 0x29) };
        ui.painter().rect(
            plus_r,
            CornerRadius::same(8),
            plus_bg,
            Stroke::new(1.0, Color32::from_rgb(0x35, 0x35, 0x3A)),
            StrokeKind::Inside,
        );
        if let Some(tex) = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(ref_tex_id)) {
            ui.painter().image(tex.id(), plus_r.shrink(2.0), uv, Color32::WHITE);
        } else {
            let pc = plus_r.center();
            let pst = Stroke::new(1.6, Color32::from_rgb(0x9C, 0x9C, 0xA4));
            ui.painter().line_segment([Pos2::new(pc.x - 6.0, pc.y), Pos2::new(pc.x + 6.0, pc.y)], pst);
            ui.painter().line_segment([Pos2::new(pc.x, pc.y - 6.0), Pos2::new(pc.x, pc.y + 6.0)], pst);
        }

        // Multiline prompt TextEdit below `+` tile.
        let edit_r = Rect::from_min_max(
            Pos2::new(p_rect.min.x + 14.0, plus_r.max.y + 10.0),
            Pos2::new(p_rect.max.x - 14.0, p_rect.max.y - 36.0),
        );
        if edit_r.intersect(body_rect).is_positive() {
            ui.scope_builder(egui::UiBuilder::new().max_rect(edit_r), |ui| {
                ui.visuals_mut().extreme_bg_color = p_bg;
                ui.visuals_mut().widgets.inactive.bg_fill = p_bg;
                ui.visuals_mut().widgets.hovered.bg_fill = p_bg;
                ui.visuals_mut().widgets.active.bg_fill = p_bg;
                ui.visuals_mut().override_text_color = Some(Color32::from_rgb(0xE2, 0xE2, 0xE8));
                let resp = ui.add_sized(
                    edit_r.size(),
                    egui::TextEdit::multiline(&mut prompt)
                        .frame(egui::Frame::NONE)
                        .hint_text(
                            egui::RichText::new(
                                "Describe your image and how many results to generate (1\u{2013}10)",
                            )
                            .size(11.5)
                            .color(Color32::from_rgb(0x6E, 0x6E, 0x74)),
                        ),
                );
                if resp.changed() {
                    ui.ctx().data_mut(|d| d.insert_temp(prompt_id, prompt.clone()));
                }
            });
        }

        // Bottom-left prompt helper icon button.
        let tmpl_r = Rect::from_min_size(Pos2::new(p_rect.min.x + 14.0, p_rect.max.y - 34.0), Vec2::splat(24.0));
        let tmpl_hit = tmpl_r.intersect(body_rect);
        let tmpl_hov = if tmpl_hit.is_positive() {
            let tr = ui.interact(tmpl_hit, egui::Id::NULL.with("ed_gen_tmpl"), Sense::click());
            if tr.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if tr.clicked() && prompt.trim().is_empty() {
                prompt = "Cinematic studio portrait with soft natural lighting".to_owned();
                ui.ctx().data_mut(|d| d.insert_temp(prompt_id, prompt.clone()));
            }
            tr.hovered()
        } else {
            false
        };
        let tmpl_bg = if tmpl_hov { Color32::from_rgb(0x42, 0x42, 0x48) } else { Color32::from_rgb(0x35, 0x35, 0x3A) };
        ui.painter().rect_filled(tmpl_r, CornerRadius::same(5), tmpl_bg);
        let tc = tmpl_r.center();
        let tst = Stroke::new(1.15, Color32::from_rgb(0xCC, 0xCC, 0xD4));
        ui.painter().rect_stroke(
            Rect::from_center_size(Pos2::new(tc.x - 0.5, tc.y + 0.5), Vec2::new(9.5, 9.5)),
            CornerRadius::same(1),
            tst,
            StrokeKind::Inside,
        );
        ui.painter().line_segment([Pos2::new(tc.x - 3.0, tc.y - 0.5), Pos2::new(tc.x + 2.0, tc.y - 0.5)], tst);
        ui.painter().line_segment([Pos2::new(tc.x - 3.0, tc.y + 2.2), Pos2::new(tc.x + 1.0, tc.y + 2.2)], tst);
        ui.painter().circle_filled(Pos2::new(tc.x + 4.2, tc.y - 4.0), 1.3, Color32::from_rgb(0xDC, 0xDC, 0xE2));

        // Bottom-right diagonal expand icon `⤢`.
        let exp_r = Rect::from_min_size(Pos2::new(p_rect.max.x - 30.0, p_rect.max.y - 30.0), Vec2::splat(20.0));
        if exp_r.intersect(body_rect).is_positive() {
            let er = ui.interact(exp_r.intersect(body_rect), egui::Id::NULL.with("ed_gen_expand"), Sense::click());
            if er.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if er.clicked() {
                expanded = !expanded;
                ui.ctx().data_mut(|d| d.insert_temp(exp_id, expanded));
            }
        }
        let ec = exp_r.center();
        let est = Stroke::new(1.1, Color32::from_rgb(0x88, 0x88, 0x90));
        ui.painter().line_segment([Pos2::new(ec.x - 3.5, ec.y + 3.5), Pos2::new(ec.x + 3.5, ec.y - 3.5)], est);
        ui.painter().line_segment([Pos2::new(ec.x + 0.8, ec.y - 3.5), Pos2::new(ec.x + 3.5, ec.y - 3.5)], est);
        ui.painter().line_segment([Pos2::new(ec.x + 3.5, ec.y - 3.5), Pos2::new(ec.x + 3.5, ec.y - 0.8)], est);
        ui.painter().line_segment([Pos2::new(ec.x - 3.5, ec.y + 3.5), Pos2::new(ec.x - 0.8, ec.y + 3.5)], est);
        ui.painter().line_segment([Pos2::new(ec.x - 3.5, ec.y + 3.5), Pos2::new(ec.x - 3.5, ec.y + 0.8)], est);
        y += prompt_box_h + 16.0;

        // 3. `Model` label + selector card.
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, (y + 9.0).round()),
            "Model",
            11.5,
            CtWeight::Medium,
            prompt_fg,
            panel_bg,
        );
        y += 22.0;

        let card_r = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(inner_w, 58.0));
        model_card_rect = card_r;
        let card_hit = card_r.intersect(body_rect);
        let card_hov = if card_hit.is_positive() {
            let cr = ui.interact(card_hit, egui::Id::NULL.with("ed_gen_model_card"), Sense::click());
            if cr.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if cr.clicked() {
                model_open = !model_open;
                settings_open = false;
                ui.ctx().data_mut(|d| {
                    d.insert_temp(model_open_id, model_open);
                    d.insert_temp(settings_open_id, false);
                });
            }
            cr.hovered()
        } else {
            false
        };
        let card_bg = if card_hov || model_open {
            Color32::from_rgb(0x37, 0x37, 0x3C)
        } else {
            Color32::from_rgb(0x2E, 0x2E, 0x32)
        };
        ui.painter().rect_filled(card_r, CornerRadius::same(8), card_bg);

        let active_model = AI_IMAGE_MODELS[model_idx];
        let icon_box = Rect::from_min_size(Pos2::new(card_r.min.x + 10.0, card_r.min.y + 9.0), Vec2::splat(40.0));
        paint_model_icon_box(ui.painter(), icon_box, active_model.brand);

        let tx = icon_box.max.x + 12.0;
        let title_y = (card_r.min.y + 20.0).round();
        let nw = cleartype_text.measure_width(ui, active_model.name, 12.0, CtWeight::Medium, Color32::from_rgb(0xEB, 0xEB, 0xF0), card_bg);
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(tx, title_y),
            active_model.name,
            12.0,
            CtWeight::Medium,
            Color32::from_rgb(0xEB, 0xEB, 0xF0),
            card_bg,
        );
        if active_model.is_pro {
            ui.painter().image(
                editor_icons.proj_vip_diamond.id(),
                Rect::from_min_size(Pos2::new((tx + nw + 6.0).round(), (title_y - 6.5).round()), Vec2::splat(13.0)),
                uv,
                Color32::WHITE,
            );
        }
        let max_desc_w = (card_r.max.x - 28.0 - tx).max(60.0);
        let desc_trunc = truncate_to_width(ui, active_model.desc, 11.0, max_desc_w, cleartype_text, Color32::from_rgb(0x90, 0x90, 0x98), card_bg);
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(tx, (card_r.min.y + 39.0).round()),
            &desc_trunc,
            11.0,
            CtWeight::Regular,
            Color32::from_rgb(0x90, 0x90, 0x98),
            card_bg,
        );
        paint_v_chevron(
            ui.painter(),
            Pos2::new(card_r.max.x - 14.0, card_r.center().y.round()),
            model_open,
            Color32::from_rgb(0xC8, 0xC8, 0xD0),
        );
        y += 72.0;

        // 4. `Settings` row (`2k · 16:9 v`).
        let s_cy = (y + 13.0).round();
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, s_cy),
            "Settings",
            11.5,
            CtWeight::Medium,
            prompt_fg,
            panel_bg,
        );
        let pill_x = (left_x + 58.0).round();
        let pill_r = Rect::from_min_max(Pos2::new(pill_x, y), Pos2::new(right_x, y + 26.0));
        settings_pill_rect = pill_r;
        let pill_hit = pill_r.intersect(body_rect);
        let pill_hov = if pill_hit.is_positive() {
            let sr = ui.interact(pill_hit, egui::Id::NULL.with("ed_gen_settings_pill"), Sense::click());
            if sr.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if sr.clicked() {
                settings_open = !settings_open;
                model_open = false;
                ui.ctx().data_mut(|d| {
                    d.insert_temp(settings_open_id, settings_open);
                    d.insert_temp(model_open_id, false);
                });
            }
            sr.hovered()
        } else {
            false
        };
        let pill_bg = if pill_hov || settings_open {
            Color32::from_rgb(0x37, 0x37, 0x3C)
        } else {
            Color32::from_rgb(0x2E, 0x2E, 0x32)
        };
        ui.painter().rect_filled(pill_r, CornerRadius::same(6), pill_bg);
        let summary = format!("{}  ·  {}", if res_idx == 0 { "2k" } else { "4k" }, ASPECT_RATIOS[ratio_idx].0);
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(pill_r.min.x + 12.0, s_cy),
            &summary,
            11.0,
            CtWeight::Regular,
            Color32::from_rgb(0xE2, 0xE2, 0xE8),
            pill_bg,
        );
        paint_v_chevron(
            ui.painter(),
            Pos2::new(pill_r.max.x - 12.0, s_cy),
            settings_open,
            Color32::from_rgb(0xC8, 0xC8, 0xD0),
        );

        // Right-edge floating overlay scrollbar thumb when content overflows.
        if max_scroll > 0.5 {
            let track_h = (body_rect.height() - 12.0).max(24.0);
            let ratio = (body_rect.height() / total_h).clamp(0.18, 0.88);
            let thumb_h = (track_h * ratio).max(26.0);
            let t = (scroll_y / max_scroll).clamp(0.0, 1.0);
            let ty = (body_rect.min.y + 6.0 + t * (track_h - thumb_h)).round();
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(body_rect.max.x - 6.0, ty), Vec2::new(4.0, thumb_h)),
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 82),
            );
        }
    });

    // 5. Fixed bottom footer (`✦ Generate` + floating `Free` badge, `rightBottomRadius: 8`).
    ui.painter().rect_filled(
        footer_rect,
        super::panel_footer_corner_radius(false, true),
        panel_bg,
    );
    let has_prompt = !prompt.trim().is_empty();
    let gen_w = 102.0;
    let gen_h = 28.0;
    let gen_r = Rect::from_min_size(
        Pos2::new(
            (footer_rect.max.x - 14.0 - gen_w).round(),
            (footer_rect.center().y - gen_h * 0.5 + 2.0).round(),
        ),
        Vec2::new(gen_w, gen_h),
    );
    let gen_resp = ui.interact(gen_r, egui::Id::NULL.with("ed_gen_cta"), Sense::click());
    if has_prompt && gen_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let gen_bg = if has_prompt {
        if gen_resp.hovered() {
            rgb(EditorPalette::BRAND_CYAN_HOVER)
        } else {
            rgb(EditorPalette::BRAND_CYAN)
        }
    } else {
        Color32::from_rgb(0x22, 0x45, 0x49)
    };
    let gen_fg = if has_prompt {
        Color32::from_rgb(0x0E, 0x16, 0x18)
    } else {
        Color32::from_rgb(0x16, 0x24, 0x26)
    };
    ui.painter().rect_filled(gen_r, CornerRadius::same(4), gen_bg);
    // 4-point sparkle icon inside button.
    let spc = Pos2::new((gen_r.min.x + 20.0).round(), gen_r.center().y.round());
    let sp_pts = vec![
        Pos2::new(spc.x, spc.y - 5.5),
        Pos2::new(spc.x + 1.6, spc.y - 1.6),
        Pos2::new(spc.x + 5.5, spc.y),
        Pos2::new(spc.x + 1.6, spc.y + 1.6),
        Pos2::new(spc.x, spc.y + 5.5),
        Pos2::new(spc.x - 1.6, spc.y + 1.6),
        Pos2::new(spc.x - 5.5, spc.y),
        Pos2::new(spc.x - 1.6, spc.y - 1.6),
    ];
    ui.painter().add(Shape::convex_polygon(sp_pts, gen_fg, Stroke::NONE));
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((spc.x + 10.0).round(), spc.center_y(gen_r)),
        "Generate",
        11.5,
        CtWeight::SemiBold,
        gen_fg,
        gen_bg,
    );
    // Floating `Free` purple pill on top-right corner of Generate button.
    let free_r = Rect::from_min_size(Pos2::new(gen_r.max.x - 28.0, gen_r.min.y - 7.0), Vec2::new(28.0, 14.0));
    let free_bg = Color32::from_rgb(0x87, 0x7B, 0xF4);
    ui.painter().rect_filled(free_r, CornerRadius::same(4), free_bg);
    cleartype_text.paint_center_w(ui, free_r.center().round(), "Free", 9.0, CtWeight::SemiBold, Color32::WHITE, free_bg);

    if gen_resp.clicked() && has_prompt {
        ui_state.show_toast(format!("Generating {} image ({})...", AI_IMAGE_MODELS[model_idx].name, if res_idx == 0 { "2k" } else { "4k" }), now);
    }

    // 6. Floating Model selector dropdown popup.
    if model_open && model_card_rect.is_positive() {
        let pop_w = model_card_rect.width().max(260.0);
        let pop_h = 310.0;
        let pop_pos = Pos2::new(model_card_rect.min.x, model_card_rect.max.y + 4.0);
        let pop_rect = Rect::from_min_size(pop_pos, Vec2::new(pop_w, pop_h));
        let pop_bg = Color32::from_rgb(0x28, 0x28, 0x2B);
        let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));

        if ui.input(|i| i.pointer.any_pressed()) {
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                if !pop_rect.contains(pos) && !model_card_rect.contains(pos) {
                    close = true;
                }
            }
        }

        egui::Area::new(egui::Id::NULL.with("ed_gen_model_popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(pop_pos)
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(pop_w, pop_h), Sense::click());
                ui.painter().add(
                    egui::Shadow {
                        offset: [0, 6],
                        blur: 18,
                        spread: 0,
                        color: Color32::from_rgba_unmultiplied(0, 0, 0, 150),
                    }
                    .as_shape(rect, CornerRadius::same(8)),
                );
                ui.painter().rect_filled(rect, CornerRadius::same(8), pop_bg);
                ui.painter().rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x42)), StrokeKind::Inside);

                let row_h = 58.0;
                let list_h = (AI_IMAGE_MODELS.len() as f32) * row_h + 12.0;
                let mut m_scroll = ui.ctx().data(|d| d.get_temp::<f32>(model_scroll_id)).unwrap_or(0.0);
                let m_max = (list_h - (pop_h - 12.0)).max(0.0);
                if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| rect.contains(p))) {
                    let dy = ui.input(|i| i.smooth_scroll_delta.y);
                    if dy.abs() > 0.1 {
                        m_scroll = (m_scroll - dy).clamp(0.0, m_max);
                    }
                } else {
                    m_scroll = m_scroll.clamp(0.0, m_max);
                }
                ui.ctx().data_mut(|d| d.insert_temp(model_scroll_id, m_scroll));

                let inner_pop = rect.shrink(6.0);
                ui.scope_builder(egui::UiBuilder::new().max_rect(inner_pop), |ui| {
                    ui.set_clip_rect(inner_pop);
                    let mut ry = (inner_pop.min.y + 4.0 - m_scroll).round();
                    for (idx, m) in AI_IMAGE_MODELS.iter().enumerate() {
                        let rr = Rect::from_min_size(Pos2::new(inner_pop.min.x, ry), Vec2::new(inner_pop.width(), row_h));
                        let rhit = rr.intersect(inner_pop);
                        let is_hov = if rhit.is_positive() {
                            let r = ui.interact(rhit, egui::Id::NULL.with(("ed_gen_m_opt", idx)), Sense::click());
                            if r.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            if r.clicked() {
                                model_idx = idx;
                                ui.ctx().data_mut(|d| d.insert_temp(model_idx_id, model_idx));
                                close = true;
                            }
                            r.hovered()
                        } else {
                            false
                        };
                        let rbg = if is_hov {
                            ui.painter().rect_filled(rr, CornerRadius::same(6), Color32::from_rgb(0x36, 0x36, 0x3B));
                            Color32::from_rgb(0x36, 0x36, 0x3B)
                        } else {
                            pop_bg
                        };

                        if idx == model_idx {
                            let c = Pos2::new(rr.min.x + 12.0, rr.center().y.round());
                            let cst = Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN));
                            ui.painter().line_segment([Pos2::new(c.x - 3.0, c.y), Pos2::new(c.x - 0.5, c.y + 2.5)], cst);
                            ui.painter().line_segment([Pos2::new(c.x - 0.5, c.y + 2.5), Pos2::new(c.x + 4.0, c.y - 2.5)], cst);
                        }

                        let ib = Rect::from_min_size(Pos2::new(rr.min.x + 26.0, rr.min.y + 9.0), Vec2::splat(40.0));
                        paint_model_icon_box(ui.painter(), ib, m.brand);
                        let mx = ib.max.x + 12.0;
                        let ty = (rr.min.y + 18.0).round();
                        let mw = cleartype_text.measure_width(ui, m.name, 12.0, CtWeight::Medium, Color32::from_rgb(0xEB, 0xEB, 0xF0), rbg);
                        cleartype_text.paint_left_center_w(ui, Pos2::new(mx, ty), m.name, 12.0, CtWeight::Medium, Color32::from_rgb(0xEB, 0xEB, 0xF0), rbg);
                        if m.is_pro {
                            ui.painter().image(
                                editor_icons.proj_vip_diamond.id(),
                                Rect::from_min_size(Pos2::new((mx + mw + 6.0).round(), (ty - 6.5).round()), Vec2::splat(13.0)),
                                uv,
                                Color32::WHITE,
                            );
                        }
                        let dw = (rr.max.x - 10.0 - mx).max(60.0);
                        let (d1, d2) = wrap_two_lines(ui, m.desc, 11.0, dw, cleartype_text, Color32::from_rgb(0x90, 0x90, 0x98), rbg);
                        cleartype_text.paint_left_center_w(ui, Pos2::new(mx, (rr.min.y + 35.0).round()), &d1, 11.0, CtWeight::Regular, Color32::from_rgb(0x90, 0x90, 0x98), rbg);
                        if let Some(line2) = d2 {
                            cleartype_text.paint_left_center_w(ui, Pos2::new(mx, (rr.min.y + 49.0).round()), &line2, 11.0, CtWeight::Regular, Color32::from_rgb(0x90, 0x90, 0x98), rbg);
                        }
                        ry += row_h;
                    }
                });
            });

        if close {
            ui.ctx().data_mut(|d| d.insert_temp(model_open_id, false));
        }
    }

    // 7. Floating Settings dropdown popup (`Resolution: 2k | 4k` + `Aspect ratio: 16:9..9:16`).
    if settings_open && settings_pill_rect.is_positive() {
        let pop_w = (right_x - left_x).max(296.0);
        let pop_h = 166.0;
        let pop_pos = Pos2::new((right_x - pop_w).min(left_x), settings_pill_rect.max.y + 4.0);
        let pop_rect = Rect::from_min_size(pop_pos, Vec2::new(pop_w, pop_h));
        let pop_bg = Color32::from_rgb(0x28, 0x28, 0x2B);
        let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));

        if ui.input(|i| i.pointer.any_pressed()) {
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                if !pop_rect.contains(pos) && !settings_pill_rect.contains(pos) {
                    close = true;
                }
            }
        }

        egui::Area::new(egui::Id::NULL.with("ed_gen_settings_popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(pop_pos)
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(pop_w, pop_h), Sense::click());
                ui.painter().add(
                    egui::Shadow {
                        offset: [0, 6],
                        blur: 18,
                        spread: 0,
                        color: Color32::from_rgba_unmultiplied(0, 0, 0, 150),
                    }
                    .as_shape(rect, CornerRadius::same(8)),
                );
                ui.painter().rect_filled(rect, CornerRadius::same(8), pop_bg);
                ui.painter().rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x42)), StrokeKind::Inside);

                let pl = rect.min.x + 14.0;
                let pr = rect.max.x - 14.0;
                let pw = (pr - pl).max(120.0);

                // `Resolution`
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(pl, (rect.min.y + 18.0).round()),
                    "Resolution",
                    11.0,
                    CtWeight::Regular,
                    Color32::from_rgb(0x8C, 0x8C, 0x94),
                    pop_bg,
                );
                let res_bar = Rect::from_min_size(Pos2::new(pl, rect.min.y + 32.0), Vec2::new(pw, 28.0));
                let bar_bg = Color32::from_rgb(0x21, 0x21, 0x24);
                ui.painter().rect_filled(res_bar, CornerRadius::same(6), bar_bg);
                let half_w = (res_bar.width() * 0.5).round();
                for (ri, &rlbl) in ["2k", "4k"].iter().enumerate() {
                    let rx = if ri == 0 { res_bar.min.x } else { res_bar.min.x + half_w };
                    let rw = if ri == 0 { half_w } else { res_bar.max.x - rx };
                    let cell = Rect::from_min_size(Pos2::new(rx, res_bar.min.y), Vec2::new(rw, res_bar.height())).shrink(2.0);
                    let r_resp = ui.interact(cell, egui::Id::NULL.with(("ed_gen_res", ri)), Sense::click());
                    if r_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if r_resp.clicked() {
                        res_idx = ri;
                        ui.ctx().data_mut(|d| d.insert_temp(res_idx_id, res_idx));
                    }
                    let cbg = if res_idx == ri {
                        let f = Color32::from_rgb(0x46, 0x46, 0x4C);
                        ui.painter().rect_filled(cell, CornerRadius::same(4), f);
                        f
                    } else {
                        bar_bg
                    };
                    cleartype_text.paint_center_w(
                        ui,
                        cell.center().round(),
                        rlbl,
                        11.0,
                        CtWeight::Regular,
                        if res_idx == ri { Color32::from_rgb(0xF0, 0xF0, 0xF4) } else { Color32::from_rgb(0x9C, 0x9C, 0xA4) },
                        cbg,
                    );
                    if ri == 1 {
                        let b_lbl = "2 uses left this month";
                        let b_bg = Color32::from_rgb(0x87, 0x7B, 0xF4);
                        let bw = (cleartype_text.measure_width(ui, b_lbl, 8.5, CtWeight::SemiBold, Color32::WHITE, b_bg) + 10.0).min(cell.width() * 0.72);
                        let br = Rect::from_min_size(Pos2::new(cell.max.x - bw, res_bar.min.y - 6.0), Vec2::new(bw, 13.0));
                        ui.painter().rect_filled(br, CornerRadius::same(4), b_bg);
                        let bt = truncate_to_width(ui, b_lbl, 8.5, br.width() - 6.0, cleartype_text, Color32::WHITE, b_bg);
                        cleartype_text.paint_center_w(ui, br.center().round(), &bt, 8.5, CtWeight::SemiBold, Color32::WHITE, b_bg);
                    }
                }

                // `Aspect ratio`
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(pl, (rect.min.y + 80.0).round()),
                    "Aspect ratio",
                    11.0,
                    CtWeight::Regular,
                    Color32::from_rgb(0x8C, 0x8C, 0x94),
                    pop_bg,
                );
                let ar_bar = Rect::from_min_size(Pos2::new(pl, rect.min.y + 94.0), Vec2::new(pw, 54.0));
                ui.painter().rect_filled(ar_bar, CornerRadius::same(6), bar_bg);
                let step = ar_bar.width() / ASPECT_RATIOS.len() as f32;
                for (ai, &(albl, rw, rh)) in ASPECT_RATIOS.iter().enumerate() {
                    let ax = ar_bar.min.x + ai as f32 * step;
                    let cell = Rect::from_min_size(Pos2::new(ax, ar_bar.min.y), Vec2::new(step, ar_bar.height())).shrink(2.0);
                    let a_resp = ui.interact(cell, egui::Id::NULL.with(("ed_gen_ar", ai)), Sense::click());
                    if a_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if a_resp.clicked() {
                        ratio_idx = ai;
                        ui.ctx().data_mut(|d| d.insert_temp(ratio_idx_id, ratio_idx));
                    }
                    let on = ratio_idx == ai;
                    let cbg = if on {
                        let f = Color32::from_rgb(0x46, 0x46, 0x4C);
                        ui.painter().rect_filled(cell, CornerRadius::same(5), f);
                        f
                    } else {
                        bar_bg
                    };
                    let fg = if on { Color32::from_rgb(0xF4, 0xF4, 0xF8) } else { Color32::from_rgb(0xB8, 0xB8, 0xC0) };
                    let box_r = Rect::from_center_size(Pos2::new(cell.center().x.round(), (cell.min.y + 18.0).round()), Vec2::new(rw, rh));
                    ui.painter().rect_stroke(box_r, CornerRadius::same(1), Stroke::new(if on { 1.6 } else { 1.3 }, fg), StrokeKind::Inside);
                    cleartype_text.paint_center_w(ui, Pos2::new(cell.center().x.round(), (cell.max.y - 12.0).round()), albl, 10.0, CtWeight::Regular, fg, cbg);
                }
            });

        if close {
            ui.ctx().data_mut(|d| d.insert_temp(settings_open_id, false));
        }
    }
}

trait RectCenterY {
    fn center_y(&self, r: Rect) -> f32;
}
impl RectCenterY for Pos2 {
    fn center_y(&self, r: Rect) -> f32 {
        r.center().y.round()
    }
}

#[derive(Clone, Copy)]
struct AiVideoModelSpec {
    name: &'static str,
    desc: &'static str,
    brand: AiModelBrand,
    is_pro: bool,
    enabled: bool,
}

const AI_VIDEO_MODELS: [AiVideoModelSpec; 8] = [
    AiVideoModelSpec {
        name: "Dreamina Seedance 2.5",
        desc: "30s clips, control every shot to the second. Use only media you have rights and consent for.",
        brand: AiModelBrand::DreaminaStar,
        is_pro: true,
        enabled: true,
    },
    AiVideoModelSpec {
        name: "HappyWan",
        desc: "45-second clips, up to 70 references",
        brand: AiModelBrand::HappyWan,
        is_pro: true,
        enabled: true,
    },
    AiVideoModelSpec {
        name: "Seedance 2.5 Flash",
        desc: "Fast generation with realistic results",
        brand: AiModelBrand::DreaminaStar,
        is_pro: true,
        enabled: true,
    },
    AiVideoModelSpec {
        name: "Dreamina Seedance 2.0",
        desc: "Most versatile, director-level control, now up to 4K. Use only media you have rights and consent for.",
        brand: AiModelBrand::DreaminaStar,
        is_pro: true,
        enabled: true,
    },
    AiVideoModelSpec {
        name: "Dreamina Seedance 2.0 Fast",
        desc: "Faster generation, director-level control. Use only media you have rights and consent for.",
        brand: AiModelBrand::DreaminaStar,
        is_pro: true,
        enabled: true,
    },
    AiVideoModelSpec {
        name: "Dreamina Seedance 2.0 Mini",
        desc: "Lower cost, quicker results. Use only media you have rights and consent for.",
        brand: AiModelBrand::DreaminaStar,
        is_pro: true,
        enabled: true,
    },
    AiVideoModelSpec {
        name: "Dreamina Seedance 1.0 Fast",
        desc: "Smooth motion, faster generation",
        brand: AiModelBrand::DreaminaStar,
        is_pro: false,
        enabled: true,
    },
    AiVideoModelSpec {
        name: "Dreamina Seedance Frames",
        desc: "Start and end frame control",
        brand: AiModelBrand::DreaminaStar,
        is_pro: false,
        enabled: false,
    },
];

const VIDEO_RES_OPTIONS: [&str; 4] = ["480p", "720p", "1080p", "4k"];
const VIDEO_ASPECT_RATIOS: [(&str, f32, f32); 7] = [
    ("Fit", 0.0, 0.0),
    ("9:16", 8.5, 14.0),
    ("1:1", 12.0, 12.0),
    ("3:4", 10.0, 13.0),
    ("16:9", 14.0, 9.0),
    ("4:3", 13.0, 10.0),
    ("21:9", 15.0, 8.0),
];

/// Renders `Media > Generate > AI video` inside `content_rect` with fixed bottom footer.
#[allow(clippy::too_many_arguments)]
pub(super) fn render_ai_video_generate_panel(
    ui: &mut egui::Ui,
    content_rect: Rect,
    _state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    let mode_id = egui::Id::NULL.with("ed_gen_ai_vid_mode");
    let prompt_id = egui::Id::NULL.with("ed_gen_ai_vid_prompt");
    let exp_id = egui::Id::NULL.with("ed_gen_ai_vid_exp");
    let model_idx_id = egui::Id::NULL.with("ed_gen_ai_vid_model");
    let model_open_id = egui::Id::NULL.with("ed_gen_ai_vid_model_open");
    let model_scroll_id = egui::Id::NULL.with("ed_gen_ai_vid_model_scroll");
    let dur_id = egui::Id::NULL.with("ed_gen_ai_vid_dur");
    let res_idx_id = egui::Id::NULL.with("ed_gen_ai_vid_res");
    let ratio_idx_id = egui::Id::NULL.with("ed_gen_ai_vid_ratio");
    let gen_cnt_id = egui::Id::NULL.with("ed_gen_ai_vid_count");
    let audio_id = egui::Id::NULL.with("ed_gen_ai_vid_audio");
    let settings_open_id = egui::Id::NULL.with("ed_gen_ai_vid_settings_open");
    let scroll_id = egui::Id::NULL.with("ed_gen_ai_vid_scroll");
    let ref_tex_id = egui::Id::NULL.with("ed_gen_ai_vid_ref_tex");
    let ref_slot_id = egui::Id::NULL.with("ed_gen_ai_vid_ref_slot");

    type PendingImgSlot = std::sync::Arc<std::sync::Mutex<Option<egui::ColorImage>>>;
    let ref_slot: PendingImgSlot = ui
        .ctx()
        .data(|d| d.get_temp::<PendingImgSlot>(ref_slot_id))
        .unwrap_or_else(|| {
            let arc = std::sync::Arc::new(std::sync::Mutex::new(None));
            ui.ctx().data_mut(|d| d.insert_temp(ref_slot_id, arc.clone()));
            arc
        });
    if let Ok(mut guard) = ref_slot.try_lock() {
        if let Some(img) = guard.take() {
            let tex = ui.ctx().load_texture(
                "ed_gen_ai_vid_ref_preview",
                img,
                egui::TextureOptions::LINEAR,
            );
            ui.ctx().data_mut(|d| d.insert_temp(ref_tex_id, tex));
        }
    }

    let mut mode = ui.ctx().data(|d| d.get_temp::<usize>(mode_id)).unwrap_or(0).min(2);
    let mut prompt = ui.ctx().data(|d| d.get_temp::<String>(prompt_id)).unwrap_or_default();
    let mut expanded = ui.ctx().data(|d| d.get_temp::<bool>(exp_id)).unwrap_or(false);
    let mut model_idx = ui.ctx().data(|d| d.get_temp::<usize>(model_idx_id)).unwrap_or(0).min(AI_VIDEO_MODELS.len() - 1);
    let mut model_open = ui.ctx().data(|d| d.get_temp::<bool>(model_open_id)).unwrap_or(false);
    let mut dur_secs = ui.ctx().data(|d| d.get_temp::<f32>(dur_id)).unwrap_or(10.0).clamp(0.0, 30.0);
    let mut res_idx = ui.ctx().data(|d| d.get_temp::<usize>(res_idx_id)).unwrap_or(3).min(3);
    let mut ratio_idx = ui.ctx().data(|d| d.get_temp::<usize>(ratio_idx_id)).unwrap_or(0).min(VIDEO_ASPECT_RATIOS.len() - 1);
    let mut gen_cnt = ui.ctx().data(|d| d.get_temp::<usize>(gen_cnt_id)).unwrap_or(0).min(3);
    let mut audio_on = ui.ctx().data(|d| d.get_temp::<bool>(audio_id)).unwrap_or(true);
    let mut settings_open = ui.ctx().data(|d| d.get_temp::<bool>(settings_open_id)).unwrap_or(false);
    let mut scroll_y = ui.ctx().data(|d| d.get_temp::<f32>(scroll_id)).unwrap_or(0.0);

    let footer_h = 44.0;
    let body_rect = Rect::from_min_max(
        content_rect.min,
        Pos2::new(content_rect.max.x, (content_rect.max.y - footer_h).max(content_rect.min.y)),
    );
    let footer_rect = Rect::from_min_max(
        Pos2::new((content_rect.min.x + 1.0).min(content_rect.max.x), body_rect.max.y),
        content_rect.max,
    );

    let left_x = (body_rect.min.x + 14.0).round();
    let right_x = (body_rect.max.x - 14.0).round();
    let inner_w = (right_x - left_x).max(160.0);
    let prompt_hdr_h = if mode == 2 { 22.0 } else { 0.0 };
    let prompt_box_h = if mode == 2 {
        if expanded { 176.0 } else { 118.0 }
    } else if expanded {
        226.0
    } else {
        174.0
    };
    let total_h = 12.0 + 38.0 + prompt_hdr_h + prompt_box_h + 16.0 + 22.0 + 58.0 + 16.0 + 28.0 + 16.0;
    let max_scroll = (total_h - body_rect.height()).max(0.0);

    if !model_open && !settings_open
        && ui.input(|i| i.pointer.hover_pos().is_some_and(|p| body_rect.contains(p)))
    {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            scroll_y = (scroll_y - dy).clamp(0.0, max_scroll);
        }
    } else {
        scroll_y = scroll_y.clamp(0.0, max_scroll);
    }
    ui.ctx().data_mut(|d| d.insert_temp(scroll_id, scroll_y));

    let mut model_card_rect = Rect::NOTHING;
    let mut settings_pill_rect = Rect::NOTHING;

    ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
        ui.set_clip_rect(body_rect);
        let mut y = (body_rect.min.y + 12.0 - scroll_y).round();

        // 1. Top 3 mode pills (`Image to video` + `Try free`, `Omni reference`, `Text to video`).
        let mut px = left_x;
        let pill_h = 26.0;
        let mode_labels = ["Image to video", "Omni reference", "Text to video"];
        for (mi, &mlbl) in mode_labels.iter().enumerate() {
            let tw = cleartype_text.measure_width(ui, mlbl, 11.0, CtWeight::Medium, Color32::WHITE, Color32::from_rgb(0x36, 0x36, 0x3A));
            let pw = (tw + 20.0).round();
            if px + pw > right_x + 2.0 && px > left_x {
                px = left_x;
                y += pill_h + 6.0;
            }
            let pr = Rect::from_min_size(Pos2::new(px, y), Vec2::new(pw, pill_h));
            let p_hit = pr.intersect(body_rect);
            let hovered = if p_hit.is_positive() {
                let r = ui.interact(p_hit, egui::Id::NULL.with(("ed_gen_vid_mode", mi)), Sense::click());
                if r.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if r.clicked() {
                    mode = mi;
                    ui.ctx().data_mut(|d| d.insert_temp(mode_id, mode));
                }
                r.hovered()
            } else {
                false
            };
            let on = mode == mi;
            let mbg = if on {
                Color32::from_rgb(0x42, 0x42, 0x47)
            } else if hovered {
                Color32::from_rgb(0x32, 0x32, 0x36)
            } else {
                Color32::from_rgb(0x28, 0x28, 0x2B)
            };
            ui.painter().rect_filled(pr, CornerRadius::same(13), mbg);
            cleartype_text.paint_center_w(
                ui,
                pr.center().round(),
                mlbl,
                11.0,
                if on { CtWeight::Medium } else { CtWeight::Regular },
                if on || hovered { Color32::from_rgb(0xF0, 0xF0, 0xF4) } else { Color32::from_rgb(0xB4, 0xB4, 0xBC) },
                mbg,
            );
            if mi == 0 {
                let tf_bg = Color32::from_rgb(0x87, 0x7B, 0xF4);
                let tf_r = Rect::from_min_size(Pos2::new(pr.max.x - 42.0, pr.min.y - 7.0), Vec2::new(42.0, 14.0));
                ui.painter().rect_filled(tf_r, CornerRadius::same(4), tf_bg);
                cleartype_text.paint_center_w(ui, tf_r.center().round(), "Try free", 8.5, CtWeight::SemiBold, Color32::WHITE, tf_bg);
            }
            px += pw + 6.0;
        }
        y += pill_h + 12.0;

        // 2. Optional `Prompt (i)` header (`Text to video`) + Prompt card.
        let hdr_fg = Color32::from_rgb(0xDC, 0xDC, 0xE2);
        if mode == 2 {
            let ph_cy = (y + 9.0).round();
            let pw = cleartype_text.measure_width(ui, "Prompt", 11.5, CtWeight::Medium, hdr_fg, panel_bg);
            cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, ph_cy), "Prompt", 11.5, CtWeight::Medium, hdr_fg, panel_bg);
            let pic = Pos2::new((left_x + pw + 11.0).round(), ph_cy);
            ui.painter().circle_stroke(pic, 5.2, Stroke::new(1.0, Color32::from_rgb(0x76, 0x76, 0x7E)));
            ui.painter().circle_filled(Pos2::new(pic.x, pic.y - 2.0), 0.85, Color32::from_rgb(0x76, 0x76, 0x7E));
            ui.painter().line_segment([Pos2::new(pic.x, pic.y - 0.3), Pos2::new(pic.x, pic.y + 2.6)], Stroke::new(1.1, Color32::from_rgb(0x76, 0x76, 0x7E)));
            y += 22.0;
        }
        let p_rect = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(inner_w, prompt_box_h));
        let p_bg = Color32::from_rgb(0x23, 0x23, 0x26);
        ui.painter().rect_filled(p_rect, CornerRadius::same(8), p_bg);

        let edit_top = if mode != 2 {
            let plus_r = Rect::from_min_size(Pos2::new(p_rect.min.x + 14.0, p_rect.min.y + 14.0), Vec2::splat(54.0));
            let plus_hit = plus_r.intersect(body_rect);
            let plus_hov = if plus_hit.is_positive() {
                let pr = ui.interact(plus_hit, egui::Id::NULL.with("ed_gen_vid_ref_plus"), Sense::click());
                if pr.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if pr.clicked() {
                    let slot = ref_slot.clone();
                    let ctx = ui.ctx().clone();
                    #[cfg(target_os = "windows")]
                    let hwnd = crate::cover_selector::current_active_hwnd_win32();
                    std::thread::spawn(move || {
                        #[cfg(target_os = "windows")]
                        let picked = crate::cover_selector::pick_cover_image_vista_win32(hwnd, "");
                        #[cfg(not(target_os = "windows"))]
                        let picked: Option<String> = None;
                        if let Some(path) = picked {
                            if let Some(img) = crate::cover_selector::decode_single_frame_png(
                                std::path::Path::new(&path),
                                0.0,
                                MediaAssetKind::Photo,
                                512,
                            ) {
                                if let Ok(mut g) = slot.lock() {
                                    *g = Some(img);
                                }
                                ctx.request_repaint();
                            }
                        }
                    });
                }
                pr.hovered()
            } else {
                false
            };
            let plus_bg = if plus_hov { Color32::from_rgb(0x32, 0x32, 0x37) } else { Color32::from_rgb(0x26, 0x26, 0x29) };
            ui.painter().rect(
                plus_r,
                CornerRadius::same(8),
                plus_bg,
                Stroke::new(1.0, Color32::from_rgb(0x35, 0x35, 0x3A)),
                StrokeKind::Inside,
            );
            if let Some(tex) = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(ref_tex_id)) {
                ui.painter().image(tex.id(), plus_r.shrink(2.0), uv, Color32::WHITE);
            } else {
                let pc = plus_r.center();
                let pst = Stroke::new(1.6, Color32::from_rgb(0x9C, 0x9C, 0xA4));
                ui.painter().line_segment([Pos2::new(pc.x - 6.0, pc.y), Pos2::new(pc.x + 6.0, pc.y)], pst);
                ui.painter().line_segment([Pos2::new(pc.x, pc.y - 6.0), Pos2::new(pc.x, pc.y + 6.0)], pst);
            }
            plus_r.max.y + 10.0
        } else {
            p_rect.min.y + 14.0
        };

        let edit_r = Rect::from_min_max(
            Pos2::new(p_rect.min.x + 14.0, edit_top),
            Pos2::new(p_rect.max.x - 14.0, p_rect.max.y - 38.0),
        );
        if edit_r.intersect(body_rect).is_positive() {
            ui.scope_builder(egui::UiBuilder::new().max_rect(edit_r), |ui| {
                ui.visuals_mut().extreme_bg_color = p_bg;
                ui.visuals_mut().widgets.inactive.bg_fill = p_bg;
                ui.visuals_mut().widgets.hovered.bg_fill = p_bg;
                ui.visuals_mut().widgets.active.bg_fill = p_bg;
                ui.visuals_mut().override_text_color = Some(Color32::from_rgb(0xE2, 0xE2, 0xE8));
                let hint_str = if mode == 1 {
                    "Reference up to 30 images, 10 videos, and 10 audio files. Use only media you have rights and consent for."
                } else {
                    "(Optional) Describe your video. Use only media you have rights and consent for."
                };
                let resp = ui.add_sized(
                    edit_r.size(),
                    egui::TextEdit::multiline(&mut prompt)
                        .frame(egui::Frame::NONE)
                        .hint_text(
                            egui::RichText::new(hint_str)
                                .size(11.5)
                                .color(Color32::from_rgb(0x6E, 0x6E, 0x74)),
                        ),
                );
                if resp.changed() {
                    ui.ctx().data_mut(|d| d.insert_temp(prompt_id, prompt.clone()));
                }
            });
        }

        let tmpl_r = Rect::from_min_size(Pos2::new(p_rect.min.x + 14.0, p_rect.max.y - 34.0), Vec2::splat(24.0));
        let tmpl_hit = tmpl_r.intersect(body_rect);
        let tmpl_hov = if tmpl_hit.is_positive() {
            let tr = ui.interact(tmpl_hit, egui::Id::NULL.with("ed_gen_vid_tmpl"), Sense::click());
            if tr.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if tr.clicked() && prompt.trim().is_empty() {
                prompt = "Smooth cinematic camera push-in with realistic ambient motion".to_owned();
                ui.ctx().data_mut(|d| d.insert_temp(prompt_id, prompt.clone()));
            }
            tr.hovered()
        } else {
            false
        };
        let tmpl_bg = if tmpl_hov { Color32::from_rgb(0x42, 0x42, 0x48) } else { Color32::from_rgb(0x35, 0x35, 0x3A) };
        ui.painter().rect_filled(tmpl_r, CornerRadius::same(5), tmpl_bg);
        let tc = tmpl_r.center();
        let tst = Stroke::new(1.15, Color32::from_rgb(0xCC, 0xCC, 0xD4));
        ui.painter().rect_stroke(
            Rect::from_center_size(Pos2::new(tc.x - 0.5, tc.y + 0.5), Vec2::new(9.5, 9.5)),
            CornerRadius::same(1),
            tst,
            StrokeKind::Inside,
        );
        ui.painter().line_segment([Pos2::new(tc.x - 3.0, tc.y - 0.5), Pos2::new(tc.x + 2.0, tc.y - 0.5)], tst);
        ui.painter().line_segment([Pos2::new(tc.x - 3.0, tc.y + 2.2), Pos2::new(tc.x + 1.0, tc.y + 2.2)], tst);
        ui.painter().circle_filled(Pos2::new(tc.x + 4.2, tc.y - 4.0), 1.3, Color32::from_rgb(0xDC, 0xDC, 0xE2));

        let exp_r = Rect::from_min_size(Pos2::new(p_rect.max.x - 30.0, p_rect.max.y - 30.0), Vec2::splat(20.0));
        if exp_r.intersect(body_rect).is_positive() {
            let er = ui.interact(exp_r.intersect(body_rect), egui::Id::NULL.with("ed_gen_vid_expand"), Sense::click());
            if er.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if er.clicked() {
                expanded = !expanded;
                ui.ctx().data_mut(|d| d.insert_temp(exp_id, expanded));
            }
        }
        let ec = exp_r.center();
        let est = Stroke::new(1.1, Color32::from_rgb(0x88, 0x88, 0x90));
        ui.painter().line_segment([Pos2::new(ec.x - 3.5, ec.y + 3.5), Pos2::new(ec.x + 3.5, ec.y - 3.5)], est);
        ui.painter().line_segment([Pos2::new(ec.x + 0.8, ec.y - 3.5), Pos2::new(ec.x + 3.5, ec.y - 3.5)], est);
        ui.painter().line_segment([Pos2::new(ec.x + 3.5, ec.y - 3.5), Pos2::new(ec.x + 3.5, ec.y - 0.8)], est);
        ui.painter().line_segment([Pos2::new(ec.x - 3.5, ec.y + 3.5), Pos2::new(ec.x - 0.8, ec.y + 3.5)], est);
        ui.painter().line_segment([Pos2::new(ec.x - 3.5, ec.y + 3.5), Pos2::new(ec.x - 3.5, ec.y + 0.8)], est);
        y += prompt_box_h + 16.0;

        // 3. `Model` label + selector card.
        cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, (y + 9.0).round()), "Model", 11.5, CtWeight::Medium, hdr_fg, panel_bg);
        y += 22.0;

        let card_r = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(inner_w, 58.0));
        model_card_rect = card_r;
        let card_hit = card_r.intersect(body_rect);
        let card_hov = if card_hit.is_positive() {
            let cr = ui.interact(card_hit, egui::Id::NULL.with("ed_gen_vid_model_card"), Sense::click());
            if cr.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if cr.clicked() {
                model_open = !model_open;
                settings_open = false;
                ui.ctx().data_mut(|d| {
                    d.insert_temp(model_open_id, model_open);
                    d.insert_temp(settings_open_id, false);
                });
            }
            cr.hovered()
        } else {
            false
        };
        let card_bg = if card_hov || model_open { Color32::from_rgb(0x37, 0x37, 0x3C) } else { Color32::from_rgb(0x2E, 0x2E, 0x32) };
        ui.painter().rect_filled(card_r, CornerRadius::same(8), card_bg);

        let active_model = AI_VIDEO_MODELS[model_idx];
        let icon_box = Rect::from_min_size(Pos2::new(card_r.min.x + 10.0, card_r.min.y + 9.0), Vec2::splat(40.0));
        paint_model_icon_box(ui.painter(), icon_box, active_model.brand);
        let tx = icon_box.max.x + 12.0;
        let title_y = (card_r.min.y + 20.0).round();
        let nw = cleartype_text.measure_width(ui, active_model.name, 12.0, CtWeight::Medium, Color32::from_rgb(0xEB, 0xEB, 0xF0), card_bg);
        cleartype_text.paint_left_center_w(ui, Pos2::new(tx, title_y), active_model.name, 12.0, CtWeight::Medium, Color32::from_rgb(0xEB, 0xEB, 0xF0), card_bg);
        if active_model.is_pro {
            ui.painter().image(
                editor_icons.proj_vip_diamond.id(),
                Rect::from_min_size(Pos2::new((tx + nw + 6.0).round(), (title_y - 6.5).round()), Vec2::splat(13.0)),
                uv,
                Color32::WHITE,
            );
        }
        let max_desc_w = (card_r.max.x - 28.0 - tx).max(60.0);
        let desc_trunc = truncate_to_width(ui, active_model.desc, 11.0, max_desc_w, cleartype_text, Color32::from_rgb(0x90, 0x90, 0x98), card_bg);
        cleartype_text.paint_left_center_w(ui, Pos2::new(tx, (card_r.min.y + 39.0).round()), &desc_trunc, 11.0, CtWeight::Regular, Color32::from_rgb(0x90, 0x90, 0x98), card_bg);
        paint_v_chevron(ui.painter(), Pos2::new(card_r.max.x - 14.0, card_r.center().y.round()), model_open, Color32::from_rgb(0xC8, 0xC8, 0xD0));
        y += 72.0;

        // 4. `Settings` + `Audio (i) [switch]` row.
        let s_cy = (y + 13.0).round();
        cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, s_cy), "Settings", 11.5, CtWeight::Medium, hdr_fg, panel_bg);

        let sw_r = Rect::from_min_size(Pos2::new(right_x - 32.0, (s_cy - 8.0).round()), Vec2::new(32.0, 16.0));
        if sw_r.intersect(body_rect).is_positive() {
            let sr = ui.interact(sw_r.intersect(body_rect), egui::Id::NULL.with("ed_gen_vid_audio_sw"), Sense::click());
            if sr.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if sr.clicked() {
                audio_on = !audio_on;
                ui.ctx().data_mut(|d| d.insert_temp(audio_id, audio_on));
            }
        }
        ui.painter().rect_filled(sw_r, CornerRadius::same(8), if audio_on { rgb(EditorPalette::BRAND_CYAN) } else { Color32::from_rgb(0x48, 0x48, 0x4C) });
        ui.painter().circle_filled(Pos2::new(if audio_on { sw_r.max.x - 8.0 } else { sw_r.min.x + 8.0 }, sw_r.center().y), 4.8, Color32::WHITE);

        let aic = Pos2::new((sw_r.min.x - 11.0).round(), s_cy);
        ui.painter().circle_stroke(aic, 5.2, Stroke::new(1.0, Color32::from_rgb(0x76, 0x76, 0x7E)));
        ui.painter().circle_filled(Pos2::new(aic.x, aic.y - 2.0), 0.85, Color32::from_rgb(0x76, 0x76, 0x7E));
        ui.painter().line_segment([Pos2::new(aic.x, aic.y - 0.3), Pos2::new(aic.x, aic.y + 2.6)], Stroke::new(1.1, Color32::from_rgb(0x76, 0x76, 0x7E)));
        let audio_lbl_w = cleartype_text.measure_width(ui, "Audio", 11.5, CtWeight::Regular, hdr_fg, panel_bg);
        let audio_x = (aic.x - 10.0 - audio_lbl_w).round();
        cleartype_text.paint_left_center_w(ui, Pos2::new(audio_x, s_cy), "Audio", 11.5, CtWeight::Regular, hdr_fg, panel_bg);

        let pill_x = (left_x + 56.0).round();
        let pill_r = Rect::from_min_max(Pos2::new(pill_x, y), Pos2::new((audio_x - 10.0).max(pill_x + 90.0), y + 26.0));
        settings_pill_rect = pill_r;
        let pill_hit = pill_r.intersect(body_rect);
        let pill_hov = if pill_hit.is_positive() {
            let sr = ui.interact(pill_hit, egui::Id::NULL.with("ed_gen_vid_settings_pill"), Sense::click());
            if sr.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if sr.clicked() {
                settings_open = !settings_open;
                model_open = false;
                ui.ctx().data_mut(|d| {
                    d.insert_temp(settings_open_id, settings_open);
                    d.insert_temp(model_open_id, false);
                });
            }
            sr.hovered()
        } else {
            false
        };
        let pill_bg = if pill_hov || settings_open { Color32::from_rgb(0x37, 0x37, 0x3C) } else { Color32::from_rgb(0x2E, 0x2E, 0x32) };
        ui.painter().rect_filled(pill_r, CornerRadius::same(6), pill_bg);
        let summary = format!(
            "{:.0}s · {} · {} · x{}",
            dur_secs,
            VIDEO_RES_OPTIONS[res_idx],
            VIDEO_ASPECT_RATIOS[ratio_idx].0,
            gen_cnt + 1
        );
        let sum_trunc = truncate_to_width(ui, &summary, 11.0, (pill_r.width() - 32.0).max(40.0), cleartype_text, Color32::from_rgb(0xE2, 0xE2, 0xE8), pill_bg);
        cleartype_text.paint_left_center_w(ui, Pos2::new(pill_r.min.x + 10.0, s_cy), &sum_trunc, 11.0, CtWeight::Regular, Color32::from_rgb(0xE2, 0xE2, 0xE8), pill_bg);
        paint_v_chevron(ui.painter(), Pos2::new(pill_r.max.x - 12.0, s_cy), settings_open, Color32::from_rgb(0xC8, 0xC8, 0xD0));

        if max_scroll > 0.5 {
            let track_h = (body_rect.height() - 12.0).max(24.0);
            let ratio = (body_rect.height() / total_h).clamp(0.18, 0.88);
            let thumb_h = (track_h * ratio).max(26.0);
            let t = (scroll_y / max_scroll).clamp(0.0, 1.0);
            let ty = (body_rect.min.y + 6.0 + t * (track_h - thumb_h)).round();
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(body_rect.max.x - 6.0, ty), Vec2::new(4.0, thumb_h)),
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 82),
            );
        }
    });

    // 5. Fixed bottom footer: Ultra upgrade banner + `✦ Generate` CTA with `✦ 2440` badge (`rightBottomRadius: 8`).
    ui.painter().rect_filled(
        footer_rect,
        super::panel_footer_corner_radius(false, true),
        panel_bg,
    );
    let gen_w = 100.0;
    let gen_h = 28.0;
    let gen_r = Rect::from_min_size(
        Pos2::new((footer_rect.max.x - 14.0 - gen_w).round(), (footer_rect.center().y - gen_h * 0.5 + 2.0).round()),
        Vec2::new(gen_w, gen_h),
    );
    let upg_r = Rect::from_min_max(
        Pos2::new(left_x, footer_rect.min.y + 6.0),
        Pos2::new((gen_r.min.x - 10.0).max(left_x + 60.0), footer_rect.max.y - 4.0),
    );
    let upg_resp = ui.interact(upg_r, egui::Id::NULL.with("ed_gen_vid_ultra"), Sense::click());
    if upg_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if upg_resp.clicked() {
        ui_state.show_toast("Upgrade to Ultra to unlock extended AI video generation", now);
    }
    let uc_y = upg_r.center().y.round();
    ui.painter().image(
        editor_icons.proj_vip_diamond.id(),
        Rect::from_min_size(Pos2::new(upg_r.min.x, (uc_y - 7.0).round()), Vec2::splat(14.0)),
        uv,
        Color32::WHITE,
    );
    let utxt_max = (upg_r.width() - 32.0).max(40.0);
    let utxt = truncate_to_width(
        ui,
        "Upgrade to Ultra to use this feature",
        11.0,
        utxt_max,
        cleartype_text,
        Color32::from_rgb(0xCC, 0xCC, 0xD2),
        panel_bg,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(upg_r.min.x + 20.0, uc_y),
        &utxt,
        11.0,
        CtWeight::Regular,
        if upg_resp.hovered() { Color32::WHITE } else { Color32::from_rgb(0xC8, 0xC8, 0xD0) },
        panel_bg,
    );
    let uax = upg_r.max.x - 4.0;
    let uast = Stroke::new(1.2, Color32::from_rgb(0x98, 0x98, 0xA0));
    ui.painter().line_segment([Pos2::new(uax - 2.0, uc_y - 3.0), Pos2::new(uax + 1.2, uc_y)], uast);
    ui.painter().line_segment([Pos2::new(uax + 1.2, uc_y), Pos2::new(uax - 2.0, uc_y + 3.0)], uast);

    let has_ref = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(ref_tex_id)).is_some();
    let can_generate = !prompt.trim().is_empty() || (mode != 2 && has_ref);
    let gen_resp = ui.interact(gen_r, egui::Id::NULL.with("ed_gen_vid_cta"), Sense::click());
    if can_generate && gen_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let gen_bg = if can_generate {
        if gen_resp.hovered() { rgb(EditorPalette::BRAND_CYAN_HOVER) } else { rgb(EditorPalette::BRAND_CYAN) }
    } else {
        Color32::from_rgb(0x22, 0x45, 0x49)
    };
    let gen_fg = if can_generate { Color32::from_rgb(0x0E, 0x16, 0x18) } else { Color32::from_rgb(0x16, 0x24, 0x26) };
    ui.painter().rect_filled(gen_r, CornerRadius::same(4), gen_bg);
    let spc = Pos2::new((gen_r.min.x + 19.0).round(), gen_r.center().y.round());
    let sp_pts = vec![
        Pos2::new(spc.x, spc.y - 5.2),
        Pos2::new(spc.x + 1.5, spc.y - 1.5),
        Pos2::new(spc.x + 5.2, spc.y),
        Pos2::new(spc.x + 1.5, spc.y + 1.5),
        Pos2::new(spc.x, spc.y + 5.2),
        Pos2::new(spc.x - 1.5, spc.y + 1.5),
        Pos2::new(spc.x - 5.2, spc.y),
        Pos2::new(spc.x - 1.5, spc.y - 1.5),
    ];
    ui.painter().add(Shape::convex_polygon(sp_pts, gen_fg, Stroke::NONE));
    cleartype_text.paint_left_center_w(ui, Pos2::new((spc.x + 10.0).round(), spc.center_y(gen_r)), "Generate", 11.5, CtWeight::SemiBold, gen_fg, gen_bg);

    // Floating `✦ 2440` badge overlapping top-right of Generate button.
    let badge_w = 48.0;
    let badge_r = Rect::from_min_size(Pos2::new(gen_r.max.x - badge_w, gen_r.min.y - 7.0), Vec2::new(badge_w, 14.0));
    let badge_bg = Color32::from_rgb(0x36, 0x3D, 0x40);
    ui.painter().rect_filled(badge_r, CornerRadius::same(4), badge_bg);
    let bsc = Pos2::new(badge_r.min.x + 8.0, badge_r.center().y);
    let bsp = vec![
        Pos2::new(bsc.x, bsc.y - 3.6),
        Pos2::new(bsc.x + 1.1, bsc.y - 1.1),
        Pos2::new(bsc.x + 3.6, bsc.y),
        Pos2::new(bsc.x + 1.1, bsc.y + 1.1),
        Pos2::new(bsc.x, bsc.y + 3.6),
        Pos2::new(bsc.x - 1.1, bsc.y + 1.1),
        Pos2::new(bsc.x - 3.6, bsc.y),
        Pos2::new(bsc.x - 1.1, bsc.y - 1.1),
    ];
    ui.painter().add(Shape::convex_polygon(bsp, rgb(EditorPalette::BRAND_CYAN), Stroke::NONE));
    cleartype_text.paint_left_center_w(ui, Pos2::new(badge_r.min.x + 15.0, badge_r.center().y.round()), "2440", 9.0, CtWeight::Medium, Color32::from_rgb(0xE8, 0xEC, 0xEE), badge_bg);

    if gen_resp.clicked() && can_generate {
        ui_state.show_toast(format!("Generating {} video ({:.0}s, {})...", AI_VIDEO_MODELS[model_idx].name, dur_secs, VIDEO_RES_OPTIONS[res_idx]), now);
    }

    // 6. Floating Video Model picker popup (8 models).
    if model_open && model_card_rect.is_positive() {
        let pop_w = model_card_rect.width().max(290.0);
        let pop_h = 330.0;
        let pop_pos = Pos2::new(model_card_rect.min.x, model_card_rect.max.y + 4.0);
        let pop_rect = Rect::from_min_size(pop_pos, Vec2::new(pop_w, pop_h));
        let pop_bg = Color32::from_rgb(0x28, 0x28, 0x2B);
        let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));

        if ui.input(|i| i.pointer.any_pressed()) {
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                if !pop_rect.contains(pos) && !model_card_rect.contains(pos) {
                    close = true;
                }
            }
        }

        egui::Area::new(egui::Id::NULL.with("ed_gen_vid_model_popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(pop_pos)
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(pop_w, pop_h), Sense::click());
                ui.painter().add(
                    egui::Shadow {
                        offset: [0, 6],
                        blur: 18,
                        spread: 0,
                        color: Color32::from_rgba_unmultiplied(0, 0, 0, 150),
                    }
                    .as_shape(rect, CornerRadius::same(8)),
                );
                ui.painter().rect_filled(rect, CornerRadius::same(8), pop_bg);
                ui.painter().rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x42)), StrokeKind::Inside);

                let row_h = 68.0;
                let list_h = (AI_VIDEO_MODELS.len() as f32) * row_h + 12.0;
                let mut m_scroll = ui.ctx().data(|d| d.get_temp::<f32>(model_scroll_id)).unwrap_or(0.0);
                let m_max = (list_h - (pop_h - 12.0)).max(0.0);
                if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| rect.contains(p))) {
                    let dy = ui.input(|i| i.smooth_scroll_delta.y);
                    if dy.abs() > 0.1 {
                        m_scroll = (m_scroll - dy).clamp(0.0, m_max);
                    }
                } else {
                    m_scroll = m_scroll.clamp(0.0, m_max);
                }
                ui.ctx().data_mut(|d| d.insert_temp(model_scroll_id, m_scroll));

                let inner_pop = rect.shrink(6.0);
                ui.scope_builder(egui::UiBuilder::new().max_rect(inner_pop), |ui| {
                    ui.set_clip_rect(inner_pop);
                    let mut ry = (inner_pop.min.y + 4.0 - m_scroll).round();
                    for (idx, m) in AI_VIDEO_MODELS.iter().enumerate() {
                        let rr = Rect::from_min_size(Pos2::new(inner_pop.min.x, ry), Vec2::new(inner_pop.width(), row_h));
                        let rhit = rr.intersect(inner_pop);
                        let is_hov = if m.enabled && rhit.is_positive() {
                            let r = ui.interact(rhit, egui::Id::NULL.with(("ed_gen_vm_opt", idx)), Sense::click());
                            if r.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            if r.clicked() {
                                model_idx = idx;
                                ui.ctx().data_mut(|d| d.insert_temp(model_idx_id, model_idx));
                                close = true;
                            }
                            r.hovered()
                        } else {
                            false
                        };
                        let rbg = if is_hov {
                            ui.painter().rect_filled(rr, CornerRadius::same(6), Color32::from_rgb(0x36, 0x36, 0x3B));
                            Color32::from_rgb(0x36, 0x36, 0x3B)
                        } else {
                            pop_bg
                        };
                        if idx == model_idx {
                            let c = Pos2::new(rr.min.x + 12.0, rr.center().y.round());
                            let cst = Stroke::new(1.5, rgb(EditorPalette::BRAND_CYAN));
                            ui.painter().line_segment([Pos2::new(c.x - 3.0, c.y), Pos2::new(c.x - 0.5, c.y + 2.5)], cst);
                            ui.painter().line_segment([Pos2::new(c.x - 0.5, c.y + 2.5), Pos2::new(c.x + 4.0, c.y - 2.5)], cst);
                        }
                        let ib = Rect::from_min_size(Pos2::new(rr.min.x + 26.0, rr.min.y + 12.0), Vec2::splat(40.0));
                        paint_model_icon_box(ui.painter(), ib, m.brand);
                        let mx = ib.max.x + 12.0;
                        let ty = (rr.min.y + 16.0).round();
                        let title_fg = if m.enabled { Color32::from_rgb(0xEB, 0xEB, 0xF0) } else { Color32::from_rgb(0x6C, 0x6C, 0x72) };
                        let desc_fg = if m.enabled { Color32::from_rgb(0x90, 0x90, 0x98) } else { Color32::from_rgb(0x5A, 0x5A, 0x60) };
                        let mw = cleartype_text.measure_width(ui, m.name, 12.0, CtWeight::Medium, title_fg, rbg);
                        cleartype_text.paint_left_center_w(ui, Pos2::new(mx, ty), m.name, 12.0, CtWeight::Medium, title_fg, rbg);
                        if m.is_pro {
                            ui.painter().image(
                                editor_icons.proj_vip_diamond.id(),
                                Rect::from_min_size(Pos2::new((mx + mw + 6.0).round(), (ty - 6.5).round()), Vec2::splat(13.0)),
                                uv,
                                Color32::WHITE,
                            );
                        }
                        let dw = (rr.max.x - 10.0 - mx).max(60.0);
                        let (d1, d2) = wrap_two_lines(ui, m.desc, 11.0, dw, cleartype_text, desc_fg, rbg);
                        cleartype_text.paint_left_center_w(ui, Pos2::new(mx, (rr.min.y + 34.0).round()), &d1, 11.0, CtWeight::Regular, desc_fg, rbg);
                        if let Some(line2) = d2 {
                            cleartype_text.paint_left_center_w(ui, Pos2::new(mx, (rr.min.y + 49.0).round()), &line2, 11.0, CtWeight::Regular, desc_fg, rbg);
                        }
                        ry += row_h;
                    }
                });
            });

        if close {
            ui.ctx().data_mut(|d| d.insert_temp(model_open_id, false));
        }
    }

    // 7. Floating Video Settings popup (`Duration`, `Resolution`, `Aspect ratio`, `Number of generations`).
    if settings_open && settings_pill_rect.is_positive() {
        let pop_w = (right_x - left_x).max(296.0);
        let pop_h = 274.0;
        let pop_pos = Pos2::new((right_x - pop_w).min(left_x), settings_pill_rect.max.y + 4.0);
        let pop_rect = Rect::from_min_size(pop_pos, Vec2::new(pop_w, pop_h));
        let pop_bg = Color32::from_rgb(0x28, 0x28, 0x2B);
        let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));

        if ui.input(|i| i.pointer.any_pressed()) {
            if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                if !pop_rect.contains(pos) && !settings_pill_rect.contains(pos) {
                    close = true;
                }
            }
        }

        egui::Area::new(egui::Id::NULL.with("ed_gen_vid_settings_popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(pop_pos)
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(pop_w, pop_h), Sense::click());
                ui.painter().add(
                    egui::Shadow {
                        offset: [0, 6],
                        blur: 18,
                        spread: 0,
                        color: Color32::from_rgba_unmultiplied(0, 0, 0, 150),
                    }
                    .as_shape(rect, CornerRadius::same(8)),
                );
                ui.painter().rect_filled(rect, CornerRadius::same(8), pop_bg);
                ui.painter().rect_stroke(rect, CornerRadius::same(8), Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x42)), StrokeKind::Inside);

                let pl = rect.min.x + 14.0;
                let pr = rect.max.x - 14.0;
                let pw = (pr - pl).max(120.0);
                let mut py = rect.min.y + 14.0;
                let lbl_fg = Color32::from_rgb(0x8C, 0x8C, 0x94);
                let bar_bg = Color32::from_rgb(0x21, 0x21, 0x24);

                // (a) `Duration 10s ◆` + slider 0s..30s.
                let dlbl = format!("Duration  {:.0}s", dur_secs);
                let dw = cleartype_text.measure_width(ui, &dlbl, 11.0, CtWeight::Regular, lbl_fg, pop_bg);
                cleartype_text.paint_left_center_w(ui, Pos2::new(pl, (py + 6.0).round()), &dlbl, 11.0, CtWeight::Regular, lbl_fg, pop_bg);
                ui.painter().image(
                    editor_icons.proj_vip_diamond.id(),
                    Rect::from_min_size(Pos2::new((pl + dw + 6.0).round(), py), Vec2::splat(13.0)),
                    uv,
                    Color32::WHITE,
                );
                let sy = py + 28.0;
                let tmin = pl + 3.0;
                let tmax = pr - 3.0;
                let sl_hit = Rect::from_min_max(Pos2::new(tmin - 4.0, sy - 9.0), Pos2::new(tmax + 4.0, sy + 9.0));
                let s_resp = ui.interact(sl_hit, egui::Id::NULL.with("ed_gen_vid_dur_sl"), Sense::click_and_drag());
                if s_resp.hovered() || s_resp.dragged() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if let Some(pos) = s_resp.interact_pointer_pos().filter(|_| s_resp.clicked() || s_resp.dragged()) {
                    let t = ((pos.x - tmin) / (tmax - tmin)).clamp(0.0, 1.0);
                    dur_secs = (t * 30.0).round();
                    ui.ctx().data_mut(|d| d.insert_temp(dur_id, dur_secs));
                }
                let dt = (dur_secs / 30.0).clamp(0.0, 1.0);
                let kx = tmin + dt * (tmax - tmin);
                ui.painter().hline(tmin..=tmax, sy, Stroke::new(2.0, Color32::from_rgb(0x46, 0x46, 0x4A)));
                if kx > tmin + 0.5 {
                    ui.painter().hline(tmin..=kx, sy, Stroke::new(2.2, Color32::from_rgb(0xE6, 0xE6, 0xE8)));
                }
                ui.painter().rect_filled(Rect::from_center_size(Pos2::new(kx, sy), Vec2::new(7.0, 13.0)), CornerRadius::same(3), Color32::from_rgb(0xF4, 0xF4, 0xF8));
                for (ti, tl) in [(0.0_f32, "0s"), (1.0 / 3.0, "10s"), (2.0 / 3.0, "20s"), (1.0, "30s")] {
                    let lx = (tmin + ti * (tmax - tmin)).round();
                    if ti == 0.0 {
                        cleartype_text.paint_left_center_w(ui, Pos2::new(tmin, sy + 14.0), tl, 10.0, CtWeight::Regular, lbl_fg, pop_bg);
                    } else if ti > 0.99 {
                        let tw = cleartype_text.measure_width(ui, tl, 10.0, CtWeight::Regular, lbl_fg, pop_bg);
                        cleartype_text.paint_left_center_w(ui, Pos2::new(tmax - tw, sy + 14.0), tl, 10.0, CtWeight::Regular, lbl_fg, pop_bg);
                    } else {
                        cleartype_text.paint_center_w(ui, Pos2::new(lx, sy + 14.0), tl, 10.0, CtWeight::Regular, lbl_fg, pop_bg);
                    }
                }
                py += 58.0;

                // (b) `Resolution`: `480p | 720p ◆ | 1080p (2 uses) | 4k ◆`
                cleartype_text.paint_left_center_w(ui, Pos2::new(pl, py + 6.0), "Resolution", 11.0, CtWeight::Regular, lbl_fg, pop_bg);
                let res_bar = Rect::from_min_size(Pos2::new(pl, py + 18.0), Vec2::new(pw, 28.0));
                ui.painter().rect_filled(res_bar, CornerRadius::same(6), bar_bg);
                let rw_step = res_bar.width() / 4.0;
                for (ri, &rlbl) in VIDEO_RES_OPTIONS.iter().enumerate() {
                    let cell = Rect::from_min_size(Pos2::new(res_bar.min.x + ri as f32 * rw_step, res_bar.min.y), Vec2::new(rw_step, res_bar.height())).shrink(2.0);
                    let rr = ui.interact(cell, egui::Id::NULL.with(("ed_gen_v_res", ri)), Sense::click());
                    if rr.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if rr.clicked() {
                        res_idx = ri;
                        ui.ctx().data_mut(|d| d.insert_temp(res_idx_id, res_idx));
                    }
                    let on = res_idx == ri;
                    let cbg = if on {
                        let f = Color32::from_rgb(0x46, 0x46, 0x4C);
                        ui.painter().rect_filled(cell, CornerRadius::same(4), f);
                        f
                    } else {
                        bar_bg
                    };
                    let fg = if on { Color32::from_rgb(0xF0, 0xF0, 0xF4) } else { Color32::from_rgb(0xA4, 0xA4, 0xAC) };
                    cleartype_text.paint_center_w(ui, Pos2::new((cell.center().x - if matches!(ri, 1 | 3) { 6.0 } else { 0.0 }).round(), cell.center().y.round()), rlbl, 10.5, CtWeight::Regular, fg, cbg);
                    if ri == 1 || ri == 3 {
                        ui.painter().image(
                            editor_icons.proj_vip_diamond.id(),
                            Rect::from_min_size(Pos2::new((cell.max.x - 16.0).round(), (cell.min.y + 4.0).round()), Vec2::splat(11.0)),
                            uv,
                            Color32::WHITE,
                        );
                    } else if ri == 2 {
                        let ub = Rect::from_min_size(Pos2::new(cell.max.x - 36.0, res_bar.min.y - 6.0), Vec2::new(36.0, 12.0));
                        let u_bg = Color32::from_rgb(0x87, 0x7B, 0xF4);
                        ui.painter().rect_filled(ub, CornerRadius::same(4), u_bg);
                        cleartype_text.paint_center_w(ui, ub.center().round(), "2 uses", 8.0, CtWeight::SemiBold, Color32::WHITE, u_bg);
                    }
                }
                py += 60.0;

                // (c) `Aspect ratio`: `Fit | 9:16 | 1:1 | 3:4 | 16:9 | 4:3 | 21:9`
                cleartype_text.paint_left_center_w(ui, Pos2::new(pl, py + 6.0), "Aspect ratio", 11.0, CtWeight::Regular, lbl_fg, pop_bg);
                let ar_bar = Rect::from_min_size(Pos2::new(pl, py + 18.0), Vec2::new(pw, 52.0));
                ui.painter().rect_filled(ar_bar, CornerRadius::same(6), bar_bg);
                let a_step = ar_bar.width() / VIDEO_ASPECT_RATIOS.len() as f32;
                for (ai, &(albl, aw, ah)) in VIDEO_ASPECT_RATIOS.iter().enumerate() {
                    let cell = Rect::from_min_size(Pos2::new(ar_bar.min.x + ai as f32 * a_step, ar_bar.min.y), Vec2::new(a_step, ar_bar.height())).shrink(2.0);
                    let ar = ui.interact(cell, egui::Id::NULL.with(("ed_gen_v_ar", ai)), Sense::click());
                    if ar.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if ar.clicked() {
                        ratio_idx = ai;
                        ui.ctx().data_mut(|d| d.insert_temp(ratio_idx_id, ratio_idx));
                    }
                    let on = ratio_idx == ai;
                    let cbg = if on {
                        let f = Color32::from_rgb(0x46, 0x46, 0x4C);
                        ui.painter().rect_filled(cell, CornerRadius::same(5), f);
                        f
                    } else {
                        bar_bg
                    };
                    let fg = if on { Color32::from_rgb(0xF4, 0xF4, 0xF8) } else { Color32::from_rgb(0xB8, 0xB8, 0xC0) };
                    let ic = Pos2::new(cell.center().x.round(), (cell.min.y + 17.0).round());
                    if ai == 0 {
                        // `Fit` 4 corner-bracket frame icon.
                        let fst = Stroke::new(1.3, fg);
                        for (dx, dy) in [(-5.0_f32, -5.0_f32), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0)] {
                            let sx = -dx.signum() * 3.0;
                            let sy = -dy.signum() * 3.0;
                            ui.painter().line_segment([Pos2::new(ic.x + dx, ic.y + dy), Pos2::new(ic.x + dx + sx, ic.y + dy)], fst);
                            ui.painter().line_segment([Pos2::new(ic.x + dx, ic.y + dy), Pos2::new(ic.x + dx, ic.y + dy + sy)], fst);
                        }
                    } else {
                        ui.painter().rect_stroke(Rect::from_center_size(ic, Vec2::new(aw, ah)), CornerRadius::same(1), Stroke::new(if on { 1.6 } else { 1.3 }, fg), StrokeKind::Inside);
                    }
                    cleartype_text.paint_center_w(ui, Pos2::new(cell.center().x.round(), (cell.max.y - 12.0).round()), albl, 10.0, CtWeight::Regular, fg, cbg);
                }
                py += 82.0;

                // (d) `Number of generations`: `1 | 2 ◆ | 3 ◆ | 4 ◆`
                cleartype_text.paint_left_center_w(ui, Pos2::new(pl, py + 6.0), "Number of generations", 11.0, CtWeight::Regular, lbl_fg, pop_bg);
                let num_bar = Rect::from_min_size(Pos2::new(pl, py + 18.0), Vec2::new(pw, 28.0));
                ui.painter().rect_filled(num_bar, CornerRadius::same(6), bar_bg);
                let n_step = num_bar.width() / 4.0;
                for (ni, nlbl) in ["1", "2", "3", "4"].iter().enumerate() {
                    let cell = Rect::from_min_size(Pos2::new(num_bar.min.x + ni as f32 * n_step, num_bar.min.y), Vec2::new(n_step, num_bar.height())).shrink(2.0);
                    let nr = ui.interact(cell, egui::Id::NULL.with(("ed_gen_v_cnt", ni)), Sense::click());
                    if nr.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if nr.clicked() {
                        gen_cnt = ni;
                        ui.ctx().data_mut(|d| d.insert_temp(gen_cnt_id, gen_cnt));
                    }
                    let on = gen_cnt == ni;
                    let cbg = if on {
                        let f = Color32::from_rgb(0x46, 0x46, 0x4C);
                        ui.painter().rect_filled(cell, CornerRadius::same(4), f);
                        f
                    } else {
                        bar_bg
                    };
                    let fg = if on { Color32::from_rgb(0xF0, 0xF0, 0xF4) } else { Color32::from_rgb(0xA4, 0xA4, 0xAC) };
                    cleartype_text.paint_center_w(ui, Pos2::new((cell.center().x - if ni > 0 { 6.0 } else { 0.0 }).round(), cell.center().y.round()), nlbl, 11.0, CtWeight::Regular, fg, cbg);
                    if ni > 0 {
                        ui.painter().image(
                            editor_icons.proj_vip_diamond.id(),
                            Rect::from_min_size(Pos2::new((cell.center().x + 4.0).round(), (cell.min.y + 4.0).round()), Vec2::splat(11.0)),
                            uv,
                            Color32::WHITE,
                        );
                    }
                }
            });

        if close {
            ui.ctx().data_mut(|d| d.insert_temp(settings_open_id, false));
        }
    }
}

/// Renders `Media > Generate > AI dialogue scene` (`Talk or sing | React`,
/// `Upload character photo`, `Enter dialogue *` + `Loading...` + `Or add audio`,
/// `Describe scene` + pencil icon, and `Estimated ... ✦ 0 11 | Credits left 500 > | ✦ Generate` footer).
#[allow(clippy::too_many_arguments)]
pub(super) fn render_ai_dialogue_scene_panel(
    ui: &mut egui::Ui,
    content_rect: Rect,
    _state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    uv: Rect,
    now: f64,
) {
    let mode_id = egui::Id::NULL.with("ed_gen_dlg_mode");
    let dialogue_id = egui::Id::NULL.with("ed_gen_dlg_text");
    let scene_open_id = egui::Id::NULL.with("ed_gen_dlg_scene_open");
    let scene_text_id = egui::Id::NULL.with("ed_gen_dlg_scene_text");
    let react_idx_id = egui::Id::NULL.with("ed_gen_dlg_react_idx");
    let react_dur_id = egui::Id::NULL.with("ed_gen_dlg_react_dur");
    let react_custom_id = egui::Id::NULL.with("ed_gen_dlg_react_custom");
    let scroll_id = egui::Id::NULL.with("ed_gen_dlg_scroll");
    let photo_tex_id = egui::Id::NULL.with("ed_gen_dlg_photo_tex");
    let photo_slot_id = egui::Id::NULL.with("ed_gen_dlg_photo_slot");

    type PendingImgSlot = std::sync::Arc<std::sync::Mutex<Option<egui::ColorImage>>>;
    let photo_slot: PendingImgSlot = ui
        .ctx()
        .data(|d| d.get_temp::<PendingImgSlot>(photo_slot_id))
        .unwrap_or_else(|| {
            let arc = std::sync::Arc::new(std::sync::Mutex::new(None));
            ui.ctx().data_mut(|d| d.insert_temp(photo_slot_id, arc.clone()));
            arc
        });
    if let Ok(mut guard) = photo_slot.try_lock() {
        if let Some(img) = guard.take() {
            let tex = ui.ctx().load_texture(
                "ed_gen_dlg_photo_preview",
                img,
                egui::TextureOptions::LINEAR,
            );
            ui.ctx().data_mut(|d| d.insert_temp(photo_tex_id, tex));
        }
    }

    let mut mode = ui.ctx().data(|d| d.get_temp::<usize>(mode_id)).unwrap_or(0).min(1);
    let mut dialogue = ui.ctx().data(|d| d.get_temp::<String>(dialogue_id)).unwrap_or_default();
    let mut scene_open = ui.ctx().data(|d| d.get_temp::<bool>(scene_open_id)).unwrap_or(false);
    let mut scene_text = ui.ctx().data(|d| d.get_temp::<String>(scene_text_id)).unwrap_or_default();
    let mut react_idx = ui.ctx().data(|d| d.get_temp::<usize>(react_idx_id)).unwrap_or(1).min(3);
    let mut react_dur = ui.ctx().data(|d| d.get_temp::<usize>(react_dur_id)).unwrap_or(0).min(2);
    let mut react_custom = ui.ctx().data(|d| d.get_temp::<String>(react_custom_id)).unwrap_or_default();
    let mut scroll_y = ui.ctx().data(|d| d.get_temp::<f32>(scroll_id)).unwrap_or(0.0);

    let footer_h = 44.0;
    let body_rect = Rect::from_min_max(
        content_rect.min,
        Pos2::new(content_rect.max.x, (content_rect.max.y - footer_h).max(content_rect.min.y)),
    );
    let footer_rect = Rect::from_min_max(
        Pos2::new((content_rect.min.x + 1.0).min(content_rect.max.x), body_rect.max.y),
        content_rect.max,
    );

    let left_x = (body_rect.min.x + 14.0).round();
    let right_x = (body_rect.max.x - 14.0).round();
    let inner_w = (right_x - left_x).max(160.0);
    let total_h = if mode == 1 {
        let custom_h = if react_idx == 0 { 70.0 } else { 0.0 };
        12.0 + 40.0 + 88.0 + 22.0 + 34.0 + custom_h + 16.0 + 22.0 + 34.0 + 14.0
    } else {
        let scene_box_h = if scene_open { 68.0 } else { 0.0 };
        12.0 + 40.0 + 88.0 + 22.0 + 168.0 + 14.0 + 28.0 + scene_box_h + 12.0
    };
    let max_scroll = (total_h - body_rect.height()).max(0.0);

    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| body_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            scroll_y = (scroll_y - dy).clamp(0.0, max_scroll);
        }
    } else {
        scroll_y = scroll_y.clamp(0.0, max_scroll);
    }
    ui.ctx().data_mut(|d| d.insert_temp(scroll_id, scroll_y));

    ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
        ui.set_clip_rect(body_rect);
        let mut y = (body_rect.min.y + 12.0 - scroll_y).round();

        // 1. Top 2 mode pills: `Talk or sing` | `React`.
        let mut px = left_x;
        let pill_h = 26.0;
        for (mi, &mlbl) in ["Talk or sing", "React"].iter().enumerate() {
            let tw = cleartype_text.measure_width(ui, mlbl, 11.5, CtWeight::Medium, Color32::WHITE, Color32::from_rgb(0x36, 0x36, 0x3A));
            let pw = (tw + 24.0).round();
            let pr = Rect::from_min_size(Pos2::new(px, y), Vec2::new(pw, pill_h));
            let p_hit = pr.intersect(body_rect);
            let hovered = if p_hit.is_positive() {
                let r = ui.interact(p_hit, egui::Id::NULL.with(("ed_gen_dlg_mode", mi)), Sense::click());
                if r.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if r.clicked() {
                    mode = mi;
                    ui.ctx().data_mut(|d| d.insert_temp(mode_id, mode));
                }
                r.hovered()
            } else {
                false
            };
            let on = mode == mi;
            let mbg = if on {
                Color32::from_rgb(0x42, 0x42, 0x47)
            } else if hovered {
                Color32::from_rgb(0x32, 0x32, 0x36)
            } else {
                Color32::from_rgb(0x28, 0x28, 0x2B)
            };
            ui.painter().rect_filled(pr, CornerRadius::same(13), mbg);
            cleartype_text.paint_center_w(
                ui,
                pr.center().round(),
                mlbl,
                11.5,
                if on { CtWeight::Medium } else { CtWeight::Regular },
                if on || hovered { Color32::from_rgb(0xF0, 0xF0, 0xF4) } else { Color32::from_rgb(0x98, 0x98, 0xA0) },
                mbg,
            );
            px += pw + 8.0;
        }
        y += pill_h + 14.0;

        // 2. Dashed upload box: `[photo+] Upload character photo`.
        let up_rect = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(inner_w, 72.0));
        let up_hit = up_rect.intersect(body_rect);
        let up_hov = if up_hit.is_positive() {
            let ur = ui.interact(up_hit, egui::Id::NULL.with("ed_gen_dlg_upload"), Sense::click());
            if ur.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if ur.clicked() {
                let slot = photo_slot.clone();
                let ctx = ui.ctx().clone();
                #[cfg(target_os = "windows")]
                let hwnd = crate::cover_selector::current_active_hwnd_win32();
                std::thread::spawn(move || {
                    #[cfg(target_os = "windows")]
                    let picked = crate::cover_selector::pick_cover_image_vista_win32(hwnd, "");
                    #[cfg(not(target_os = "windows"))]
                    let picked: Option<String> = None;
                    if let Some(path) = picked {
                        if let Some(img) = crate::cover_selector::decode_single_frame_png(
                            std::path::Path::new(&path),
                            0.0,
                            MediaAssetKind::Photo,
                            512,
                        ) {
                            if let Ok(mut g) = slot.lock() {
                                *g = Some(img);
                            }
                            ctx.request_repaint();
                        }
                    }
                });
            }
            ur.hovered()
        } else {
            false
        };
        let up_bg = if up_hov { Color32::from_rgb(0x47, 0x47, 0x4C) } else { Color32::from_rgb(0x3E, 0x3E, 0x42) };
        ui.painter().rect_filled(up_rect, CornerRadius::same(8), up_bg);
        super::paint_dashed_rounded_rect(
            ui.painter(),
            up_rect.shrink(0.5),
            7.5,
            1.0,
            Color32::from_rgb(0x5A, 0x5A, 0x60),
            3.0,
            3.0,
        );

        if let Some(tex) = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(photo_tex_id)) {
            let [tw, th] = tex.resolution();
            let ar = (tw.max(1) as f32) / (th.max(1) as f32);
            let h = (up_rect.height() - 10.0).max(20.0);
            let fit = Rect::from_center_size(up_rect.center().round(), Vec2::new((h * ar).min(up_rect.width() - 16.0), h));
            ui.painter().image(tex.id(), fit, uv, Color32::WHITE);
        } else {
            let ulbl = "Upload character photo";
            let ufg = Color32::from_rgb(0xDC, 0xDC, 0xE2);
            let uw = cleartype_text.measure_width(ui, ulbl, 12.0, CtWeight::Medium, ufg, up_bg);
            let row_w = 18.0 + 8.0 + uw;
            let row_x = (up_rect.center().x - row_w * 0.5).round();
            let row_cy = up_rect.center().y.round();
            let ir = Rect::from_center_size(Pos2::new(row_x + 9.0, row_cy), Vec2::new(15.0, 12.0));
            let ist = Stroke::new(1.25, Color32::from_rgb(0xC8, 0xC8, 0xD0));
            ui.painter().rect_stroke(ir, CornerRadius::same(2), ist, StrokeKind::Inside);
            ui.painter().circle_filled(Pos2::new(ir.min.x + 4.5, ir.min.y + 4.0), 1.3, Color32::from_rgb(0xC8, 0xC8, 0xD0));
            ui.painter().line_segment([Pos2::new(ir.min.x + 2.5, ir.max.y - 2.0), Pos2::new(ir.min.x + 7.5, ir.center().y + 0.5)], ist);
            ui.painter().line_segment([Pos2::new(ir.min.x + 7.5, ir.center().y + 0.5), Pos2::new(ir.max.x - 3.0, ir.max.y - 2.5)], ist);
            // Tiny `+` at bottom-right of image icon.
            let px0 = ir.max.x + 1.0;
            let py0 = ir.max.y - 1.0;
            ui.painter().line_segment([Pos2::new(px0 - 2.5, py0), Pos2::new(px0 + 2.5, py0)], Stroke::new(1.3, Color32::from_rgb(0xDC, 0xDC, 0xE2)));
            ui.painter().line_segment([Pos2::new(px0, py0 - 2.5), Pos2::new(px0, py0 + 2.5)], Stroke::new(1.3, Color32::from_rgb(0xDC, 0xDC, 0xE2)));
            cleartype_text.paint_left_center_w(ui, Pos2::new(row_x + 26.0, row_cy), ulbl, 12.0, CtWeight::Medium, ufg, up_bg);
        }
        y += 88.0;

        if mode == 1 {
            // --- `AI dialogue scene > React`: `Choose reaction` (`Customize | Happy | Sad | Angry`) + `Duration` (`4s | 8s | 12s`) ---
            let hdr_fg = Color32::from_rgb(0xDC, 0xDC, 0xE2);
            cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, (y + 9.0).round()), "Choose reaction", 11.5, CtWeight::Medium, hdr_fg, panel_bg);
            y += 22.0;

            let reactions = ["Customize", "Happy", "Sad", "Angry"];
            let r_gap = 8.0;
            let weights = [0.28_f32, 0.25, 0.23, 0.24];
            let avail_w = (inner_w - r_gap * 3.0).max(100.0);
            let mut rx = left_x;
            for (ri, &rlbl) in reactions.iter().enumerate() {
                let cw = if ri == 3 { (right_x - rx).max(32.0) } else { (avail_w * weights[ri]).round() };
                let cr = Rect::from_min_size(Pos2::new(rx, y), Vec2::new(cw, 32.0));
                let hit = cr.intersect(body_rect);
                let hov = if hit.is_positive() {
                    let resp = ui.interact(hit, egui::Id::NULL.with(("ed_gen_dlg_react", ri)), Sense::click());
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        react_idx = ri;
                        ui.ctx().data_mut(|d| d.insert_temp(react_idx_id, react_idx));
                    }
                    resp.hovered()
                } else {
                    false
                };
                let cbg = if hov { Color32::from_rgb(0x36, 0x36, 0x3B) } else { Color32::from_rgb(0x2E, 0x2E, 0x32) };
                ui.painter().rect_filled(cr, CornerRadius::same(6), cbg);
                if react_idx == ri {
                    ui.painter().rect_stroke(cr, CornerRadius::same(6), Stroke::new(1.3, rgb(EditorPalette::BRAND_CYAN)), StrokeKind::Inside);
                }
                cleartype_text.paint_center_w(
                    ui,
                    cr.center().round(),
                    rlbl,
                    11.5,
                    CtWeight::Regular,
                    if react_idx == ri || hov { Color32::from_rgb(0xEC, 0xEC, 0xF0) } else { Color32::from_rgb(0xCE, 0xCE, 0xD6) },
                    cbg,
                );
                rx += cw + r_gap;
            }
            y += 34.0;

            if react_idx == 0 {
                y += 8.0;
                let cust_bg = Color32::from_rgb(0x23, 0x23, 0x26);
                let cust_r = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(inner_w, 56.0));
                ui.painter().rect_filled(cust_r, CornerRadius::same(6), cust_bg);
                let c_edit = cust_r.shrink(8.0);
                if c_edit.intersect(body_rect).is_positive() {
                    ui.scope_builder(egui::UiBuilder::new().max_rect(c_edit), |ui| {
                        ui.visuals_mut().extreme_bg_color = cust_bg;
                        ui.visuals_mut().override_text_color = Some(Color32::from_rgb(0xE2, 0xE2, 0xE8));
                        let resp = ui.add_sized(
                            c_edit.size(),
                            egui::TextEdit::multiline(&mut react_custom)
                                .frame(egui::Frame::NONE)
                                .hint_text(egui::RichText::new("Describe custom facial expression or reaction").size(11.0).color(Color32::from_rgb(0x6E, 0x6E, 0x74))),
                        );
                        if resp.changed() {
                            ui.ctx().data_mut(|d| d.insert_temp(react_custom_id, react_custom.clone()));
                        }
                    });
                }
                y += 62.0;
            }
            y += 16.0;

            cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, (y + 9.0).round()), "Duration", 11.5, CtWeight::Medium, hdr_fg, panel_bg);
            y += 22.0;

            let d_gap = 8.0;
            let d_w = ((inner_w - d_gap * 2.0) / 3.0).round();
            for (di, &dlbl) in ["4s", "8s", "12s"].iter().enumerate() {
                let dx = left_x + di as f32 * (d_w + d_gap);
                let cw = if di == 2 { (right_x - dx).max(32.0) } else { d_w };
                let dr = Rect::from_min_size(Pos2::new(dx, y), Vec2::new(cw, 32.0));
                let hit = dr.intersect(body_rect);
                let hov = if hit.is_positive() {
                    let resp = ui.interact(hit, egui::Id::NULL.with(("ed_gen_dlg_rdur", di)), Sense::click());
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        react_dur = di;
                        ui.ctx().data_mut(|d| d.insert_temp(react_dur_id, react_dur));
                    }
                    resp.hovered()
                } else {
                    false
                };
                let cbg = if hov { Color32::from_rgb(0x36, 0x36, 0x3B) } else { Color32::from_rgb(0x2E, 0x2E, 0x32) };
                ui.painter().rect_filled(dr, CornerRadius::same(6), cbg);
                if react_dur == di {
                    ui.painter().rect_stroke(dr, CornerRadius::same(6), Stroke::new(1.3, rgb(EditorPalette::BRAND_CYAN)), StrokeKind::Inside);
                }
                cleartype_text.paint_center_w(
                    ui,
                    dr.center().round(),
                    dlbl,
                    11.5,
                    CtWeight::Regular,
                    if react_dur == di || hov { Color32::from_rgb(0xEC, 0xEC, 0xF0) } else { Color32::from_rgb(0xCE, 0xCE, 0xD6) },
                    cbg,
                );
            }
        } else {
            // 3. `Talk or sing`: `Enter dialogue *` label + card + `Describe scene`.
            let hdr_fg = Color32::from_rgb(0xDC, 0xDC, 0xE2);
            let dl_cy = (y + 9.0).round();
            let dl_w = cleartype_text.measure_width(ui, "Enter dialogue", 11.5, CtWeight::Medium, hdr_fg, panel_bg);
            cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, dl_cy), "Enter dialogue", 11.5, CtWeight::Medium, hdr_fg, panel_bg);
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((left_x + dl_w + 4.0).round(), dl_cy),
                "*",
                12.0,
                CtWeight::SemiBold,
                Color32::from_rgb(0xF0, 0x4D, 0x4F),
                panel_bg,
            );
            y += 22.0;

            let card_r = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(inner_w, 168.0));
            let card_bg = Color32::from_rgb(0x23, 0x23, 0x26);
            ui.painter().rect_filled(card_r, CornerRadius::same(8), card_bg);

            let edit_r = Rect::from_min_max(
                Pos2::new(card_r.min.x + 12.0, card_r.min.y + 12.0),
                Pos2::new(card_r.max.x - 12.0, card_r.max.y - 84.0),
            );
            if edit_r.intersect(body_rect).is_positive() {
                ui.scope_builder(egui::UiBuilder::new().max_rect(edit_r), |ui| {
                    ui.visuals_mut().extreme_bg_color = card_bg;
                    ui.visuals_mut().widgets.inactive.bg_fill = card_bg;
                    ui.visuals_mut().widgets.hovered.bg_fill = card_bg;
                    ui.visuals_mut().widgets.active.bg_fill = card_bg;
                    ui.visuals_mut().override_text_color = Some(Color32::from_rgb(0xE2, 0xE2, 0xE8));
                    let resp = ui.add_sized(
                        edit_r.size(),
                        egui::TextEdit::multiline(&mut dialogue)
                            .frame(egui::Frame::NONE)
                            .hint_text(
                                egui::RichText::new("Enter what you want your character to say")
                                    .size(11.5)
                                    .color(Color32::from_rgb(0x6E, 0x6E, 0x74)),
                            ),
                    );
                    if resp.changed() {
                        ui.ctx().data_mut(|d| d.insert_temp(dialogue_id, dialogue.clone()));
                    }
                });
            }

            // `[O Loading...]` pill button inside dialogue card.
            let load_r = Rect::from_min_size(Pos2::new(card_r.min.x + 12.0, card_r.max.y - 78.0), Vec2::new(98.0, 30.0));
            let load_bg = Color32::from_rgb(0x31, 0x31, 0x36);
            ui.painter().rect_filled(load_r, CornerRadius::same(6), load_bg);
            let sc = Pos2::new(load_r.min.x + 18.0, load_r.center().y);
            let sr = 5.5_f32;
            let mut arc_pts = Vec::with_capacity(14);
            for i in 0..=12 {
                let a = -0.35 + (i as f32 / 12.0) * 4.7;
                arc_pts.push(Pos2::new(sc.x + a.cos() * sr, sc.y + a.sin() * sr));
            }
            ui.painter().add(Shape::line(arc_pts, Stroke::new(1.4, Color32::from_rgb(0xDC, 0xDC, 0xE2))));
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(load_r.min.x + 30.0, load_r.center().y.round()),
                "Loading...",
                11.0,
                CtWeight::Regular,
                Color32::from_rgb(0x88, 0x88, 0x90),
                load_bg,
            );

            // Full-width `Or add audio` button at bottom of dialogue card.
            let aud_r = Rect::from_min_size(Pos2::new(card_r.min.x + 12.0, card_r.max.y - 42.0), Vec2::new((card_r.width() - 24.0).max(60.0), 30.0));
            let aud_hit = aud_r.intersect(body_rect);
            let aud_hov = if aud_hit.is_positive() {
                let ar = ui.interact(aud_hit, egui::Id::NULL.with("ed_gen_dlg_or_audio"), Sense::click());
                if ar.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if ar.clicked() {
                    ui_state.show_toast("Select an audio track or file for character dialogue", now);
                }
                ar.hovered()
            } else {
                false
            };
            let aud_bg = if aud_hov { Color32::from_rgb(0x42, 0x42, 0x47) } else { Color32::from_rgb(0x36, 0x36, 0x3A) };
            ui.painter().rect_filled(aud_r, CornerRadius::same(6), aud_bg);
            cleartype_text.paint_center_w(ui, aud_r.center().round(), "Or add audio", 11.5, CtWeight::Medium, Color32::from_rgb(0xEC, 0xEC, 0xF0), aud_bg);
            y += 182.0;

            // 4. `Describe scene` + right pencil edit icon.
            let ds_cy = (y + 12.0).round();
            cleartype_text.paint_left_center_w(ui, Pos2::new(left_x, ds_cy), "Describe scene", 11.5, CtWeight::Medium, hdr_fg, panel_bg);
            let pen_r = Rect::from_center_size(Pos2::new((right_x - 10.0).round(), ds_cy), Vec2::splat(20.0));
            if pen_r.intersect(body_rect).is_positive() {
                let pr = ui.interact(pen_r.intersect(body_rect), egui::Id::NULL.with("ed_gen_dlg_scene_pen"), Sense::click());
                if pr.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if pr.clicked() {
                    scene_open = !scene_open;
                    ui.ctx().data_mut(|d| d.insert_temp(scene_open_id, scene_open));
                }
            }
            let pc = pen_r.center();
            let pst = Stroke::new(1.2, Color32::from_rgb(0xC8, 0xC8, 0xD0));
            ui.painter().line_segment([Pos2::new(pc.x - 4.5, pc.y + 4.5), Pos2::new(pc.x + 3.0, pc.y - 3.0)], pst);
            ui.painter().line_segment([Pos2::new(pc.x - 2.0, pc.y + 4.5), Pos2::new(pc.x + 5.0, pc.y - 2.5)], pst);
            ui.painter().line_segment([Pos2::new(pc.x + 3.0, pc.y - 3.0), Pos2::new(pc.x + 5.0, pc.y - 1.0)], pst);
            ui.painter().line_segment([Pos2::new(pc.x - 5.0, pc.y + 5.0), Pos2::new(pc.x - 2.0, pc.y + 4.5)], pst);
            y += 28.0;

            if scene_open {
                let sc_r = Rect::from_min_size(Pos2::new(left_x, y), Vec2::new(inner_w, 60.0));
                ui.painter().rect_filled(sc_r, CornerRadius::same(6), card_bg);
                let s_edit = sc_r.shrink(8.0);
                if s_edit.intersect(body_rect).is_positive() {
                    ui.scope_builder(egui::UiBuilder::new().max_rect(s_edit), |ui| {
                        ui.visuals_mut().extreme_bg_color = card_bg;
                        ui.visuals_mut().override_text_color = Some(Color32::from_rgb(0xE2, 0xE2, 0xE8));
                        let resp = ui.add_sized(
                            s_edit.size(),
                            egui::TextEdit::multiline(&mut scene_text)
                                .frame(egui::Frame::NONE)
                                .hint_text(egui::RichText::new("Describe camera movement and setting").size(11.0).color(Color32::from_rgb(0x6E, 0x6E, 0x74))),
                        );
                        if resp.changed() {
                            ui.ctx().data_mut(|d| d.insert_temp(scene_text_id, scene_text.clone()));
                        }
                    });
                }
            }
        }

        if max_scroll > 0.5 {
            let track_h = (body_rect.height() - 12.0).max(24.0);
            let ratio = (body_rect.height() / total_h).clamp(0.18, 0.88);
            let thumb_h = (track_h * ratio).max(26.0);
            let t = (scroll_y / max_scroll).clamp(0.0, 1.0);
            let ty = (body_rect.min.y + 6.0 + t * (track_h - thumb_h)).round();
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(body_rect.max.x - 6.0, ty), Vec2::new(4.0, thumb_h)),
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 82),
            );
        }
    });

    // 5. Fixed bottom footer: `Estimated ... ✦ 0 11  Credits left 500 >  [✦ Generate]` (`rightBottomRadius: 8`).
    ui.painter().rect_filled(
        footer_rect,
        super::panel_footer_corner_radius(false, true),
        panel_bg,
    );
    let fy = footer_rect.center().y.round();
    let gen_w = 96.0;
    let gen_h = 28.0;
    let gen_r = Rect::from_min_size(
        Pos2::new((footer_rect.max.x - 14.0 - gen_w).round(), (fy - gen_h * 0.5).round()),
        Vec2::new(gen_w, gen_h),
    );
    let has_photo = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(photo_tex_id)).is_some();
    let can_gen = if mode == 1 {
        has_photo && (react_idx != 0 || !react_custom.trim().is_empty())
    } else {
        has_photo && !dialogue.trim().is_empty()
    };
    let gen_resp = ui.interact(gen_r, egui::Id::NULL.with("ed_gen_dlg_cta"), Sense::click());
    if can_gen && gen_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let gen_bg = if can_gen {
        if gen_resp.hovered() { rgb(EditorPalette::BRAND_CYAN_HOVER) } else { rgb(EditorPalette::BRAND_CYAN) }
    } else {
        Color32::from_rgb(0x2D, 0x7A, 0x82)
    };
    let gen_fg = Color32::from_rgb(0x0E, 0x16, 0x18);
    ui.painter().rect_filled(gen_r, CornerRadius::same(4), gen_bg);
    let spc = Pos2::new((gen_r.min.x + 18.0).round(), fy);
    let sp_pts = vec![
        Pos2::new(spc.x, spc.y - 5.2),
        Pos2::new(spc.x + 1.5, spc.y - 1.5),
        Pos2::new(spc.x + 5.2, spc.y),
        Pos2::new(spc.x + 1.5, spc.y + 1.5),
        Pos2::new(spc.x, spc.y + 5.2),
        Pos2::new(spc.x - 1.5, spc.y + 1.5),
        Pos2::new(spc.x - 5.2, spc.y),
        Pos2::new(spc.x - 1.5, spc.y - 1.5),
    ];
    ui.painter().add(Shape::convex_polygon(sp_pts, gen_fg, Stroke::NONE));
    cleartype_text.paint_left_center_w(ui, Pos2::new((spc.x + 10.0).round(), fy), "Generate", 11.5, CtWeight::SemiBold, gen_fg, gen_bg);
    if gen_resp.clicked() {
        if can_gen {
            ui_state.show_toast("Generating AI dialogue scene...", now);
        } else {
            ui_state.show_toast("Upload a character photo and enter dialogue first", now);
        }
    }

    // Left credits telemetry (`Estimated ... ✦ 0 [11]  Credits left 500 >`).
    let mut cx = left_x;
    let est_lbl = "Estimated ...";
    let est_w = cleartype_text.measure_width(ui, est_lbl, 10.5, CtWeight::Regular, Color32::from_rgb(0xC0, 0xC0, 0xC8), panel_bg);
    cleartype_text.paint_left_center_w(ui, Pos2::new(cx, fy), est_lbl, 10.5, CtWeight::Regular, Color32::from_rgb(0xC0, 0xC0, 0xC8), panel_bg);
    cx += est_w + 8.0;
    let esc = Pos2::new(cx + 4.0, fy);
    let esp = vec![
        Pos2::new(esc.x, esc.y - 4.0),
        Pos2::new(esc.x + 1.2, esc.y - 1.2),
        Pos2::new(esc.x + 4.0, esc.y),
        Pos2::new(esc.x + 1.2, esc.y + 1.2),
        Pos2::new(esc.x, esc.y + 4.0),
        Pos2::new(esc.x - 1.2, esc.y + 1.2),
        Pos2::new(esc.x - 4.0, esc.y),
        Pos2::new(esc.x - 1.2, esc.y - 1.2),
    ];
    ui.painter().add(Shape::convex_polygon(esp, rgb(EditorPalette::BRAND_CYAN), Stroke::NONE));
    cx += 12.0;
    cleartype_text.paint_left_center_w(ui, Pos2::new(cx, fy), "0", 11.0, CtWeight::Medium, Color32::from_rgb(0xEC, 0xEC, 0xF2), panel_bg);
    cx += 11.0;
    let s_txt = if mode == 1 { "44" } else { "11" };
    let s_fg = Color32::from_rgb(0x78, 0x78, 0x80);
    let sw = cleartype_text.measure_width(ui, s_txt, 10.5, CtWeight::Regular, s_fg, panel_bg);
    cleartype_text.paint_left_center_w(ui, Pos2::new(cx, fy), s_txt, 10.5, CtWeight::Regular, s_fg, panel_bg);
    ui.painter().hline(cx..=(cx + sw), fy, Stroke::new(1.0, s_fg));

    let cr_right = (gen_r.min.x - 14.0).round();
    if cr_right > cx + sw + 34.0 {
        let cr_lbl = "Credits left  500";
        let cr_fg = Color32::from_rgb(0x90, 0x90, 0x98);
        let cr_w = cleartype_text.measure_width(ui, cr_lbl, 10.5, CtWeight::Regular, cr_fg, panel_bg);
        let cr_x = (cr_right - cr_w - 10.0).max(cx + sw + 10.0);
        cleartype_text.paint_left_center_w(ui, Pos2::new(cr_x, fy), cr_lbl, 10.5, CtWeight::Regular, cr_fg, panel_bg);
        let ax = (cr_right - 3.0).round();
        let ast = Stroke::new(1.1, cr_fg);
        ui.painter().line_segment([Pos2::new(ax - 2.0, fy - 2.8), Pos2::new(ax + 1.0, fy)], ast);
        ui.painter().line_segment([Pos2::new(ax + 1.0, fy), Pos2::new(ax - 2.0, fy + 2.8)], ast);
    }
}

fn paint_model_icon_box(painter: &egui::Painter, rect: Rect, brand: AiModelBrand) {
    painter.rect_filled(rect, CornerRadius::same(6), Color32::from_rgb(0x3A, 0x3B, 0x40));
    let c = rect.center();
    match brand {
        AiModelBrand::Seedream => {
            let cols = [
                Color32::from_rgb(0x16, 0x9C, 0xFF),
                Color32::from_rgb(0x12, 0xB8, 0xF8),
                Color32::from_rgb(0x0A, 0xD2, 0xEA),
                Color32::from_rgb(0x00, 0xE6, 0xDA),
            ];
            let bars: [(f32, f32, f32); 4] = [
                (-5.4, -4.5, 4.5),
                (-1.8, -6.5, 6.5),
                (1.8, -3.0, 5.5),
                (5.4, -5.5, 4.0),
            ];
            for ((dx, y0, y1), col) in bars.into_iter().zip(cols) {
                painter.rect_filled(
                    Rect::from_min_max(Pos2::new(c.x + dx - 1.2, c.y + y0), Pos2::new(c.x + dx + 1.2, c.y + y1)),
                    CornerRadius::same(1),
                    col,
                );
            }
        }
        AiModelBrand::NanoBanana => {
            let r = 6.2_f32;
            let arcs: [(f32, f32, Color32); 4] = [
                (-2.5, -0.5, Color32::from_rgb(0xEA, 0x43, 0x35)),
                (2.2, 3.8, Color32::from_rgb(0xFB, 0xBC, 0x05)),
                (0.7, 2.3, Color32::from_rgb(0x34, 0xA8, 0x53)),
                (-0.2, 0.9, Color32::from_rgb(0x42, 0x85, 0xF4)),
            ];
            for (a0, a1, col) in arcs {
                let mut pts = Vec::with_capacity(9);
                for i in 0..=8 {
                    let a = a0 + (a1 - a0) * (i as f32 / 8.0);
                    pts.push(Pos2::new(c.x + a.cos() * r, c.y + a.sin() * r));
                }
                painter.add(Shape::line(pts, Stroke::new(2.4, col)));
            }
            painter.line_segment([Pos2::new(c.x + 0.5, c.y + 0.5), Pos2::new(c.x + 6.4, c.y + 0.5)], Stroke::new(2.2, Color32::from_rgb(0x42, 0x85, 0xF4)));
        }
        AiModelBrand::GptImage => {
            let st = Stroke::new(1.3, Color32::from_rgb(0xEC, 0xEC, 0xF2));
            for k in 0..6 {
                let a = k as f32 * std::f32::consts::FRAC_PI_3;
                let pc = Pos2::new(c.x + a.cos() * 3.4, c.y + a.sin() * 3.4);
                painter.circle_stroke(pc, 4.0, st);
            }
        }
        AiModelBrand::DreaminaStar => {
            let paint_star = |scale: f32, col: Color32| {
                let mut mesh = egui::Mesh::default();
                mesh.colored_vertex(c, col);
                let ring = [
                    Pos2::new(c.x + 1.8 * scale, c.y - 7.5 * scale),
                    Pos2::new(c.x + 2.8 * scale, c.y - 1.5 * scale),
                    Pos2::new(c.x + 7.8 * scale, c.y + 0.8 * scale),
                    Pos2::new(c.x + 1.4 * scale, c.y + 2.6 * scale),
                    Pos2::new(c.x - 1.6 * scale, c.y + 7.4 * scale),
                    Pos2::new(c.x - 2.6 * scale, c.y + 1.2 * scale),
                    Pos2::new(c.x - 7.8 * scale, c.y - 1.2 * scale),
                    Pos2::new(c.x - 1.6 * scale, c.y - 2.6 * scale),
                ];
                for p in ring {
                    mesh.colored_vertex(p, col);
                }
                for i in 0..8u32 {
                    mesh.add_triangle(0, 1 + i, 1 + ((i + 1) % 8));
                }
                painter.add(Shape::mesh(mesh));
            };
            paint_star(1.0, Color32::from_rgb(0x1E, 0xB8, 0xFF));
            paint_star(0.58, Color32::from_rgb(0x98, 0xF0, 0xFF));
        }
        AiModelBrand::HappyWan => {
            let col = Color32::from_rgb(0xE8, 0xEA, 0xEE);
            for k in 0..6 {
                let a = k as f32 * std::f32::consts::FRAC_PI_3;
                let tip = Pos2::new(c.x + a.cos() * 7.2, c.y + a.sin() * 7.2);
                let side = Pos2::new(c.x + (a + 0.35).cos() * 4.2, c.y + (a + 0.35).sin() * 4.2);
                let base = Pos2::new(c.x + a.cos() * 1.6, c.y + a.sin() * 1.6);
                painter.add(Shape::convex_polygon(vec![base, tip, side], col, Stroke::NONE));
            }
        }
    }
}

fn paint_v_chevron(painter: &egui::Painter, center: Pos2, up: bool, color: Color32) {
    let st = Stroke::new(1.35, color);
    if up {
        painter.line_segment([Pos2::new(center.x - 3.5, center.y + 1.8), Pos2::new(center.x, center.y - 1.8)], st);
        painter.line_segment([Pos2::new(center.x, center.y - 1.8), Pos2::new(center.x + 3.5, center.y + 1.8)], st);
    } else {
        painter.line_segment([Pos2::new(center.x - 3.5, center.y - 1.8), Pos2::new(center.x, center.y + 1.8)], st);
        painter.line_segment([Pos2::new(center.x, center.y + 1.8), Pos2::new(center.x + 3.5, center.y - 1.8)], st);
    }
}

fn truncate_to_width(
    ui: &egui::Ui,
    text: &str,
    size: f32,
    max_w: f32,
    ct: &mut ClearTypeTextCache,
    fg: Color32,
    bg: Color32,
) -> String {
    if ct.measure_width(ui, text, size, CtWeight::Regular, fg, bg) <= max_w {
        return text.to_owned();
    }
    let mut out = String::new();
    for ch in text.chars() {
        let mut cand = out.clone();
        cand.push(ch);
        cand.push_str("...");
        if ct.measure_width(ui, &cand, size, CtWeight::Regular, fg, bg) > max_w {
            break;
        }
        out.push(ch);
    }
    out.push_str("...");
    out
}

fn wrap_two_lines(
    ui: &egui::Ui,
    text: &str,
    size: f32,
    max_w: f32,
    ct: &mut ClearTypeTextCache,
    fg: Color32,
    bg: Color32,
) -> (String, Option<String>) {
    if ct.measure_width(ui, text, size, CtWeight::Regular, fg, bg) <= max_w {
        return (text.to_owned(), None);
    }
    let mut line1 = String::new();
    let mut rest_idx = 0usize;
    for (idx, word) in text.split_inclusive(' ').enumerate() {
        let cand = format!("{line1}{word}");
        if idx > 0 && ct.measure_width(ui, cand.trim_end(), size, CtWeight::Regular, fg, bg) > max_w {
            break;
        }
        line1 = cand;
        rest_idx += word.len();
    }
    let l1 = line1.trim_end().to_owned();
    let rem = text[rest_idx..].trim();
    if rem.is_empty() {
        (l1, None)
    } else {
        (l1, Some(truncate_to_width(ui, rem, size, max_w, ct, fg, bg)))
    }
}
