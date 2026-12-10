//! Color tokens and layout metrics matching the CapCut Desktop dark interface.

/// Framework-agnostic RGB color token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    /// Creates an RGB token from 8-bit color channels.
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// CapCut Desktop dark teal-slate color palette sampled from the native desktop UI.
pub struct Palette;

impl Palette {
    /// Main seamless workspace canvas behind the home view (`#00191D`).
    pub const BG_WINDOW: Rgb = Rgb::new(0, 25, 29);
    /// Top custom title bar background matching the window canvas (`#00191D`).
    pub const BG_HEADER: Rgb = Rgb::new(0, 25, 29);
    /// Subtle panel border color for internal splits when needed.
    pub const HEADER_BORDER: Rgb = Rgb::new(18, 46, 51);
    /// Subtle outer frame stroke when the window is unmaximized (`#37383A`).
    pub const WINDOW_BORDER: Rgb = Rgb::new(55, 56, 58);
    /// Muted teal-slate color for the top-left CapCut logo mark and wordmark (`#33474A`).
    pub const BRAND_MUTED: Rgb = Rgb::new(51, 71, 74);
    /// Primary crisp cool-white text & active icon color (`#EAFCFF`).
    pub const TEXT_PRIMARY: Rgb = Rgb::new(234, 252, 255);
    /// Default stroke/fill for top-right utility icons (`#E4E9EA`).
    pub const ICON_PRIMARY: Rgb = Rgb::new(228, 233, 234);
    /// Softer tone for the window minimize control (`#9EABAE`).
    pub const WINDOW_CONTROL_MINIMIZE: Rgb = Rgb::new(158, 171, 174);
    /// Crisp tone for window maximize and close controls (`#CBD2D4`).
    pub const WINDOW_CONTROL_PRIMARY: Rgb = Rgb::new(203, 210, 212);
    /// Muted foreground color for secondary dividers or inactive states.
    pub const ICON_MUTED: Rgb = Rgb::new(130, 152, 156);
    /// Vertical separator between utility buttons and window controls (`#33474A`).
    pub const DIVIDER: Rgb = Rgb::new(51, 71, 74);
    /// Hover surface for top-bar icon buttons.
    pub const HOVER_BG: Rgb = Rgb::new(16, 46, 51);
    /// Active/selected surface for toggled top-bar utility buttons.
    pub const ACTIVE_BG: Rgb = Rgb::new(24, 62, 68);
    /// Windows-style red hover background for the close button.
    pub const CLOSE_HOVER_BG: Rgb = Rgb::new(232, 17, 35);
    /// Top account header background inside the sidebar profile card (`#0B2124`).
    pub const CARD_HEADER_BG: Rgb = Rgb::new(11, 33, 36);
    /// Lower Pro membership body background inside the sidebar profile card (`#162729`).
    pub const CARD_BODY_BG: Rgb = Rgb::new(22, 39, 41);
    /// Circular switch-account icon button background (`#3A3A3D`).
    pub const CARD_SWITCH_BG: Rgb = Rgb::new(58, 58, 61);
    /// Action pill button background inside the sidebar profile card (`#202E30`).
    pub const CARD_BUTTON_BG: Rgb = Rgb::new(32, 46, 48);
    /// Action pill button hover background (`#2A3B3E`).
    pub const CARD_BUTTON_HOVER_BG: Rgb = Rgb::new(42, 59, 62);
    /// Muted status/ID text inside sidebar cards (`#868E8C`).
    pub const TEXT_MUTED: Rgb = Rgb::new(134, 142, 140);
}

/// Layout geometry constants (in logical points) for the desktop shell.
pub struct LayoutMetrics;

impl LayoutMetrics {
    /// CapCut 9.9 main window size measured live with REA (Frida `GetWindowRect`) on a
    /// 1920×1032 work area at 96 DPI: 1168×648, which is also its `WM_GETMINMAXINFO` min-track size.
    pub const DEFAULT_WINDOW_WIDTH: f32 = 1168.0;
    pub const DEFAULT_WINDOW_HEIGHT: f32 = 648.0;
    pub const MIN_WINDOW_WIDTH: f32 = 1168.0;
    pub const MIN_WINDOW_HEIGHT: f32 = 648.0;
    /// Reference work area used for the CapCut measurement above.
    const REFERENCE_WORK_WIDTH: f32 = 1920.0;
    const REFERENCE_WORK_HEIGHT: f32 = 1032.0;

    pub const WINDOW_CORNER_RADIUS: u8 = 10;
    pub const HEADER_HEIGHT: f32 = 41.0;
    pub const HEADER_HORIZONTAL_PADDING: f32 = 16.0;
    pub const BRAND_ICON_WIDTH: f32 = 18.0;
    pub const BRAND_ICON_HEIGHT: f32 = 17.0;
    pub const BRAND_ICON_GAP: f32 = 6.0;
    pub const BRAND_FONT_SIZE: f32 = 13.0;
    pub const UTILITY_BUTTON_SIZE: f32 = 28.0;
    pub const UTILITY_ICON_SPACING: f32 = 8.0;
    pub const WINDOW_CONTROL_WIDTH: f32 = 36.0;
    pub const RIGHT_CLUSTER_PADDING: f32 = 11.0;
    pub const DIVIDER_HALF_GAP: f32 = 2.5;
    pub const DIVIDER_HEIGHT: f32 = 12.0;
    pub const RESIZE_BORDER_WIDTH: f32 = 5.0;
    pub const SIDEBAR_CARD_LEFT_PADDING: f32 = 16.0;
    pub const SIDEBAR_CARD_WIDTH: f32 = 180.0;
    pub const SIDEBAR_CARD_HEIGHT: f32 = 144.0;
    pub const HERO_CONTENT_LEFT: f32 = 240.0;

    /// Computes initial window `(width, height)` in logical points scaled to the monitor work area.
    #[must_use]
    pub fn window_size_for_work_area(work_w: f32, work_h: f32) -> (f32, f32) {
        let max_w = (work_w - 32.0).max(Self::MIN_WINDOW_WIDTH);
        let max_h = (work_h - 32.0).max(Self::MIN_WINDOW_HEIGHT);
        let width = (work_w * Self::DEFAULT_WINDOW_WIDTH / Self::REFERENCE_WORK_WIDTH)
            .round()
            .clamp(Self::MIN_WINDOW_WIDTH, max_w);
        let height = (work_h * Self::DEFAULT_WINDOW_HEIGHT / Self::REFERENCE_WORK_HEIGHT)
            .round()
            .clamp(Self::MIN_WINDOW_HEIGHT, max_h);
        (width, height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_matches_capcut_dark_teal_surface() {
        assert_eq!(Palette::BG_WINDOW, Rgb::new(0, 25, 29));
        assert_eq!(Palette::BG_HEADER, Palette::BG_WINDOW);
        assert_eq!(Palette::BRAND_MUTED, Rgb::new(51, 71, 74));
        assert!(Palette::TEXT_PRIMARY.r > 230 && Palette::TEXT_PRIMARY.g > 245);
        assert_eq!(Palette::CLOSE_HOVER_BG, Rgb::new(232, 17, 35));
    }

    #[test]
    fn layout_metrics_have_valid_dimensions() {
        assert!(LayoutMetrics::DEFAULT_WINDOW_WIDTH >= LayoutMetrics::MIN_WINDOW_WIDTH);
        assert!(LayoutMetrics::DEFAULT_WINDOW_HEIGHT >= LayoutMetrics::MIN_WINDOW_HEIGHT);
        assert!(LayoutMetrics::HEADER_HEIGHT >= LayoutMetrics::UTILITY_BUTTON_SIZE);
        assert!(LayoutMetrics::HEADER_HEIGHT > LayoutMetrics::DIVIDER_HEIGHT);
        assert!(LayoutMetrics::BRAND_ICON_WIDTH > LayoutMetrics::BRAND_ICON_HEIGHT);
        assert!(LayoutMetrics::RESIZE_BORDER_WIDTH > 0.0);
        assert_eq!(
            LayoutMetrics::window_size_for_work_area(1920.0, 1032.0),
            (1168.0, 648.0)
        );
    }
}
