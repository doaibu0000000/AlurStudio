//! CapCut 10.0 `Text > Effects` Inspector subtab (`text_effects_ui.rs`).
//!
//! Renders the search input (`Search for text effects/style`), `[★]` Favorites toggle & empty
//! state (`No favorites yet`), scrollable/expandable category pills (`Trending`, `Christmas`,
//! `New Year`, `Classic`, `NEW`, `Hits`), Commercial filter icon, and the 4-column stylized `ART`
//! effect gallery.

use std::collections::HashSet;

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use timeline::{
    EditorWorkspaceState, TEXT_EFFECT_PRESETS, TextEffectCategory, TextEffectSpec,
    TextEffectStyleKind, text_effects_matching,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

/// Temp storage ID for `TextEffectsUiState` (exposed for deterministic Inspector UI tests).
pub(super) fn text_effects_ui_state_id() -> egui::Id {
    egui::Id::NULL.with("ed_cap_text_effects_ui_state")
}

/// Persistent UI state for CapCut 10.0 `Text > Effects` subtab.
#[derive(Clone)]
pub(super) struct TextEffectsUiState {
    pub search_query: String,
    pub active_category: TextEffectCategory,
    pub favorites_only: bool,
    pub commercial_only: bool,
    pub categories_expanded: bool,
    pub category_scroll_x: f32,
    pub scroll_y: f32,
    pub downloaded: HashSet<usize>,
    pub favorites: HashSet<usize>,
}

impl Default for TextEffectsUiState {
    fn default() -> Self {
        Self {
            search_query: String::new(),
            active_category: TextEffectCategory::Trending,
            favorites_only: false,
            commercial_only: false,
            categories_expanded: false,
            category_scroll_x: 0.0,
            scroll_y: 0.0,
            downloaded: HashSet::new(),
            favorites: HashSet::new(),
        }
    }
}

/// Renders the CapCut 10.0 `Text > Effects` Inspector subtab inside `main_rect`.
#[allow(clippy::too_many_arguments)]
pub(super) fn show_text_effects_subtab(
    ui: &mut egui::Ui,
    main_rect: Rect,
    sub_bar_bottom: f32,
    state: &mut EditorWorkspaceState,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    is_text: bool,
) {
    let pad_x = 14.0;
    let left_x = (main_rect.min.x + pad_x).round();
    let right_x = (main_rect.max.x - pad_x).round();
    let inner_w = (right_x - left_x).max(160.0);

    let st_id = text_effects_ui_state_id();
    let mut fx_state = ui
        .ctx()
        .data(|d| d.get_temp::<TextEffectsUiState>(st_id))
        .unwrap_or_default();

    let mut cur_style = if is_text {
        state
            .selected_text_clip()
            .map(|c| c.effective_style(&state.caption_style).clone())
            .unwrap_or_else(::timeline::CaptionClip::default_text_style)
    } else {
        state.caption_style.clone()
    };
    let active_effect_idx = cur_style.text_effect_index;

    // 1. Hairline below `Basic | Bubble | Effects` + `Search for text effects/style` box (`f_001.png`).
    let div_y = (sub_bar_bottom + 10.0).round();
    ui.painter().rect_filled(
        Rect::from_min_size(Pos2::new(left_x, div_y), Vec2::new(inner_w, 1.0)),
        CornerRadius::ZERO,
        Color32::from_rgb(0x37, 0x37, 0x37),
    );

    let search_rect = Rect::from_min_size(
        Pos2::new(left_x, (div_y + 10.0).round()),
        Vec2::new(inner_w, 28.0),
    );
    let search_bg = Color32::from_rgb(0x1D, 0x1D, 0x20);
    ui.painter().rect(
        search_rect,
        CornerRadius::same(6),
        search_bg,
        Stroke::new(1.0, Color32::from_rgb(0x32, 0x32, 0x36)),
        StrokeKind::Inside,
    );
    paint_search_loupe(
        ui.painter(),
        Pos2::new((search_rect.min.x + 14.0).round(), search_rect.center().y.round()),
        5.0,
        Color32::from_rgb(0x7C, 0x7C, 0x84),
    );

    let has_query = !fx_state.search_query.is_empty();
    let clear_reserve = if has_query { 22.0 } else { 8.0 };
    let text_edit_rect = Rect::from_min_max(
        Pos2::new(search_rect.min.x + 25.0, search_rect.min.y + 4.0),
        Pos2::new(search_rect.max.x - clear_reserve, search_rect.max.y - 4.0),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(text_edit_rect), |sub_ui| {
        sub_ui.visuals_mut().extreme_bg_color = Color32::TRANSPARENT;
        sub_ui.visuals_mut().widgets.inactive.bg_fill = Color32::TRANSPARENT;
        sub_ui.visuals_mut().widgets.hovered.bg_fill = Color32::TRANSPARENT;
        sub_ui.visuals_mut().widgets.active.bg_fill = Color32::TRANSPARENT;
        sub_ui.add_sized(
            text_edit_rect.size(),
            egui::TextEdit::singleline(&mut fx_state.search_query)
                .id(egui::Id::NULL.with("ed_cap_text_effects_search_input"))
                .frame(egui::Frame::NONE)
                .font(egui::FontId::proportional(11.5))
                .text_color(Color32::from_rgb(0xE8, 0xE8, 0xEE))
                .hint_text(
                    egui::RichText::new("Search for text effects/style")
                        .size(11.0)
                        .color(Color32::from_rgb(0x72, 0x72, 0x7A)),
                ),
        );
    });
    if has_query {
        let clr_rect = Rect::from_center_size(
            Pos2::new(search_rect.max.x - 12.0, search_rect.center().y),
            Vec2::new(16.0, 16.0),
        );
        let clr_resp = ui.interact(
            clr_rect,
            egui::Id::NULL.with("ed_cap_text_effects_search_clear"),
            Sense::click(),
        );
        if clr_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let col = if clr_resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(0x88, 0x88, 0x90)
        };
        let r = 3.2;
        ui.painter().line_segment(
            [clr_rect.center() + Vec2::new(-r, -r), clr_rect.center() + Vec2::new(r, r)],
            Stroke::new(1.3, col),
        );
        ui.painter().line_segment(
            [clr_rect.center() + Vec2::new(-r, r), clr_rect.center() + Vec2::new(r, -r)],
            Stroke::new(1.3, col),
        );
        if clr_resp.clicked() {
            fx_state.search_query.clear();
            fx_state.scroll_y = 0.0;
        }
    }

    // 2. Category / Favorites / Commercial / Expand drawer toolbar (`f_001.png`, `f_039.png`, `f_042.png`).
    let bar_top = (search_rect.max.y + 12.0).round();
    let btn_sz = 22.0;
    let expand_rect = Rect::from_min_size(
        Pos2::new((right_x - btn_sz).round(), bar_top),
        Vec2::new(btn_sz, btn_sz),
    );
    let commercial_rect = Rect::from_min_size(
        Pos2::new((expand_rect.min.x - 6.0 - btn_sz).round(), bar_top),
        Vec2::new(btn_sz, btn_sz),
    );

    let comm_resp = ui.interact(
        commercial_rect,
        egui::Id::NULL.with("ed_cap_text_effects_commercial_btn"),
        Sense::click(),
    );
    if comm_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let comm_bg = if fx_state.commercial_only {
        Color32::from_rgb(0x1E, 0x35, 0x38)
    } else if comm_resp.hovered() {
        Color32::from_rgb(0x3B, 0x3B, 0x40)
    } else {
        Color32::from_rgb(0x2D, 0x2D, 0x31)
    };
    ui.painter()
        .rect_filled(commercial_rect, CornerRadius::same(5), comm_bg);
    let comm_fg = if fx_state.commercial_only {
        rgb(EditorPalette::BRAND_CYAN)
    } else {
        Color32::from_rgb(0xD8, 0xD8, 0xDE)
    };
    paint_commercial_funnel(ui.painter(), commercial_rect.center(), comm_fg);
    if comm_resp.clicked() {
        fx_state.commercial_only = !fx_state.commercial_only;
        fx_state.scroll_y = 0.0;
    }

    let exp_resp = ui.interact(
        expand_rect,
        egui::Id::NULL.with("ed_cap_text_effects_expand_btn"),
        Sense::click(),
    );
    if exp_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let exp_bg = if exp_resp.hovered() {
        Color32::from_rgb(0x3B, 0x3B, 0x40)
    } else {
        Color32::from_rgb(0x2D, 0x2D, 0x31)
    };
    ui.painter()
        .rect_filled(expand_rect, CornerRadius::same(5), exp_bg);
    paint_drawer_chevron(
        ui.painter(),
        expand_rect.center(),
        fx_state.categories_expanded,
        Color32::from_rgb(0xD8, 0xD8, 0xDE),
    );
    if exp_resp.clicked() {
        fx_state.categories_expanded = !fx_state.categories_expanded;
    }

    // Favorites `[★]` toggle pill at left of toolbar row.
    let fav_rect = Rect::from_min_size(Pos2::new(left_x, bar_top), Vec2::new(28.0, btn_sz));
    let fav_resp = ui.interact(
        fav_rect,
        egui::Id::NULL.with("ed_cap_text_effects_favorites_btn"),
        Sense::click(),
    );
    if fav_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let fav_bg = if fx_state.favorites_only {
        Color32::from_rgb(0x3D, 0x3D, 0x42)
    } else if fav_resp.hovered() {
        Color32::from_rgb(0x33, 0x33, 0x37)
    } else {
        Color32::from_rgb(0x2B, 0x2B, 0x2E)
    };
    ui.painter()
        .rect_filled(fav_rect, CornerRadius::same(11), fav_bg);
    if fx_state.favorites_only {
        ui.painter().rect_stroke(
            fav_rect,
            CornerRadius::same(11),
            Stroke::new(1.0, rgb(EditorPalette::BRAND_CYAN)),
            StrokeKind::Inside,
        );
    }
    let star_col = if fx_state.favorites_only {
        rgb(EditorPalette::BRAND_CYAN)
    } else {
        Color32::from_rgb(0xD0, 0xD0, 0xD6)
    };
    paint_star_glyph(ui.painter(), fav_rect.center(), 5.5, star_col, true);
    if fav_resp.clicked() {
        fx_state.favorites_only = !fx_state.favorites_only;
        fx_state.scroll_y = 0.0;
    }

    // Category pill strip: single-row scrollable (collapsed) or multi-row wrap (expanded, `f_039.png`).
    let strip_left = (fav_rect.max.x + 8.0).round();
    let strip_right = (commercial_rect.min.x - 8.0).round();
    let pill_gap = 6.0;
    let pill_widths: Vec<f32> = TextEffectCategory::ALL
        .iter()
        .map(|cat| match cat {
            TextEffectCategory::Trending => 68.0,
            TextEffectCategory::Christmas => 84.0,
            TextEffectCategory::NewYear => 82.0,
            TextEffectCategory::Classic => 58.0,
            TextEffectCategory::New => 48.0,
            TextEffectCategory::Hits => 46.0,
        })
        .collect();

    let mut style_changed = false;
    let toolbar_bottom = if fx_state.categories_expanded {
        // Wrap pills across rows cleanly: Row 1 up to `strip_right`, Row 2 starts at `left_x`.
        let mut px = strip_left;
        let mut py = bar_top;
        for (i, &cat) in TextEffectCategory::ALL.iter().enumerate() {
            let pw = pill_widths[i];
            let max_rx = if py <= bar_top + 1.0 { strip_right } else { right_x };
            if px + pw > max_rx && px > left_x + 1.0 {
                px = left_x;
                py += btn_sz + 8.0;
            }
            let pr = Rect::from_min_size(Pos2::new(px.round(), py.round()), Vec2::new(pw, btn_sz));
            if paint_category_pill(
                ui,
                pr,
                cat,
                !fx_state.favorites_only && fx_state.active_category == cat,
                cleartype_text,
            ) {
                fx_state.active_category = cat;
                fx_state.favorites_only = false;
                fx_state.scroll_y = 0.0;
            }
            px += pw + pill_gap;
        }
        py + btn_sz + 10.0
    } else {
        let strip_w = (strip_right - strip_left).max(40.0);
        let strip_rect = Rect::from_min_size(Pos2::new(strip_left, bar_top), Vec2::new(strip_w, btn_sz));
        let total_w: f32 = pill_widths.iter().sum::<f32>()
            + pill_gap * ((TextEffectCategory::ALL.len().saturating_sub(1)) as f32);
        let max_sx = (total_w - strip_w).max(0.0);
        if ui.rect_contains_pointer(strip_rect) && max_sx > 0.0 {
            let dx = ui.input(|i| i.smooth_scroll_delta.x - i.smooth_scroll_delta.y * 0.5);
            fx_state.category_scroll_x = (fx_state.category_scroll_x - dx).clamp(0.0, max_sx);
        } else {
            fx_state.category_scroll_x = fx_state.category_scroll_x.clamp(0.0, max_sx);
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(strip_rect), |row_ui| {
            row_ui.set_clip_rect(strip_rect);
            let mut px = strip_left - fx_state.category_scroll_x;
            for (i, &cat) in TextEffectCategory::ALL.iter().enumerate() {
                let pw = pill_widths[i];
                let pr = Rect::from_min_size(Pos2::new(px.round(), bar_top), Vec2::new(pw, btn_sz));
                if pr.max.x >= strip_rect.min.x && pr.min.x <= strip_rect.max.x {
                    let vis = pr.intersect(strip_rect);
                    let selected = !fx_state.favorites_only && fx_state.active_category == cat;
                    if paint_category_pill_in(row_ui, pr, vis, cat, selected, cleartype_text) {
                        fx_state.active_category = cat;
                        fx_state.favorites_only = false;
                        fx_state.scroll_y = 0.0;
                    }
                }
                px += pw + pill_gap;
            }
        });
        bar_top + btn_sz + 10.0
    };

    let grid_div_y = toolbar_bottom.round();
    ui.painter().rect_filled(
        Rect::from_min_size(Pos2::new(left_x, grid_div_y), Vec2::new(inner_w, 1.0)),
        CornerRadius::ZERO,
        Color32::from_rgb(0x30, 0x30, 0x34),
    );

    // 3. Filtered preset items + 4-column effect grid (`f_001.png`..`f_073.png`).
    let cat_filter = if fx_state.favorites_only || !fx_state.search_query.trim().is_empty() {
        None
    } else {
        Some(fx_state.active_category)
    };
    let matches: Vec<(usize, &'static TextEffectSpec)> =
        text_effects_matching(cat_filter, &fx_state.search_query, fx_state.commercial_only)
            .into_iter()
            .filter(|(idx, _)| !fx_state.favorites_only || fx_state.favorites.contains(idx))
            .collect();

    let grid_rect = Rect::from_min_max(
        Pos2::new(left_x, grid_div_y + 10.0),
        Pos2::new(right_x, (main_rect.max.y - 4.0).max(grid_div_y + 60.0)),
    );
    if fx_state.favorites_only && matches.is_empty() {
        paint_empty_favorites_state(ui, grid_rect, cleartype_text, panel_bg, "No favorites yet");
    } else if matches.is_empty() {
        paint_empty_favorites_state(ui, grid_rect, cleartype_text, panel_bg, "No effects found");
    } else {
        let include_none = !fx_state.favorites_only
            && fx_state.search_query.trim().is_empty()
            && !fx_state.commercial_only
            && fx_state.active_category.has_none_tile();
        let mut grid_items: Vec<Option<usize>> = Vec::with_capacity(matches.len() + 1);
        if include_none {
            grid_items.push(None);
        }
        grid_items.extend(matches.into_iter().map(|(idx, _)| Some(idx)));

        const COLS: usize = 4;
        let gap = 8.0;
        let card_sz = ((inner_w - 8.0 - 3.0 * gap) / (COLS as f32))
            .floor()
            .clamp(42.0, 68.0);
        let row_pitch = card_sz + gap;
        let total_rows = grid_items.len().div_ceil(COLS);
        let content_h = if total_rows == 0 {
            0.0
        } else {
            (total_rows as f32) * card_sz + ((total_rows - 1) as f32) * gap
        };
        let max_scroll = (content_h - grid_rect.height()).max(0.0);
        if ui.rect_contains_pointer(grid_rect) && max_scroll > 0.0 {
            let dy = ui.input(|i| i.smooth_scroll_delta.y);
            if dy.abs() > 0.0 {
                fx_state.scroll_y -= dy;
            }
        }
        fx_state.scroll_y = fx_state.scroll_y.clamp(0.0, max_scroll);

        ui.scope_builder(egui::UiBuilder::new().max_rect(grid_rect), |ui| {
            ui.set_clip_rect(grid_rect);
            for (slot_idx, item) in grid_items.iter().enumerate() {
                let r = slot_idx / COLS;
                let c = slot_idx % COLS;
                let cr = Rect::from_min_size(
                    Pos2::new(
                        (left_x + (c as f32) * (card_sz + gap)).round(),
                        (grid_rect.min.y + (r as f32) * row_pitch - fx_state.scroll_y).round(),
                    ),
                    Vec2::splat(card_sz),
                );
                if cr.max.y < grid_rect.min.y || cr.min.y > grid_rect.max.y {
                    continue;
                }
                let vis = cr.intersect(grid_rect);
                match item {
                    None => {
                        let resp = if vis.is_positive() {
                            ui.interact(
                                vis,
                                egui::Id::NULL.with(("ed_cap_fx_card_none", slot_idx)),
                                Sense::click(),
                            )
                        } else {
                            ui.interact(
                                Rect::NOTHING,
                                egui::Id::NULL.with(("ed_cap_fx_card_none", slot_idx)),
                                Sense::hover(),
                            )
                        };
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        paint_clear_effect_card(
                            ui.painter(),
                            cr,
                            active_effect_idx.is_none(),
                            resp.hovered(),
                        );
                        if resp.clicked() {
                            cur_style.reset_text_effect();
                            style_changed = true;
                        }
                    }
                    Some(spec_idx) => {
                        let spec = &TEXT_EFFECT_PRESETS[*spec_idx];
                        let selected = active_effect_idx == Some(*spec_idx);
                        let downloaded = fx_state.downloaded.contains(spec_idx);
                        let favorited = fx_state.favorites.contains(spec_idx);

                        let dl_r = Rect::from_min_size(
                            Pos2::new(cr.max.x - 16.0, cr.max.y - 16.0),
                            Vec2::splat(13.0),
                        );
                        let star_x = if downloaded { cr.max.x - 16.0 } else { cr.max.x - 31.0 };
                        let star_r = Rect::from_min_size(
                            Pos2::new(star_x, cr.max.y - 16.0),
                            Vec2::splat(13.0),
                        );
                        let over_sub = ui.input(|i| {
                            i.pointer.interact_pos().is_some_and(|p| {
                                star_r.contains(p) || (!downloaded && dl_r.contains(p))
                            })
                        });
                        let card_sense = if vis.is_positive() && !over_sub {
                            Sense::click()
                        } else {
                            Sense::hover()
                        };
                        let card_resp = ui.interact(
                            if vis.is_positive() { vis } else { Rect::NOTHING },
                            egui::Id::NULL.with(("ed_cap_fx_card", *spec_idx, slot_idx)),
                            card_sense,
                        );
                        let star_resp = ui.interact(
                            star_r.intersect(grid_rect),
                            egui::Id::NULL.with(("ed_cap_fx_star", *spec_idx, slot_idx)),
                            if star_r.intersect(grid_rect).is_positive() {
                                Sense::click()
                            } else {
                                Sense::hover()
                            },
                        );
                        let dl_resp = if !downloaded && dl_r.intersect(grid_rect).is_positive() {
                            Some(ui.interact(
                                dl_r.intersect(grid_rect),
                                egui::Id::NULL.with(("ed_cap_fx_dl", *spec_idx, slot_idx)),
                                Sense::click(),
                            ))
                        } else {
                            None
                        };

                        let hovered = card_resp.hovered()
                            || star_resp.hovered()
                            || dl_resp.as_ref().is_some_and(|r| r.hovered());
                        if hovered {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }

                        paint_text_effect_card(
                            ui,
                            cr,
                            spec,
                            selected,
                            hovered,
                            downloaded,
                            favorited,
                            star_r,
                            dl_r,
                        );

                        if star_resp.clicked() {
                            if !fx_state.favorites.insert(*spec_idx) {
                                fx_state.favorites.remove(spec_idx);
                            }
                        } else if dl_resp.as_ref().is_some_and(|r| r.clicked()) {
                            fx_state.downloaded.insert(*spec_idx);
                        } else if card_resp.clicked() {
                            fx_state.downloaded.insert(*spec_idx);
                            cur_style.apply_text_effect(Some(*spec_idx));
                            style_changed = true;
                        }
                    }
                }
            }
        });

        // Vertical scrollbar thumb (`ScrollBar.vertical`).
        if max_scroll > 0.5 {
            let track = Rect::from_min_size(
                Pos2::new(main_rect.max.x - 8.0, grid_rect.min.y + 4.0),
                Vec2::new(5.0, (grid_rect.height() - 10.0).max(24.0)),
            );
            let sb_resp = ui.interact(
                track.expand2(Vec2::new(3.0, 0.0)),
                egui::Id::NULL.with("ed_cap_fx_sb"),
                Sense::click_and_drag(),
            );
            let thumb_h = ((grid_rect.height() / content_h.max(1.0)) * track.height())
                .clamp(24.0, track.height());
            if sb_resp.dragged() {
                let travel = (track.height() - thumb_h).max(1.0);
                fx_state.scroll_y = (fx_state.scroll_y
                    + sb_resp.drag_delta().y * (max_scroll / travel))
                    .clamp(0.0, max_scroll);
            } else if sb_resp.clicked()
                && let Some(pos) = sb_resp.interact_pointer_pos()
            {
                let travel = (track.height() - thumb_h).max(1.0);
                let ratio = ((pos.y - track.min.y - thumb_h * 0.5) / travel).clamp(0.0, 1.0);
                fx_state.scroll_y = ratio * max_scroll;
            }
            let ratio = (fx_state.scroll_y / max_scroll).clamp(0.0, 1.0);
            let thumb_y = track.min.y + (track.height() - thumb_h) * ratio;
            let sb_col = if sb_resp.hovered() || sb_resp.dragged() {
                Color32::from_rgb(0x9E, 0x9E, 0xA8)
            } else {
                Color32::from_rgb(0x78, 0x78, 0x80)
            };
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(track.min.x, thumb_y), Vec2::new(track.width(), thumb_h)),
                CornerRadius::same(2),
                sb_col,
            );
        }
    }

    ui.ctx().data_mut(|d| d.insert_temp(st_id, fx_state));
    if style_changed {
        if is_text {
            if let Some(clip) = state.selected_text_clip_mut() {
                clip.text_style = Some(cur_style);
            }
        } else {
            state.caption_style = cur_style;
        }
    }
}

fn paint_category_pill(
    ui: &mut egui::Ui,
    pr: Rect,
    cat: TextEffectCategory,
    selected: bool,
    cleartype_text: &mut ClearTypeTextCache,
) -> bool {
    paint_category_pill_in(ui, pr, pr, cat, selected, cleartype_text)
}

fn paint_category_pill_in(
    ui: &mut egui::Ui,
    pr: Rect,
    hit: Rect,
    cat: TextEffectCategory,
    selected: bool,
    cleartype_text: &mut ClearTypeTextCache,
) -> bool {
    let resp = ui.interact(
        hit,
        egui::Id::NULL.with(("ed_cap_fx_cat_pill", cat as u8)),
        if hit.is_positive() {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let bg = if selected {
        Color32::from_rgb(0x3B, 0x3B, 0x40)
    } else if resp.hovered() {
        Color32::from_rgb(0x32, 0x32, 0x36)
    } else {
        Color32::from_rgb(0x28, 0x28, 0x2B)
    };
    ui.painter().rect_filled(pr, CornerRadius::same(11), bg);
    let txt_col = if selected {
        Color32::WHITE
    } else {
        Color32::from_rgb(0xB6, 0xB6, 0xBE)
    };
    let text_center = if cat.badge_icon().is_some() {
        Pos2::new((pr.center().x - 6.0).round(), pr.center().y.round())
    } else {
        pr.center().round()
    };
    cleartype_text.paint_center_w(
        ui,
        text_center,
        cat.label(),
        10.5,
        if selected { CtWeight::Medium } else { CtWeight::Regular },
        txt_col,
        bg,
    );
    match cat {
        TextEffectCategory::Christmas => {
            let tc = Pos2::new(pr.max.x - 12.0, pr.center().y);
            ui.painter().add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(tc.x, tc.y - 4.5),
                    Pos2::new(tc.x + 4.0, tc.y + 3.0),
                    Pos2::new(tc.x - 4.0, tc.y + 3.0),
                ],
                Color32::from_rgb(0x3E, 0xB8, 0x58),
                Stroke::NONE,
            ));
            ui.painter().circle_filled(
                Pos2::new(tc.x + 1.0, tc.y + 0.5),
                1.2,
                Color32::from_rgb(0xEF, 0x44, 0x44),
            );
        }
        TextEffectCategory::NewYear => {
            let fc = Pos2::new(pr.max.x - 12.0, pr.center().y);
            ui.painter().circle_filled(fc, 3.8, Color32::from_rgb(0xEC, 0x48, 0x99));
            ui.painter().circle_filled(fc, 2.1, Color32::from_rgb(0xFF, 0xD2, 0x48));
        }
        _ => {}
    }
    resp.clicked()
}

fn paint_clear_effect_card(painter: &egui::Painter, cr: Rect, selected: bool, hovered: bool) {
    let bg = if hovered {
        Color32::from_rgb(0x34, 0x34, 0x38)
    } else {
        Color32::from_rgb(0x2B, 0x2B, 0x2E)
    };
    let border = if selected {
        Stroke::new(2.0, rgb(EditorPalette::BRAND_CYAN))
    } else if hovered {
        Stroke::new(1.0, Color32::from_rgb(0x64, 0x64, 0x6E))
    } else {
        Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3A, 0x3E))
    };
    painter.rect(cr, CornerRadius::same(7), bg, border, StrokeKind::Inside);

    let c = cr.center();
    let r = (cr.width() * 0.21).clamp(9.0, 14.0);
    let col = if selected {
        Color32::from_rgb(0xDA, 0xDA, 0xE2)
    } else {
        Color32::from_rgb(0x88, 0x88, 0x90)
    };
    painter.circle_stroke(c, r, Stroke::new(1.4, col));
    let d = r * 0.68;
    painter.line_segment(
        [Pos2::new(c.x - d, c.y - d), Pos2::new(c.x + d, c.y + d)],
        Stroke::new(1.4, col),
    );
}

#[allow(clippy::too_many_arguments)]
fn paint_text_effect_card(
    ui: &mut egui::Ui,
    cr: Rect,
    spec: &TextEffectSpec,
    selected: bool,
    hovered: bool,
    downloaded: bool,
    favorited: bool,
    star_r: Rect,
    dl_r: Rect,
) {
    let bg = if hovered {
        Color32::from_rgb(0x34, 0x34, 0x3A)
    } else {
        Color32::from_rgb(0x2B, 0x2B, 0x2F)
    };
    let border = if selected {
        Stroke::new(2.0, rgb(EditorPalette::BRAND_CYAN))
    } else if hovered {
        Stroke::new(1.0, Color32::from_rgb(0x64, 0x64, 0x6E))
    } else {
        Stroke::new(1.0, Color32::from_rgb(0x38, 0x38, 0x3C))
    };
    ui.painter()
        .rect(cr, CornerRadius::same(7), bg, border, StrokeKind::Inside);

    paint_text_effect_art(ui.painter(), cr, spec);

    if spec.is_pro {
        let dc = Pos2::new(cr.min.x + 8.5, cr.min.y + 8.5);
        paint_pro_diamond(ui.painter(), dc);
    }

    let star_col = if favorited {
        Color32::from_rgb(0xFF, 0xCC, 0x38)
    } else {
        Color32::from_rgba_unmultiplied(232, 232, 238, 210)
    };
    paint_star_glyph(ui.painter(), star_r.center(), 4.2, star_col, favorited);

    if !downloaded {
        paint_download_badge(ui.painter(), dl_r.center());
    }
}

/// Renders stylized `ART` preview artwork inside an effect card for `Trending` & `Christmas`
/// archetypes (extended across the remaining 9 archetypes in PR 7).
pub(super) fn paint_text_effect_art(painter: &egui::Painter, cr: Rect, spec: &TextEffectSpec) {
    let [fr, fg, fb, fa] = spec.fill_rgba;
    let [sr, sg, sb, sa] = spec.secondary_rgba;
    let [or, og, ob, oa] = spec.outline_rgba;
    let [gr, gg, gb, _] = spec.glow_rgba;
    let fill = Color32::from_rgba_unmultiplied(fr, fg, fb, fa);
    let secondary = Color32::from_rgba_unmultiplied(sr, sg, sb, sa);
    let outline = Color32::from_rgba_unmultiplied(or, og, ob, oa);
    let glow = Color32::from_rgba_unmultiplied(gr, gg, gb, 96);

    let center = Pos2::new(cr.center().x, cr.center().y - 3.0);
    let font = egui::FontId::new(
        (cr.height() * 0.34).clamp(15.0, 22.0),
        egui::FontFamily::Proportional,
    );

    match spec.kind {
        TextEffectStyleKind::GoldGlitter => {
            paint_text_ring(painter, center, &font, "ART", 2.6, glow);
            paint_text_offset(painter, center, Vec2::new(1.2, 1.5), &font, "ART", outline);
            paint_text_ring(painter, center, &font, "ART", 1.1, secondary);
            painter.text(center, egui::Align2::CENTER_CENTER, "ART", font, fill);
            paint_diamond_sparkle(painter, center + Vec2::new(-16.0, -9.5), 4.2, fill);
            paint_diamond_sparkle(painter, center + Vec2::new(16.0, -7.5), 3.4, Color32::WHITE);
            paint_diamond_sparkle(painter, center + Vec2::new(4.0, 8.5), 2.8, secondary);
        }
        TextEffectStyleKind::NeonChrome => {
            paint_text_ring(painter, center, &font, "ART", 3.0, Color32::from_rgba_unmultiplied(gr, gg, gb, 64));
            paint_text_offset(painter, center, Vec2::new(-1.8, -1.2), &font, "ART", outline);
            paint_text_offset(painter, center, Vec2::new(1.8, 1.2), &font, "ART", secondary);
            painter.text(center, egui::Align2::CENTER_CENTER, "ART", font, fill);
            paint_diamond_sparkle(painter, center + Vec2::new(-12.0, -10.5), 3.8, outline);
        }
        TextEffectStyleKind::FireGlow => {
            paint_text_ring(painter, center, &font, "ART", 3.2, Color32::from_rgba_unmultiplied(gr, gg, gb, 84));
            paint_text_ring(painter, center, &font, "ART", 1.7, secondary);
            paint_text_ring(painter, center, &font, "ART", 0.9, outline);
            painter.text(center, egui::Align2::CENTER_CENTER, "ART", font, fill);
            for (dx, dy, r) in [(-11.0, -11.5, 1.4), (0.0, -13.0, 1.1), (12.0, -10.5, 1.3)] {
                painter.circle_filled(center + Vec2::new(dx, dy), r, outline);
            }
        }
        TextEffectStyleKind::RainbowPrism => {
            paint_text_offset(painter, center, Vec2::new(1.6, 1.8), &font, "ART", outline);
            paint_text_ring(painter, center, &font, "ART", 1.5, secondary);
            paint_text_ring(painter, center, &font, "ART", 0.7, fill);
            painter.text(center, egui::Align2::CENTER_CENTER, "ART", font, Color32::WHITE);
        }
        TextEffectStyleKind::NeonGreen => {
            paint_text_ring(painter, center, &font, "ART", 3.0, Color32::from_rgba_unmultiplied(gr, gg, gb, 62));
            paint_text_ring(painter, center, &font, "ART", 1.6, secondary);
            paint_text_ring(painter, center, &font, "ART", 0.8, outline);
            painter.text(center, egui::Align2::CENTER_CENTER, "ART", font, fill);
        }
        TextEffectStyleKind::ComicBlueStar => {
            paint_text_offset(painter, center, Vec2::new(2.0, 2.2), &font, "ART", outline);
            paint_text_ring(painter, center, &font, "ART", 1.3, Color32::WHITE);
            paint_text_offset(painter, center, Vec2::new(0.0, 0.8), &font, "ART", secondary);
            painter.text(center, egui::Align2::CENTER_CENTER, "ART", font, fill);
            paint_diamond_sparkle(painter, center + Vec2::new(17.5, -7.5), 4.6, glow);
        }
        TextEffectStyleKind::CandyCane => {
            paint_text_ring(painter, center, &font, "ART", 2.2, outline);
            paint_text_offset(painter, center, Vec2::new(1.2, 1.5), &font, "ART", secondary);
            painter.text(center, egui::Align2::CENTER_CENTER, "ART", font, fill);
            for dx in [-10.0_f32, 0.0, 10.0] {
                painter.circle_filled(center + Vec2::new(dx, -9.5), 1.3, Color32::WHITE);
            }
        }
        TextEffectStyleKind::SnowGold => {
            paint_text_ring(painter, center, &font, "ART", 2.4, glow);
            paint_text_ring(painter, center, &font, "ART", 1.4, outline);
            paint_text_offset(painter, center, Vec2::new(0.0, -0.7), &font, "ART", secondary);
            painter.text(center, egui::Align2::CENTER_CENTER, "ART", font, fill);
            paint_diamond_sparkle(painter, center + Vec2::new(0.0, -11.5), 3.4, secondary);
        }
        TextEffectStyleKind::RubyFrost => {
            paint_text_ring(painter, center, &font, "ART", 2.8, glow);
            paint_text_ring(painter, center, &font, "ART", 1.5, outline);
            paint_text_ring(painter, center, &font, "ART", 0.7, secondary);
            painter.text(center, egui::Align2::CENTER_CENTER, "ART", font, fill);
            paint_diamond_sparkle(painter, center + Vec2::new(-14.5, -9.5), 3.2, Color32::WHITE);
            paint_diamond_sparkle(painter, center + Vec2::new(15.0, -8.5), 2.8, secondary);
        }
        _ => {
            paint_text_ring(painter, center, &font, "ART", 2.1, glow);
            paint_text_ring(painter, center, &font, "ART", 1.1, outline);
            painter.text(center, egui::Align2::CENTER_CENTER, "ART", font, fill);
        }
    }
}

pub(super) fn paint_text_offset(
    painter: &egui::Painter,
    center: Pos2,
    offset: Vec2,
    font: &egui::FontId,
    text: &str,
    color: Color32,
) {
    painter.text(center + offset, egui::Align2::CENTER_CENTER, text, font.clone(), color);
}

pub(super) fn paint_text_ring(
    painter: &egui::Painter,
    center: Pos2,
    font: &egui::FontId,
    text: &str,
    radius: f32,
    color: Color32,
) {
    for (dx, dy) in [
        (-radius, 0.0),
        (radius, 0.0),
        (0.0, -radius),
        (0.0, radius),
        (-radius * 0.72, -radius * 0.72),
        (radius * 0.72, -radius * 0.72),
        (-radius * 0.72, radius * 0.72),
        (radius * 0.72, radius * 0.72),
    ] {
        painter.text(
            center + Vec2::new(dx, dy),
            egui::Align2::CENTER_CENTER,
            text,
            font.clone(),
            color,
        );
    }
}

pub(super) fn paint_diamond_sparkle(
    painter: &egui::Painter,
    c: Pos2,
    arm: f32,
    color: Color32,
) {
    let w = (arm * 0.28).max(0.8);
    let pts = vec![
        Pos2::new(c.x, c.y - arm),
        Pos2::new(c.x + w, c.y - w),
        Pos2::new(c.x + arm, c.y),
        Pos2::new(c.x + w, c.y + w),
        Pos2::new(c.x, c.y + arm),
        Pos2::new(c.x - w, c.y + w),
        Pos2::new(c.x - arm, c.y),
        Pos2::new(c.x - w, c.y - w),
    ];
    painter.add(egui::Shape::closed_line(pts.clone(), Stroke::new(0.8, color)));
    painter.add(egui::Shape::convex_polygon(
        vec![pts[0], pts[2], pts[4], pts[6]],
        color,
        Stroke::NONE,
    ));
}

fn paint_pro_diamond(painter: &egui::Painter, c: Pos2) {
    let top = Pos2::new(c.x - 2.6, c.y - 3.0);
    let right_t = Pos2::new(c.x + 2.6, c.y - 3.0);
    let right_m = Pos2::new(c.x + 4.4, c.y - 0.6);
    let bot = Pos2::new(c.x, c.y + 4.0);
    let left_m = Pos2::new(c.x - 4.4, c.y - 0.6);
    painter.add(egui::Shape::convex_polygon(
        vec![top, right_t, right_m, bot, left_m],
        Color32::from_rgb(0x9A, 0x6A, 0xFF),
        Stroke::new(0.8, Color32::from_rgb(0xDF, 0xCA, 0xFF)),
    ));
}

fn paint_download_badge(painter: &egui::Painter, c: Pos2) {
    let stroke = Stroke::new(1.2, Color32::from_rgba_unmultiplied(232, 232, 238, 220));
    painter.line_segment(
        [Pos2::new(c.x, c.y - 3.4), Pos2::new(c.x, c.y + 1.4)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(c.x - 2.5, c.y - 0.8), Pos2::new(c.x, c.y + 1.7)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(c.x + 2.5, c.y - 0.8), Pos2::new(c.x, c.y + 1.7)],
        stroke,
    );
    painter.line_segment(
        [Pos2::new(c.x - 3.2, c.y + 3.4), Pos2::new(c.x + 3.2, c.y + 3.4)],
        stroke,
    );
}

pub(super) fn paint_search_loupe(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    color: Color32,
) {
    let c = Pos2::new(center.x - 1.0, center.y - 1.0);
    painter.circle_stroke(c, radius * 0.72, Stroke::new(1.3, color));
    let handle_dir = Vec2::new(0.707, 0.707);
    painter.line_segment(
        [c + handle_dir * (radius * 0.68), c + handle_dir * (radius * 1.45)],
        Stroke::new(1.4, color),
    );
}

pub(super) fn paint_commercial_funnel(painter: &egui::Painter, center: Pos2, color: Color32) {
    let pts = vec![
        Pos2::new(center.x - 5.2, center.y - 4.2),
        Pos2::new(center.x + 1.8, center.y - 4.2),
        Pos2::new(center.x - 0.8, center.y - 0.5),
        Pos2::new(center.x - 0.8, center.y + 4.4),
        Pos2::new(center.x - 2.6, center.y + 3.2),
        Pos2::new(center.x - 2.6, center.y - 0.5),
    ];
    painter.add(egui::Shape::closed_line(pts, Stroke::new(1.15, color)));
    // Small horizontal lines badge (`≡`) to the bottom-right of funnel matching CapCut 10.0 `f_039`.
    for row in 0..3 {
        let y = center.y + (row as f32 - 0.5) * 2.4;
        painter.line_segment(
            [Pos2::new(center.x + 1.6, y), Pos2::new(center.x + 5.2, y)],
            Stroke::new(1.15, color),
        );
    }
}

pub(super) fn paint_drawer_chevron(
    painter: &egui::Painter,
    center: Pos2,
    pointing_up: bool,
    color: Color32,
) {
    let sign = if pointing_up { -1.0 } else { 1.0 };
    let pts = vec![
        Pos2::new(center.x - 3.6, center.y - 1.8 * sign),
        Pos2::new(center.x + 3.6, center.y - 1.8 * sign),
        Pos2::new(center.x, center.y + 2.4 * sign),
    ];
    painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

pub(super) fn paint_star_glyph(
    painter: &egui::Painter,
    center: Pos2,
    outer_r: f32,
    color: Color32,
    filled: bool,
) {
    let inner_r = outer_r * 0.45;
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        let ang = -std::f32::consts::FRAC_PI_2 + (i as f32) * (std::f32::consts::PI / 5.0);
        pts.push(Pos2::new(center.x + r * ang.cos(), center.y + r * ang.sin()));
    }
    if filled {
        painter.add(egui::Shape::closed_line(pts.clone(), Stroke::new(1.0, color)));
        for tri_i in 0..5 {
            let a = pts[(tri_i * 2) % 10];
            let b = pts[(tri_i * 2 + 1) % 10];
            let p = pts[(tri_i * 2 + 9) % 10];
            painter.add(egui::Shape::convex_polygon(
                vec![center, p, a, b],
                color,
                Stroke::NONE,
            ));
        }
    } else {
        painter.add(egui::Shape::closed_line(pts, Stroke::new(1.15, color)));
    }
}

fn paint_empty_favorites_state(
    ui: &mut egui::Ui,
    body_rect: Rect,
    cleartype_text: &mut ClearTypeTextCache,
    panel_bg: Color32,
    message: &str,
) {
    let c = Pos2::new(body_rect.center().x, body_rect.center().y - 12.0);
    let icon_col = Color32::from_rgb(0x62, 0x62, 0x6A);
    let box_r = Rect::from_center_size(Pos2::new(c.x, c.y - 10.0), Vec2::new(22.0, 20.0));
    ui.painter().rect_stroke(
        box_r,
        CornerRadius::same(3),
        Stroke::new(1.4, icon_col),
        StrokeKind::Inside,
    );
    ui.painter().line_segment(
        [
            Pos2::new(box_r.min.x + 1.0, box_r.min.y + 5.0),
            Pos2::new(box_r.max.x - 1.0, box_r.min.y + 5.0),
        ],
        Stroke::new(1.3, icon_col),
    );
    paint_star_glyph(
        ui.painter(),
        Pos2::new(c.x, box_r.center().y + 2.5),
        4.2,
        icon_col,
        true,
    );
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(c.x.round(), (c.y + 18.0).round()),
        message,
        11.0,
        CtWeight::Regular,
        Color32::from_rgb(0x78, 0x78, 0x80),
        panel_bg,
    );
}
