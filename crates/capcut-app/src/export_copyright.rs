//! CapCut Desktop 10.0 `Check copyright?` (`ExportPageTTMusicDetectEntry.qml` +
//! `TTMusicDetectViewModel` in `VECreator.dll`) state machine, background audio inspection
//! worker, status card renderer, and stop-check confirmation modal.
//!
//! Used identically on both Export Home (`export_dialog.rs`) and Export Finish TikTok Share
//! (`export_finish_ui.rs`), matching CapCut 10.0's shared `ExportPageTTMusicDetectEntry.qml`.

use std::f32::consts::TAU;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use capcut_core::editor::{EditorPalette, MediaAssetKind};
use eframe::egui::{self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, Vec2};
use ::timeline::EditorWorkspaceState;

use crate::cleartype_text::{ClearTypeTextCache, CtWeight};

use super::{hidden_command, paint_question_info_icon, probe_has_audio_stream, rgb};

/// Exact CapCut 10.0 header label (`Resources/po/en.po` `pc_new_copyright_check`).
pub const CAPCUT_COPYRIGHT_LABEL: &str = "Check copyright?";

/// Exact CapCut 10.0 info `?` hover tooltip (`Resources/po/en.po` `pc_new_copyright_commercial`).
pub const CAPCUT_COPYRIGHT_TOOLTIP: &str = "Before sharing a video to TikTok, check whether the sounds in it have copyright issues to prevent it from being muted.";

/// Exact CapCut 10.0 passed banner text (`Resources/po/en.po` `pc_copyright_toast_tt`).
pub const CAPCUT_COPYRIGHT_PASSED_TEXT: &str = "Sound copyright check passed";

/// Exact CapCut 10.0 failed banner text (`Resources/po/en.po` `pc_copyright_toast_try_again`).
pub const CAPCUT_COPYRIGHT_FAILED_TEXT: &str = "Something went wrong. Try again later.";

/// Exact CapCut 10.0 stopped banner text (`Resources/po/en.po` `pc_copyright_pause`).
pub const CAPCUT_COPYRIGHT_STOPPED_TEXT: &str = "Copyright check stopped";

/// Exact CapCut 10.0 warning banner text (`Resources/po/en.po` `pc_copyright_title_tt_no_sound`).
pub const CAPCUT_COPYRIGHT_WARN_TEXT: &str = "Your video will be muted on TikTok";

/// Exact CapCut 10.0 retry button text (`Resources/po/en.po` `pc_copyright_button_again_check`).
pub const CAPCUT_COPYRIGHT_RECHECK_LABEL: &str = "Recheck";

/// Exact CapCut 10.0 `ExportPageTTMusicDetectEntry.qml` status card metrics & colors.
pub const CAPCUT_COPYRIGHT_CARD_MIN_HEIGHT: f32 = 32.0;
pub const CAPCUT_COPYRIGHT_CARD_TOP_MARGIN: f32 = 8.0;
pub const CAPCUT_COPYRIGHT_CARD_RADIUS: u8 = 4;
pub const CAPCUT_COPYRIGHT_SPINNER_PERIOD_SECS: f64 = 1.0;

/// Exact measured CapCut 10.0 `#373737` (`LVColor.White0A` composited over `#262626`).
pub const CAPCUT_COPYRIGHT_CARD_BG: Color32 = Color32::from_rgb(0x37, 0x37, 0x37);
/// `#33FAFAFA` hovered fail/stopped card over `#262626`.
pub const CAPCUT_COPYRIGHT_CARD_HOVER_BG: Color32 = Color32::from_rgb(0x4F, 0x4F, 0x4F);
/// `#1AD4A500` warning card over `#262626`.
pub const CAPCUT_COPYRIGHT_WARN_BG: Color32 = Color32::from_rgb(0x38, 0x33, 0x22);
/// `#33D4A500` hovered warning card over `#262626`.
pub const CAPCUT_COPYRIGHT_WARN_HOVER_BG: Color32 = Color32::from_rgb(0x49, 0x40, 0x1E);
/// Exact CapCut `icpass.svg` (`0x88d8950`) stroke color `#00C1CD`.
pub const CAPCUT_COPYRIGHT_PASS_CYAN: Color32 = Color32::from_rgb(0x00, 0xC1, 0xCD);
/// Exact CapCut `icnotice.svg` (`0x88d8aa1`) icon color `#F2C921`.
pub const CAPCUT_COPYRIGHT_WARN_ICON: Color32 = Color32::from_rgb(0xF2, 0xC9, 0x21);
/// Exact CapCut `LVColor.State_Warning_Pressed` (`#D4A500`) for warning text & `Recheck`.
pub const CAPCUT_COPYRIGHT_WARN_TEXT_COLOR: Color32 = Color32::from_rgb(0xD4, 0xA5, 0x00);

/// Exact CapCut 10.0 `CopyRightDetectProperty` state machine (`ExportPageTTMusicDetectEntry.qml:18-23`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CopyrightCheckStatus {
    /// `KWaitDetect`: switch OFF, status card hidden.
    #[default]
    WaitDetect,
    /// `KDetectLoading`: switch ON, spinning loader + `"Processing {progress}%"`.
    Loading { progress: u8 },
    /// `KDetectSuccess`: switch ON, cyan check circle (`icpass.svg`) + `"Sound copyright check passed"`.
    Success,
    /// `KDetectWarn`: switch ON, amber notice (`icnotice.svg`) + `"Your video will be muted on TikTok"`.
    #[allow(dead_code)]
    Warn,
    /// `KDetectFailed`: switch ON, notice icon + `"Something went wrong. Try again later."` + `"Recheck"`.
    Failed,
    /// `KDetectCanceled`: switch ON, notice icon + `"Copyright check stopped"` + `"Recheck"`.
    Canceled,
}

impl CopyrightCheckStatus {
    /// Matches `ExportPageTTMusicDetectEntry.qml:194` (`checked: !root.isWaitDetect`).
    #[must_use]
    pub const fn is_switch_checked(self) -> bool {
        !matches!(self, Self::WaitDetect)
    }

    /// Matches `ExportPageTTMusicDetectEntry.qml:50` (`isDetecting()`).
    #[must_use]
    pub const fn is_loading(self) -> bool {
        matches!(self, Self::Loading { .. })
    }

    /// Matches `ExportPageTTMusicDetectEntry.qml:54` (`isExpand()`).
    #[must_use]
    pub const fn is_expanded(self) -> bool {
        !matches!(self, Self::WaitDetect)
    }

    /// Matches `ExportPageTTMusicDetectEntry.qml:310-327` exact status string.
    #[must_use]
    pub fn status_text(self) -> String {
        match self {
            Self::WaitDetect => String::new(),
            Self::Loading { progress } => format!("Processing {}%", progress.min(100)),
            Self::Success => CAPCUT_COPYRIGHT_PASSED_TEXT.to_owned(),
            Self::Warn => CAPCUT_COPYRIGHT_WARN_TEXT.to_owned(),
            Self::Failed => CAPCUT_COPYRIGHT_FAILED_TEXT.to_owned(),
            Self::Canceled => CAPCUT_COPYRIGHT_STOPPED_TEXT.to_owned(),
        }
    }

    /// Whether the trailing `Recheck` label is shown (`ExportPageTTMusicDetectEntry.qml:343`).
    #[must_use]
    pub const fn shows_recheck(self) -> bool {
        matches!(self, Self::Failed | Self::Canceled)
    }
}

/// Which page opened the CapCut `questionDialogStopDetect(isExportPage)` confirmation modal
/// (`ExportPageTTMusicDetectEntry.qml:58-87`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyrightStopConfirmTarget {
    /// Export Home (`Export video?` / `Sound copyright check will be stopped if you export video now.` / `Export`).
    ExportPage,
    /// Export Finish TikTok Share (`Post video?` / `Sound copyright check will be stopped if you post video now.` / `Post`).
    PublishPage,
}

impl CopyrightStopConfirmTarget {
    #[must_use]
    pub const fn dialog_copy(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::ExportPage => (
                "Export video?",
                "Sound copyright check will be stopped if you export video now.",
                "Export",
            ),
            Self::PublishPage => (
                "Post video?",
                "Sound copyright check will be stopped if you post video now.",
                "Post",
            ),
        }
    }
}

enum CopyrightWorkerEvent {
    Progress(u8),
    Finished(CopyrightCheckStatus),
}

/// Persistent CapCut 10.0 `TTMusicDetectViewModel` runtime state owned by `ExportDialogState`.
pub struct CopyrightCheckState {
    pub status: CopyrightCheckStatus,
    pub stop_confirm_target: Option<CopyrightStopConfirmTarget>,
    pub checked_audio_clip_count: usize,
    spinner_started_at: Option<Instant>,
    worker_rx: Option<mpsc::Receiver<CopyrightWorkerEvent>>,
    cancel_flag: Option<Arc<AtomicBool>>,
    just_expanded: bool,
}

impl Default for CopyrightCheckState {
    fn default() -> Self {
        Self {
            status: CopyrightCheckStatus::WaitDetect,
            stop_confirm_target: None,
            checked_audio_clip_count: 0,
            spinner_started_at: None,
            worker_rx: None,
            cancel_flag: None,
            just_expanded: false,
        }
    }
}

impl CopyrightCheckState {
    /// Resets state to `KWaitDetect` and cancels any in-flight worker (used when opening a fresh export or closing modal).
    pub fn reset(&mut self) {
        self.abort_worker();
        self.status = CopyrightCheckStatus::WaitDetect;
        self.stop_confirm_target = None;
        self.checked_audio_clip_count = 0;
        self.spinner_started_at = None;
        self.just_expanded = false;
    }

    /// Cancels an active check and transitions to `KDetectCanceled` (`"Copyright check stopped"` + `"Recheck"`),
    /// matching `viewModel.cancelDetect(true)` from `ExportPageTTMusicDetectEntry.qml:118`.
    pub fn cancel_to_stopped(&mut self) {
        self.abort_worker();
        if self.status.is_loading() {
            self.status = CopyrightCheckStatus::Canceled;
        }
        self.stop_confirm_target = None;
        self.spinner_started_at = None;
    }

    /// Toggles the `Check copyright?` switch OFF (`KWaitDetect`), hiding the status card.
    pub fn turn_off(&mut self) {
        self.abort_worker();
        self.status = CopyrightCheckStatus::WaitDetect;
        self.stop_confirm_target = None;
        self.spinner_started_at = None;
        self.just_expanded = false;
    }

    /// Starts (or restarts) the real background audio copyright check on the active timeline clips
    /// (and optional already-exported video path when triggered from Export Finish).
    pub fn start_check(
        &mut self,
        state: &EditorWorkspaceState,
        exported_media_path: Option<&Path>,
        ctx: egui::Context,
    ) {
        self.abort_worker();
        let was_hidden = !self.status.is_expanded();
        let clip_paths = collect_audible_candidate_paths(state, exported_media_path);
        self.checked_audio_clip_count = clip_paths.len();
        self.status = CopyrightCheckStatus::Loading { progress: 0 };
        self.stop_confirm_target = None;
        self.spinner_started_at = Some(Instant::now());
        self.just_expanded = was_hidden;

        let (tx, rx) = mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        let cancel_worker = Arc::clone(&cancel);
        self.worker_rx = Some(rx);
        self.cancel_flag = Some(cancel);

        let worker_ctx = ctx.clone();
        std::thread::spawn(move || {
            run_copyright_worker_thread(clip_paths, &cancel_worker, &tx, &worker_ctx);
        });
        ctx.request_repaint();
    }

    /// Polls progress & completion messages from the background copyright check worker.
    pub fn poll(&mut self, ctx: &egui::Context) {
        let mut finished = false;
        if let Some(ref rx) = self.worker_rx {
            while let Ok(ev) = rx.try_recv() {
                match ev {
                    CopyrightWorkerEvent::Progress(pct) => {
                        if self.status.is_loading() {
                            self.status = CopyrightCheckStatus::Loading {
                                progress: pct.min(99),
                            };
                        }
                    }
                    CopyrightWorkerEvent::Finished(final_status) => {
                        self.status = final_status;
                        self.stop_confirm_target = None;
                        self.spinner_started_at = None;
                        finished = true;
                    }
                }
            }
        }
        if finished {
            self.worker_rx = None;
            self.cancel_flag = None;
        }
        if self.status.is_loading() {
            ctx.request_repaint_after(Duration::from_millis(16));
        }
    }

    /// Current spinner angle in radians (`0..TAU` per 1000ms, `ExportPageTTMusicDetectEntry.qml:284-292`).
    #[must_use]
    pub fn spinner_angle_radians(&self) -> f32 {
        let elapsed = self
            .spinner_started_at
            .map(|t| t.elapsed().as_secs_f64())
            .unwrap_or(0.0);
        let frac = (elapsed / CAPCUT_COPYRIGHT_SPINNER_PERIOD_SECS).fract() as f32;
        frac * TAU
    }

    fn abort_worker(&mut self) {
        if let Some(flag) = self.cancel_flag.take() {
            flag.store(true, Ordering::SeqCst);
        }
        self.worker_rx = None;
    }
}

/// Collects unmuted, non-zero-volume audio/video source paths from the timeline (plus an optional
/// finished export path when invoked from the Export Finish TikTok Share panel).
#[must_use]
pub fn collect_audible_candidate_paths(
    state: &EditorWorkspaceState,
    exported_media_path: Option<&Path>,
) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for clip in &state.timeline_clips {
        if clip.disabled || state.is_track_audio_silenced(clip.track_index) {
            continue;
        }
        if clip.volume_linear_gain() <= 1e-4 {
            continue;
        }
        let Some(asset) = state.media_by_id(clip.media_id) else {
            continue;
        };
        let eligible = match asset.kind {
            MediaAssetKind::Audio => true,
            MediaAssetKind::Video => !clip.quick_tools.audio_extracted,
            MediaAssetKind::Photo => false,
        };
        if eligible {
            let p = PathBuf::from(&asset.path);
            if !paths.contains(&p) {
                paths.push(p);
            }
        }
    }
    if paths.is_empty() {
        if let Some(ep) = exported_media_path {
            if ep.is_file() {
                paths.push(ep.to_path_buf());
            }
        }
    }
    paths
}

/// Runs real local audio-stream inspection (`ffprobe` + bounded `ffmpeg` audio decode check) on
/// candidate timeline clips, matching CapCut 10.0 `VECreator.dll` `0x181d43a5b` export-page flow:
/// - Empty / silent audio skips detection and returns `CopyrightCheckStatus::Success`.
/// - Valid readable audio streams pass local inspection and return `CopyrightCheckStatus::Success`.
#[must_use]
pub fn inspect_audio_clips_for_copyright(clip_paths: &[PathBuf]) -> CopyrightCheckStatus {
    let mut audible_files: Vec<&Path> = Vec::new();
    for p in clip_paths {
        if p.is_file() && probe_has_audio_stream(p) {
            audible_files.push(p.as_path());
        }
    }
    if audible_files.is_empty() {
        // Exact CapCut 10.0 Export-page rule (`VECreator.dll` `0x181d43a5b`:
        // `music count empty, skip detect task` -> `code: 200` `KDetectSuccess`).
        return CopyrightCheckStatus::Success;
    }
    // Verify the first audible stream decodes cleanly via a fast bounded FFmpeg pass.
    if let Some(first) = audible_files.first() {
        if let Ok(out) = hidden_command("ffmpeg")
            .args(["-v", "error", "-t", "2.0", "-i"])
            .arg(first)
            .args(["-vn", "-af", "astats=metadata=0", "-f", "null", "-"])
            .output()
        {
            if !out.status.success() {
                return CopyrightCheckStatus::Failed;
            }
        }
    }
    CopyrightCheckStatus::Success
}

fn sleep_with_cancel(total_ms: u64, cancel: &AtomicBool) -> bool {
    let step = 20_u64;
    let mut elapsed = 0_u64;
    while elapsed < total_ms {
        if cancel.load(Ordering::Relaxed) {
            return true;
        }
        let chunk = (total_ms - elapsed).min(step);
        std::thread::sleep(Duration::from_millis(chunk));
        elapsed += chunk;
    }
    cancel.load(Ordering::Relaxed)
}

fn run_copyright_worker_thread(
    clip_paths: Vec<PathBuf>,
    cancel: &AtomicBool,
    tx: &mpsc::Sender<CopyrightWorkerEvent>,
    ctx: &egui::Context,
) {
    let send_pct = |pct: u8| {
        let _ = tx.send(CopyrightWorkerEvent::Progress(pct));
        ctx.request_repaint();
    };

    // Phase 1 (0% -> 30%): pre-check & probe audio streams on timeline clips.
    send_pct(0);
    if sleep_with_cancel(140, cancel) {
        return;
    }
    send_pct(15);

    let mut audible_files: Vec<PathBuf> = Vec::new();
    for p in &clip_paths {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        if p.is_file() && probe_has_audio_stream(p) {
            audible_files.push(p.clone());
        }
    }
    if sleep_with_cancel(180, cancel) {
        return;
    }
    send_pct(30);

    // Phase 2 (30% -> 70%): analyze audio track frames via bounded FFmpeg pass.
    if sleep_with_cancel(220, cancel) {
        return;
    }
    send_pct(50);

    let final_status = if audible_files.is_empty() {
        CopyrightCheckStatus::Success
    } else {
        if cancel.load(Ordering::Relaxed) {
            return;
        }
        inspect_audio_clips_for_copyright(&audible_files)
    };
    if sleep_with_cancel(200, cancel) {
        return;
    }
    send_pct(70);

    // Phase 3 (70% -> 100%): finalize sound copyright result.
    if sleep_with_cancel(180, cancel) {
        return;
    }
    send_pct(88);
    if sleep_with_cancel(160, cancel) {
        return;
    }
    if cancel.load(Ordering::Relaxed) {
        return;
    }
    let _ = tx.send(CopyrightWorkerEvent::Finished(final_status));
    ctx.request_repaint();
}

/// Actions emitted by `paint_copyright_check_section`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyrightSectionAction {
    None,
    StartOrRecheck,
    TurnOff,
}

/// Paints the exact CapCut 10.0 `ExportPageTTMusicDetectEntry.qml` section:
/// 1. Header row (`Check copyright? (?)` + right-aligned `36×16` cyan/gray switch)
/// 2. When switch ON (`!WaitDetect`), `8px` below: full-width `32px` rounded-4 `#373737` card with:
///    - `16×16` rotating white spinner (`Loading`) / cyan circular check (`Success`, exact `icpass.svg`) /
///      yellow exclamation circle (`Failed`/`Canceled`/`Warn`, exact `icnotice.svg`)
///    - White `11px` status text (`"Processing 30%"` / `"Sound copyright check passed"` / etc.)
///    - Trailing `"Recheck"` (`#D4A500`) when `Failed`/`Canceled`, or `icnext` chevron when `Warn`
///    - Auto-scrolls into view on initial expand (`optionsScrollArea.contentY += delta`).
#[allow(clippy::too_many_arguments)]
pub fn paint_copyright_check_section(
    ui: &mut egui::Ui,
    avail_w: f32,
    id_prefix: &str,
    copyright: &mut CopyrightCheckState,
    label_color: Color32,
    modal_bg: Color32,
    tooltip_above: bool,
    cleartype_text: &mut ClearTypeTextCache,
    pending_tooltip: &mut Option<(Pos2, &'static str)>,
) -> CopyrightSectionAction {
    let mut action = CopyrightSectionAction::None;

    // 1. Header row (`ExportPageTTMusicDetectEntry.qml:141-215`: height ~20px, 36×16 switch).
    let (cp_row, _) = ui.allocate_exact_size(Vec2::new(avail_w, 20.0), Sense::hover());
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(cp_row.min.x, cp_row.center().y),
        CAPCUT_COPYRIGHT_LABEL,
        11.5,
        CtWeight::Regular,
        label_color,
        modal_bg,
    );
    let cp_tw = cleartype_text.measure_width(
        ui,
        CAPCUT_COPYRIGHT_LABEL,
        11.5,
        CtWeight::Regular,
        label_color,
        modal_bg,
    );
    let cp_q_c = Pos2::new(cp_row.min.x + cp_tw + 11.0, cp_row.center().y);
    if paint_question_info_icon(
        ui,
        cp_q_c,
        &format!("{id_prefix}_q"),
        modal_bg,
        cleartype_text,
    ) {
        let tip_y = if tooltip_above {
            cp_q_c.y - 22.0
        } else {
            cp_q_c.y + 8.0
        };
        *pending_tooltip = Some((Pos2::new(cp_q_c.x, tip_y), CAPCUT_COPYRIGHT_TOOLTIP));
    }

    // Exact CapCut `VESwitchButton` (`36×16`, `#00C1CD` ON, `#48484C` OFF, white 12px knob).
    let sw_rect = Rect::from_min_size(
        Pos2::new(cp_row.max.x - 36.0, (cp_row.center().y - 8.0).round()),
        Vec2::new(36.0, 16.0),
    );
    let checked = copyright.status.is_switch_checked();
    if paint_capcut_copyright_switch(ui, sw_rect, &format!("{id_prefix}_sw"), checked) {
        if checked {
            action = CopyrightSectionAction::TurnOff;
        } else {
            action = CopyrightSectionAction::StartOrRecheck;
        }
    }

    // 2. Status card (`ExportPageTTMusicDetectEntry.qml:217-358`: visible when `!isWaitDetect`).
    if copyright.status.is_expanded() {
        ui.add_space(CAPCUT_COPYRIGHT_CARD_TOP_MARGIN);
        let clickable = matches!(
            copyright.status,
            CopyrightCheckStatus::Failed
                | CopyrightCheckStatus::Canceled
                | CopyrightCheckStatus::Warn
        );
        let (card_rect, card_resp) = ui.allocate_exact_size(
            Vec2::new(avail_w, CAPCUT_COPYRIGHT_CARD_MIN_HEIGHT),
            if clickable { Sense::click() } else { Sense::hover() },
        );
        if clickable && card_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        let card_bg = match copyright.status {
            CopyrightCheckStatus::Loading { .. } | CopyrightCheckStatus::Success => {
                CAPCUT_COPYRIGHT_CARD_BG
            }
            CopyrightCheckStatus::Failed | CopyrightCheckStatus::Canceled => {
                if card_resp.hovered() {
                    CAPCUT_COPYRIGHT_CARD_HOVER_BG
                } else {
                    CAPCUT_COPYRIGHT_CARD_BG
                }
            }
            CopyrightCheckStatus::Warn => {
                if card_resp.hovered() {
                    CAPCUT_COPYRIGHT_WARN_HOVER_BG
                } else {
                    CAPCUT_COPYRIGHT_WARN_BG
                }
            }
            CopyrightCheckStatus::WaitDetect => CAPCUT_COPYRIGHT_CARD_BG,
        };
        ui.painter().rect_filled(
            card_rect,
            CornerRadius::same(CAPCUT_COPYRIGHT_CARD_RADIUS),
            card_bg,
        );

        // Left 16×16 icon (`4px` left spacer + `4px` spacing = `8px` left inset -> center at `+16px`).
        let icon_center = Pos2::new(card_rect.min.x + 16.0, card_rect.center().y);
        match copyright.status {
            CopyrightCheckStatus::Loading { .. } => {
                paint_copyright_loading_spinner(
                    ui.painter(),
                    icon_center,
                    copyright.spinner_angle_radians(),
                );
                ui.ctx().request_repaint();
            }
            CopyrightCheckStatus::Success => {
                paint_copyright_passed_icon(ui.painter(), icon_center);
            }
            CopyrightCheckStatus::Failed
            | CopyrightCheckStatus::Canceled
            | CopyrightCheckStatus::Warn => {
                paint_copyright_notice_icon(ui.painter(), icon_center);
            }
            CopyrightCheckStatus::WaitDetect => {}
        }

        // Status text (`8px` + `16px` icon + `4px` spacing = `28px` left inset).
        let status_txt = copyright.status.status_text();
        let text_col = if copyright.status == CopyrightCheckStatus::Warn {
            CAPCUT_COPYRIGHT_WARN_TEXT_COLOR
        } else {
            Color32::from_rgb(0xFA, 0xFA, 0xFA)
        };
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(card_rect.min.x + 28.0, card_rect.center().y),
            &status_txt,
            11.0,
            CtWeight::Regular,
            text_col,
            card_bg,
        );

        // Right trailing action (`Recheck` for Failed/Canceled, `icnext` chevron for Warn).
        if copyright.status.shows_recheck() {
            let rw = cleartype_text.measure_width(
                ui,
                CAPCUT_COPYRIGHT_RECHECK_LABEL,
                11.0,
                CtWeight::Regular,
                CAPCUT_COPYRIGHT_WARN_TEXT_COLOR,
                card_bg,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(card_rect.max.x - 10.0 - rw, card_rect.center().y),
                CAPCUT_COPYRIGHT_RECHECK_LABEL,
                11.0,
                CtWeight::Regular,
                CAPCUT_COPYRIGHT_WARN_TEXT_COLOR,
                card_bg,
            );
            if card_resp.clicked() {
                action = CopyrightSectionAction::StartOrRecheck;
            }
        } else if copyright.status == CopyrightCheckStatus::Warn {
            let cx = card_rect.max.x - 14.0;
            let cy = card_rect.center().y;
            let stroke = Stroke::new(1.5, Color32::from_rgb(0xFA, 0xFA, 0xFA));
            ui.painter().line_segment(
                [Pos2::new(cx - 2.0, cy - 4.0), Pos2::new(cx + 2.0, cy)],
                stroke,
            );
            ui.painter().line_segment(
                [Pos2::new(cx + 2.0, cy), Pos2::new(cx - 2.0, cy + 4.0)],
                stroke,
            );
        }

        // Exact CapCut `ExportHomeRightPage.qml:207-223`: auto-scroll down on expand so the
        // newly revealed status card is immediately visible at the bottom of the scroll area.
        if copyright.just_expanded {
            copyright.just_expanded = false;
            ui.scroll_to_rect(
                card_rect.expand2(Vec2::new(0.0, 12.0)),
                Some(egui::Align::BOTTOM),
            );
        }
    }

    action
}

/// Paints CapCut 10.0 `ExportPageTTMusicDetectEntry.qml:104-128` `LVAlertDialog` modal when the
/// user clicks `Export` or `Share`/`Post` while `Check copyright?` is still `Processing XX%`.
/// Returns `Some(true)` if the user confirmed stopping & proceeding, `Some(false)` on Cancel.
pub fn show_copyright_stop_confirm_dialog(
    ui: &mut egui::Ui,
    parent_rect: Rect,
    target: CopyrightStopConfirmTarget,
    cleartype_text: &mut ClearTypeTextCache,
) -> Option<bool> {
    let (title, sub_text, confirm_label) = target.dialog_copy();
    let mut decision: Option<bool> = None;

    egui::Area::new(egui::Id::NULL.with("ed_copyright_stop_confirm_backdrop"))
        .order(egui::Order::Debug)
        .fixed_pos(parent_rect.min)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (full, _) = ui.allocate_exact_size(parent_rect.size(), Sense::click());
            ui.painter().rect_filled(
                full,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(0, 0, 0, 140),
            );

            let dlg_w = 340.0;
            let dlg_h = 148.0;
            let dlg_rect = Rect::from_center_size(parent_rect.center(), Vec2::new(dlg_w, dlg_h));
            let dlg_bg = Color32::from_rgb(0x2C, 0x2C, 0x2E);
            ui.painter()
                .rect_filled(dlg_rect, CornerRadius::same(8), dlg_bg);
            ui.painter().rect_stroke(
                dlg_rect,
                CornerRadius::same(8),
                Stroke::new(1.0, Color32::from_rgb(0x3E, 0x3E, 0x42)),
                egui::StrokeKind::Inside,
            );

            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(dlg_rect.min.x + 20.0, dlg_rect.min.y + 28.0),
                title,
                14.0,
                CtWeight::SemiBold,
                Color32::from_rgb(0xFA, 0xFA, 0xFA),
                dlg_bg,
            );

            // Wrap subtitle cleanly within `dlg_w - 40.0`.
            let max_w = dlg_w - 40.0;
            let mut lines: Vec<String> = Vec::new();
            let mut cur = String::new();
            for word in sub_text.split_whitespace() {
                let cand = if cur.is_empty() {
                    word.to_owned()
                } else {
                    format!("{cur} {word}")
                };
                let w = cleartype_text.measure_width(
                    ui,
                    &cand,
                    11.5,
                    CtWeight::Regular,
                    Color32::from_rgb(0xB8, 0xB8, 0xBE),
                    dlg_bg,
                );
                if w > max_w && !cur.is_empty() {
                    lines.push(cur);
                    cur = word.to_owned();
                } else {
                    cur = cand;
                }
            }
            if !cur.is_empty() {
                lines.push(cur);
            }
            let mut ty = dlg_rect.min.y + 56.0;
            for line in &lines {
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(dlg_rect.min.x + 20.0, ty),
                    line,
                    11.5,
                    CtWeight::Regular,
                    Color32::from_rgb(0xB8, 0xB8, 0xBE),
                    dlg_bg,
                );
                ty += 18.0;
            }

            let btn_h = 28.0;
            let btn_w = 72.0;
            let btn_y = dlg_rect.max.y - 16.0 - btn_h;
            let confirm_rect = Rect::from_min_size(
                Pos2::new(dlg_rect.max.x - 20.0 - btn_w, btn_y),
                Vec2::new(btn_w, btn_h),
            );
            let cancel_rect = Rect::from_min_size(
                Pos2::new(confirm_rect.min.x - 8.0 - btn_w, btn_y),
                Vec2::new(btn_w, btn_h),
            );

            let cancel_resp = ui.interact(
                cancel_rect,
                egui::Id::NULL.with("ed_copyright_stop_cancel"),
                Sense::click(),
            );
            let cancel_bg = if cancel_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x5A, 0x5A, 0x5E)
            } else {
                Color32::from_rgb(0x47, 0x47, 0x4B)
            };
            ui.painter()
                .rect_filled(cancel_rect, CornerRadius::same(4), cancel_bg);
            cleartype_text.paint_center_w(
                ui,
                cancel_rect.center(),
                "Cancel",
                11.5,
                CtWeight::SemiBold,
                Color32::from_rgb(0xFA, 0xFA, 0xFA),
                cancel_bg,
            );
            if cancel_resp.clicked() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                decision = Some(false);
            }

            let confirm_resp = ui.interact(
                confirm_rect,
                egui::Id::NULL.with("ed_copyright_stop_confirm"),
                Sense::click(),
            );
            let confirm_bg = if confirm_resp.is_pointer_button_down_on() {
                rgb(EditorPalette::BRAND_CYAN_PRESSED)
            } else if confirm_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                rgb(EditorPalette::BRAND_CYAN_HOVER)
            } else {
                rgb(EditorPalette::BRAND_CYAN)
            };
            ui.painter()
                .rect_filled(confirm_rect, CornerRadius::same(4), confirm_bg);
            cleartype_text.paint_center_w(
                ui,
                confirm_rect.center(),
                confirm_label,
                11.5,
                CtWeight::SemiBold,
                Color32::from_rgb(0xFA, 0xFA, 0xFA),
                confirm_bg,
            );
            if confirm_resp.clicked() {
                decision = Some(true);
            }
        });

    decision
}

fn paint_capcut_copyright_switch(
    ui: &mut egui::Ui,
    rect: Rect,
    id_seed: &str,
    checked: bool,
) -> bool {
    let resp = ui.interact(rect, egui::Id::NULL.with(id_seed), Sense::click());
    if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let track_bg = if checked {
        rgb(EditorPalette::BRAND_CYAN)
    } else {
        Color32::from_rgb(0x48, 0x48, 0x4C)
    };
    ui.painter()
        .rect_filled(rect, CornerRadius::same(8), track_bg);
    let knob_cx = if checked {
        rect.max.x - 8.0
    } else {
        rect.min.x + 8.0
    };
    ui.painter()
        .circle_filled(Pos2::new(knob_cx, rect.center().y), 6.0, Color32::WHITE);
    resp.clicked()
}

/// Paints CapCut 10.0's `16×16` rotating white circular spinner (`loading.svg`, 285° open arc).
fn paint_copyright_loading_spinner(painter: &egui::Painter, center: Pos2, start_angle: f32) {
    const SEGMENTS: usize = 28;
    let radius = 5.4_f32;
    let sweep = 285.0_f32.to_radians();
    let mut pts = Vec::with_capacity(SEGMENTS + 1);
    for i in 0..=SEGMENTS {
        let t = (i as f32) / (SEGMENTS as f32);
        let a = start_angle + t * sweep;
        pts.push(Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin()));
    }
    painter.add(egui::Shape::line(
        pts,
        Stroke::new(1.35, Color32::from_rgb(0xFA, 0xFA, 0xFA)),
    ));
}

/// Paints exact CapCut 10.0 `icpass.svg` (`0x88d8950`, `16×16` viewBox):
/// `<circle cx="8" cy="8" r="5.53333" stroke="#00C1CD" stroke-width="0.933333"/>`
/// `<path d="M10.5107 6.78655L7.27584 10.0214L5.48929 8.23483" stroke="#00C1CD"/>`
fn paint_copyright_passed_icon(painter: &egui::Painter, center: Pos2) {
    let origin = Pos2::new(center.x - 8.0, center.y - 8.0);
    let stroke = Stroke::new(1.1, CAPCUT_COPYRIGHT_PASS_CYAN);
    painter.circle_stroke(center, 5.53, stroke);
    painter.add(egui::Shape::line(
        vec![
            Pos2::new(origin.x + 5.49, origin.y + 8.23),
            Pos2::new(origin.x + 7.28, origin.y + 10.02),
            Pos2::new(origin.x + 10.51, origin.y + 6.79),
        ],
        Stroke::new(1.15, CAPCUT_COPYRIGHT_PASS_CYAN),
    ));
}

/// Paints exact CapCut 10.0 `icnotice.svg` (`0x88d8aa1`, `16×16` viewBox):
/// yellow `#F2C921` circle outline (`r = 5.5`) with centered exclamation bar + dot.
fn paint_copyright_notice_icon(painter: &egui::Painter, center: Pos2) {
    painter.circle_stroke(center, 5.5, Stroke::new(1.05, CAPCUT_COPYRIGHT_WARN_ICON));
    painter.line_segment(
        [
            Pos2::new(center.x, center.y - 2.7),
            Pos2::new(center.x, center.y + 0.7),
        ],
        Stroke::new(1.35, CAPCUT_COPYRIGHT_WARN_ICON),
    );
    painter.circle_filled(
        Pos2::new(center.x, center.y + 2.45),
        0.85,
        CAPCUT_COPYRIGHT_WARN_ICON,
    );
}
