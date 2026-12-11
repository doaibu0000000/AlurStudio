//! CapCut Desktop 9.9-matched Editor workspace UI (`MainWindow.qml`, `MainWindowStyleTitleBar.qml`,
//! `NewTabPanel.qml`, `LocalMediaImport2.qml`, `ProjectConfigView.qml`, `MainTimeLine.qml`,
//! `Player.qml`, and `CommonAgentCollapsedBubble.qml`).

use capcut_core::APP_NAME;
use capcut_core::editor::{
    EditorLayoutMetrics, EditorLayoutMode, EditorPalette, EditorWorkspaceState, MediaMainTab,
    MediaTreeChild, MediaTreeGroup, TimelineSelectTool,
};
use capcut_core::header::WindowControlAction;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense, Shape,
    Stroke, StrokeKind, Vec2, ViewportCommand,
};

use crate::app::{BRAND_FONT_FAMILY, rgb};
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;
use crate::icons;
use crate::svg_icons::SidebarIconTextures;

/// Actions returned from the Editor workspace back to `AlurStudioApp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorCommand {
    BackToHome,
    NewProject,
}

/// Ephemeral UI interaction state owned by the Editor shell (popups, scroll offsets, dialogs).
#[derive(Debug, Default)]
pub struct EditorUiState {
    pub menu_open: bool,
    pub layout_menu_open: bool,
    pub select_tool_menu_open: bool,
    pub player_menu_open: bool,
    pub modify_dialog_open: bool,
    pub editing_title: bool,
    pub title_draft: String,
    pub media_tab_scroll_x: f32,
    pub media_tree_scroll_y: f32,
    pub details_scroll_y: f32,
    pub editpilot_offset: Vec2,
    pub status_toast: Option<(String, f64)>,
}

impl EditorUiState {
    fn show_toast(&mut self, msg: impl Into<String>, now: f64) {
        self.status_toast = Some((msg.into(), now));
    }
}

/// Computed rectangles for the 4 docked editor panels inside `grid_rect`.
#[derive(Debug, Clone, Copy)]
pub struct EditorPanelRects {
    pub media: Rect,
    pub details: Rect,
    pub timeline: Rect,
    pub player: Rect,
    /// Interactive splitter gutters: `(horizontal_media_details, vertical_top_timeline, vertical_left_player)`.
    pub split_media_details: Rect,
    pub split_top_timeline: Rect,
    pub split_left_player: Rect,
}

/// Computes pixel-aligned docked panel rects matching CapCut `EditorLayout.qml`
/// (`layout_vertical.svg`, `layout_default.svg`, `layout_media.svg`, `layout_adjustment.svg`).
#[must_use]
pub fn compute_panel_rects(grid: Rect, state: &EditorWorkspaceState) -> EditorPanelRects {
    let gap = EditorLayoutMetrics::PANEL_GAP;
    let avail_h = (grid.height() - gap).max(240.0);
    let top_h = (avail_h * state.top_timeline_ratio.clamp(0.32, 0.72))
        .round()
        .clamp(220.0, (avail_h - 150.0).max(220.0));
    let top_max_y = grid.min.y + top_h;
    let timeline_min_y = top_max_y + gap;

    match state.layout_mode {
        EditorLayoutMode::Vertical => {
            let avail_w = (grid.width() - gap).max(300.0);
            let left_w = (avail_w * state.left_column_ratio.clamp(0.48, 0.78))
                .round()
                .clamp(420.0, (avail_w - 220.0).max(420.0));
            let left_max_x = grid.min.x + left_w;
            let player_min_x = left_max_x + gap;

            let top_avail_w = (left_w - gap).max(200.0);
            let media_w = (top_avail_w * state.media_details_ratio.clamp(0.32, 0.68))
                .round()
                .clamp(220.0, (top_avail_w - 200.0).max(220.0));
            let media_max_x = grid.min.x + media_w;
            let details_min_x = media_max_x + gap;

            EditorPanelRects {
                media: Rect::from_min_max(grid.min, Pos2::new(media_max_x, top_max_y)),
                details: Rect::from_min_max(
                    Pos2::new(details_min_x, grid.min.y),
                    Pos2::new(left_max_x, top_max_y),
                ),
                timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, timeline_min_y),
                    Pos2::new(left_max_x, grid.max.y),
                ),
                player: Rect::from_min_max(
                    Pos2::new(player_min_x, grid.min.y),
                    grid.max,
                ),
                split_media_details: Rect::from_min_max(
                    Pos2::new(media_max_x, grid.min.y),
                    Pos2::new(details_min_x, top_max_y),
                ),
                split_top_timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, top_max_y),
                    Pos2::new(left_max_x, timeline_min_y),
                ),
                split_left_player: Rect::from_min_max(
                    Pos2::new(left_max_x, grid.min.y),
                    Pos2::new(player_min_x, grid.max.y),
                ),
            }
        }
        EditorLayoutMode::Default | EditorLayoutMode::Generative => {
            let avail_w = (grid.width() - 2.0 * gap).max(360.0);
            let media_frac = if state.layout_mode == EditorLayoutMode::Generative {
                0.42
            } else {
                0.32
            };
            let details_frac = if state.layout_mode == EditorLayoutMode::Generative {
                0.24
            } else {
                0.28
            };
            let media_w = (avail_w * media_frac).round().max(220.0);
            let details_w = (avail_w * details_frac).round().max(210.0);
            let media_max_x = grid.min.x + media_w;
            let player_min_x = media_max_x + gap;
            let details_min_x = (grid.max.x - details_w).max(player_min_x + 180.0);
            let player_max_x = details_min_x - gap;

            EditorPanelRects {
                media: Rect::from_min_max(grid.min, Pos2::new(media_max_x, top_max_y)),
                player: Rect::from_min_max(
                    Pos2::new(player_min_x, grid.min.y),
                    Pos2::new(player_max_x, top_max_y),
                ),
                details: Rect::from_min_max(
                    Pos2::new(details_min_x, grid.min.y),
                    Pos2::new(grid.max.x, top_max_y),
                ),
                timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, timeline_min_y),
                    grid.max,
                ),
                split_media_details: Rect::from_min_max(
                    Pos2::new(media_max_x, grid.min.y),
                    Pos2::new(player_min_x, top_max_y),
                ),
                split_top_timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, top_max_y),
                    Pos2::new(grid.max.x, timeline_min_y),
                ),
                split_left_player: Rect::from_min_max(
                    Pos2::new(player_max_x, grid.min.y),
                    Pos2::new(details_min_x, top_max_y),
                ),
            }
        }
        EditorLayoutMode::Media => {
            // `layout_media.svg`: full-height Left Media; Top-Right Player | Details; Bottom-Right Timeline.
            let avail_w = (grid.width() - gap).max(300.0);
            let media_w = (avail_w * 0.34).round().clamp(260.0, (avail_w - 420.0).max(260.0));
            let media_max_x = grid.min.x + media_w;
            let right_min_x = media_max_x + gap;
            let right_w = (grid.max.x - right_min_x - gap).max(200.0);
            let player_w = (right_w * 0.52).round().max(180.0);
            let player_max_x = right_min_x + player_w;
            let details_min_x = player_max_x + gap;

            EditorPanelRects {
                media: Rect::from_min_max(grid.min, Pos2::new(media_max_x, grid.max.y)),
                player: Rect::from_min_max(
                    Pos2::new(right_min_x, grid.min.y),
                    Pos2::new(player_max_x, top_max_y),
                ),
                details: Rect::from_min_max(
                    Pos2::new(details_min_x, grid.min.y),
                    Pos2::new(grid.max.x, top_max_y),
                ),
                timeline: Rect::from_min_max(
                    Pos2::new(right_min_x, timeline_min_y),
                    grid.max,
                ),
                split_media_details: Rect::from_min_max(
                    Pos2::new(media_max_x, grid.min.y),
                    Pos2::new(right_min_x, grid.max.y),
                ),
                split_top_timeline: Rect::from_min_max(
                    Pos2::new(right_min_x, top_max_y),
                    Pos2::new(grid.max.x, timeline_min_y),
                ),
                split_left_player: Rect::from_min_max(
                    Pos2::new(player_max_x, grid.min.y),
                    Pos2::new(details_min_x, top_max_y),
                ),
            }
        }
        EditorLayoutMode::Attributes => {
            // `layout_adjustment.svg`: full-height Right Details; Top-Left Media | Player; Bottom-Left Timeline.
            let avail_w = (grid.width() - gap).max(300.0);
            let left_w = (avail_w * state.left_column_ratio.clamp(0.48, 0.78))
                .round()
                .clamp(420.0, (avail_w - 240.0).max(420.0));
            let left_max_x = grid.min.x + left_w;
            let details_min_x = left_max_x + gap;

            let top_avail_w = (left_w - gap).max(200.0);
            let media_w = (top_avail_w * state.media_details_ratio.clamp(0.32, 0.68))
                .round()
                .clamp(220.0, (top_avail_w - 200.0).max(220.0));
            let media_max_x = grid.min.x + media_w;
            let player_min_x = media_max_x + gap;

            EditorPanelRects {
                media: Rect::from_min_max(grid.min, Pos2::new(media_max_x, top_max_y)),
                player: Rect::from_min_max(
                    Pos2::new(player_min_x, grid.min.y),
                    Pos2::new(left_max_x, top_max_y),
                ),
                timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, timeline_min_y),
                    Pos2::new(left_max_x, grid.max.y),
                ),
                details: Rect::from_min_max(
                    Pos2::new(details_min_x, grid.min.y),
                    grid.max,
                ),
                split_media_details: Rect::from_min_max(
                    Pos2::new(media_max_x, grid.min.y),
                    Pos2::new(player_min_x, top_max_y),
                ),
                split_top_timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, top_max_y),
                    Pos2::new(left_max_x, timeline_min_y),
                ),
                split_left_player: Rect::from_min_max(
                    Pos2::new(left_max_x, grid.min.y),
                    Pos2::new(details_min_x, grid.max.y),
                ),
            }
        }
    }
}

/// Renders the full CapCut 9.9-matched Editor workspace inside `ui` and returns any navigation command.
#[allow(clippy::too_many_arguments)]
pub fn show_editor_workspace(
    ui: &mut egui::Ui,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    brand_mark: Option<&egui::TextureHandle>,
    sidebar_icons: &SidebarIconTextures,
    editor_icons: &mut EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    is_maximized: bool,
) -> Option<EditorCommand> {
    editor_icons.ensure_scale(ui.ctx());
    let full = ui.max_rect();
    ui.painter().rect_filled(full, CornerRadius::ZERO, rgb(EditorPalette::WINDOW_BG));

    let mut command: Option<EditorCommand> = None;

    // 1. Custom 36px Editor Title Bar (`MainWindowStyleTitleBar.qml`).
    let titlebar_rect = Rect::from_min_size(
        full.min,
        Vec2::new(full.width(), EditorLayoutMetrics::TITLEBAR_HEIGHT),
    );
    show_title_bar(
        ui,
        titlebar_rect,
        state,
        ui_state,
        brand_mark,
        sidebar_icons,
        editor_icons,
        cleartype_text,
        is_maximized,
        &mut command,
    );

    // 2. Docked Panel Grid (`MainWindow.qml`: margins 8 left/right/bottom, top = 36).
    let m = EditorLayoutMetrics::OUTER_MARGIN;
    let grid = Rect::from_min_max(
        Pos2::new(full.min.x + m, titlebar_rect.max.y),
        Pos2::new((full.max.x - m).max(full.min.x + 320.0), (full.max.y - m).max(titlebar_rect.max.y + 200.0)),
    );
    let rects = compute_panel_rects(grid, state);

    // Interactive resize splitters in the 6px dark gaps.
    handle_panel_splitters(ui, grid, &rects, state);

    // 3. Render the 4 docked panels.
    show_media_panel(ui, rects.media, state, ui_state, editor_icons, cleartype_text);
    show_details_panel(ui, rects.details, state, ui_state, editor_icons, cleartype_text);
    show_timeline_panel(ui, rects.timeline, state, ui_state, editor_icons, cleartype_text);
    show_player_panel(ui, rects.player, state, ui_state, editor_icons, cleartype_text);

    // 4. Floating bottom-right `EditPilot` capsule (`CommonAgentCollapsedBubble.qml`).
    show_editpilot_pill(ui, full, ui_state, editor_icons, cleartype_text);

    // 5. Optional Modify Project Settings modal dialog.
    if ui_state.modify_dialog_open {
        show_modify_dialog(ui, full, state, ui_state, cleartype_text);
    }

    // 6. Subtle non-blocking status toast (auto-fades after 2.4s).
    show_status_toast(ui, full, ui_state, cleartype_text);

    command
}

#[allow(clippy::too_many_arguments)]
fn show_title_bar(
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
    ui.painter().image(
        editor_icons.menu_arrow_down.id(),
        Rect::from_min_size(
            Pos2::new((menu_rect.max.x - 15.0).round(), (cy - 3.5).round()),
            Vec2::new(10.0, 7.0),
        ),
        uv,
        Color32::from_rgb(0xC8, 0xC8, 0xCE),
    );
    if menu_resp.clicked() {
        ui_state.menu_open = !ui_state.menu_open;
        ui_state.layout_menu_open = false;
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
        ui_state.show_toast("Share for review ready", now);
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
    let credits_bg = if credits_resp.hovered() {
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
        ui_state.show_toast(format!("Remaining credits: {}", state.credits_balance), now);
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
        ui_state.show_toast("Shortcuts: Ctrl+N New · Ctrl+W Home · Ctrl+B Split", now);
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
    let layout_icon_tex = if ui_state.layout_menu_open {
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
        show_main_menu_popup(ui, menu_rect, state, ui_state, cleartype_text, command);
    }
    if ui_state.layout_menu_open {
        show_layout_menu_popup(ui, rect, layout_rect, state, ui_state, editor_icons, cleartype_text);
    }
}

fn show_main_menu_popup(
    ui: &egui::Ui,
    anchor: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    command: &mut Option<EditorCommand>,
) {
    let menu_w = 190.0;
    let items: &[Option<(&str, &str)>] = &[
        Some(("New project", "Ctrl+N")),
        Some(("Back to home page", "Ctrl+W")),
        None,
        Some(("Modify project settings", "")),
        Some(("Switch layout", "")),
        None,
        Some(("Exit", "Alt+F4")),
    ];
    let mut menu_h = 10.0;
    for it in items {
        menu_h += if it.is_some() { 28.0 } else { 9.0 };
    }
    let popup_pos = Pos2::new(anchor.min.x, anchor.max.y + 4.0);
    let popup_rect = Rect::from_min_size(popup_pos, Vec2::new(menu_w, menu_h));
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_main_menu_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_rect.size(), Sense::hover());
            let menu_bg = Color32::from_rgb(0x2E, 0x2E, 0x32);
            ui.painter().rect_filled(
                rect.translate(Vec2::new(0.0, 3.0)).expand(2.0),
                CornerRadius::same(9),
                Color32::from_rgba_unmultiplied(0, 0, 0, 84),
            );
            ui.painter().rect(
                rect,
                CornerRadius::same(8),
                menu_bg,
                Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x42)),
                StrokeKind::Inside,
            );

            let mut y = rect.min.y + 5.0;
            for (idx, entry) in items.iter().enumerate() {
                match entry {
                    None => {
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(rect.min.x + 10.0, (y + 4.0).round()),
                                Vec2::new(rect.width() - 20.0, 1.0),
                            ),
                            CornerRadius::ZERO,
                            Color32::from_rgb(0x3D, 0x3D, 0x42),
                        );
                        y += 9.0;
                    }
                    Some((label, shortcut)) => {
                        let row = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, y),
                            Vec2::new(rect.width() - 8.0, 28.0),
                        );
                        let resp = ui.interact(row, egui::Id::NULL.with(("ed_mm_row", idx)), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            let h = Color32::from_rgb(0x3E, 0x3E, 0x44);
                            ui.painter().rect_filled(row, CornerRadius::same(4), h);
                            h
                        } else {
                            menu_bg
                        };
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(row.min.x + 10.0, row.center().y.round()),
                            label,
                            11.5,
                            CtWeight::Regular,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            rbg,
                        );
                        if !shortcut.is_empty() {
                            let sw = cleartype_text.measure_width(
                                ui,
                                shortcut,
                                10.5,
                                CtWeight::Regular,
                                rgb(EditorPalette::TEXT_MUTED),
                                rbg,
                            );
                            cleartype_text.paint_left_center_w(
                                ui,
                                Pos2::new((row.max.x - 10.0 - sw).round(), row.center().y.round()),
                                shortcut,
                                10.5,
                                CtWeight::Regular,
                                rgb(EditorPalette::TEXT_MUTED),
                                rbg,
                            );
                        }
                        if resp.clicked() {
                            match *label {
                                "New project" => *command = Some(EditorCommand::NewProject),
                                "Back to home page" => *command = Some(EditorCommand::BackToHome),
                                "Modify project settings" => ui_state.modify_dialog_open = true,
                                "Switch layout" => {
                                    state.layout_mode = match state.layout_mode {
                                        EditorLayoutMode::Vertical => EditorLayoutMode::Default,
                                        _ => EditorLayoutMode::Vertical,
                                    };
                                }
                                "Exit" => ui.send_viewport_cmd(ViewportCommand::Close),
                                _ => {}
                            }
                            close = true;
                        }
                        y += 28.0;
                    }
                }
            }
        });

    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.menu_open = false;
    }
}

/// CapCut 9.9 `Layout` dropdown menu (`LVMenu.qml` + `LVCheckableMenuItem.qml`):
/// `168×179`, `#303030`, `r=8`, `Default / Media / Generative / Attributes | ✓ Vertical / Reset current layout`.
fn show_layout_menu_popup(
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
            // Soft ambient drop shadow matching `LVMenu.qml`.
            for (expand, dy, alpha) in [(4.0, 4.0, 34), (2.0, 2.0, 52)] {
                ui.painter().rect_filled(
                    rect.translate(Vec2::new(0.0, dy)).expand(expand),
                    CornerRadius::same(8 + expand as u8),
                    Color32::from_rgba_unmultiplied(0, 0, 0, alpha),
                );
            }
            ui.painter().rect(
                rect,
                CornerRadius::same(8),
                menu_bg,
                Stroke::new(1.0, Color32::from_rgb(0x24, 0x24, 0x24)),
                StrokeKind::Inside,
            );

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

fn handle_panel_splitters(
    ui: &egui::Ui,
    grid: Rect,
    rects: &EditorPanelRects,
    state: &mut EditorWorkspaceState,
) {
    let gap = EditorLayoutMetrics::PANEL_GAP;
    // 1. Vertical dividers for right-column full-height layouts (`Vertical` and `Attributes`).
    if matches!(state.layout_mode, EditorLayoutMode::Vertical | EditorLayoutMode::Attributes) {
        let r1 = ui.interact(
            rects.split_media_details,
            egui::Id::NULL.with("ed_split_md"),
            Sense::drag(),
        );
        if r1.hovered() || r1.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        if r1.dragged() {
            let left_total = (rects.timeline.width() - gap).max(200.0);
            state.media_details_ratio =
                (state.media_details_ratio + r1.drag_delta().x / left_total).clamp(0.32, 0.68);
        }

        // 2. Vertical divider between Left Column and Player.
        let r3 = ui.interact(
            rects.split_left_player,
            egui::Id::NULL.with("ed_split_lp"),
            Sense::drag(),
        );
        if r3.hovered() || r3.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        if r3.dragged() {
            let total_w = (grid.width() - gap).max(300.0);
            state.left_column_ratio =
                (state.left_column_ratio + r3.drag_delta().x / total_w).clamp(0.48, 0.78);
        }
    }

    // 3. Horizontal divider between Top panels and Timeline.
    let r2 = ui.interact(
        rects.split_top_timeline,
        egui::Id::NULL.with("ed_split_tt"),
        Sense::drag(),
    );
    if r2.hovered() || r2.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
    }
    if r2.dragged() {
        let total_h = (grid.height() - gap).max(240.0);
        state.top_timeline_ratio =
            (state.top_timeline_ratio + r2.drag_delta().y / total_h).clamp(0.32, 0.72);
    }
}

/// Paints a panel container with 8px rounded corners and a 42px `#303030` rounded top header bar.
fn paint_panel_shell(
    painter: &egui::Painter,
    rect: Rect,
    header_height: f32,
) -> (Rect, Rect) {
    let r = EditorLayoutMetrics::PANEL_RADIUS;
    painter.rect_filled(rect, CornerRadius::same(r), rgb(EditorPalette::PANEL_BG));
    let header_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), header_height));
    painter.rect_filled(
        header_rect,
        CornerRadius { nw: r, ne: r, sw: 0, se: 0 },
        rgb(EditorPalette::PANEL_HEADER_BG),
    );
    painter.rect_filled(
        Rect::from_min_size(
            Pos2::new(rect.min.x, (header_rect.max.y - 1.0).round()),
            Vec2::new(rect.width(), 1.0),
        ),
        CornerRadius::ZERO,
        rgb(EditorPalette::HAIRLINE_DARK),
    );
    let body_rect = Rect::from_min_max(
        Pos2::new(rect.min.x, header_rect.max.y),
        rect.max,
    );
    (header_rect, body_rect)
}

/// Panel 1: Top-Left Media / Material Browser (`NewTabPanel.qml` + `NewMediaInspector.qml` + `LocalMediaImport2.qml`).
fn show_media_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let (header_rect, body_rect) =
        paint_panel_shell(ui.painter(), rect, EditorLayoutMetrics::PANEL_HEADER_HEIGHT);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let header_bg = rgb(EditorPalette::PANEL_HEADER_BG);
    let now = ui.input(|i| i.time);

    // --- 1A. Top Horizontal Category Tab Strip (`NewTabPanel.qml`, `NewTabItem.qml`) ---
    let tab_specs: [(MediaMainTab, &egui::TextureHandle, &egui::TextureHandle); 9] = [
        (MediaMainTab::Media, &editor_icons.tab_media, &editor_icons.tab_media_sel),
        (MediaMainTab::Audio, &editor_icons.tab_audio, &editor_icons.tab_audio_sel),
        (MediaMainTab::Text, &editor_icons.tab_text, &editor_icons.tab_text_sel),
        (MediaMainTab::Stickers, &editor_icons.tab_stickers, &editor_icons.tab_stickers_sel),
        (MediaMainTab::Effects, &editor_icons.tab_effects, &editor_icons.tab_effects_sel),
        (MediaMainTab::Transitions, &editor_icons.tab_transitions, &editor_icons.tab_transitions_sel),
        (MediaMainTab::Captions, &editor_icons.tab_captions, &editor_icons.tab_captions_sel),
        (MediaMainTab::Filters, &editor_icons.tab_filters, &editor_icons.tab_filters_sel),
        (MediaMainTab::Adjustment, &editor_icons.tab_adjust, &editor_icons.tab_adjust_sel),
    ];

    let tab_widths: Vec<f32> = tab_specs
        .iter()
        .map(|(tab, _, _)| {
            let tw = cleartype_text.measure_width(
                ui,
                tab.label(),
                10.0,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_PRIMARY),
                header_bg,
            );
            tw.max(32.0) + 8.0
        })
        .collect();
    let tab_spacing = 6.0;
    let total_tabs_w: f32 =
        8.0 + tab_widths.iter().sum::<f32>() + tab_spacing * (tab_widths.len().saturating_sub(1) as f32);
    let needs_scroll = total_tabs_w > header_rect.width();
    let arrow_w = if needs_scroll { 20.0 } else { 0.0 };
    let max_scroll_x = (total_tabs_w - (header_rect.width() - arrow_w)).max(0.0);
    ui_state.media_tab_scroll_x = ui_state.media_tab_scroll_x.clamp(0.0, max_scroll_x);

    let tab_clip = Rect::from_min_max(
        header_rect.min,
        Pos2::new((header_rect.max.x - arrow_w + 4.0).min(header_rect.max.x), header_rect.max.y),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(tab_clip), |ui| {
        ui.set_clip_rect(tab_clip);
        let mut tx = (header_rect.min.x + 6.0 - ui_state.media_tab_scroll_x).round();
        for (idx, &(tab, norm_tex, sel_tex)) in tab_specs.iter().enumerate() {
            let tw = tab_widths[idx];
            let trect = Rect::from_min_size(Pos2::new(tx, header_rect.min.y), Vec2::new(tw, header_rect.height()));
            let hit = trect.intersect(tab_clip);
            let resp = if hit.is_positive() {
                ui.interact(hit, egui::Id::NULL.with(("ed_mtab", idx)), Sense::click())
            } else {
                ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_mtab", idx)), Sense::hover())
            };
            let is_sel = state.active_media_tab == tab;
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                state.active_media_tab = tab;
            }
            let icon_tex = if is_sel { sel_tex } else { norm_tex };
            let icon_rect = Rect::from_min_size(
                Pos2::new((trect.center().x - 9.0).round(), (trect.min.y + 5.0).round()),
                Vec2::splat(18.0),
            );
            let tint = if is_sel {
                Color32::WHITE
            } else if resp.hovered() {
                Color32::from_rgb(0xFF, 0xFF, 0xFF)
            } else {
                Color32::from_rgb(0xD8, 0xD8, 0xDE)
            };
            ui.painter().image(icon_tex.id(), icon_rect, uv, tint);
            let label_fg = if is_sel {
                rgb(EditorPalette::BRAND_CYAN)
            } else if resp.hovered() {
                Color32::WHITE
            } else {
                Color32::from_rgb(0xCC, 0xCC, 0xD2)
            };
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(trect.center().x.round(), (trect.max.y - 10.0).round()),
                tab.label(),
                10.0,
                CtWeight::SemiBold,
                label_fg,
                header_bg,
            );
            tx += tw + tab_spacing;
        }
    });

    if needs_scroll {
        let arrow_rect = Rect::from_min_size(
            Pos2::new(header_rect.max.x - 19.0, (header_rect.center().y - 11.0).round()),
            Vec2::new(16.0, 22.0),
        );
        // Subtle fade backing so clipped tab text smoothly recedes behind `>`.
        ui.painter().rect_filled(
            Rect::from_min_max(
                Pos2::new(arrow_rect.min.x - 4.0, header_rect.min.y + 4.0),
                Pos2::new(header_rect.max.x - 2.0, header_rect.max.y - 4.0),
            ),
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(0x30, 0x30, 0x30, 232),
        );
        let arrow_resp = ui.interact(arrow_rect, egui::Id::NULL.with("ed_mtab_scroll"), Sense::click());
        let icon_tint = if arrow_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::WHITE
        } else {
            Color32::from_rgb(0xDC, 0xDC, 0xE0)
        };
        let at_end = ui_state.media_tab_scroll_x >= max_scroll_x - 2.0;
        let tex = if at_end {
            &editor_icons.tab_scroll_left
        } else {
            &editor_icons.tab_scroll_right
        };
        // `SwitchToRight_New.svg` / `SwitchToLeft_New.svg` already include their exact `#4F4F4F` rounded pill.
        ui.painter().image(
            tex.id(),
            Rect::from_center_size(arrow_rect.center().round(), Vec2::splat(22.0)),
            uv,
            icon_tint,
        );
        if arrow_resp.clicked() {
            ui_state.media_tab_scroll_x = if at_end { 0.0 } else { max_scroll_x };
        }
    }

    // --- 1B. Body Split: Left Accordion Tree (`108px`) + Right Import/AI Content ---
    let tree_w = EditorLayoutMetrics::MEDIA_TREE_WIDTH
        .min((body_rect.width() * 0.32).round())
        .max(88.0);
    let tree_rect = Rect::from_min_max(
        body_rect.min,
        Pos2::new(body_rect.min.x + tree_w, body_rect.max.y),
    );
    let content_rect = Rect::from_min_max(
        Pos2::new(tree_rect.max.x, body_rect.min.y),
        body_rect.max,
    );

    // Hairline vertical divider between left tree and right content (`#0E0E10` measured from CapCut 9.9).
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(tree_rect.max.x, body_rect.min.y),
            Vec2::new(1.0, body_rect.height()),
        ),
        CornerRadius::ZERO,
        Color32::from_rgb(0x0E, 0x0E, 0x10),
    );

    // Left Tree Accordion (`Import ^` -> Media / Timeline / Subprojects; `Yours v`; `Generate v [AI]`; `Spaces v`; `Library v`; `Dreamina v`).
    let panel_bg = rgb(EditorPalette::PANEL_BG);
    let mut tree_content_h = 10.0;
    for g in MediaTreeGroup::ALL {
        tree_content_h += 28.0 + 6.0;
        if state.is_group_expanded(g) {
            tree_content_h += (g.children().len() as f32) * 26.0 + 4.0;
        }
    }
    let tree_max_scroll = (tree_content_h - tree_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| tree_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            ui_state.media_tree_scroll_y = (ui_state.media_tree_scroll_y - dy).clamp(0.0, tree_max_scroll);
        }
    } else {
        ui_state.media_tree_scroll_y = ui_state.media_tree_scroll_y.clamp(0.0, tree_max_scroll);
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(tree_rect), |ui| {
        ui.set_clip_rect(tree_rect);
        let mut y = (tree_rect.min.y + 8.0 - ui_state.media_tree_scroll_y).round();
        let row_x = (tree_rect.min.x + 8.0).round();
        let row_w = (tree_rect.width() - 16.0).max(40.0);

        for group in MediaTreeGroup::ALL {
            let expanded = state.is_group_expanded(group);
            let group_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 26.0));
            let hit = group_rect.intersect(tree_rect);
            let resp = if hit.is_positive() {
                ui.interact(hit, egui::Id::NULL.with(("ed_tgrp", group as usize)), Sense::click())
            } else {
                ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_tgrp", group as usize)), Sense::hover())
            };
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                state.toggle_group(group);
            }
            let group_bg = if resp.hovered() {
                Color32::from_rgb(0x39, 0x39, 0x3E)
            } else {
                rgb(EditorPalette::TREE_GROUP_BG)
            };
            ui.painter().rect_filled(group_rect, CornerRadius::same(4), group_bg);
            let is_import_active = group == MediaTreeGroup::Import && expanded;
            let text_fg = if is_import_active {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                rgb(EditorPalette::TEXT_PRIMARY)
            };
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(group_rect.min.x + 8.0, group_rect.center().y.round()),
                group.label(),
                11.0,
                if is_import_active { CtWeight::Medium } else { CtWeight::Regular },
                text_fg,
                group_bg,
            );
            // Tiny crisp chevron (`^` when expanded, `v` when collapsed).
            paint_small_chevron(
                ui.painter(),
                Pos2::new(group_rect.max.x - 11.0, group_rect.center().y.round()),
                expanded,
                if is_import_active {
                    rgb(EditorPalette::BRAND_CYAN)
                } else {
                    Color32::from_rgb(0x8E, 0x8E, 0x94)
                },
            );
            // Cyan `AI` corner badge on `Generate` (matching Image 2!).
            if group.has_ai_badge() {
                let badge = Rect::from_min_size(
                    Pos2::new((group_rect.max.x - 14.0).round(), (group_rect.min.y - 3.0).round()),
                    Vec2::new(15.0, 11.0),
                );
                let badge_bg = Color32::from_rgb(0x00, 0xD6, 0xE2);
                ui.painter().rect_filled(badge, CornerRadius::same(2), badge_bg);
                ui.painter().text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    "AI",
                    FontId::new(8.0, FontFamily::Proportional),
                    Color32::from_rgb(0x0B, 0x18, 0x1A),
                );
            }
            y += 30.0;

            if expanded {
                for &child in group.children() {
                    let child_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
                    let chit = child_rect.intersect(tree_rect);
                    let cresp = if chit.is_positive() {
                        ui.interact(chit, egui::Id::NULL.with(("ed_tchild", child as usize)), Sense::click())
                    } else {
                        ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_tchild", child as usize)), Sense::hover())
                    };
                    let selected = state.selected_tree_child == child;
                    if cresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if cresp.clicked() {
                        state.selected_tree_child = child;
                    }
                    let cbg = if selected {
                        let c = rgb(EditorPalette::TREE_ACTIVE_BG);
                        ui.painter().rect_filled(child_rect, CornerRadius::same(4), c);
                        c
                    } else if cresp.hovered() {
                        let c = Color32::from_rgb(0x2E, 0x2E, 0x32);
                        ui.painter().rect_filled(child_rect, CornerRadius::same(4), c);
                        c
                    } else {
                        panel_bg
                    };
                    let cfg = if selected {
                        rgb(EditorPalette::BRAND_CYAN)
                    } else {
                        rgb(EditorPalette::TEXT_SECONDARY)
                    };
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(child_rect.min.x + 8.0, child_rect.center().y.round()),
                        child.label(),
                        11.0,
                        if selected { CtWeight::Medium } else { CtWeight::Regular },
                        cfg,
                        cbg,
                    );
                    y += 26.0;
                }
                y += 4.0;
            } else {
                y += 2.0;
            }
        }
    });

    // --- 1C. Right Content Area (`LocalMediaImport2.qml`: Import dropzone + "No media?" + 3 cards) ---
    let pad_x = 13.0;
    let pad_top = 13.0;
    let pad_bot = 12.0;
    let inner = Rect::from_min_max(
        Pos2::new(content_rect.min.x + pad_x + 1.0, content_rect.min.y + pad_top),
        Pos2::new(content_rect.max.x - pad_x, content_rect.max.y - pad_bot),
    );
    if !inner.is_positive() {
        return;
    }

    if state.active_media_tab == MediaMainTab::Media && state.selected_tree_child == MediaTreeChild::Media {
        // Bottom 3 AI tool cards (`GenAiButton.qml`: height 80, spacing 7, bottomMargin 12).
        let card_h = 80.0_f32.min((inner.height() * 0.35).max(58.0)).round();
        let cards_top = (inner.max.y - card_h).round();
        let divider_h = 24.0;
        let divider_top = (cards_top - divider_h - 8.0).round();
        let import_rect = Rect::from_min_max(
            inner.min,
            Pos2::new(inner.max.x, (divider_top - 6.0).max(inner.min.y + 60.0)),
        );

        // Large Import dropzone (`LocalMediaImport2.qml`: radius 8, clean solid `#3B3B3B`).
        let imp_resp = ui.interact(import_rect, egui::Id::NULL.with("ed_import_box"), Sense::click());
        let imp_bg = if imp_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            rgb(EditorPalette::IMPORT_BOX_HOVER)
        } else {
            rgb(EditorPalette::IMPORT_BOX_BG)
        };
        ui.painter().rect_filled(import_rect, CornerRadius::same(8), imp_bg);

        // Center lockup: cyan 18×18 circle (`+`) + 8px gap + `Import` (13px SemiBold).
        let imp_label = "Import";
        let imp_tw = cleartype_text.measure_width(
            ui,
            imp_label,
            13.0,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_PRIMARY),
            imp_bg,
        );
        let row_w = 18.0 + 8.0 + imp_tw;
        let row_cy = (import_rect.center().y - 12.0).round();
        let circle_center = Pos2::new((import_rect.center().x - row_w * 0.5 + 9.0).round(), row_cy);
        ui.painter()
            .circle_filled(circle_center, 9.0, rgb(EditorPalette::BRAND_CYAN));
        ui.painter().image(
            editor_icons.import_plus.id(),
            Rect::from_center_size(circle_center, Vec2::splat(16.0)),
            uv,
            Color32::WHITE,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((circle_center.x + 9.0 + 8.0).round(), row_cy),
            imp_label,
            13.0,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_PRIMARY),
            imp_bg,
        );

        // 2-line subtitle below (`Drag and drop videos, photos, and / audio files here`).
        let sub_fg = rgb(EditorPalette::TEXT_MUTED);
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(import_rect.center().x.round(), (row_cy + 20.0).round()),
            "Drag and drop videos, photos, and",
            10.5,
            CtWeight::Regular,
            sub_fg,
            imp_bg,
        );
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(import_rect.center().x.round(), (row_cy + 34.0).round()),
            "audio files here",
            10.5,
            CtWeight::Regular,
            sub_fg,
            imp_bg,
        );
        if imp_resp.clicked() {
            ui_state.show_toast("Media importer ready — drag files or select from disk", now);
        }

        // Divider row: `——— No media? Create with these tools ———`.
        let div_cy = (divider_top + divider_h * 0.5).round();
        let div_label = "No media? Create with these tools";
        let div_tw = cleartype_text.measure_width(
            ui,
            div_label,
            10.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            panel_bg,
        );
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(inner.center().x.round(), div_cy),
            div_label,
            10.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            panel_bg,
        );
        let line_gap = 8.0;
        let left_line_end = (inner.center().x - div_tw * 0.5 - line_gap).round();
        let right_line_start = (inner.center().x + div_tw * 0.5 + line_gap).round();
        if left_line_end > inner.min.x + 4.0 {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(inner.min.x, div_cy),
                    Pos2::new(left_line_end, div_cy + 1.0),
                ),
                CornerRadius::ZERO,
                rgb(EditorPalette::DIVIDER_LINE),
            );
        }
        if inner.max.x > right_line_start + 4.0 {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(right_line_start, div_cy),
                    Pos2::new(inner.max.x, div_cy + 1.0),
                ),
                CornerRadius::ZERO,
                rgb(EditorPalette::DIVIDER_LINE),
            );
        }

        // 3 Equal-width AI tool cards (`Generate`, `AI avatars`, `Record`).
        let cards: [(&str, &egui::TextureHandle); 3] = [
            ("Generate", &editor_icons.ai_generate),
            ("AI avatars", &editor_icons.ai_avatars),
            ("Record", &editor_icons.record),
        ];
        let card_gap = 7.0;
        let card_w = ((inner.width() - 2.0 * card_gap) / 3.0).max(40.0);
        for (i, &(label, tex)) in cards.iter().enumerate() {
            let cx0 = (inner.min.x + (i as f32) * (card_w + card_gap)).round();
            let crect = Rect::from_min_size(Pos2::new(cx0, cards_top), Vec2::new(card_w.round(), card_h));
            let cresp = ui.interact(crect, egui::Id::NULL.with(("ed_ai_card", i)), Sense::click());
            let cbg = if cresp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x36, 0x36, 0x3B)
            } else {
                rgb(EditorPalette::PANEL_HEADER_BG)
            };
            ui.painter().rect(
                crect,
                CornerRadius::same(8),
                cbg,
                Stroke::new(1.0, rgb(EditorPalette::CARD_BORDER)),
                StrokeKind::Inside,
            );
            let icon_y = (crect.min.y + 20.0_f32.min((card_h * 0.25).round())).round();
            ui.painter().image(
                tex.id(),
                Rect::from_min_size(
                    Pos2::new((crect.center().x - 9.0).round(), icon_y),
                    Vec2::splat(18.0),
                ),
                uv,
                Color32::WHITE,
            );
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(crect.center().x.round(), (icon_y + 30.0).round()),
                label,
                12.0,
                CtWeight::Regular,
                rgb(EditorPalette::TEXT_SECONDARY),
                cbg,
            );
            if cresp.clicked() {
                ui_state.show_toast(format!("{label} tool selected"), now);
            }
        }
    } else {
        // Clean empty state when switching to Audio / Text / Stickers / Effects / Timeline / Subprojects.
        let heading = format!(
            "{} · {}",
            state.active_media_tab.label(),
            state.selected_tree_child.label()
        );
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(inner.center().x.round(), (inner.center().y - 8.0).round()),
            &heading,
            12.5,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_SECONDARY),
            panel_bg,
        );
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(inner.center().x.round(), (inner.center().y + 12.0).round()),
            "No items in this category yet",
            11.0,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            panel_bg,
        );
    }
}

/// Panel 2: Top-Center `Details` Inspector (`PanelSettingCommonView.qml` + `ProjectConfigView.qml`).
fn show_details_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let (header_rect, body_rect) =
        paint_panel_shell(ui.painter(), rect, EditorLayoutMetrics::PANEL_HEADER_HEIGHT);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let r = EditorLayoutMetrics::PANEL_RADIUS;

    // Header tab: cyan `"Details"` (`VESettingPanelMainTabControl.qml`: `SubtitleSemibold12`, `Brand_Primary_Default`).
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((header_rect.min.x + 12.0).round(), header_rect.center().y.round()),
        "Details",
        12.0,
        CtWeight::SemiBold,
        rgb(EditorPalette::BRAND_CYAN),
        rgb(EditorPalette::PANEL_HEADER_BG),
    );

    // Bottom footer (`ProjectConfigView.qml`: `controlItem.height: 36`, `Fill_Background_Level4`, bottom `r=8`).
    let footer_h = EditorLayoutMetrics::DETAILS_FOOTER_HEIGHT;
    let footer_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x, (body_rect.max.y - footer_h).max(body_rect.min.y)),
        body_rect.max,
    );
    let list_rect = Rect::from_min_max(body_rect.min, Pos2::new(body_rect.max.x, footer_rect.min.y));

    ui.painter().rect_filled(
        footer_rect,
        CornerRadius { nw: 0, ne: 0, sw: r, se: r },
        rgb(EditorPalette::PANEL_HEADER_BG),
    );

    // `Modify` button (`width: 72`, `height: 22`, `rightMargin: 12`, `VETextButton_secondary1`).
    let mod_rect = Rect::from_min_size(
        Pos2::new((footer_rect.max.x - 12.0 - 72.0).round(), (footer_rect.center().y - 11.0).round()),
        Vec2::new(72.0, 22.0),
    );
    let mod_resp = ui.interact(mod_rect, egui::Id::NULL.with("ed_details_modify"), Sense::click());
    let mod_bg = if mod_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::MODIFY_BTN_HOVER)
    } else {
        rgb(EditorPalette::MODIFY_BTN_BG)
    };
    ui.painter().rect_filled(mod_rect, CornerRadius::same(4), mod_bg);
    cleartype_text.paint_center_w(
        ui,
        mod_rect.center().round(),
        "Modify",
        11.5,
        CtWeight::SemiBold,
        rgb(EditorPalette::TEXT_PRIMARY),
        mod_bg,
    );
    if mod_resp.clicked() {
        ui_state.modify_dialog_open = true;
    }

    // Scrollable project metadata key-value rows (`ProjectConfigView.qml`: firstColumnWidth 132, hmargin 12, vmargin 16, vSpacing 16).
    let full_path = state.details.full_path();
    let label_col_w = 132.0_f32.min((list_rect.width() * 0.38).max(96.0)).round();
    let val_x = (list_rect.min.x + 12.0 + label_col_w + 8.0).round();
    let val_max_w = (list_rect.max.x - 12.0 - val_x).max(60.0);
    let path_lines = wrap_text_lines(
        ui,
        cleartype_text,
        &full_path,
        11.5,
        val_max_w,
        rgb(EditorPalette::TEXT_SECONDARY),
        rgb(EditorPalette::PANEL_BG),
    );
    let total_rows_h = 16.0
        + 16.0 + 16.0 // Name
        + (path_lines.len().max(1) as f32 * 15.0) + 16.0 // Path
        + 16.0 + 16.0 // Imported media
        + 16.0 + 16.0 // Arrange layers
        + 16.0 + 16.0 // Proxy
        + 1.0 + 16.0  // Separator
        + 16.0 + 16.0 // Aspect ratio
        + 16.0 + 16.0 // Resolution
        + 16.0 + 16.0 // Frame rate
        + 16.0 + 12.0; // Color space

    let max_scroll = (total_rows_h - list_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| list_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            ui_state.details_scroll_y = (ui_state.details_scroll_y - dy).clamp(0.0, max_scroll);
        }
    } else {
        ui_state.details_scroll_y = ui_state.details_scroll_y.clamp(0.0, max_scroll);
    }

    let bg = rgb(EditorPalette::PANEL_BG);
    let key_fg = rgb(EditorPalette::TEXT_MUTED);
    let val_fg = rgb(EditorPalette::TEXT_SECONDARY);
    let left_x = (list_rect.min.x + 12.0).round();

    ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
        ui.set_clip_rect(list_rect);
        let mut y = (list_rect.min.y + 16.0 - ui_state.details_scroll_y).round();

        // Helper for single-line detail row with optional `?` tooltip icon.
        let paint_row = |ui: &mut egui::Ui,
                         ct: &mut ClearTypeTextCache,
                         key: &str,
                         val: &str,
                         help_tip: Option<&str>,
                         y: &mut f32| {
            let cy = (*y + 8.0).round();
            ct.paint_left_center_w(
                ui,
                Pos2::new(left_x, cy),
                key,
                11.5,
                CtWeight::Regular,
                key_fg,
                bg,
            );
            if let Some(tip) = help_tip {
                let kw = ct.measure_width(ui, key, 11.5, CtWeight::Regular, key_fg, bg);
                let icon_rect = Rect::from_min_size(
                    Pos2::new((left_x + kw + 5.0).round(), (cy - 5.0).round()),
                    Vec2::splat(10.0),
                );
                ui.painter()
                    .image(editor_icons.help_tip.id(), icon_rect, uv, Color32::WHITE);
                let hit = icon_rect.intersect(list_rect);
                if hit.is_positive() {
                    let resp = ui.interact(hit, egui::Id::NULL.with(("ed_det_tip", key)), Sense::hover());
                    if resp.hovered() {
                        resp.on_hover_text(tip);
                    }
                }
            }
            ct.paint_left_center_w(
                ui,
                Pos2::new(val_x, cy),
                val,
                11.5,
                CtWeight::Regular,
                val_fg,
                bg,
            );
            *y += 32.0;
        };

        paint_row(ui, cleartype_text, "Name:", &state.details.name, None, &mut y);

        // Multi-line wrapped `Path:` row.
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, (y + 8.0).round()),
            "Path:",
            11.5,
            CtWeight::Regular,
            key_fg,
            bg,
        );
        for (li, line) in path_lines.iter().enumerate() {
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(val_x, (y + 8.0 + (li as f32) * 15.0).round()),
                line,
                11.5,
                CtWeight::Regular,
                val_fg,
                bg,
            );
        }
        y += (path_lines.len().max(1) as f32) * 15.0 + 17.0;

        paint_row(ui, cleartype_text, "Imported media:", &state.details.imported_media, None, &mut y);
        paint_row(
            ui,
            cleartype_text,
            "Arrange layers",
            state.details.arrange_layers_label(),
            Some("Allow free placement of layers anywhere on the timeline."),
            &mut y,
        );
        paint_row(
            ui,
            cleartype_text,
            "Proxy:",
            state.details.proxy_label(),
            Some("Generate lightweight proxy media for smoother playback."),
            &mut y,
        );

        // `LVColor.Line_Level2` 1px separator (`ProjectConfigView.qml` line 105).
        ui.painter().rect_filled(
            Rect::from_min_size(
                Pos2::new(left_x, (y - 4.0).round()),
                Vec2::new((list_rect.width() - 24.0).max(10.0), 1.0),
            ),
            CornerRadius::ZERO,
            rgb(EditorPalette::DIVIDER_LINE),
        );
        y += 13.0;

        paint_row(ui, cleartype_text, "Aspect ratio:", &state.details.aspect_ratio, None, &mut y);
        paint_row(ui, cleartype_text, "Resolution:", &state.details.resolution, None, &mut y);
        paint_row(ui, cleartype_text, "Frame rate:", &state.details.frame_rate, None, &mut y);
        paint_row(ui, cleartype_text, "Color space:", &state.details.color_space, None, &mut y);
    });
}

/// Panel 3: Bottom-Left+Center Timeline (`MainTimeLine.qml` + `MainTimeLineToolBar.qml`).
fn show_timeline_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let r = EditorLayoutMetrics::PANEL_RADIUS;
    let panel_bg = rgb(EditorPalette::PANEL_BG);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);

    ui.painter().rect_filled(rect, CornerRadius::same(r), panel_bg);

    // --- 3A. Top 32px Timeline Toolbar (`MainTimeLineToolBar.qml`) ---
    let tb_h = EditorLayoutMetrics::TIMELINE_TOOLBAR_HEIGHT;
    let tb_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), tb_h));
    let tb_cy = tb_rect.center().y.round();
    ui.painter().rect_filled(
        tb_rect,
        CornerRadius { nw: r, ne: r, sw: 0, se: 0 },
        Color32::from_rgb(0x28, 0x28, 0x29),
    );
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(tb_rect.min.x, (tb_rect.max.y - 1.0).round()),
            Vec2::new(tb_rect.width(), 1.0),
        ),
        CornerRadius::ZERO,
        rgb(EditorPalette::HAIRLINE_DARK),
    );

    // Helper to draw a 24×24 timeline toolbar icon button.
    let draw_tl_btn = |ui: &mut egui::Ui,
                       id: &str,
                       x: f32,
                       w: f32,
                       tex: &egui::TextureHandle,
                       icon_sz: f32,
                       tint: Color32,
                       tip: &str| -> egui::Response {
        let brect = Rect::from_min_size(Pos2::new(x, (tb_cy - 12.0).round()), Vec2::new(w, 24.0));
        let resp = ui.interact(brect, egui::Id::NULL.with(id), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(
                brect,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(255, 255, 255, 18),
            );
        }
        ui.painter().image(
            tex.id(),
            Rect::from_center_size(brect.center().round(), Vec2::splat(icon_sz)),
            uv,
            tint,
        );
        if resp.hovered() && !tip.is_empty() {
            resp.clone().on_hover_text(tip);
        }
        resp
    };

    let draw_tl_sep = |painter: &egui::Painter, x: f32| {
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(x, (tb_cy - 7.0).round()), Vec2::new(1.0, 14.0)),
            CornerRadius::ZERO,
            Color32::from_rgb(0x36, 0x36, 0x3B),
        );
    };

    // Left toolbar buttons (matching Image 2 left-to-right!).
    let mut lx = (tb_rect.min.x + 6.0).round();
    if draw_tl_btn(ui, "tl_add", lx, 24.0, &editor_icons.tl_add, 19.0, Color32::WHITE, "Add timeline").clicked() {
        ui_state.show_toast("Main timeline active", now);
    }
    lx += 28.0;
    draw_tl_sep(ui.painter(), lx);
    lx += 6.0;

    // Select mode dropdown (`40×24`: pointer + chevron).
    let sel_rect = Rect::from_min_size(Pos2::new(lx, (tb_cy - 12.0).round()), Vec2::new(36.0, 24.0));
    let sel_resp = ui.interact(sel_rect, egui::Id::NULL.with("tl_select_mode"), Sense::click());
    if sel_resp.hovered() || ui_state.select_tool_menu_open {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(
            sel_rect,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(255, 255, 255, 18),
        );
    }
    ui.painter().image(
        editor_icons.tl_select.id(),
        Rect::from_min_size(Pos2::new(sel_rect.min.x + 3.0, (tb_cy - 9.5).round()), Vec2::splat(19.0)),
        uv,
        Color32::WHITE,
    );
    ui.painter().image(
        editor_icons.tl_chevron.id(),
        Rect::from_min_size(Pos2::new(sel_rect.max.x - 11.0, (tb_cy - 2.5).round()), Vec2::new(8.0, 5.0)),
        uv,
        Color32::WHITE,
    );
    if sel_resp.clicked() {
        ui_state.select_tool_menu_open = !ui_state.select_tool_menu_open;
    }
    lx += 42.0;

    let muted_icon = Color32::from_rgba_unmultiplied(255, 255, 255, 78);
    let soft_icon = Color32::from_rgba_unmultiplied(255, 255, 255, 200);
    let left_tools: [(&str, &egui::TextureHandle, Color32, &str); 7] = [
        ("tl_undo", &editor_icons.tl_undo, soft_icon, "Undo (Ctrl+Z)"),
        ("tl_redo", &editor_icons.tl_redo, muted_icon, "Redo (Ctrl+Shift+Z)"),
        ("tl_del_l", &editor_icons.tl_delete_left, muted_icon, "Delete left (Q)"),
        ("tl_del_r", &editor_icons.tl_delete_right, muted_icon, "Delete right (W)"),
        ("tl_split", &editor_icons.tl_split, muted_icon, "Split (Ctrl+B)"),
        ("tl_delete", &editor_icons.tl_delete, soft_icon, "Delete (Del)"),
        ("tl_marker", &editor_icons.tl_marker, soft_icon, "Add marker (M)"),
    ];
    for (id, tex, tint, tip) in left_tools {
        if lx + 56.0 < tb_rect.max.x - 240.0 {
            draw_tl_btn(ui, id, lx, 24.0, tex, 19.0, tint, tip);
            lx += 28.0;
        }
    }
    // Compact `<` overflow pill button (`SwitchToLeft_New.svg`, matching Image 2!).
    if lx + 24.0 < tb_rect.max.x - 230.0 {
        let more_rect = Rect::from_min_size(Pos2::new(lx + 2.0, (tb_cy - 10.0).round()), Vec2::new(14.0, 20.0));
        let more_resp = ui.interact(more_rect, egui::Id::NULL.with("tl_more_left"), Sense::click());
        let tint = if more_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::WHITE
        } else {
            Color32::from_rgb(0xDC, 0xDC, 0xE0)
        };
        ui.painter().image(
            editor_icons.tab_scroll_left.id(),
            Rect::from_center_size(more_rect.center().round(), Vec2::splat(20.0)),
            uv,
            tint,
        );
    }

    // Right toolbar buttons (right-to-left: Zoom+, Zoom-, ZoomFit | Preview v, Linkage v, Snap, Magnet | Voiceover).
    let mut rx = (tb_rect.max.x - 8.0).round();
    if draw_tl_btn(ui, "tl_zoom_in", rx - 24.0, 24.0, &editor_icons.tl_zoom_in, 19.0, Color32::WHITE, "Zoom in (Ctrl+=)").clicked() {
        state.timeline.zoom_in();
    }
    rx -= 28.0;
    if draw_tl_btn(ui, "tl_zoom_out", rx - 24.0, 24.0, &editor_icons.tl_zoom_out, 19.0, Color32::WHITE, "Zoom out (Ctrl+-)").clicked() {
        state.timeline.zoom_out();
    }
    rx -= 28.0;
    if draw_tl_btn(ui, "tl_zoom_fit", rx - 24.0, 24.0, &editor_icons.tl_zoom_fit, 19.0, Color32::WHITE, "Zoom to fit timeline (Shift+Z)").clicked() {
        state.timeline.zoom_fit();
    }
    rx -= 28.0;
    draw_tl_sep(ui.painter(), rx - 2.0);
    rx -= 8.0;

    // Preview axis + chevron (`34×22`).
    let prev_rect = Rect::from_min_size(Pos2::new(rx - 34.0, (tb_cy - 11.0).round()), Vec2::new(34.0, 22.0));
    let prev_resp = ui.interact(prev_rect, egui::Id::NULL.with("tl_preview_axis"), Sense::click());
    if prev_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if state.timeline.preview_axis {
        ui.painter().rect_filled(prev_rect, CornerRadius::same(4), Color32::from_rgb(0x1B, 0x1B, 0x1C));
    } else if prev_resp.hovered() {
        ui.painter().rect_filled(prev_rect, CornerRadius::same(4), Color32::from_rgba_unmultiplied(255, 255, 255, 16));
    }
    let prev_tex = if state.timeline.preview_axis {
        &editor_icons.tl_preview_on
    } else {
        &editor_icons.tl_preview_off
    };
    ui.painter().image(
        prev_tex.id(),
        Rect::from_min_size(Pos2::new(prev_rect.min.x + 1.0, (tb_cy - 10.5).round()), Vec2::splat(21.0)),
        uv,
        Color32::WHITE,
    );
    ui.painter().image(
        editor_icons.tl_chevron.id(),
        Rect::from_min_size(Pos2::new(prev_rect.max.x - 10.0, (tb_cy - 2.5).round()), Vec2::new(8.0, 5.0)),
        uv,
        Color32::WHITE,
    );
    if prev_resp.clicked() {
        state.timeline.preview_axis = !state.timeline.preview_axis;
    }
    rx -= 40.0;

    // Linkage + chevron (`34×22`, cyan ON by default!).
    let link_rect = Rect::from_min_size(Pos2::new(rx - 34.0, (tb_cy - 11.0).round()), Vec2::new(34.0, 22.0));
    let link_resp = ui.interact(link_rect, egui::Id::NULL.with("tl_linkage"), Sense::click());
    if link_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if state.timeline.linkage {
        ui.painter().rect_filled(link_rect, CornerRadius::same(4), Color32::from_rgb(0x1B, 0x1B, 0x1C));
    } else if link_resp.hovered() {
        ui.painter().rect_filled(link_rect, CornerRadius::same(4), Color32::from_rgba_unmultiplied(255, 255, 255, 16));
    }
    let link_tex = if state.timeline.linkage {
        &editor_icons.tl_linkage_on
    } else {
        &editor_icons.tl_linkage_off
    };
    ui.painter().image(
        link_tex.id(),
        Rect::from_min_size(Pos2::new(link_rect.min.x + 1.0, (tb_cy - 10.5).round()), Vec2::splat(21.0)),
        uv,
        Color32::WHITE,
    );
    ui.painter().image(
        editor_icons.tl_chevron.id(),
        Rect::from_min_size(Pos2::new(link_rect.max.x - 10.0, (tb_cy - 2.5).round()), Vec2::new(8.0, 5.0)),
        uv,
        Color32::WHITE,
    );
    if link_resp.clicked() {
        state.timeline.linkage = !state.timeline.linkage;
    }
    rx -= 40.0;

    // Auto snapping (`22×22`, cyan ON by default!).
    let snap_tex = if state.timeline.auto_snapping {
        &editor_icons.tl_snap_on
    } else {
        &editor_icons.tl_snap_off
    };
    if draw_tl_btn(ui, "tl_snap", rx - 24.0, 24.0, snap_tex, 21.0, Color32::WHITE, "Turn off auto snapping (N)").clicked() {
        state.timeline.auto_snapping = !state.timeline.auto_snapping;
    }
    rx -= 28.0;

    // Main track magnet (`22×22`, cyan ON by default!).
    let mag_tex = if state.timeline.main_track_magnet {
        &editor_icons.tl_magnet_on
    } else {
        &editor_icons.tl_magnet_off
    };
    if draw_tl_btn(ui, "tl_magnet", rx - 24.0, 24.0, mag_tex, 21.0, Color32::WHITE, "Turn off main track magnet (P)").clicked() {
        state.timeline.main_track_magnet = !state.timeline.main_track_magnet;
    }
    rx -= 28.0;

    draw_tl_sep(ui.painter(), rx - 2.0);
    rx -= 8.0;

    // Voiceover microphone icon.
    if draw_tl_btn(ui, "tl_voiceover", rx - 24.0, 24.0, &editor_icons.tl_voiceover, 19.0, Color32::WHITE, "Record voiceover").clicked() {
        ui_state.show_toast("Voiceover recorder ready", now);
    }

    // Select-tool dropdown popup.
    if ui_state.select_tool_menu_open {
        show_select_tool_popup(ui, sel_rect, state, ui_state, cleartype_text);
    }

    // --- 3B. Ruler, Playhead, Empty Dropzone & Bottom Horizontal Scrollbar ---
    let canvas_rect = Rect::from_min_max(
        Pos2::new(rect.min.x, tb_rect.max.y),
        Pos2::new(rect.max.x, (rect.max.y - 12.0).max(tb_rect.max.y + 40.0)),
    );

    // Dashed empty dropzone (`MainTimeLine.qml` L1250-1305: `height: 68`, `radius: 8`, aligned to playhead `x=76`).
    let drop_left = (canvas_rect.min.x + 76.0).min(canvas_rect.center().x - 40.0).round();
    let drop_right = (canvas_rect.max.x - 12.0).max(drop_left + 120.0).round();
    let drop_h = 68.0_f32.min((canvas_rect.height() - 28.0).max(40.0)).round();
    let drop_cy = (canvas_rect.min.y + canvas_rect.height() * 0.56).round();
    let drop_rect = Rect::from_min_size(
        Pos2::new(drop_left, (drop_cy - drop_h * 0.5).round()),
        Vec2::new(drop_right - drop_left, drop_h),
    );
    ui.painter().rect_filled(
        drop_rect,
        CornerRadius::same(8),
        Color32::from_rgb(0x2A, 0x2A, 0x2B),
    );
    paint_dashed_rounded_rect(
        ui.painter(),
        drop_rect,
        8.0,
        1.0,
        Color32::from_rgb(0x36, 0x36, 0x3A),
        2.0,
        4.0,
    );
    // Filmstrip icon + `"Drag material here and start to create"` (`leftMargin: 16`, gap `8`).
    let icon_rect = Rect::from_min_size(
        Pos2::new((drop_rect.min.x + 16.0).round(), (drop_rect.center().y - 10.0).round()),
        Vec2::splat(20.0),
    );
    ui.painter().image(
        editor_icons.tl_placeholder_film.id(),
        icon_rect,
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((icon_rect.max.x + 8.0).round(), drop_rect.center().y.round()),
        "Drag material here and start to create",
        11.5,
        CtWeight::Regular,
        rgb(EditorPalette::TEXT_SECONDARY),
        Color32::from_rgb(0x2A, 0x2A, 0x2B),
    );

    // Playhead cursor line & capsule handle (`MainTimeLine.qml` L1800-1892).
    let playhead_min_x = drop_left;
    let playhead_max_x = (canvas_rect.max.x - 20.0).max(playhead_min_x + 10.0).round();
    let playhead_x = (playhead_min_x + state.timeline.playhead_fraction * (playhead_max_x - playhead_min_x)).round();
    let head_rect = Rect::from_min_size(
        Pos2::new((playhead_x - 6.0).round(), (canvas_rect.min.y + 2.0).round()),
        Vec2::splat(12.0),
    );
    let head_resp = ui.interact(head_rect.expand(4.0), egui::Id::NULL.with("ed_tl_playhead"), Sense::drag());
    if head_resp.hovered() || head_resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
    }
    if head_resp.dragged() {
        if let Some(p) = ui.input(|i| i.pointer.interact_pos()) {
            let span = (playhead_max_x - playhead_min_x).max(1.0);
            state.timeline.playhead_fraction = ((p.x - playhead_min_x) / span).clamp(0.0, 1.0);
        }
    }
    ui.painter().rect_filled(
        Rect::from_min_max(
            Pos2::new(playhead_x, head_rect.max.y - 1.0),
            Pos2::new(playhead_x + 1.0, canvas_rect.max.y),
        ),
        CornerRadius::ZERO,
        Color32::from_rgb(0x52, 0x52, 0x57),
    );
    ui.painter().image(
        editor_icons.tl_playhead.id(),
        head_rect,
        uv,
        Color32::from_rgb(0x7A, 0x7A, 0x80),
    );

    // Bottom horizontal timeline scrollbar (`6px` rounded bar `#424246`).
    let sb_rect = Rect::from_min_max(
        Pos2::new(rect.min.x + 8.0, (rect.max.y - 8.0).round()),
        Pos2::new(rect.max.x - 8.0, (rect.max.y - 3.0).round()),
    );
    ui.painter().rect_filled(sb_rect, CornerRadius::same(2), Color32::from_rgb(0x42, 0x42, 0x46));
}

fn show_select_tool_popup(
    ui: &egui::Ui,
    anchor: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let popup_size = Vec2::new(166.0, 122.0);
    let popup_pos = Pos2::new(anchor.min.x, anchor.max.y + 4.0);
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_tl_select_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            let menu_bg = Color32::from_rgb(0x2E, 0x2E, 0x32);
            ui.painter().rect(
                rect,
                CornerRadius::same(8),
                menu_bg,
                Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x42)),
                StrokeKind::Inside,
            );
            for (idx, tool) in TimelineSelectTool::ALL.into_iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, rect.min.y + 5.0 + (idx as f32) * 28.0),
                    Vec2::new(rect.width() - 8.0, 28.0),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_sel_opt", idx)), Sense::click());
                let active = state.timeline.select_tool == tool;
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    let h = Color32::from_rgb(0x3E, 0x3E, 0x44);
                    ui.painter().rect_filled(row, CornerRadius::same(4), h);
                    h
                } else {
                    menu_bg
                };
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(row.min.x + 10.0, row.center().y.round()),
                    tool.label(),
                    11.5,
                    CtWeight::Regular,
                    if active {
                        rgb(EditorPalette::BRAND_CYAN)
                    } else {
                        rgb(EditorPalette::TEXT_PRIMARY)
                    },
                    rbg,
                );
                let sc = tool.shortcut();
                let sw = cleartype_text.measure_width(ui, sc, 10.5, CtWeight::Regular, rgb(EditorPalette::TEXT_MUTED), rbg);
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((row.max.x - 10.0 - sw).round(), row.center().y.round()),
                    sc,
                    10.5,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_MUTED),
                    rbg,
                );
                if resp.clicked() {
                    state.timeline.select_tool = tool;
                    close = true;
                }
            }
        });

    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.select_tool_menu_open = false;
    }
}

/// Panel 4: Right Full-Height Player (`Player.qml` + `ControlItem.qml` + `AudioIndicatorIcon.qml`).
fn show_player_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let (header_rect, body_rect) =
        paint_panel_shell(ui.painter(), rect, EditorLayoutMetrics::PANEL_HEADER_HEIGHT);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let header_bg = rgb(EditorPalette::PANEL_HEADER_BG);
    let panel_bg = rgb(EditorPalette::PANEL_BG);
    let now = ui.input(|i| i.time);

    // Header: `"Player-Timeline 01"` (`Player.qml`: `SubtitleRegular12`, `leftMargin: 12`) + `menu_icon.svg` (`≡`).
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((header_rect.min.x + 12.0).round(), header_rect.center().y.round()),
        &state.player_title,
        12.0,
        CtWeight::Regular,
        rgb(EditorPalette::TEXT_PRIMARY),
        header_bg,
    );
    // Player More Menu (`Player.qml` L477-501: `width: 30`, `rightMargin: 8`, `topMargin: 5`, `bottomMargin: 5`, `opacity: 0.5` when idle/empty).
    let menu_rect = Rect::from_min_size(
        Pos2::new((header_rect.max.x - 8.0 - 30.0).round(), (header_rect.min.y + 5.0).round()),
        Vec2::new(30.0, (header_rect.height() - 10.0).max(20.0)),
    );
    let menu_resp = ui.interact(menu_rect, egui::Id::NULL.with("ed_player_menu"), Sense::click());
    let menu_tint = if ui_state.player_menu_open || menu_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(
            menu_rect,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(255, 255, 255, 16),
        );
        Color32::from_rgb(0xE0, 0xE0, 0xE6)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 128)
    };
    ui.painter().image(
        editor_icons.player_menu.id(),
        menu_rect,
        uv,
        menu_tint,
    );
    if menu_resp.clicked() {
        ui_state.player_menu_open = !ui_state.player_menu_open;
    }

    if ui_state.player_menu_open {
        show_player_menu_popup(ui, menu_rect, ui_state, cleartype_text, now);
    }

    // Bottom Player Transport Bar (`ControlItem.qml`: `height: 36`, muted `#38383B` when empty).
    let ctrl_h = EditorLayoutMetrics::PLAYER_CONTROL_HEIGHT;
    let ctrl_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x, (body_rect.max.y - ctrl_h).max(body_rect.min.y)),
        body_rect.max,
    );
    let cy = ctrl_rect.center().y.round();
    let tc_color = rgb(EditorPalette::TIMECODE_DISABLED);
    let tc_text = "00:00:00:00 / 00:00:00:00";
    let tc_x = (ctrl_rect.min.x + 10.0).round();
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(tc_x, cy),
        tc_text,
        11.0,
        CtWeight::Regular,
        tc_color,
        panel_bg,
    );
    let tc_w = cleartype_text.measure_width(ui, tc_text, 11.0, CtWeight::Regular, tc_color, panel_bg);

    // Stereo L/R 5-block audio level meter (`AudioIndicatorIcon.qml`: 2 columns × 5 blocks, `opacity: 0.2`).
    let meter_x = (tc_x + tc_w + 10.0).round();
    let meter_top = (cy - 7.0).round();
    let block_col = Color32::from_rgb(0x33, 0x33, 0x36);
    for col_idx in 0..2 {
        let bx = meter_x + (col_idx as f32) * 7.0;
        for row_idx in 0..5 {
            let by = meter_top + (row_idx as f32) * 3.0;
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(bx, by), Vec2::new(5.0, 2.0)),
                CornerRadius::ZERO,
                block_col,
            );
        }
    }

    // Centered Play/Pause button (`ControlItem.qml`: `28×28`, muted tint when empty).
    let play_cx = ctrl_rect.center().x.max(meter_x + 28.0).round();
    let play_rect = Rect::from_center_size(Pos2::new(play_cx, cy), Vec2::splat(26.0));
    let play_resp = ui.interact(play_rect, egui::Id::NULL.with("ed_player_play"), Sense::click());
    if play_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let play_tex = if state.is_playing {
        &editor_icons.player_pause
    } else {
        &editor_icons.player_play
    };
    ui.painter().image(
        play_tex.id(),
        play_rect,
        uv,
        if play_resp.hovered() {
            Color32::from_rgb(0xB0, 0xB0, 0xB8)
        } else {
            Color32::from_rgb(0x64, 0x64, 0x6A)
        },
    );
    if play_resp.clicked() {
        state.is_playing = !state.is_playing;
    }
}

fn show_player_menu_popup(
    ui: &egui::Ui,
    anchor: Rect,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
    now: f64,
) {
    let items = ["Preview quality", "Export still frame", "Show safe area"];
    let popup_size = Vec2::new(152.0, (items.len() as f32) * 28.0 + 10.0);
    let popup_pos = Pos2::new((anchor.max.x - popup_size.x).round(), anchor.max.y + 4.0);
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_player_menu_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            let menu_bg = Color32::from_rgb(0x2E, 0x2E, 0x32);
            ui.painter().rect(
                rect,
                CornerRadius::same(8),
                menu_bg,
                Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x42)),
                StrokeKind::Inside,
            );
            for (idx, label) in items.iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, rect.min.y + 5.0 + (idx as f32) * 28.0),
                    Vec2::new(rect.width() - 8.0, 28.0),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_pm_opt", idx)), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    let h = Color32::from_rgb(0x3E, 0x3E, 0x44);
                    ui.painter().rect_filled(row, CornerRadius::same(4), h);
                    h
                } else {
                    menu_bg
                };
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(row.min.x + 10.0, row.center().y.round()),
                    label,
                    11.5,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    rbg,
                );
                if resp.clicked() {
                    ui_state.show_toast(*label, now);
                    close = true;
                }
            }
        });

    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.player_menu_open = false;
    }
}

/// Floating bottom-right `EditPilot` capsule (`CommonAgentCollapsedBubble.qml`: `pillHeight: 48`, `radius: 24`).
fn show_editpilot_pill(
    ui: &mut egui::Ui,
    window_rect: Rect,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);
    let pill_h = EditorLayoutMetrics::EDITPILOT_PILL_HEIGHT;
    let quick_half_w = 40.5_f32;
    let label = "EditPilot";
    let pill_bg = Color32::from_rgb(0x34, 0x36, 0x3A);
    let label_w = cleartype_text.measure_width(ui, label, 12.0, CtWeight::Medium, Color32::WHITE, pill_bg);
    let pill_w = (86.5 + label_w).round();

    let default_pos = Pos2::new(
        (window_rect.max.x - pill_w - 14.0).round(),
        (window_rect.max.y - pill_h - 14.0).round(),
    );
    let min_x = window_rect.min.x + 16.0;
    let max_x = (window_rect.max.x - pill_w - 14.0).max(min_x);
    let min_y = window_rect.min.y + EditorLayoutMetrics::TITLEBAR_HEIGHT + 12.0;
    let max_y = (window_rect.max.y - pill_h - 14.0).max(min_y);

    let pos = Pos2::new(
        (default_pos.x + ui_state.editpilot_offset.x).clamp(min_x, max_x).round(),
        (default_pos.y + ui_state.editpilot_offset.y).clamp(min_y, max_y).round(),
    );
    let pill_rect = Rect::from_min_size(pos, Vec2::new(pill_w, pill_h));

    // Soft ambient drop shadow behind the floating capsule.
    for (expand, dy, alpha) in [(6.0, 6.0, 34), (3.0, 3.0, 56), (1.0, 1.0, 72)] {
        ui.painter().rect_filled(
            pill_rect.translate(Vec2::new(0.0, dy)).expand(expand),
            CornerRadius::same(24 + expand as u8),
            Color32::from_rgba_unmultiplied(0, 0, 0, alpha),
        );
    }

    let resp = ui.interact(
        pill_rect,
        egui::Id::NULL.with("ed_editpilot_pill"),
        Sense::click_and_drag(),
    );
    if resp.dragged() {
        ui_state.editpilot_offset += resp.drag_delta();
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    } else if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    // Pill base fill + soft cyan-teal inner sheen on the right EditPilot half + crisp rim stroke.
    let fill = if resp.hovered() && !resp.dragged() {
        Color32::from_rgb(0x3B, 0x3E, 0x43)
    } else {
        pill_bg
    };
    ui.painter().rect_filled(pill_rect, CornerRadius::same(24), fill);
    // Subtle cyan glow centered around the EditPilot emblem (matches CapCut's `collapsed_bubble_mask_with_quick_edit.png`).
    let glow_center = Pos2::new(pill_rect.min.x + quick_half_w + 20.0, pill_rect.center().y);
    ui.painter().circle_filled(
        glow_center,
        18.0,
        Color32::from_rgba_unmultiplied(0x00, 0xC8, 0xDC, 24),
    );
    ui.painter().circle_filled(
        glow_center,
        11.0,
        Color32::from_rgba_unmultiplied(0x00, 0xD8, 0xEC, 26),
    );
    ui.painter().rect_stroke(
        pill_rect,
        CornerRadius::same(24),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 58)),
        StrokeKind::Inside,
    );

    // Left Quick Edit icon (`quickEditHalf`: `32×32`, `leftMargin: 6`, `20×20` icon at 0.4 opacity).
    let qe_center = Pos2::new((pill_rect.min.x + 22.0).round(), pill_rect.center().y.round());
    let pointer_in_left = ui
        .input(|i| i.pointer.hover_pos())
        .is_some_and(|p| pill_rect.contains(p) && p.x < pill_rect.min.x + quick_half_w);
    if pointer_in_left && !resp.dragged() {
        ui.painter().circle_filled(
            qe_center,
            16.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 16),
        );
    }
    ui.painter().image(
        editor_icons.quick_edit_entry.id(),
        Rect::from_center_size(qe_center, Vec2::splat(19.0)),
        uv,
        Color32::from_rgba_unmultiplied(255, 255, 255, 118),
    );

    // Subtle vertical divider (`x = pill_rect.min.x + quick_half_w`).
    let div_x = (pill_rect.min.x + quick_half_w).round();
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(div_x, (pill_rect.min.y + 8.0).round()),
            Vec2::new(1.0, pill_h - 16.0),
        ),
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(255, 255, 255, 34),
    );

    // Right EditPilot cyan logo (`20×20`) + `"EditPilot"` (`12px` Medium `#FFFFFF`).
    let logo_cx = (div_x + 19.0).round();
    ui.painter().image(
        editor_icons.editpilot_logo.id(),
        Rect::from_center_size(Pos2::new(logo_cx, pill_rect.center().y.round()), Vec2::splat(20.0)),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((logo_cx + 15.0).round(), pill_rect.center().y.round()),
        label,
        12.0,
        CtWeight::Medium,
        Color32::WHITE,
        fill,
    );

    if resp.clicked() {
        if pointer_in_left {
            ui_state.show_toast("Quick Edit activates once media is added", now);
        } else {
            ui_state.show_toast("EditPilot assistant ready", now);
        }
    }
}

/// Interactive `Modify` Project Settings modal dialog (`ProjectConfigDialog.qml`).
fn show_modify_dialog(
    ui: &egui::Ui,
    window_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    // Scrim backdrop.
    ui.painter().rect_filled(
        window_rect,
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(0, 0, 0, 128),
    );
    let dlg_size = Vec2::new(380.0, 290.0);
    let dlg_pos = Pos2::new(
        (window_rect.center().x - dlg_size.x * 0.5).round(),
        (window_rect.center().y - dlg_size.y * 0.5).round(),
    );
    let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));

    egui::Area::new(egui::Id::NULL.with("ed_modify_dialog"))
        .order(egui::Order::Foreground)
        .fixed_pos(dlg_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let frame = egui::Frame::NONE
                .fill(Color32::from_rgb(0x26, 0x26, 0x2A))
                .stroke(Stroke::new(1.0, Color32::from_rgb(0x3E, 0x3E, 0x44)))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(egui::Margin::same(18));
            frame.show(ui, |ui| {
                ui.set_min_size(dlg_size - Vec2::splat(36.0));
                ui.set_max_size(dlg_size - Vec2::splat(36.0));

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Modify project settings")
                            .size(14.0)
                            .strong()
                            .color(rgb(EditorPalette::TEXT_PRIMARY)),
                    );
                });
                ui.add_space(12.0);

                egui::Grid::new("ed_modify_grid")
                    .num_columns(2)
                    .spacing([14.0, 10.0])
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("Name:").color(rgb(EditorPalette::TEXT_MUTED)));
                        let mut name_buf = state.details.name.clone();
                        if ui.add(egui::TextEdit::singleline(&mut name_buf).desired_width(210.0)).changed() {
                            let _ = state.rename_project(&name_buf);
                        }
                        ui.end_row();

                        ui.label(egui::RichText::new("Aspect ratio:").color(rgb(EditorPalette::TEXT_MUTED)));
                        egui::ComboBox::from_id_salt("ed_mod_ratio")
                            .selected_text(&state.details.aspect_ratio)
                            .width(210.0)
                            .show_ui(ui, |ui| {
                                for opt in ["Original", "16:9", "9:16", "1:1", "4:3", "2.35:1"] {
                                    ui.selectable_value(&mut state.details.aspect_ratio, opt.to_owned(), opt);
                                }
                            });
                        ui.end_row();

                        ui.label(egui::RichText::new("Resolution:").color(rgb(EditorPalette::TEXT_MUTED)));
                        egui::ComboBox::from_id_salt("ed_mod_res")
                            .selected_text(&state.details.resolution)
                            .width(210.0)
                            .show_ui(ui, |ui| {
                                for opt in ["Adapted", "480p", "720p", "1080p", "2K", "4K"] {
                                    ui.selectable_value(&mut state.details.resolution, opt.to_owned(), opt);
                                }
                            });
                        ui.end_row();

                        ui.label(egui::RichText::new("Frame rate:").color(rgb(EditorPalette::TEXT_MUTED)));
                        egui::ComboBox::from_id_salt("ed_mod_fps")
                            .selected_text(&state.details.frame_rate)
                            .width(210.0)
                            .show_ui(ui, |ui| {
                                for opt in ["24fps", "25fps", "30fps", "50fps", "60fps"] {
                                    ui.selectable_value(&mut state.details.frame_rate, opt.to_owned(), opt);
                                }
                            });
                        ui.end_row();

                        ui.label(egui::RichText::new("Arrange layers:").color(rgb(EditorPalette::TEXT_MUTED)));
                        let al_label = state.details.arrange_layers_label();
                        ui.checkbox(&mut state.details.arrange_layers, al_label);
                        ui.end_row();

                        ui.label(egui::RichText::new("Proxy:").color(rgb(EditorPalette::TEXT_MUTED)));
                        let px_label = state.details.proxy_label();
                        ui.checkbox(&mut state.details.proxy_enabled, px_label);
                        ui.end_row();
                    });

                ui.add_space(16.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (save_rect, save_resp) =
                        ui.allocate_exact_size(Vec2::new(76.0, 26.0), Sense::click());
                    let sbg = if save_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        rgb(EditorPalette::BRAND_CYAN_HOVER)
                    } else {
                        rgb(EditorPalette::BRAND_CYAN)
                    };
                    ui.painter().rect_filled(save_rect, CornerRadius::same(4), sbg);
                    cleartype_text.paint_center_w(
                        ui,
                        save_rect.center().round(),
                        "Save",
                        12.0,
                        CtWeight::SemiBold,
                        Color32::from_rgb(0x0D, 0x0D, 0x0D),
                        sbg,
                    );
                    if save_resp.clicked() {
                        close = true;
                    }
                });
            });
        });

    if close {
        ui_state.modify_dialog_open = false;
    }
}

fn show_status_toast(
    ui: &egui::Ui,
    window_rect: Rect,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let now = ui.input(|i| i.time);
    let Some((ref msg, started)) = ui_state.status_toast else {
        return;
    };
    let elapsed = (now - started).max(0.0);
    if elapsed >= 2.4 {
        ui_state.status_toast = None;
        return;
    }
    ui.ctx().request_repaint();
    let toast_bg = Color32::from_rgb(0x32, 0x32, 0x37);
    let tw = cleartype_text.measure_width(ui, msg, 11.5, CtWeight::Medium, Color32::WHITE, toast_bg);
    let rect = Rect::from_center_size(
        Pos2::new(window_rect.center().x.round(), (window_rect.min.y + 56.0).round()),
        Vec2::new((tw + 26.0).round(), 28.0),
    );
    ui.painter().rect(
        rect,
        CornerRadius::same(6),
        toast_bg,
        Stroke::new(1.0, Color32::from_rgb(0x46, 0x46, 0x4E)),
        StrokeKind::Inside,
    );
    cleartype_text.paint_center_w(
        ui,
        rect.center().round(),
        msg,
        11.5,
        CtWeight::Medium,
        Color32::WHITE,
        toast_bg,
    );
}

/// Paints a crisp 7×4 upward (`expanded = true`) or downward (`expanded = false`) chevron.
fn paint_small_chevron(painter: &egui::Painter, center: Pos2, expanded: bool, color: Color32) {
    let stroke = Stroke::new(1.3, color);
    let pts = if expanded {
        vec![
            Pos2::new(center.x - 3.2, center.y + 1.5),
            Pos2::new(center.x, center.y - 1.7),
            Pos2::new(center.x + 3.2, center.y + 1.5),
        ]
    } else {
        vec![
            Pos2::new(center.x - 3.2, center.y - 1.5),
            Pos2::new(center.x, center.y + 1.7),
            Pos2::new(center.x + 3.2, center.y - 1.5),
        ]
    };
    painter.add(Shape::line(pts, stroke));
}

/// Paints a clean dashed rounded rectangle matching Qt `QUIShapeRectangle` `ShapePath.DashLine`.
fn paint_dashed_rounded_rect(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    stroke_w: f32,
    color: Color32,
    dash_len: f32,
    gap_len: f32,
) {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let stroke = Stroke::new(stroke_w, color);
    let mut poly: Vec<Pos2> = Vec::with_capacity(48);
    let corners = [
        (Pos2::new(rect.max.x - r, rect.min.y + r), -std::f32::consts::FRAC_PI_2, 0.0),
        (Pos2::new(rect.max.x - r, rect.max.y - r), 0.0, std::f32::consts::FRAC_PI_2),
        (Pos2::new(rect.min.x + r, rect.max.y - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (Pos2::new(rect.min.x + r, rect.min.y + r), std::f32::consts::PI, 1.5 * std::f32::consts::PI),
    ];
    for (center, a0, a1) in corners {
        for s in 0..=4 {
            let a = a0 + (a1 - a0) * (s as f32 / 4.0);
            poly.push(Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()));
        }
    }
    if let Some(&first) = poly.first() {
        poly.push(first);
    }

    let pattern = dash_len + gap_len;
    let mut dist = 0.0_f32;
    for seg in poly.windows(2) {
        let a = seg[0];
        let b = seg[1];
        let seg_len = a.distance(b);
        if seg_len < 0.01 {
            continue;
        }
        let dir = (b - a) / seg_len;
        let mut cursor = 0.0_f32;
        while cursor < seg_len {
            let phase = dist % pattern;
            let in_dash = phase < dash_len;
            let rem_phase = if in_dash { dash_len - phase } else { pattern - phase };
            let step = rem_phase.min(seg_len - cursor);
            if in_dash && step > 0.2 {
                let p0 = a + dir * cursor;
                let p1 = a + dir * (cursor + step);
                painter.line_segment([p0, p1], stroke);
            }
            cursor += step;
            dist += step;
        }
    }
}

/// Greedy path/word wrapper so long Windows paths cleanly wrap across 2+ lines inside `Details`.
fn wrap_text_lines(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    text: &str,
    pixel_size: f32,
    max_width: f32,
    fg: Color32,
    bg: Color32,
) -> Vec<String> {
    if cleartype_text.measure_width(ui, text, pixel_size, CtWeight::Regular, fg, bg) <= max_width {
        return vec![text.to_owned()];
    }
    let mut lines = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        let mut candidate = cur.clone();
        candidate.push(ch);
        if !cur.is_empty()
            && cleartype_text.measure_width(ui, &candidate, pixel_size, CtWeight::Regular, fg, bg)
                > max_width
        {
            // Prefer breaking right after `/` when possible for clean path wrapping.
            if let Some(slash_idx) = cur.rfind('/') {
                if slash_idx > 4 && slash_idx + 1 < cur.len() {
                    let head = cur[..=slash_idx].to_owned();
                    let tail = cur[slash_idx + 1..].to_owned();
                    lines.push(head);
                    cur = tail;
                    cur.push(ch);
                    continue;
                }
            }
            lines.push(std::mem::take(&mut cur));
        }
        cur.push(ch);
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portrait_preview_layout_matches_capcut_panel_topology() {
        let grid = Rect::from_min_size(Pos2::new(8.0, 36.0), Vec2::new(1252.0, 606.0));
        let state = EditorWorkspaceState::new_project("1211", "C:/Drafts");
        let rects = compute_panel_rects(grid, &state);

        // Player spans full grid height on the right.
        assert!((rects.player.min.y - grid.min.y).abs() < 1.0);
        assert!((rects.player.max.y - grid.max.y).abs() < 1.0);
        assert!((rects.player.max.x - grid.max.x).abs() < 1.0);

        // Media & Details sit side-by-side in the top-left row with exact 6px gap.
        assert!((rects.media.min.y - rects.details.min.y).abs() < 1.0);
        assert!((rects.media.max.y - rects.details.max.y).abs() < 1.0);
        assert!((rects.details.min.x - rects.media.max.x - EditorLayoutMetrics::PANEL_GAP).abs() < 1.0);

        // Timeline spans full width under Media + Details and stops left of Player.
        assert!((rects.timeline.min.x - rects.media.min.x).abs() < 1.0);
        assert!((rects.timeline.max.x - rects.details.max.x).abs() < 1.0);
        assert!((rects.timeline.min.y - rects.media.max.y - EditorLayoutMetrics::PANEL_GAP).abs() < 1.0);
        assert!((rects.timeline.max.y - grid.max.y).abs() < 1.0);
    }

    #[test]
    fn default_media_and_attributes_layouts_match_capcut_schematics() {
        let grid = Rect::from_min_size(Pos2::new(8.0, 36.0), Vec2::new(1252.0, 606.0));
        let mut state = EditorWorkspaceState::new_project("1211", "C:/Drafts");

        // Default (`layout_default.svg`): Media | Player | Details over full-width Timeline.
        state.layout_mode = EditorLayoutMode::Default;
        let r_def = compute_panel_rects(grid, &state);
        assert!(r_def.media.max.x < r_def.player.min.x);
        assert!(r_def.player.max.x < r_def.details.min.x);
        assert!((r_def.timeline.min.x - grid.min.x).abs() < 1.0);
        assert!((r_def.timeline.max.x - grid.max.x).abs() < 1.0);

        // Media (`layout_media.svg`): full-height Left Media; Player | Details top-right; Timeline bottom-right.
        state.layout_mode = EditorLayoutMode::Media;
        let r_med = compute_panel_rects(grid, &state);
        assert!((r_med.media.min.y - grid.min.y).abs() < 1.0);
        assert!((r_med.media.max.y - grid.max.y).abs() < 1.0);
        assert!(r_med.media.max.x < r_med.timeline.min.x);

        // Attributes (`layout_adjustment.svg`): full-height Right Details; Media | Player top-left; Timeline bottom-left.
        state.layout_mode = EditorLayoutMode::Attributes;
        let r_att = compute_panel_rects(grid, &state);
        assert!((r_att.details.min.y - grid.min.y).abs() < 1.0);
        assert!((r_att.details.max.y - grid.max.y).abs() < 1.0);
        assert!(r_att.timeline.max.x < r_att.details.min.x);

        // Reset restores defaults cleanly.
        state.left_column_ratio = 0.55;
        state.reset_current_layout();
        assert!((state.left_column_ratio - 0.678).abs() < 1e-5);
    }
}
