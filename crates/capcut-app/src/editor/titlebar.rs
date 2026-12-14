use super::*;

/// CapCut 10.0 `Share project` modal dialog opened from the Editor titlebar `Share` button.
pub(super) fn show_share_project_dialog(
    ui: &mut egui::Ui,
    parent_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    if !ui_state.share_dialog_open {
        return;
    }
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.share_dialog_open = false;
        return;
    }

    let now = ui.input(|i| i.time);
    egui::Area::new(egui::Id::NULL.with("ed_share_backdrop"))
        .order(egui::Order::Middle)
        .fixed_pos(parent_rect.min)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (brect, _) = ui.allocate_exact_size(parent_rect.size(), Sense::click());
            ui.painter().rect_filled(
                brect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(0, 0, 0, 120),
            );
        });

    let modal_w = 520.0;
    let modal_h = 376.0;
    let modal_pos = Pos2::new(
        (parent_rect.center().x - modal_w * 0.5).round(),
        (parent_rect.center().y - modal_h * 0.5).round(),
    );
    let modal_bg = Color32::from_rgb(0x26, 0x26, 0x26);
    let divider_c = Color32::from_rgb(0x1C, 0x1C, 0x1E);

    egui::Area::new(egui::Id::NULL.with("ed_share_project_dialog"))
        .order(egui::Order::Foreground)
        .fixed_pos(modal_pos)
        .constrain(false)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(modal_w, modal_h), Sense::hover());
            let shadow = egui::Shadow {
                offset: [0, 8],
                blur: 24,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 160),
            };
            ui.painter().add(shadow.as_shape(rect, CornerRadius::same(8)));
            ui.painter().rect_filled(rect, CornerRadius::same(8), modal_bg);
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(8),
                Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3A, 0x3D)),
                StrokeKind::Inside,
            );

            // Titlebar (`36px`)
            let title_h = 36.0;
            let title_rect = Rect::from_min_size(rect.min, Vec2::new(modal_w, title_h));
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(rect.min.x + 16.0, title_rect.center().y.round()),
                "Share project",
                12.5,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_PRIMARY),
                modal_bg,
            );
            ui.painter().hline(
                rect.min.x..=rect.max.x,
                rect.min.y + title_h,
                Stroke::new(1.0, divider_c),
            );

            // Left portrait preview thumbnail
            let thumb_rect = Rect::from_min_size(
                Pos2::new(rect.min.x + 36.0, rect.min.y + title_h + 18.0),
                Vec2::new(136.0, 244.0),
            );
            ui.painter().rect_filled(thumb_rect, CornerRadius::same(4), Color32::from_rgb(0x14, 0x14, 0x16));
            if let Some(first_clip) = state.timeline_clips.first() {
                if let Some(tex) = ui_state.media_textures.get(&first_clip.media_id) {
                    ui.painter().image(
                        tex.id(),
                        thumb_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
            }

            // Right form fields (`Name`, `Space`)
            let label_x = rect.min.x + 220.0;
            let field_x = rect.min.x + 276.0;
            let field_w = rect.max.x - 24.0 - field_x;
            let row1_y = rect.min.y + title_h + 24.0;
            let row2_y = row1_y + 42.0;

            let label_c = Color32::from_rgb(0xB4, 0xB4, 0xB8);
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(label_x, row1_y + 14.0),
                "Name",
                11.5,
                CtWeight::Regular,
                label_c,
                modal_bg,
            );
            let name_rect = Rect::from_min_size(Pos2::new(field_x, row1_y), Vec2::new(field_w, 28.0));
            let field_bg = Color32::from_rgb(0x33, 0x33, 0x36);
            ui.painter().rect_filled(name_rect, CornerRadius::same(6), field_bg);
            ui.scope_builder(egui::UiBuilder::new().max_rect(name_rect.shrink2(Vec2::new(8.0, 4.0))), |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut ui_state.share_name_draft)
                        .frame(egui::Frame::NONE)
                        .text_color(Color32::WHITE)
                        .font(FontId::new(11.5, FontFamily::Proportional)),
                );
            });

            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(label_x, row2_y + 14.0),
                "Space",
                11.5,
                CtWeight::Regular,
                label_c,
                modal_bg,
            );
            let space_rect = Rect::from_min_size(Pos2::new(field_x, row2_y), Vec2::new(field_w, 28.0));
            let space_resp = ui.interact(space_rect, egui::Id::NULL.with("ed_share_space_btn"), Sense::click());
            let space_bg = if space_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x3D, 0x3D, 0x41)
            } else {
                field_bg
            };
            ui.painter().rect_filled(space_rect, CornerRadius::same(6), space_bg);
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(space_rect.min.x + 10.0, space_rect.center().y.round()),
                "doa ibu778 ruang",
                11.5,
                CtWeight::Regular,
                Color32::WHITE,
                space_bg,
            );
            paint_small_chevron(
                ui.painter(),
                Pos2::new(space_rect.max.x - 12.0, space_rect.center().y.round()),
                ui_state.share_space_menu_open,
                if ui_state.share_space_menu_open {
                    Color32::WHITE
                } else {
                    Color32::from_rgb(0x9E, 0x9E, 0x9E)
                },
            );
            if space_resp.clicked() {
                ui_state.share_space_menu_open = !ui_state.share_space_menu_open;
            }

            if ui_state.share_space_menu_open {
                let menu_w = 196.0;
                let menu_h = 92.0;
                let menu_rect = Rect::from_min_size(
                    Pos2::new(label_x, space_rect.max.y + 8.0),
                    Vec2::new(menu_w, menu_h),
                );
                let close_on_outside = ui.input(|i| {
                    i.key_pressed(egui::Key::Escape)
                        || (i.pointer.primary_clicked()
                            && i.pointer
                                .interact_pos()
                                .is_some_and(|p| !menu_rect.contains(p) && !space_rect.contains(p)))
                });
                egui::Area::new(egui::Id::NULL.with("ed_share_space_popup"))
                    .order(egui::Order::Debug)
                    .fixed_pos(menu_rect.min)
                    .constrain(false)
                    .interactable(true)
                    .show(ui.ctx(), |ui| {
                        let (mrect, _) = ui.allocate_exact_size(menu_rect.size(), Sense::hover());
                        let mbg = Color32::from_rgb(0x28, 0x28, 0x2A);
                        let shadow = egui::Shadow {
                            offset: [0, 8],
                            blur: 20,
                            spread: 0,
                            color: Color32::from_rgba_unmultiplied(0, 0, 0, 150),
                        };
                        ui.painter().add(shadow.as_shape(mrect, CornerRadius::same(8)));
                        ui.painter().rect_filled(mrect, CornerRadius::same(8), mbg);
                        ui.painter().rect_stroke(
                            mrect,
                            CornerRadius::same(8),
                            Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3A, 0x3E)),
                            StrokeKind::Inside,
                        );

                        let row1 = Rect::from_min_size(
                            Pos2::new(mrect.min.x + 6.0, mrect.min.y + 10.0),
                            Vec2::new(menu_w - 12.0, 34.0),
                        );
                        let row2 = Rect::from_min_size(
                            Pos2::new(mrect.min.x + 6.0, mrect.min.y + 48.0),
                            Vec2::new(menu_w - 12.0, 34.0),
                        );

                        let r1_resp = ui.interact(row1, egui::Id::NULL.with("ed_share_sp_1"), Sense::click());
                        let r1_bg = if r1_resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            Color32::from_rgb(0x36, 0x36, 0x39)
                        } else {
                            mbg
                        };
                        if r1_resp.hovered() {
                            ui.painter().rect_filled(row1, CornerRadius::same(6), r1_bg);
                        }
                        // Cyan checkmark
                        let ck_c = Pos2::new(row1.min.x + 18.0, row1.center().y.round());
                        ui.painter().line_segment(
                            [Pos2::new(ck_c.x - 4.0, ck_c.y), Pos2::new(ck_c.x - 1.0, ck_c.y + 3.0)],
                            Stroke::new(1.7, rgb(EditorPalette::BRAND_CYAN)),
                        );
                        ui.painter().line_segment(
                            [Pos2::new(ck_c.x - 1.0, ck_c.y + 3.0), Pos2::new(ck_c.x + 4.5, ck_c.y - 3.5)],
                            Stroke::new(1.7, rgb(EditorPalette::BRAND_CYAN)),
                        );
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(row1.min.x + 36.0, row1.center().y.round()),
                            "doa ibu778 ruang",
                            11.5,
                            CtWeight::Regular,
                            Color32::WHITE,
                            r1_bg,
                        );
                        if r1_resp.clicked() {
                            ui_state.share_space_menu_open = false;
                        }

                        let r2_resp = ui.interact(row2, egui::Id::NULL.with("ed_share_sp_2"), Sense::click());
                        let r2_bg = if r2_resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            Color32::from_rgb(0x36, 0x36, 0x39)
                        } else {
                            mbg
                        };
                        if r2_resp.hovered() {
                            ui.painter().rect_filled(row2, CornerRadius::same(6), r2_bg);
                        }
                        let plus_c = Pos2::new(row2.min.x + 18.0, row2.center().y.round());
                        ui.painter().circle_filled(plus_c, 7.5, Color32::from_rgb(0x4A, 0x4A, 0x4E));
                        ui.painter().line_segment(
                            [Pos2::new(plus_c.x - 3.5, plus_c.y), Pos2::new(plus_c.x + 3.5, plus_c.y)],
                            Stroke::new(1.4, Color32::WHITE),
                        );
                        ui.painter().line_segment(
                            [Pos2::new(plus_c.x, plus_c.y - 3.5), Pos2::new(plus_c.x, plus_c.y + 3.5)],
                            Stroke::new(1.4, Color32::WHITE),
                        );
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(row2.min.x + 36.0, row2.center().y.round()),
                            "Create space",
                            11.5,
                            CtWeight::Regular,
                            Color32::WHITE,
                            r2_bg,
                        );
                        if r2_resp.clicked() {
                            ui_state.share_space_menu_open = false;
                            ui_state.show_toast("Create space ready", now);
                        }
                    });
                if close_on_outside {
                    ui_state.share_space_menu_open = false;
                }
            }

            // Footer (`44px`)
            let footer_h = 44.0;
            let footer_top = rect.max.y - footer_h;
            ui.painter().hline(
                rect.min.x..=rect.max.x,
                footer_top,
                Stroke::new(1.0, divider_c),
            );
            let dur_secs = state.timeline_duration_secs().round() as u64;
            let est_mb = ((dur_secs as f64) * 0.85).max(1.0).round() as u64;
            let meta_text = format!("Duration: {dur_secs}s | Size: about {est_mb} MB");
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(rect.min.x + 16.0, (footer_top + footer_h * 0.5).round()),
                &meta_text,
                11.0,
                CtWeight::Regular,
                Color32::from_rgb(0x9E, 0x9E, 0x9E),
                modal_bg,
            );

            let cancel_rect = Rect::from_min_size(
                Pos2::new(rect.max.x - 16.0 - 68.0, (footer_top + 9.0).round()),
                Vec2::new(68.0, 26.0),
            );
            let create_rect = Rect::from_min_size(
                Pos2::new(cancel_rect.min.x - 8.0 - 78.0, (footer_top + 9.0).round()),
                Vec2::new(78.0, 26.0),
            );

            let create_resp = ui.interact(create_rect, egui::Id::NULL.with("ed_share_create"), Sense::click());
            let create_bg = if create_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                rgb(EditorPalette::BRAND_CYAN_HOVER)
            } else {
                rgb(EditorPalette::BRAND_CYAN)
            };
            ui.painter().rect_filled(create_rect, CornerRadius::same(4), create_bg);
            cleartype_text.paint_center_w(
                ui,
                create_rect.center().round(),
                "Create link",
                11.5,
                CtWeight::SemiBold,
                Color32::WHITE,
                create_bg,
            );
            if create_resp.clicked() {
                ui_state.share_dialog_open = false;
                ui_state.show_toast("Share link created", now);
            }

            let cancel_resp = ui.interact(cancel_rect, egui::Id::NULL.with("ed_share_cancel"), Sense::click());
            let cancel_bg = if cancel_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x5C, 0x5C, 0x60)
            } else {
                Color32::from_rgb(0x4F, 0x4F, 0x4F)
            };
            ui.painter().rect_filled(cancel_rect, CornerRadius::same(4), cancel_bg);
            cleartype_text.paint_center_w(
                ui,
                cancel_rect.center().round(),
                "Cancel",
                11.5,
                CtWeight::SemiBold,
                Color32::WHITE,
                cancel_bg,
            );
            if cancel_resp.clicked() {
                ui_state.share_dialog_open = false;
            }
        });
}

#[allow(clippy::too_many_arguments)]
pub(super) fn show_title_bar(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    brand_mark: Option<&egui::TextureHandle>,
    sidebar_icons: &SidebarIconTextures,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    is_maximized: bool,
    command: &mut Option<EditorCommand>,
) {
    let bg = rgb(EditorPalette::WINDOW_BG);
    let cy = rect.center().y.round();
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);

    // Background drag strip for moving / double-click maximizing the frameless window.
    let drag_resp = ui.interact(
        rect,
        egui::Id::NULL.with("editor_titlebar_drag"),
        Sense::click_and_drag(),
    );
    if drag_resp.double_clicked() {
        ui.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
    } else if drag_resp.drag_started_by(egui::PointerButton::Primary) {
        ui.send_viewport_cmd(ViewportCommand::StartDrag);
    }

    // --- LEFT CLUSTER: AlurStudio logo + wordmark + `Menu v` button ---
    let left_x = (rect.min.x + 12.0).round();
    let logo_size = Vec2::new(16.0, 15.0);
    let logo_rect = Rect::from_min_size(
        Pos2::new(left_x, (cy - logo_size.y * 0.5).round()),
        logo_size,
    );
    let brand_fg = rgb(EditorPalette::TEXT_PRIMARY);
    if let Some(tex) = brand_mark {
        ui.painter().image(tex.id(), logo_rect, uv, brand_fg);
    } else {
        icons::draw_fallback_brand_mark(ui.painter(), logo_rect, brand_fg);
    }
    let wordmark_x = (logo_rect.max.x + 5.0).round();
    let wordmark_galley = ui.painter().layout_no_wrap(
        APP_NAME.to_owned(),
        FontId::new(12.5, FontFamily::Name(BRAND_FONT_FAMILY.into())),
        brand_fg,
    );
    let wordmark_w = wordmark_galley.size().x;
    ui.painter().text(
        Pos2::new(wordmark_x, cy),
        Align2::LEFT_CENTER,
        APP_NAME,
        FontId::new(12.5, FontFamily::Name(BRAND_FONT_FAMILY.into())),
        brand_fg,
    );

    // `Menu v` button (`MainWindowStyleTitleBar.qml`: height 22, min width 56, radius 4, fill `#333336`).
    let menu_x = (wordmark_x + wordmark_w + 14.0).round();
    let menu_rect = Rect::from_min_size(
        Pos2::new(menu_x, (cy - 11.0).round()),
        Vec2::new(56.0, 22.0),
    );
    let menu_resp = ui.interact(menu_rect, egui::Id::NULL.with("ed_menu_btn"), Sense::click());
    let menu_bg = if ui_state.menu_open || menu_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::BUTTON_HOVER)
    } else {
        rgb(EditorPalette::BUTTON_BG)
    };
    ui.painter().rect_filled(menu_rect, CornerRadius::same(4), menu_bg);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((menu_rect.min.x + 8.0).round(), cy),
        "Menu",
        11.0,
        CtWeight::SemiBold,
        rgb(EditorPalette::TEXT_PRIMARY),
        menu_bg,
    );
    let menu_arrow_tex = if ui_state.menu_open {
        &editor_icons.menu_arrow_up
    } else {
        &editor_icons.menu_arrow_down
    };
    ui.painter().image(
        menu_arrow_tex.id(),
        Rect::from_min_size(
            Pos2::new((menu_rect.max.x - 15.0).round(), (cy - 3.5).round()),
            Vec2::new(10.0, 7.0),
        ),
        uv,
        Color32::from_rgb(0xC8, 0xC8, 0xCE),
    );
    if menu_resp.clicked() {
        ui_state.menu_open = !ui_state.menu_open;
        ui_state.main_menu_submenu = None;
        ui_state.layout_menu_open = false;
    }

    // Auto-saved indicator (`Auto saved: HH:MM:SS`) next to `Menu v` after importing media.
    if let Some(ref saved_hms) = state.auto_saved_time {
        let chk_center = Pos2::new((menu_rect.max.x + 18.0).round(), cy);
        ui.painter()
            .circle_filled(chk_center, 6.0, rgb(EditorPalette::BRAND_CYAN));
        ui.painter().line_segment(
            [
                Pos2::new(chk_center.x - 2.6, chk_center.y + 0.1),
                Pos2::new(chk_center.x - 0.7, chk_center.y + 2.1),
            ],
            Stroke::new(1.3, Color32::from_rgb(0x18, 0x1A, 0x1D)),
        );
        ui.painter().line_segment(
            [
                Pos2::new(chk_center.x - 0.7, chk_center.y + 2.1),
                Pos2::new(chk_center.x + 2.9, chk_center.y - 2.0),
            ],
            Stroke::new(1.3, Color32::from_rgb(0x18, 0x1A, 0x1D)),
        );
        let saved_label = format!("Auto saved: {saved_hms}");
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((chk_center.x + 10.0).round(), cy),
            &saved_label,
            10.5,
            CtWeight::Regular,
            Color32::from_rgb(0x8A, 0x8C, 0x92),
            bg,
        );
    }

    // --- CENTER AREA: Editable project title (`1211`) ---
    let center_x = rect.center().x.round();
    if ui_state.editing_title {
        let edit_w = 140.0;
        let edit_rect = Rect::from_center_size(Pos2::new(center_x, cy), Vec2::new(edit_w, 22.0));
        ui.painter().rect(
            edit_rect,
            CornerRadius::same(4),
            Color32::from_rgb(0x2B, 0x2B, 0x2F),
            Stroke::new(1.0, rgb(EditorPalette::BRAND_CYAN)),
            StrokeKind::Inside,
        );
        let mut child_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(edit_rect.shrink2(Vec2::new(6.0, 2.0))),
        );
        let te = egui::TextEdit::singleline(&mut ui_state.title_draft)
            .frame(egui::Frame::NONE)
            .align(egui::Align2::CENTER_CENTER)
            .font(FontId::new(11.5, FontFamily::Proportional))
            .text_color(Color32::WHITE);
        let resp = child_ui.add(te);
        if !resp.has_focus() {
            resp.request_focus();
        }
        let commit = ui.input(|i| i.key_pressed(egui::Key::Enter))
            || (ui.input(|i| i.pointer.primary_pressed())
                && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| !edit_rect.contains(p)));
        let cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if commit {
            state.rename_project(&ui_state.title_draft);
            ui_state.editing_title = false;
        } else if cancel {
            ui_state.editing_title = false;
        }
    } else {
        let title_w = cleartype_text
            .measure_width(
                ui,
                &state.details.name,
                11.5,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_PRIMARY),
                bg,
            )
            .clamp(24.0, 160.0);
        let title_rect = Rect::from_center_size(Pos2::new(center_x, cy), Vec2::new(title_w + 14.0, 22.0));
        let title_resp = ui.interact(title_rect, egui::Id::NULL.with("ed_title_label"), Sense::click());
        let title_fg = if title_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::Text);
            Color32::WHITE
        } else {
            rgb(EditorPalette::TEXT_PRIMARY)
        };
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(center_x, cy),
            &state.details.name,
            11.5,
            CtWeight::SemiBold,
            title_fg,
            bg,
        );
        if title_resp.clicked() {
            ui_state.editing_title = true;
            ui_state.title_draft = state.details.name.clone();
        }
    }

    // --- RIGHT CLUSTER: [Layout v] [Shortcuts] [Pro] [+ 500] [Share] [Export] | [-] [□] [×] ---
    // `WinTitleBarButtons.qml` + `LVWindow.qml`: `32×32`, `spacing: 0`, `radius: 6`, `rightMargin: 2` (1px inside border).
    let mut cursor_x = (rect.max.x - 2.0).round();

    // 1. Windows controls (`32×32`, `spacing: 0`, exact CapCut `WinTitleBarButtons.qml`).
    let win_btn_sz = 32.0;
    let win_top = (cy - win_btn_sz * 0.5).round();
    for (idx, control) in [
        WindowControlAction::Close,
        WindowControlAction::ToggleMaximize,
        WindowControlAction::Minimize,
    ]
    .into_iter()
    .enumerate()
    {
        let btn_rect = Rect::from_min_size(
            Pos2::new(cursor_x - win_btn_sz, win_top),
            Vec2::splat(win_btn_sz),
        );
        cursor_x = btn_rect.min.x;

        let resp = ui.interact(
            btn_rect,
            egui::Id::NULL.with(("ed_win_ctrl", idx)),
            Sense::click(),
        );
        let is_close = matches!(control, WindowControlAction::Close);
        if resp.is_pointer_button_down_on() {
            let fill = if is_close {
                Color32::from_rgb(0x45, 0x0B, 0x0B)
            } else {
                Color32::from_rgba_unmultiplied(0, 0, 0, 230)
            };
            ui.painter().rect_filled(btn_rect, CornerRadius::same(6), fill);
        } else if resp.hovered() {
            let fill = if is_close {
                Color32::from_rgb(0xAE, 0x1C, 0x1C)
            } else {
                // `LVColor.Alpha9W` (`rgba(255,255,255,0.09)`) over `#1C1C1C` => `#303030`.
                Color32::from_rgba_unmultiplied(255, 255, 255, 23)
            };
            ui.painter().rect_filled(btn_rect, CornerRadius::same(6), fill);
        }
        let tex = match control {
            WindowControlAction::Minimize => &sidebar_icons.header_win_minimize,
            WindowControlAction::ToggleMaximize if is_maximized => &sidebar_icons.header_win_restore,
            WindowControlAction::ToggleMaximize => &sidebar_icons.header_win_maximize,
            WindowControlAction::Close => &sidebar_icons.header_win_close,
        };
        ui.painter().image(tex.id(), btn_rect, uv, Color32::WHITE);
        if resp.clicked() {
            match control {
                WindowControlAction::Minimize => ui.send_viewport_cmd(ViewportCommand::Minimized(true)),
                WindowControlAction::ToggleMaximize => {
                    ui.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized))
                }
                WindowControlAction::Close => ui.send_viewport_cmd(ViewportCommand::Close),
            }
        }
    }

    // Subtle 1×12 vertical `SplitLine` (`MainWindowStyleTitleBar.qml` L1411, L2029) `16px` left of Minimize (`titleBarRightEdge` + margins).
    cursor_x -= 16.0;
    ui.painter().rect_filled(
        Rect::from_min_size(Pos2::new(cursor_x, (cy - 6.0).round()), Vec2::new(1.0, 12.0)),
        CornerRadius::ZERO,
        Color32::from_rgb(0x38, 0x38, 0x3C),
    );
    cursor_x -= 8.0;

    // 2. Cyan `Export` button (`VEShellButton_primary`: `66×22`, `radius: 4`, `#00C1CD`, `20×20` icon).
    let export_w = 66.0;
    let export_rect = Rect::from_min_size(
        Pos2::new(cursor_x - export_w, (cy - 11.0).round()),
        Vec2::new(export_w, 22.0),
    );
    cursor_x = export_rect.min.x - 8.0;
    let export_resp = ui.interact(export_rect, egui::Id::NULL.with("ed_export_btn"), Sense::click());
    let export_bg = if export_resp.is_pointer_button_down_on() {
        rgb(EditorPalette::BRAND_CYAN_PRESSED)
    } else if export_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::BRAND_CYAN_HOVER)
    } else {
        rgb(EditorPalette::BRAND_CYAN)
    };
    ui.painter().rect_filled(export_rect, CornerRadius::same(4), export_bg);
    ui.painter().image(
        editor_icons.export.id(),
        Rect::from_min_size(
            Pos2::new((export_rect.min.x + 4.0).round(), (cy - 10.0).round()),
            Vec2::splat(20.0),
        ),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((export_rect.min.x + 26.0).round(), (cy - 1.0).round()),
        "Export",
        11.0,
        CtWeight::SemiBold,
        Color32::WHITE,
        export_bg,
    );
    if export_resp.clicked() {
        ui_state.show_toast("Export requires media on the timeline", now);
    }

    // 3. `Share` button (`CCReviewShareButton`: `62×22`, `radius: 4`, `Fill_Button_Level3` `#4F4F4F`, `20×20` icon).
    let share_w = 62.0;
    let share_rect = Rect::from_min_size(
        Pos2::new(cursor_x - share_w, (cy - 11.0).round()),
        Vec2::new(share_w, 22.0),
    );
    cursor_x = share_rect.min.x - 8.0;
    let share_resp = ui.interact(share_rect, egui::Id::NULL.with("ed_share_btn"), Sense::click());
    let share_bg = if share_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::TITLEBAR_PILL_HOVER)
    } else {
        rgb(EditorPalette::TITLEBAR_PILL_BG)
    };
    ui.painter().rect_filled(share_rect, CornerRadius::same(4), share_bg);
    ui.painter().image(
        editor_icons.share.id(),
        Rect::from_min_size(
            Pos2::new((share_rect.min.x + 4.0).round(), (cy - 10.0).round()),
            Vec2::splat(20.0),
        ),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((share_rect.min.x + 26.0).round(), (cy - 1.0).round()),
        "Share",
        11.0,
        CtWeight::Medium,
        Color32::WHITE,
        share_bg,
    );
    if share_resp.clicked() {
        ui_state.share_name_draft = state.details.name.clone();
        ui_state.share_space_menu_open = false;
        ui_state.share_dialog_open = true;
    }

    // 4. `+ 500` credits pill (`CreditsIconButton`: `49×22`, `radius: 6`, `Fill_Button_Level3` `#4F4F4F`).
    let credits_text = state.credits_balance.to_string();
    let credits_tw = cleartype_text.measure_width(
        ui,
        &credits_text,
        12.0,
        CtWeight::Medium,
        Color32::WHITE,
        rgb(EditorPalette::TITLEBAR_PILL_BG),
    );
    let credits_w = (12.0 + 12.0 + 3.0 + credits_tw).round().max(49.0);
    let credits_rect = Rect::from_min_size(
        Pos2::new(cursor_x - credits_w, (cy - 11.0).round()),
        Vec2::new(credits_w, 22.0),
    );
    cursor_x = credits_rect.min.x - 8.0;
    let credits_resp = ui.interact(credits_rect, egui::Id::NULL.with("ed_credits_btn"), Sense::click());
    let credits_hovered = credits_resp.hovered();
    let credits_bg = if credits_hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::TITLEBAR_PILL_HOVER)
    } else {
        rgb(EditorPalette::TITLEBAR_PILL_BG)
    };
    ui.painter().rect_filled(credits_rect, CornerRadius::same(6), credits_bg);
    ui.painter().image(
        editor_icons.credits_star.id(),
        Rect::from_min_size(
            Pos2::new((credits_rect.min.x + 7.0).round(), (cy - 5.0).round()),
            Vec2::splat(10.0),
        ),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((credits_rect.min.x + 20.0).round(), cy),
        &credits_text,
        12.0,
        CtWeight::Medium,
        Color32::WHITE,
        credits_bg,
    );
    if credits_resp.clicked() {
        ui_state.credits_popup_open = false;
        ui_state.credits_popup_close_at = None;
        ui_state.show_toast(format!("Remaining credits: {}", state.credits_balance), now);
    } else if credits_hovered
        && !ui_state.menu_open
        && !ui_state.layout_menu_open
        && !ui_state.share_dialog_open
        && !ui_state.shortcuts_dialog_open
    {
        ui_state.credits_popup_open = true;
        ui_state.credits_popup_close_at = None;
    }

    // 5. `Pro` subscribed pill (`MainTitleSubscribeView.qml` + `svip_text_subscribed_tag.svg`: `50×22`, `r=6`, `#4F4F4F`, `8 + 34 + 8`).
    let pro_w = 50.0;
    let pro_rect = Rect::from_min_size(
        Pos2::new(cursor_x - pro_w, (cy - 11.0).round()),
        Vec2::new(pro_w, 22.0),
    );
    cursor_x = pro_rect.min.x - 8.0;
    let pro_resp = ui.interact(pro_rect, egui::Id::NULL.with("ed_pro_btn"), Sense::click());
    let pro_bg = if pro_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::TITLEBAR_PILL_HOVER)
    } else {
        rgb(EditorPalette::TITLEBAR_PILL_BG)
    };
    ui.painter().rect_filled(pro_rect, CornerRadius::same(6), pro_bg);
    ui.painter().image(
        editor_icons.pro_diamond.id(),
        Rect::from_min_size(
            Pos2::new((pro_rect.min.x + 8.0).round(), (cy - 7.0).round()),
            Vec2::new(34.0, 14.0),
        ),
        uv,
        Color32::WHITE,
    );

    // 6. Keyboard shortcuts icon (`ShortCutButton` in `MainWindowStyleTitleBar.qml` L2035: `btn_help.svg` `22×22` -> `18×14` visible).
    let sc_rect = Rect::from_min_size(
        Pos2::new(cursor_x - 22.0, (cy - 11.0).round()),
        Vec2::splat(22.0),
    );
    cursor_x = sc_rect.min.x - 8.0;
    let sc_resp = ui.interact(sc_rect, egui::Id::NULL.with("ed_shortcut_btn"), Sense::click());
    let sc_tint = if sc_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(
            sc_rect,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(255, 255, 255, 18),
        );
        Color32::from_rgb(0xE8, 0xE8, 0xEC)
    } else {
        Color32::WHITE
    };
    ui.painter().image(
        editor_icons.shortcut_keyboard.id(),
        sc_rect,
        uv,
        sc_tint,
    );
    if sc_resp.hovered() {
        sc_resp.clone().on_hover_text("Shortcuts");
    }
    if sc_resp.clicked() {
        ui_state.shortcuts_draft = None;
        ui_state.shortcuts_dialog_open = true;
    }

    // 7. Layout switcher icon + dropdown chevron (`LayoutItem` in `MainWindowStyleTitleBar.qml` L1732, L1787, L1822):
    //    `Layout.preferredWidth: 30` (8px left of `ShortCutButton`), `layout_entry_btn.svg` `22×22` + `2px` + `arrow_down.svg` `12×7`.
    let layout_origin_x = (cursor_x - 30.0).round();
    let layout_rect = Rect::from_min_size(
        Pos2::new(layout_origin_x, (cy - 11.0).round()),
        Vec2::new(36.0, 22.0),
    );
    let layout_resp = ui.interact(layout_rect, egui::Id::NULL.with("ed_layout_btn"), Sense::click());
    if layout_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        if !ui_state.layout_menu_open {
            ui.painter().rect_filled(
                layout_rect,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(255, 255, 255, 16),
            );
        }
    }
    // CapCut 9.9 keeps `layout_entry_btn.svg` in neutral `#949494` while the Layout menu is open,
    // brightening only on direct pointer hover; the chevron flips to `arrow_up.svg` (`#979797`).
    let layout_icon_tex = if layout_resp.hovered() && !ui_state.layout_menu_open {
        &editor_icons.layout_btn_active
    } else {
        &editor_icons.layout_btn
    };
    let layout_arrow_tex = if ui_state.layout_menu_open {
        &editor_icons.layout_arrow_up
    } else {
        &editor_icons.layout_arrow_down
    };
    ui.painter().image(
        layout_icon_tex.id(),
        Rect::from_min_size(
            Pos2::new(layout_origin_x, (cy - 11.0).round()),
            Vec2::splat(22.0),
        ),
        uv,
        Color32::WHITE,
    );
    ui.painter().image(
        layout_arrow_tex.id(),
        Rect::from_min_size(
            Pos2::new(layout_origin_x + 24.0, (cy - 3.5).round()),
            Vec2::new(12.0, 7.0),
        ),
        uv,
        Color32::WHITE,
    );
    if layout_resp.clicked() {
        ui_state.layout_menu_open = !ui_state.layout_menu_open;
        ui_state.menu_open = false;
    }

    // Popups anchored to titlebar buttons.
    if ui_state.menu_open {
        ui_state.credits_popup_open = false;
        show_main_menu_popup(ui, menu_rect, state, ui_state, editor_icons, cleartype_text, command);
    }
    if ui_state.layout_menu_open {
        ui_state.credits_popup_open = false;
        show_layout_menu_popup(ui, rect, layout_rect, state, ui_state, editor_icons, cleartype_text);
    }
    if ui_state.credits_popup_open {
        show_credits_popup(
            ui,
            rect,
            credits_rect,
            credits_hovered,
            state,
            ui_state,
            editor_icons,
            cleartype_text,
            now,
        );
    }
}

/// CapCut 10.0 `MainWindowStyleTitleBar.qml:2323-2621` hover Credits breakdown popover (`306px` wide,
/// `#2F2F2F` `Fill_Background_Level4`, `radius: 8`, `16px` margins/spacing, `200ms` close grace timer).
#[allow(clippy::too_many_arguments)]
pub(super) fn show_credits_popup(
    ui: &egui::Ui,
    titlebar_rect: Rect,
    credits_rect: Rect,
    trigger_hovered: bool,
    state: &EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    now: f64,
) {
    const POPUP_W: f32 = 306.0;
    const MARGIN: f32 = 16.0;
    const SPACING: f32 = 16.0;
    const DIVIDER_H: f32 = 1.0;
    const USAGE_H: f32 = 48.0;
    const CLOSE_GRACE_SECS: f64 = 0.20;

    // Height: top margin(16) + "Credits left"(16) + 12px gap + balance row(32) + 16 + divider(1)
    // + 16 + "Credits by source"(15) + 16 + "Subscription credits"(18) + 16 + divider(1) + usage_h(48) = 227px.
    let popup_h = 227.0;
    let popup_x = (credits_rect.max.x - POPUP_W)
        .max(titlebar_rect.min.x + 8.0)
        .round();
    let popup_y = (credits_rect.max.y + 8.0).round();
    let popup_pos = Pos2::new(popup_x, popup_y);
    let bg = Color32::from_rgb(0x2F, 0x2F, 0x2F);
    let divider_col = Color32::from_rgb(0x36, 0x36, 0x36);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let credits_str = state.credits_balance.to_string();

    let mut close_now = ui.input(|i| i.key_pressed(egui::Key::Escape))
        || ui_state.share_dialog_open
        || ui_state.shortcuts_dialog_open;

    let area_resp = egui::Area::new(egui::Id::NULL.with("ed_credits_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .show(ui.ctx(), |ui| {
            let (rect, _bg_resp) = ui.allocate_exact_size(Vec2::new(POPUP_W, popup_h), Sense::hover());
            ui.painter().add(egui::Shape::rect_filled(
                rect.translate(Vec2::new(0.0, 4.0)),
                CornerRadius::same(8),
                Color32::from_black_alpha(70),
            ));
            ui.painter().rect(
                rect,
                CornerRadius::same(8),
                bg,
                Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x40)),
                StrokeKind::Inside,
            );

            let inner_l = rect.min.x + MARGIN;
            let inner_r = rect.max.x - MARGIN;
            let mut y = rect.min.y + MARGIN;

            // 1. "Credits left" (`LVFont.SubtitleRegular12`, `#D4D4D4`).
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(inner_l, (y + 8.0).round()),
                "Credits left",
                12.0,
                CtWeight::Regular,
                Color32::from_rgb(0xD4, 0xD4, 0xD4),
                bg,
            );
            y += 16.0 + (SPACING - 4.0);

            // 2. Balance row: `12×12` star + `28px` Medium balance + `"Upgrade"` cyan `LVButton` (`28px` h).
            let row_cy = (y + 16.0).round();
            ui.painter().image(
                editor_icons.credits_star.id(),
                Rect::from_min_size(Pos2::new(inner_l, row_cy - 6.0), Vec2::splat(12.0)),
                uv,
                Color32::WHITE,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(inner_l + 15.0, row_cy),
                &credits_str,
                28.0,
                CtWeight::Medium,
                Color32::from_rgb(0xE0, 0xE0, 0xE0),
                bg,
            );

            let upg_tw = cleartype_text.measure_width(
                ui,
                "Upgrade",
                12.0,
                CtWeight::Medium,
                Color32::WHITE,
                rgb(EditorPalette::BRAND_CYAN),
            );
            let upg_w = (upg_tw + 24.0).round().max(64.0);
            let upg_rect = Rect::from_min_size(
                Pos2::new((inner_r - upg_w).round(), (row_cy - 14.0).round()),
                Vec2::new(upg_w, 28.0),
            );
            let upg_resp = ui.interact(upg_rect, egui::Id::NULL.with("ed_credits_upgrade_btn"), Sense::click());
            let upg_bg = if upg_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                rgb(EditorPalette::BRAND_CYAN_HOVER)
            } else {
                rgb(EditorPalette::BRAND_CYAN)
            };
            ui.painter().rect_filled(upg_rect, CornerRadius::same(6), upg_bg);
            cleartype_text.paint_center_w(
                ui,
                upg_rect.center(),
                "Upgrade",
                12.0,
                CtWeight::Medium,
                Color32::WHITE,
                upg_bg,
            );
            if upg_resp.clicked() {
                close_now = true;
                ui_state.show_toast("Upgrade Pro plan selected", now);
            }

            y += 32.0 + SPACING;

            // 3. Divider 1 (`1px #363636`).
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(inner_l, y), Vec2::new(inner_r - inner_l, DIVIDER_H)),
                CornerRadius::ZERO,
                divider_col,
            );
            y += DIVIDER_H + SPACING;

            // 4. "Credits by source" (`#909090`).
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(inner_l, (y + 7.5).round()),
                "Credits by source",
                12.0,
                CtWeight::Regular,
                Color32::from_rgb(0x90, 0x90, 0x90),
                bg,
            );
            y += 15.0 + SPACING;

            // 5. "Subscription credits" (`LVFont.SubtitleMedium14`, `#E0E0E0`) + balance on right.
            let sub_cy = (y + 9.0).round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(inner_l, sub_cy),
                "Subscription credits",
                14.0,
                CtWeight::Medium,
                Color32::from_rgb(0xE0, 0xE0, 0xE0),
                bg,
            );
            let sub_amt_w = cleartype_text.measure_width(
                ui,
                &credits_str,
                14.0,
                CtWeight::Medium,
                Color32::from_rgb(0xE0, 0xE0, 0xE0),
                bg,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((inner_r - sub_amt_w).round(), sub_cy),
                &credits_str,
                14.0,
                CtWeight::Medium,
                Color32::from_rgb(0xE0, 0xE0, 0xE0),
                bg,
            );
            y += 18.0 + SPACING;

            // 6. Divider 2 (`1px #363636`).
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(inner_l, y), Vec2::new(inner_r - inner_l, DIVIDER_H)),
                CornerRadius::ZERO,
                divider_col,
            );
            y += DIVIDER_H;

            // 7. Full-bleed "Usage details" row (`height: 48`, hover `#3B3B3B`, `radius: 8`).
            let usage_rect = Rect::from_min_size(Pos2::new(rect.min.x, y), Vec2::new(POPUP_W, USAGE_H));
            let usage_resp = ui.interact(usage_rect, egui::Id::NULL.with("ed_credits_usage_btn"), Sense::click());
            let usage_bg = if usage_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                let hbg = Color32::from_rgb(0x3B, 0x3B, 0x3B);
                ui.painter().rect_filled(usage_rect, CornerRadius::same(8), hbg);
                hbg
            } else {
                bg
            };
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(inner_l, usage_rect.center().y.round()),
                "Usage details",
                14.0,
                CtWeight::Medium,
                Color32::from_rgb(0xE0, 0xE0, 0xE0),
                usage_bg,
            );
            ui.painter().image(
                editor_icons.menu_sub_arrow.id(),
                Rect::from_center_size(
                    Pos2::new((rect.max.x - 20.0 - 4.0).round(), usage_rect.center().y.round()),
                    Vec2::new(7.0, 11.0),
                ),
                uv,
                Color32::from_rgb(0xD4, 0xD4, 0xD4),
            );
            if usage_resp.clicked() {
                close_now = true;
                ui_state.show_toast("Credits usage details opened", now);
            }
        });

    let popup_rect = area_resp.response.rect;
    let pointer_in_popup = ui
        .input(|i| i.pointer.interact_pos().or_else(|| i.pointer.latest_pos()))
        .is_some_and(|p| popup_rect.contains(p));

    if close_now {
        ui_state.credits_popup_open = false;
        ui_state.credits_popup_close_at = None;
    } else if trigger_hovered || pointer_in_popup {
        ui_state.credits_popup_close_at = None;
    } else {
        let close_at = *ui_state
            .credits_popup_close_at
            .get_or_insert(now + CLOSE_GRACE_SECS);
        if now >= close_at {
            ui_state.credits_popup_open = false;
            ui_state.credits_popup_close_at = None;
        } else {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64((close_at - now).max(0.01)));
        }
    }
}

pub(super) fn show_main_menu_popup(
    ui: &egui::Ui,
    anchor: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    command: &mut Option<EditorCommand>,
) {
    const MENU_W: f32 = 150.0;
    const ROW_H: f32 = 27.0;
    const ITEMS: &[(&str, bool)] = &[
        ("File", true),
        ("Edit", true),
        ("Layout", true),
        ("More", true),
        ("Help", true),
        ("Account", true),
        ("Settings", false),
        ("Back to home page", false),
        ("Quit", false),
    ];
    let menu_h = 8.0 + (ITEMS.len() as f32) * ROW_H;
    let popup_pos = Pos2::new(anchor.min.x.round(), (anchor.max.y + 4.0).round());
    let popup_rect = Rect::from_min_size(popup_pos, Vec2::new(MENU_W, menu_h));
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let mut close = false;
    let mut submenu_rect: Option<Rect> = None;

    egui::Area::new(egui::Id::NULL.with("ed_main_menu_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_rect.size(), Sense::hover());
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            paint_lv_menu_surface(ui.painter(), rect, 8);

            let mut y = rect.min.y + 4.0;
            for (idx, &(label, has_sub)) in ITEMS.iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, y),
                    Vec2::new(rect.width() - 8.0, ROW_H),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_mm_row", idx)), Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    if ui_state.main_menu_submenu != Some(idx) {
                        ui_state.main_menu_import_open = false;
                    }
                    ui_state.main_menu_submenu = has_sub.then_some(idx);
                }
                let active_sub = has_sub && ui_state.main_menu_submenu == Some(idx);
                let rbg = if resp.hovered() || active_sub {
                    let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                    ui.painter().rect_filled(row, CornerRadius::same(4), h);
                    h
                } else {
                    menu_bg
                };
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(row.min.x + 8.0, row.center().y.round()),
                    label,
                    11.5,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    rbg,
                );
                if has_sub {
                    ui.painter().image(
                        editor_icons.menu_sub_arrow.id(),
                        Rect::from_min_size(
                            Pos2::new((row.max.x - 14.0).round(), (row.center().y - 6.0).round()),
                            Vec2::new(8.0, 12.0),
                        ),
                        uv,
                        Color32::from_rgb(0xCC, 0xCC, 0xCC),
                    );
                }
                if resp.clicked() && !has_sub {
                    match label {
                        "Settings" => ui_state.modify_dialog_open = true,
                        "Back to home page" => *command = Some(EditorCommand::BackToHome),
                        "Quit" => ui.send_viewport_cmd(ViewportCommand::Close),
                        _ => {}
                    }
                    close = true;
                }
                y += ROW_H;
            }
        });

    let mut import_rect: Option<Rect> = None;
    if let Some(sub_idx) = ui_state.main_menu_submenu {
        // `(label, shortcut, has_nested_submenu)`
        let sub_items: &[(&str, &str, bool)] = match sub_idx {
            0 => &[
                ("New project", "", false),
                ("New timeline", "", false),
                ("Import", "", true),
                ("Export", "", false),
            ],
            1 => &[
                ("Undo", "", false),
                ("Recovery", "", false),
                ("Copy", "", false),
                ("Cut", "", false),
                ("Paste", "", false),
                ("Delete", "", false),
            ],
            2 => &[
                ("Default", "", false),
                ("Media", "", false),
                ("Generative", "", false),
                ("Attributes", "", false),
                ("Vertical", "", false),
                ("Reset current layout", "", false),
            ],
            3 => &[
                ("Terms of Service", "", false),
                ("Privacy Policy", "", false),
                ("Third-party copyright", "", false),
                ("Environment Testing", "", false),
                ("Version:9.9.0", "", false),
            ],
            4 => &[
                ("Feedback", "", false),
                ("Shortcuts", "", false),
                ("Walkthrough", "", false),
                ("About", "", false),
            ],
            5 => &[("Delete account", "", false)],
            _ => &[],
        };
        if !sub_items.is_empty() {
            let sub_w = match sub_idx {
                0 => 128.0,
                1 => 100.0,
                2 => 168.0,
                3 => 155.0,
                4 => 111.0,
                5 => 122.0,
                _ => 164.0,
            };
            let sub_h = if sub_idx == 2 {
                179.0
            } else {
                8.0 + (sub_items.len() as f32) * ROW_H
            };
            let sub_pos = Pos2::new(
                (popup_rect.max.x + 1.0).round(),
                (popup_rect.min.y + (sub_idx as f32) * ROW_H).round(),
            );
            let srect = Rect::from_min_size(sub_pos, Vec2::new(sub_w, sub_h));
            submenu_rect = Some(srect);
            egui::Area::new(egui::Id::NULL.with("ed_main_menu_submenu"))
                .order(egui::Order::Foreground)
                .fixed_pos(sub_pos)
                .interactable(true)
                .show(ui.ctx(), |ui| {
                    let (rect, _) = ui.allocate_exact_size(srect.size(), Sense::hover());
                    let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                    paint_lv_menu_surface(ui.painter(), rect, 8);
                    let mut sy = rect.min.y + if sub_idx == 2 { 2.0 } else { 4.0 };
                    for (s_idx, &(s_label, s_short, s_has_sub)) in sub_items.iter().enumerate() {
                        if sub_idx == 2 && s_idx == 4 {
                            ui.painter().rect_filled(
                                Rect::from_min_size(
                                    Pos2::new(rect.min.x + 8.0, (sy + 3.0).round()),
                                    Vec2::new(rect.width() - 16.0, 1.0),
                                ),
                                CornerRadius::ZERO,
                                Color32::from_rgb(0x3D, 0x3D, 0x42),
                            );
                            sy += 7.0;
                        }
                        let row_h = if sub_idx == 2 { 28.0 } else { ROW_H };
                        let s_enabled = !((sub_idx == 1 && s_idx > 0) || sub_idx == 5);
                        let srow = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, sy),
                            Vec2::new(rect.width() - 8.0, row_h),
                        );
                        let sresp = ui.interact(
                            srow,
                            egui::Id::NULL.with(("ed_mm_sub", sub_idx, s_idx)),
                            if s_enabled { Sense::click() } else { Sense::hover() },
                        );
                        if sresp.hovered() && s_enabled {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            if sub_idx == 0 {
                                ui_state.main_menu_import_open = s_has_sub;
                            }
                        }
                        let import_active = sub_idx == 0 && s_has_sub && ui_state.main_menu_import_open;
                        let rbg = if (sresp.hovered() && s_enabled) || import_active {
                            let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                            ui.painter().rect_filled(srow, CornerRadius::same(4), h);
                            h
                        } else {
                            menu_bg
                        };
                        if sub_idx == 2 {
                            let checked = matches!(
                                (s_idx, state.layout_mode),
                                (0, EditorLayoutMode::Default)
                                    | (1, EditorLayoutMode::Media)
                                    | (2, EditorLayoutMode::Generative)
                                    | (3, EditorLayoutMode::Attributes)
                                    | (4, EditorLayoutMode::Vertical)
                            );
                            if checked {
                                ui.painter().image(
                                    editor_icons.menu_check_cyan.id(),
                                    Rect::from_min_size(
                                        Pos2::new(rect.min.x + 4.0, (srow.center().y - 14.0).round()),
                                        Vec2::splat(28.0),
                                    ),
                                    uv,
                                    Color32::WHITE,
                                );
                            }
                        }
                        let label_fg = if s_enabled {
                            rgb(EditorPalette::TEXT_PRIMARY)
                        } else {
                            Color32::from_rgb(0x68, 0x68, 0x6C)
                        };
                        let text_x = if sub_idx == 2 {
                            rect.min.x + 34.0
                        } else {
                            srow.min.x + 8.0
                        };
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(text_x, srow.center().y.round()),
                            s_label,
                            11.5,
                            CtWeight::Regular,
                            label_fg,
                            rbg,
                        );
                        if s_has_sub {
                            ui.painter().image(
                                editor_icons.menu_sub_arrow.id(),
                                Rect::from_min_size(
                                    Pos2::new((srow.max.x - 14.0).round(), (srow.center().y - 6.0).round()),
                                    Vec2::new(8.0, 12.0),
                                ),
                                uv,
                                Color32::from_rgb(0xCC, 0xCC, 0xCC),
                            );
                        } else if !s_short.is_empty() {
                            let sw = cleartype_text.measure_width(
                                ui,
                                s_short,
                                10.5,
                                CtWeight::Regular,
                                rgb(EditorPalette::TEXT_MUTED),
                                rbg,
                            );
                            cleartype_text.paint_left_center_w(
                                ui,
                                Pos2::new((srow.max.x - 10.0 - sw).round(), srow.center().y.round()),
                                s_short,
                                10.5,
                                CtWeight::Regular,
                                rgb(EditorPalette::TEXT_MUTED),
                                rbg,
                            );
                        }
                        if sresp.clicked() && !s_has_sub {
                            match (sub_idx, s_label) {
                                (0, "New project") => *command = Some(EditorCommand::NewProject),
                                (2, "Default") => state.layout_mode = EditorLayoutMode::Default,
                                (2, "Media") => state.layout_mode = EditorLayoutMode::Media,
                                (2, "Generative") => state.layout_mode = EditorLayoutMode::Generative,
                                (2, "Attributes") => state.layout_mode = EditorLayoutMode::Attributes,
                                (2, "Vertical") | (2, "Reset current layout") => {
                                    state.layout_mode = EditorLayoutMode::Vertical;
                                }
                                (3, "Project settings") => ui_state.modify_dialog_open = true,
                                (4, "Shortcuts") => {
                                    ui_state.shortcuts_draft = None;
                                    ui_state.shortcuts_dialog_open = true;
                                }
                                _ => {}
                            }
                            close = true;
                        }
                        sy += row_h;
                    }
                });

            if sub_idx == 0 && ui_state.main_menu_import_open {
                let imp_items: &[&str] = &["Media", "Timeline"];
                let imp_pos = Pos2::new(
                    (srect.max.x + 1.0).round(),
                    (srect.min.y + 2.0 * ROW_H).round(),
                );
                let irect = Rect::from_min_size(
                    imp_pos,
                    Vec2::new(96.0, 8.0 + (imp_items.len() as f32) * ROW_H),
                );
                import_rect = Some(irect);
                egui::Area::new(egui::Id::NULL.with("ed_main_menu_import_sub"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(imp_pos)
                    .interactable(true)
                    .show(ui.ctx(), |ui| {
                        let (rect, _) = ui.allocate_exact_size(irect.size(), Sense::hover());
                        let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                        paint_lv_menu_surface(ui.painter(), rect, 8);
                        let mut iy = rect.min.y + 4.0;
                        for (i_idx, &i_label) in imp_items.iter().enumerate() {
                            let irow = Rect::from_min_size(
                                Pos2::new(rect.min.x + 4.0, iy),
                                Vec2::new(rect.width() - 8.0, ROW_H),
                            );
                            let iresp = ui.interact(
                                irow,
                                egui::Id::NULL.with(("ed_mm_imp", i_idx)),
                                Sense::click(),
                            );
                            let rbg = if iresp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                                ui.painter().rect_filled(irow, CornerRadius::same(4), h);
                                h
                            } else {
                                menu_bg
                            };
                            cleartype_text.paint_left_center_w(
                                ui,
                                Pos2::new(irow.min.x + 8.0, irow.center().y.round()),
                                i_label,
                                11.5,
                                CtWeight::Regular,
                                rgb(EditorPalette::TEXT_PRIMARY),
                                rbg,
                            );
                            if iresp.clicked() {
                                if i_label == "Media" {
                                    let tx = ui_state.media_import_sender();
                                    let existing_keys = state.imported_media_path_keys();
                                    media_import::open_media_file_dialog_async(
                                        tx,
                                        ui.ctx().clone(),
                                        existing_keys,
                                    );
                                }
                                close = true;
                            }
                            iy += ROW_H;
                        }
                    });
            }
        }
    }

    if ui.input(|i| {
        i.pointer.interact_pos().is_some_and(|p| {
            popup_rect.contains(p)
                || submenu_rect.is_some_and(|sr| sr.contains(p))
                || import_rect.is_some_and(|ir| ir.contains(p))
        })
    }) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer.interact_pos().is_some_and(|p| {
                !popup_rect.contains(p)
                    && !anchor.contains(p)
                    && submenu_rect.is_none_or(|sr| !sr.contains(p))
                    && import_rect.is_none_or(|ir| !ir.contains(p))
            })
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.menu_open = false;
        ui_state.main_menu_submenu = None;
        ui_state.main_menu_import_open = false;
    }
}

/// CapCut 9.9 `Layout` dropdown menu (`LVMenu.qml` + `LVCheckableMenuItem.qml`):
/// `168×179`, `#303030`, `r=8`, `Default / Media / Generative / Attributes | ✓ Vertical / Reset current layout`.
pub(super) fn show_layout_menu_popup(
    ui: &egui::Ui,
    titlebar_rect: Rect,
    anchor: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let popup_size = Vec2::new(168.0, 179.0);
    // Align the 34px text column directly underneath the left edge of the Layout icon (matches CapCut 9.9).
    let popup_x = (anchor.min.x - 34.0)
        .clamp(titlebar_rect.min.x + 6.0, (titlebar_rect.max.x - popup_size.x - 6.0).max(6.0))
        .round();
    let popup_pos = Pos2::new(popup_x, (titlebar_rect.max.y - 1.0).round());
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_layout_menu_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            paint_lv_menu_surface(ui.painter(), rect, 8);

            let mut y = rect.min.y + 2.0;

            let paint_option = |ui: &mut egui::Ui,
                                ct: &mut ClearTypeTextCache,
                                id_salt: &str,
                                y: f32,
                                label: &str,
                                checked: bool| -> bool {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, y),
                    Vec2::new(rect.width() - 8.0, 28.0),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(id_salt), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    let h = Color32::from_rgb(0x3E, 0x3E, 0x42);
                    ui.painter().rect_filled(row, CornerRadius::same(4), h);
                    h
                } else {
                    menu_bg
                };
                if checked {
                    ui.painter().image(
                        editor_icons.menu_check_cyan.id(),
                        Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, (row.center().y - 14.0).round()),
                            Vec2::splat(28.0),
                        ),
                        uv,
                        Color32::WHITE,
                    );
                }
                ct.paint_left_center_w(
                    ui,
                    Pos2::new(rect.min.x + 34.0, row.center().y.round()),
                    label,
                    12.0,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    rbg,
                );
                resp.clicked()
            };

            // Top 4 presets: Default, Media, Generative, Attributes.
            for mode in EditorLayoutMode::TOP_GROUP {
                if paint_option(
                    ui,
                    cleartype_text,
                    mode.label(),
                    y,
                    mode.label(),
                    state.layout_mode == mode,
                ) {
                    state.layout_mode = mode;
                    if mode == EditorLayoutMode::Generative {
                        state.expanded_groups[MediaTreeGroup::Generate as usize] = true;
                    }
                    close = true;
                }
                y += 28.0;
            }

            // 1px horizontal divider (`#404040` at y = top + 117px, inset 6px).
            ui.painter().rect_filled(
                Rect::from_min_size(
                    Pos2::new(rect.min.x + 6.0, (y + 2.0).round()),
                    Vec2::new(rect.width() - 12.0, 1.0),
                ),
                CornerRadius::ZERO,
                Color32::from_rgb(0x40, 0x40, 0x40),
            );
            y += 5.0;

            // `Vertical` preset (checked with cyan `#00C1CD` checkmark by default).
            if paint_option(
                ui,
                cleartype_text,
                "Vertical",
                y,
                EditorLayoutMode::Vertical.label(),
                state.layout_mode == EditorLayoutMode::Vertical,
            ) {
                state.layout_mode = EditorLayoutMode::Vertical;
                close = true;
            }
            y += 28.0;

            // `Reset current layout` action.
            if paint_option(ui, cleartype_text, "Reset current layout", y, "Reset current layout", false) {
                state.reset_current_layout();
                ui_state.show_toast("Current layout reset", now);
                close = true;
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.layout_menu_open = false;
    }
}

/// Interactive `Project settings` modal dialog (`ProjectConfigDialog.qml`).
pub(super) fn show_modify_dialog(
    ui: &egui::Ui,
    window_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let draft = ui_state.modify_draft.get_or_insert_with(|| {
        let fps = if state.details.frame_rate.ends_with("fps")
            && !state.details.frame_rate.contains(' ')
        {
            state.details.frame_rate.replace("fps", " fps")
        } else {
            state.details.frame_rate.clone()
        };
        ModifyDialogDraft {
            tab: 0,
            name: state.details.name.clone(),
            copy_media: false,
            color_space: "Rec. 709 SDR".to_owned(),
            arrange_layers: state.details.arrange_layers,
            aspect_ratio: state.details.aspect_ratio.clone(),
            resolution: state.details.resolution.clone(),
            frame_rate: fps,
            proxy_enabled: state.details.proxy_enabled,
            proxy_resolution: "720P".to_owned(),
            open_combo: None,
        }
    });

    // Modal scrim backdrop (blocks hover/clicks on underlying editor panels).
    egui::Area::new(egui::Id::NULL.with("ed_modify_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(window_rect.min)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (scrim_rect, _) = ui.allocate_exact_size(window_rect.size(), Sense::click_and_drag());
            ui.painter().rect_filled(
                scrim_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(0, 0, 0, 125),
            );
        });
    let dlg_h = if draft.tab == 0 { 616.0 } else { 252.0 };
    let dlg_size = Vec2::new(512.0, dlg_h);
    let dlg_pos = Pos2::new(
        (window_rect.center().x - dlg_size.x * 0.5).round(),
        (window_rect.center().y - dlg_size.y * 0.5).round(),
    );
    let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));
    let mut save = false;
    let mut pending_tab: Option<usize> = None;
    let mut toggle_proxy = false;
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let mut hovered_tip: Option<(Pos2, &'static str)> = None;
    let mut active_combo_popup: Option<(&'static str, Rect, &[&'static str])> = None;

    egui::Area::new(egui::Id::NULL.with("ed_modify_dialog"))
        .order(egui::Order::Foreground)
        .fixed_pos(dlg_pos)
        .constrain(false)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (dlg_rect, _) = ui.allocate_exact_size(dlg_size, Sense::click_and_drag());
            let bg = Color32::from_rgb(0x22, 0x22, 0x24);
            let card_bg = Color32::from_rgb(0x19, 0x19, 0x1B);
            let field_bg = Color32::from_rgb(0x2B, 0x2B, 0x2E);
            let muted_fg = Color32::from_rgb(0x98, 0x98, 0x9E);
            let header_fg = Color32::from_rgb(0x7E, 0x7E, 0x84);
            let text_fg = rgb(EditorPalette::TEXT_PRIMARY);
            let cyan = rgb(EditorPalette::BRAND_CYAN);

            let shadow = egui::Shadow {
                offset: [0, 8],
                blur: 28,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 115),
            };
            ui.painter().add(shadow.as_shape(dlg_rect, CornerRadius::same(10)));
            ui.painter().rect(
                dlg_rect,
                CornerRadius::same(10),
                bg,
                Stroke::new(1.0, Color32::from_rgb(0x34, 0x34, 0x38)),
                StrokeKind::Inside,
            );

            // Title bar ("Project settings" + subtle divider).
            let title_y = (dlg_rect.min.y + 20.0).round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((dlg_rect.min.x + 18.0).round(), title_y),
                "Project settings",
                12.5,
                CtWeight::SemiBold,
                text_fg,
                bg,
            );
            ui.painter().hline(
                dlg_rect.min.x..=dlg_rect.max.x,
                (dlg_rect.min.y + 38.0).round(),
                Stroke::new(1.0, Color32::from_rgb(0x2E, 0x2E, 0x30)),
            );

            // Segmented tab strip (`Details` | `Performance`).
            let tab_outer = Rect::from_min_size(
                Pos2::new(dlg_rect.min.x + 16.0, dlg_rect.min.y + 48.0),
                Vec2::new(dlg_rect.width() - 32.0, 26.0),
            );
            let tab_track_bg = Color32::from_rgb(0x18, 0x18, 0x1A);
            ui.painter().rect_filled(tab_outer, CornerRadius::same(6), tab_track_bg);
            let half_w = (tab_outer.width() - 4.0) * 0.5;
            for (t_idx, t_label) in ["Details", "Performance"].into_iter().enumerate() {
                let trect = Rect::from_min_size(
                    Pos2::new(tab_outer.min.x + 2.0 + (t_idx as f32) * half_w, tab_outer.min.y + 2.0),
                    Vec2::new(half_w, tab_outer.height() - 4.0),
                );
                let tresp = ui.interact(trect, egui::Id::NULL.with(("ed_ps_tab", t_idx)), Sense::click());
                if tresp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if tresp.clicked() {
                    pending_tab = Some(t_idx);
                    draft.open_combo = None;
                }
                let active = draft.tab == t_idx;
                let tbg = if active {
                    let pill = Color32::from_rgb(0x38, 0x38, 0x3C);
                    ui.painter().rect_filled(trect, CornerRadius::same(4), pill);
                    pill
                } else {
                    tab_track_bg
                };
                let tfg = if active { text_fg } else { Color32::from_rgb(0xB4, 0xB4, 0xBC) };
                cleartype_text.paint_center_w(
                    ui,
                    trect.center().round(),
                    t_label,
                    11.5,
                    if active { CtWeight::Medium } else { CtWeight::Regular },
                    tfg,
                    tbg,
                );
            }

            // Inner `#19191B` content card (`radius: 8`).
            let card_rect = Rect::from_min_max(
                Pos2::new(dlg_rect.min.x + 16.0, tab_outer.max.y + 14.0),
                Pos2::new(dlg_rect.max.x - 16.0, dlg_rect.max.y - 58.0),
            );
            ui.painter().rect_filled(card_rect, CornerRadius::same(8), card_bg);

            let label_x = (card_rect.min.x + 22.0).round();
            let val_x = (card_rect.min.x + 180.0).round();
            let val_w = (card_rect.max.x - 22.0 - val_x).max(160.0);

            let paint_combo = |ui: &egui::Ui,
                               ct: &mut ClearTypeTextCache,
                               id_key: &'static str,
                               y: f32,
                               val: &str,
                               is_open: bool|
             -> (Rect, bool) {
                let r = Rect::from_min_size(Pos2::new(val_x, y), Vec2::new(val_w, 24.0));
                let resp = ui.interact(r, egui::Id::NULL.with(("ed_ps_cmb", id_key)), Sense::click());
                let bg_c = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    Color32::from_rgb(0x33, 0x33, 0x37)
                } else {
                    field_bg
                };
                ui.painter().rect_filled(r, CornerRadius::same(4), bg_c);
                ct.paint_left_center_w(
                    ui,
                    Pos2::new(r.min.x + 10.0, r.center().y.round()),
                    val,
                    11.5,
                    CtWeight::Regular,
                    text_fg,
                    bg_c,
                );
                let arrow_tex = if is_open {
                    editor_icons.menu_arrow_up.id()
                } else {
                    editor_icons.menu_arrow_down.id()
                };
                ui.painter().image(
                    arrow_tex,
                    Rect::from_min_size(Pos2::new(r.max.x - 18.0, (r.center().y - 3.5).round()), Vec2::new(10.0, 7.0)),
                    uv,
                    Color32::from_rgb(0xC8, 0xC8, 0xCE),
                );
                (r, resp.clicked())
            };

            let paint_switch = |ui: &egui::Ui, id_key: &str, pos: Pos2, on: bool| -> bool {
                let r = Rect::from_min_size(pos, Vec2::new(36.0, 16.0));
                let resp = ui.interact(r, egui::Id::NULL.with(id_key), Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let track = if on {
                    cyan
                } else {
                    Color32::from_rgb(0x42, 0x42, 0x46)
                };
                ui.painter().rect_filled(r, CornerRadius::same(8), track);
                let knob_x = if on { r.max.x - 8.0 } else { r.min.x + 8.0 };
                ui.painter().circle_filled(Pos2::new(knob_x, r.center().y), 5.5, Color32::WHITE);
                resp.clicked()
            };

            if draft.tab == 0 {
                let mut y = card_rect.min.y + 20.0;
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Details", 11.5, CtWeight::Regular, header_fg, card_bg);
                y += 30.0;

                // Name
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Name", 11.5, CtWeight::Regular, text_fg, card_bg);
                let name_box = Rect::from_min_size(Pos2::new(val_x, y), Vec2::new(val_w, 24.0));
                ui.painter().rect_filled(name_box, CornerRadius::same(4), field_bg);
                let mut child_ui = ui.new_child(egui::UiBuilder::new().max_rect(name_box.shrink2(Vec2::new(8.0, 3.0))));
                child_ui.add(
                    egui::TextEdit::singleline(&mut draft.name)
                        .frame(egui::Frame::NONE)
                        .font(FontId::new(11.5, FontFamily::Proportional))
                        .text_color(text_fg),
                );
                y += 38.0;

                // Save to
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 7.0), "Save to", 11.5, CtWeight::Regular, text_fg, card_bg);
                let full_path = state.details.full_path();
                let path_lines = wrap_text_lines(ui, cleartype_text, &full_path, 11.0, val_w, muted_fg, card_bg);
                for (li, line) in path_lines.iter().take(2).enumerate() {
                    cleartype_text.paint_left_center_w(ui, Pos2::new(val_x, y + 7.0 + (li as f32) * 15.0), line, 11.0, CtWeight::Regular, muted_fg, card_bg);
                }
                y += (path_lines.len().clamp(1, 2) as f32) * 15.0 + 18.0;

                // Imported media
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Imported media", 11.5, CtWeight::Regular, text_fg, card_bg);
                for (r_idx, (r_label, is_copy)) in [("Copy media to project", true), ("Stay in original location", false)].into_iter().enumerate() {
                    let ry = y + (r_idx as f32) * 24.0;
                    let rhit = Rect::from_min_size(Pos2::new(val_x, ry), Vec2::new(val_w, 18.0));
                    let rresp = ui.interact(rhit, egui::Id::NULL.with(("ed_ps_imp", r_idx)), Sense::click());
                    if rresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if rresp.clicked() {
                        draft.copy_media = is_copy;
                    }
                    let sel = draft.copy_media == is_copy;
                    let rc = Pos2::new(val_x + 7.0, rhit.center().y);
                    ui.painter().circle_stroke(rc, 6.0, Stroke::new(1.2, if sel { cyan } else { Color32::from_rgb(0x6C, 0x6C, 0x72) }));
                    if sel {
                        ui.painter().circle_filled(rc, 3.0, cyan);
                    }
                    cleartype_text.paint_left_center_w(ui, Pos2::new(val_x + 20.0, rhit.center().y.round()), r_label, 11.5, CtWeight::Medium, text_fg, card_bg);
                }
                y += 58.0;

                // Color space
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Color space", 11.5, CtWeight::Regular, text_fg, card_bg);
                let (cs_rect, cs_click) = paint_combo(ui, cleartype_text, "color_space", y, &draft.color_space, draft.open_combo == Some("color_space"));
                if cs_click {
                    draft.open_combo = if draft.open_combo == Some("color_space") { None } else { Some("color_space") };
                }
                if draft.open_combo == Some("color_space") {
                    active_combo_popup = Some(("color_space", cs_rect, &["Rec. 709 SDR", "Rec. 2020 SDR", "Rec. 2100 HLG", "Rec. 2100 PQ"]));
                }
                y += 38.0;

                // Arrange layers (?)
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Arrange layers", 11.5, CtWeight::Regular, text_fg, card_bg);
                let al_kw = cleartype_text.measure_width(ui, "Arrange layers", 11.5, CtWeight::Regular, text_fg, card_bg);
                let al_tip_rect = Rect::from_min_size(Pos2::new((label_x + al_kw + 5.0).round(), y + 3.0), Vec2::splat(10.0));
                ui.painter().image(editor_icons.help_tip.id(), al_tip_rect, uv, Color32::WHITE);
                if ui.interact(al_tip_rect, egui::Id::NULL.with("ed_ps_al_tip"), Sense::hover()).hovered() {
                    hovered_tip = Some((Pos2::new(al_tip_rect.center().x, al_tip_rect.max.y), "Layers can be reordered in every new project by default."));
                }
                if paint_switch(ui, "ed_ps_al_sw", Pos2::new(val_x, y), draft.arrange_layers) {
                    draft.arrange_layers = !draft.arrange_layers;
                }
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(val_x, y + 26.0),
                    "*Cannot be turned off after turned on",
                    11.0,
                    CtWeight::Regular,
                    Color32::from_rgb(0xC9, 0xA8, 0x00),
                    card_bg,
                );
                y += 50.0;

                // Divider
                ui.painter().rect_filled(
                    Rect::from_min_size(Pos2::new(label_x, y), Vec2::new(card_rect.width() - 44.0, 1.0)),
                    CornerRadius::ZERO,
                    Color32::from_rgb(0x2A, 0x2A, 0x2E),
                );
                y += 18.0;

                // Timeline settings
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Timeline settings", 11.5, CtWeight::Regular, header_fg, card_bg);
                y += 30.0;

                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Apply to", 11.5, CtWeight::Regular, text_fg, card_bg);
                cleartype_text.paint_left_center_w(ui, Pos2::new(val_x, y + 8.0), "Timeline 01", 11.5, CtWeight::Regular, muted_fg, card_bg);
                y += 32.0;

                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Aspect ratio", 11.5, CtWeight::Regular, text_fg, card_bg);
                let (ar_rect, ar_click) = paint_combo(ui, cleartype_text, "aspect_ratio", y, &draft.aspect_ratio, draft.open_combo == Some("aspect_ratio"));
                if ar_click {
                    draft.open_combo = if draft.open_combo == Some("aspect_ratio") { None } else { Some("aspect_ratio") };
                }
                if draft.open_combo == Some("aspect_ratio") {
                    active_combo_popup = Some((
                        "aspect_ratio",
                        ar_rect,
                        &[
                            "Original",
                            "---",
                            "16:9",
                            "4:3",
                            "2.35:1",
                            "2:1",
                            "1.85:1",
                            "---",
                            "9:16",
                            "3:4",
                            "5.8-inch",
                            "1:1",
                        ],
                    ));
                }
                y += 36.0;

                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Resolution", 11.5, CtWeight::Regular, text_fg, card_bg);
                let (res_rect, res_click) = paint_combo(ui, cleartype_text, "resolution", y, &draft.resolution, draft.open_combo == Some("resolution"));
                if res_click {
                    draft.open_combo = if draft.open_combo == Some("resolution") { None } else { Some("resolution") };
                }
                if draft.open_combo == Some("resolution") {
                    active_combo_popup = Some(("resolution", res_rect, &["Adapted", "Custom"]));
                }
                y += 36.0;

                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Frame rate", 11.5, CtWeight::Regular, text_fg, card_bg);
                let fr_kw = cleartype_text.measure_width(ui, "Frame rate", 11.5, CtWeight::Regular, text_fg, card_bg);
                let fr_tip_rect = Rect::from_min_size(Pos2::new((label_x + fr_kw + 5.0).round(), y + 7.0), Vec2::splat(10.0));
                ui.painter().image(editor_icons.help_tip.id(), fr_tip_rect, uv, Color32::WHITE);
                if ui.interact(fr_tip_rect, egui::Id::NULL.with("ed_ps_fr_tip"), Sense::hover()).hovered() {
                    hovered_tip = Some((Pos2::new(fr_tip_rect.center().x, fr_tip_rect.max.y), "Set the frame rate for the current timeline."));
                }
                let (fr_rect, fr_click) = paint_combo(ui, cleartype_text, "frame_rate", y, &draft.frame_rate, draft.open_combo == Some("frame_rate"));
                if fr_click {
                    draft.open_combo = if draft.open_combo == Some("frame_rate") { None } else { Some("frame_rate") };
                }
                if draft.open_combo == Some("frame_rate") {
                    active_combo_popup = Some((
                        "frame_rate",
                        fr_rect,
                        &["24.00 fps", "25.00 fps", "29.97 fps", "30.00 fps", "50.00 fps", "59.94 fps", "60.00 fps"],
                    ));
                }
            } else {
                let mut y = card_rect.min.y + 24.0;
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Proxy", 11.5, CtWeight::Regular, text_fg, card_bg);
                if paint_switch(ui, "ed_ps_px_sw", Pos2::new(val_x, y), draft.proxy_enabled) {
                    toggle_proxy = true;
                }
                if !draft.proxy_enabled {
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(val_x, y + 32.0),
                        "Turn it on to edit smoothly and faster without losing",
                        11.0,
                        CtWeight::Regular,
                        muted_fg,
                        card_bg,
                    );
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(val_x, y + 47.0),
                        "video quality.",
                        11.0,
                        CtWeight::Regular,
                        muted_fg,
                        card_bg,
                    );
                } else {
                    y += 38.0;
                    cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Resolution", 11.5, CtWeight::Regular, text_fg, card_bg);
                    let (pr_rect, pr_click) = paint_combo(ui, cleartype_text, "proxy_resolution", y, &draft.proxy_resolution, draft.open_combo == Some("proxy_resolution"));
                    if pr_click {
                        draft.open_combo = if draft.open_combo == Some("proxy_resolution") { None } else { Some("proxy_resolution") };
                    }
                    if draft.open_combo == Some("proxy_resolution") {
                        active_combo_popup = Some(("proxy_resolution", pr_rect, &["720P", "540P"]));
                    }
                }
            }

            // Bottom Save & Cancel full-width 50/50 buttons (`height: 28`, `spacing: 8`).
            let btn_y = dlg_rect.max.y - 44.0;
            let btn_w = ((dlg_rect.width() - 32.0 - 8.0) * 0.5).floor();
            let save_rect = Rect::from_min_size(Pos2::new(dlg_rect.min.x + 16.0, btn_y), Vec2::new(btn_w, 28.0));
            let cancel_rect = Rect::from_min_size(Pos2::new(save_rect.max.x + 8.0, btn_y), Vec2::new(btn_w, 28.0));

            let save_resp = ui.interact(save_rect, egui::Id::NULL.with("ed_ps_save"), Sense::click());
            let sbg = if save_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x0C, 0xCB, 0xD7)
            } else {
                cyan
            };
            ui.painter().rect_filled(save_rect, CornerRadius::same(4), sbg);
            cleartype_text.paint_center_w(ui, save_rect.center().round(), "Save", 12.0, CtWeight::SemiBold, Color32::WHITE, sbg);
            if save_resp.clicked() {
                save = true;
            }

            let cancel_resp = ui.interact(cancel_rect, egui::Id::NULL.with("ed_ps_cancel"), Sense::click());
            let cbg = if cancel_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x58, 0x58, 0x5C)
            } else {
                Color32::from_rgb(0x48, 0x48, 0x4C)
            };
            ui.painter().rect_filled(cancel_rect, CornerRadius::same(4), cbg);
            cleartype_text.paint_center_w(ui, cancel_rect.center().round(), "Cancel", 12.0, CtWeight::SemiBold, text_fg, cbg);
            if cancel_resp.clicked() {
                close = true;
            }
        });

    if let Some((key, anchor, opts)) = active_combo_popup {
        let current_val = match key {
            "color_space" => draft.color_space.clone(),
            "aspect_ratio" => draft.aspect_ratio.clone(),
            "resolution" => draft.resolution.clone(),
            "frame_rate" => draft.frame_rate.clone(),
            "proxy_resolution" => draft.proxy_resolution.clone(),
            _ => String::new(),
        };
        let row_h = 28.0;
        let div_h = 9.0;
        let total_rows_h: f32 = opts.iter().map(|&o| if o == "---" { div_h } else { row_h }).sum();
        let pop_w = if key == "aspect_ratio" { 216.0 } else { anchor.width() };
        let pop_h = 12.0 + total_rows_h;
        let pop_y = if key == "frame_rate" {
            (anchor.min.y - pop_h - 3.0).max(window_rect.min.y + 8.0)
        } else if key == "aspect_ratio" || anchor.max.y + 3.0 + pop_h > window_rect.max.y - 16.0 {
            (anchor.center().y - pop_h * 0.5).clamp(window_rect.min.y + 8.0, (window_rect.max.y - pop_h - 12.0).max(window_rect.min.y + 8.0))
        } else {
            anchor.max.y + 3.0
        };
        let pop_pos = Pos2::new(anchor.min.x.round(), pop_y.round());
        let pop_size = Vec2::new(pop_w, pop_h);
        let pop_rect = Rect::from_min_size(pop_pos, pop_size);
        egui::Area::new(egui::Id::NULL.with(("ed_ps_cmb_pop", key)))
            .order(egui::Order::Tooltip)
            .fixed_pos(pop_pos)
            .interactable(true)
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(pop_size, Sense::hover());
                let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                paint_lv_menu_surface(ui.painter(), rect, 6);
                let mut cy = rect.min.y + 6.0;
                for (idx, &opt) in opts.iter().enumerate() {
                    if opt == "---" {
                        let line_y = (cy + div_h * 0.5).round();
                        ui.painter().hline(
                            (rect.min.x + 4.0)..=(rect.max.x - 4.0),
                            line_y,
                            Stroke::new(1.0, Color32::from_rgb(0x3E, 0x3E, 0x42)),
                        );
                        cy += div_h;
                        continue;
                    }
                    let row = Rect::from_min_size(
                        Pos2::new(rect.min.x + 4.0, cy),
                        Vec2::new(rect.width() - 8.0, row_h),
                    );
                    cy += row_h;
                    let resp = ui.interact(row, egui::Id::NULL.with(("ed_ps_opt", key, idx)), Sense::click());
                    let rbg = if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                        ui.painter().rect_filled(row, CornerRadius::same(4), h);
                        h
                    } else {
                        menu_bg
                    };
                    if opt == current_val {
                        let chk_rect = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, (row.center().y - 14.0).round()),
                            Vec2::splat(28.0),
                        );
                        ui.painter().image(editor_icons.menu_check_cyan.id(), chk_rect, uv, Color32::WHITE);
                    }
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(row.min.x + 30.0, row.center().y.round()),
                        opt,
                        11.5,
                        CtWeight::Regular,
                        rgb(EditorPalette::TEXT_PRIMARY),
                        rbg,
                    );
                    if key == "aspect_ratio" {
                        let icon_sz = match opt {
                            "16:9" => Some(Vec2::new(17.0, 9.0)),
                            "4:3" => Some(Vec2::new(16.0, 12.0)),
                            "2.35:1" => Some(Vec2::new(17.0, 7.0)),
                            "2:1" => Some(Vec2::new(17.0, 8.0)),
                            "1.85:1" => Some(Vec2::new(17.0, 9.0)),
                            "9:16" => Some(Vec2::new(9.0, 17.0)),
                            "3:4" => Some(Vec2::new(12.0, 16.0)),
                            "5.8-inch" => Some(Vec2::new(8.0, 17.0)),
                            "1:1" => Some(Vec2::new(15.0, 15.0)),
                            _ => None,
                        };
                        if let Some(sz) = icon_sz {
                            let ir = Rect::from_center_size(
                                Pos2::new((row.max.x - 20.0).round(), row.center().y.round()),
                                sz,
                            );
                            ui.painter().rect(
                                ir,
                                CornerRadius::ZERO,
                                Color32::from_rgb(0x48, 0x48, 0x4C),
                                Stroke::new(1.0, Color32::from_rgb(0xB8, 0xB8, 0xC0)),
                                StrokeKind::Inside,
                            );
                        }
                    }
                    if resp.clicked() {
                        match key {
                            "color_space" => draft.color_space = opt.to_owned(),
                            "aspect_ratio" => draft.aspect_ratio = opt.to_owned(),
                            "resolution" => draft.resolution = opt.to_owned(),
                            "frame_rate" => draft.frame_rate = opt.to_owned(),
                            "proxy_resolution" => draft.proxy_resolution = opt.to_owned(),
                            _ => {}
                        }
                        draft.open_combo = None;
                    }
                }
            });
        let click_away = ui.input(|i| {
            i.pointer.primary_pressed()
                && i.pointer.interact_pos().is_some_and(|p| !pop_rect.contains(p) && !anchor.contains(p))
        });
        if click_away {
            draft.open_combo = None;
        }
    }

    if let Some(next_tab) = pending_tab {
        draft.tab = next_tab;
        ui.ctx().request_repaint();
    }
    if toggle_proxy {
        draft.proxy_enabled = !draft.proxy_enabled;
        ui.ctx().request_repaint();
    }

    if let Some((tip_pos, tip_text)) = hovered_tip {
        paint_instant_lv_tooltip(ui, tip_pos, window_rect, tip_text, cleartype_text);
    }

    if save {
        if let Some(d) = ui_state.modify_draft.take() {
            let _ = state.rename_project(&d.name);
            state.details.arrange_layers = d.arrange_layers;
            state.details.aspect_ratio = d.aspect_ratio;
            state.details.resolution = d.resolution;
            state.details.frame_rate = d.frame_rate.replace(" fps", "fps");
            state.details.proxy_enabled = d.proxy_enabled;
        }
        ui_state.modify_dialog_open = false;
    } else if close {
        ui_state.modify_draft = None;
        ui_state.modify_dialog_open = false;
    }
}
