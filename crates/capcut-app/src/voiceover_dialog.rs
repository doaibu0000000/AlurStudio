//! CapCut Desktop 10.0 `Voiceover` floating recorder window (`RecordDialog.qml`,
//! `LVWindow.qml`, `WinTitleBarButtons.qml`, `VEComboBox.qml`, `ParamSettingSliderView.qml`,
//! `VECheckBox.qml`, `PanelSettingsGroup.qml` extracted from `VECreator.dll` & `FusionUI.dll`).
//!
//! Uses pure Win32 `winmm.dll` (`waveInGetNumDevs` / `waveInGetDevCapsW` / `waveIn*`) for live
//! microphone device detection (`Test again`) and real-time input level metering with zero
//! external Cargo dependencies.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};

use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;

/// Exact CapCut 10.0 `RecordDialog.qml` & `LVWindow.qml` geometry constants (`CAPCUT` build).
pub const VOICEOVER_DIALOG_WIDTH: f32 = 290.0;
pub const VOICEOVER_DIALOG_NORMAL_HEIGHT: f32 = 532.0;
pub const VOICEOVER_DIALOG_COMPACT_HEIGHT: f32 = 193.0;
pub const VOICEOVER_TITLEBAR_HEIGHT: f32 = 36.0;
const VOICEOVER_CARD_WIDTH: f32 = 258.0;
const VOICEOVER_CARD_NORMAL_HEIGHT: f32 = 280.0;
const VOICEOVER_CARD_COMPACT_HEIGHT: f32 = 124.0;
const VOICEOVER_CARD_TOP_MARGIN: f32 = 16.0;
const VOICEOVER_RECORD_BTN_SIZE: f32 = 48.0;
const VOICEOVER_VU_BAR_COUNT: usize = 47;
const VOICEOVER_COMBO_HEIGHT: f32 = 22.0;
const VOICEOVER_SPINBOX_W: f32 = 54.0;
const VOICEOVER_STEPPER_W: f32 = 16.0;
const VOICEOVER_STEPPER_GAP: f32 = 2.0;
const VOICEOVER_SLIDER_ROW_H: f32 = 22.0;
const VOICEOVER_CHECKBOX_SZ: f32 = 12.0;
const VOICEOVER_COUNTDOWN_SECS: f64 = 3.0;

pub const VOICEOVER_VOLUME_MIN: i32 = 0;
pub const VOICEOVER_VOLUME_MAX: i32 = 200;
pub const VOICEOVER_VOLUME_DEFAULT: i32 = 100;

const TITLEBAR_BG: Color32 = Color32::from_rgb(0x30, 0x30, 0x30); // `LVColor.Fill_Background_Level4`
const TITLEBAR_SEP: Color32 = Color32::from_rgb(0x00, 0x00, 0x00); // `LVColor.Line_Level0`
const BODY_BG: Color32 = Color32::from_rgb(0x1B, 0x1B, 0x1C); // `LVColor.Black1`
const CARD_BG: Color32 = Color32::from_rgb(0x24, 0x24, 0x25); // `LVColor.Alpha4W_White_004`
const WINDOW_BORDER: Color32 = Color32::from_rgb(0x3C, 0x3C, 0x3C); // `LVColor.White0A` over dark
const TITLEBAR_TOP_BORDER: Color32 = Color32::from_rgb(0x47, 0x47, 0x47);
const CARD_SEP_LINE: Color32 = Color32::from_rgb(0x35, 0x35, 0x36); // `LVColor.Line_Level2`
const OPTION_SEP_LINE: Color32 = Color32::from_rgb(0x2D, 0x2D, 0x2E); // `LVColor.White0A`
const RECORD_RING_BG: Color32 = Color32::from_rgb(0x20, 0x20, 0x23); // `LVColor.Black2`
const RECORD_RING_STROKE: Color32 = Color32::from_rgb(0x99, 0x99, 0x99); // `LVColor.Grey3`
const RECORD_RED: Color32 = Color32::from_rgb(0xAE, 0x1C, 0x1C); // `LVColor.State_Negative_Default`
const RECORD_RED_PRESSED: Color32 = Color32::from_rgb(0x45, 0x0B, 0x0B); // `LVColor.State_Negative_Pressed`
const TEXT_PRIMARY: Color32 = Color32::from_rgb(0xE0, 0xE0, 0xE0); // `LVColor.Text_Primary`
const TEXT_WHITE: Color32 = Color32::from_rgb(0xFA, 0xFA, 0xFA); // `LVColor.White0`
const TEXT_SECONDARY: Color32 = Color32::from_rgb(0xB8, 0xB8, 0xBC); // `LVColor.Text_Secondary`
const TEXT_TERTIARY: Color32 = Color32::from_rgb(0x8E, 0x90, 0x90); // `LVColor.Text_Tertiary`
const TEXT_GREY1: Color32 = Color32::from_rgb(0x6C, 0x6C, 0x70); // `LVColor.Grey1`
const COMBO_BG: Color32 = Color32::from_rgb(0x3B, 0x3B, 0x3B); // `LVColor.Black5_Btn_Level2`
const COMBO_BG_HOVER: Color32 = Color32::from_rgb(0x45, 0x45, 0x47);
const SPINBOX_BG: Color32 = Color32::from_rgb(0x1C, 0x1C, 0x1C);
const SLIDER_TRACK_BG: Color32 = Color32::from_rgb(0x3F, 0x3F, 0x40); // `Transparency_White_012`
const SLIDER_TRACK_ACTIVE: Color32 = Color32::from_rgb(0xFA, 0xFA, 0xFA);
const CHECKBOX_UNCHECKED: Color32 = Color32::from_rgb(0x50, 0x50, 0x57); // `LVColor.Indigo0`
const CHECKBOX_ENHANCE_UNCHECKED: Color32 = Color32::from_rgb(0x49, 0x49, 0x49);
const BRAND_CYAN: Color32 = Color32::from_rgb(0x00, 0xC1, 0xCD); // `LVColor.Brand_Primary_Default`
const BRAND_CYAN_HOVER: Color32 = Color32::from_rgb(0x20, 0xD6, 0xE2);
const POPUP_BG: Color32 = Color32::from_rgb(0x30, 0x30, 0x30); // `LVPopupWindow` `LVColor.Fill_Background_Level4`
const POPUP_OUTER_BORDER: Color32 = Color32::from_rgb(0x18, 0x18, 0x1A); // `LVPopupWindow` `borderOutsideColor`
const POPUP_INNER_BORDER: Color32 = Color32::from_rgb(0x3E, 0x3E, 0x40); // `LVPopupWindow` `borderInsideColor`
const POPUP_HOVER: Color32 = Color32::from_rgb(0x3D, 0x3D, 0x3E); // `VEComboBox` `LVColor.White0A`

/// Recording lifecycle mirroring `RecordDialogViewModel::RecordStatus` (`RecordDialog.qml:70-127`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VoiceoverRecordStatus {
    NotStart,
    Ready { started_at: f64 },
    Start { started_at: f64 },
}

/// Microphone availability mirroring `RecordDialogViewModel::MicrophoneStatus` (`RecordDialog.qml:128-173`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MicrophoneStatus {
    EmptyDevice,
    Listening,
    DeviceInUse,
}

/// Saved `.wav` artifact produced when a Voiceover recording finishes cleanly.
#[derive(Debug, Clone)]
pub struct RecordedVoiceover {
    pub path: String,
    pub file_name: String,
    pub duration_secs: f64,
    pub start_secs: f64,
    /// CapCut `.waveDataV2` (`2,100 Hz`, 21-sample) peak buckets computed directly from captured PCM.
    pub waveform_peaks: Vec<f32>,
}

/// Result returned per frame by `show_voiceover_dialog`.
#[derive(Debug, Default)]
pub struct VoiceoverDialogOutcome {
    pub toast: Option<String>,
    pub recorded: Option<RecordedVoiceover>,
}

const VOICEOVER_SAMPLE_RATE: u32 = 44_100;

/// Optional live WinMM `waveIn` monitor + PCM recorder handle while recording.
struct WinMmInputMonitor {
    stop: Arc<AtomicBool>,
    capturing: Arc<AtomicBool>,
    gain_bits: Arc<AtomicU32>,
    peak_bits: Arc<AtomicU32>,
    device_in_use: Arc<AtomicBool>,
    pcm_samples: Arc<Mutex<Vec<i16>>>,
    join: Option<JoinHandle<()>>,
}

impl WinMmInputMonitor {
    #[cfg(target_os = "windows")]
    fn start(device_index: u32, initial_gain: f32) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let capturing = Arc::new(AtomicBool::new(false));
        let gain_bits = Arc::new(AtomicU32::new(initial_gain.clamp(0.0, 2.0).to_bits()));
        let peak_bits = Arc::new(AtomicU32::new(0.0f32.to_bits()));
        let device_in_use = Arc::new(AtomicBool::new(false));
        let pcm_samples = Arc::new(Mutex::new(Vec::<i16>::new()));
        let stop_bg = Arc::clone(&stop);
        let cap_bg = Arc::clone(&capturing);
        let gain_bg = Arc::clone(&gain_bits);
        let peak_bg = Arc::clone(&peak_bits);
        let in_use_bg = Arc::clone(&device_in_use);
        let pcm_bg = Arc::clone(&pcm_samples);

        let join = std::thread::Builder::new()
            .name("alurstudio-winmm-mic".into())
            .spawn(move || {
                run_winmm_input_monitor(device_index, stop_bg, cap_bg, gain_bg, peak_bg, in_use_bg, pcm_bg);
            })
            .ok();

        Self {
            stop,
            capturing,
            gain_bits,
            peak_bits,
            device_in_use,
            pcm_samples,
            join,
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn start(_device_index: u32, initial_gain: f32) -> Self {
        Self {
            stop: Arc::new(AtomicBool::new(false)),
            capturing: Arc::new(AtomicBool::new(false)),
            gain_bits: Arc::new(AtomicU32::new(initial_gain.clamp(0.0, 2.0).to_bits())),
            peak_bits: Arc::new(AtomicU32::new(0.0f32.to_bits())),
            device_in_use: Arc::new(AtomicBool::new(false)),
            pcm_samples: Arc::new(Mutex::new(Vec::new())),
            join: None,
        }
    }

    fn set_capturing(&self, active: bool) {
        self.capturing.store(active, Ordering::Release);
    }

    fn set_gain(&self, gain: f32) {
        self.gain_bits
            .store(gain.clamp(0.0, 2.0).to_bits(), Ordering::Relaxed);
    }

    fn stop_and_take_samples(mut self) -> Vec<i16> {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.join.take() {
            let _ = handle.join();
        }
        let mut guard = self.pcm_samples.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut *guard)
    }

    fn current_level(&self) -> f32 {
        f32::from_bits(self.peak_bits.load(Ordering::Relaxed)).clamp(0.0, 1.0)
    }

    fn is_device_in_use(&self) -> bool {
        self.device_in_use.load(Ordering::Relaxed)
    }
}

impl Drop for WinMmInputMonitor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        if let Some(handle) = self.join.take() {
            let _ = handle.join();
        }
    }
}

/// Persistent UI + recorder state for the CapCut 10.0 `Voiceover` dialog.
pub struct VoiceoverDialogState {
    pub open: bool,
    pub window_pos: Option<Pos2>,
    pub input_devices: Vec<String>,
    pub selected_device_idx: Option<usize>,
    pub device_dropdown_open: bool,
    pub mic_status: MicrophoneStatus,
    pub volume: i32,
    pub volume_edit_buf: Option<String>,
    pub echo_reduction: bool,
    pub mute_project: bool,
    pub enhance_voice: bool,
    pub record_status: VoiceoverRecordStatus,
    pub record_timeline_start_secs: f64,
    pub smoothed_vu_level: f32,
    pub last_dialog_rect: Option<Rect>,
    pub last_popup_rect: Option<Rect>,
    monitor: Option<WinMmInputMonitor>,
}

impl Default for VoiceoverDialogState {
    fn default() -> Self {
        Self {
            open: false,
            window_pos: None,
            input_devices: Vec::new(),
            selected_device_idx: None,
            device_dropdown_open: false,
            mic_status: MicrophoneStatus::EmptyDevice,
            volume: VOICEOVER_VOLUME_DEFAULT,
            volume_edit_buf: None,
            echo_reduction: false,
            mute_project: false,
            enhance_voice: false,
            record_status: VoiceoverRecordStatus::NotStart,
            record_timeline_start_secs: 0.0,
            smoothed_vu_level: 0.0,
            last_dialog_rect: None,
            last_popup_rect: None,
            monitor: None,
        }
    }
}

impl VoiceoverDialogState {
    /// Opens the floating `Voiceover` window and scans system Windows audio input devices.
    pub fn open_and_scan(&mut self) {
        self.open = true;
        self.device_dropdown_open = false;
        self.volume_edit_buf = None;
        self.refresh_input_devices();
    }

    /// Closes the floating `Voiceover` window and cleanly stops any active recording/monitoring.
    pub fn close(&mut self) {
        self.stop_recording();
        self.device_dropdown_open = false;
        self.volume_edit_buf = None;
        self.open = false;
        self.last_dialog_rect = None;
        self.last_popup_rect = None;
    }

    /// Re-enumerates live OS audio input devices (wired to the cyan `Test again` link).
    pub fn refresh_input_devices(&mut self) {
        let devices = enumerate_audio_input_devices();
        self.apply_enumerated_devices(devices);
    }

    /// Updates internal device selection and microphone status from a freshly scanned device list.
    pub fn apply_enumerated_devices(&mut self, devices: Vec<String>) {
        let prev_name = self
            .selected_device_idx
            .and_then(|i| self.input_devices.get(i))
            .cloned();
        self.input_devices = devices;
        if self.input_devices.is_empty() {
            self.selected_device_idx = None;
            self.mic_status = MicrophoneStatus::EmptyDevice;
            self.monitor = None;
        } else {
            let new_idx = prev_name
                .and_then(|name| self.input_devices.iter().position(|d| d == &name))
                .unwrap_or(0);
            self.selected_device_idx = Some(new_idx);
            self.mic_status = MicrophoneStatus::Listening;
        }
    }

    /// Currently displayed text in the `Input device` combo box (`"None"` when no microphone).
    #[must_use]
    pub fn selected_device_label(&self) -> &str {
        self.selected_device_idx
            .and_then(|i| self.input_devices.get(i))
            .map(String::as_str)
            .unwrap_or("None")
    }

    /// Returns `true` when timeline project playback audio should be silenced by `Mute project`.
    #[must_use]
    pub fn should_mute_project_audio(&self) -> bool {
        self.open && self.mute_project
    }

    /// Returns `true` when either countdown (`Ready`) or active recording (`Start`) is running.
    #[must_use]
    pub fn is_recording_or_countdown(&self) -> bool {
        !matches!(self.record_status, VoiceoverRecordStatus::NotStart)
    }

    /// Clamps and sets `volume` (`0..=200`).
    pub fn set_volume(&mut self, val: i32) {
        self.volume = val.clamp(VOICEOVER_VOLUME_MIN, VOICEOVER_VOLUME_MAX);
    }

    /// Toggles Start/Stop recording (`RecordDialog.qml:64-98`). When stopping an active recording,
    /// flushes captured 16-bit PCM into a `.wav` file inside `save_dir` (or temp dir) and returns it.
    pub fn toggle_record(
        &mut self,
        now: f64,
        timeline_playhead_secs: f64,
        save_dir: Option<&str>,
    ) -> VoiceoverDialogOutcome {
        if self.is_recording_or_countdown() {
            let recorded = self.stop_and_save_recording(save_dir);
            return VoiceoverDialogOutcome {
                toast: recorded
                    .as_ref()
                    .map(|_| "Voiceover added to timeline".to_string()),
                recorded,
            };
        }
        if self.input_devices.is_empty() || self.selected_device_idx.is_none() {
            self.mic_status = MicrophoneStatus::EmptyDevice;
            return VoiceoverDialogOutcome {
                toast: Some("Microphone not detected".to_string()),
                recorded: None,
            };
        }
        let dev_idx = self.selected_device_idx.unwrap_or(0) as u32;
        self.device_dropdown_open = false;
        self.volume_edit_buf = None;
        self.record_timeline_start_secs = timeline_playhead_secs.max(0.0);
        self.record_status = VoiceoverRecordStatus::Ready { started_at: now };
        self.monitor = Some(WinMmInputMonitor::start(dev_idx, (self.volume as f32) / 100.0));
        VoiceoverDialogOutcome::default()
    }

    /// Stops any active recording/countdown without saving.
    pub fn stop_recording(&mut self) {
        self.record_status = VoiceoverRecordStatus::NotStart;
        self.smoothed_vu_level = 0.0;
        self.monitor = None;
        if !self.input_devices.is_empty() && self.mic_status == MicrophoneStatus::DeviceInUse {
            self.mic_status = MicrophoneStatus::Listening;
        }
    }

    /// Stops active recording and writes captured PCM samples into a RIFF/WAVE `.wav` file.
    pub fn stop_and_save_recording(&mut self, save_dir: Option<&str>) -> Option<RecordedVoiceover> {
        let was_recording = matches!(self.record_status, VoiceoverRecordStatus::Start { .. });
        let start_secs = self.record_timeline_start_secs;
        self.record_status = VoiceoverRecordStatus::NotStart;
        self.smoothed_vu_level = 0.0;
        let monitor = self.monitor.take();
        if !self.input_devices.is_empty() && self.mic_status == MicrophoneStatus::DeviceInUse {
            self.mic_status = MicrophoneStatus::Listening;
        }
        if !was_recording {
            return None;
        }
        let samples = monitor?.stop_and_take_samples();
        // Require at least `0.15s` of captured audio so accidental double-clicks don't create empty clips.
        if samples.len() < (VOICEOVER_SAMPLE_RATE as usize) * 15 / 100 {
            return None;
        }
        let duration_secs = (samples.len() as f64) / f64::from(VOICEOVER_SAMPLE_RATE);
        let dir = save_dir
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .filter(|p| std::fs::create_dir_all(p).is_ok())
            .unwrap_or_else(std::env::temp_dir);
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_millis());
        let file_name = format!("Voiceover_{stamp}.wav");
        let full_path = dir.join(&file_name);
        let wav_bytes = encode_wav_pcm16_mono(&samples, VOICEOVER_SAMPLE_RATE);
        if std::fs::write(&full_path, wav_bytes).is_err() {
            return None;
        }
        let waveform_peaks = compute_pcm16_waveform_peaks(&samples);
        Some(RecordedVoiceover {
            path: full_path.to_string_lossy().into_owned(),
            file_name,
            duration_secs,
            start_secs,
            waveform_peaks,
        })
    }

    /// Advances the 3-second countdown, PCM capture toggle, and live VU meter smoothing.
    pub fn tick(&mut self, now: f64, dt: f32) {
        if let Some(ref mon) = self.monitor {
            if mon.is_device_in_use() {
                self.stop_recording();
                self.mic_status = MicrophoneStatus::DeviceInUse;
                return;
            }
            let gain = (self.volume as f32) / 100.0;
            mon.set_gain(gain);
            let raw = (mon.current_level() * gain).clamp(0.0, 1.0);
            if raw >= self.smoothed_vu_level {
                self.smoothed_vu_level = raw;
            } else {
                self.smoothed_vu_level = (self.smoothed_vu_level - dt * 2.5).max(raw);
            }
        } else {
            self.smoothed_vu_level = 0.0;
        }

        if let VoiceoverRecordStatus::Ready { started_at } = self.record_status {
            if (now - started_at) >= VOICEOVER_COUNTDOWN_SECS {
                self.record_status = VoiceoverRecordStatus::Start { started_at: now };
                if let Some(ref mon) = self.monitor {
                    mon.set_capturing(true);
                }
            }
        }
    }

    /// Formatted timer string matching `RecordDialog.qml:304,315-321,335`.
    #[must_use]
    pub fn timer_text(&self, now: f64) -> String {
        match self.record_status {
            VoiceoverRecordStatus::NotStart | VoiceoverRecordStatus::Ready { .. } => {
                "00:00:00".to_string()
            }
            VoiceoverRecordStatus::Start { started_at } => {
                let elapsed_ms = ((now - started_at).max(0.0) * 1000.0) as u64;
                format_record_timecode(elapsed_ms)
            }
        }
    }

    /// Status subtitle matching CapCut `en.po` (`pc_record_not_start`, `pc_wait_record`,
    /// `pc_record_in_progress`).
    #[must_use]
    pub fn status_text(&self, now: f64) -> String {
        match self.record_status {
            VoiceoverRecordStatus::NotStart => "Recording not started".to_string(),
            VoiceoverRecordStatus::Ready { started_at } => {
                let rem = (VOICEOVER_COUNTDOWN_SECS - (now - started_at)).ceil().clamp(1.0, 3.0) as u32;
                format!("Waiting to record ({rem})")
            }
            VoiceoverRecordStatus::Start { .. } => "Recording".to_string(),
        }
    }

    /// Returns `true` if `pos` lies inside the floating Voiceover window or its open dropdown.
    #[must_use]
    pub fn contains_point(&self, pos: Pos2) -> bool {
        if !self.open {
            return false;
        }
        self.last_dialog_rect.is_some_and(|r| r.contains(pos))
            || self.last_popup_rect.is_some_and(|r| r.contains(pos))
    }
}

/// Formats active recording elapsed milliseconds as `HH:MM:SS:FF` at 30fps (`RecordDialog.qml:316-321`).
#[must_use]
pub fn format_record_timecode(elapsed_ms: u64) -> String {
    let total_secs = elapsed_ms / 1000;
    let hor = (total_secs / 3600) % 60;
    let min = (total_secs / 60) % 60;
    let sec = total_secs % 60;
    let frame = ((elapsed_ms % 1000) / 33).min(29);
    format!("{hor:02}:{min:02}:{sec:02}:{frame:02}")
}

/// Computed rectangles for CapCut 10.0 `RecordDialog.qml`.
#[derive(Debug, Clone)]
pub struct VoiceoverDialogLayout {
    pub dialog_rect: Rect,
    pub titlebar_rect: Rect,
    pub close_btn_rect: Rect,
    pub card_rect: Rect,
    pub record_btn_rect: Rect,
    pub timer_pos: Pos2,
    pub status_pos: Pos2,
    pub vu_meter_rect: Rect,
    pub card_sep_y: f32,
    pub input_label_pos: Pos2,
    pub combo_rect: Rect,
    pub mic_status_y: f32,
    pub volume_label_pos: Pos2,
    pub slider_track_rect: Rect,
    pub slider_hit_rect: Rect,
    pub spinbox_rect: Rect,
    pub stepper_rect: Rect,
    pub stepper_up_rect: Rect,
    pub stepper_down_rect: Rect,
    pub echo_checkbox_rect: Rect,
    pub echo_row_hit_rect: Rect,
    pub echo_tip_pos: Pos2,
    pub option_sep1_y: f32,
    pub mute_checkbox_rect: Rect,
    pub mute_row_hit_rect: Rect,
    pub mute_tip_pos: Pos2,
    pub option_sep2_y: f32,
    pub enhance_checkbox_rect: Rect,
    pub enhance_row_hit_rect: Rect,
    pub enhance_tip_pos: Pos2,
}

/// Computes exact CapCut 10.0 `RecordDialog.qml` layout (`290×532` normal, `290×193` compact).
#[must_use]
pub fn compute_voiceover_dialog_layout(
    window_rect: Rect,
    custom_pos: Option<Pos2>,
    compact: bool,
) -> VoiceoverDialogLayout {
    let dlg_h = if compact {
        VOICEOVER_DIALOG_COMPACT_HEIGHT
    } else {
        VOICEOVER_DIALOG_NORMAL_HEIGHT
    };
    let default_x = (window_rect.center().x - VOICEOVER_DIALOG_WIDTH * 0.5).round();
    let default_y = (window_rect.center().y - VOICEOVER_DIALOG_NORMAL_HEIGHT * 0.5).round();
    let raw_pos = custom_pos.unwrap_or(Pos2::new(default_x, default_y));
    let max_x = (window_rect.max.x - VOICEOVER_DIALOG_WIDTH).max(window_rect.min.x);
    let max_y = (window_rect.max.y - dlg_h).max(window_rect.min.y);
    let origin = Pos2::new(
        raw_pos.x.clamp(window_rect.min.x, max_x).round(),
        raw_pos.y.clamp(window_rect.min.y, max_y).round(),
    );

    let dialog_rect = Rect::from_min_size(origin, Vec2::new(VOICEOVER_DIALOG_WIDTH, dlg_h));
    let titlebar_rect = Rect::from_min_size(
        origin,
        Vec2::new(VOICEOVER_DIALOG_WIDTH, VOICEOVER_TITLEBAR_HEIGHT),
    );
    // `WinTitleBarButtons.qml`: `32×32`, right margin `2px`, vertically centered in `36px` titlebar.
    let close_btn_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.max.x - 34.0, dialog_rect.min.y + 2.0),
        Vec2::new(32.0, 32.0),
    );

    let card_h = if compact {
        VOICEOVER_CARD_COMPACT_HEIGHT
    } else {
        VOICEOVER_CARD_NORMAL_HEIGHT
    };
    let card_rect = Rect::from_min_size(
        Pos2::new(
            dialog_rect.min.x + 16.0,
            titlebar_rect.max.y + VOICEOVER_CARD_TOP_MARGIN,
        ),
        Vec2::new(VOICEOVER_CARD_WIDTH, card_h),
    );
    let record_btn_rect = Rect::from_min_size(
        Pos2::new(card_rect.min.x + 12.0, card_rect.min.y + 24.0),
        Vec2::new(VOICEOVER_RECORD_BTN_SIZE, VOICEOVER_RECORD_BTN_SIZE),
    );
    let timer_pos = Pos2::new(card_rect.min.x + 68.0, card_rect.min.y + 35.0);
    let status_pos = Pos2::new(card_rect.min.x + 68.0, card_rect.min.y + 56.0);
    let vu_meter_rect = Rect::from_min_size(
        Pos2::new(card_rect.min.x + 12.0, record_btn_rect.max.y + 16.0),
        Vec2::new(234.0, 24.0),
    );

    let card_sep_y = vu_meter_rect.max.y + 16.0;
    let input_label_pos = Pos2::new(card_rect.min.x + 12.0, card_sep_y + 1.0 + 23.0);
    let combo_rect = Rect::from_min_size(
        Pos2::new(card_rect.min.x + 12.0, card_sep_y + 1.0 + 38.0),
        Vec2::new(234.0, VOICEOVER_COMBO_HEIGHT),
    );
    let mic_status_y = card_sep_y + 1.0 + 68.0;

    let volume_label_pos = Pos2::new(card_rect.min.x + 12.0, card_sep_y + 1.0 + 107.0);
    let slider_row_top = card_sep_y + 1.0 + 114.0;
    let slider_cy = slider_row_top + VOICEOVER_SLIDER_ROW_H * 0.5;
    let slider_track_rect = Rect::from_min_size(
        Pos2::new(card_rect.min.x + 13.0, slider_cy - 1.0),
        Vec2::new(142.0, 2.0),
    );
    let slider_hit_rect = Rect::from_min_size(
        Pos2::new(slider_track_rect.min.x - 4.0, slider_row_top),
        Vec2::new(slider_track_rect.width() + 8.0, VOICEOVER_SLIDER_ROW_H),
    );
    let stepper_rect = Rect::from_min_size(
        Pos2::new(card_rect.max.x - 12.0 - VOICEOVER_STEPPER_W, slider_row_top),
        Vec2::new(VOICEOVER_STEPPER_W, VOICEOVER_SLIDER_ROW_H),
    );
    let stepper_up_rect = Rect::from_min_size(
        stepper_rect.min,
        Vec2::new(VOICEOVER_STEPPER_W, VOICEOVER_SLIDER_ROW_H * 0.5),
    );
    let stepper_down_rect = Rect::from_min_size(
        Pos2::new(stepper_rect.min.x, stepper_rect.min.y + VOICEOVER_SLIDER_ROW_H * 0.5),
        Vec2::new(VOICEOVER_STEPPER_W, VOICEOVER_SLIDER_ROW_H * 0.5),
    );
    let spinbox_rect = Rect::from_min_size(
        Pos2::new(
            stepper_rect.min.x - VOICEOVER_STEPPER_GAP - VOICEOVER_SPINBOX_W,
            slider_row_top,
        ),
        Vec2::new(VOICEOVER_SPINBOX_W, VOICEOVER_SLIDER_ROW_H),
    );

    // Bottom 3 checkbox rows (`RecordDialog.qml:641-806`, pixel-verified against CapCut 10.0).
    let echo_cb_top = card_rect.max.y + 18.0;
    let echo_checkbox_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.min.x + 16.0, echo_cb_top),
        Vec2::new(VOICEOVER_CHECKBOX_SZ, VOICEOVER_CHECKBOX_SZ),
    );
    let echo_row_hit_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.min.x + 16.0, echo_cb_top - 2.0),
        Vec2::new(140.0, 16.0),
    );
    let echo_tip_pos = Pos2::new(dialog_rect.min.x + 32.0, echo_cb_top + 19.0);
    let option_sep1_y = echo_cb_top + 37.0;

    let mute_cb_top = option_sep1_y + 10.0;
    let mute_checkbox_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.min.x + 16.0, mute_cb_top),
        Vec2::new(VOICEOVER_CHECKBOX_SZ, VOICEOVER_CHECKBOX_SZ),
    );
    let mute_row_hit_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.min.x + 16.0, mute_cb_top - 2.0),
        Vec2::new(140.0, 16.0),
    );
    let mute_tip_pos = Pos2::new(dialog_rect.min.x + 32.0, mute_cb_top + 19.0);
    let option_sep2_y = mute_cb_top + 49.0;

    let enhance_cb_top = option_sep2_y + 13.0;
    let enhance_checkbox_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.min.x + 16.0, enhance_cb_top),
        Vec2::new(VOICEOVER_CHECKBOX_SZ, VOICEOVER_CHECKBOX_SZ),
    );
    let enhance_row_hit_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.min.x + 16.0, enhance_cb_top - 3.0),
        Vec2::new(150.0, 18.0),
    );
    let enhance_tip_pos = Pos2::new(dialog_rect.min.x + 32.0, enhance_cb_top + 22.0);

    VoiceoverDialogLayout {
        dialog_rect,
        titlebar_rect,
        close_btn_rect,
        card_rect,
        record_btn_rect,
        timer_pos,
        status_pos,
        vu_meter_rect,
        card_sep_y,
        input_label_pos,
        combo_rect,
        mic_status_y,
        volume_label_pos,
        slider_track_rect,
        slider_hit_rect,
        spinbox_rect,
        stepper_rect,
        stepper_up_rect,
        stepper_down_rect,
        echo_checkbox_rect,
        echo_row_hit_rect,
        echo_tip_pos,
        option_sep1_y,
        mute_checkbox_rect,
        mute_row_hit_rect,
        mute_tip_pos,
        option_sep2_y,
        enhance_checkbox_rect,
        enhance_row_hit_rect,
        enhance_tip_pos,
    }
}

/// Renders the CapCut 10.0 `Voiceover` floating tool window (`RecordDialog.qml`).
/// Returns optional toast feedback and any newly saved `.wav` recording when stopped.
#[allow(clippy::too_many_arguments)]
pub fn show_voiceover_dialog(
    ui: &egui::Ui,
    window_rect: Rect,
    vo: &mut VoiceoverDialogState,
    timeline_playhead_secs: f64,
    save_dir: Option<&str>,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    now: f64,
    dt: f32,
) -> VoiceoverDialogOutcome {
    if !vo.open {
        vo.last_dialog_rect = None;
        vo.last_popup_rect = None;
        return VoiceoverDialogOutcome::default();
    }

    vo.tick(now, dt);
    if vo.is_recording_or_countdown() {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }

    let mut outcome = VoiceoverDialogOutcome::default();

    // `RecordDialog.qml:736-746`: `Space` toggles Start/Stop recording while Voiceover is open
    // (unless inline typing in the Volume spinbox).
    if vo.volume_edit_buf.is_none() && ui.input(|i| i.key_pressed(egui::Key::Space)) {
        outcome = vo.toggle_record(now, timeline_playhead_secs, save_dir);
    }
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        if vo.device_dropdown_open {
            vo.device_dropdown_open = false;
        } else if vo.volume_edit_buf.is_some() {
            vo.volume_edit_buf = None;
        } else {
            vo.close();
            return outcome;
        }
    }

    let compact = vo.is_recording_or_countdown();
    let layout = compute_voiceover_dialog_layout(window_rect, vo.window_pos, compact);
    vo.last_dialog_rect = Some(layout.dialog_rect);
    vo.last_popup_rect = None;

    let area_resp = egui::Area::new(egui::Id::NULL.with("capcut_voiceover_dialog"))
        .order(egui::Order::Foreground)
        .fixed_pos(layout.dialog_rect.min)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(layout.dialog_rect.size(), Sense::click());
            let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));

            // Subtle floating window drop shadow (`LVWindow`).
            for (expand, alpha) in [(8.0_f32, 18u8), (4.0, 32), (2.0, 50)] {
                ui.painter().rect_filled(
                    rect.expand(expand).translate(Vec2::new(0.0, 3.0)),
                    CornerRadius::same(2),
                    Color32::from_rgba_unmultiplied(0, 0, 0, alpha),
                );
            }

            // Main body background (`#1B1B1C`) + Title bar (`#303030`, 36px) + `1px #000000` separator.
            ui.painter().rect_filled(rect, CornerRadius::ZERO, BODY_BG);
            ui.painter().rect_filled(layout.titlebar_rect, CornerRadius::ZERO, TITLEBAR_BG);
            ui.painter().line_segment(
                [
                    Pos2::new(rect.min.x, layout.titlebar_rect.max.y - 0.5),
                    Pos2::new(rect.max.x, layout.titlebar_rect.max.y - 0.5),
                ],
                Stroke::new(1.0, TITLEBAR_SEP),
            );

            // Title bar drag handle (movable floating `LVWindow`).
            let drag_rect = Rect::from_min_max(
                layout.titlebar_rect.min,
                Pos2::new(layout.close_btn_rect.min.x, layout.titlebar_rect.max.y),
            );
            let drag_resp = ui.interact(
                drag_rect,
                egui::Id::NULL.with("voiceover_titlebar_drag"),
                Sense::drag(),
            );
            if drag_resp.dragged() {
                let cur = vo.window_pos.unwrap_or(layout.dialog_rect.min);
                vo.window_pos = Some(cur + drag_resp.drag_delta());
                vo.device_dropdown_open = false;
            }

            // Title text `"Voiceover"` (`leftMargin: 8`, `11px` SemiBold `#E0E0E0`).
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(layout.titlebar_rect.min.x + 8.0, layout.titlebar_rect.center().y),
                "Voiceover",
                11.0,
                CtWeight::SemiBold,
                TEXT_PRIMARY,
                TITLEBAR_BG,
            );

            // Close button (`32×32`, `winCloseBtn.svg`, red `#AE1C1C` hover, `#450B0B` pressed).
            let close_resp = ui.interact(
                layout.close_btn_rect,
                egui::Id::NULL.with("voiceover_close_btn"),
                Sense::click(),
            );
            if close_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if close_resp.is_pointer_button_down_on() {
                ui.painter().rect_filled(layout.close_btn_rect, CornerRadius::same(6), RECORD_RED_PRESSED);
            } else if close_resp.hovered() {
                ui.painter().rect_filled(layout.close_btn_rect, CornerRadius::same(6), RECORD_RED);
            }
            ui.painter().image(
                editor_icons.voiceover_win_close.id(),
                layout.close_btn_rect,
                uv,
                Color32::WHITE,
            );
            if close_resp.clicked() {
                vo.close();
                return;
            }

            // Inner rounded card (`mainInfoPanel`, `258×280` normal / `258×124` compact, `radius: 8`, `#242425`).
            ui.painter().rect_filled(layout.card_rect, CornerRadius::same(8), CARD_BG);

            // 1. Record button (`recordShowCtrl`, `48×48`).
            let rec_resp = ui.interact(
                layout.record_btn_rect,
                egui::Id::NULL.with("voiceover_record_btn"),
                Sense::click(),
            );
            if rec_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let rec_center = layout.record_btn_rect.center();
            let rec_pressed = rec_resp.is_pointer_button_down_on();
            let is_active = vo.is_recording_or_countdown();
            ui.painter().circle_filled(rec_center, 24.0, RECORD_RING_BG);
            if !is_active {
                ui.painter().circle_stroke(rec_center, 23.0, Stroke::new(2.0, RECORD_RING_STROKE));
            }
            let dot_color = if rec_pressed {
                RECORD_RED_PRESSED
            } else {
                RECORD_RED
            };
            let press_scale = if rec_pressed { 0.85 } else { 1.0 };
            if is_active {
                let side = 24.0 * press_scale;
                let stop_rect = Rect::from_center_size(rec_center, Vec2::splat(side));
                ui.painter().rect_filled(stop_rect, CornerRadius::same(4), dot_color);
            } else {
                ui.painter().circle_filled(rec_center, 18.0 * press_scale, dot_color);
            }
            if rec_resp.clicked() {
                let res = vo.toggle_record(now, timeline_playhead_secs, save_dir);
                if res.toast.is_some() {
                    outcome.toast = res.toast;
                }
                if res.recorded.is_some() {
                    outcome.recorded = res.recorded;
                }
            }

            // Hover tooltip for Record button (`Click to start recording` / `Click to end recording`).
            let mut hover_tip: Option<(Pos2, &str)> = None;
            if rec_resp.hovered() {
                let tip = if is_active {
                    "Click to end recording"
                } else {
                    "Click to start recording"
                };
                hover_tip = Some((
                    Pos2::new(layout.record_btn_rect.center().x, layout.record_btn_rect.max.y + 6.0),
                    tip,
                ));
            }

            // 2. Timer (`00:00:00` or `HH:MM:SS:FF`, tabular digits) + Status subtitle.
            let timer_str = vo.timer_text(now);
            cleartype_text.paint_left_center_tabular_w(
                ui,
                layout.timer_pos,
                &timer_str,
                16.0,
                CtWeight::SemiBold,
                TEXT_WHITE,
                CARD_BG,
            );
            let status_str = vo.status_text(now);
            cleartype_text.paint_left_center_w(
                ui,
                layout.status_pos,
                &status_str,
                12.0,
                CtWeight::SemiBold,
                TEXT_TERTIARY,
                CARD_BG,
            );

            // 3. Live 47-bar VU meter (`recordVolumn`, `234×24`, `4px` bar + `1px` spacing).
            let lit_bars = (vo.smoothed_vu_level * VOICEOVER_VU_BAR_COUNT as f32).round() as usize;
            if lit_bars > 0 {
                for idx in 0..lit_bars.min(VOICEOVER_VU_BAR_COUNT) {
                    let bx = layout.vu_meter_rect.min.x + (idx as f32) * 5.0;
                    let bar_rect = Rect::from_min_size(
                        Pos2::new(bx, layout.vu_meter_rect.min.y),
                        Vec2::new(4.0, layout.vu_meter_rect.height()),
                    );
                    let ratio = (idx as f32) / (VOICEOVER_VU_BAR_COUNT as f32);
                    let bar_col = if ratio >= 0.88 {
                        Color32::from_rgb(0xE0, 0x4F, 0x5F)
                    } else if ratio >= 0.70 {
                        Color32::from_rgb(0xE6, 0xA2, 0x3C)
                    } else {
                        BRAND_CYAN
                    };
                    ui.painter().rect_filled(bar_rect, CornerRadius::same(1), bar_col);
                }
            }

            // Expanded settings section (hidden during active countdown/recording, matching `RecordDialog.qml:81-93`).
            if !compact {
                // Horizontal separator inside card (`234×1`, `#353536`).
                ui.painter().line_segment(
                    [
                        Pos2::new(layout.card_rect.min.x + 12.0, layout.card_sep_y + 0.5),
                        Pos2::new(layout.card_rect.max.x - 12.0, layout.card_sep_y + 0.5),
                    ],
                    Stroke::new(1.0, CARD_SEP_LINE),
                );

                // `Input device` label + `VEComboBox` (`234×22`, `#3B3B3B`, radius `4`).
                cleartype_text.paint_left_center_w(
                    ui,
                    layout.input_label_pos,
                    "Input device",
                    11.0,
                    CtWeight::Regular,
                    TEXT_PRIMARY,
                    CARD_BG,
                );
                let combo_resp = ui.interact(
                    layout.combo_rect,
                    egui::Id::NULL.with("voiceover_device_combo"),
                    Sense::click(),
                );
                if combo_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                // `VEComboBox.qml:20`: `hoverColor: defaultColor` (`#3B3B3B`, stays `#3B3B3B` when open).
                let combo_fill = COMBO_BG;
                ui.painter().rect_filled(layout.combo_rect, CornerRadius::same(4), combo_fill);
                let dev_label = truncate_elide(vo.selected_device_label(), 32);
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(layout.combo_rect.min.x + 8.0, layout.combo_rect.center().y),
                    &dev_label,
                    11.0,
                    CtWeight::Regular,
                    TEXT_PRIMARY,
                    combo_fill,
                );
                let (chevron_tex, chevron_y_off) = if vo.device_dropdown_open {
                    (&editor_icons.voiceover_combo_up, -4.3_f32)
                } else {
                    (&editor_icons.voiceover_combo_down, -3.0_f32)
                };
                let chevron_rect = Rect::from_min_size(
                    Pos2::new(
                        layout.combo_rect.max.x - 16.0,
                        (layout.combo_rect.center().y + chevron_y_off).round(),
                    ),
                    Vec2::new(14.0, 8.0),
                );
                ui.painter().image(chevron_tex.id(), chevron_rect, uv, Color32::WHITE);
                if combo_resp.clicked() {
                    vo.device_dropdown_open = !vo.device_dropdown_open;
                    vo.volume_edit_buf = None;
                }

                // Microphone status row (`RecordDialog.qml:128-173,440-468,589-611`).
                let status_cy = layout.mic_status_y + 6.0;
                match vo.mic_status {
                    MicrophoneStatus::EmptyDevice => {
                        let warn_rect = Rect::from_min_size(
                            Pos2::new(layout.card_rect.min.x + 12.0, layout.mic_status_y + 1.0),
                            Vec2::new(10.0, 11.0),
                        );
                        ui.painter().image(
                            editor_icons.voiceover_mic_warning.id(),
                            warn_rect,
                            uv,
                            Color32::WHITE,
                        );
                        let tip_x = warn_rect.max.x + 4.0;
                        let tip_text = "Microphone not detected,";
                        let tip_w = cleartype_text.measure_width(
                            ui,
                            tip_text,
                            10.0,
                            CtWeight::Regular,
                            TEXT_GREY1,
                            CARD_BG,
                        );
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(tip_x, status_cy),
                            tip_text,
                            10.0,
                            CtWeight::Regular,
                            TEXT_GREY1,
                            CARD_BG,
                        );
                        let action_text = "Test again";
                        let action_w = cleartype_text.measure_width(
                            ui,
                            action_text,
                            10.0,
                            CtWeight::Regular,
                            BRAND_CYAN,
                            CARD_BG,
                        );
                        let action_rect = Rect::from_min_size(
                            Pos2::new(tip_x + tip_w, layout.mic_status_y - 1.0),
                            Vec2::new(action_w + 4.0, 15.0),
                        );
                        let action_resp = ui.interact(
                            action_rect,
                            egui::Id::NULL.with("voiceover_test_again"),
                            Sense::click(),
                        );
                        if action_resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(tip_x + tip_w, status_cy),
                            action_text,
                            10.0,
                            CtWeight::Regular,
                            if action_resp.hovered() {
                                BRAND_CYAN_HOVER
                            } else {
                                BRAND_CYAN
                            },
                            CARD_BG,
                        );
                        if action_resp.clicked() {
                            vo.refresh_input_devices();
                            if vo.input_devices.is_empty() {
                                outcome.toast = Some("Microphone not detected".to_string());
                            } else {
                                outcome.toast = Some("Microphone connected".to_string());
                            }
                        }
                    }
                    MicrophoneStatus::Listening => {
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(layout.card_rect.min.x + 12.0, status_cy),
                            "Microphone connected",
                            10.0,
                            CtWeight::Regular,
                            TEXT_GREY1,
                            CARD_BG,
                        );
                    }
                    MicrophoneStatus::DeviceInUse => {
                        let warn_rect = Rect::from_min_size(
                            Pos2::new(layout.card_rect.min.x + 12.0, layout.mic_status_y + 1.0),
                            Vec2::new(10.0, 11.0),
                        );
                        ui.painter().image(
                            editor_icons.voiceover_mic_warning.id(),
                            warn_rect,
                            uv,
                            Color32::WHITE,
                        );
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(warn_rect.max.x + 4.0, status_cy),
                            "Microphone in use by another app",
                            10.0,
                            CtWeight::Regular,
                            TEXT_GREY1,
                            CARD_BG,
                        );
                    }
                }

                // `Volume` (`ParamSettingSliderView` + `VESpinBoxSlider`, `0..=200`, default `100`).
                let vol_lbl_rect = Rect::from_min_size(
                    Pos2::new(layout.volume_label_pos.x, layout.volume_label_pos.y - 7.0),
                    Vec2::new(56.0, 14.0),
                );
                let vol_lbl_resp = ui.interact(
                    vol_lbl_rect,
                    egui::Id::NULL.with("voiceover_vol_label"),
                    Sense::click(),
                );
                if vol_lbl_resp.double_clicked() {
                    vo.set_volume(VOICEOVER_VOLUME_DEFAULT);
                    vo.volume_edit_buf = None;
                }
                cleartype_text.paint_left_center_w(
                    ui,
                    layout.volume_label_pos,
                    "Volume",
                    11.0,
                    CtWeight::Regular,
                    TEXT_PRIMARY,
                    CARD_BG,
                );

                // Slider interaction & paint (`2px` track + `8×12` `#FAFAFA` pill thumb).
                let slider_resp = ui.interact(
                    layout.slider_hit_rect,
                    egui::Id::NULL.with("voiceover_vol_slider"),
                    Sense::click_and_drag(),
                );
                if slider_resp.hovered() || slider_resp.dragged() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if slider_resp.clicked() || slider_resp.dragged() {
                    if let Some(pos) = slider_resp.interact_pointer_pos() {
                        let t = ((pos.x - layout.slider_track_rect.min.x)
                            / layout.slider_track_rect.width().max(1.0))
                        .clamp(0.0, 1.0);
                        let new_val = (VOICEOVER_VOLUME_MIN as f32
                            + t * (VOICEOVER_VOLUME_MAX - VOICEOVER_VOLUME_MIN) as f32)
                            .round() as i32;
                        vo.set_volume(new_val);
                        vo.volume_edit_buf = None;
                    }
                }
                let t = (vo.volume - VOICEOVER_VOLUME_MIN) as f32
                    / (VOICEOVER_VOLUME_MAX - VOICEOVER_VOLUME_MIN) as f32;
                let thumb_x =
                    (layout.slider_track_rect.min.x + t * layout.slider_track_rect.width()).round();
                ui.painter().rect_filled(layout.slider_track_rect, CornerRadius::same(1), SLIDER_TRACK_BG);
                let active_rect = Rect::from_min_max(
                    layout.slider_track_rect.min,
                    Pos2::new(
                        thumb_x.max(layout.slider_track_rect.min.x),
                        layout.slider_track_rect.max.y,
                    ),
                );
                ui.painter().rect_filled(active_rect, CornerRadius::same(1), SLIDER_TRACK_ACTIVE);
                let thumb_rect = Rect::from_center_size(
                    Pos2::new(thumb_x, layout.slider_track_rect.center().y),
                    Vec2::new(8.0, 12.0),
                );
                // Exact CapCut 10.0 `GeneralBizUI/resources/controls/slider/button.svg` (`8×12` shield thumb).
                ui.painter().image(
                    editor_icons.player_scale_slider.id(),
                    thumb_rect,
                    uv,
                    Color32::WHITE,
                );

                // Numeric SpinBox (`52×22`, `#1C1C1C`, radius `4`, supports click-to-type & drag-scrub).
                let editing_vol = vo.volume_edit_buf.is_some();
                ui.painter().rect_filled(layout.spinbox_rect, CornerRadius::same(4), SPINBOX_BG);
                if editing_vol {
                    ui.painter().rect_stroke(
                        layout.spinbox_rect,
                        CornerRadius::same(4),
                        Stroke::new(1.0, BRAND_CYAN),
                        StrokeKind::Inside,
                    );
                }
                if let Some(mut buf) = vo.volume_edit_buf.take() {
                    let te_rect = layout.spinbox_rect.shrink2(Vec2::new(4.0, 2.0));
                    let te = egui::TextEdit::singleline(&mut buf)
                        .id(egui::Id::NULL.with("voiceover_vol_edit"))
                        .frame(egui::Frame::NONE)
                        .align(egui::Align2::CENTER_CENTER)
                        .font(egui::FontId::proportional(11.0))
                        .text_color(TEXT_PRIMARY);
                    let resp = ui.put(te_rect, te);
                    if !resp.has_focus() {
                        resp.request_focus();
                    }
                    let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let clicked_outside = ui.input(|i| {
                        i.pointer.primary_pressed()
                            && i.pointer
                                .interact_pos()
                                .is_some_and(|p| !layout.spinbox_rect.contains(p))
                    });
                    if enter || clicked_outside || resp.lost_focus() {
                        if let Ok(parsed) = buf.trim().parse::<i32>() {
                            vo.set_volume(parsed);
                        }
                    } else {
                        vo.volume_edit_buf = Some(buf);
                    }
                } else {
                    let spin_resp = ui.interact(
                        layout.spinbox_rect,
                        egui::Id::NULL.with("voiceover_vol_spinbox"),
                        Sense::click_and_drag(),
                    );
                    if spin_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::Text);
                    }
                    if spin_resp.clicked() {
                        vo.volume_edit_buf = Some(vo.volume.to_string());
                    } else if spin_resp.dragged() {
                        let dx = spin_resp.drag_delta().x.round() as i32;
                        if dx != 0 {
                            vo.set_volume(vo.volume + dx);
                        }
                    }
                    let val_str = vo.volume.to_string();
                    cleartype_text.paint_center_w(
                        ui,
                        layout.spinbox_rect.center(),
                        &val_str,
                        11.0,
                        CtWeight::Regular,
                        TEXT_PRIMARY,
                        SPINBOX_BG,
                    );
                }

                // Up/Down stepper (`15×22`, `#3B3B3B`, radius `4`, `+1` / `-1`).
                let up_resp = ui.interact(
                    layout.stepper_up_rect,
                    egui::Id::NULL.with("voiceover_vol_step_up"),
                    Sense::click(),
                );
                let down_resp = ui.interact(
                    layout.stepper_down_rect,
                    egui::Id::NULL.with("voiceover_vol_step_down"),
                    Sense::click(),
                );
                if up_resp.hovered() || down_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                ui.painter().rect_filled(layout.stepper_rect, CornerRadius::same(4), COMBO_BG);
                if up_resp.hovered() {
                    ui.painter().rect_filled(
                        layout.stepper_up_rect,
                        CornerRadius {
                            nw: 4,
                            ne: 4,
                            sw: 0,
                            se: 0,
                        },
                        COMBO_BG_HOVER,
                    );
                }
                if down_resp.hovered() {
                    ui.painter().rect_filled(
                        layout.stepper_down_rect,
                        CornerRadius {
                            nw: 0,
                            ne: 0,
                            sw: 4,
                            se: 4,
                        },
                        COMBO_BG_HOVER,
                    );
                }
                // Exact CapCut 10.0 `VESpinBox.qml` `new_color_table_upIcon.svg` / `downIcon.svg` (`12×8`).
                let up_icon_rect = Rect::from_center_size(
                    Pos2::new(
                        layout.stepper_rect.center().x,
                        layout.stepper_up_rect.center().y + 1.0,
                    ),
                    Vec2::new(12.0, 8.0),
                );
                let down_icon_rect = Rect::from_center_size(
                    Pos2::new(
                        layout.stepper_rect.center().x,
                        layout.stepper_down_rect.center().y - 1.0,
                    ),
                    Vec2::new(12.0, 8.0),
                );
                ui.painter().image(
                    editor_icons.voiceover_spin_up.id(),
                    up_icon_rect,
                    uv,
                    Color32::WHITE,
                );
                ui.painter().image(
                    editor_icons.voiceover_spin_down.id(),
                    down_icon_rect,
                    uv,
                    Color32::WHITE,
                );
                if up_resp.clicked() {
                    vo.set_volume(vo.volume + 1);
                    vo.volume_edit_buf = None;
                }
                if down_resp.clicked() {
                    vo.set_volume(vo.volume - 1);
                    vo.volume_edit_buf = None;
                }

                // ------------------------------------------------------------------
                // Bottom 3 checkbox rows (`RecordDialog.qml:641-806`)
                // ------------------------------------------------------------------

                // Option 1: `Echo reduction`
                let echo_resp = ui.interact(
                    layout.echo_row_hit_rect,
                    egui::Id::NULL.with("voiceover_echo_reduction"),
                    Sense::click(),
                );
                if echo_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if echo_resp.clicked() {
                    vo.echo_reduction = !vo.echo_reduction;
                }
                paint_voiceover_checkbox(
                    ui.painter(),
                    layout.echo_checkbox_rect,
                    vo.echo_reduction,
                    CHECKBOX_UNCHECKED,
                    editor_icons,
                );
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(
                        layout.echo_checkbox_rect.max.x + 4.0,
                        layout.echo_checkbox_rect.center().y,
                    ),
                    "Echo reduction",
                    11.0,
                    CtWeight::SemiBold,
                    TEXT_WHITE,
                    BODY_BG,
                );
                cleartype_text.paint_wrapped_top_left(
                    ui,
                    layout.echo_tip_pos,
                    226.0,
                    12.0,
                    "Turn on to avoid echo from the speaker",
                    10.0,
                    CtWeight::Regular,
                    TEXT_SECONDARY,
                    BODY_BG,
                );

                // Divider 1 (`258×1`, `#2D2D2E`)
                ui.painter().line_segment(
                    [
                        Pos2::new(rect.min.x + 16.0, layout.option_sep1_y + 0.5),
                        Pos2::new(rect.max.x - 16.0, layout.option_sep1_y + 0.5),
                    ],
                    Stroke::new(1.0, OPTION_SEP_LINE),
                );

                // Option 2: `Mute project`
                let mute_resp = ui.interact(
                    layout.mute_row_hit_rect,
                    egui::Id::NULL.with("voiceover_mute_project"),
                    Sense::click(),
                );
                if mute_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if mute_resp.clicked() {
                    vo.mute_project = !vo.mute_project;
                }
                paint_voiceover_checkbox(
                    ui.painter(),
                    layout.mute_checkbox_rect,
                    vo.mute_project,
                    CHECKBOX_UNCHECKED,
                    editor_icons,
                );
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(
                        layout.mute_checkbox_rect.max.x + 4.0,
                        layout.mute_checkbox_rect.center().y,
                    ),
                    "Mute project",
                    11.0,
                    CtWeight::SemiBold,
                    TEXT_WHITE,
                    BODY_BG,
                );
                cleartype_text.paint_wrapped_top_left(
                    ui,
                    layout.mute_tip_pos,
                    226.0,
                    12.0,
                    "Sounds in all clips will be turned off after Mute project turned on",
                    10.0,
                    CtWeight::Regular,
                    TEXT_SECONDARY,
                    BODY_BG,
                );

                // Divider 2 (`258×1`, `#2D2D2E`)
                ui.painter().line_segment(
                    [
                        Pos2::new(rect.min.x + 16.0, layout.option_sep2_y + 0.5),
                        Pos2::new(rect.max.x - 16.0, layout.option_sep2_y + 0.5),
                    ],
                    Stroke::new(1.0, OPTION_SEP_LINE),
                );

                // Option 3: `Enhance voice` + purple Pro diamond badge (`svip_subscribed_small.svg`)
                let enhance_resp = ui.interact(
                    layout.enhance_row_hit_rect,
                    egui::Id::NULL.with("voiceover_enhance_voice"),
                    Sense::click(),
                );
                if enhance_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if enhance_resp.clicked() {
                    vo.enhance_voice = !vo.enhance_voice;
                }
                paint_voiceover_checkbox(
                    ui.painter(),
                    layout.enhance_checkbox_rect,
                    vo.enhance_voice,
                    CHECKBOX_ENHANCE_UNCHECKED,
                    editor_icons,
                );
                // `PanelSettingsGroup.qml`: `titleTextLeftMargin: 9` (`28 + 9 = 37`, verified pixel-exact).
                let enhance_title_x = layout.enhance_checkbox_rect.max.x + 9.0;
                let enhance_title = "Enhance voice";
                let enhance_title_w = cleartype_text.measure_width(
                    ui,
                    enhance_title,
                    11.0,
                    CtWeight::SemiBold,
                    TEXT_WHITE,
                    BODY_BG,
                );
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(enhance_title_x, layout.enhance_checkbox_rect.center().y),
                    enhance_title,
                    11.0,
                    CtWeight::SemiBold,
                    TEXT_WHITE,
                    BODY_BG,
                );
                let vip_rect = Rect::from_min_size(
                    Pos2::new(
                        (enhance_title_x + enhance_title_w + 5.0).round(),
                        layout.enhance_checkbox_rect.min.y,
                    ),
                    Vec2::new(12.0, 12.0),
                );
                ui.painter().image(
                    editor_icons.voiceover_vip_subscribed.id(),
                    vip_rect,
                    uv,
                    Color32::WHITE,
                );
                cleartype_text.paint_wrapped_top_left(
                    ui,
                    layout.enhance_tip_pos,
                    226.0,
                    12.0,
                    "Automatically remove echoes, popping sounds, mouth clicks, and other noises, enhancing the voice to studio quality.",
                    10.0,
                    CtWeight::Regular,
                    TEXT_SECONDARY,
                    BODY_BG,
                );
            }

            // Outer `1px` Win32 `LVWindow` border (`LVWindow.qml:221-230`).
            ui.painter().rect_stroke(
                rect,
                CornerRadius::ZERO,
                Stroke::new(1.0, WINDOW_BORDER),
                StrokeKind::Inside,
            );
            ui.painter().line_segment(
                [
                    Pos2::new(rect.min.x, rect.min.y + 0.5),
                    Pos2::new(rect.max.x, rect.min.y + 0.5),
                ],
                Stroke::new(1.0, TITLEBAR_TOP_BORDER),
            );

            // Hover tooltip rendered above card content.
            if let Some((tip_anchor, tip_text)) = hover_tip {
                let tip_bg = Color32::from_rgb(0x14, 0x14, 0x15);
                let tw = cleartype_text.measure_width(
                    ui,
                    tip_text,
                    11.0,
                    CtWeight::Regular,
                    TEXT_PRIMARY,
                    tip_bg,
                );
                let tip_w = (tw + 14.0).round();
                let tip_h = 24.0;
                let tip_x = (tip_anchor.x - tip_w * 0.5)
                    .clamp(rect.min.x + 6.0, rect.max.x - tip_w - 6.0)
                    .round();
                let tip_rect =
                    Rect::from_min_size(Pos2::new(tip_x, tip_anchor.y), Vec2::new(tip_w, tip_h));
                ui.painter().rect_filled(tip_rect, CornerRadius::same(4), tip_bg);
                ui.painter().rect_stroke(
                    tip_rect,
                    CornerRadius::same(4),
                    Stroke::new(1.0, Color32::from_rgb(0x36, 0x36, 0x38)),
                    StrokeKind::Inside,
                );
                cleartype_text.paint_center_w(
                    ui,
                    tip_rect.center(),
                    tip_text,
                    11.0,
                    CtWeight::Regular,
                    TEXT_PRIMARY,
                    tip_bg,
                );
            }
        });
    let _ = area_resp;

    // `VEComboBox` popup list (`Order::Tooltip` above the floating Voiceover window).
    if vo.open && !compact && vo.device_dropdown_open {
        let items: Vec<String> = if vo.input_devices.is_empty() {
            vec!["None".to_string()]
        } else {
            vo.input_devices.clone()
        };
        let row_h = 28.0;
        let popup_w = layout.combo_rect.width();
        let popup_h = 12.0 + (items.len() as f32) * row_h;
        let popup_pos = Pos2::new(layout.combo_rect.min.x, layout.combo_rect.max.y + 4.0);
        let popup_rect = Rect::from_min_size(popup_pos, Vec2::new(popup_w, popup_h));
        vo.last_popup_rect = Some(popup_rect);

        let clicked_outside = ui.input(|i| {
            i.pointer.primary_pressed()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| !popup_rect.contains(p) && !layout.combo_rect.contains(p))
        });
        if clicked_outside {
            vo.device_dropdown_open = false;
        } else {
            egui::Area::new(egui::Id::NULL.with("capcut_voiceover_device_popup"))
                .order(egui::Order::Tooltip)
                .fixed_pos(popup_pos)
                .interactable(true)
                .show(ui.ctx(), |ui| {
                    let (prect, _) = ui.allocate_exact_size(popup_rect.size(), Sense::click());
                    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                    // `LVPopupWindow.qml:20-23`: soft downward drop shadow (`shadowColor: Alpha50B`,
                    // `shadowRadius: 50`, `shadowVerticalOffset: 30`), shading controls below popup.
                    for (expand, y_off, alpha) in [
                        (18.0_f32, 26.0_f32, 10u8),
                        (14.0, 20.0, 14),
                        (10.0, 14.0, 20),
                        (7.0, 9.0, 26),
                        (4.0, 5.0, 34),
                        (2.0, 2.0, 44),
                    ] {
                        ui.painter().rect_filled(
                            prect.expand(expand).translate(Vec2::new(0.0, y_off)),
                            CornerRadius::same((8.0 + expand * 0.5).round() as u8),
                            Color32::from_rgba_unmultiplied(0, 0, 0, alpha),
                        );
                    }
                    // `LVPopupWindow.qml:10-19,232-256`: `radius: 8`, fill `#303030`, outer dark hairline
                    // + inner `Line_Level3` subtle stroke.
                    ui.painter().rect_filled(prect, CornerRadius::same(8), POPUP_BG);
                    ui.painter().rect_stroke(
                        prect.shrink(1.0),
                        CornerRadius::same(7),
                        Stroke::new(1.0, POPUP_INNER_BORDER),
                        StrokeKind::Inside,
                    );
                    ui.painter().rect_stroke(
                        prect,
                        CornerRadius::same(8),
                        Stroke::new(1.0, POPUP_OUTER_BORDER),
                        StrokeKind::Inside,
                    );

                    for (idx, item) in items.iter().enumerate() {
                        let row_top = prect.min.y + 6.0 + (idx as f32) * row_h;
                        let row_rect = Rect::from_min_size(
                            Pos2::new(prect.min.x, row_top),
                            Vec2::new(prect.width(), row_h),
                        );
                        // `VEComboBox.qml:530-543`: `backRect` inset `6px` L/R, `3px` T/B, `radius: 4`.
                        let back_rect = Rect::from_min_max(
                            Pos2::new(row_rect.min.x + 6.0, row_rect.min.y + 3.0),
                            Pos2::new(row_rect.max.x - 6.0, row_rect.max.y - 3.0),
                        );
                        let resp = ui.interact(
                            back_rect,
                            egui::Id::NULL.with(("voiceover_dev_item", idx)),
                            Sense::click(),
                        );
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            ui.painter().rect_filled(back_rect, CornerRadius::same(4), POPUP_HOVER);
                        }
                        let is_selected = if vo.input_devices.is_empty() {
                            idx == 0
                        } else {
                            vo.selected_device_idx == Some(idx)
                        };
                        if is_selected {
                            // `VEComboBox.qml:545-556`: `hook_28x28.svg` (`28×28`, `leftMargin: 6`).
                            let check_rect = Rect::from_min_size(
                                Pos2::new(prect.min.x + 6.0, row_top),
                                Vec2::new(28.0, 28.0),
                            );
                            ui.painter().image(
                                editor_icons.menu_check_cyan.id(),
                                check_rect,
                                uv,
                                Color32::WHITE,
                            );
                        }
                        let bg = if resp.hovered() { POPUP_HOVER } else { POPUP_BG };
                        let label = truncate_elide(item, 28);
                        // `VEComboBox.qml:659`: text starts immediately at `image.right` (`6 + 28 = 34`).
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(prect.min.x + 34.0, row_rect.center().y),
                            &label,
                            11.0,
                            CtWeight::Regular,
                            TEXT_PRIMARY,
                            bg,
                        );
                        if resp.clicked() {
                            if !vo.input_devices.is_empty() {
                                vo.selected_device_idx = Some(idx);
                                vo.mic_status = MicrophoneStatus::Listening;
                            }
                            vo.device_dropdown_open = false;
                        }
                    }
                });
        }
    }

    outcome
}

/// Encodes 16-bit signed little-endian mono PCM samples as a standard 44-byte RIFF/WAVE file.
#[must_use]
pub fn encode_wav_pcm16_mono(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36u32.saturating_add(data_bytes);
    let byte_rate = sample_rate * 2;
    let mut out = Vec::with_capacity(44 + samples.len() * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

fn paint_voiceover_checkbox(
    painter: &egui::Painter,
    rect: Rect,
    checked: bool,
    unchecked_bg: Color32,
    editor_icons: &EditorIconTextures,
) {
    let fill = if checked { BRAND_CYAN } else { unchecked_bg };
    painter.rect_filled(rect, CornerRadius::same(4), fill);
    if checked {
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(editor_icons.checkbox_checked.id(), rect, uv, Color32::WHITE);
    }
}

fn truncate_elide(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max_chars.saturating_sub(1)).collect();
    out.push('…');
    out
}

// ---------------------------------------------------------------------------
// Pure-Win32 WinMM Audio Input Enumeration & Real-Time Level Monitor
// ---------------------------------------------------------------------------

/// Enumerates live OS audio capture devices via Win32 `winmm.dll` (`waveInGetNumDevs` /
/// `waveInGetDevCapsW`). Returns an empty `Vec` when no microphone is connected.
#[must_use]
pub fn enumerate_audio_input_devices() -> Vec<String> {
    #[cfg(target_os = "windows")]
    {
        #[repr(C)]
        struct WaveInCapsW {
            w_mid: u16,
            w_pid: u16,
            v_driver_version: u32,
            sz_pname: [u16; 32],
            dw_formats: u32,
            w_channels: u16,
            w_reserved1: u16,
        }

        #[link(name = "winmm")]
        unsafe extern "system" {
            fn waveInGetNumDevs() -> u32;
            fn waveInGetDevCapsW(
                u_device_id: usize,
                pwic: *mut WaveInCapsW,
                cbwic: u32,
            ) -> u32;
        }

        // SAFETY: `waveInGetNumDevs` takes no pointers and returns the count of capture devices.
        let count = unsafe { waveInGetNumDevs() };
        let mut names = Vec::with_capacity(count as usize);
        for idx in 0..count {
            let mut caps = WaveInCapsW {
                w_mid: 0,
                w_pid: 0,
                v_driver_version: 0,
                sz_pname: [0u16; 32],
                dw_formats: 0,
                w_channels: 0,
                w_reserved1: 0,
            };
            // SAFETY: `caps` is properly sized & aligned for `WAVEINCAPSW` (80 bytes).
            let res = unsafe {
                waveInGetDevCapsW(
                    idx as usize,
                    &mut caps,
                    std::mem::size_of::<WaveInCapsW>() as u32,
                )
            };
            if res == 0 {
                let end = caps
                    .sz_pname
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(caps.sz_pname.len());
                let name = String::from_utf16_lossy(&caps.sz_pname[..end])
                    .trim()
                    .to_string();
                if !name.is_empty() {
                    names.push(name);
                }
            }
        }
        names
    }
    #[cfg(not(target_os = "windows"))]
    {
        Vec::new()
    }
}

#[cfg(target_os = "windows")]
fn run_winmm_input_monitor(
    device_index: u32,
    stop: Arc<AtomicBool>,
    capturing: Arc<AtomicBool>,
    gain_bits: Arc<AtomicU32>,
    peak_bits: Arc<AtomicU32>,
    device_in_use: Arc<AtomicBool>,
    pcm_samples: Arc<Mutex<Vec<i16>>>,
) {
    use std::ffi::c_void;

    const WAVE_FORMAT_PCM: u16 = 1;
    const CALLBACK_NULL: u32 = 0;
    const WHDR_DONE: u32 = 0x0000_0001;
    const MMSYSERR_NOERROR: u32 = 0;
    const MMSYSERR_ALLOCATED: u32 = 4;

    #[repr(C)]
    struct WaveFormatEx {
        w_format_tag: u16,
        n_channels: u16,
        n_samples_per_sec: u32,
        n_avg_bytes_per_sec: u32,
        n_block_align: u16,
        w_bits_per_sample: u16,
        cb_size: u16,
    }

    #[repr(C)]
    struct WaveHdr {
        lp_data: *mut u8,
        dw_buffer_length: u32,
        dw_bytes_recorded: u32,
        dw_user: usize,
        dw_flags: u32,
        dw_loops: u32,
        lp_next: *mut WaveHdr,
        reserved: usize,
    }

    #[link(name = "winmm")]
    unsafe extern "system" {
        fn waveInOpen(
            phwi: *mut *mut c_void,
            u_device_id: u32,
            pwfx: *const WaveFormatEx,
            dw_callback: usize,
            dw_instance: usize,
            fdw_open: u32,
        ) -> u32;
        fn waveInPrepareHeader(hwi: *mut c_void, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveInUnprepareHeader(hwi: *mut c_void, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveInAddBuffer(hwi: *mut c_void, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveInStart(hwi: *mut c_void) -> u32;
        fn waveInReset(hwi: *mut c_void) -> u32;
        fn waveInClose(hwi: *mut c_void) -> u32;
    }

    let fmt = WaveFormatEx {
        w_format_tag: WAVE_FORMAT_PCM,
        n_channels: 1,
        n_samples_per_sec: 44_100,
        n_avg_bytes_per_sec: 88_200,
        n_block_align: 2,
        w_bits_per_sample: 16,
        cb_size: 0,
    };

    let mut hwi: *mut c_void = std::ptr::null_mut();
    // SAFETY: valid `WaveFormatEx` and out-pointer on stack.
    let open_res = unsafe { waveInOpen(&mut hwi, device_index, &fmt, 0, 0, CALLBACK_NULL) };
    if open_res != MMSYSERR_NOERROR || hwi.is_null() {
        if open_res == MMSYSERR_ALLOCATED {
            device_in_use.store(true, Ordering::Release);
        }
        return;
    }

    const BUF_COUNT: usize = 3;
    const BUF_SAMPLES: usize = 1024;
    const BUF_BYTES: usize = BUF_SAMPLES * 2;
    let mut buffers: Vec<Vec<u8>> = (0..BUF_COUNT).map(|_| vec![0u8; BUF_BYTES]).collect();
    let mut hdrs: Vec<WaveHdr> = buffers
        .iter_mut()
        .map(|b| WaveHdr {
            lp_data: b.as_mut_ptr(),
            dw_buffer_length: BUF_BYTES as u32,
            dw_bytes_recorded: 0,
            dw_user: 0,
            dw_flags: 0,
            dw_loops: 0,
            lp_next: std::ptr::null_mut(),
            reserved: 0,
        })
        .collect();

    let hdr_sz = std::mem::size_of::<WaveHdr>() as u32;
    // SAFETY: `buffers` and `hdrs` remain pinned in memory until after `waveInReset` + `waveInUnprepareHeader`.
    unsafe {
        for hdr in &mut hdrs {
            if waveInPrepareHeader(hwi, hdr, hdr_sz) == MMSYSERR_NOERROR {
                let _ = waveInAddBuffer(hwi, hdr, hdr_sz);
            }
        }
        let _ = waveInStart(hwi);
    }

    while !stop.load(Ordering::Acquire) {
        let mut got_any = false;
        for idx in 0..BUF_COUNT {
            if (hdrs[idx].dw_flags & WHDR_DONE) != 0 {
                got_any = true;
                let recorded = (hdrs[idx].dw_bytes_recorded as usize).min(BUF_BYTES);
                let is_cap = capturing.load(Ordering::Acquire);
                let gain = f32::from_bits(gain_bits.load(Ordering::Relaxed)).clamp(0.0, 2.0);
                let mut peak = 0.0_f32;
                let mut chunk_pcm = if is_cap {
                    Vec::with_capacity(recorded / 2)
                } else {
                    Vec::new()
                };
                for chunk in buffers[idx][..recorded].chunks_exact(2) {
                    let raw_i16 = i16::from_le_bytes([chunk[0], chunk[1]]);
                    let s = raw_i16 as f32 / 32768.0;
                    peak = peak.max(s.abs());
                    if is_cap {
                        let scaled = (f32::from(raw_i16) * gain).clamp(-32768.0, 32767.0).round() as i16;
                        chunk_pcm.push(scaled);
                    }
                }
                if !chunk_pcm.is_empty() {
                    if let Ok(mut guard) = pcm_samples.lock() {
                        // Cap buffer at ~10 minutes mono 44.1kHz (~52 MB) to prevent runaway RAM.
                        if guard.len() < (VOICEOVER_SAMPLE_RATE as usize) * 600 {
                            guard.extend_from_slice(&chunk_pcm);
                        }
                    }
                }
                peak_bits.store(peak.to_bits(), Ordering::Relaxed);
                hdrs[idx].dw_bytes_recorded = 0;
                // SAFETY: buffer was returned (`WHDR_DONE`) and stays prepared.
                unsafe {
                    let _ = waveInAddBuffer(hwi, &mut hdrs[idx], hdr_sz);
                }
            }
        }
        if !got_any {
            std::thread::sleep(std::time::Duration::from_millis(12));
        }
    }

    // SAFETY: reset flushes all pending buffers back to app before unpreparing and closing.
    unsafe {
        let _ = waveInReset(hwi);
        for hdr in &mut hdrs {
            let _ = waveInUnprepareHeader(hwi, hdr, hdr_sz);
        }
        let _ = waveInClose(hwi);
    }
}

/// Computes CapCut `.waveDataV2` (`21`-frame / `2,100 Hz` at `44.1 kHz`) normalized peak buckets
/// directly from captured 16-bit mono PCM samples (`max(|s|) / 32768.0`, capped at `262_144` buckets).
#[must_use]
pub fn compute_pcm16_waveform_peaks(samples: &[i16]) -> Vec<f32> {
    const FRAMES_PER_PEAK: usize = 21;
    const MAX_PEAKS: usize = 262_144;
    if samples.is_empty() {
        return Vec::new();
    }
    let mut peaks = Vec::with_capacity(samples.len().div_ceil(FRAMES_PER_PEAK));
    for chunk in samples.chunks(FRAMES_PER_PEAK) {
        let mut bucket_peak = 0.0_f32;
        for &s in chunk {
            let mag = (f32::from(s).abs() / 32768.0).min(1.0);
            if mag > bucket_peak {
                bucket_peak = mag;
            }
        }
        peaks.push(bucket_peak);
    }
    while peaks.len() > MAX_PEAKS {
        let mut next = Vec::with_capacity(peaks.len().div_ceil(2));
        for pair in peaks.chunks(2) {
            next.push(if pair.len() == 2 {
                pair[0].max(pair[1])
            } else {
                pair[0]
            });
        }
        peaks = next;
    }
    peaks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voiceover_dialog_layout_matches_capcut_record_dialog_qml() {
        let win = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0));
        let layout = compute_voiceover_dialog_layout(win, None, false);

        assert_eq!(layout.dialog_rect.width(), 290.0);
        assert_eq!(layout.dialog_rect.height(), 532.0);
        assert_eq!(layout.titlebar_rect.height(), 36.0);
        assert_eq!(layout.close_btn_rect.size(), Vec2::new(32.0, 32.0));
        assert_eq!(layout.card_rect.size(), Vec2::new(258.0, 280.0));
        assert_eq!(layout.card_rect.min.x - layout.dialog_rect.min.x, 16.0);
        assert_eq!(layout.card_rect.min.y - layout.titlebar_rect.max.y, 16.0);
        assert_eq!(layout.record_btn_rect.size(), Vec2::new(48.0, 48.0));
        assert_eq!(layout.record_btn_rect.min.x - layout.card_rect.min.x, 12.0);
        assert_eq!(layout.record_btn_rect.min.y - layout.card_rect.min.y, 24.0);
        assert_eq!(layout.vu_meter_rect.size(), Vec2::new(234.0, 24.0));
        assert_eq!(layout.combo_rect.size(), Vec2::new(234.0, 22.0));
        assert_eq!(layout.spinbox_rect.size(), Vec2::new(54.0, 22.0));
        assert_eq!(layout.stepper_rect.size(), Vec2::new(16.0, 22.0));
        assert_eq!(layout.stepper_rect.min.x - layout.spinbox_rect.max.x, 2.0);
        assert_eq!(layout.slider_track_rect.width(), 142.0);
        assert_eq!(layout.echo_checkbox_rect.size(), Vec2::new(12.0, 12.0));
        assert_eq!(layout.mute_checkbox_rect.size(), Vec2::new(12.0, 12.0));
        assert_eq!(layout.enhance_checkbox_rect.size(), Vec2::new(12.0, 12.0));

        // Compact recording mode shrinks window to `290×193` and card to `258×124`.
        let compact = compute_voiceover_dialog_layout(win, None, true);
        assert_eq!(compact.dialog_rect.size(), Vec2::new(290.0, 193.0));
        assert_eq!(compact.card_rect.size(), Vec2::new(258.0, 124.0));
    }

    #[test]
    fn voiceover_state_device_detection_volume_and_timer_behave_like_capcut() {
        let mut vo = VoiceoverDialogState::default();
        assert_eq!(vo.selected_device_label(), "None");
        assert_eq!(vo.mic_status, MicrophoneStatus::EmptyDevice);
        assert_eq!(vo.volume, 100);
        assert_eq!(vo.timer_text(0.0), "00:00:00");
        assert_eq!(vo.status_text(0.0), "Recording not started");

        // Trying to start recording with no mic refuses cleanly with CapCut's message.
        let res = vo.toggle_record(10.0, 2.0, None);
        assert_eq!(res.toast.as_deref(), Some("Microphone not detected"));
        assert!(res.recorded.is_none());
        assert!(!vo.is_recording_or_countdown());

        // Detecting a device switches label & status to `Microphone connected`.
        vo.apply_enumerated_devices(vec!["USB Condenser Mic".into(), "Line In".into()]);
        assert_eq!(vo.selected_device_label(), "USB Condenser Mic");
        assert_eq!(vo.mic_status, MicrophoneStatus::Listening);

        // Volume clamps cleanly to `0..=200`.
        vo.set_volume(250);
        assert_eq!(vo.volume, 200);
        vo.set_volume(-10);
        assert_eq!(vo.volume, 0);
        vo.set_volume(100);
        assert_eq!(vo.volume, 100);

        // `Mute project` only silences timeline audio when Voiceover dialog is open + checked.
        vo.mute_project = true;
        assert!(!vo.should_mute_project_audio());
        vo.open = true;
        assert!(vo.should_mute_project_audio());

        // 30fps timecode format (`HH:MM:SS:FF`) matches `RecordDialog.qml:316-321`.
        assert_eq!(format_record_timecode(0), "00:00:00:00");
        assert_eq!(format_record_timecode(1_000), "00:00:01:00");
        assert_eq!(format_record_timecode(65_500), "00:01:05:15");
        assert_eq!(format_record_timecode(3_661_990), "01:01:01:29");

        // RIFF/WAVE mono 16-bit PCM encoder writes an exact 44-byte header + sample payload.
        let wav = encode_wav_pcm16_mono(&[0, 16384, -16384, 32767], 44_100);
        assert_eq!(wav.len(), 44 + 8);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes([wav[4], wav[5], wav[6], wav[7]]), 44);
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]), 44_100);
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]), 8);
        let peaks = compute_pcm16_waveform_peaks(&[0; 21].into_iter().chain([16384; 21]).collect::<Vec<_>>());
        assert_eq!(peaks.len(), 2);
        assert_eq!(peaks[0], 0.0);
        assert!((peaks[1] - 0.5).abs() < 1e-4);
    }
}
