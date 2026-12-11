//! Real-time video + stereo audio playback engine for the Editor Player panel.
//!
//! Uses `ffmpeg` raw RGBA pipe for smooth 30fps video decoding and Win32 `winmm.dll`
//! (`waveOut*`) for real-time 44.1 kHz 16-bit stereo audio playback + live stereo L/R RMS
//! metering (`AudioIndicatorIcon.qml`), requiring zero external Cargo crates.

use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use capcut_core::editor::{ImportedMediaAsset, MediaAssetKind};
use eframe::egui;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Snapshot polled once per UI frame from the active playback engine.
pub struct PlaybackUpdate {
    pub frame: Option<egui::ColorImage>,
    pub current_time_secs: f64,
    pub audio_levels: [f32; 2],
    pub finished: bool,
}

struct PlaybackShared {
    latest_frame: Option<(u32, u32, Vec<u8>)>,
    current_time_secs: f64,
    audio_levels: [f32; 2],
    finished: bool,
}

/// Active background video + audio playback session for one imported media asset.
pub struct VideoPlaybackEngine {
    pub asset_id: u64,
    pub target_w: u32,
    pub target_h: u32,
    stop_flag: Arc<AtomicBool>,
    shared: Arc<Mutex<PlaybackShared>>,
    video_thread: Option<std::thread::JoinHandle<()>>,
    audio_thread: Option<std::thread::JoinHandle<()>>,
}

impl VideoPlaybackEngine {
    /// Starts synchronized video frame streaming + stereo audio output from `start_secs`,
    /// decoding with Lanczos-3 directly at the Player viewport's physical pixel dimensions.
    pub fn start(
        asset: &ImportedMediaAsset,
        start_secs: f64,
        target_phys: (u32, u32),
        ctx: egui::Context,
    ) -> Self {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let shared = Arc::new(Mutex::new(PlaybackShared {
            latest_frame: None,
            current_time_secs: start_secs,
            audio_levels: [0.0, 0.0],
            finished: false,
        }));

        let path = asset.path.clone();
        let duration_secs = asset.duration_secs.max(0.1);
        let play_fps = asset.fps.clamp(15.0, 30.0) as f64;
        let (play_w, play_h) = compute_viewport_playback_dimensions(
            asset.width,
            asset.height,
            target_phys.0,
            target_phys.1,
        );

        let video_thread = if asset.kind == MediaAssetKind::Video {
            let v_stop = Arc::clone(&stop_flag);
            let v_shared = Arc::clone(&shared);
            let v_path = path.clone();
            let v_ctx = ctx.clone();
            Some(std::thread::spawn(move || {
                run_video_decode_loop(
                    &v_path,
                    start_secs,
                    duration_secs,
                    play_w,
                    play_h,
                    play_fps,
                    &v_stop,
                    &v_shared,
                    &v_ctx,
                );
            }))
        } else {
            None
        };

        let audio_thread = if asset.kind == MediaAssetKind::Video || asset.kind == MediaAssetKind::Audio {
            let a_stop = Arc::clone(&stop_flag);
            let a_shared = Arc::clone(&shared);
            let a_path = path;
            let a_ctx = ctx;
            let mark_eof = asset.kind == MediaAssetKind::Audio;
            Some(std::thread::spawn(move || {
                run_audio_playback_loop(
                    &a_path,
                    start_secs,
                    mark_eof,
                    &a_stop,
                    &a_shared,
                    &a_ctx,
                );
            }))
        } else {
            None
        };

        Self {
            asset_id: asset.id,
            target_w: play_w,
            target_h: play_h,
            stop_flag,
            shared,
            video_thread,
            audio_thread,
        }
    }

    /// Takes any newly decoded RGBA frame + current playback time, stereo audio levels, and EOF flag.
    pub fn poll(&self) -> PlaybackUpdate {
        let mut guard = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        let frame = guard.latest_frame.take().map(|(w, h, rgba)| {
            egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba)
        });
        PlaybackUpdate {
            frame,
            current_time_secs: guard.current_time_secs,
            audio_levels: guard.audio_levels,
            finished: guard.finished,
        }
    }

    /// Signals background decoders/audio output to halt immediately without stalling the UI thread.
    pub fn stop_nonblocking(&mut self) {
        self.stop_flag.store(true, Ordering::Release);
        let vt = self.video_thread.take();
        let at = self.audio_thread.take();
        if vt.is_some() || at.is_some() {
            std::thread::spawn(move || {
                if let Some(h) = vt {
                    let _ = h.join();
                }
                if let Some(h) = at {
                    let _ = h.join();
                }
            });
        }
    }
}

impl Drop for VideoPlaybackEngine {
    fn drop(&mut self) {
        self.stop_nonblocking();
    }
}

/// Computes even-aligned `(width, height)` for live playback capped at `max_side` px.
pub fn compute_playback_dimensions(src_w: u32, src_h: u32, max_side: u32) -> (u32, u32) {
    if src_w == 0 || src_h == 0 {
        return (480, 270);
    }
    let scale = (max_side as f32 / src_w.max(src_h) as f32).min(1.0);
    let w = (((src_w as f32 * scale).round() as u32).max(2) / 2) * 2;
    let h = (((src_h as f32 * scale).round() as u32).max(2) / 2) * 2;
    (w.max(2), h.max(2))
}

/// Computes exact even-aligned physical-pixel `(width, height)` that fits `src_w × src_h` inside
/// the Player's physical viewport `target_phys_w × target_phys_h` without upscaling past native
/// source resolution (capped at `1440px` max side for smooth real-time 30fps playback).
pub fn compute_viewport_playback_dimensions(
    src_w: u32,
    src_h: u32,
    target_phys_w: u32,
    target_phys_h: u32,
) -> (u32, u32) {
    if src_w == 0 || src_h == 0 {
        return if target_phys_w >= 2 && target_phys_h >= 2 {
            ((target_phys_w & !1).max(2), (target_phys_h & !1).max(2))
        } else {
            (960, 540)
        };
    }
    if target_phys_w < 2 || target_phys_h < 2 {
        return compute_playback_dimensions(src_w, src_h, 1080);
    }
    let tw = (target_phys_w & !1).max(2);
    let th = (target_phys_h & !1).max(2);
    // If the caller already fitted `(tw, th)` to the video's aspect ratio (within 2px rounding)
    // and within both native resolution and the 1440px cap, lock 1:1 to exact display pixels so
    // GPU rendering performs zero fractional stretching.
    let aspect_diff = ((tw as i64) * (src_h as i64) - (th as i64) * (src_w as i64)).abs();
    if tw <= src_w
        && th <= src_h
        && tw <= 1440
        && th <= 1440
        && aspect_diff <= 2 * (src_w.max(src_h) as i64)
    {
        return (tw, th);
    }
    let fit_scale = (tw as f32 / src_w as f32).min(th as f32 / src_h as f32);
    let cap_scale = (1440.0 / src_w.max(src_h) as f32).min(1.0);
    let scale = fit_scale.min(cap_scale);
    let w = (((src_w as f32 * scale).round() as u32).max(2) / 2) * 2;
    let h = (((src_h as f32 * scale).round() as u32).max(2) / 2) * 2;
    (w.max(2), h.max(2))
}

/// Maps 16-bit PCM stereo chunk to `[left, right]` meter ratios in `0.0..=1.0` matching
/// CapCut's `AudioIndicatorIcon.qml` (`-48 dB .. 0 dB` range).
pub fn pcm16_stereo_levels(bytes: &[u8]) -> [f32; 2] {
    if bytes.len() < 4 {
        return [0.0, 0.0];
    }
    let mut sum_l = 0.0_f64;
    let mut sum_r = 0.0_f64;
    let mut frames = 0_usize;
    for chunk in bytes.chunks_exact(4) {
        let l = i16::from_le_bytes([chunk[0], chunk[1]]) as f64 / 32768.0;
        let r = i16::from_le_bytes([chunk[2], chunk[3]]) as f64 / 32768.0;
        sum_l += l * l;
        sum_r += r * r;
        frames += 1;
    }
    if frames == 0 {
        return [0.0, 0.0];
    }
    let rms_to_ratio = |rms: f64| -> f32 {
        if rms <= 1e-5 {
            return 0.0;
        }
        let db = 20.0 * rms.log10();
        ((db + 48.0) / 48.0).clamp(0.0, 1.0) as f32
    };
    [
        rms_to_ratio((sum_l / frames as f64).sqrt()),
        rms_to_ratio((sum_r / frames as f64).sqrt()),
    ]
}

fn hidden_ffmpeg() -> Command {
    let mut cmd = Command::new("ffmpeg");
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

#[allow(clippy::too_many_arguments)]
fn run_video_decode_loop(
    path: &str,
    start_secs: f64,
    duration_secs: f64,
    w: u32,
    h: u32,
    play_fps: f64,
    stop: &AtomicBool,
    shared: &Mutex<PlaybackShared>,
    ctx: &egui::Context,
) {
    // High-sharpness Lanczos-3 downscale with accurate rounding + full chroma interpolation,
    // matching CapCut's native-DPI Player sharpness (avoids `fast_bilinear` text smearing).
    let vf = format!(
        "scale={w}:{h}:flags=lanczos+accurate_rnd+full_chroma_int,fps={play_fps:.3}"
    );
    let seek = format!("{:.3}", start_secs.max(0.0));
    let Ok(mut child) = hidden_ffmpeg()
        .args(["-v", "error", "-ss", &seek, "-i", path, "-an", "-vf", &vf])
        .args(["-f", "rawvideo", "-pix_fmt", "rgba", "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        if let Ok(mut g) = shared.lock() {
            g.finished = true;
        }
        ctx.request_repaint();
        return;
    };

    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return;
    };

    let frame_bytes = (w as usize) * (h as usize) * 4;
    let mut buf = vec![0u8; frame_bytes];
    let mut t0: Option<Instant> = None;
    let mut frame_idx: u64 = 0;

    while !stop.load(Ordering::Acquire) {
        if stdout.read_exact(&mut buf).is_err() {
            break;
        }
        let anchor = *t0.get_or_insert_with(Instant::now);
        let target_elapsed = (frame_idx as f64) / play_fps;
        while !stop.load(Ordering::Acquire) {
            let elapsed = anchor.elapsed().as_secs_f64();
            if elapsed >= target_elapsed {
                break;
            }
            let rem = target_elapsed - elapsed;
            std::thread::sleep(Duration::from_millis((rem * 1000.0).min(5.0).max(1.0) as u64));
        }
        if stop.load(Ordering::Acquire) {
            break;
        }
        let cur_time = (start_secs + target_elapsed).min(duration_secs);
        if let Ok(mut g) = shared.lock() {
            g.latest_frame = Some((w, h, buf.clone()));
            g.current_time_secs = cur_time;
        }
        ctx.request_repaint();
        frame_idx += 1;
    }

    let _ = child.kill();
    let _ = child.wait();

    if !stop.load(Ordering::Acquire) {
        if let Ok(mut g) = shared.lock() {
            g.finished = true;
            g.audio_levels = [0.0, 0.0];
        }
        ctx.request_repaint();
    }
}

#[cfg(target_os = "windows")]
fn run_audio_playback_loop(
    path: &str,
    start_secs: f64,
    mark_eof: bool,
    stop: &AtomicBool,
    shared: &Mutex<PlaybackShared>,
    ctx: &egui::Context,
) {
    #[repr(C, packed)]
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
        fn waveOutOpen(
            phwo: *mut isize,
            u_device_id: u32,
            pwfx: *const WaveFormatEx,
            dw_callback: usize,
            dw_instance: usize,
            fdw_open: u32,
        ) -> u32;
        fn waveOutPrepareHeader(hwo: isize, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutWrite(hwo: isize, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutUnprepareHeader(hwo: isize, pwh: *mut WaveHdr, cbwh: u32) -> u32;
        fn waveOutReset(hwo: isize) -> u32;
        fn waveOutClose(hwo: isize) -> u32;
    }

    const WAVE_MAPPER: u32 = 0xFFFF_FFFF;
    const WAVE_FORMAT_PCM: u16 = 1;
    const WHDR_DONE: u32 = 0x0000_0001;
    const WHDR_PREPARED: u32 = 0x0000_0002;
    const SAMPLE_RATE: u32 = 44_100;
    const CHANNELS: u16 = 2;
    const BITS: u16 = 16;
    const BLOCK_ALIGN: u16 = CHANNELS * (BITS / 8);
    // ~40ms chunk of 44.1 kHz 16-bit stereo PCM (1764 frames * 4 bytes = 7056 bytes).
    const CHUNK_BYTES: usize = 7056;
    const RING_SLOTS: usize = 4;

    let seek = format!("{:.3}", start_secs.max(0.0));
    let Ok(mut child) = hidden_ffmpeg()
        .args(["-v", "error", "-ss", &seek, "-i", path, "-vn"])
        .args(["-f", "s16le", "-ac", "2", "-ar", "44100", "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return;
    };

    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return;
    };

    let fmt = WaveFormatEx {
        w_format_tag: WAVE_FORMAT_PCM,
        n_channels: CHANNELS,
        n_samples_per_sec: SAMPLE_RATE,
        n_avg_bytes_per_sec: SAMPLE_RATE * (BLOCK_ALIGN as u32),
        n_block_align: BLOCK_ALIGN,
        w_bits_per_sample: BITS,
        cb_size: 0,
    };

    let mut hwo: isize = 0;
    // SAFETY: `fmt` and `hwo` are valid stack-allocated structs for `waveOutOpen`.
    let open_res = unsafe { waveOutOpen(&mut hwo, WAVE_MAPPER, &fmt, 0, 0, 0) };
    if open_res != 0 || hwo == 0 {
        let _ = child.kill();
        let _ = child.wait();
        return;
    }

    let hdr_size = std::mem::size_of::<WaveHdr>() as u32;
    let mut buffers: Vec<Box<[u8]>> = (0..RING_SLOTS)
        .map(|_| vec![0u8; CHUNK_BYTES].into_boxed_slice())
        .collect();
    let mut headers: Vec<Box<WaveHdr>> = (0..RING_SLOTS)
        .map(|i| {
            Box::new(WaveHdr {
                lp_data: buffers[i].as_mut_ptr(),
                dw_buffer_length: 0,
                dw_bytes_recorded: 0,
                dw_user: 0,
                dw_flags: WHDR_DONE,
                dw_loops: 0,
                lp_next: std::ptr::null_mut(),
                reserved: 0,
            })
        })
        .collect();

    let mut slot = 0_usize;
    let mut total_bytes_queued = 0_u64;
    let mut read_tmp = vec![0u8; CHUNK_BYTES];

    while !stop.load(Ordering::Acquire) {
        let mut filled = 0_usize;
        while filled < CHUNK_BYTES && !stop.load(Ordering::Acquire) {
            match stdout.read(&mut read_tmp[filled..]) {
                Ok(0) => break,
                Ok(n) => filled += n,
                Err(_) => {
                    filled = 0;
                    break;
                }
            }
        }
        if filled < 4 || stop.load(Ordering::Acquire) {
            break;
        }
        // Align down to 4-byte stereo frame boundary.
        let valid_len = (filled / 4) * 4;

        // Wait until the ring slot finishes playing.
        while !stop.load(Ordering::Acquire) {
            let flags = unsafe { std::ptr::read_volatile(&headers[slot].dw_flags) };
            if (flags & WHDR_DONE) != 0 {
                break;
            }
            std::thread::sleep(Duration::from_millis(4));
        }
        if stop.load(Ordering::Acquire) {
            break;
        }

        // SAFETY: Slot is marked `WHDR_DONE`, so Windows is no longer reading its buffer.
        unsafe {
            if (headers[slot].dw_flags & WHDR_PREPARED) != 0 {
                waveOutUnprepareHeader(hwo, headers[slot].as_mut(), hdr_size);
            }
            buffers[slot][..valid_len].copy_from_slice(&read_tmp[..valid_len]);
            headers[slot].lp_data = buffers[slot].as_mut_ptr();
            headers[slot].dw_buffer_length = valid_len as u32;
            headers[slot].dw_flags = 0;
            if waveOutPrepareHeader(hwo, headers[slot].as_mut(), hdr_size) == 0 {
                let _ = waveOutWrite(hwo, headers[slot].as_mut(), hdr_size);
            }
        }

        let levels = pcm16_stereo_levels(&read_tmp[..valid_len]);
        total_bytes_queued += valid_len as u64;
        if let Ok(mut g) = shared.lock() {
            g.audio_levels = levels;
            if mark_eof {
                let played_secs = total_bytes_queued as f64 / (SAMPLE_RATE as f64 * BLOCK_ALIGN as f64);
                g.current_time_secs = start_secs + played_secs;
            }
        }
        ctx.request_repaint();
        slot = (slot + 1) % RING_SLOTS;
    }

    if stop.load(Ordering::Acquire) {
        // SAFETY: `hwo` is a valid open `HWAVEOUT`; reset halts playback immediately.
        unsafe {
            let _ = waveOutReset(hwo);
        }
    } else {
        // Drain queued audio buffers smoothly on natural EOF.
        let drain_start = Instant::now();
        while !stop.load(Ordering::Acquire) && drain_start.elapsed() < Duration::from_millis(220) {
            let all_done = headers.iter().all(|h| {
                let flags = unsafe { std::ptr::read_volatile(&h.dw_flags) };
                (flags & WHDR_DONE) != 0 || (flags & WHDR_PREPARED) == 0
            });
            if all_done {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        unsafe {
            let _ = waveOutReset(hwo);
        }
    }

    // SAFETY: Playback has been reset; unprepare every header before dropping boxes and closing device.
    unsafe {
        for h in &mut headers {
            if (h.dw_flags & WHDR_PREPARED) != 0 {
                let _ = waveOutUnprepareHeader(hwo, h.as_mut(), hdr_size);
            }
        }
        let _ = waveOutClose(hwo);
    }

    let _ = child.kill();
    let _ = child.wait();

    if let Ok(mut g) = shared.lock() {
        g.audio_levels = [0.0, 0.0];
        if mark_eof && !stop.load(Ordering::Acquire) {
            g.finished = true;
        }
    }
    ctx.request_repaint();
}

#[cfg(not(target_os = "windows"))]
fn run_audio_playback_loop(
    _path: &str,
    _start_secs: f64,
    _mark_eof: bool,
    _stop: &AtomicBool,
    _shared: &Mutex<PlaybackShared>,
    _ctx: &egui::Context,
) {
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playback_dimensions_preserve_aspect_and_even_alignment() {
        assert_eq!(compute_playback_dimensions(1080, 1920, 540), (304, 540));
        assert_eq!(compute_playback_dimensions(1920, 1080, 540), (540, 304));
        assert_eq!(compute_playback_dimensions(360, 640, 540), (304, 540));
        assert_eq!(compute_playback_dimensions(0, 0, 540), (480, 270));

        // 1:1 physical-pixel viewport matching (never upscales small video, supports HiDPI sharply).
        assert_eq!(compute_viewport_playback_dimensions(576, 1080, 294, 552), (294, 552));
        assert_eq!(compute_viewport_playback_dimensions(1080, 1920, 442, 828), (442, 786));
        assert_eq!(compute_viewport_playback_dimensions(400, 720, 800, 1440), (400, 720));
        assert_eq!(compute_viewport_playback_dimensions(2160, 3840, 1200, 2000), (810, 1440));
    }

    #[test]
    fn stereo_pcm_levels_map_silence_and_full_scale_cleanly() {
        let silent = vec![0u8; 64];
        assert_eq!(pcm16_stereo_levels(&silent), [0.0, 0.0]);

        let mut loud = Vec::with_capacity(64);
        for _ in 0..16 {
            loud.extend_from_slice(&i16::MAX.to_le_bytes());
            loud.extend_from_slice(&0i16.to_le_bytes());
        }
        let [l, r] = pcm16_stereo_levels(&loud);
        assert!(l > 0.95);
        assert_eq!(r, 0.0);
    }
}
