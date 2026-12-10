use capcut_core::APP_NAME;
use capcut_core::header::{HeaderState, HeaderUtilityAction, WindowControlAction};
use capcut_core::theme::{LayoutMetrics, Palette};
use eframe::egui::{
    self, Align2, CornerRadius, FontFamily, FontId, Frame, Margin, Pos2, Rect, Sense, Stroke, Vec2,
    ViewportCommand,
};

use crate::app::{BRAND_FONT_FAMILY, rgb};
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::icons;
use crate::svg_icons::SidebarIconTextures;

/// Renders the custom frameless AlurStudio top bar containing the brand mark,
/// top-right utility actions, divider, and native-style window controls.
pub fn show(
    ui: &mut egui::Ui,
    state: &mut HeaderState,
    brand_mark: Option<&egui::TextureHandle>,
    sidebar_icons: &SidebarIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    is_maximized: bool,
    window_corners: CornerRadius,
) {
    let header_corners = CornerRadius {
        nw: window_corners.nw,
        ne: window_corners.ne,
        sw: 0,
        se: 0,
    };

    let header_frame = Frame::new()
        .fill(rgb(Palette::BG_HEADER))
        .corner_radius(header_corners)
        .inner_margin(Margin::ZERO);

    let panel_response = egui::Panel::top("alurstudio_top_header")
        .exact_size(LayoutMetrics::HEADER_HEIGHT)
        .show_separator_line(false)
        .frame(header_frame)
        .show(ui, |ui| {
            let full_rect = Rect::from_min_size(
                ui.max_rect().min,
                Vec2::new(ui.available_width(), LayoutMetrics::HEADER_HEIGHT),
            );
            ui.set_min_size(full_rect.size());
            ui.set_clip_rect(full_rect);

            let right_controls_width = right_cluster_width();
            let brand_cluster_width =
                140.0_f32.min((full_rect.width() - right_controls_width).max(0.0));

            // 1. Draggable titlebar background across empty header space.
            let drag_rect = Rect::from_min_max(
                Pos2::new(full_rect.min.x + brand_cluster_width, full_rect.min.y),
                Pos2::new(
                    (full_rect.max.x - right_controls_width)
                        .max(full_rect.min.x + brand_cluster_width),
                    full_rect.max.y,
                ),
            );
            if drag_rect.width() > 0.0 {
                let drag_resp = ui.interact(
                    drag_rect,
                    ui.scope_id().with("header_drag_region"),
                    Sense::click_and_drag(),
                );
                if drag_resp.double_clicked() {
                    ui.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
                } else if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                    ui.send_viewport_cmd(ViewportCommand::StartDrag);
                }
            }

            // 2. Top-left AlurStudio brand logo + wordmark.
            let brand_rect = Rect::from_min_size(
                full_rect.min,
                Vec2::new(brand_cluster_width, full_rect.height()),
            );
            let brand_resp = ui.interact(
                brand_rect,
                ui.scope_id().with("header_brand_region"),
                Sense::click_and_drag(),
            );
            if brand_resp.double_clicked() {
                ui.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
            } else if brand_resp.drag_started_by(egui::PointerButton::Primary) {
                ui.send_viewport_cmd(ViewportCommand::StartDrag);
            }

            let logo_size = Vec2::new(
                LayoutMetrics::BRAND_ICON_WIDTH,
                LayoutMetrics::BRAND_ICON_HEIGHT,
            );
            let logo_pos = Pos2::new(
                (full_rect.min.x + LayoutMetrics::HEADER_HORIZONTAL_PADDING).round(),
                (full_rect.center().y - logo_size.y * 0.5).round(),
            );
            let logo_rect = Rect::from_min_size(logo_pos, logo_size);
            let brand_color = rgb(Palette::BRAND_MUTED);
            if let Some(texture) = brand_mark {
                let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                ui.painter().image(texture.id(), logo_rect, uv, brand_color);
            } else {
                icons::draw_fallback_brand_mark(ui.painter(), logo_rect, brand_color);
            }

            let label_pos = Pos2::new(
                (logo_rect.max.x + LayoutMetrics::BRAND_ICON_GAP).round(),
                (full_rect.center().y - 0.5).round(),
            );
            ui.painter().text(
                label_pos,
                Align2::LEFT_CENTER,
                APP_NAME,
                FontId::new(
                    LayoutMetrics::BRAND_FONT_SIZE,
                    FontFamily::Name(BRAND_FONT_FAMILY.into()),
                ),
                brand_color,
            );

            // 3. Top-right cluster: [Share] [Help/Update] [Feedback] [Settings] | [-] [□] [x]
            render_right_cluster(
                ui,
                full_rect,
                state,
                sidebar_icons,
                cleartype_text,
                is_maximized,
            );
        });

    let _ = panel_response;
}

fn right_cluster_width() -> f32 {
    let utilities = HeaderUtilityAction::ALL.len() as f32;
    let utility_width = utilities * LayoutMetrics::UTILITY_BUTTON_SIZE
        + (utilities - 1.0) * LayoutMetrics::UTILITY_ICON_SPACING;
    let divider_section = LayoutMetrics::DIVIDER_HALF_GAP * 2.0 + 1.0;
    let window_controls =
        3.0 * LayoutMetrics::WINDOW_CONTROL_WIDTH + 2.0 * LayoutMetrics::UTILITY_ICON_SPACING;
    utility_width + divider_section + window_controls + LayoutMetrics::RIGHT_CLUSTER_PADDING
}

fn render_right_cluster(
    ui: &mut egui::Ui,
    header_rect: Rect,
    state: &mut HeaderState,
    sidebar_icons: &SidebarIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    is_maximized: bool,
) {
    // Exact CapCut REA geometry (`HomePageX` + `WinTitleBarButtons`, `1168×648`):
    // - 32×32 buttons (`radius: 6`), `4px` spacing (`36px` pitch), `17px` right margin (`Close` at `x=1119..1151`)
    // - `1×12` crisp `#34474A` vertical divider at `x=1042` (`4px` left/right gap -> `20.5px` center-to-divider)
    // - `16×16` exact utility SVGs centered at `+8,+8`; `32×32` exact FusionUI window SVGs
    let mut cursor_x = (header_rect.max.x - LayoutMetrics::RIGHT_CLUSTER_PADDING).round();
    let center_y = header_rect.center().y.round();
    let btn_size = LayoutMetrics::UTILITY_BUTTON_SIZE;
    let btn_top = (center_y - btn_size * 0.5).round();
    let spacing = LayoutMetrics::UTILITY_ICON_SPACING;
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

    // Window controls from right to left: Close, Maximize/Restore, Minimize (`32×32`, `spacing = 4`).
    let controls = [
        WindowControlAction::Close,
        WindowControlAction::ToggleMaximize,
        WindowControlAction::Minimize,
    ];

    for (idx, control) in controls.into_iter().enumerate() {
        let btn_rect = Rect::from_min_size(
            Pos2::new(cursor_x - LayoutMetrics::WINDOW_CONTROL_WIDTH, btn_top),
            Vec2::new(LayoutMetrics::WINDOW_CONTROL_WIDTH, btn_size),
        );
        cursor_x = btn_rect.min.x - if idx < 2 { spacing } else { 0.0 };

        let resp = ui.interact(
            btn_rect,
            ui.scope_id().with(("win_ctrl", control)),
            Sense::click(),
        );

        let is_close = matches!(control, WindowControlAction::Close);
        if resp.is_pointer_button_down_on() {
            let bg = if is_close {
                egui::Color32::from_rgb(0x45, 0x0B, 0x0B) // exact CapCut Close `pressColor`
            } else {
                egui::Color32::from_rgba_unmultiplied(255, 255, 255, 36)
            };
            ui.painter().rect_filled(btn_rect, CornerRadius::same(6), bg);
        } else if resp.hovered() {
            let bg = if is_close {
                egui::Color32::from_rgb(0xAE, 0x1C, 0x1C) // exact CapCut Close `hoverColor`
            } else {
                egui::Color32::from_rgba_unmultiplied(255, 255, 255, 23) // exact CapCut `#17ffffff`
            };
            ui.painter().rect_filled(btn_rect, CornerRadius::same(6), bg);
        }

        let win_tex = match control {
            WindowControlAction::Minimize => &sidebar_icons.header_win_minimize,
            WindowControlAction::ToggleMaximize if is_maximized => &sidebar_icons.header_win_restore,
            WindowControlAction::ToggleMaximize => &sidebar_icons.header_win_maximize,
            WindowControlAction::Close => &sidebar_icons.header_win_close,
        };
        ui.painter()
            .image(win_tex.id(), btn_rect, uv, egui::Color32::WHITE);

        if resp.clicked() {
            match control {
                WindowControlAction::Minimize => {
                    ui.send_viewport_cmd(ViewportCommand::Minimized(true));
                }
                WindowControlAction::ToggleMaximize => {
                    ui.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
                }
                WindowControlAction::Close => {
                    ui.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }
    }

    // Crisp 1×12 vertical hairline divider (`4px` right gap to Minimize, `4px` left gap to Settings).
    let div_x = (cursor_x - LayoutMetrics::DIVIDER_HALF_GAP - 1.0).round();
    let div_y = (center_y - LayoutMetrics::DIVIDER_HEIGHT * 0.5).round();
    ui.painter().rect_filled(
        Rect::from_min_size(Pos2::new(div_x, div_y), Vec2::new(1.0, LayoutMetrics::DIVIDER_HEIGHT)),
        CornerRadius::ZERO,
        egui::Color32::from_rgb(52, 71, 74), // exact CapCut sampled `#34474A`
    );
    cursor_x = div_x - LayoutMetrics::DIVIDER_HALF_GAP;

    // 4 utility buttons rendered right-to-left so visual left-to-right matches HeaderUtilityAction::ALL.
    for action in HeaderUtilityAction::ALL.iter().copied().rev() {
        let btn_rect = Rect::from_min_size(
            Pos2::new(cursor_x - btn_size, btn_top),
            Vec2::splat(btn_size),
        );
        cursor_x = btn_rect.min.x - spacing;

        let resp = ui.interact(
            btn_rect,
            ui.scope_id().with(("header_util", action.id())),
            Sense::click(),
        );

        let is_active = state.is_active(action);
        if is_active {
            ui.painter().rect_filled(
                btn_rect,
                CornerRadius::same(6),
                egui::Color32::from_rgba_unmultiplied(255, 255, 255, 36),
            );
        } else if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            ui.painter().rect_filled(
                btn_rect,
                CornerRadius::same(6),
                egui::Color32::from_rgba_unmultiplied(255, 255, 255, 23), // exact CapCut `#17ffffff`
            );
        }

        let icon_tex = match action {
            HeaderUtilityAction::Share => &sidebar_icons.header_share,
            HeaderUtilityAction::UpdateHelp => &sidebar_icons.header_update,
            HeaderUtilityAction::Feedback => &sidebar_icons.header_feedback,
            HeaderUtilityAction::Settings => &sidebar_icons.header_settings,
        };
        let icon_rect = Rect::from_min_size(
            Pos2::new((btn_rect.min.x + 8.0).round(), (btn_rect.min.y + 8.0).round()),
            Vec2::splat(16.0),
        );
        ui.painter()
            .image(icon_tex.id(), icon_rect, uv, egui::Color32::WHITE);

        if resp.clicked() {
            state.toggle_utility(action);
        }

        if action == HeaderUtilityAction::Settings && state.is_active(HeaderUtilityAction::Settings) {
            show_settings_popup(ui, btn_rect, state);
        } else if action == HeaderUtilityAction::Feedback
            && state.is_active(HeaderUtilityAction::Feedback)
        {
            show_feedback_popup(ui, btn_rect, state);
        } else if action == HeaderUtilityAction::Share && state.is_active(HeaderUtilityAction::Share)
        {
            show_share_history_modal(ui, state, sidebar_icons, cleartype_text);
        }

        if resp.hovered() && !state.is_active(action) {
            if action == HeaderUtilityAction::UpdateHelp {
                show_update_tooltip(ui, btn_rect);
            } else {
                show_header_tooltip(ui, btn_rect, action.label());
            }
        }
    }
}

/// Renders CapCut's exact REA-verified `HomePageSharedRecordX` (`860×702`, `#121212`)
/// floating modal window when the top-right Share icon is active.
fn show_share_history_modal(
    ui: &egui::Ui,
    state: &mut HeaderState,
    sidebar_icons: &SidebarIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let tab_id = egui::Id::NULL.with("share_history_tab");
    let sort_open_id = egui::Id::NULL.with("share_history_sort_open");
    let sort_idx_id = egui::Id::NULL.with("share_history_sort_idx");
    let dwm_hwnd_id = egui::Id::NULL.with("share_history_dwm_hwnd");
    let mut active_tab: usize = ui.ctx().data(|d| d.get_temp::<usize>(tab_id)).unwrap_or(0);
    let mut sort_open: bool = ui.ctx().data(|d| d.get_temp::<bool>(sort_open_id)).unwrap_or(false);
    let mut sort_idx: usize = ui.ctx().data(|d| d.get_temp::<usize>(sort_idx_id)).unwrap_or(0);
    let last_dwm_hwnd: isize = ui.ctx().data(|d| d.get_temp::<isize>(dwm_hwnd_id)).unwrap_or(0);

    let viewport_id = egui::ViewportId::from_hash_of("share_history_window");
    let builder = egui::ViewportBuilder::default()
        .with_title("Share history")
        .with_inner_size([860.0, 702.0])
        .with_min_inner_size([860.0, 702.0])
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(false);

    let mut close_window = false;
    let mut configured_hwnd = last_dwm_hwnd;
    ui.ctx()
        .show_viewport_immediate(viewport_id, builder, |vui, _class| {
            configured_hwnd =
                crate::app::configure_modal_windows_surface("Share history", configured_hwnd);
            let bg = egui::Color32::from_rgb(18, 18, 18); // exact CapCut `#121212`
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            // Windows 11 DWM renders the single 1px `#2F2F2F` rounded border; keep inner frame
            // borderless so there is no double 2px border or square stroke inside rounded corners.
            let frame = egui::Frame::NONE
                .fill(bg)
                .stroke(Stroke::NONE)
                .inner_margin(Margin::ZERO);

            egui::CentralPanel::default()
                .frame(frame)
                .show(vui, |ui| {
                    let full = ui.max_rect();
                    ui.set_min_size(full.size());

                    // 1. Draggable top titlebar strip (`y = 0..47`) + CapCut `winCloseBtn.svg` (`32×32`)
                    let close_rect = Rect::from_min_size(
                        Pos2::new((full.max.x - 32.0 - 4.0).round(), (full.min.y + 1.0).round()),
                        Vec2::splat(32.0),
                    );
                    let drag_rect = Rect::from_min_max(
                        full.min,
                        Pos2::new(close_rect.min.x, (full.min.y + 47.0).round()),
                    );
                    let drag_resp = ui.interact(
                        drag_rect,
                        egui::Id::NULL.with("share_modal_drag"),
                        Sense::click_and_drag(),
                    );
                    if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                        ui.send_viewport_cmd(ViewportCommand::StartDrag);
                    }

                    let close_resp = ui.interact(
                        close_rect,
                        egui::Id::NULL.with("share_modal_close"),
                        Sense::click(),
                    );
                    if close_resp.is_pointer_button_down_on() {
                        ui.painter().rect_filled(
                            close_rect,
                            CornerRadius::same(6),
                            egui::Color32::from_rgb(0x45, 0x0B, 0x0B),
                        );
                    } else if close_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        ui.painter().rect_filled(
                            close_rect,
                            CornerRadius::same(6),
                            egui::Color32::from_rgb(0xAE, 0x1C, 0x1C),
                        );
                    }
                    ui.painter().image(
                        sidebar_icons.header_win_close.id(),
                        close_rect,
                        uv,
                        egui::Color32::WHITE,
                    );
                    if close_resp.clicked() {
                        close_window = true;
                    }

                    // 2. Exact `HomePageCCShareRecordPanel.qml` `container` (`left/right = 16`, `top = 47`):
                    //    `titleArea` (`left/right += 8` -> `x = 24..836`, `y = 47..69`, `h = 22`)
                    let content_left = (full.min.x + 24.0).round();
                    let content_right = (full.max.x - 24.0).round();
                    let title_top = (full.min.y + 47.0).round();
                    let title_h = 22.0;

                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(content_left, (title_top + title_h * 0.5).round()),
                        "Share history",
                        18.0,
                        CtWeight::SemiBold,
                        egui::Color32::from_rgb(0xE0, 0xE0, 0xE0), // `LVColor.Text_Primary`
                        bg,
                    );

                    // `shareFileBtn` (`h = 22, r = 4, bg = #29292D`, `16×16` `share_files_icon.svg`, gap `4`, `12px` SemiBold)
                    let sf_text_w = cleartype_text.measure_width(
                        ui,
                        "Share files",
                        12.0,
                        CtWeight::SemiBold,
                        egui::Color32::from_rgb(0xFA, 0xFA, 0xFA),
                        egui::Color32::from_rgb(41, 41, 45),
                    );
                    let sf_w = (6.0 + 16.0 + 4.0 + sf_text_w + 6.0).round().max(92.0);
                    let sf_rect = Rect::from_min_size(
                        Pos2::new((content_right - sf_w).round(), title_top),
                        Vec2::new(sf_w, title_h),
                    );
                    let sf_resp = ui.interact(
                        sf_rect,
                        egui::Id::NULL.with("share_modal_share_files"),
                        Sense::click(),
                    );
                    let sf_bg = if sf_resp.is_pointer_button_down_on() {
                        egui::Color32::from_rgb(32, 32, 36)
                    } else if sf_resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        egui::Color32::from_rgb(56, 56, 61)
                    } else {
                        egui::Color32::from_rgb(41, 41, 45) // exact CapCut `#29292D`
                    };
                    ui.painter().rect_filled(sf_rect, CornerRadius::same(4), sf_bg);
                    ui.painter().image(
                        sidebar_icons.share_files.id(),
                        Rect::from_min_size(
                            Pos2::new((sf_rect.min.x + 6.0).round(), (sf_rect.min.y + 3.0).round()),
                            Vec2::splat(16.0),
                        ),
                        uv,
                        egui::Color32::WHITE,
                    );
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new((sf_rect.min.x + 26.0).round(), sf_rect.center().y.round()),
                        "Share files",
                        12.0,
                        CtWeight::SemiBold,
                        egui::Color32::from_rgb(0xFA, 0xFA, 0xFA),
                        sf_bg,
                    );

                    // 3. `operationBar` (`top = titleArea.bottom + 20 = 89`, `h = 24`, `x = 24..836`)
                    let op_top = (title_top + title_h + 20.0).round();
                    let op_h = 24.0;
                    let op_cy = (op_top + op_h * 0.5).round();

                    let mut tab_x = content_left;
                    for (idx, label) in ["Shared with you", "Shared by you"].into_iter().enumerate() {
                        let is_sel = active_tab == idx;
                        let weight = if is_sel {
                            CtWeight::SemiBold
                        } else {
                            CtWeight::Regular
                        };
                        let fg = if is_sel {
                            egui::Color32::from_rgb(0xE0, 0xE0, 0xE0) // `LVColor.Text_Primary`
                        } else {
                            egui::Color32::from_rgb(0x8F, 0x8F, 0x8F) // `LVColor.Text_Tertiary`
                        };
                        let tw = cleartype_text.measure_width(ui, label, 11.0, weight, fg, bg);
                        let tab_rect = Rect::from_min_size(
                            Pos2::new(tab_x, op_top),
                            Vec2::new(tw.ceil(), op_h),
                        );
                        let resp = ui.interact(
                            tab_rect,
                            egui::Id::NULL.with(("share_modal_tab", idx)),
                            Sense::click(),
                        );
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if resp.clicked() && active_tab != idx {
                            active_tab = idx;
                            ui.ctx().data_mut(|d| d.insert_temp(tab_id, active_tab));
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(tab_x, op_cy),
                            label,
                            11.0,
                            weight,
                            fg,
                            bg,
                        );
                        tab_x = (tab_x + tw + 20.0).round(); // exact `spacing: 20`
                    }

                    // `ShareRecordSortBtn` (`Sort` + `7px` gap + `14×12` `menu_sort.svg`, `h = 24, r = 4`)
                    let sort_fg = egui::Color32::from_rgb(0xFA, 0xFA, 0xFA);
                    let sort_tw = cleartype_text.measure_width(
                        ui,
                        "Sort",
                        11.0,
                        CtWeight::Regular,
                        sort_fg,
                        bg,
                    );
                    let sort_pad_l = 8.0;
                    let sort_pad_r = 14.0;
                    let sort_w = (sort_pad_l + sort_tw + 7.0 + 14.0 + sort_pad_r).round();
                    let sort_rect = Rect::from_min_size(
                        Pos2::new((content_right - sort_w).round(), op_top),
                        Vec2::new(sort_w, op_h),
                    );
                    let sort_resp = ui.interact(
                        sort_rect,
                        egui::Id::NULL.with("share_modal_sort_btn"),
                        Sense::click(),
                    );
                    let sort_bg = if sort_resp.is_pointer_button_down_on() {
                        egui::Color32::from_rgb(36, 36, 40)
                    } else if sort_resp.hovered() || sort_open {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        egui::Color32::from_rgb(38, 38, 41)
                    } else {
                        bg
                    };
                    if sort_bg != bg {
                        ui.painter()
                            .rect_filled(sort_rect, CornerRadius::same(4), sort_bg);
                    }
                    let sort_text_x = (sort_rect.min.x + sort_pad_l).round();
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(sort_text_x, op_cy),
                        "Sort",
                        11.0,
                        CtWeight::Regular,
                        sort_fg,
                        sort_bg,
                    );
                    let sort_icon_x = (sort_text_x + sort_tw + 7.0).round();
                    ui.painter().image(
                        sidebar_icons.share_sort.id(),
                        Rect::from_min_size(
                            Pos2::new(sort_icon_x, (op_cy - 6.0).round()),
                            Vec2::new(14.0, 12.0),
                        ),
                        uv,
                        egui::Color32::WHITE,
                    );
                    if sort_resp.clicked() {
                        sort_open = !sort_open;
                        ui.ctx().data_mut(|d| d.insert_temp(sort_open_id, sort_open));
                    }

                    // 4. `listStackLayout` (`y = op_top + 24 + 8 = 121` to `full.max.y - 8 = 694`, `cy = 407.5`):
                    //    Exact `ListDataEmptyPage.qml` (`96×96` `no_backuped.svg` anchored `8px` above centered `12px` caption)
                    let list_top = op_top + op_h + 8.0;
                    let list_bottom = (full.max.y - 8.0).max(list_top + 160.0);
                    let center_x = full.center().x.round();
                    let text_cy = ((list_top + list_bottom) * 0.5).round();
                    let text_top = (text_cy - 7.0).round();

                    let img_rect = Rect::from_min_size(
                        Pos2::new((center_x - 48.0).round(), (text_top - 8.0 - 96.0).round()),
                        Vec2::splat(96.0),
                    );
                    ui.painter().image(
                        sidebar_icons.share_empty_cloud.id(),
                        img_rect,
                        uv,
                        egui::Color32::WHITE,
                    );

                    let msg = if active_tab == 0 {
                        "Videos shared with you will appear here."
                    } else {
                        "Videos you shared with others will appear here."
                    };
                    cleartype_text.paint_center_w(
                        ui,
                        Pos2::new(center_x, text_cy),
                        msg,
                        12.0,
                        CtWeight::Regular,
                        egui::Color32::from_rgb(0x79, 0x77, 0x76), // exact CapCut `LVColor.Text_Placeholder`
                        bg,
                    );

                    // Exact `ShareRecordSharedListPanel.qml`: "Shared by you" empty page shows cyan `Share files` button (`w=72, h=22, y=text.y+28`)
                    if active_tab == 1 {
                        let cta_rect = Rect::from_min_size(
                            Pos2::new((center_x - 36.0).round(), (text_top + 28.0).round()),
                            Vec2::new(72.0, 22.0),
                        );
                        let cta_resp = ui.interact(
                            cta_rect,
                            egui::Id::NULL.with("share_modal_empty_cta"),
                            Sense::click(),
                        );
                        let cta_bg = if cta_resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            egui::Color32::from_rgb(0x34, 0xDF, 0xEC)
                        } else {
                            egui::Color32::from_rgb(0x00, 0xE1, 0xEC)
                        };
                        ui.painter()
                            .rect_filled(cta_rect, CornerRadius::same(4), cta_bg);
                        cleartype_text.paint_center_w(
                            ui,
                            cta_rect.center().round(),
                            "Share files",
                            11.0,
                            CtWeight::SemiBold,
                            egui::Color32::from_rgb(13, 13, 13),
                            cta_bg,
                        );
                    }

                    // 5. `ShareRecordSortBtn` dropdown menu (`LVMenu`, `#303030`, `r = 8`, 2×28px rows)
                    if sort_open {
                        let popup_size = Vec2::new(142.0, 62.0);
                        let popup_pos = Pos2::new(
                            (sort_rect.max.x - popup_size.x).round(),
                            (sort_rect.max.y + 4.0).round(),
                        );
                        let popup_rect = Rect::from_min_size(popup_pos, popup_size);
                        let mut close_sort = false;

                        egui::Area::new(egui::Id::NULL.with("share_modal_sort_menu"))
                            .order(egui::Order::Foreground)
                            .fixed_pos(popup_pos)
                            .interactable(true)
                            .show(ui.ctx(), |ui| {
                                let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
                                let menu_bg = egui::Color32::from_rgb(48, 48, 48);
                                ui.painter().rect_filled(
                                    rect.translate(Vec2::new(0.0, 3.0)).expand(2.0),
                                    CornerRadius::same(9),
                                    egui::Color32::from_rgba_unmultiplied(0, 0, 0, 72),
                                );
                                ui.painter().rect(
                                    rect,
                                    CornerRadius::same(8),
                                    menu_bg,
                                    Stroke::new(1.0, egui::Color32::from_rgb(36, 36, 36)),
                                    egui::StrokeKind::Inside,
                                );

                                for (idx, label) in
                                    ["Newest to oldest", "Oldest to newest"].into_iter().enumerate()
                                {
                                    let row_rect = Rect::from_min_size(
                                        Pos2::new(
                                            rect.min.x + 4.0,
                                            (rect.min.y + 3.0 + (idx as f32) * 28.0).round(),
                                        ),
                                        Vec2::new(rect.width() - 8.0, 28.0),
                                    );
                                    let resp = ui.interact(
                                        row_rect,
                                        egui::Id::NULL.with(("share_sort_opt", idx)),
                                        Sense::click(),
                                    );
                                    let row_bg = if resp.hovered() {
                                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                        ui.painter().rect_filled(
                                            row_rect.shrink2(Vec2::new(0.0, 1.0)),
                                            CornerRadius::same(4),
                                            egui::Color32::from_rgba_unmultiplied(255, 255, 255, 20),
                                        );
                                        egui::Color32::from_rgb(64, 64, 64)
                                    } else {
                                        menu_bg
                                    };
                                    if sort_idx == idx {
                                        ui.painter().image(
                                            sidebar_icons.projects_menu_check.id(),
                                            Rect::from_min_size(
                                                Pos2::new(
                                                    row_rect.min.x,
                                                    (row_rect.center().y - 14.0).round(),
                                                ),
                                                Vec2::splat(28.0),
                                            ),
                                            uv,
                                            egui::Color32::WHITE,
                                        );
                                    }
                                    cleartype_text.paint_left_center_w(
                                        ui,
                                        Pos2::new(
                                            (rect.min.x + 32.0).round(),
                                            row_rect.center().y.round(),
                                        ),
                                        label,
                                        11.0,
                                        CtWeight::Medium,
                                        egui::Color32::from_rgb(0xFA, 0xFA, 0xFA),
                                        row_bg,
                                    );
                                    if resp.clicked() {
                                        sort_idx = idx;
                                        ui.ctx().data_mut(|d| d.insert_temp(sort_idx_id, sort_idx));
                                        close_sort = true;
                                    }
                                }
                            });

                        let clicked_out = ui.input(|i| {
                            i.pointer.primary_pressed()
                                && i.pointer
                                    .interact_pos()
                                    .is_some_and(|p| !popup_rect.contains(p) && !sort_rect.contains(p))
                        });
                        if close_sort || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                            sort_open = false;
                            ui.ctx().data_mut(|d| d.insert_temp(sort_open_id, false));
                        }
                    }
                });

            if vui.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)) {
                close_window = true;
            }
        });

    if configured_hwnd != last_dwm_hwnd {
        ui.ctx().data_mut(|d| d.insert_temp(dwm_hwnd_id, configured_hwnd));
    }
    if close_window || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        state.active_utility = None;
        ui.ctx().data_mut(|d| {
            d.insert_temp(sort_open_id, false);
            d.insert_temp(dwm_hwnd_id, 0_isize);
        });
    }
}

/// Renders the compact Feedback / Notifications dropdown menu below the `!` icon.
fn show_feedback_popup(ui: &egui::Ui, anchor_rect: Rect, state: &mut HeaderState) {
    let menu_width = 140.0;
    let screen_max_x = ui.ctx().content_rect().max.x;
    let x = (anchor_rect.left() - 10.0).clamp(8.0, (screen_max_x - menu_width - 10.0).max(8.0));
    let y = anchor_rect.max.y + 5.0;

    let area_resp = egui::Area::new(ui.scope_id().with("feedback_dropdown_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::new(x, y))
        .show(ui.ctx(), |ui| {
            let frame = egui::Frame::NONE
                .fill(egui::Color32::from_rgb(35, 37, 39))
                .stroke(Stroke::new(1.0, egui::Color32::from_rgb(50, 52, 54)))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(6, 5))
                .shadow(egui::Shadow {
                    offset: [0, 6],
                    blur: 16,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(110),
                });

            frame.show(ui, |ui| {
                ui.set_width(menu_width - 14.0);
                ui.spacing_mut().item_spacing.y = 1.0;

                for label in ["Feedback", "Notifications"] {
                    if draw_popup_menu_row(ui, label, false).clicked() {
                        state.active_utility = None;
                    }
                }
            });
        });

    let clicked_outside = ui.input(|i| {
        i.pointer.primary_clicked()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !area_resp.response.rect.contains(p) && !anchor_rect.contains(p))
    });
    if clicked_outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        state.active_utility = None;
    }
}

/// Renders the CapCut-style Settings dropdown menu anchored below the Settings button.
fn show_settings_popup(ui: &egui::Ui, anchor_rect: Rect, state: &mut HeaderState) {
    let menu_width = 190.0;
    let screen_max_x = ui.ctx().content_rect().max.x;
    let x = (anchor_rect.left() - 6.0).clamp(8.0, (screen_max_x - menu_width - 10.0).max(8.0));
    let y = anchor_rect.max.y + 5.0;

    let area_resp = egui::Area::new(ui.scope_id().with("settings_dropdown_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::new(x, y))
        .show(ui.ctx(), |ui| {
            let frame = egui::Frame::NONE
                .fill(egui::Color32::from_rgb(35, 37, 39))
                .stroke(Stroke::new(1.0, egui::Color32::from_rgb(50, 52, 54)))
                .corner_radius(CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(6, 5))
                .shadow(egui::Shadow {
                    offset: [0, 6],
                    blur: 16,
                    spread: 0,
                    color: egui::Color32::from_black_alpha(110),
                });

            frame.show(ui, |ui| {
                ui.set_width(menu_width - 14.0);
                ui.spacing_mut().item_spacing.y = 1.0;

                let group1 = [
                    ("Settings", false),
                    ("Manage spaces", false),
                    ("Billing", false),
                    ("Redeem code or gift card", false),
                ];
                let version_label = format!("Version ({})", env!("CARGO_PKG_VERSION"));
                let group2 = [
                    ("Trust Center", false),
                    ("Terms and Policies", true),
                    ("Third-party copyright", false),
                    ("Environment Testing", false),
                    (version_label.as_str(), false),
                    ("Account", true),
                ];

                for (label, has_submenu) in group1 {
                    if draw_popup_menu_row(ui, label, has_submenu).clicked() {
                        state.active_utility = None;
                    }
                }

                ui.add_space(3.0);
                let (div_rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 1.0),
                    Sense::hover(),
                );
                ui.painter().line_segment(
                    [
                        Pos2::new(div_rect.left() + 4.0, div_rect.center().y),
                        Pos2::new(div_rect.right() - 4.0, div_rect.center().y),
                    ],
                    Stroke::new(1.0, egui::Color32::from_rgb(52, 54, 56)),
                );
                ui.add_space(3.0);

                for (label, has_submenu) in group2 {
                    if draw_popup_menu_row(ui, label, has_submenu).clicked() {
                        state.active_utility = None;
                    }
                }
            });
        });

    let clicked_outside = ui.input(|i| {
        i.pointer.primary_clicked()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !area_resp.response.rect.contains(p) && !anchor_rect.contains(p))
    });
    if clicked_outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        state.active_utility = None;
    }
}

fn draw_popup_menu_row(ui: &mut egui::Ui, label: &str, has_submenu: bool) -> egui::Response {
    let row_size = egui::vec2(ui.available_width(), 25.0);
    let (rect, resp) = ui.allocate_exact_size(row_size, Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(5),
            egui::Color32::from_rgb(48, 50, 53),
        );
    }

    let text_color = if resp.hovered() {
        egui::Color32::from_rgb(248, 249, 250)
    } else {
        egui::Color32::from_rgb(228, 230, 232)
    };
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        FontId::proportional(11.5),
        text_color,
    );
    let text_x = (rect.left() + 8.0).round();
    let text_y = (rect.center().y - galley.size().y * 0.5).round();
    ui.painter()
        .galley(Pos2::new(text_x, text_y), galley, text_color);

    if has_submenu {
        let cx = rect.right() - 10.0;
        let cy = rect.center().y;
        let chevron = Stroke::new(1.5, egui::Color32::from_rgb(205, 208, 212));
        ui.painter().line_segment(
            [Pos2::new(cx - 2.5, cy - 3.5), Pos2::new(cx + 1.5, cy)],
            chevron,
        );
        ui.painter().line_segment(
            [Pos2::new(cx + 1.5, cy), Pos2::new(cx - 2.5, cy + 3.5)],
            chevron,
        );
    }

    resp
}

/// Renders the 2-line Update status tooltip (`You're up to date` + version) below the `↑` icon.
fn show_update_tooltip(ui: &egui::Ui, anchor_rect: Rect) {
    let tooltip_painter = ui.ctx().layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        ui.scope_id().with("update_header_tooltip"),
    ));
    let title_galley = tooltip_painter.layout_no_wrap(
        "You're up to date".to_owned(),
        FontId::proportional(11.5),
        egui::Color32::from_rgb(220, 224, 226),
    );
    let sub_galley = tooltip_painter.layout_no_wrap(
        format!("Your current version: {}", env!("CARGO_PKG_VERSION")),
        FontId::proportional(10.0),
        egui::Color32::from_rgb(150, 155, 160),
    );
    let pad = egui::vec2(10.0, 6.0);
    let line_gap = 2.0;
    let content_w = title_galley.size().x.max(sub_galley.size().x);
    let content_h = title_galley.size().y + line_gap + sub_galley.size().y;
    let size = egui::vec2(content_w, content_h) + pad * 2.0;
    let screen_max_x = ui.ctx().content_rect().max.x;
    let x = (anchor_rect.center().x - size.x * 0.5)
        .clamp(4.0, (screen_max_x - size.x - 4.0).max(4.0));
    let y = anchor_rect.max.y + 8.0;
    let pill_rect = Rect::from_min_size(Pos2::new(x, y), size);

    tooltip_painter.rect_filled(
        pill_rect,
        CornerRadius::same(6),
        egui::Color32::from_rgb(20, 20, 20),
    );
    let title_pos = Pos2::new((pill_rect.min.x + pad.x).round(), (pill_rect.min.y + pad.y).round());
    let sub_pos = Pos2::new(
        title_pos.x,
        (title_pos.y + title_galley.size().y + line_gap).round(),
    );
    tooltip_painter.galley(title_pos, title_galley, egui::Color32::WHITE);
    tooltip_painter.galley(sub_pos, sub_galley, egui::Color32::WHITE);
}

/// Renders a compact dark pill tooltip centered beneath the hovered header control.
fn show_header_tooltip(ui: &egui::Ui, anchor_rect: Rect, text: &str) {
    let tooltip_painter = ui.ctx().layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        ui.scope_id().with("header_tooltip"),
    ));
    let galley = tooltip_painter.layout_no_wrap(
        text.to_owned(),
        FontId::proportional(10.5),
        egui::Color32::from_rgb(193, 198, 197),
    );
    let pad = egui::vec2(7.0, 2.0);
    let size = galley.size() + pad * 2.0;
    let screen_max_x = ui.ctx().content_rect().max.x;
    let x = (anchor_rect.center().x - size.x * 0.5)
        .clamp(4.0, (screen_max_x - size.x - 4.0).max(4.0));
    let y = anchor_rect.max.y - 2.0;
    let pill_rect = Rect::from_min_size(Pos2::new(x, y), size);

    tooltip_painter.rect_filled(
        pill_rect,
        CornerRadius::same(4),
        egui::Color32::from_rgb(20, 20, 20),
    );
    tooltip_painter.galley(pill_rect.min + pad, galley, egui::Color32::WHITE);
}
