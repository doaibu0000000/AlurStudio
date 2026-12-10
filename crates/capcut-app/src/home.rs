use capcut_core::account::AccountSummary;
use capcut_core::nav::SidebarNavItem;
use capcut_core::theme::{LayoutMetrics, Palette};
use eframe::egui::{
    self,
    text::{LayoutJob, TextFormat},
    Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Response, Sense,
    Stroke, Vec2,
};

use crate::app::{
    rgb, BODY_FONT_FAMILY, HERO_FONT_FAMILY, ITALIC_HERO_FONT_FAMILY, MEDIUM_FONT_FAMILY,
};
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::icons;
use crate::svg_icons::SidebarIconTextures;

/// CapCut 9.9 scroll & `ScrollBar.qml` parameters measured live via REA Frida.
const SCROLL_FLICK_DECELERATION: f32 = 1500.0;
const SCROLL_MAX_FLICK_VELOCITY: f32 = 2500.0;
const SCROLL_DRAG_THRESHOLD: f32 = 6.0;
const SCROLL_SB_TRACK_WIDTH: f32 = 10.0;
const SCROLL_SB_PADDING: f32 = 2.0;
const SCROLL_SB_HANDLE_WIDTH: f32 = 6.0;
const SCROLL_SB_MIN_THUMB_H: f32 = 10.0;
const SCROLL_SB_ACTIVE_OPACITY: f32 = 0.75;
const SCROLL_SB_PAUSE_SECS: f64 = 0.45;
const SCROLL_SB_FADE_SECS: f64 = 0.20;
const SIDEBAR_FADE_MASK_HEIGHT: f32 = 16.0;

/// Per-pane scroll profile matching CapCut's distinct sidebar vs main Home behaviors.
#[derive(Debug, Clone, Copy)]
pub struct CapCutScrollConfig {
    /// Vertical pixels scrolled per standard mouse wheel detent (`±120`).
    pub wheel_step_per_notch: f32,
    /// Optional smooth wheel ease-out deceleration (`None` = instant step like `HomePageTabControlX`).
    pub wheel_smooth_decel: Option<f32>,
    /// Whether mouse wheel scrolling activates the `ScrollBar` (`false` on sidebar, `true` on main Home).
    pub wheel_activates_scrollbar: bool,
}

/// CapCut left sidebar (`HomePageTabControlX`): instant 90px wheel step, scrollbar hidden on wheel.
const SIDEBAR_SCROLL_CONFIG: CapCutScrollConfig = CapCutScrollConfig {
    wheel_step_per_notch: 90.0,
    wheel_smooth_decel: None,
    wheel_activates_scrollbar: false,
};

/// CapCut right main Home (`VEGridView`): smooth 72px wheel glide, scrollbar visible on wheel & drag.
const MAIN_HOME_SCROLL_CONFIG: CapCutScrollConfig = CapCutScrollConfig {
    wheel_step_per_notch: 72.0,
    wheel_smooth_decel: Some(5500.0),
    wheel_activates_scrollbar: true,
};

/// Queries live OS hardware mouse button state on Windows so a lost `WM_*BUTTONUP` after
/// `WM_CAPTURECHANGED` / `StartDrag` / focus loss can never leave `egui`'s cached drag state stuck.
#[cfg(target_os = "windows")]
fn os_mouse_button_down(secondary: bool) -> bool {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetAsyncKeyState(vkey: i32) -> i16;
        fn GetSystemMetrics(index: i32) -> i32;
    }
    const VK_LBUTTON: i32 = 0x01;
    const VK_RBUTTON: i32 = 0x02;
    const SM_SWAPBUTTON: i32 = 23;
    // SAFETY: Pure Win32 queries with no pointer arguments.
    unsafe {
        let swapped = GetSystemMetrics(SM_SWAPBUTTON) != 0;
        let vkey = match (secondary, swapped) {
            (false, false) | (true, true) => VK_LBUTTON,
            (true, false) | (false, true) => VK_RBUTTON,
        };
        (GetAsyncKeyState(vkey) as u16 & 0x8000) != 0
    }
}

#[cfg(not(target_os = "windows"))]
fn os_mouse_button_down(_secondary: bool) -> bool {
    true
}

/// Frame snapshot of pointer & wheel inputs passed into [`CapCutScrollState::step_frame`].
#[derive(Debug, Clone, Copy)]
struct ScrollFrameInput {
    now: f64,
    dt: f32,
    focused: bool,
    pointer_pos: Option<Pos2>,
    primary_pressed: bool,
    primary_down: bool,
    secondary_pressed: bool,
    secondary_down: bool,
    wheel_dy: f32,
    allow_primary_content_drag: bool,
}

/// Output flags from [`CapCutScrollState::step_frame`].
#[derive(Debug, Clone, Copy)]
struct ScrollFrameOutcome {
    sb_hovered: bool,
    allow_item_interact: bool,
    needs_repaint: bool,
}

/// Scroll state replicating CapCut's `QQuickFlickable` + `ScrollBar.qml` physics.
#[derive(Debug, Default)]
pub struct CapCutScrollState {
    pub scroll_y: f32,
    pub velocity_y: f32,
    pub wheel_target_y: Option<f32>,
    pub drag_origin_y: Option<f32>,
    pub drag_last_y: f32,
    pub drag_active: bool,
    pub drag_button_secondary: bool,
    pub sb_dragging: bool,
    pub sb_drag_grab_offset: f32,
    pub sb_active_prev: bool,
    pub sb_inactive_since: Option<f64>,
    pub sb_opacity: f32,
    pub suppress_click: bool,
}

impl CapCutScrollState {
    /// Returns `true` if this scroll container currently owns an active pointer drag.
    #[must_use]
    pub const fn is_pointer_dragging(&self) -> bool {
        self.sb_dragging || self.drag_active || self.drag_origin_y.is_some()
    }

    /// Cancels any active drag immediately (used on focus loss or hardware button release).
    pub fn cancel_drag(&mut self) {
        if self.drag_active {
            self.suppress_click = true;
        }
        self.drag_origin_y = None;
        self.drag_active = false;
        self.sb_dragging = false;
        self.velocity_y = 0.0;
    }

    /// Converts an `egui::Event::MouseWheel` delta into CapCut's exact vertical scroll delta.
    #[must_use]
    pub fn wheel_scroll_delta(
        cfg: CapCutScrollConfig,
        unit: egui::MouseWheelUnit,
        delta_y: f32,
        viewport_h: f32,
    ) -> f32 {
        match unit {
            egui::MouseWheelUnit::Line => -delta_y * cfg.wheel_step_per_notch,
            egui::MouseWheelUnit::Point => -delta_y * (cfg.wheel_step_per_notch / 120.0),
            egui::MouseWheelUnit::Page => -delta_y * viewport_h,
        }
    }

    /// Computes `(thumb_y_rel, thumb_h)` relative to `viewport.min.y` matching Qt `ScrollBar.qml`.
    #[must_use]
    pub fn scrollbar_thumb_geometry(viewport_h: f32, content_h: f32, scroll_y: f32) -> (f32, f32) {
        let inner_h = (viewport_h - 2.0 * SCROLL_SB_PADDING).max(SCROLL_SB_MIN_THUMB_H);
        let max_scroll = (content_h - viewport_h).max(0.0);
        if content_h <= 0.0 || max_scroll <= 0.0 {
            return (SCROLL_SB_PADDING, inner_h);
        }
        let thumb_h = ((viewport_h / content_h) * inner_h).clamp(SCROLL_SB_MIN_THUMB_H, inner_h);
        let travel = (inner_h - thumb_h).max(0.0);
        let progress = (scroll_y / max_scroll).clamp(0.0, 1.0);
        (SCROLL_SB_PADDING + progress * travel, thumb_h)
    }

    /// Advances the Qt `ScrollBar.qml` opacity state machine (`0.75` active -> `450ms` pause -> `200ms` fade).
    /// Returns `true` while an animation needs repaint.
    pub fn update_scrollbar_opacity(&mut self, active_now: bool, now: f64) -> bool {
        let mut needs_repaint = false;
        if active_now {
            self.sb_opacity = SCROLL_SB_ACTIVE_OPACITY;
            self.sb_inactive_since = None;
        } else {
            if self.sb_active_prev {
                self.sb_inactive_since = Some(now);
            }
            if let Some(since) = self.sb_inactive_since {
                let elapsed = (now - since).max(0.0);
                if elapsed < SCROLL_SB_PAUSE_SECS {
                    self.sb_opacity = SCROLL_SB_ACTIVE_OPACITY;
                    needs_repaint = true;
                } else if elapsed < SCROLL_SB_PAUSE_SECS + SCROLL_SB_FADE_SECS {
                    let t = ((elapsed - SCROLL_SB_PAUSE_SECS) / SCROLL_SB_FADE_SECS) as f32;
                    self.sb_opacity = (SCROLL_SB_ACTIVE_OPACITY * (1.0 - t))
                        .clamp(0.0, SCROLL_SB_ACTIVE_OPACITY);
                    needs_repaint = true;
                } else {
                    self.sb_opacity = 0.0;
                    self.sb_inactive_since = None;
                }
            } else {
                self.sb_opacity = 0.0;
            }
        }
        self.sb_active_prev = active_now;
        needs_repaint
    }

    /// Collects frame input from `egui` and validates button-down flags against live OS hardware state.
    fn read_egui_input(
        ui: &egui::Ui,
        cfg: CapCutScrollConfig,
        hit_viewport: Rect,
        allow_primary_content_drag: bool,
    ) -> ScrollFrameInput {
        let viewport_h = hit_viewport.height();
        let (
            now,
            dt,
            focused,
            pointer_pos,
            primary_pressed,
            egui_primary_down,
            secondary_pressed,
            egui_secondary_down,
            wheel_dy,
        ) = ui.input(|i| {
            let pos = i.pointer.interact_pos().or_else(|| i.pointer.hover_pos());
            let mut wheel_sum = 0.0_f32;
            if pos.is_some_and(|p| hit_viewport.contains(p)) {
                for ev in &i.events {
                    if let egui::Event::MouseWheel { unit, delta, .. } = ev {
                        wheel_sum += Self::wheel_scroll_delta(cfg, *unit, delta.y, viewport_h);
                    }
                }
            }
            (
                i.time,
                i.stable_dt.clamp(0.0, 0.05),
                i.focused,
                pos,
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.secondary_pressed(),
                i.pointer.secondary_down(),
                wheel_sum,
            )
        });

        let primary_down = focused && egui_primary_down && os_mouse_button_down(false);
        let secondary_down = focused && egui_secondary_down && os_mouse_button_down(true);

        ScrollFrameInput {
            now,
            dt,
            focused,
            pointer_pos,
            primary_pressed: primary_pressed && primary_down,
            primary_down,
            secondary_pressed: secondary_pressed && secondary_down,
            secondary_down,
            wheel_dy,
            allow_primary_content_drag,
        }
    }

    /// Runs one frame of CapCut scroll physics, scrollbar drag, wheel handling, and fade state.
    fn step_frame(
        &mut self,
        cfg: CapCutScrollConfig,
        hit_viewport: Rect,
        sb_track_rect: Rect,
        content_h: f32,
        other_pane_dragging: bool,
        input: ScrollFrameInput,
    ) -> ScrollFrameOutcome {
        let viewport_h = sb_track_rect.height();
        let max_scroll = (content_h - viewport_h).max(0.0);
        self.scroll_y = self.scroll_y.clamp(0.0, max_scroll);
        if let Some(target) = self.wheel_target_y {
            self.wheel_target_y = Some(target.clamp(0.0, max_scroll));
        }

        let mut needs_repaint = false;
        let pointer_in_hit = input.pointer_pos.is_some_and(|p| hit_viewport.contains(p));
        let sb_hovered =
            max_scroll > 0.5 && input.pointer_pos.is_some_and(|p| sb_track_rect.contains(p));

        let (thumb_y_rel, thumb_h) =
            Self::scrollbar_thumb_geometry(viewport_h, content_h, self.scroll_y);
        let inner_top = sb_track_rect.min.y + SCROLL_SB_PADDING;
        let inner_h = (viewport_h - 2.0 * SCROLL_SB_PADDING).max(SCROLL_SB_MIN_THUMB_H);
        let thumb_travel = (inner_h - thumb_h).max(0.0);
        let thumb_rect_initial = Rect::from_min_size(
            Pos2::new(
                sb_track_rect.max.x - SCROLL_SB_PADDING - SCROLL_SB_HANDLE_WIDTH,
                sb_track_rect.min.y + thumb_y_rel,
            ),
            Vec2::new(SCROLL_SB_HANDLE_WIDTH, thumb_h),
        );

        // Immediately abort any drag if window lost focus, cursor vanished, or another pane owns drag.
        if !input.focused || input.pointer_pos.is_none() || other_pane_dragging || max_scroll <= 0.5
        {
            self.cancel_drag();
            if max_scroll <= 0.5 {
                self.velocity_y = 0.0;
                self.wheel_target_y = None;
            }
        }

        // 1. Scrollbar thumb / track direct drag.
        if max_scroll > 0.5 && !other_pane_dragging && input.primary_pressed && sb_hovered {
            if let Some(p) = input.pointer_pos {
                self.sb_dragging = true;
                self.velocity_y = 0.0;
                self.wheel_target_y = None;
                self.drag_origin_y = None;
                self.drag_active = false;
                self.sb_drag_grab_offset = if thumb_rect_initial.contains(p) {
                    p.y - thumb_rect_initial.min.y
                } else {
                    thumb_h * 0.5
                };
            }
        }
        if self.sb_dragging {
            if input.primary_down {
                if let Some(p) = input.pointer_pos {
                    let target_thumb_rel =
                        (p.y - self.sb_drag_grab_offset - inner_top).clamp(0.0, thumb_travel);
                    self.scroll_y = if thumb_travel > 0.0 {
                        (target_thumb_rel / thumb_travel) * max_scroll
                    } else {
                        0.0
                    };
                }
            } else {
                self.sb_dragging = false;
            }
        }

        // 2. Content click-and-drag scrolling with Qt `QQuickFlickable` momentum.
        if !self.sb_dragging && !other_pane_dragging && max_scroll > 0.5 {
            if input.primary_pressed
                && input.allow_primary_content_drag
                && pointer_in_hit
                && !sb_hovered
            {
                if let Some(p) = input.pointer_pos {
                    self.drag_origin_y = Some(p.y);
                    self.drag_last_y = p.y;
                    self.drag_active = false;
                    self.drag_button_secondary = false;
                    self.velocity_y = 0.0;
                    self.wheel_target_y = None;
                }
            } else if input.secondary_pressed && pointer_in_hit {
                if let Some(p) = input.pointer_pos {
                    self.drag_origin_y = Some(p.y);
                    self.drag_last_y = p.y;
                    self.drag_active = false;
                    self.drag_button_secondary = true;
                    self.velocity_y = 0.0;
                    self.wheel_target_y = None;
                }
            }

            if let Some(origin_y) = self.drag_origin_y {
                let btn_down = if self.drag_button_secondary {
                    input.secondary_down
                } else {
                    input.primary_down
                };
                if btn_down {
                    if let Some(p) = input.pointer_pos {
                        let threshold = if self.drag_button_secondary {
                            2.0
                        } else {
                            SCROLL_DRAG_THRESHOLD
                        };
                        if !self.drag_active && (p.y - origin_y).abs() >= threshold {
                            self.drag_active = true;
                        }
                        if self.drag_active {
                            let dy = self.drag_last_y - p.y;
                            self.scroll_y = (self.scroll_y + dy).clamp(0.0, max_scroll);
                            if input.dt > 0.0001 {
                                let inst_vel = (dy / input.dt)
                                    .clamp(-SCROLL_MAX_FLICK_VELOCITY, SCROLL_MAX_FLICK_VELOCITY);
                                self.velocity_y = self.velocity_y * 0.5 + inst_vel * 0.5;
                            }
                            self.drag_last_y = p.y;
                        }
                    }
                } else {
                    if self.drag_active {
                        self.suppress_click = true;
                    }
                    self.drag_origin_y = None;
                    self.drag_active = false;
                    if self.velocity_y.abs() < 40.0 {
                        self.velocity_y = 0.0;
                    }
                }
            }
        }

        // 3. Kinetic flick deceleration (`flickDeceleration = 1500 px/s²`, `StopAtBounds`).
        if !self.drag_active && !self.sb_dragging && self.velocity_y.abs() > 1.0 {
            let prev_y = self.scroll_y;
            self.scroll_y = (self.scroll_y + self.velocity_y * input.dt).clamp(0.0, max_scroll);
            let decel = SCROLL_FLICK_DECELERATION * input.dt;
            let hit_bound = (self.scroll_y - prev_y).abs() < 0.001
                && (self.scroll_y <= 0.0 || self.scroll_y >= max_scroll);
            if self.velocity_y.abs() <= decel || hit_bound {
                self.velocity_y = 0.0;
            } else {
                self.velocity_y -= self.velocity_y.signum() * decel;
            }
            needs_repaint = true;
        }

        // 4. Mouse wheel scrolling: instant 90px on sidebar (`sbOp = 0`), smooth 72px glide on main Home (`sbOp = 0.75`).
        let mut wheel_triggered_sb = false;
        if !self.sb_dragging && max_scroll > 0.5 && input.wheel_dy.abs() > 0.0 {
            self.velocity_y = 0.0;
            if cfg.wheel_smooth_decel.is_some() {
                let base = self.wheel_target_y.unwrap_or(self.scroll_y);
                self.wheel_target_y = Some((base + input.wheel_dy).clamp(0.0, max_scroll));
            } else {
                self.scroll_y = (self.scroll_y + input.wheel_dy).clamp(0.0, max_scroll);
                self.wheel_target_y = None;
            }
            if cfg.wheel_activates_scrollbar {
                wheel_triggered_sb = true;
            }
        }

        // 5. Smooth wheel ease-out glide (`VEGridView` main Home).
        let mut wheel_gliding = false;
        if let (Some(decel), Some(target)) = (cfg.wheel_smooth_decel, self.wheel_target_y) {
            let rem = target - self.scroll_y;
            if rem.abs() <= 0.25 {
                self.scroll_y = target;
                self.wheel_target_y = None;
            } else {
                let speed = (2.0 * decel * rem.abs())
                    .sqrt()
                    .clamp(80.0, SCROLL_MAX_FLICK_VELOCITY);
                let step = (speed * input.dt).min(rem.abs());
                self.scroll_y = (self.scroll_y + rem.signum() * step).clamp(0.0, max_scroll);
                wheel_gliding = true;
                needs_repaint = true;
            }
        }

        // 6. Qt `ScrollBar.qml` opacity state machine.
        let wheel_sb_active = cfg.wheel_activates_scrollbar && (wheel_triggered_sb || wheel_gliding);
        let sb_active_now = max_scroll > 0.5
            && (self.drag_active
                || self.velocity_y.abs() > 1.0
                || sb_hovered
                || self.sb_dragging
                || wheel_sb_active);
        if self.update_scrollbar_opacity(sb_active_now, input.now) {
            needs_repaint = true;
        }

        let allow_item_interact = !self.drag_active
            && !self.suppress_click
            && !self.sb_dragging
            && !sb_hovered
            && !other_pane_dragging;

        ScrollFrameOutcome {
            sb_hovered,
            allow_item_interact,
            needs_repaint,
        }
    }

    /// Paints the Qt `ScrollBar.qml` 6px rounded `#a0a0a0` thumb inside `sb_track_rect`.
    fn paint_scrollbar(&self, ui: &egui::Ui, sb_track_rect: Rect, content_h: f32) {
        let viewport_h = sb_track_rect.height();
        let max_scroll = (content_h - viewport_h).max(0.0);
        if max_scroll <= 0.5 || self.sb_opacity <= 0.005 {
            return;
        }
        let (thumb_y_rel, thumb_h) =
            Self::scrollbar_thumb_geometry(viewport_h, content_h, self.scroll_y);
        let thumb_rect = Rect::from_min_size(
            Pos2::new(
                sb_track_rect.max.x - SCROLL_SB_PADDING - SCROLL_SB_HANDLE_WIDTH,
                sb_track_rect.min.y + thumb_y_rel,
            ),
            Vec2::new(SCROLL_SB_HANDLE_WIDTH, thumb_h),
        );
        let alpha = (self.sb_opacity * 255.0).round().clamp(0.0, 255.0) as u8;
        let thumb_color = if self.sb_dragging {
            Color32::from_rgba_unmultiplied(128, 128, 128, alpha)
        } else {
            Color32::from_rgba_unmultiplied(160, 160, 160, alpha)
        };
        ui.painter()
            .rect_filled(thumb_rect, CornerRadius::same(3), thumb_color);
        if self.sb_dragging {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        }
    }
}

/// CapCut `HomePageOpenProjectNewUI.qml` sticky `+ Create project` overlay metrics.
const STICKY_CREATE_BANNER_HEIGHT: f32 = 88.0;
const STICKY_CREATE_SHOW_HEIGHT: f32 = 260.0;
const STICKY_CREATE_FADE_IN_SECS: f64 = 0.300;

/// Visibility and 300ms fade-in state for CapCut's sticky compact `+ Create project` banner (`startProjectHover`).
#[derive(Debug, Default)]
pub struct StickyCreateBannerState {
    pub visible: bool,
    pub opacity: f32,
    fade_start_time: Option<f64>,
}

impl StickyCreateBannerState {
    /// Advances CapCut's `updateStartPrjPanelState()` & `fadeInAnimation` (`duration: 300ms`).
    /// Returns `(visible, opacity, needs_repaint)`.
    pub fn step(&mut self, scroll_y: f32, now: f64) -> (bool, f32, bool) {
        let should_show = (scroll_y + STICKY_CREATE_BANNER_HEIGHT) > STICKY_CREATE_SHOW_HEIGHT;
        let mut needs_repaint = false;
        if should_show && !self.visible {
            self.visible = true;
            self.opacity = 0.0;
            self.fade_start_time = Some(now);
            needs_repaint = true;
        } else if !should_show && self.visible {
            self.visible = false;
            self.opacity = 0.0;
            self.fade_start_time = None;
        }
        if self.visible {
            if let Some(start) = self.fade_start_time {
                let t = ((now - start) / STICKY_CREATE_FADE_IN_SECS).clamp(0.0, 1.0) as f32;
                self.opacity = t;
                if t >= 1.0 {
                    self.fade_start_time = None;
                } else {
                    needs_repaint = true;
                }
            } else {
                self.opacity = 1.0;
            }
        }
        (self.visible, self.opacity, needs_repaint)
    }
}

/// CapCut `CommonCarouselBanner.qml` auto-roll timer (`interval: 5000ms`) & `SwipeView` transition.
const PROMO_BANNER_AUTO_ROLL_SECS: f64 = 5.0;
const PROMO_BANNER_SLIDE_ANIM_SECS: f64 = 0.28;

/// State machine matching CapCut's `CommonCarouselBanner.qml`:
/// - Auto-advances every `5.0s` when the pointer is not hovering over the banner.
/// - Pauses immediately while hovered (showing `btn_banner_left.svg` & `btn_banner_right.svg`).
/// - Restarts the `5.0s` countdown cleanly when the pointer exits or after a manual arrow/dot click.
#[derive(Debug, Default)]
pub struct PromoCarouselState {
    pub prev_slide: usize,
    pub slide_dir: f32,
    anim_start_time: Option<f64>,
    last_roll_time: Option<f64>,
    was_hovered: bool,
}

impl PromoCarouselState {
    /// Triggers a smooth horizontal slide transition to `target` in direction `dir` (`+1.0` next / `-1.0` prev).
    pub fn jump_to(&mut self, current: &mut usize, target: usize, dir: f32, now: f64) {
        if *current != target {
            self.prev_slide = *current;
            *current = target;
            self.slide_dir = dir;
            self.anim_start_time = Some(now);
        }
        self.last_roll_time = Some(now);
    }

    /// Advances auto-roll timer & slide animation. Returns `(eased_progress_0_to_1, next_wakeup_secs)`.
    pub fn step(
        &mut self,
        current: &mut usize,
        slide_count: usize,
        now: f64,
        hovered: bool,
    ) -> (f32, Option<f64>) {
        if slide_count <= 1 {
            return (1.0, None);
        }
        if hovered {
            self.was_hovered = true;
        } else {
            if self.was_hovered || self.last_roll_time.is_none() {
                self.was_hovered = false;
                self.last_roll_time = Some(now);
            } else if let Some(last) = self.last_roll_time {
                if (now - last) >= PROMO_BANNER_AUTO_ROLL_SECS {
                    let next = (*current + 1) % slide_count;
                    self.jump_to(current, next, 1.0, now);
                }
            }
        }

        let eased = if let Some(start) = self.anim_start_time {
            let t = ((now - start) / PROMO_BANNER_SLIDE_ANIM_SECS).clamp(0.0, 1.0) as f32;
            if t >= 1.0 {
                self.anim_start_time = None;
                1.0
            } else {
                // Smooth cubic ease-out matching Qt Quick `SwipeView` transition
                1.0 - (1.0 - t).powi(3)
            }
        } else {
            1.0
        };

        let next_wakeup = if self.anim_start_time.is_some() {
            Some(0.0)
        } else if !hovered {
            let elapsed = self.last_roll_time.map_or(0.0, |t| (now - t).max(0.0));
            Some((PROMO_BANNER_AUTO_ROLL_SECS - elapsed).max(0.05))
        } else {
            None
        };

        (eased, next_wakeup)
    }
}

/// Interactive state for the Home workspace content (sidebar + main Home scroll, Omni Agent, carousel, Projects).
#[derive(Debug, Default)]
pub struct HomeWorkspaceState {
    pub sidebar_scroll: CapCutScrollState,
    pub main_scroll: CapCutScrollState,
    pub sticky_create_banner: StickyCreateBannerState,
    pub promo_carousel: PromoCarouselState,
    pub cloud_space_textures: crate::cloud_space::CloudSpaceTextures,
    pub omni_prompt: String,
    pub suite_offset: usize,
    pub project_search_open: bool,
    pub project_search_query: String,
    pub project_list_mode: bool,
    pub project_view_menu_open: bool,
    pub project_sort_asc: bool,
    pub trash_active: bool,
    pub project_sync_active: bool,
    pub last_status_hint: Option<String>,
}

/// Embedded thumbnail textures for the "AI-powered creative suite" carousel cards
/// and bottom-left sidebar promotional banner carousel.
#[derive(Default)]
pub struct SuiteTextures {
    pub video_generation: Option<egui::TextureHandle>,
    pub video_studio: Option<egui::TextureHandle>,
    pub design_studio: Option<egui::TextureHandle>,
    pub promo_banners: [Option<egui::TextureHandle>; 2],
}

const CREATOR_GITHUB_URL: &str = "https://github.com/doaibu0000000";
const CREATOR_SPONSOR_URL: &str = "https://github.com/sponsors/doaibu0000000";

/// Renders the home workspace: left sidebar card, navigation items, footer widgets,
/// pinned `+ Create project` banner, and scrollable Home content.
#[allow(clippy::too_many_arguments)]
pub fn show_workspace(
    ui: &mut egui::Ui,
    account: &mut AccountSummary,
    active_nav: &mut SidebarNavItem,
    more_tools_expanded: &mut bool,
    spaces_expanded: &mut bool,
    promo_slide: &mut usize,
    home_state: &mut HomeWorkspaceState,
    suite_textures: &SuiteTextures,
    sidebar_icons: &mut SidebarIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    avatar: Option<&egui::TextureHandle>,
) {
    let area = ui.available_rect_before_wrap();
    sidebar_icons.ensure_scale(ui.ctx());
    let card_rect =
        show_sidebar_profile_card(ui, area, account, sidebar_icons, cleartype_text, avatar);
    let footer_top = show_sidebar_footer(
        ui,
        area,
        card_rect,
        promo_slide,
        &mut home_state.promo_carousel,
        suite_textures,
        sidebar_icons,
        cleartype_text,
    );
    let main_dragging = home_state.main_scroll.is_pointer_dragging();
    show_sidebar_nav(
        ui,
        area,
        card_rect,
        footer_top,
        active_nav,
        more_tools_expanded,
        spaces_expanded,
        &mut home_state.sidebar_scroll,
        sidebar_icons,
        cleartype_text,
        main_dragging,
    );
    if *active_nav == SidebarNavItem::PersonalSpace {
        crate::cloud_space::show_cloud_space_page(
            ui,
            area,
            &mut home_state.cloud_space_textures,
            cleartype_text,
        );
    } else {
        show_main_home_content(ui, area, home_state, suite_textures, sidebar_icons, cleartype_text);
    }
}

#[allow(clippy::too_many_arguments)]
fn show_sidebar_nav(
    ui: &mut egui::Ui,
    area: Rect,
    card_rect: Rect,
    footer_top: f32,
    active_nav: &mut SidebarNavItem,
    more_tools_expanded: &mut bool,
    spaces_expanded: &mut bool,
    scroll: &mut CapCutScrollState,
    sidebar_icons: &mut SidebarIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    other_pane_dragging: bool,
) {
    sidebar_icons.ensure_scale(ui.ctx());
    let nav_top = (card_rect.max.y + 24.0).round();
    let nav_bottom = (footer_top - 19.0).max(nav_top + 40.0).round();
    let nav_viewport = Rect::from_min_max(
        Pos2::new(card_rect.min.x, nav_top),
        Pos2::new(card_rect.max.x, nav_bottom),
    );
    let viewport_h = nav_viewport.height();

    let item_h = 32.0;
    let item_gap = 12.0;
    let row_stride = item_h + item_gap; // 44.0 px exact CapCut row slot

    let space_sub_stride = 42.0; // CapCut `HomePageCCTabViewX`: 40px header + 2*42px subitems = 124px
    // Precompute total scrollable content height matching CapCut's `HomePageTabControlX` (612px default).
    let mut content_h = (SidebarNavItem::ALL.len() as f32) * row_stride
        + 12.0 // divider 1 top offset (y = 100)
        + 48.0 // divider 1 -> Video Studio (header center at +31, items at +48)
        + (SidebarNavItem::AI_TOOLS.len() as f32) * row_stride
        + row_stride; // "More tools" row slot (44px)
    if *more_tools_expanded {
        content_h += (SidebarNavItem::MORE_TOOLS.len() as f32) * row_stride;
    }
    content_h += 12.0 // divider 2 top offset
        + 48.0 // divider 2 -> Library (header center at +31, items at +48)
        + (SidebarNavItem::MANAGEMENT.len() as f32) * row_stride
        + 40.0; // "Spaces" row height (40px in CapCut)
    if *spaces_expanded {
        content_h += (SidebarNavItem::SPACES.len() as f32) * space_sub_stride;
    }
    content_h += 16.0; // CapCut bottom breathing room (total = 612px -> thumb = 119.1px)

    let max_scroll = (content_h - viewport_h).max(0.0);
    let sb_track_rect = Rect::from_min_max(
        Pos2::new(nav_viewport.max.x - SCROLL_SB_TRACK_WIDTH, nav_viewport.min.y),
        nav_viewport.max,
    );
    let frame_input =
        CapCutScrollState::read_egui_input(ui, SIDEBAR_SCROLL_CONFIG, nav_viewport, true);
    let outcome = scroll.step_frame(
        SIDEBAR_SCROLL_CONFIG,
        nav_viewport,
        sb_track_rect,
        content_h,
        other_pane_dragging,
        frame_input,
    );
    if outcome.needs_repaint {
        ui.ctx().request_repaint();
    }
    let _ = outcome.sb_hovered;
    let allow_item_interact = outcome.allow_item_interact;

    // 6. Render clipped navigation list inside `nav_viewport`.
    ui.scope_builder(egui::UiBuilder::new().max_rect(nav_viewport), |ui| {
        ui.set_clip_rect(nav_viewport);
        let content_left = nav_viewport.min.x;
        let content_width = nav_viewport.width();
        let mut top = (nav_viewport.min.y - scroll.scroll_y).round();

        for item in SidebarNavItem::ALL {
            let item_rect = Rect::from_min_size(
                Pos2::new(content_left, top),
                Vec2::new(content_width, item_h),
            );
            paint_sidebar_nav_item(
                ui,
                area,
                item_rect,
                nav_viewport,
                allow_item_interact,
                item,
                active_nav,
                sidebar_icons,
                cleartype_text,
            );
            top += row_stride;
        }

        let divider_y = (top + 12.0).round();
        paint_crisp_rect(
            ui.painter(),
            Rect::from_min_size(
                Pos2::new(content_left, divider_y),
                Vec2::new(content_width, 1.0),
            ),
            Color32::from_rgba_unmultiplied(255, 255, 255, 31),
        );

        let header_y = (divider_y + 31.0).round();
        cleartype_text.paint_left_center(
            ui,
            Pos2::new(content_left, header_y),
            "Create with AI",
            11.0,
            Color32::from_rgb(148, 148, 148),
            sample_sidebar_bg_color(area, header_y),
        );

        top = (divider_y + 48.0).round();
        for item in SidebarNavItem::AI_TOOLS {
            let item_rect = Rect::from_min_size(
                Pos2::new(content_left, top),
                Vec2::new(content_width, item_h),
            );
            paint_sidebar_nav_item(
                ui,
                area,
                item_rect,
                nav_viewport,
                allow_item_interact,
                item,
                active_nav,
                sidebar_icons,
                cleartype_text,
            );
            top += row_stride;
        }

        let more_rect = Rect::from_min_size(
            Pos2::new(content_left, top),
            Vec2::new(content_width, item_h),
        );
        paint_expandable_row(
            ui,
            area,
            more_rect,
            nav_viewport,
            allow_item_interact,
            "sidebar_nav_more_tools",
            "More tools",
            more_tools_expanded,
            &sidebar_icons.more_tools_normal,
            &sidebar_icons.arrow_down,
            cleartype_text,
            226,
            12.0,
        );
        top += row_stride;

        if *more_tools_expanded {
            let sub_start_y = top;
            let sub_left = content_left + 32.0;
            let sub_width = content_width - 32.0;
            let sub_count = SidebarNavItem::MORE_TOOLS.len();
            let guide_h = if sub_count > 0 {
                ((sub_count - 1) as f32) * row_stride + item_h
            } else {
                0.0
            };
            let line_x = (content_left + 22.0).round();
            if guide_h > 0.0 {
                paint_crisp_rect(
                    ui.painter(),
                    Rect::from_min_size(Pos2::new(line_x, sub_start_y), Vec2::new(1.0, guide_h)),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 31),
                );
            }
            for item in SidebarNavItem::MORE_TOOLS {
                let sub_rect = Rect::from_min_size(
                    Pos2::new(sub_left, top),
                    Vec2::new(sub_width, item_h),
                );
                paint_sidebar_nav_item(
                    ui,
                    area,
                    sub_rect,
                    nav_viewport,
                    allow_item_interact,
                    item,
                    active_nav,
                    sidebar_icons,
                    cleartype_text,
                );
                top += row_stride;
            }
        }

        let mgmt_divider_y = (top + 12.0).round();
        paint_crisp_rect(
            ui.painter(),
            Rect::from_min_size(
                Pos2::new(content_left, mgmt_divider_y),
                Vec2::new(content_width, 1.0),
            ),
            Color32::from_rgba_unmultiplied(255, 255, 255, 31),
        );

        let mgmt_header_y = (mgmt_divider_y + 31.0).round();
        cleartype_text.paint_left_center(
            ui,
            Pos2::new(content_left, mgmt_header_y),
            "Management",
            11.0,
            Color32::from_rgb(148, 148, 148),
            sample_sidebar_bg_color(area, mgmt_header_y),
        );

        top = (mgmt_divider_y + 48.0).round();
        for item in SidebarNavItem::MANAGEMENT {
            let item_rect = Rect::from_min_size(
                Pos2::new(content_left, top),
                Vec2::new(content_width, item_h),
            );
            paint_sidebar_nav_item(
                ui,
                area,
                item_rect,
                nav_viewport,
                allow_item_interact,
                item,
                active_nav,
                sidebar_icons,
                cleartype_text,
            );
            top += row_stride;
        }

        let spaces_rect = Rect::from_min_size(
            Pos2::new(content_left, top),
            Vec2::new(content_width, 40.0),
        );
        paint_expandable_row(
            ui,
            area,
            spaces_rect,
            nav_viewport,
            allow_item_interact,
            "sidebar_nav_spaces",
            "Spaces",
            spaces_expanded,
            &sidebar_icons.spaces,
            &sidebar_icons.arrow_down,
            cleartype_text,
            255,
            11.0,
        );
        top += 40.0;

        if *spaces_expanded {
            // CapCut `HomePageCCTabViewX`: no vertical guide line, full-width 40px rows,
            // blue 14×14 rounded square (`#5b8fff`, r=2) with white "M" at x+16, text at x+42.
            for item in SidebarNavItem::SPACES {
                let sub_rect = Rect::from_min_size(
                    Pos2::new(content_left, top),
                    Vec2::new(content_width, 40.0),
                );
                paint_sidebar_nav_item(
                    ui,
                    area,
                    sub_rect,
                    nav_viewport,
                    allow_item_interact,
                    item,
                    active_nav,
                    sidebar_icons,
                    cleartype_text,
                );
                top += space_sub_stride;
            }
        }
    });

    scroll.suppress_click = false;

    // 7. CapCut `ScrollBar_QMLTYPE_1` handle (`z: 0`, 6px pill, r=3, `#a0a0a0`, active opacity `0.75`).
    scroll.paint_scrollbar(ui, sb_track_rect, content_h);

    // 8. CapCut `HomePageTabControlX` top & bottom 16px `#121212` vertical fade masks (`z: 2`):
    // painted OVER both the scrolled nav items AND the scrollbar handle (matching CapCut's live
    // QQuickRectangle nodes `0x26ec15737f0` & `0x26ec1573bb0`: `#121212` <-> `#00121212`).
    // Hidden when `scroll_y == 0`; both visible whenever `scroll_y > 0`.
    if max_scroll > 0.5 && scroll.scroll_y > 0.5 {
        let fade_solid = Color32::from_rgb(18, 18, 18); // exact CapCut REA `#121212`
        let fade_clear = Color32::from_rgba_unmultiplied(18, 18, 18, 0); // exact CapCut REA `#00121212`
        let top_fade_rect = Rect::from_min_max(
            nav_viewport.min,
            Pos2::new(
                nav_viewport.max.x,
                (nav_viewport.min.y + SIDEBAR_FADE_MASK_HEIGHT).min(nav_viewport.max.y),
            ),
        );
        paint_vertical_fade(ui.painter(), top_fade_rect, fade_solid, fade_clear);

        let bot_fade_rect = Rect::from_min_max(
            Pos2::new(
                nav_viewport.min.x,
                (nav_viewport.max.y - SIDEBAR_FADE_MASK_HEIGHT).max(nav_viewport.min.y),
            ),
            nav_viewport.max,
        );
        paint_vertical_fade(ui.painter(), bot_fade_rect, fade_clear, fade_solid);
    }
}

/// Samples the top-teal-to-charcoal window background color at a given Y coordinate.
fn sample_sidebar_bg_color(area: Rect, y: f32) -> Color32 {
    let win_top = area.min.y - LayoutMetrics::HEADER_HEIGHT;
    let win_h = (area.max.y - win_top).max(1.0);
    let fade_top = area.min.y - 1.0;
    let fade_bot = (win_top + win_h * 0.59).max(fade_top + 1.0);
    let t = ((y - fade_top) / (fade_bot - fade_top)).clamp(0.0, 1.0);
    let top_col = rgb(Palette::BG_WINDOW);
    let bot_col = Color32::from_rgb(9, 9, 9);
    let lerp = |a: u8, b: u8| -> u8 { (a as f32 + (b as f32 - a as f32) * t).round() as u8 };
    Color32::from_rgb(
        lerp(top_col.r(), bot_col.r()),
        lerp(top_col.g(), bot_col.g()),
        lerp(top_col.b(), bot_col.b()),
    )
}

/// Paints a pixel-exact unfeathered axis-aligned rectangle (for razor-sharp 1px hairlines).
fn paint_crisp_rect(painter: &egui::Painter, rect: Rect, color: Color32) {
    let mut mesh = egui::Mesh::default();
    let idx = mesh.vertices.len() as u32;
    mesh.colored_vertex(rect.left_top(), color);
    mesh.colored_vertex(rect.right_top(), color);
    mesh.colored_vertex(rect.right_bottom(), color);
    mesh.colored_vertex(rect.left_bottom(), color);
    mesh.add_triangle(idx, idx + 1, idx + 2);
    mesh.add_triangle(idx, idx + 2, idx + 3);
    painter.add(egui::Shape::mesh(mesh));
}

fn paint_vertical_fade(painter: &egui::Painter, rect: Rect, top_col: Color32, bot_col: Color32) {
    let mut mesh = egui::Mesh::default();
    let idx = mesh.vertices.len() as u32;
    mesh.colored_vertex(rect.left_top(), top_col);
    mesh.colored_vertex(rect.right_top(), top_col);
    mesh.colored_vertex(rect.right_bottom(), bot_col);
    mesh.colored_vertex(rect.left_bottom(), bot_col);
    mesh.add_triangle(idx, idx + 1, idx + 2);
    mesh.add_triangle(idx, idx + 2, idx + 3);
    painter.add(egui::Shape::mesh(mesh));
}

fn blend_white_alpha(bg: Color32, alpha: u8) -> Color32 {
    let a = alpha as f32 / 255.0;
    let mix = |c: u8| (c as f32 * (1.0 - a) + 255.0 * a).round() as u8;
    Color32::from_rgb(mix(bg.r()), mix(bg.g()), mix(bg.b()))
}

#[allow(clippy::too_many_arguments)]
fn paint_expandable_row(
    ui: &mut egui::Ui,
    area: Rect,
    row_rect: Rect,
    clip_rect: Rect,
    allow_interact: bool,
    id_salt: &str,
    label: &str,
    expanded: &mut bool,
    icon_tex: &egui::TextureHandle,
    arrow_down_tex: &egui::TextureHandle,
    cleartype_text: &mut ClearTypeTextCache,
    normal_alpha: u8,
    font_size: f32,
) {
    let hit_rect = row_rect.intersect(clip_rect);
    let (hovered, clicked) = if allow_interact && hit_rect.is_positive() {
        let resp = ui.interact(hit_rect, egui::Id::NULL.with(id_salt), Sense::click());
        (resp.hovered(), resp.clicked())
    } else {
        (false, false)
    };
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(
            row_rect,
            CornerRadius::same(6),
            Color32::from_rgba_unmultiplied(255, 255, 255, 15),
        );
    }
    let icon_rect = Rect::from_min_size(
        Pos2::new((row_rect.min.x + 8.0).round(), (row_rect.center().y - 8.0).round()),
        Vec2::splat(16.0),
    );
    let icon_tint = if hovered {
        Color32::WHITE
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, normal_alpha)
    };
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    ui.painter().image(icon_tex.id(), icon_rect, uv, icon_tint);

    let text_fg = if hovered {
        Color32::from_rgb(224, 224, 224)
    } else {
        Color32::from_rgb(204, 204, 204)
    };
    let base_bg = sample_sidebar_bg_color(area, row_rect.center().y);
    let text_bg = if hovered {
        blend_white_alpha(base_bg, 15)
    } else {
        base_bg
    };
    cleartype_text.paint_left_center(
        ui,
        Pos2::new((row_rect.min.x + 34.0).round(), row_rect.center().y.round()),
        label,
        font_size,
        text_fg,
        text_bg,
    );
    if clicked {
        *expanded = !*expanded;
    }

    // Exact CapCut `:/HomeScene/resources/new_ui/arrow_down.svg` (12×12 rounded triangle,
    // `fill-opacity="0.2"` -> alpha 51; vertically mirrored when expanded).
    let caret_rect = Rect::from_min_size(
        Pos2::new(
            (row_rect.max.x - 22.0).round(),
            (row_rect.center().y - 6.0).round(),
        ),
        Vec2::splat(12.0),
    );
    let caret_uv = if *expanded {
        Rect::from_min_max(Pos2::new(0.0, 1.0), Pos2::new(1.0, 0.0))
    } else {
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))
    };
    ui.painter().image(
        arrow_down_tex.id(),
        caret_rect,
        caret_uv,
        Color32::from_rgba_unmultiplied(255, 255, 255, 51),
    );
}

/// Renders the pinned bottom sidebar footer ("Gabung Komunitas" button + CapCut REA auto-rolling
/// `CommonCarouselBanner` with pause-on-hover, `<`/`>` frosted hover buttons, and `#00C1CD` dots).
/// Returns the top Y coordinate of the footer block so the scrollable nav stays above it.
#[allow(clippy::too_many_arguments)]
fn show_sidebar_footer(
    ui: &mut egui::Ui,
    area: Rect,
    card_rect: Rect,
    promo_slide: &mut usize,
    promo_carousel: &mut PromoCarouselState,
    suite_textures: &SuiteTextures,
    sidebar_icons: &SidebarIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) -> f32 {
    let invite_h = 40.0;
    let footer_gap = 8.0;
    let banner_h = 80.0;
    let bottom_pad = 20.0;
    let footer_top = (area.max.y - bottom_pad - banner_h - footer_gap - invite_h).round();

    // 1. "Gabung Komunitas" bordered card matching CapCut REA `icon_fission_tab.svg` (18×18 @ +14,+11),
    // DirectWrite `#fafafa` 12px Medium text at +40, and 1px `#171717` border (radius 4).
    let invite_rect = Rect::from_min_size(
        Pos2::new(card_rect.min.x, footer_top),
        Vec2::new(card_rect.width(), invite_h),
    );
    let invite_resp = ui.interact(
        invite_rect,
        egui::Id::NULL.with("sidebar_invite_friends"),
        Sense::click(),
    );
    let invite_bg = if invite_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        Color32::from_rgb(16, 26, 28)
    } else {
        Color32::from_rgb(9, 9, 9)
    };
    ui.painter().rect(
        invite_rect,
        CornerRadius::same(4),
        invite_bg,
        Stroke::new(1.0, Color32::from_rgb(23, 23, 23)),
        egui::StrokeKind::Inside,
    );
    let icon_rect = Rect::from_min_size(
        Pos2::new(
            (invite_rect.min.x + 14.0).round(),
            (invite_rect.min.y + 11.0).round(),
        ),
        Vec2::splat(18.0),
    );
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    ui.painter().image(
        sidebar_icons.invite_friends.id(),
        icon_rect,
        uv,
        Color32::from_rgba_unmultiplied(255, 255, 255, 230), // exact CapCut fill-opacity=0.9
    );
    cleartype_text.paint_left_center(
        ui,
        Pos2::new(
            (invite_rect.min.x + 40.0).round(),
            invite_rect.center().y.round(),
        ),
        "Gabung Komunitas",
        12.0,
        Color32::from_rgb(250, 250, 250), // exact CapCut REA `#fafafa`
        invite_bg,
    );
    if invite_resp.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(CREATOR_GITHUB_URL));
    }

    // 2. Exact CapCut REA `CommonCarouselBanner.qml` (`180×80`, `r=8`, `5000ms` auto-roll,
    //    pause-on-hover + `btn_banner_left.svg`/`btn_banner_right.svg` hover arrows + `#00C1CD` dots).
    let banner_rect = Rect::from_min_size(
        Pos2::new(card_rect.min.x, (invite_rect.max.y + footer_gap).round()),
        Vec2::new(card_rect.width(), banner_h),
    );
    let slide_count = 2usize;
    *promo_slide %= slide_count;

    let now = ui.input(|i| i.time);
    let pointer_in_banner = ui
        .input(|i| i.pointer.hover_pos().or_else(|| i.pointer.interact_pos()))
        .is_some_and(|p| banner_rect.contains(p));

    let (anim_eased, next_wakeup) =
        promo_carousel.step(promo_slide, slide_count, now, pointer_in_banner);
    if let Some(delay) = next_wakeup {
        if delay <= 0.0 {
            ui.ctx().request_repaint();
        } else {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(delay));
        }
    }

    // Paint sliding/static bespoke copyright-free banner cards clipped to `banner_rect` (`r = 8`).
    let clipped = ui.painter().with_clip_rect(banner_rect);
    let cur_slide = *promo_slide;
    if anim_eased < 0.999 && promo_carousel.prev_slide != cur_slide {
        let dir = promo_carousel.slide_dir;
        let w = banner_rect.width();
        let out_rect = banner_rect.translate(Vec2::new(-dir * anim_eased * w, 0.0));
        let in_rect = banner_rect.translate(Vec2::new(dir * (1.0 - anim_eased) * w, 0.0));
        paint_promo_banner_slide(&clipped, out_rect, promo_carousel.prev_slide, suite_textures);
        paint_promo_banner_slide(&clipped, in_rect, cur_slide, suite_textures);
    } else {
        paint_promo_banner_slide(&clipped, banner_rect, cur_slide, suite_textures);
    }
    // Crisp `r = 8` corner cutouts in sidebar background `#090909` so sliding seams stay rounded.
    paint_rounded_corner_cutouts(
        ui.painter(),
        banner_rect,
        8.0,
        sample_sidebar_bg_color(area, banner_rect.center().y),
    );

    // Interactive hover arrows (`14×24`, `leftMargin/rightMargin: 4`, `opacity: 0.9` while hovered).
    let left_btn_rect = Rect::from_min_size(
        Pos2::new(
            (banner_rect.min.x + 4.0).round(),
            (banner_rect.center().y - 12.0).round(),
        ),
        Vec2::new(14.0, 24.0),
    );
    let right_btn_rect = Rect::from_min_size(
        Pos2::new(
            (banner_rect.max.x - 4.0 - 14.0).round(),
            (banner_rect.center().y - 12.0).round(),
        ),
        Vec2::new(14.0, 24.0),
    );

    let mut sub_clicked = false;
    if pointer_in_banner {
        let left_resp = ui.interact(
            left_btn_rect,
            egui::Id::NULL.with("sidebar_promo_prev"),
            Sense::click(),
        );
        let right_resp = ui.interact(
            right_btn_rect,
            egui::Id::NULL.with("sidebar_promo_next"),
            Sense::click(),
        );
        let left_tint = if left_resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 230) // exact CapCut `opacity: 0.9`
        };
        let right_tint = if right_resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 230)
        };
        ui.painter()
            .image(sidebar_icons.banner_left.id(), left_btn_rect, uv, left_tint);
        ui.painter()
            .image(sidebar_icons.banner_right.id(), right_btn_rect, uv, right_tint);

        if left_resp.clicked() {
            let target = if *promo_slide == 0 {
                slide_count - 1
            } else {
                *promo_slide - 1
            };
            promo_carousel.jump_to(promo_slide, target, -1.0, now);
            ui.ctx().request_repaint();
            sub_clicked = true;
        } else if right_resp.clicked() {
            let target = (*promo_slide + 1) % slide_count;
            promo_carousel.jump_to(promo_slide, target, 1.0, now);
            ui.ctx().request_repaint();
            sub_clicked = true;
        }
    }

    // Exact CapCut `PageIndicator` (`4×4` circles, `spacing: 4`, `bottomMargin: 5`, active `#00C1CD`).
    let dot_y = (banner_rect.max.y - 7.0).round();
    for i in 0..slide_count {
        let dx = if i == 0 { -4.0 } else { 4.0 };
        let dot_center = Pos2::new((banner_rect.center().x + dx).round(), dot_y);
        let dot_hit = Rect::from_center_size(dot_center, Vec2::splat(8.0));
        let dot_resp = ui.interact(
            dot_hit,
            egui::Id::NULL.with(("sidebar_promo_dot", i)),
            Sense::click(),
        );
        let dot_color = if *promo_slide == i {
            Color32::from_rgb(0x00, 0xC1, 0xCD) // exact CapCut `activeIndicatorColor: "#00C1CD"`
        } else {
            Color32::from_rgba_unmultiplied(250, 250, 250, 72)
        };
        ui.painter().circle_filled(dot_center, 2.0, dot_color);
        if dot_resp.clicked() {
            let dir = if i > *promo_slide { 1.0 } else { -1.0 };
            promo_carousel.jump_to(promo_slide, i, dir, now);
            ui.ctx().request_repaint();
            sub_clicked = true;
        }
    }

    // Clicking the main banner body (outside arrows/dots) opens the next slide cleanly.
    let banner_resp = ui.interact(
        banner_rect,
        egui::Id::NULL.with("sidebar_promo_banner"),
        Sense::click(),
    );
    if pointer_in_banner || banner_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if banner_resp.clicked() && !sub_clicked {
        let target = (*promo_slide + 1) % slide_count;
        promo_carousel.jump_to(promo_slide, target, 1.0, now);
        ui.ctx().request_repaint();
    }

    footer_top
}

fn paint_promo_banner_slide(
    painter: &egui::Painter,
    rect: Rect,
    slide_idx: usize,
    suite_textures: &SuiteTextures,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    if let Some(tex) = suite_textures.promo_banners.get(slide_idx).and_then(|t| t.as_ref()) {
        painter.image(tex.id(), rect, uv, Color32::WHITE);
    } else if slide_idx == 0 {
        paint_rounded_gradient_card(
            painter,
            rect,
            0.0,
            Color32::from_rgb(11, 130, 242),
            Color32::from_rgb(99, 230, 255),
            Color32::from_rgb(8, 114, 224),
            Color32::from_rgb(76, 214, 248),
        );
    } else {
        paint_rounded_gradient_card(
            painter,
            rect,
            0.0,
            Color32::from_rgb(0, 138, 212),
            Color32::from_rgb(0, 184, 226),
            Color32::from_rgb(0, 122, 194),
            Color32::from_rgb(0, 168, 214),
        );
    }

    // Crisp CapCut `CommonCarouselBanner.qml` bottom-left typography (`leftMargin: 9, bottomMargin: 10`)
    let (title, subtitle, title_col, sub_col) = if slide_idx == 0 {
        (
            "Alur Audio",
            "Studio AI. More voices",
            Color32::from_rgb(220, 248, 255),
            Color32::from_rgb(226, 244, 255),
        )
    } else {
        (
            "AlurStudio",
            "Smart edit flow",
            Color32::from_rgb(44, 248, 255),
            Color32::from_rgb(138, 244, 255),
        )
    };
    let text_x = (rect.min.x + 9.0).round();
    let title_y = (rect.max.y - 31.0).round();
    let sub_y = (rect.max.y - 17.5).round();
    let shadow = Color32::from_rgba_unmultiplied(0, 38, 76, 85);

    painter.text(
        Pos2::new(text_x, title_y + 1.0),
        Align2::LEFT_CENTER,
        title,
        FontId::new(14.5, FontFamily::Name(HERO_FONT_FAMILY.into())),
        shadow,
    );
    painter.text(
        Pos2::new(text_x, title_y),
        Align2::LEFT_CENTER,
        title,
        FontId::new(14.5, FontFamily::Name(HERO_FONT_FAMILY.into())),
        title_col,
    );
    painter.text(
        Pos2::new(text_x, sub_y),
        Align2::LEFT_CENTER,
        subtitle,
        FontId::new(9.5, FontFamily::Name(BODY_FONT_FAMILY.into())),
        sub_col,
    );
}

/// Paints 4 crisp anti-aliased corner cutout wedges outside `radius` so clipped images and
/// sliding carousel frames retain smooth rounded corners matching CapCut's `EMRoundedImage`.
fn paint_rounded_corner_cutouts(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    outer_bg: Color32,
) {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let steps = 8usize;
    let corners = [
        (
            Pos2::new(rect.min.x, rect.min.y),
            Pos2::new(rect.min.x + r, rect.min.y + r),
            std::f32::consts::PI,
            std::f32::consts::PI * 1.5,
        ),
        (
            Pos2::new(rect.max.x, rect.min.y),
            Pos2::new(rect.max.x - r, rect.min.y + r),
            std::f32::consts::PI * 1.5,
            std::f32::consts::TAU,
        ),
        (
            Pos2::new(rect.max.x, rect.max.y),
            Pos2::new(rect.max.x - r, rect.max.y - r),
            0.0,
            std::f32::consts::FRAC_PI_2,
        ),
        (
            Pos2::new(rect.min.x, rect.max.y),
            Pos2::new(rect.min.x + r, rect.max.y - r),
            std::f32::consts::FRAC_PI_2,
            std::f32::consts::PI,
        ),
    ];
    let mut mesh = egui::Mesh::default();
    for (outer, center, a0, a1) in corners {
        let base = mesh.vertices.len() as u32;
        mesh.colored_vertex(outer, outer_bg);
        for s in 0..=steps {
            let a = a0 + (a1 - a0) * (s as f32 / steps as f32);
            let p = Pos2::new(center.x + r * a.cos(), center.y + r * a.sin());
            mesh.colored_vertex(p, outer_bg);
        }
        for s in 0..steps as u32 {
            mesh.add_triangle(base, base + 1 + s, base + 2 + s);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn paint_rounded_gradient_card(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    tl: Color32,
    tr: Color32,
    bl: Color32,
    br: Color32,
) {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let corner_centers = [
        (Pos2::new(rect.max.x - r, rect.max.y - r), 0.0_f32, std::f32::consts::FRAC_PI_2),
        (Pos2::new(rect.min.x + r, rect.max.y - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (Pos2::new(rect.min.x + r, rect.min.y + r), std::f32::consts::PI, std::f32::consts::PI * 1.5),
        (Pos2::new(rect.max.x - r, rect.min.y + r), std::f32::consts::PI * 1.5, std::f32::consts::TAU),
    ];
    let steps = 6;
    let mut ring = Vec::with_capacity(4 * (steps + 1));
    for (c, a0, a1) in corner_centers {
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let a = a0 + (a1 - a0) * t;
            ring.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
        }
    }

    let sample = |p: Pos2| -> Color32 {
        let tx = ((p.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0);
        let ty = ((p.y - rect.min.y) / rect.height().max(1.0)).clamp(0.0, 1.0);
        let lerp_u8 = |a: u8, b: u8, t: f32| -> f32 { a as f32 + (b as f32 - a as f32) * t };
        let top_r = lerp_u8(tl.r(), tr.r(), tx);
        let top_g = lerp_u8(tl.g(), tr.g(), tx);
        let top_b = lerp_u8(tl.b(), tr.b(), tx);
        let bot_r = lerp_u8(bl.r(), br.r(), tx);
        let bot_g = lerp_u8(bl.g(), br.g(), tx);
        let bot_b = lerp_u8(bl.b(), br.b(), tx);
        Color32::from_rgb(
            (top_r + (bot_r - top_r) * ty).round() as u8,
            (top_g + (bot_g - top_g) * ty).round() as u8,
            (top_b + (bot_b - top_b) * ty).round() as u8,
        )
    };

    let mut mesh = egui::Mesh::default();
    let center = rect.center();
    mesh.colored_vertex(center, sample(center));
    for &p in &ring {
        mesh.colored_vertex(p, sample(p));
    }
    let n = ring.len() as u32;
    for i in 0..n {
        let next = (i + 1) % n;
        mesh.add_triangle(0, 1 + i, 1 + next);
    }
    painter.add(egui::Shape::mesh(mesh));
}

#[allow(clippy::too_many_arguments)]
fn paint_sidebar_nav_item(
    ui: &mut egui::Ui,
    area: Rect,
    item_rect: Rect,
    clip_rect: Rect,
    allow_interact: bool,
    item: SidebarNavItem,
    active_nav: &mut SidebarNavItem,
    sidebar_icons: &SidebarIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let hit_rect = item_rect.intersect(clip_rect);
    let (hovered, clicked) = if allow_interact && hit_rect.is_positive() {
        let resp = ui.interact(
            hit_rect,
            egui::Id::NULL.with(("sidebar_nav", item.label())),
            Sense::click(),
        );
        (resp.hovered(), resp.clicked())
    } else {
        (false, false)
    };
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let is_active = *active_nav == item;
    if is_active || hovered {
        // Exact CapCut `selectedColor` & `hoverColor`: `#0fffffff` (`radius: 4` for My Space, `6` for nav).
        let pill_radius = if item == SidebarNavItem::PersonalSpace {
            4
        } else {
            6
        };
        ui.painter().rect_filled(
            item_rect,
            CornerRadius::same(pill_radius),
            Color32::from_rgba_unmultiplied(255, 255, 255, 15),
        );
    }

    let text_fg = if is_active || hovered {
        Color32::from_rgb(224, 224, 224) // `#e0e0e0`
    } else {
        Color32::from_rgb(204, 204, 204) // `#cccccc`
    };
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

    let text_left = match item {
        SidebarNavItem::PersonalSpace => {
            // Exact CapCut REA `My Space`: `rect(14x14 @16,13): col=#5b8fff r=2` + white "M"
            let badge_rect = Rect::from_min_size(
                Pos2::new((item_rect.min.x + 16.0).round(), (item_rect.center().y - 7.0).round()),
                Vec2::splat(14.0),
            );
            let badge_bg = Color32::from_rgb(91, 143, 255); // exact CapCut REA `#5b8fff`
            ui.painter()
                .rect_filled(badge_rect, CornerRadius::same(2), badge_bg);
            cleartype_text.paint_center(
                ui,
                badge_rect.center(),
                "M",
                10.0,
                Color32::WHITE,
                badge_bg,
            );
            (item_rect.min.x + 42.0).round()
        }
        _ => {
            let icon_rect = Rect::from_min_size(
                Pos2::new((item_rect.min.x + 8.0).round(), (item_rect.center().y - 8.0).round()),
                Vec2::splat(16.0),
            );
            // Exact CapCut live framebuffer brightness:
            // - `<g opacity="0.7">` SVGs (`Home`, `Templates`, `Video Studio`, `Design Studio`, `Library`) -> 226
            // - `<g opacity="0.6">` SVGs (`Create with AI`, `Marketing tools`) -> 214 (hover 0.8 -> 236)
            // - `*_clicked.svg` / `*_hover.svg` -> 255 (Library hover SVG retains 0.7 -> 226)
            let (tex, alpha) = match item {
                SidebarNavItem::Home => (
                    if is_active {
                        &sidebar_icons.home_selected
                    } else {
                        &sidebar_icons.home_normal
                    },
                    if is_active || hovered { 255 } else { 226 },
                ),
                SidebarNavItem::Templates => (
                    if is_active {
                        &sidebar_icons.templates_selected
                    } else {
                        &sidebar_icons.templates_normal
                    },
                    if is_active || hovered { 255 } else { 226 },
                ),
                SidebarNavItem::VideoStudio => (
                    if is_active {
                        &sidebar_icons.video_studio_selected
                    } else {
                        &sidebar_icons.video_studio_normal
                    },
                    if is_active || hovered { 255 } else { 226 },
                ),
                SidebarNavItem::DesignStudio => (
                    if is_active {
                        &sidebar_icons.design_studio_selected
                    } else {
                        &sidebar_icons.design_studio_normal
                    },
                    if is_active || hovered { 255 } else { 226 },
                ),
                SidebarNavItem::CreateWithAi => (
                    &sidebar_icons.create_with_ai,
                    if is_active {
                        255
                    } else if hovered {
                        236
                    } else {
                        214
                    },
                ),
                SidebarNavItem::MarketingTools => (
                    &sidebar_icons.marketing_tools,
                    if is_active {
                        255
                    } else if hovered {
                        236
                    } else {
                        214
                    },
                ),
                SidebarNavItem::Library => (
                    if is_active {
                        &sidebar_icons.library_selected
                    } else {
                        &sidebar_icons.library_normal
                    },
                    if is_active { 255 } else { 226 },
                ),
                SidebarNavItem::PersonalSpace => unreachable!(),
            };
            let tint = Color32::from_rgba_unmultiplied(255, 255, 255, alpha);
            ui.painter().image(tex.id(), icon_rect, uv, tint);
            (item_rect.min.x + 34.0).round()
        }
    };

    let base_bg = sample_sidebar_bg_color(area, item_rect.center().y);
    let text_bg = if is_active || hovered {
        blend_white_alpha(base_bg, 15)
    } else {
        base_bg
    };
    cleartype_text.paint_left_center(
        ui,
        Pos2::new(text_left, item_rect.center().y.round()),
        item.label(),
        12.0,
        text_fg,
        text_bg,
    );

    if clicked {
        *active_nav = item;
    }
}

#[allow(clippy::too_many_arguments)]
fn show_sidebar_profile_card(
    ui: &mut egui::Ui,
    area: Rect,
    account: &mut AccountSummary,
    sidebar_icons: &SidebarIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    avatar: Option<&egui::TextureHandle>,
) -> Rect {
    let left = (area.min.x + LayoutMetrics::SIDEBAR_CARD_LEFT_PADDING).round();
    // Exact CapCut `absY = 44` (`HEADER_HEIGHT = 42` + 2px top breathing offset).
    let top = (area.min.y + 2.0).round();
    let card_rect = Rect::from_min_size(
        Pos2::new(left, top),
        Vec2::new(
            LayoutMetrics::SIDEBAR_CARD_WIDTH,
            LayoutMetrics::SIDEBAR_CARD_HEIGHT,
        ),
    );

    let header_height = 48.0; // Exact CapCut REA: card absY=44, body absY=92 (48px header + 92px body)
    let header_rect = Rect::from_min_max(
        card_rect.min,
        Pos2::new(card_rect.max.x, card_rect.min.y + header_height),
    );
    let body_rect = Rect::from_min_max(
        Pos2::new(card_rect.min.x, header_rect.max.y),
        card_rect.max,
    );

    let header_bg = rgb(Palette::CARD_HEADER_BG);
    let body_bg = rgb(Palette::CARD_BODY_BG);
    let painter = ui.painter();
    painter.rect_filled(
        header_rect,
        CornerRadius {
            nw: 8,
            ne: 8,
            sw: 0,
            se: 0,
        },
        header_bg,
    );
    painter.rect_filled(
        body_rect,
        CornerRadius {
            nw: 0,
            ne: 0,
            sw: 8,
            se: 8,
        },
        body_bg,
    );

    // Upper section: 32×32 circular avatar, display name + subtitle, and 24×24 switch circle.
    let avatar_radius = 16.0;
    let avatar_center = Pos2::new(
        (header_rect.min.x + 10.0 + avatar_radius).round(),
        header_rect.center().y.round(),
    );
    if let Some(tex) = avatar {
        let avatar_rect = Rect::from_center_size(avatar_center, Vec2::splat(avatar_radius * 2.0));
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(tex.id(), avatar_rect, uv, Color32::WHITE);
    } else {
        icons::draw_fallback_avatar(painter, avatar_center, avatar_radius);
    }

    // Exact CapCut REA specs for profile header rendered via DirectWrite NATURAL_SYMMETRIC:
    // - Name: `#e0e0e0`, 11px Medium (`weight: 500`), `x = card_left + 50`
    // - Subtitle: `#949494`, 10.5px Regular (`weight: 400`, fits cleanly in 92px before switch btn)
    let text_left = (card_rect.min.x + 50.0).round();
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(text_left, (header_rect.min.y + 15.5).round()),
        &account.display_name,
        11.0,
        CtWeight::Medium,
        Color32::from_rgb(224, 224, 224),
        header_bg,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(text_left, (header_rect.min.y + 32.5).round()),
        &account.user_id,
        10.3,
        CtWeight::Regular,
        Color32::from_rgb(148, 148, 148),
        header_bg,
    );

    let switch_radius = 12.0;
    let switch_center = Pos2::new(
        (header_rect.max.x - 10.0 - switch_radius).round(),
        header_rect.center().y.round(),
    );
    let switch_rect = Rect::from_center_size(switch_center, Vec2::splat(switch_radius * 2.0));
    let switch_resp = ui.interact(
        switch_rect,
        egui::Id::NULL.with("sidebar_switch_account_btn"),
        Sense::click(),
    );
    if switch_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let switch_fill = if switch_resp.hovered() {
        Color32::from_rgb(74, 76, 80)
    } else {
        rgb(Palette::CARD_SWITCH_BG)
    };
    ui.painter()
        .circle_filled(switch_center, switch_radius, switch_fill);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    ui.painter().image(
        sidebar_icons.switch_edition.id(),
        switch_rect,
        uv,
        Color32::from_rgb(224, 226, 228),
    );
    if switch_resp.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(CREATOR_GITHUB_URL));
    }

    // Lower section: CapCut REA `ultra.svg` (clean symmetrical holographic Ultra diamond, no
    // checkmark, 18×18 @ body_y+6 so ink is 14.5×11.2px aligned to content_left), crisp white
    // `#FFFFFF` tier label (12px CapCut Medium/SemiBold), 2-line description (10px CapCut Regular
    // `#949494`, line-height 12px), and 24px action buttons (r=6).
    let pad_x = 10.0;
    let content_left = (body_rect.min.x + pad_x).round();
    let diamond_rect = Rect::from_min_size(
        Pos2::new(content_left - 1.0, (body_rect.min.y + 6.0).round()),
        Vec2::splat(18.0),
    );
    ui.painter()
        .image(sidebar_icons.pro_diamond.id(), diamond_rect, uv, Color32::WHITE);

    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((content_left + 19.0).round(), (body_rect.min.y + 15.0).round()),
        &account.plan_label,
        12.0,
        CtWeight::Medium,
        Color32::WHITE,
        body_bg,
    );

    cleartype_text.paint_wrapped_top_left(
        ui,
        Pos2::new(content_left, (body_rect.min.y + 25.0).round()),
        body_rect.width() - pad_x * 2.0,
        12.0,
        &account.status_message,
        10.0,
        CtWeight::Regular,
        Color32::from_rgb(148, 148, 148),
        body_bg,
    );

    let btn_row_rect = Rect::from_min_max(
        Pos2::new(content_left, (body_rect.max.y - 10.0 - 24.0).round()),
        Pos2::new(
            (body_rect.max.x - pad_x).round(),
            (body_rect.max.y - 10.0).round(),
        ),
    );
    let btn_gap = 6.0;
    let half_w = ((btn_row_rect.width() - btn_gap) * 0.5).floor();
    let follow_rect = Rect::from_min_max(
        btn_row_rect.min,
        Pos2::new(btn_row_rect.min.x + half_w, btn_row_rect.max.y),
    );
    let sponsor_rect = Rect::from_min_max(
        Pos2::new(follow_rect.max.x + btn_gap, btn_row_rect.min.y),
        btn_row_rect.max,
    );

    let btn_text_color = Color32::from_rgb(224, 224, 224); // exact CapCut `#e0e0e0`
    let (follow_resp, follow_bg) =
        paint_sidebar_action_button(ui, follow_rect, "sidebar_follow_btn");
    cleartype_text.paint_center_w(
        ui,
        follow_rect.center(),
        account.follow_label(),
        11.0,
        CtWeight::Medium,
        btn_text_color,
        follow_bg,
    );
    if follow_resp.clicked() {
        account.toggle_follow();
    }

    let (sponsor_resp, sponsor_bg) =
        paint_sidebar_action_button(ui, sponsor_rect, "sidebar_sponsor_btn");
    let sponsor_text_w = cleartype_text.measure_width(
        ui,
        &account.sponsor_label,
        11.0,
        CtWeight::Medium,
        btn_text_color,
        sponsor_bg,
    );
    let heart_w = 10.0;
    let icon_gap = 5.0;
    let content_w = heart_w + icon_gap + sponsor_text_w;
    let start_x = (sponsor_rect.center().x - content_w * 0.5).round();
    let heart_center = Pos2::new(start_x + heart_w * 0.5, sponsor_rect.center().y.round());
    icons::draw_heart_outline_icon(
        ui.painter(),
        heart_center,
        Color32::from_rgb(219, 97, 162),
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((start_x + heart_w + icon_gap).round(), sponsor_rect.center().y.round()),
        &account.sponsor_label,
        11.0,
        CtWeight::Medium,
        btn_text_color,
        sponsor_bg,
    );
    if sponsor_resp.clicked() {
        ui.ctx().open_url(egui::OpenUrl::new_tab(CREATOR_SPONSOR_URL));
    }
    card_rect
}

fn paint_sidebar_action_button(
    ui: &mut egui::Ui,
    rect: Rect,
    id_key: &str,
) -> (Response, Color32) {
    let resp = ui.interact(rect, egui::Id::NULL.with(id_key), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let fill = if resp.hovered() {
        rgb(Palette::CARD_BUTTON_HOVER_BG)
    } else {
        rgb(Palette::CARD_BUTTON_BG)
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(6), fill);
    (resp, fill)
}

/// Paints CapCut's `+ Create project` banner (either the `144px` scrolling hero banner or
/// the `88px` sticky compact overlay `startProjectHover`).
#[allow(clippy::too_many_arguments)]
fn paint_create_project_banner(
    ui: &mut egui::Ui,
    banner_rect: Rect,
    clip_rect: Rect,
    allow_interact: bool,
    id_salt: &str,
    icon_tex: &egui::TextureHandle,
    icon_size: f32,
    font_size: f32,
    alpha: f32,
) {
    let alpha = alpha.clamp(0.0, 1.0);
    if alpha <= 0.005 {
        return;
    }
    let hit_rect = banner_rect.intersect(clip_rect);
    let hovered = if allow_interact && hit_rect.is_positive() {
        let resp = ui.interact(
            hit_rect,
            egui::Id::NULL.with(id_salt),
            Sense::click(),
        );
        resp.hovered()
    } else {
        false
    };
    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let hover_t = if hovered { 1.0 } else { 0.0 };
    paint_rounded_cyan_banner(ui.painter(), banner_rect, 8.0, hover_t, alpha);

    // Exact CapCut `borderWidth: 1; borderColor: LVColor.White0A (#14fafafa)`
    let border_alpha = (20.0 * alpha).round().clamp(0.0, 255.0) as u8;
    ui.painter().rect_stroke(
        banner_rect,
        CornerRadius::same(8),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(250, 250, 250, border_alpha)),
        egui::StrokeKind::Inside,
    );

    // Center lockup matching CapCut QML: `btn_startproject.svg` (`36×36` hero / `26×26` sticky,
    // `#0D0D0D` @ 0.9 opacity with punched-out `+`) + `12px` gap + `"Create project"` (`24px` / `18px` `#0D0D0D`).
    let text_alpha = (255.0 * alpha).round().clamp(0.0, 255.0) as u8;
    let label_color = Color32::from_rgba_unmultiplied(13, 13, 13, text_alpha);
    let mut job = LayoutJob::single_section(
        "Create project".to_owned(),
        TextFormat {
            font_id: FontId::new(font_size, FontFamily::Name(HERO_FONT_FAMILY.into())),
            color: label_color,
            extra_letter_spacing: 0.25,
            ..Default::default()
        },
    );
    job.wrap.max_width = f32::INFINITY;
    let label_galley = ui.painter().layout_job(job);

    let gap = 12.0;
    let total_w = icon_size + gap + label_galley.size().x;
    let start_x = (banner_rect.center().x - total_w * 0.5).round();
    let center_y = banner_rect.center().y.round();

    let icon_rect = Rect::from_min_size(
        Pos2::new(start_x, (center_y - icon_size * 0.5).round()),
        Vec2::splat(icon_size),
    );
    let icon_alpha = (230.0 * alpha).round().clamp(0.0, 255.0) as u8;
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    ui.painter().image(
        icon_tex.id(),
        icon_rect,
        uv,
        Color32::from_rgba_unmultiplied(13, 13, 13, icon_alpha),
    );

    let text_pos = Pos2::new(
        (icon_rect.max.x + gap).round(),
        (center_y - label_galley.size().y * 0.5 - 1.0).round(),
    );
    ui.painter().galley(text_pos, label_galley, label_color);
}

/// Renders CapCut's scrollable right-hand main Home workspace (`HomePageOpenProjectNewUI` + `VEGridView`):
/// 0) `144px` `+ Create project` hero banner (scrolls off the top with page content)
/// 1) Omni Agent + 4 AI quick-action cards
/// 2) "AI-powered creative suite" carousel
/// 3) "Projects" toolbar + empty-state canvas
/// 4) Sticky `88px` compact `+ Create project` overlay (`startProjectHover`) + `144px` `#02171B -> #00031416`
///    scrim fading in over `300ms` once `scroll_y + 88 > 260` (`scroll_y > 172px`), matching CapCut QML
/// 5) Right-edge `ScrollBar_QMLTYPE_1` (visible on BOTH wheel scroll and drag).
fn show_main_home_content(
    ui: &mut egui::Ui,
    area: Rect,
    state: &mut HomeWorkspaceState,
    suite_textures: &SuiteTextures,
    sidebar_icons: &SidebarIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let left = (area.min.x + LayoutMetrics::HERO_CONTENT_LEFT).round();
    let content_right = (area.max.x - 60.0).max(left + 320.0).round();
    let content_w = (content_right - left).max(320.0);

    // Match CapCut `VEGridView`: y=44..640 (h=596), scrollbar track x=1124..1134 (16px right of content).
    let viewport_top = (area.min.y + 2.0).round();
    let viewport_bottom = (area.max.y - 8.0).max(viewport_top + 120.0).round();
    let sb_track_left = (content_right + 16.0).min(area.max.x - SCROLL_SB_TRACK_WIDTH).round();
    let sb_track_rect = Rect::from_min_max(
        Pos2::new(sb_track_left, viewport_top),
        Pos2::new(sb_track_left + SCROLL_SB_TRACK_WIDTH, viewport_bottom),
    );
    let main_viewport = Rect::from_min_max(
        Pos2::new(left, viewport_top),
        Pos2::new(area.max.x, viewport_bottom),
    );
    let content_clip = Rect::from_min_max(
        Pos2::new(left, viewport_top),
        Pos2::new(content_right, viewport_bottom),
    );

    // Exact CapCut `VEGridView` vertical layout (`contentH = 854` in Grid mode, `+50` in List mode).
    let banner_h = 144.0;
    let row1_top = 164.0;
    let row1_h = 136.0;
    let suite_top = 364.0;
    let suite_h = 210.0;
    let projects_top = 638.0;
    let projects_h = if state.project_list_mode { 266.0 } else { 216.0 };
    let total_h = projects_top + projects_h; // 854.0 px Grid / 904.0 px List exact CapCut `contentHeight`

    let sidebar_dragging = state.sidebar_scroll.is_pointer_dragging();
    let allow_primary_drag = !ui.ctx().egui_wants_keyboard_input();
    let frame_input = CapCutScrollState::read_egui_input(
        ui,
        MAIN_HOME_SCROLL_CONFIG,
        main_viewport,
        allow_primary_drag,
    );
    let frame_now = frame_input.now;
    let frame_pointer = frame_input.pointer_pos;
    let outcome = state.main_scroll.step_frame(
        MAIN_HOME_SCROLL_CONFIG,
        main_viewport,
        sb_track_rect,
        total_h,
        sidebar_dragging,
        frame_input,
    );
    let scroll_y = state.main_scroll.scroll_y;
    let (sticky_visible, sticky_opacity, sticky_needs_repaint) =
        state.sticky_create_banner.step(scroll_y, frame_now);
    if outcome.needs_repaint || sticky_needs_repaint {
        ui.ctx().request_repaint();
    }
    let _ = outcome.sb_hovered;

    // Exact CapCut `startProjectHover`: leftMargin 24 (x=240), rightMargin 33 inside 944px parent (x=1127, w=887, h=88).
    let sticky_right = (area.max.x - 41.0).max(content_right).round();
    let sticky_rect = Rect::from_min_max(
        Pos2::new(left, viewport_top),
        Pos2::new(sticky_right, viewport_top + STICKY_CREATE_BANNER_HEIGHT),
    );
    let pointer_over_sticky =
        sticky_visible && frame_pointer.is_some_and(|p| sticky_rect.contains(p));
    let allow_main_interact = outcome.allow_item_interact;
    let allow_scrolled_interact = allow_main_interact && !pointer_over_sticky;

    ui.scope_builder(egui::UiBuilder::new().max_rect(content_clip), |ui| {
        ui.set_clip_rect(content_clip);
        let origin_y = (viewport_top - scroll_y).round();

        let banner_rect = Rect::from_min_size(Pos2::new(left, origin_y), Vec2::new(content_w, banner_h));
        paint_create_project_banner(
            ui,
            banner_rect,
            content_clip,
            allow_scrolled_interact,
            "create_project_hero_banner",
            &sidebar_icons.start_project_hero,
            36.0,
            24.0,
            1.0,
        );

        let row1_rect = Rect::from_min_size(
            Pos2::new(left, (origin_y + row1_top).round()),
            Vec2::new(content_w, row1_h),
        );
        show_omni_and_quick_cards_row(ui, row1_rect, state);

        let suite_rect = Rect::from_min_size(
            Pos2::new(left, (origin_y + suite_top).round()),
            Vec2::new(content_w, suite_h),
        );
        show_creative_suite_section(ui, suite_rect, state, suite_textures);

        let projects_rect = Rect::from_min_size(
            Pos2::new(left, (origin_y + projects_top).round()),
            Vec2::new(content_w, projects_h),
        );
        show_projects_section(ui, projects_rect, content_clip, state, sidebar_icons, cleartype_text);
    });

    // CapCut `startProjectHover`: compact 88px sticky `+ Create project` + 144px `#02171B -> #00031416` fade scrim.
    if sticky_visible && sticky_opacity > 0.005 {
        let scrim_left = (sticky_rect.min.x - 12.0).max(area.min.x);
        let scrim_right = (sticky_rect.max.x + 12.0).min(area.max.x);
        let scrim_alpha = (255.0 * sticky_opacity).round().clamp(0.0, 255.0) as u8;
        let bg_top = rgb(Palette::BG_WINDOW);

        // Seamless dark-teal corner backing behind `sticky_rect` (prevents scrolled rows peeking at r=8 corners).
        let corner_back_rect = Rect::from_min_max(
            Pos2::new(scrim_left, sticky_rect.min.y),
            Pos2::new(scrim_right, sticky_rect.max.y),
        );
        paint_vertical_fade(
            ui.painter(),
            corner_back_rect,
            Color32::from_rgba_unmultiplied(bg_top.r(), bg_top.g(), bg_top.b(), scrim_alpha),
            Color32::from_rgba_unmultiplied(2, 23, 27, scrim_alpha),
        );

        // Exact CapCut QML scrim: `x: -12, rightMargin: -12, top: parent.bottom, height: 144, #FF02171B -> #00031416`.
        let scrim_rect = Rect::from_min_max(
            Pos2::new(scrim_left, sticky_rect.max.y),
            Pos2::new(scrim_right, (sticky_rect.max.y + 144.0).min(area.max.y)),
        );
        paint_vertical_fade(
            ui.painter(),
            scrim_rect,
            Color32::from_rgba_unmultiplied(2, 23, 27, scrim_alpha),
            Color32::from_rgba_unmultiplied(3, 20, 22, 0),
        );

        paint_create_project_banner(
            ui,
            sticky_rect,
            area,
            allow_main_interact,
            "create_project_sticky_banner",
            &sidebar_icons.start_project_sticky,
            26.0,
            18.0,
            sticky_opacity,
        );
    }

    state.main_scroll.suppress_click = false;

    // Right-edge CapCut `ScrollBar_QMLTYPE_1` (6px pill, r=3, `#a0a0a0`, visible on wheel & drag).
    state.main_scroll.paint_scrollbar(ui, sb_track_rect, total_h);
}

fn show_omni_and_quick_cards_row(
    ui: &mut egui::Ui,
    row_rect: Rect,
    state: &mut HomeWorkspaceState,
) {
    let omni_w = (row_rect.width() * 0.436).round().max(260.0);
    let omni_gap = 18.0;
    let omni_rect = Rect::from_min_size(row_rect.min, Vec2::new(omni_w, row_rect.height()));

    // 1. Omni Agent teal gradient card
    paint_rounded_gradient_card(
        ui.painter(),
        omni_rect,
        10.0,
        Color32::from_rgb(3, 80, 96),
        Color32::from_rgb(4, 52, 62),
        Color32::from_rgb(1, 89, 103),
        Color32::from_rgb(6, 58, 71),
    );
    ui.painter().rect_stroke(
        omni_rect,
        CornerRadius::same(10),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 220, 232, 24)),
        egui::StrokeKind::Inside,
    );

    // Header: cyan orbital mark + "Omni Agent" + outlined amber "New" pill
    let icon_rect = Rect::from_min_size(
        Pos2::new((omni_rect.min.x + 15.0).round(), (omni_rect.min.y + 13.0).round()),
        Vec2::splat(16.0),
    );
    icons::draw_omni_agent_icon(ui.painter(), icon_rect);
    ui.painter().text(
        Pos2::new((icon_rect.max.x + 8.0).round(), icon_rect.center().y.round()),
        Align2::LEFT_CENTER,
        "Omni Agent",
        FontId::new(12.2, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
        Color32::from_rgb(230, 246, 248),
    );
    let new_pill = Rect::from_min_size(
        Pos2::new((omni_rect.max.x - 45.0).round(), (omni_rect.min.y + 13.0).round()),
        Vec2::new(31.0, 16.0),
    );
    ui.painter().rect(
        new_pill,
        CornerRadius::same(8),
        Color32::from_rgba_unmultiplied(218, 152, 46, 18),
        Stroke::new(1.0, Color32::from_rgb(208, 146, 46)),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        new_pill.center(),
        Align2::CENTER_CENTER,
        "New",
        FontId::new(9.2, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
        Color32::from_rgb(232, 168, 56),
    );

    // Italic display tagline: "Create and edit in one flow"
    ui.painter().text(
        Pos2::new((omni_rect.min.x + 16.0).round(), (omni_rect.min.y + 52.0).round()),
        Align2::LEFT_CENTER,
        "Create and edit in one flow",
        FontId::new(16.5, FontFamily::Name(ITALIC_HERO_FONT_FAMILY.into())),
        Color32::from_rgb(242, 250, 252),
    );

    // Interactive prompt input bar + circular upward-arrow submit button
    let input_rect = Rect::from_min_max(
        Pos2::new((omni_rect.min.x + 14.0).round(), (omni_rect.max.y - 54.0).round()),
        Pos2::new((omni_rect.max.x - 14.0).round(), (omni_rect.max.y - 12.0).round()),
    );
    ui.painter().rect_filled(
        input_rect,
        CornerRadius::same(7),
        Color32::from_rgba_unmultiplied(195, 236, 244, 30),
    );

    let submit_center = Pos2::new((input_rect.max.x - 20.0).round(), input_rect.center().y.round());
    let submit_radius = 12.0;
    let submit_rect = Rect::from_center_size(submit_center, Vec2::splat(submit_radius * 2.0));
    let submit_resp = ui.interact(
        submit_rect,
        egui::Id::NULL.with("omni_agent_submit"),
        Sense::click(),
    );
    if submit_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let text_edit_rect = Rect::from_min_max(
        Pos2::new(input_rect.min.x + 11.0, input_rect.min.y + 9.0),
        Pos2::new(submit_rect.min.x - 8.0, input_rect.max.y - 8.0),
    );
    let mut submitted = submit_resp.clicked();
    ui.scope_builder(egui::UiBuilder::new().max_rect(text_edit_rect), |ui| {
        let edit_resp = ui.add(
            egui::TextEdit::singleline(&mut state.omni_prompt)
                .frame(egui::Frame::NONE)
                .desired_width(text_edit_rect.width())
                .font(FontId::new(11.8, FontFamily::Name(BODY_FONT_FAMILY.into())))
                .text_color(Color32::from_rgb(236, 248, 250))
                .hint_text(
                    egui::RichText::new("Describe your idea or task")
                        .color(Color32::from_rgb(122, 168, 176))
                        .font(FontId::new(11.8, FontFamily::Name(BODY_FONT_FAMILY.into()))),
                ),
        );
        if edit_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            submitted = true;
        }
    });
    if submitted && !state.omni_prompt.trim().is_empty() {
        state.last_status_hint = Some(format!("Omni Agent: {}", state.omni_prompt.trim()));
        state.omni_prompt.clear();
    }

    let has_prompt = !state.omni_prompt.trim().is_empty();
    let submit_bg = if has_prompt {
        Color32::from_rgb(44, 214, 232)
    } else if submit_resp.hovered() {
        Color32::from_rgba_unmultiplied(195, 236, 244, 82)
    } else {
        Color32::from_rgba_unmultiplied(180, 224, 232, 60)
    };
    let arrow_col = if has_prompt {
        Color32::from_rgb(6, 24, 28)
    } else {
        Color32::from_rgb(38, 86, 96)
    };
    ui.painter().circle_filled(submit_center, submit_radius, submit_bg);
    let arrow_stroke = Stroke::new(1.6, arrow_col);
    ui.painter().line_segment(
        [
            Pos2::new(submit_center.x, submit_center.y + 4.5),
            Pos2::new(submit_center.x, submit_center.y - 4.5),
        ],
        arrow_stroke,
    );
    ui.painter().add(egui::Shape::line(
        vec![
            Pos2::new(submit_center.x - 3.6, submit_center.y - 1.0),
            Pos2::new(submit_center.x, submit_center.y - 4.8),
            Pos2::new(submit_center.x + 3.6, submit_center.y - 1.0),
        ],
        arrow_stroke,
    ));

    // 2. Four AI quick-action cards to the right of Omni Agent
    let cards_left = (omni_rect.max.x + omni_gap).round();
    let cards_total_w = (row_rect.max.x - cards_left).max(200.0);
    let card_gap = 14.0;
    let card_w = ((cards_total_w - card_gap * 3.0) / 4.0).floor();

    struct QuickCardSpec {
        id: &'static str,
        title: &'static str,
        desc: &'static str,
        hover_desc: &'static str,
        badge: Option<&'static str>,
    }
    let quick_cards = [
        QuickCardSpec {
            id: "quick_ai_video",
            title: "AI video",
            desc: "Set ideas into\nmotion",
            hover_desc: "Go cinematic in 1080p",
            badge: Some("Ha..."),
        },
        QuickCardSpec {
            id: "quick_ai_image",
            title: "AI image",
            desc: "Turn ideas into\nimagery",
            hover_desc: "Create in any style",
            badge: None,
        },
        QuickCardSpec {
            id: "quick_extend_video",
            title: "Extend vi...",
            desc: "Seamlessly\nextend any ...",
            hover_desc: "Drag end, add next",
            badge: None,
        },
        QuickCardSpec {
            id: "quick_ai_edit",
            title: "AI edit",
            desc: "Edit clips by\ndescribing it",
            hover_desc: "Add, remove, change",
            badge: None,
        },
    ];

    for (idx, card) in quick_cards.iter().enumerate() {
        let x = cards_left + (idx as f32) * (card_w + card_gap);
        let w = if idx == 3 {
            (row_rect.max.x - x).max(card_w)
        } else {
            card_w
        };
        let rect = Rect::from_min_size(Pos2::new(x, row_rect.min.y), Vec2::new(w, row_rect.height()));
        let resp = ui.interact(rect, egui::Id::NULL.with(card.id), Sense::click());
        let hovered = resp.hovered();
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            state.last_status_hint = Some(card.title.to_owned());
        }

        let card_bg = if hovered {
            Color32::from_rgb(24, 34, 37)
        } else {
            Color32::from_rgb(16, 23, 25)
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(10),
            card_bg,
            Stroke::new(1.0, Color32::from_rgb(24, 33, 36)),
            egui::StrokeKind::Inside,
        );

        // Top-left icon tile
        let tile = Rect::from_min_size(
            Pos2::new((rect.min.x + 12.0).round(), (rect.min.y + 14.0).round()),
            Vec2::splat(30.0),
        );
        ui.painter().rect_filled(
            tile,
            CornerRadius::same(7),
            if hovered {
                Color32::from_rgb(32, 46, 50)
            } else {
                Color32::from_rgb(24, 34, 37)
            },
        );
        let glyph_rect = Rect::from_center_size(tile.center(), Vec2::splat(16.0));
        let glyph_col = Color32::from_rgb(228, 234, 236);
        match idx {
            0 => icons::draw_ai_video_icon(ui.painter(), glyph_rect, glyph_col),
            1 => icons::draw_design_studio_icon(ui.painter(), glyph_rect, glyph_col),
            2 => icons::draw_extend_video_icon(ui.painter(), glyph_rect, glyph_col),
            _ => icons::draw_ai_edit_icon(ui.painter(), glyph_rect, glyph_col),
        }

        // Optional top-right amber pill badge (e.g. "Ha..." on AI video)
        if let Some(badge) = card.badge {
            let pill = Rect::from_min_size(
                Pos2::new((rect.max.x - 38.0).round(), (rect.min.y + 8.0).round()),
                Vec2::new(32.0, 15.0),
            );
            ui.painter().rect(
                pill,
                CornerRadius::same(7),
                Color32::from_rgba_unmultiplied(218, 152, 46, 20),
                Stroke::new(1.0, Color32::from_rgb(198, 138, 42)),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                pill.center(),
                Align2::CENTER_CENTER,
                badge,
                FontId::new(8.8, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
                Color32::from_rgb(232, 168, 56),
            );
        }

        // Title + 2-line description
        ui.painter().text(
            Pos2::new((rect.min.x + 12.0).round(), (rect.min.y + 72.0).round()),
            Align2::LEFT_CENTER,
            card.title,
            FontId::new(12.0, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
            Color32::from_rgb(234, 238, 240),
        );
        let desc_text = if hovered { card.hover_desc } else { card.desc };
        let desc_galley = ui.painter().layout(
            desc_text.to_owned(),
            FontId::new(10.5, FontFamily::Name(BODY_FONT_FAMILY.into())),
            Color32::from_rgb(122, 130, 134),
            (rect.width() - 22.0).max(40.0),
        );
        ui.painter().galley(
            Pos2::new((rect.min.x + 12.0).round(), (rect.min.y + 87.0).round()),
            desc_galley,
            Color32::from_rgb(122, 130, 134),
        );
    }
}

fn show_creative_suite_section(
    ui: &mut egui::Ui,
    section_rect: Rect,
    state: &mut HomeWorkspaceState,
    suite_textures: &SuiteTextures,
) {
    ui.painter().text(
        Pos2::new(section_rect.min.x, (section_rect.min.y + 8.0).round()),
        Align2::LEFT_CENTER,
        "AI-powered creative suite",
        FontId::new(14.0, FontFamily::Name(HERO_FONT_FAMILY.into())),
        Color32::from_rgb(236, 240, 242),
    );

    let cards_top = (section_rect.min.y + 36.0).round();
    let card_h = (section_rect.max.y - cards_top).max(140.0);
    let card_gap = 18.0;
    let card_w = ((section_rect.width() - card_gap * 2.0) / 3.0).floor();
    let thumb_h = 114.0;

    struct SuiteCardSpec<'a> {
        id: &'static str,
        title: &'static str,
        subtitle: &'static str,
        texture: Option<&'a egui::TextureHandle>,
        fallback_colors: (Color32, Color32),
    }

    let all_cards = [
        SuiteCardSpec {
            id: "suite_video_generation",
            title: "Video generation",
            subtitle: "Seedance 2.5 & HappyWan available",
            texture: suite_textures.video_generation.as_ref(),
            fallback_colors: (Color32::from_rgb(38, 72, 68), Color32::from_rgb(16, 36, 40)),
        },
        SuiteCardSpec {
            id: "suite_video_studio",
            title: "Video Studio",
            subtitle: "Create sounds, voiceovers, dubbing, and more.",
            texture: suite_textures.video_studio.as_ref(),
            fallback_colors: (Color32::from_rgb(10, 126, 224), Color32::from_rgb(48, 178, 242)),
        },
        SuiteCardSpec {
            id: "suite_design_studio",
            title: "Design Studio",
            subtitle: "Bring your imagination to life in the easiest way.",
            texture: suite_textures.design_studio.as_ref(),
            fallback_colors: (Color32::from_rgb(82, 206, 244), Color32::from_rgb(46, 152, 210)),
        },
        SuiteCardSpec {
            id: "suite_enhance_quality",
            title: "Enhance quality",
            subtitle: "Personalized clarity, powered by smart AI.",
            texture: suite_textures.video_generation.as_ref(),
            fallback_colors: (Color32::from_rgb(24, 90, 118), Color32::from_rgb(14, 48, 66)),
        },
    ];

    let max_offset = all_cards.len().saturating_sub(3);
    state.suite_offset = state.suite_offset.min(max_offset);

    for slot in 0..3 {
        let card = &all_cards[state.suite_offset + slot];
        let x = section_rect.min.x + (slot as f32) * (card_w + card_gap);
        let w = if slot == 2 {
            (section_rect.max.x - x).max(card_w)
        } else {
            card_w
        };
        let card_rect = Rect::from_min_size(Pos2::new(x, cards_top), Vec2::new(w, card_h));
        let resp = ui.interact(card_rect, egui::Id::NULL.with((card.id, slot)), Sense::click());
        let hovered = resp.hovered();
        if hovered {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if resp.clicked() {
            state.last_status_hint = Some(card.title.to_owned());
        }

        // Card container
        let footer_bg = if hovered {
            Color32::from_rgb(26, 28, 30)
        } else {
            Color32::from_rgb(19, 19, 20)
        };
        ui.painter().rect_filled(card_rect, CornerRadius::same(8), footer_bg);

        // Top thumbnail artwork
        let thumb_rect = Rect::from_min_size(card_rect.min, Vec2::new(card_rect.width(), thumb_h));
        if let Some(tex) = card.texture {
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
            ui.painter().image(tex.id(), thumb_rect, uv, Color32::WHITE);
        } else {
            paint_rounded_gradient_card(
                ui.painter(),
                thumb_rect,
                8.0,
                card.fallback_colors.0,
                card.fallback_colors.1,
                card.fallback_colors.0,
                card.fallback_colors.1,
            );
        }

        // Footer title + subtitle
        ui.painter().text(
            Pos2::new((card_rect.min.x + 12.0).round(), (thumb_rect.max.y + 18.0).round()),
            Align2::LEFT_CENTER,
            card.title,
            FontId::new(12.0, FontFamily::Name(MEDIUM_FONT_FAMILY.into())),
            Color32::from_rgb(232, 236, 238),
        );
        let sub_galley = ui.painter().layout(
            card.subtitle.to_owned(),
            FontId::new(10.5, FontFamily::Name(BODY_FONT_FAMILY.into())),
            Color32::from_rgb(122, 126, 128),
            (card_rect.width() - 24.0).max(80.0),
        );
        ui.painter().galley(
            Pos2::new((card_rect.min.x + 12.0).round(), (thumb_rect.max.y + 30.0).round()),
            sub_galley,
            Color32::from_rgb(122, 126, 128),
        );
    }

    // Right-edge soft fade + circular '>' next button (matching CapCut's carousel overlay)
    if state.suite_offset < max_offset {
        let fade_rect = Rect::from_min_max(
            Pos2::new(section_rect.max.x - 42.0, cards_top),
            Pos2::new(section_rect.max.x, cards_top + card_h),
        );
        let mut fade = egui::Mesh::default();
        let clear = Color32::from_rgba_unmultiplied(9, 9, 9, 0);
        let dark = Color32::from_rgba_unmultiplied(9, 9, 9, 200);
        fade.colored_vertex(fade_rect.left_top(), clear);
        fade.colored_vertex(fade_rect.right_top(), dark);
        fade.colored_vertex(fade_rect.right_bottom(), dark);
        fade.colored_vertex(fade_rect.left_bottom(), clear);
        fade.add_triangle(0, 1, 2);
        fade.add_triangle(0, 2, 3);
        ui.painter().add(egui::Shape::mesh(fade));

        let next_center = Pos2::new((section_rect.max.x - 16.0).round(), (cards_top + thumb_h * 0.72).round());
        let next_rect = Rect::from_center_size(next_center, Vec2::splat(28.0));
        let next_resp = ui.interact(next_rect, egui::Id::NULL.with("suite_carousel_next"), Sense::click());
        if next_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if next_resp.clicked() {
            state.suite_offset = (state.suite_offset + 1).min(max_offset);
        }
        ui.painter().circle_filled(
            next_center,
            14.0,
            if next_resp.hovered() {
                Color32::from_rgba_unmultiplied(68, 74, 80, 235)
            } else {
                Color32::from_rgba_unmultiplied(46, 52, 56, 215)
            },
        );
        ui.painter().add(egui::Shape::line(
            vec![
                Pos2::new(next_center.x - 2.5, next_center.y - 4.5),
                Pos2::new(next_center.x + 2.5, next_center.y),
                Pos2::new(next_center.x - 2.5, next_center.y + 4.5),
            ],
            Stroke::new(1.6, Color32::from_rgb(220, 224, 228)),
        ));
    }

    // Left '<' button when scrolled forward
    if state.suite_offset > 0 {
        let prev_center = Pos2::new((section_rect.min.x + 16.0).round(), (cards_top + thumb_h * 0.72).round());
        let prev_rect = Rect::from_center_size(prev_center, Vec2::splat(28.0));
        let prev_resp = ui.interact(prev_rect, egui::Id::NULL.with("suite_carousel_prev"), Sense::click());
        if prev_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if prev_resp.clicked() {
            state.suite_offset = state.suite_offset.saturating_sub(1);
        }
        ui.painter().circle_filled(
            prev_center,
            14.0,
            if prev_resp.hovered() {
                Color32::from_rgba_unmultiplied(68, 74, 80, 235)
            } else {
                Color32::from_rgba_unmultiplied(46, 52, 56, 215)
            },
        );
        ui.painter().add(egui::Shape::line(
            vec![
                Pos2::new(prev_center.x + 2.5, prev_center.y - 4.5),
                Pos2::new(prev_center.x - 2.5, prev_center.y),
                Pos2::new(prev_center.x + 2.5, prev_center.y + 4.5),
            ],
            Stroke::new(1.6, Color32::from_rgb(220, 224, 228)),
        ));
    }
}

fn show_projects_section(
    ui: &mut egui::Ui,
    section_rect: Rect,
    clip_rect: Rect,
    state: &mut HomeWorkspaceState,
    sidebar_icons: &SidebarIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let page_bg = Color32::from_rgb(9, 9, 9);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

    // Exact CapCut REA: `"Projects"` at `x=240, y=projects_top+3, h=18`, `14px` Bold `#e0e0e0`.
    let header_center_y = (section_rect.min.y + 12.0).round();
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(section_rect.min.x, header_center_y),
        if state.trash_active { "Trash" } else { "Projects" },
        14.0,
        CtWeight::SemiBold,
        Color32::from_rgb(224, 224, 224), // exact CapCut REA `#e0e0e0`
        page_bg,
    );

    // Exact CapCut REA right-aligned toolbar (`h=24, r=4, bg=#29292d, gap=8`, total w=254):
    // [Search 24×24] [Grid/List+Chevron 40×24] [Trash 65×24] [Project sync 101×24]
    let btn_h = 24.0;
    let btn_top = section_rect.min.y.round();
    let gap = 8.0;

    let sync_w = 101.0;
    let sync_rect = Rect::from_min_size(
        Pos2::new((section_rect.max.x - sync_w).round(), btn_top),
        Vec2::new(sync_w, btn_h),
    );
    let (sync_resp, sync_bg) = paint_projects_toolbar_btn(ui, sync_rect, "projects_btn_sync", false);
    if sync_resp.clicked() {
        state.project_sync_active = !state.project_sync_active;
    }
    // CapCut defaults to sync-on (`auto_upload_on.svg` cloud+checkmark); clicking toggles to slash icon.
    let sync_tex = if state.project_sync_active {
        &sidebar_icons.projects_sync_off
    } else {
        &sidebar_icons.projects_sync_on
    };
    ui.painter().image(
        sync_tex.id(),
        Rect::from_min_size(
            Pos2::new((sync_rect.min.x + 8.0).round(), (sync_rect.min.y + 4.0).round()),
            Vec2::splat(16.0),
        ),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((sync_rect.min.x + 28.0).round(), sync_rect.center().y.round()),
        "Project sync",
        11.0,
        CtWeight::Medium,
        Color32::from_rgb(250, 250, 250), // exact CapCut REA `#fafafa`
        sync_bg,
    );

    let trash_w = 65.0;
    let trash_rect = Rect::from_min_size(
        Pos2::new((sync_rect.min.x - gap - trash_w).round(), btn_top),
        Vec2::new(trash_w, btn_h),
    );
    let (trash_resp, trash_bg) =
        paint_projects_toolbar_btn(ui, trash_rect, "projects_btn_trash", state.trash_active);
    if trash_resp.clicked() {
        state.trash_active = !state.trash_active;
    }
    ui.painter().image(
        sidebar_icons.projects_trash.id(),
        Rect::from_min_size(
            Pos2::new((trash_rect.min.x + 8.0).round(), (trash_rect.min.y + 4.0).round()),
            Vec2::splat(16.0),
        ),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((trash_rect.min.x + 28.0).round(), trash_rect.center().y.round()),
        "Trash",
        11.0,
        CtWeight::Medium,
        Color32::from_rgb(250, 250, 250), // exact CapCut REA `#fafafa`
        trash_bg,
    );

    let view_w = 40.0;
    let view_rect = Rect::from_min_size(
        Pos2::new((trash_rect.min.x - gap - view_w).round(), btn_top),
        Vec2::new(view_w, btn_h),
    );
    let (view_resp, _) = paint_projects_toolbar_btn(ui, view_rect, "projects_btn_view", false);
    if view_resp.clicked() {
        state.project_view_menu_open = !state.project_view_menu_open;
    }
    let mode_tex = if state.project_list_mode {
        &sidebar_icons.projects_list
    } else {
        &sidebar_icons.projects_grid
    };
    ui.painter().image(
        mode_tex.id(),
        Rect::from_min_size(
            Pos2::new((view_rect.min.x + 2.0).round(), (view_rect.min.y + 2.0).round()),
            Vec2::splat(20.0),
        ),
        uv,
        Color32::WHITE,
    );
    let chevron_tex = if state.project_view_menu_open {
        &sidebar_icons.projects_chevron_up
    } else {
        &sidebar_icons.projects_chevron
    };
    ui.painter().image(
        chevron_tex.id(),
        Rect::from_min_size(
            Pos2::new((view_rect.min.x + 30.0).round(), (view_rect.min.y + 4.0).round()),
            Vec2::new(8.0, 16.0),
        ),
        uv,
        Color32::WHITE,
    );

    let search_w = if state.project_search_open { 148.0 } else { 24.0 };
    let search_rect = Rect::from_min_size(
        Pos2::new((view_rect.min.x - gap - search_w).round(), btn_top),
        Vec2::new(search_w, btn_h),
    );
    let (search_resp, _) = paint_projects_toolbar_btn(
        ui,
        search_rect,
        "projects_btn_search",
        state.project_search_open,
    );
    ui.painter().image(
        sidebar_icons.projects_search.id(),
        Rect::from_min_size(search_rect.min, Vec2::splat(24.0)),
        uv,
        Color32::WHITE,
    );
    if state.project_search_open {
        let edit_rect = Rect::from_min_max(
            Pos2::new(search_rect.min.x + 24.0, search_rect.min.y + 4.0),
            Pos2::new(search_rect.max.x - 6.0, search_rect.max.y - 4.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(edit_rect), |ui| {
            let edit = ui.add(
                egui::TextEdit::singleline(&mut state.project_search_query)
                    .frame(egui::Frame::NONE)
                    .desired_width(edit_rect.width())
                    .font(FontId::new(11.0, FontFamily::Name(BODY_FONT_FAMILY.into())))
                    .text_color(Color32::from_rgb(232, 234, 236))
                    .hint_text("Search project name"),
            );
            if edit.lost_focus() && state.project_search_query.is_empty() {
                state.project_search_open = false;
            }
        });
    } else if search_resp.clicked() {
        state.project_search_open = true;
    }

    // Exact CapCut REA List-mode table header bar (`menuBar` in `HomePageOpenProjectNewUI.qml`):
    // `topMargin: 16` below `24px` header (`y = projects_top + 40`), `h = 26`, top & bottom 1px `#14fafafa`.
    if state.project_list_mode {
        let bar_rect = Rect::from_min_size(
            Pos2::new(section_rect.min.x, (section_rect.min.y + 40.0).round()),
            Vec2::new(section_rect.width(), 26.0),
        );
        let line_color = Color32::from_rgba_unmultiplied(250, 250, 250, 20); // `#14fafafa`
        paint_crisp_rect(
            ui.painter(),
            Rect::from_min_size(bar_rect.min, Vec2::new(bar_rect.width(), 1.0)),
            line_color,
        );
        paint_crisp_rect(
            ui.painter(),
            Rect::from_min_size(
                Pos2::new(bar_rect.min.x, bar_rect.max.y - 1.0),
                Vec2::new(bar_rect.width(), 1.0),
            ),
            line_color,
        );

        let col_fg = Color32::from_rgb(122, 122, 122); // exact CapCut REA `#7a7a7a`
        let col_cy = bar_rect.center().y.round();

        // `All` (x=0, w=40, left) and `Name` (x=60, w=180, left)
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(bar_rect.min.x, col_cy),
            "All",
            11.0,
            CtWeight::Regular,
            col_fg,
            page_bg,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((bar_rect.min.x + 60.0).round(), col_cy),
            "Name",
            11.0,
            CtWeight::Regular,
            col_fg,
            page_bg,
        );

        // Right-anchored columns matching CapCut QML:
        // `Last edited↓` (`w=116`, right=bar.max.x), `Duration` (`w=50`, gap=55), `Size` (`w=52`, gap=80).
        let modify_left = bar_rect.max.x - 116.0;
        let modify_label = if state.project_sort_asc {
            "Last edited↑"
        } else {
            "Last edited↓"
        };
        let modify_w = cleartype_text.measure_width(
            ui,
            modify_label,
            11.0,
            CtWeight::Regular,
            col_fg,
            page_bg,
        );
        let modify_rect = Rect::from_min_max(
            Pos2::new(modify_left, bar_rect.min.y),
            bar_rect.max,
        );
        let modify_resp = ui.interact(
            modify_rect,
            egui::Id::NULL.with("projects_list_sort_btn"),
            Sense::click(),
        );
        let modify_fg = if modify_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::from_rgb(180, 180, 180)
        } else {
            col_fg
        };
        if modify_resp.clicked() {
            state.project_sort_asc = !state.project_sort_asc;
        }
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((bar_rect.max.x - modify_w).round(), col_cy),
            modify_label,
            11.0,
            CtWeight::Regular,
            modify_fg,
            page_bg,
        );

        let duration_cx = (modify_left - 55.0 - 25.0).round();
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(duration_cx, col_cy),
            "Duration",
            11.0,
            CtWeight::Regular,
            col_fg,
            page_bg,
        );

        let size_cx = (modify_left - 55.0 - 50.0 - 80.0 - 26.0).round();
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(size_cx, col_cy),
            "Size",
            11.0,
            CtWeight::Regular,
            col_fg,
            page_bg,
        );
    }

    // Exact CapCut REA empty state centered in `VEGridView` (`w = content_w + 40`, cx = 240 + 454 = 694):
    // Grid mode: `projects_top + 68`; List mode: `projects_top + 68 + 50` (`menuBar.height + 24`).
    let grid_cx = (section_rect.min.x + (section_rect.width() + 40.0) * 0.5).round();
    let list_shift = if state.project_list_mode { 50.0 } else { 0.0 };
    let empty_top = (section_rect.min.y + 68.0 + list_shift).round();
    let empty_rect = Rect::from_min_size(
        Pos2::new((grid_cx - 50.0).round(), empty_top),
        Vec2::new(100.0, 66.0),
    );
    ui.painter()
        .image(sidebar_icons.projects_empty.id(), empty_rect, uv, Color32::WHITE);

    let empty_msg = if state.trash_active {
        "Deleted projects stay in Trash for 30 days before permanent removal."
    } else if !state.project_search_query.trim().is_empty() {
        "No related projects found"
    } else {
        "Project edited will be saved automatically. Start creating your own videos!"
    };
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(grid_cx, (empty_top + 88.5).round()),
        empty_msg,
        11.0,
        CtWeight::Regular,
        Color32::from_rgb(204, 204, 204), // exact CapCut REA `#cccccc`
        page_bg,
    );

    // Exact CapCut REA `VEModeMenu` / `LVMenu` dropdown (`w=98, h=62, r=8, bg=#303030`, 2×28px rows):
    // Rendered on `Order::Foreground` so it floats unclipped over the `menuBar` and empty state.
    if state.project_view_menu_open {
        if !view_rect.intersects(clip_rect) || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            state.project_view_menu_open = false;
        } else {
            let popup_pos = Pos2::new((view_rect.min.x - 19.0).round(), (view_rect.max.y + 1.0).round());
            let popup_size = Vec2::new(98.0, 62.0);
            let popup_rect = Rect::from_min_size(popup_pos, popup_size);
            let mut close_menu = false;

            egui::Area::new(egui::Id::NULL.with("projects_view_mode_menu"))
                .order(egui::Order::Foreground)
                .fixed_pos(popup_pos)
                .interactable(true)
                .show(ui.ctx(), |ui| {
                    let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
                    let painter = ui.painter();

                    // Soft CapCut `LVMenu` drop shadow (`Alpha50B`)
                    painter.rect_filled(
                        rect.translate(Vec2::new(0.0, 4.0)).expand(3.0),
                        CornerRadius::same(10),
                        Color32::from_rgba_unmultiplied(0, 0, 0, 56),
                    );
                    painter.rect_filled(
                        rect.translate(Vec2::new(0.0, 2.0)).expand(1.5),
                        CornerRadius::same(9),
                        Color32::from_rgba_unmultiplied(0, 0, 0, 72),
                    );

                    // Exact CapCut `LVMenu` container: `#303030`, `radius: 8`, `1px #242424` outer edge.
                    let menu_bg = Color32::from_rgb(48, 48, 48);
                    painter.rect(
                        rect,
                        CornerRadius::same(8),
                        menu_bg,
                        Stroke::new(1.0, Color32::from_rgb(36, 36, 36)),
                        egui::StrokeKind::Inside,
                    );

                    let options = [("Grid", false), ("List", true)];
                    for (idx, (label, is_list)) in options.into_iter().enumerate() {
                        let row_rect = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, (rect.min.y + 3.0 + (idx as f32) * 28.0).round()),
                            Vec2::new(rect.width() - 8.0, 28.0),
                        );
                        let resp = ui.interact(
                            row_rect,
                            egui::Id::NULL.with(("projects_mode_opt", label)),
                            Sense::click(),
                        );
                        let row_bg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            let hover_pill = row_rect.shrink2(Vec2::new(0.0, 1.0));
                            painter.rect_filled(
                                hover_pill,
                                CornerRadius::same(4),
                                Color32::from_rgba_unmultiplied(255, 255, 255, 20), // `Alpha8W_White_008`
                            );
                            Color32::from_rgb(64, 64, 64)
                        } else {
                            menu_bg
                        };

                        if state.project_list_mode == is_list {
                            let check_rect = Rect::from_min_size(
                                Pos2::new(row_rect.min.x, (row_rect.center().y - 14.0).round()),
                                Vec2::splat(28.0),
                            );
                            painter.image(
                                sidebar_icons.projects_menu_check.id(),
                                check_rect,
                                uv,
                                Color32::WHITE,
                            );
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new((rect.min.x + 34.0).round(), row_rect.center().y.round()),
                            label,
                            11.0,
                            CtWeight::Medium,
                            Color32::from_rgb(250, 250, 250),
                            row_bg,
                        );
                        if resp.clicked() {
                            state.project_list_mode = is_list;
                            close_menu = true;
                        }
                    }
                });

            // Close when clicking outside both the popup and the view toggle button.
            let clicked_outside = ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !popup_rect.contains(p) && !view_rect.contains(p))
            });
            if close_menu || clicked_outside {
                state.project_view_menu_open = false;
            }
        }
    }
}

fn paint_projects_toolbar_btn(
    ui: &mut egui::Ui,
    rect: Rect,
    id_salt: &str,
    active: bool,
) -> (Response, Color32) {
    let resp = ui.interact(rect, egui::Id::NULL.with(id_salt), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    // Exact CapCut REA: `#29292d` resting, `#1ffafafa` hover overlay -> `rgb(68, 68, 72)`.
    let bg = if active {
        Color32::from_rgb(28, 52, 58)
    } else if resp.hovered() {
        Color32::from_rgb(68, 68, 72)
    } else {
        Color32::from_rgb(41, 41, 45) // exact CapCut REA `#29292d`
    };
    ui.painter().rect_filled(rect, CornerRadius::same(4), bg);
    (resp, bg)
}

fn paint_rounded_cyan_banner(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    hover_t: f32,
    alpha: f32,
) {
    let cols: usize = 36;
    let rows: usize = 12;
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    // Exact CapCut `noHoverColor: #1a000000` (0.90x luminance) -> `hoverColor: transparent` (1.00x).
    let shade = 0.90 + 0.10 * hover_t.clamp(0.0, 1.0);
    let alpha_u8 = (255.0 * alpha.clamp(0.0, 1.0)).round() as u8;

    // 9×5 bilinear color profile matching CapCut's `start_project_background.jpg` diagonal cyan sheen.
    const GRID: [[[f32; 3]; 9]; 5] = [
        [[116.0, 240.0, 252.0], [93.0, 233.0, 250.0], [72.0, 227.0, 249.0], [72.0, 224.0, 248.0], [130.0, 232.0, 254.0], [146.0, 237.0, 255.0], [114.0, 227.0, 245.0], [51.0, 206.0, 234.0], [26.0, 196.0, 232.0]],
        [[113.0, 239.0, 253.0], [91.0, 232.0, 250.0], [69.0, 225.0, 248.0], [48.0, 219.0, 247.0], [70.0, 221.0, 250.0], [133.0, 233.0, 249.0], [99.0, 222.0, 240.0], [43.0, 203.0, 229.0], [26.0, 196.0, 232.0]],
        [[110.0, 238.0, 251.0], [86.0, 231.0, 250.0], [65.0, 223.0, 248.0], [43.0, 218.0, 247.0], [25.0, 212.0, 245.0], [83.0, 222.0, 245.0], [82.0, 220.0, 233.0], [42.0, 204.0, 227.0], [27.0, 195.0, 231.0]],
        [[105.0, 237.0, 250.0], [84.0, 231.0, 251.0], [62.0, 224.0, 249.0], [39.0, 217.0, 247.0], [17.0, 209.0, 245.0], [20.0, 208.0, 245.0], [67.0, 218.0, 229.0], [41.0, 208.0, 224.0], [28.0, 198.0, 231.0]],
        [[103.0, 236.0, 251.0], [80.0, 229.0, 249.0], [58.0, 222.0, 249.0], [36.0, 215.0, 247.0], [15.0, 209.0, 245.0], [1.0, 204.0, 244.0], [38.0, 213.0, 232.0], [42.0, 210.0, 219.0], [29.0, 200.0, 228.0]],
    ];

    let sample_color = |p: Pos2| -> Color32 {
        let u = ((p.x - rect.min.x) / rect.width().max(1.0)).clamp(0.0, 1.0) * 8.0;
        let v = ((p.y - rect.min.y) / rect.height().max(1.0)).clamp(0.0, 1.0) * 4.0;
        let x0 = (u.floor() as usize).min(7);
        let y0 = (v.floor() as usize).min(3);
        let tx = u - x0 as f32;
        let ty = v - y0 as f32;
        let c00 = GRID[y0][x0];
        let c10 = GRID[y0][x0 + 1];
        let c01 = GRID[y0 + 1][x0];
        let c11 = GRID[y0 + 1][x0 + 1];
        let bilerp = |ch: usize| -> u8 {
            let top = c00[ch] + (c10[ch] - c00[ch]) * tx;
            let bot = c01[ch] + (c11[ch] - c01[ch]) * tx;
            ((top + (bot - top) * ty) * shade).round().clamp(0.0, 255.0) as u8
        };
        Color32::from_rgba_unmultiplied(bilerp(0), bilerp(1), bilerp(2), alpha_u8)
    };

    // Subdivide the inner rectangle [min + r .. max - r] plus clean outer edge bands & corner fans
    let mut mesh = egui::Mesh::default();
    let inner_min_x = rect.min.x + r;
    let inner_max_x = (rect.max.x - r).max(inner_min_x + 1.0);
    let inner_min_y = rect.min.y + r;
    let inner_max_y = (rect.max.y - r).max(inner_min_y + 1.0);

    let x_stops: Vec<f32> = std::iter::once(rect.min.x)
        .chain((0..=cols).map(|i| inner_min_x + (inner_max_x - inner_min_x) * (i as f32 / cols as f32)))
        .chain(std::iter::once(rect.max.x))
        .collect();
    let y_stops: Vec<f32> = std::iter::once(rect.min.y)
        .chain((0..=rows).map(|i| inner_min_y + (inner_max_y - inner_min_y) * (i as f32 / rows as f32)))
        .chain(std::iter::once(rect.max.y))
        .collect();

    let total_cols = x_stops.len();
    let total_rows = y_stops.len();
    for &y in &y_stops {
        for &x in &x_stops {
            let pos = Pos2::new(x, y);
            mesh.colored_vertex(pos, sample_color(pos));
        }
    }

    let stride = total_cols as u32;
    for iy in 0..(total_rows - 1) as u32 {
        for ix in 0..(total_cols - 1) as u32 {
            // Skip the 4 corner cells so we replace them with smooth circular fans
            let is_corner_cell = (ix == 0 || ix == (total_cols - 2) as u32)
                && (iy == 0 || iy == (total_rows - 2) as u32);
            if is_corner_cell {
                continue;
            }
            let a = iy * stride + ix;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            mesh.add_triangle(a, b, d);
            mesh.add_triangle(a, d, c);
        }
    }

    // Add crisp circular triangle fans for all 4 rounded corners
    let corner_defs = [
        (Pos2::new(inner_max_x, inner_min_y), -std::f32::consts::FRAC_PI_2, 0.0),
        (Pos2::new(inner_max_x, inner_max_y), 0.0, std::f32::consts::FRAC_PI_2),
        (Pos2::new(inner_min_x, inner_max_y), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (Pos2::new(inner_min_x, inner_min_y), std::f32::consts::PI, std::f32::consts::PI * 1.5),
    ];
    let steps = 12usize;
    for (pivot, a0, a1) in corner_defs {
        let p_idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(pivot, sample_color(pivot));
        for s in 0..steps {
            let t0 = a0 + (a1 - a0) * (s as f32 / steps as f32);
            let t1 = a0 + (a1 - a0) * ((s + 1) as f32 / steps as f32);
            let pt0 = Pos2::new(pivot.x + r * t0.cos(), pivot.y + r * t0.sin());
            let pt1 = Pos2::new(pivot.x + r * t1.cos(), pivot.y + r * t1.sin());
            let i0 = mesh.vertices.len() as u32;
            mesh.colored_vertex(pt0, sample_color(pt0));
            let i1 = mesh.vertices.len() as u32;
            mesh.colored_vertex(pt1, sample_color(pt1));
            mesh.add_triangle(p_idx, i0, i1);
        }
    }

    painter.add(egui::Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_and_main_wheel_steps_match_capcut_rea_measurements() {
        // Sidebar (`HomePageTabControlX`): exact 90px per notch
        assert!((CapCutScrollState::wheel_scroll_delta(SIDEBAR_SCROLL_CONFIG, egui::MouseWheelUnit::Line, -1.0, 272.0) - 90.0).abs() < 1e-4);
        assert!((CapCutScrollState::wheel_scroll_delta(SIDEBAR_SCROLL_CONFIG, egui::MouseWheelUnit::Line, -0.5, 272.0) - 45.0).abs() < 1e-4);
        assert!((CapCutScrollState::wheel_scroll_delta(SIDEBAR_SCROLL_CONFIG, egui::MouseWheelUnit::Line, -2.0, 272.0) - 180.0).abs() < 1e-4);

        // Main Home (`VEGridView`): exact 72px per notch
        assert!((CapCutScrollState::wheel_scroll_delta(MAIN_HOME_SCROLL_CONFIG, egui::MouseWheelUnit::Line, -1.0, 596.0) - 72.0).abs() < 1e-4);
        assert!((CapCutScrollState::wheel_scroll_delta(MAIN_HOME_SCROLL_CONFIG, egui::MouseWheelUnit::Line, 1.0, 596.0) + 72.0).abs() < 1e-4);
    }

    #[test]
    fn scrollbar_thumb_geometry_matches_capcut_sidebar_and_main_live_dumps() {
        // Sidebar REA dump: viewport=272, contentH=612, contentY=13 -> y=7.6928, h=119.1111
        let (y_rel, h) = CapCutScrollState::scrollbar_thumb_geometry(272.0, 612.0, 13.0);
        assert!((h - 119.1111).abs() < 0.01, "expected 119.1111, got {h}");
        assert!((y_rel - 7.6928).abs() < 0.01, "expected 7.6928, got {y_rel}");

        // Main Home REA dump: viewport=596, contentH=854, relY=55 -> y≈40.13, h≈413.18
        let (main_y, main_h) = CapCutScrollState::scrollbar_thumb_geometry(596.0, 854.0, 55.0);
        assert!((main_h - 413.18).abs() < 0.05, "expected 413.18, got {main_h}");
        assert!((main_y - 40.13).abs() < 0.05, "expected 40.13, got {main_y}");
    }

    #[test]
    fn wheel_activates_scrollbar_on_main_home_but_not_on_sidebar() {
        let sidebar_vp = Rect::from_min_size(Pos2::new(16.0, 209.0), Vec2::new(180.0, 272.0));
        let sidebar_sb = Rect::from_min_max(Pos2::new(186.0, 209.0), Pos2::new(196.0, 481.0));
        let mut sidebar = CapCutScrollState::default();
        sidebar.step_frame(
            SIDEBAR_SCROLL_CONFIG,
            sidebar_vp,
            sidebar_sb,
            612.0,
            false,
            ScrollFrameInput {
                now: 1.0,
                dt: 0.016,
                focused: true,
                pointer_pos: Some(Pos2::new(100.0, 320.0)),
                primary_pressed: false,
                primary_down: false,
                secondary_pressed: false,
                secondary_down: false,
                wheel_dy: 90.0,
                allow_primary_content_drag: true,
            },
        );
        assert!((sidebar.scroll_y - 90.0).abs() < 1e-3);
        assert_eq!(sidebar.sb_opacity, 0.0);

        let main_vp = Rect::from_min_size(Pos2::new(240.0, 44.0), Vec2::new(928.0, 596.0));
        let main_sb = Rect::from_min_size(Pos2::new(1124.0, 44.0), Vec2::new(10.0, 596.0));
        let mut main = CapCutScrollState::default();
        let mut t = 1.0;
        main.step_frame(
            MAIN_HOME_SCROLL_CONFIG,
            main_vp,
            main_sb,
            854.0,
            false,
            ScrollFrameInput {
                now: t,
                dt: 0.016,
                focused: true,
                pointer_pos: Some(Pos2::new(600.0, 320.0)),
                primary_pressed: false,
                primary_down: false,
                secondary_pressed: false,
                secondary_down: false,
                wheel_dy: 72.0,
                allow_primary_content_drag: true,
            },
        );
        // Scrollbar immediately activates to 0.75 on main Home wheel scroll
        assert!((main.sb_opacity - 0.75).abs() < 1e-4);
        // Simulate glide to completion (~200ms) -> lands at exact 72.0px
        for _ in 0..20 {
            t += 0.016;
            main.step_frame(
                MAIN_HOME_SCROLL_CONFIG,
                main_vp,
                main_sb,
                854.0,
                false,
                ScrollFrameInput {
                    now: t,
                    dt: 0.016,
                    focused: true,
                    pointer_pos: Some(Pos2::new(600.0, 320.0)),
                    primary_pressed: false,
                    primary_down: false,
                    secondary_pressed: false,
                    secondary_down: false,
                    wheel_dy: 0.0,
                    allow_primary_content_drag: true,
                },
            );
        }
        assert!((main.scroll_y - 72.0).abs() < 0.01, "expected 72.0, got {}", main.scroll_y);
    }

    #[test]
    fn unpressed_cursor_movement_never_drags_after_release_or_focus_loss() {
        let vp = Rect::from_min_size(Pos2::new(16.0, 209.0), Vec2::new(180.0, 272.0));
        let sb = Rect::from_min_max(Pos2::new(186.0, 209.0), Pos2::new(196.0, 481.0));
        let mut s = CapCutScrollState::default();

        // Start secondary drag inside sidebar
        s.step_frame(
            SIDEBAR_SCROLL_CONFIG,
            vp,
            sb,
            612.0,
            false,
            ScrollFrameInput {
                now: 1.0,
                dt: 0.016,
                focused: true,
                pointer_pos: Some(Pos2::new(100.0, 350.0)),
                primary_pressed: false,
                primary_down: false,
                secondary_pressed: true,
                secondary_down: true,
                wheel_dy: 0.0,
                allow_primary_content_drag: true,
            },
        );
        s.step_frame(
            SIDEBAR_SCROLL_CONFIG,
            vp,
            sb,
            612.0,
            false,
            ScrollFrameInput {
                now: 1.016,
                dt: 0.016,
                focused: true,
                pointer_pos: Some(Pos2::new(100.0, 300.0)),
                primary_pressed: false,
                primary_down: false,
                secondary_pressed: false,
                secondary_down: true,
                wheel_dy: 0.0,
                allow_primary_content_drag: true,
            },
        );
        assert!(s.drag_active);
        let y_after_drag = s.scroll_y;
        assert!(y_after_drag > 0.0);

        // Simulate focus loss / button no longer physically held while moving cursor over Create project
        s.step_frame(
            SIDEBAR_SCROLL_CONFIG,
            vp,
            sb,
            612.0,
            false,
            ScrollFrameInput {
                now: 1.032,
                dt: 0.016,
                focused: false,
                pointer_pos: Some(Pos2::new(700.0, 150.0)),
                primary_pressed: false,
                primary_down: false,
                secondary_pressed: false,
                secondary_down: false,
                wheel_dy: 0.0,
                allow_primary_content_drag: true,
            },
        );
        assert!(!s.drag_active);
        assert!(s.drag_origin_y.is_none());
        // Stop any residual velocity and verify unpressed cursor sweeps do not move scroll_y
        s.velocity_y = 0.0;
        let locked_y = s.scroll_y;
        s.step_frame(
            SIDEBAR_SCROLL_CONFIG,
            vp,
            sb,
            612.0,
            false,
            ScrollFrameInput {
                now: 1.1,
                dt: 0.016,
                focused: true,
                pointer_pos: Some(Pos2::new(700.0, 420.0)),
                primary_pressed: false,
                primary_down: false,
                secondary_pressed: false,
                secondary_down: false,
                wheel_dy: 0.0,
                allow_primary_content_drag: true,
            },
        );
        assert_eq!(s.scroll_y, locked_y);
    }

    #[test]
    fn scrollbar_opacity_matches_qt_basic_scrollbar_timing() {
        let mut s = CapCutScrollState::default();
        assert_eq!(s.sb_opacity, 0.0);

        assert!(!s.update_scrollbar_opacity(true, 1.0));
        assert!((s.sb_opacity - 0.75).abs() < 1e-4);

        assert!(s.update_scrollbar_opacity(false, 1.0));
        assert!((s.sb_opacity - 0.75).abs() < 1e-4);
        assert!(s.update_scrollbar_opacity(false, 1.40));
        assert!((s.sb_opacity - 0.75).abs() < 1e-4);

        assert!(s.update_scrollbar_opacity(false, 1.55));
        assert!((s.sb_opacity - 0.375).abs() < 1e-3);

        assert!(!s.update_scrollbar_opacity(false, 1.66));
        assert_eq!(s.sb_opacity, 0.0);
    }

    #[test]
    fn clicking_my_space_switches_to_cloud_space_view_and_loads_textures() {
        let ctx = egui::Context::default();
        let mut account = AccountSummary::default();
        let mut active_nav = SidebarNavItem::Home;
        let mut more_tools_expanded = true;
        let mut spaces_expanded = true;
        let mut promo_slide = 0usize;
        let mut home_state = HomeWorkspaceState::default();
        // Scroll sidebar to bottom so "My Space" is inside the visible nav viewport.
        home_state.sidebar_scroll.scroll_y = 320.0;
        let suite_textures = SuiteTextures::default();
        let mut sidebar_icons = SidebarIconTextures::load(&ctx);
        let mut cleartype_text = ClearTypeTextCache::default();

        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1168.0, 648.0));
        let workspace_rect = Rect::from_min_max(Pos2::new(0.0, 42.0), Pos2::new(1168.0, 648.0));

        let mut run_frame = |events: Vec<egui::Event>, time: f64| {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                focused: true,
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                ui.scope_builder(egui::UiBuilder::new().max_rect(workspace_rect), |ui| {
                    show_workspace(
                        ui,
                        &mut account,
                        &mut active_nav,
                        &mut more_tools_expanded,
                        &mut spaces_expanded,
                        &mut promo_slide,
                        &mut home_state,
                        &suite_textures,
                        &mut sidebar_icons,
                        &mut cleartype_text,
                        None,
                    );
                });
            });
            out.textures_delta.clear();
        };

        // Prime layout, then move + press + release over "My Space" (x=90, y=442).
        let pt = Pos2::new(90.0, 442.0);
        run_frame(vec![], 0.0);
        run_frame(vec![egui::Event::PointerMoved(pt)], 0.016);
        run_frame(
            vec![egui::Event::PointerButton {
                pos: pt,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            0.032,
        );
        run_frame(
            vec![egui::Event::PointerButton {
                pos: pt,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            }],
            0.048,
        );
        // Next frame renders `show_cloud_space_page` cleanly and caches the animation textures.
        run_frame(vec![], 0.064);
        drop(run_frame);
        assert_eq!(active_nav, SidebarNavItem::PersonalSpace);
        assert!(format!("{:?}", home_state.cloud_space_textures).contains("loaded: true"));
    }

    #[test]
    fn sticky_create_banner_matches_capcut_threshold_and_300ms_fade_in() {
        let mut s = StickyCreateBannerState::default();
        // Images 1..3: scroll_y = 0, 72, 125, 144, 172 -> hidden (`scroll_y + 88 <= 260`)
        for sy in [0.0, 72.0, 125.0, 144.0, 172.0] {
            let (vis, op, rep) = s.step(sy, 1.0);
            assert!(!vis && op == 0.0 && !rep, "should stay hidden at scroll_y={sy}");
        }
        // Image 4: crosses threshold (`scroll_y > 172`) -> becomes visible and fades 0 -> 1 over 300ms
        let (vis0, op0, rep0) = s.step(173.0, 2.0);
        assert!(vis0 && op0 == 0.0 && rep0);
        let (vis_mid, op_mid, rep_mid) = s.step(216.0, 2.15);
        assert!(vis_mid && (op_mid - 0.5).abs() < 1e-3 && rep_mid);
        let (vis_done, op_done, rep_done) = s.step(258.0, 2.30);
        assert!(vis_done && (op_done - 1.0).abs() < 1e-4 && !rep_done);

        // Scrolling back up past 172 hides immediately so it never stacks over the 144px banner
        let (vis_up, op_up, rep_up) = s.step(160.0, 2.5);
        assert!(!vis_up && op_up == 0.0 && !rep_up);
    }

    #[test]
    fn projects_view_mode_dropdown_switches_between_grid_and_list_modes() {
        let ctx = egui::Context::default();
        let mut account = AccountSummary::default();
        let mut active_nav = SidebarNavItem::Home;
        let mut more_tools_expanded = true;
        let mut spaces_expanded = true;
        let mut promo_slide = 0usize;
        let mut home_state = HomeWorkspaceState::default();
        // Scroll main Home to bottom so Projects toolbar is visible at y=424..448
        home_state.main_scroll.scroll_y = 258.0;
        let suite_textures = SuiteTextures::default();
        let mut sidebar_icons = SidebarIconTextures::load(&ctx);
        let mut cleartype_text = ClearTypeTextCache::default();
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1168.0, 648.0));
        let workspace_rect = Rect::from_min_max(Pos2::new(0.0, 42.0), Pos2::new(1168.0, 648.0));

        let mut click_at = |pt: Pos2, base_t: f64| {
            for (dt, ev) in [
                (0.0, egui::Event::PointerMoved(pt)),
                (
                    0.016,
                    egui::Event::PointerButton {
                        pos: pt,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::NONE,
                    },
                ),
                (
                    0.032,
                    egui::Event::PointerButton {
                        pos: pt,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: egui::Modifiers::NONE,
                    },
                ),
            ] {
                let input = egui::RawInput {
                    screen_rect: Some(screen),
                    time: Some(base_t + dt),
                    focused: true,
                    events: vec![ev],
                    ..Default::default()
                };
                let mut out = ctx.run_ui(input, |ui| {
                    ui.scope_builder(egui::UiBuilder::new().max_rect(workspace_rect), |ui| {
                        show_workspace(
                            ui,
                            &mut account,
                            &mut active_nav,
                            &mut more_tools_expanded,
                            &mut spaces_expanded,
                            &mut promo_slide,
                            &mut home_state,
                            &suite_textures,
                            &mut sidebar_icons,
                            &mut cleartype_text,
                            None,
                        );
                    });
                });
                out.textures_delta.clear();
            }
            (home_state.project_view_menu_open, home_state.project_list_mode)
        };

        // Click [Grid ▾] at (906, 436) -> opens dropdown menu
        let (menu_open, list_mode) = click_at(Pos2::new(906.0, 436.0), 0.1);
        assert!(menu_open && !list_mode);

        // Click "List" row at (910, 494) -> switches to List mode & closes menu
        let (menu_open2, list_mode2) = click_at(Pos2::new(910.0, 494.0), 0.3);
        assert!(!menu_open2 && list_mode2);
    }

    #[test]
    fn promo_carousel_auto_advances_pauses_on_hover_and_restarts_on_exit() {
        let mut carousel = PromoCarouselState::default();
        let mut slide = 0usize;

        // Starts timer at t=0.0, stays on slide 0 before 5.0s
        let (p0, wake0) = carousel.step(&mut slide, 2, 0.0, false);
        assert_eq!(slide, 0);
        assert_eq!(p0, 1.0);
        assert!(wake0.is_some_and(|w| (w - 5.0).abs() < 0.01));

        let (_, _) = carousel.step(&mut slide, 2, 4.9, false);
        assert_eq!(slide, 0);

        // Auto-advances to slide 1 at t=5.0s with active slide transition
        let (p1, wake1) = carousel.step(&mut slide, 2, 5.0, false);
        assert_eq!(slide, 1);
        assert!(p1 < 0.1);
        assert_eq!(wake1, Some(0.0));

        // Transition finishes after 0.28s
        let (p_done, _) = carousel.step(&mut slide, 2, 5.3, false);
        assert_eq!(p_done, 1.0);

        // Hovering pauses auto-roll indefinitely (even past +10s)
        let (_, wake_hov) = carousel.step(&mut slide, 2, 16.0, true);
        assert_eq!(slide, 1);
        assert_eq!(wake_hov, None);

        // Exiting hover restarts 5.0s timer from exit time (16.0s -> next roll at 21.0s)
        let (_, wake_exit) = carousel.step(&mut slide, 2, 16.0, false);
        assert_eq!(slide, 1);
        assert!(wake_exit.is_some_and(|w| (w - 5.0).abs() < 0.01));
        let (_, _) = carousel.step(&mut slide, 2, 20.9, false);
        assert_eq!(slide, 1);
        let (_, _) = carousel.step(&mut slide, 2, 21.0, false);
        assert_eq!(slide, 0);
    }
}
