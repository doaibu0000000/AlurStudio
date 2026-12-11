//! Native Windows file picker ("Select a media resource") + asynchronous `ffprobe`/`ffmpeg`
//! media metadata probing and preview-frame decoding for the Editor Media panel.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;

use capcut_core::editor::MediaAssetKind;
use eframe::egui;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Result of probing and decoding a single imported media file off the UI thread.
pub struct LoadedMediaFile {
    pub path: String,
    pub file_name: String,
    pub kind: MediaAssetKind,
    pub duration_secs: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub preview_image: Option<egui::ColorImage>,
    pub filmstrip_image: Option<egui::ColorImage>,
    pub waveform_peaks: Vec<f32>,
    pub saved_hms: String,
}

/// Decodes a single video frame at an arbitrary timestamp (`time_secs`) on a background thread
/// using Lanczos-3 scaling matched 1:1 to `target_phys` (when provided) for razor-sharp Player stills.
pub fn decode_video_frame_at_async(
    asset_id: u64,
    seq: u64,
    path: String,
    time_secs: f64,
    target_phys: Option<(u32, u32)>,
    ctx: egui::Context,
) -> mpsc::Receiver<(u64, u64, egui::ColorImage)> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        if let Some(img) = decode_video_frame_at(Path::new(&path), time_secs, target_phys) {
            let _ = tx.send((asset_id, seq, img));
            ctx.request_repaint();
        }
    });
    rx
}

/// Opens the native Windows `"Select a media resource"` file dialog on a background thread,
/// probes + extracts thumbnails for every selected file, and wakes `ctx` when ready.
pub fn open_media_file_dialog_async(ctx: egui::Context) -> mpsc::Receiver<Vec<LoadedMediaFile>> {
    let (tx, rx) = mpsc::channel();
    #[cfg(target_os = "windows")]
    let owner_hwnd = current_active_hwnd();

    std::thread::spawn(move || {
        #[cfg(target_os = "windows")]
        let paths = pick_media_files_win32(owner_hwnd);
        #[cfg(not(target_os = "windows"))]
        let paths: Vec<PathBuf> = Vec::new();

        if !paths.is_empty() {
            let loaded: Vec<LoadedMediaFile> =
                paths.iter().map(|p| probe_and_decode_file(p)).collect();
            let _ = tx.send(loaded);
            ctx.request_repaint();
        }
    });
    rx
}

/// Probes and decodes dropped/pre-selected file paths on a background thread.
pub fn load_media_paths_async(
    paths: Vec<PathBuf>,
    ctx: egui::Context,
) -> mpsc::Receiver<Vec<LoadedMediaFile>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        if !paths.is_empty() {
            let loaded: Vec<LoadedMediaFile> =
                paths.iter().map(|p| probe_and_decode_file(p)).collect();
            let _ = tx.send(loaded);
            ctx.request_repaint();
        }
    });
    rx
}

/// Formats the current local wall-clock time as `HH:MM:SS` for `"Auto saved: HH:MM:SS"`.
pub fn local_time_hms() -> String {
    #[cfg(target_os = "windows")]
    {
        #[repr(C)]
        struct SystemTime {
            year: u16,
            month: u16,
            day_of_week: u16,
            day: u16,
            hour: u16,
            minute: u16,
            second: u16,
            milliseconds: u16,
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetLocalTime(st: *mut SystemTime);
        }
        let mut st = SystemTime {
            year: 0,
            month: 0,
            day_of_week: 0,
            day: 0,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        // SAFETY: `st` is a properly aligned stack-allocated `SYSTEMTIME`.
        unsafe {
            GetLocalTime(&mut st);
        }
        format!("{:02}:{:02}:{:02}", st.hour, st.minute, st.second)
    }
    #[cfg(not(target_os = "windows"))]
    {
        "00:00:00".to_owned()
    }
}

#[cfg(target_os = "windows")]
fn current_active_hwnd() -> isize {
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetActiveWindow() -> isize;
    }
    // SAFETY: `GetActiveWindow` takes no arguments and returns a handle or 0.
    unsafe { GetActiveWindow() }
}

#[cfg(target_os = "windows")]
fn pick_media_files_win32(owner_hwnd: isize) -> Vec<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    #[repr(C)]
    struct OpenFileNameW {
        struct_size: u32,
        hwnd_owner: isize,
        h_instance: isize,
        lpstr_filter: *const u16,
        lpstr_custom_filter: *mut u16,
        n_max_cust_filter: u32,
        n_filter_index: u32,
        lpstr_file: *mut u16,
        n_max_file: u32,
        lpstr_file_title: *mut u16,
        n_max_file_title: u32,
        lpstr_initial_dir: *const u16,
        lpstr_title: *const u16,
        flags: u32,
        n_file_offset: u16,
        n_file_extension: u16,
        lpstr_def_ext: *const u16,
        l_cust_data: isize,
        lpfn_hook: isize,
        lp_template_name: *const u16,
        pv_reserved: *mut core::ffi::c_void,
        dw_reserved: u32,
        flags_ex: u32,
    }

    #[link(name = "comdlg32")]
    unsafe extern "system" {
        fn GetOpenFileNameW(lpofn: *mut OpenFileNameW) -> i32;
    }

    const OFN_NOCHANGEDIR: u32 = 0x0000_0008;
    const OFN_ALLOWMULTISELECT: u32 = 0x0000_0200;
    const OFN_PATHMUSTEXIST: u32 = 0x0000_0800;
    const OFN_FILEMUSTEXIST: u32 = 0x0000_1000;
    const OFN_EXPLORER: u32 = 0x0008_0000;

    let filter: Vec<u16> = "Media files (*.mpg;*.f4v;*.mov;*.mp4;*.mkv;*.avi;*.webm;*.wmv;*.m4v;*.jpg;*.jpeg;*.png;*.webp;*.bmp;*.mp3;*.wav;*.aac;*.flac;*.m4a)\0*.mpg;*.f4v;*.mov;*.mp4;*.mkv;*.avi;*.webm;*.wmv;*.m4v;*.jpg;*.jpeg;*.png;*.webp;*.bmp;*.mp3;*.wav;*.aac;*.flac;*.m4a\0All files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title: Vec<u16> = "Select a media resource\0".encode_utf16().collect();
    let mut file_buf = vec![0u16; 32_768];

    let mut ofn = OpenFileNameW {
        struct_size: std::mem::size_of::<OpenFileNameW>() as u32,
        hwnd_owner: owner_hwnd,
        h_instance: 0,
        lpstr_filter: filter.as_ptr(),
        lpstr_custom_filter: std::ptr::null_mut(),
        n_max_cust_filter: 0,
        n_filter_index: 1,
        lpstr_file: file_buf.as_mut_ptr(),
        n_max_file: file_buf.len() as u32,
        lpstr_file_title: std::ptr::null_mut(),
        n_max_file_title: 0,
        lpstr_initial_dir: std::ptr::null(),
        lpstr_title: title.as_ptr(),
        flags: OFN_EXPLORER
            | OFN_ALLOWMULTISELECT
            | OFN_FILEMUSTEXIST
            | OFN_PATHMUSTEXIST
            | OFN_NOCHANGEDIR,
        n_file_offset: 0,
        n_file_extension: 0,
        lpstr_def_ext: std::ptr::null(),
        l_cust_data: 0,
        lpfn_hook: 0,
        lp_template_name: std::ptr::null(),
        pv_reserved: std::ptr::null_mut(),
        dw_reserved: 0,
        flags_ex: 0,
    };

    // SAFETY: All pointers in `ofn` reference valid, NUL-terminated UTF-16 buffers that outlive the call.
    let ok = unsafe { GetOpenFileNameW(&mut ofn) };
    if ok == 0 {
        return Vec::new();
    }

    // Parse single-selection (`path\0\0`) vs multi-selection (`dir\0file1\0file2\0\0`).
    let mut parts: Vec<OsString> = Vec::new();
    let mut start = 0;
    while start < file_buf.len() {
        let end = file_buf[start..]
            .iter()
            .position(|&c| c == 0)
            .map_or(file_buf.len(), |i| start + i);
        if end == start {
            break;
        }
        parts.push(OsString::from_wide(&file_buf[start..end]));
        start = end + 1;
    }
    if parts.is_empty() {
        return Vec::new();
    }
    if parts.len() == 1 {
        return vec![PathBuf::from(&parts[0])];
    }
    let dir = PathBuf::from(&parts[0]);
    parts[1..].iter().map(|name| dir.join(name)).collect()
}

fn probe_and_decode_file(path: &Path) -> LoadedMediaFile {
    let path_str = path.to_string_lossy().replace('\\', "/");
    let file_name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path_str.clone());
    let ext = path
        .extension()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let kind = MediaAssetKind::from_extension(&ext);

    let (mut duration_secs, mut width, mut height, mut fps) = match kind {
        MediaAssetKind::Video | MediaAssetKind::Audio => probe_with_ffprobe(path),
        MediaAssetKind::Photo => (5.0, 0, 0, 30.0),
    };

    let preview_image = match kind {
        MediaAssetKind::Video => decode_video_frame(path),
        MediaAssetKind::Photo => decode_photo_image(path),
        MediaAssetKind::Audio => None,
    };

    if let Some(ref img) = preview_image {
        if width == 0 || height == 0 {
            width = img.resolution()[0] as u32;
            height = img.resolution()[1] as u32;
        }
    }
    if kind == MediaAssetKind::Video && duration_secs <= 0.0 {
        duration_secs = 5.0;
    }
    if !fps.is_finite() || fps < 1.0 {
        fps = 30.0;
    }

    let filmstrip_image = if kind == MediaAssetKind::Video {
        decode_video_filmstrip(path, duration_secs)
    } else {
        None
    };

    let waveform_peaks = if matches!(kind, MediaAssetKind::Video | MediaAssetKind::Audio) {
        extract_audio_waveform_peaks(path, 96)
    } else {
        Vec::new()
    };

    LoadedMediaFile {
        path: path_str,
        file_name,
        kind,
        duration_secs,
        width,
        height,
        fps,
        preview_image,
        filmstrip_image,
        waveform_peaks,
        saved_hms: local_time_hms(),
    }
}

fn hidden_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

fn probe_with_ffprobe(path: &Path) -> (f64, u32, u32, f32) {
    let out = hidden_command("ffprobe")
        .args([
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "stream=width,height,r_frame_rate:format=duration",
            "-of",
            "default=noprint_wrappers=1",
        ])
        .arg(path)
        .output();

    let Ok(out) = out else {
        return (0.0, 0, 0, 30.0);
    };
    if !out.status.success() {
        return (0.0, 0, 0, 30.0);
    }

    let text = String::from_utf8_lossy(&out.stdout);
    let mut duration = 0.0_f64;
    let mut width = 0_u32;
    let mut height = 0_u32;
    let mut fps = 30.0_f32;
    for line in text.lines() {
        if let Some((k, v)) = line.split_once('=') {
            match k.trim() {
                "duration" => {
                    if let Ok(d) = v.trim().parse::<f64>() {
                        if d.is_finite() && d > 0.0 {
                            duration = d;
                        }
                    }
                }
                "width" => {
                    if let Ok(w) = v.trim().parse::<u32>() {
                        width = w;
                    }
                }
                "height" => {
                    if let Ok(h) = v.trim().parse::<u32>() {
                        height = h;
                    }
                }
                "r_frame_rate" => {
                    if let Some((n, d)) = v.trim().split_once('/') {
                        if let (Ok(num), Ok(den)) = (n.parse::<f32>(), d.parse::<f32>()) {
                            if den > 0.0 && num > 0.0 {
                                fps = num / den;
                            }
                        }
                    } else if let Ok(rate) = v.trim().parse::<f32>() {
                        if rate > 0.0 {
                            fps = rate;
                        }
                    }
                }
                _ => {}
            }
        }
    }
    (duration, width, height, fps)
}

fn decode_png_to_color_image(bytes: &[u8]) -> Option<egui::ColorImage> {
    let icon = eframe::icon_data::from_png_bytes(bytes).ok()?;
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [icon.width as usize, icon.height as usize],
        &icon.rgba,
    ))
}

fn decode_video_frame(path: &Path) -> Option<egui::ColorImage> {
    for seek in [0.15_f64, 0.0_f64] {
        if let Some(img) = decode_video_frame_at(path, seek, None) {
            return Some(img);
        }
    }
    None
}

fn decode_video_frame_at(
    path: &Path,
    time_secs: f64,
    target_phys: Option<(u32, u32)>,
) -> Option<egui::ColorImage> {
    let seek = format!("{:.3}", time_secs.max(0.0));
    let vf = match target_phys {
        Some((tw, th)) if tw >= 2 && th >= 2 => {
            let cw = (tw.min(1920) & !1).max(2);
            let ch = (th.min(1920) & !1).max(2);
            format!(
                "scale={cw}:{ch}:flags=lanczos+accurate_rnd+full_chroma_int"
            )
        }
        _ => "scale='min(1080,iw)':'min(1080,ih)':force_original_aspect_ratio=decrease:flags=lanczos+accurate_rnd+full_chroma_int".to_owned(),
    };
    let out = hidden_command("ffmpeg")
        .args(["-v", "error", "-ss", &seek, "-i"])
        .arg(path)
        .args([
            "-frames:v",
            "1",
            "-vf",
            &vf,
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "-",
        ])
        .output()
        .ok()?;
    if out.status.success() && !out.stdout.is_empty() {
        return decode_png_to_color_image(&out.stdout);
    }
    None
}

/// Extracts normalized mono PCM peak buckets (`0.0..=1.0`) for Timeline clip audio waveforms.
fn extract_audio_waveform_peaks(path: &Path, buckets: usize) -> Vec<f32> {
    if buckets == 0 {
        return Vec::new();
    }
    let out = match hidden_command("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(path)
        .args(["-vn", "-ac", "1", "-ar", "2000", "-f", "s16le", "pipe:1"])
        .output()
    {
        Ok(o) if o.status.success() && o.stdout.len() >= 4 => o,
        _ => return Vec::new(),
    };
    let sample_count = out.stdout.len() / 2;
    if sample_count == 0 {
        return Vec::new();
    }
    let mut peaks = vec![0.0_f32; buckets];
    let mut max_peak = 0.0_f32;
    for (b, slot) in peaks.iter_mut().enumerate() {
        let s0 = (b * sample_count) / buckets;
        let s1 = (((b + 1) * sample_count) / buckets).max(s0 + 1).min(sample_count);
        let mut p = 0.0_f32;
        for i in s0..s1 {
            let v = i16::from_le_bytes([out.stdout[i * 2], out.stdout[i * 2 + 1]]);
            let mag = (v as f32 / 32768.0).abs();
            if mag > p {
                p = mag;
            }
        }
        *slot = p;
        if p > max_peak {
            max_peak = p;
        }
    }
    if max_peak > 1e-4 {
        for p in &mut peaks {
            *p = (*p / max_peak).clamp(0.08, 1.0);
        }
    }
    peaks
}

fn decode_video_filmstrip(path: &Path, duration_secs: f64) -> Option<egui::ColorImage> {
    let tiles = 8_u32;
    let sample_fps = ((tiles as f64 + 0.5) / duration_secs.max(0.5)).clamp(0.1, 10.0);
    let vf = format!(
        "fps={sample_fps:.4},scale=96:104:force_original_aspect_ratio=increase,crop=96:104,tile={tiles}x1"
    );
    let out = hidden_command("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(path)
        .args(["-vf", &vf, "-frames:v", "1", "-f", "image2pipe", "-vcodec", "png", "-"])
        .output()
        .ok()?;
    if out.status.success() && !out.stdout.is_empty() {
        return decode_png_to_color_image(&out.stdout);
    }
    None
}

fn decode_photo_image(path: &Path) -> Option<egui::ColorImage> {
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png"))
    {
        if let Ok(raw) = std::fs::read(path) {
            if let Some(img) = decode_png_to_color_image(&raw) {
                return Some(img);
            }
        }
    }
    let out = hidden_command("ffmpeg")
        .args(["-v", "error", "-i"])
        .arg(path)
        .args([
            "-frames:v",
            "1",
            "-vf",
            "scale='min(1440,iw)':'min(1440,ih)':force_original_aspect_ratio=decrease:flags=lanczos+accurate_rnd+full_chroma_int",
            "-f",
            "image2pipe",
            "-vcodec",
            "png",
            "-",
        ])
        .output()
        .ok()?;
    if out.status.success() && !out.stdout.is_empty() {
        return decode_png_to_color_image(&out.stdout);
    }
    None
}
