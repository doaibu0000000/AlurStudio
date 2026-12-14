use crate::theme::Rgb;

/// CapCut Desktop 9.9 Editor dark neutral color palette (`LVColor` tokens verified via REA).
pub struct EditorPalette;

impl EditorPalette {
    /// Outer window canvas & inter-panel gap (`LVColor.Fill_Background_Level2`, `#1C1C1C`).
    pub const WINDOW_BG: Rgb = Rgb::new(0x1C, 0x1C, 0x1C);
    /// Panel interior body (`LVColor.Fill_Background_Level3`, `#262626`).
    pub const PANEL_BG: Rgb = Rgb::new(0x26, 0x26, 0x26);
    /// Panel header, footer, and AI tool card fill (`LVColor.Fill_Background_Level4`, `#303030`).
    pub const PANEL_HEADER_BG: Rgb = Rgb::new(0x30, 0x30, 0x30);
    /// Media Import dropzone idle fill (`#3B3B3B`).
    pub const IMPORT_BOX_BG: Rgb = Rgb::new(0x3B, 0x3B, 0x3B);
    /// Media Import dropzone hover fill (`#434346`).
    pub const IMPORT_BOX_HOVER: Rgb = Rgb::new(0x43, 0x43, 0x46);
    /// Secondary left-menu button fill (`LVColor.Black5`, `#353538`).
    pub const BUTTON_BG: Rgb = Rgb::new(0x35, 0x35, 0x38);
    /// Secondary left-menu button hover fill (`#444448`).
    pub const BUTTON_HOVER: Rgb = Rgb::new(0x44, 0x44, 0x48);
    /// Titlebar right secondary pills (`Pro`, `+ 500`, `Share` — `LVColor.Fill_Button_Level3`, `#4F4F4F`).
    pub const TITLEBAR_PILL_BG: Rgb = Rgb::new(0x4F, 0x4F, 0x4F);
    /// Titlebar right secondary pills hover fill (`LVColor.Fill_Button_Level4`, `#5C5C60`).
    pub const TITLEBAR_PILL_HOVER: Rgb = Rgb::new(0x5C, 0x5C, 0x60);
    /// Modify footer button fill (`ProjectConfigView.qml` `VETextButton_secondary1`, `#4F4F4F`).
    pub const MODIFY_BTN_BG: Rgb = Rgb::new(0x4F, 0x4F, 0x4F);
    /// Modify footer button hover fill (`#5C5C60`).
    pub const MODIFY_BTN_HOVER: Rgb = Rgb::new(0x5C, 0x5C, 0x60);
    /// CapCut primary cyan (`LVColor.Brand_Primary_Default`, `#00C1CD`).
    pub const BRAND_CYAN: Rgb = Rgb::new(0x00, 0xC1, 0xCD);
    /// CapCut primary cyan hover (`LVColor.Brand_Primary_Hover`, `#19CED9`).
    pub const BRAND_CYAN_HOVER: Rgb = Rgb::new(0x19, 0xCE, 0xD9);
    /// CapCut primary cyan pressed (`LVColor.Brand_Primary_Pressed`, `#00A5B0`).
    pub const BRAND_CYAN_PRESSED: Rgb = Rgb::new(0x00, 0xA5, 0xB0);
    /// Crisp primary text (`LVColor.Text_Primary`, `#E8E8EC`).
    pub const TEXT_PRIMARY: Rgb = Rgb::new(0xE8, 0xE8, 0xEC);
    /// Secondary detail value text (`LVColor.Text_Secondary`, `#D0D0D5`).
    pub const TEXT_SECONDARY: Rgb = Rgb::new(0xD0, 0xD0, 0xD5);
    /// Muted label / placeholder text (`LVColor.Text_Placeholder`, `#86868C`).
    pub const TEXT_MUTED: Rgb = Rgb::new(0x86, 0x86, 0x8C);
    /// Disabled player timecode text (`#38383B` from `ControlItem.qml: "#343435"`).
    pub const TIMECODE_DISABLED: Rgb = Rgb::new(0x38, 0x38, 0x3B);
    /// Hairline header separator (`LVColor.Black0`, `#1F1F21`).
    pub const HAIRLINE_DARK: Rgb = Rgb::new(0x1F, 0x1F, 0x21);
    /// Subtle internal divider (`LVColor.Line_Level2`, `#343438`).
    pub const DIVIDER_LINE: Rgb = Rgb::new(0x34, 0x34, 0x38);
    /// AI tool card border (`GenAiButton.qml: "#3E3E42"`).
    pub const CARD_BORDER: Rgb = Rgb::new(0x3E, 0x3E, 0x42);
    /// Tree group row background & active child pill (`#3B3B3B`, measured from CapCut 10.0).
    pub const TREE_GROUP_BG: Rgb = Rgb::new(0x3B, 0x3B, 0x3B);
    pub const TREE_ACTIVE_BG: Rgb = Rgb::new(0x3B, 0x3B, 0x3B);
}

/// CapCut Desktop 9.9 Editor geometry metrics (`MainWindow.qml` + panel QMLs).
pub struct EditorLayoutMetrics;

impl EditorLayoutMetrics {
    /// `MainWindow.qml`: `minimumVirtualWidth: CAPCUT ? 1268 : 1180`, `minimumVirtualHeight: 650`.
    pub const MIN_WINDOW_WIDTH: f32 = 1268.0;
    pub const MIN_WINDOW_HEIGHT: f32 = 650.0;
    /// `MainWindow.qml`: `titleBar.height: 36`.
    pub const TITLEBAR_HEIGHT: f32 = 36.0;
    /// Outer margin around the docked editor panel grid (`MainWindow.qml`: `8px`).
    pub const OUTER_MARGIN: f32 = 8.0;
    /// Gap between docked panels (`DockWidgetFrame.qml` `contentsMargin: 1` × 2 + `5px` splitter = `7px`).
    pub const PANEL_GAP: f32 = 7.0;
    /// Docked panel corner radius (`8px` across Media, Details, Timeline, Player).
    pub const PANEL_RADIUS: u8 = 8;
    /// Top header strip height inside Media tabs, Details header, and Player header (`42px`).
    pub const PANEL_HEADER_HEIGHT: f32 = 42.0;
    /// Details bottom footer bar height (`ProjectConfigView.qml`: `controlItem.height: 36`).
    pub const DETAILS_FOOTER_HEIGHT: f32 = 36.0;
    /// Timeline toolbar height (`MainTimeLine.qml`: `toolBarHeight: 32`).
    pub const TIMELINE_TOOLBAR_HEIGHT: f32 = 32.0;
    /// Player bottom control strip height (`Player.qml`: `36px`).
    pub const PLAYER_CONTROL_HEIGHT: f32 = 36.0;
    /// Left tree sidebar width inside Media panel (`NewTabPanel.qml`: `leftTabWidth: CAPCUT ? 120 : 96`).
    pub const MEDIA_TREE_WIDTH: f32 = 120.0;
    /// Floating EditPilot capsule height (`CommonAgentCollapsedBubble.qml`: `pillHeight: 48`).
    pub const EDITPILOT_PILL_HEIGHT: f32 = 48.0;

    /// Computes initial editor window `(width, height)` matching CapCut's smallest initial editor size
    /// (`MainWindow.qml`: `minimumVirtualWidth: 1268`, `minimumVirtualHeight: 650`), clamping down only
    /// if the display work area is smaller than `1268×650`.
    #[must_use]
    pub fn window_size_for_work_area(work_w: f32, work_h: f32) -> (f32, f32) {
        let max_w = (work_w - 24.0).max(960.0);
        let max_h = (work_h - 24.0).max(540.0);
        let w = Self::MIN_WINDOW_WIDTH.min(max_w).round();
        let h = Self::MIN_WINDOW_HEIGHT.min(max_h).round();
        (w, h)
    }
}
