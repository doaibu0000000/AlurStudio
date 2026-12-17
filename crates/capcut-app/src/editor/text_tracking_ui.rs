//! CapCut 10.0 `Text > Tracking` Inspector tab (`text_tracking_ui.rs`).
//!
//! Renders the `[✓] Tracking [◆]` header toggle, `None` (`⊘`) and `Motion tracking` (`[🚶]`)
//! selector cards, directional controls (`Forward`, `Backward`, `Both`), and target-lock runner.

use std::sync::{Arc, Mutex};

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use timeline::{
    EditorWorkspaceState, TextMotionTrackKeyframe, TextTrackingDirection, TextTrackingMode,
    compute_text_tracking_keyframes_from_luma,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::text_effects_ui::paint_pro_diamond;

/// Temp storage ID used to trigger a background `Start tracking` run cleanly.
pub(super) fn text_tracking_start_req_id() -> egui::Id {
    egui::Id::NULL.with("ed_cap_text_tracking_start_req")
}

/// Shared background job state for non-blocking `Text > Motion tracking`.
#[derive(Default)]
struct TextTrackingWorkerState {
    in_flight_clip_id: Option<u64>,
    progress_pct: u8,
    finished: Option<(u64, Vec<TextMotionTrackKeyframe>)>,
}

fn tracking_job_handle(ctx: &egui::Context) -> Arc<Mutex<TextTrackingWorkerState>> {
    let id = egui::Id::NULL.with("ed_cap_text_tracking_job_arc");
    ctx.data(|d| d.get_temp::<Arc<Mutex<TextTrackingWorkerState>>>(id))
        .unwrap_or_else(|| {
            let arc = Arc::new(Mutex::new(TextTrackingWorkerState::default()));
            ctx.data_mut(|d| d.insert_temp(id, arc.clone()));
            arc
        })
}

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
    let right_x = (body_rect.max.x - pad_x).round();
    let inner_w = (right_x - left_x).max(160.0);

    let active_clip_id = state.selected_text_clip().map(|c| c.id);
    let mut cur_style = state
        .selected_text_clip()
        .map(|c| c.effective_style(&state.caption_style).clone())
        .unwrap_or_else(::timeline::CaptionClip::default_text_style);
    let mut style_changed = false;

    let job_arc = tracking_job_handle(ui.ctx());
    let mut active_pct: Option<u8> = None;
    if let Ok(mut guard) = job_arc.lock() {
        if let Some((done_id, kfs)) = guard.finished.take() {
            if Some(done_id) == active_clip_id {
                cur_style.apply_motion_tracking_keyframes(kfs);
                style_changed = true;
            }
            guard.in_flight_clip_id = None;
            guard.progress_pct = 0;
        }
        if guard.in_flight_clip_id.is_some() && guard.in_flight_clip_id == active_clip_id {
            active_pct = Some(guard.progress_pct);
        }
    }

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

    // 3. Expanded Motion tracking configuration (`Direction`, `Scale`, `Distance`, `Start tracking`, `Reset`).
    if cur_style.tracking_mode == TextTrackingMode::MotionTracking {
        let ctrl_top = (motion_r.max.y + 30.0).round();
        ui.painter().rect_filled(
            Rect::from_min_size(Pos2::new(left_x, ctrl_top), Vec2::new(inner_w, 1.0)),
            CornerRadius::ZERO,
            Color32::from_rgb(0x33, 0x33, 0x37),
        );

        // Direction row: `"Direction"` + `[Forward | Backward | Both]`.
        let dir_y = (ctrl_top + 14.0).round();
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, dir_y + 11.0),
            "Direction",
            11.0,
            CtWeight::Regular,
            Color32::from_rgb(0xCC, 0xCC, 0xD4),
            panel_bg,
        );
        let seg_w_total = (inner_w - 68.0).clamp(140.0, 220.0);
        let dir_bar = Rect::from_min_size(
            Pos2::new((right_x - seg_w_total).round(), dir_y),
            Vec2::new(seg_w_total, 22.0),
        );
        ui.painter()
            .rect_filled(dir_bar, CornerRadius::same(5), Color32::from_rgb(0x23, 0x23, 0x26));
        let seg_w = dir_bar.width() / (TextTrackingDirection::ALL.len() as f32);
        for (i, &dir) in TextTrackingDirection::ALL.iter().enumerate() {
            let sx0 = (dir_bar.min.x + (i as f32) * seg_w).round();
            let sx1 = if i + 1 == TextTrackingDirection::ALL.len() {
                dir_bar.max.x
            } else {
                (dir_bar.min.x + ((i + 1) as f32) * seg_w).round()
            };
            let sr = Rect::from_min_max(Pos2::new(sx0, dir_bar.min.y), Pos2::new(sx1, dir_bar.max.y));
            let s_resp = ui.interact(
                sr,
                egui::Id::NULL.with(("ed_cap_tracking_dir", i)),
                Sense::click(),
            );
            if s_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let active = cur_style.tracking_direction == dir;
            let bg = if active {
                Color32::from_rgb(0x3A, 0x3A, 0x3F)
            } else if s_resp.hovered() {
                Color32::from_rgb(0x2D, 0x2D, 0x32)
            } else {
                Color32::from_rgb(0x23, 0x23, 0x26)
            };
            if active || s_resp.hovered() {
                ui.painter()
                    .rect_filled(sr.shrink(1.0), CornerRadius::same(4), bg);
            }
            cleartype_text.paint_center_w(
                ui,
                sr.center().round(),
                dir.label(),
                10.0,
                if active { CtWeight::Medium } else { CtWeight::Regular },
                if active { Color32::WHITE } else { Color32::from_rgb(0xA6, 0xA6, 0xB0) },
                bg,
            );
            if s_resp.clicked() {
                cur_style.tracking_direction = dir;
                style_changed = true;
            }
        }

        // `Scale` and `Distance` toggle checkboxes row.
        let opt_y = (dir_bar.max.y + 16.0).round();
        let sc_chk = Rect::from_min_size(Pos2::new(left_x, opt_y), Vec2::splat(13.0));
        let sc_resp = ui.interact(
            Rect::from_min_size(Pos2::new(left_x, opt_y - 3.0), Vec2::new(64.0, 20.0)),
            egui::Id::NULL.with("ed_cap_tracking_scale_chk"),
            Sense::click(),
        );
        if sc_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        paint_cyan_checkbox(ui.painter(), sc_chk, cur_style.tracking_scale_enabled, sc_resp.hovered());
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((sc_chk.max.x + 7.0).round(), sc_chk.center().y.round()),
            "Scale",
            10.5,
            CtWeight::Regular,
            Color32::from_rgb(0xD8, 0xD8, 0xE0),
            panel_bg,
        );
        if sc_resp.clicked() {
            cur_style.tracking_scale_enabled = !cur_style.tracking_scale_enabled;
            style_changed = true;
        }

        let dist_x = (left_x + 88.0).round();
        let dist_chk = Rect::from_min_size(Pos2::new(dist_x, opt_y), Vec2::splat(13.0));
        let dist_resp = ui.interact(
            Rect::from_min_size(Pos2::new(dist_x, opt_y - 3.0), Vec2::new(82.0, 20.0)),
            egui::Id::NULL.with("ed_cap_tracking_distance_chk"),
            Sense::click(),
        );
        if dist_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        paint_cyan_checkbox(
            ui.painter(),
            dist_chk,
            cur_style.tracking_distance_enabled,
            dist_resp.hovered(),
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((dist_chk.max.x + 7.0).round(), dist_chk.center().y.round()),
            "Distance",
            10.5,
            CtWeight::Regular,
            Color32::from_rgb(0xD8, 0xD8, 0xE0),
            panel_bg,
        );
        if dist_resp.clicked() {
            cur_style.tracking_distance_enabled = !cur_style.tracking_distance_enabled;
            style_changed = true;
        }

        // `Start tracking` primary cyan button + `Reset` button (`y = opt_y + 28.0`).
        let btn_y = (opt_y + 28.0).round();
        let reset_w = 64.0;
        let start_w = (inner_w - reset_w - 8.0).max(96.0);
        let start_r = Rect::from_min_size(Pos2::new(left_x, btn_y), Vec2::new(start_w, 24.0));
        let rst_r = Rect::from_min_size(
            Pos2::new((right_x - reset_w).round(), btn_y),
            Vec2::new(reset_w, 24.0),
        );
        let st_resp = ui.interact(
            start_r,
            egui::Id::NULL.with("ed_cap_tracking_start_btn"),
            Sense::click(),
        );
        if st_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let st_bg = if st_resp.hovered() {
            rgb(EditorPalette::BRAND_CYAN_HOVER)
        } else {
            rgb(EditorPalette::BRAND_CYAN)
        };
        ui.painter().rect_filled(start_r, CornerRadius::same(5), st_bg);
        let start_lbl = if let Some(pct) = active_pct {
            format!("Tracking {pct}%...")
        } else if cur_style.tracking_applied {
            format!("Re-track ({})", cur_style.tracking_keyframes.len())
        } else {
            "Start tracking".to_owned()
        };
        cleartype_text.paint_center_w(
            ui,
            start_r.center().round(),
            &start_lbl,
            10.5,
            CtWeight::SemiBold,
            Color32::from_rgb(0x0E, 0x10, 0x12),
            st_bg,
        );
        if st_resp.clicked() && active_pct.is_none() {
            ui.ctx().data_mut(|d| d.insert_temp(text_tracking_start_req_id(), true));
            if let Some(txt_clip) = state.selected_text_clip().cloned() {
                let playhead = state.timeline_playhead_secs;
                let dir = cur_style.tracking_direction;
                let roi = cur_style.tracking_roi;
                let vid_under = state
                    .active_visible_video_clips_at(playhead)
                    .last()
                    .map(|(vc, asset)| ((*vc).clone(), (*asset).clone()));

                if let Some((vc, asset)) = vid_under
                    && asset.kind != capcut_core::editor::MediaAssetKind::Photo
                {
                    let overlap_start = txt_clip.start_secs.max(vc.start_secs);
                    let dur = (txt_clip.end_secs.min(vc.end_secs()) - overlap_start).clamp(0.25, 90.0);
                    let trim_in = vc.trim_in_secs + (overlap_start - vc.start_secs).max(0.0);
                    let anchor_idx = (((playhead - overlap_start).clamp(0.0, dur)) * 4.0).round() as usize;
                    let src_path = asset.path.clone();
                    let ctx_clone = ui.ctx().clone();
                    let job_clone = job_arc.clone();
                    if let Ok(mut guard) = job_arc.lock() {
                        guard.in_flight_clip_id = Some(txt_clip.id);
                        guard.progress_pct = 20;
                    }
                    std::thread::spawn(move || {
                        const W: usize = 128;
                        const H: usize = 72;
                        const FPS: f64 = 4.0;
                        let frames = super::video_basic_workers::extract_grayscale_frames(
                            &src_path,
                            trim_in,
                            dur,
                            FPS as f32,
                            W,
                            H,
                        );
                        let kfs = if frames.len() >= 2 {
                            compute_text_tracking_keyframes_from_luma(
                                &frames,
                                W,
                                H,
                                overlap_start,
                                FPS,
                                anchor_idx,
                                roi,
                                dir,
                            )
                        } else {
                            fallback_anchor_keyframes(txt_clip.start_secs, txt_clip.end_secs, dir)
                        };
                        if let Ok(mut guard) = job_clone.lock() {
                            guard.finished = Some((txt_clip.id, kfs));
                            guard.progress_pct = 100;
                        }
                        ctx_clone.request_repaint();
                    });
                } else {
                    let kfs = fallback_anchor_keyframes(txt_clip.start_secs, txt_clip.end_secs, dir);
                    cur_style.apply_motion_tracking_keyframes(kfs);
                    style_changed = true;
                }
            }
        }

        let rst_resp = ui.interact(
            rst_r,
            egui::Id::NULL.with("ed_cap_tracking_reset_btn"),
            Sense::click(),
        );
        if rst_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let rst_bg = if rst_resp.hovered() {
            Color32::from_rgb(0x4C, 0x4C, 0x52)
        } else {
            Color32::from_rgb(0x3B, 0x3B, 0x40)
        };
        ui.painter().rect_filled(rst_r, CornerRadius::same(5), rst_bg);
        cleartype_text.paint_center_w(
            ui,
            rst_r.center().round(),
            "Reset",
            10.5,
            CtWeight::Regular,
            Color32::from_rgb(0xE8, 0xE8, 0xEE),
            rst_bg,
        );
        if rst_resp.clicked() {
            cur_style.reset_motion_tracking();
            style_changed = true;
        }
    }

    if style_changed && let Some(clip) = state.selected_text_clip_mut() {
        clip.text_style = Some(cur_style);
    }
}

#[derive(Clone, Copy, Default)]
enum RoiDragMode {
    Move { grab_offset: Vec2 },
    #[default]
    ResizeBr,
}

/// Computes the Player screen-space target ROI rectangle from normalized `[cx, cy, rw, rh]`.
pub(super) fn text_tracking_roi_rect(base_rect: Rect, roi: [f32; 4]) -> Rect {
    Rect::from_center_size(
        Pos2::new(
            base_rect.min.x + roi[0] * base_rect.width(),
            base_rect.min.y + roi[1] * base_rect.height(),
        ),
        Vec2::new(
            (roi[2] * base_rect.width()).max(22.0),
            (roi[3] * base_rect.height()).max(22.0),
        ),
    )
}

fn active_tracked_text_roi(
    state: &EditorWorkspaceState,
    playhead_secs: f64,
) -> Option<[f32; 4]> {
    if state.text_inspector_tab != 2 {
        return None;
    }
    let clip = state.selected_text_clip()?;
    if !clip.contains_time(playhead_secs) {
        return None;
    }
    let style = clip.effective_style(&state.caption_style);
    if !style.tracking_enabled || style.tracking_mode != TextTrackingMode::MotionTracking {
        return None;
    }
    Some(style.tracking_roi)
}

/// Handles dragging & corner-resizing of the `Motion tracking` ROI rectangle on the Player canvas.
pub(super) fn update_text_tracking_roi_interaction(
    ui: &egui::Ui,
    canvas_rect: Rect,
    base_rect: Rect,
    playhead_secs: f64,
    state: &mut EditorWorkspaceState,
) -> bool {
    let Some(roi) = active_tracked_text_roi(state, playhead_secs) else {
        ui.ctx().data_mut(|d| d.remove_temp::<RoiDragMode>(egui::Id::NULL.with("ed_cap_txt_roi_drag")));
        return false;
    };
    if !base_rect.is_positive() {
        return false;
    }
    let drag_id = egui::Id::NULL.with("ed_cap_txt_roi_drag");
    let roi_rect = text_tracking_roi_rect(base_rect, roi);
    let br_handle = Rect::from_center_size(roi_rect.max, Vec2::splat(16.0));

    let ptr = ui.input(|i| i.pointer.interact_pos());
    let pressed = ui.input(|i| i.pointer.primary_pressed());
    let down = ui.input(|i| i.pointer.primary_down());

    if let Some(pos) = ptr
        && canvas_rect.contains(pos)
    {
        if br_handle.contains(pos) {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeNwSe);
            if pressed {
                ui.ctx().data_mut(|d| d.insert_temp(drag_id, RoiDragMode::ResizeBr));
                return true;
            }
        } else if roi_rect.contains(pos) {
            ui.ctx().set_cursor_icon(CursorIcon::Move);
            if pressed {
                ui.ctx().data_mut(|d| {
                    d.insert_temp(drag_id, RoiDragMode::Move { grab_offset: roi_rect.center() - pos })
                });
                return true;
            }
        }
    }

    if !down {
        ui.ctx().data_mut(|d| d.remove_temp::<RoiDragMode>(drag_id));
        return false;
    }

    let active_drag = ui.ctx().data(|d| d.get_temp::<RoiDragMode>(drag_id));
    let (Some(mode), Some(pos)) = (active_drag, ptr) else {
        return false;
    };
    if let Some(clip) = state.selected_text_clip_mut() {
        let mut ts = clip
            .text_style
            .clone()
            .unwrap_or_else(::timeline::CaptionClip::default_text_style);
        match mode {
            RoiDragMode::Move { grab_offset } => {
                let nc = pos + grab_offset;
                ts.tracking_roi[0] = ((nc.x - base_rect.min.x) / base_rect.width()).clamp(0.08, 0.92);
                ts.tracking_roi[1] = ((nc.y - base_rect.min.y) / base_rect.height()).clamp(0.08, 0.92);
            }
            RoiDragMode::ResizeBr => {
                let half_w = ((pos.x - roi_rect.center().x).abs() / base_rect.width()).clamp(0.05, 0.45);
                let half_h = ((pos.y - roi_rect.center().y).abs() / base_rect.height()).clamp(0.05, 0.45);
                ts.tracking_roi[2] = (half_w * 2.0).clamp(0.10, 0.90);
                ts.tracking_roi[3] = (half_h * 2.0).clamp(0.10, 0.90);
            }
        }
        clip.text_style = Some(ts);
    }
    true
}

/// Paints the cyan `Track Target` ROI box and corner reticle handles onto the Player canvas.
pub(super) fn paint_text_tracking_roi_overlay(
    ui: &mut egui::Ui,
    canvas_painter: &egui::Painter,
    base_rect: Rect,
    playhead_secs: f64,
    state: &EditorWorkspaceState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let Some(roi) = active_tracked_text_roi(state, playhead_secs) else {
        return;
    };
    if !base_rect.is_positive() {
        return;
    }
    let roi_rect = text_tracking_roi_rect(base_rect, roi);
    let cyan = rgb(EditorPalette::BRAND_CYAN);
    canvas_painter.rect_filled(
        roi_rect,
        CornerRadius::same(2),
        Color32::from_rgba_unmultiplied(0x00, 0xC1, 0xCD, 22),
    );
    canvas_painter.rect_stroke(roi_rect, CornerRadius::same(2), Stroke::new(1.5, cyan), StrokeKind::Inside);

    // Inner crosshair center target dot
    let c = roi_rect.center();
    canvas_painter.line_segment([c + Vec2::new(-6.0, 0.0), c + Vec2::new(6.0, 0.0)], Stroke::new(1.3, cyan));
    canvas_painter.line_segment([c + Vec2::new(0.0, -6.0), c + Vec2::new(0.0, 6.0)], Stroke::new(1.3, cyan));

    // Bottom-right resize knob
    canvas_painter.circle_filled(roi_rect.max, 5.0, cyan);
    canvas_painter.circle_stroke(roi_rect.max, 5.0, Stroke::new(1.2, Color32::WHITE));

    let tag_r = Rect::from_min_size(
        Pos2::new(roi_rect.min.x, (roi_rect.min.y - 18.0).max(base_rect.min.y)),
        Vec2::new(74.0, 16.0),
    );
    canvas_painter.rect_filled(tag_r, CornerRadius::same(3), cyan);
    cleartype_text.paint_center_w(
        ui,
        tag_r.center().round(),
        "Track Target",
        9.5,
        CtWeight::SemiBold,
        Color32::from_rgb(0x10, 0x10, 0x12),
        cyan,
    );
}

/// Generates evenly sampled fallback tracking keyframes when tracking runs without underlying video frames.
fn fallback_anchor_keyframes(
    start_secs: f64,
    end_secs: f64,
    direction: TextTrackingDirection,
) -> Vec<TextMotionTrackKeyframe> {
    let dur = (end_secs - start_secs).max(0.25);
    let steps = 4_usize;
    let drift_x = match direction {
        TextTrackingDirection::Forward => 0.04_f32,
        TextTrackingDirection::Backward => -0.04_f32,
        TextTrackingDirection::Both => 0.05_f32,
    };
    (0..=steps)
        .map(|i| {
            let f = (i as f32) / (steps as f32);
            let t = start_secs + (f as f64) * dur;
            let u = if direction == TextTrackingDirection::Both { f - 0.5 } else { f };
            TextMotionTrackKeyframe {
                time_secs: t,
                pos_offset_norm: [u * drift_x, 0.0],
                scale_mul: 1.0,
            }
        })
        .collect()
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
