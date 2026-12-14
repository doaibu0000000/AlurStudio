use std::collections::HashSet;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use capcut_core::editor::normalize_media_path_key;

use crate::{MediaProbe, hidden_command};

/// Default media probe combining pure-Rust MP4 header parsing with `ffprobe` fallback.
#[derive(Debug, Default, Clone, Copy)]
pub struct DefaultMediaProbe;

impl MediaProbe for DefaultMediaProbe {
    fn probe_metadata(&self, path: &Path) -> (f64, u32, u32, f32) {
        if let Some(meta) = parse_mp4_header(path) {
            return meta;
        }
        probe_with_ffprobe(path)
    }
}

/// Partitions incoming file paths into unique entries (preserving first-seen order) and tags each
/// with whether its normalized key is already present in `existing_path_keys`.
pub fn dedup_import_batch_paths(
    paths: Vec<PathBuf>,
    existing_path_keys: &[String],
) -> Vec<(PathBuf, String, bool)> {
    let existing_set: HashSet<&str> = existing_path_keys.iter().map(String::as_str).collect();
    let mut seen_in_batch: HashSet<String> = HashSet::with_capacity(paths.len());
    let mut out = Vec::with_capacity(paths.len());
    for path in paths {
        let path_str = path.to_string_lossy().replace('\\', "/");
        let key = normalize_media_path_key(&path_str);
        if key.is_empty() || !seen_in_batch.insert(key.clone()) {
            continue;
        }
        let already_exists = existing_set.contains(key.as_str());
        out.push((path, path_str, already_exists));
    }
    out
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

/// Ultra-fast (`<0.5ms`) pure-Rust ISO-BMFF (`mp4`/`mov`/`m4v`/`m4a`) header parser.
/// Walks only box headers via `Seek` so `mdat` media payloads are never read from disk.
pub fn parse_mp4_header(path: &Path) -> Option<(f64, u32, u32, f32)> {
    let mut f = File::open(path).ok()?;
    let file_size = f.seek(SeekFrom::End(0)).ok()?;
    if file_size < 16 {
        return None;
    }

    let mut pos = 0_u64;
    while pos + 8 <= file_size {
        let (btype, cstart, cend) = read_box_header(&mut f, pos, file_size)?;
        if &btype == b"moov" {
            return parse_moov(&mut f, cstart, cend);
        }
        pos = cend;
    }
    None
}

fn read_box_header(f: &mut File, pos: u64, end: u64) -> Option<([u8; 4], u64, u64)> {
    if pos + 8 > end {
        return None;
    }
    f.seek(SeekFrom::Start(pos)).ok()?;
    let mut hdr = [0u8; 8];
    f.read_exact(&mut hdr).ok()?;
    let raw_size = u32::from_be_bytes([hdr[0], hdr[1], hdr[2], hdr[3]]) as u64;
    let btype = [hdr[4], hdr[5], hdr[6], hdr[7]];
    let (size, hdr_len) = if raw_size == 1 {
        if pos + 16 > end {
            return None;
        }
        let mut ext = [0u8; 8];
        f.read_exact(&mut ext).ok()?;
        (u64::from_be_bytes(ext), 16_u64)
    } else if raw_size == 0 {
        (end - pos, 8_u64)
    } else {
        (raw_size, 8_u64)
    };
    if size < hdr_len || pos.checked_add(size)? > end {
        return None;
    }
    Some((btype, pos + hdr_len, pos + size))
}

fn parse_moov(f: &mut File, start: u64, end: u64) -> Option<(f64, u32, u32, f32)> {
    let mut duration_secs = 0.0_f64;
    let mut width = 0_u32;
    let mut height = 0_u32;
    let mut fps = 30.0_f32;

    let mut pos = start;
    while pos + 8 <= end {
        let Some((btype, cstart, cend)) = read_box_header(f, pos, end) else {
            break;
        };
        if &btype == b"mvhd" && cend - cstart >= 20 {
            if let Ok((ts, dur)) = read_versioned_timescale_duration(f, cstart, cend) {
                if ts > 0 && dur > 0 {
                    duration_secs = dur as f64 / ts as f64;
                }
            }
        } else if &btype == b"trak" {
            let mut is_video = false;
            let mut tw = 0_u32;
            let mut th = 0_u32;
            let mut rot90 = false;
            let mut md_ts = 0_u32;
            let mut md_dur = 0_u64;
            let mut sample_count = 0_u64;

            let mut tpos = cstart;
            while tpos + 8 <= cend {
                let Some((ttype, ts_start, ts_end)) = read_box_header(f, tpos, cend) else {
                    break;
                };
                if &ttype == b"tkhd" && ts_end - ts_start >= 84 {
                    f.seek(SeekFrom::Start(ts_start)).ok()?;
                    let mut v = [0u8; 1];
                    f.read_exact(&mut v).ok()?;
                    let mat_off = ts_start + if v[0] == 0 { 40 } else { 52 };
                    if mat_off + 44 <= ts_end {
                        f.seek(SeekFrom::Start(mat_off)).ok()?;
                        let mut buf = [0u8; 44];
                        f.read_exact(&mut buf).ok()?;
                        let m = |idx: usize| {
                            i32::from_be_bytes([
                                buf[idx * 4],
                                buf[idx * 4 + 1],
                                buf[idx * 4 + 2],
                                buf[idx * 4 + 3],
                            ])
                        };
                        let (a, b, c, d) = (m(0), m(1), m(3), m(4));
                        rot90 = a == 0 && d == 0 && (b != 0 || c != 0);
                        tw = u32::from_be_bytes([buf[36], buf[37], buf[38], buf[39]]) >> 16;
                        th = u32::from_be_bytes([buf[40], buf[41], buf[42], buf[43]]) >> 16;
                    }
                } else if &ttype == b"mdia" {
                    let mut dpos = ts_start;
                    while dpos + 8 <= ts_end {
                        let Some((dtype, ds_start, ds_end)) = read_box_header(f, dpos, ts_end)
                        else {
                            break;
                        };
                        if &dtype == b"hdlr" && ds_end - ds_start >= 12 {
                            f.seek(SeekFrom::Start(ds_start + 8)).ok()?;
                            let mut htype = [0u8; 4];
                            f.read_exact(&mut htype).ok()?;
                            if &htype == b"vide" {
                                is_video = true;
                            }
                        } else if &dtype == b"mdhd" && ds_end - ds_start >= 20 {
                            if let Ok((mts, mdur)) = read_versioned_timescale_duration(f, ds_start, ds_end) {
                                md_ts = mts;
                                md_dur = mdur;
                            }
                        } else if &dtype == b"minf" {
                            sample_count = parse_minf_stts_count(f, ds_start, ds_end).unwrap_or(0);
                        }
                        dpos = ds_end;
                    }
                }
                tpos = ts_end;
            }
            if is_video && tw > 0 && th > 0 {
                (width, height) = if rot90 { (th, tw) } else { (tw, th) };
                if md_ts > 0 && md_dur > 0 && sample_count > 0 {
                    let est_fps = (sample_count as f64 / (md_dur as f64 / md_ts as f64)) as f32;
                    if est_fps.is_finite() && (1.0..=240.0).contains(&est_fps) {
                        fps = est_fps;
                    }
                }
            }
        }
        pos = cend;
    }

    if duration_secs > 0.0 || (width > 0 && height > 0) {
        Some((duration_secs, width, height, fps))
    } else {
        None
    }
}

fn read_versioned_timescale_duration(
    f: &mut File,
    start: u64,
    end: u64,
) -> std::io::Result<(u32, u64)> {
    f.seek(SeekFrom::Start(start))?;
    let mut ver = [0u8; 1];
    f.read_exact(&mut ver)?;
    if ver[0] == 0 {
        if start + 20 > end {
            return Ok((0, 0));
        }
        f.seek(SeekFrom::Start(start + 12))?;
        let mut b = [0u8; 8];
        f.read_exact(&mut b)?;
        let ts = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        let dur = u32::from_be_bytes([b[4], b[5], b[6], b[7]]) as u64;
        Ok((ts, dur))
    } else {
        if start + 32 > end {
            return Ok((0, 0));
        }
        f.seek(SeekFrom::Start(start + 20))?;
        let mut b = [0u8; 12];
        f.read_exact(&mut b)?;
        let ts = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        let dur = u64::from_be_bytes([b[4], b[5], b[6], b[7], b[8], b[9], b[10], b[11]]);
        Ok((ts, dur))
    }
}

fn parse_minf_stts_count(f: &mut File, start: u64, end: u64) -> Option<u64> {
    let mut pos = start;
    while pos + 8 <= end {
        let (btype, cstart, cend) = read_box_header(f, pos, end)?;
        if &btype == b"stbl" {
            let mut spos = cstart;
            while spos + 8 <= cend {
                let (stype, sstart, send) = read_box_header(f, spos, cend)?;
                if &stype == b"stts" && send - sstart >= 8 {
                    f.seek(SeekFrom::Start(sstart + 4)).ok()?;
                    let mut cnt_b = [0u8; 4];
                    f.read_exact(&mut cnt_b).ok()?;
                    let cnt = u32::from_be_bytes(cnt_b).min(4096) as usize;
                    let avail = ((send - sstart - 8) / 8) as usize;
                    let n = cnt.min(avail);
                    let mut entries = vec![0u8; n * 8];
                    f.read_exact(&mut entries).ok()?;
                    let mut total = 0_u64;
                    for chunk in entries.chunks_exact(8) {
                        total += u32::from_be_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]) as u64;
                    }
                    return Some(total);
                }
                spos = send;
            }
        }
        pos = cend;
    }
    None
}



pub fn probe_with_ffprobe(path: &Path) -> (f64, u32, u32, f32) {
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


/// Computes an even-aligned preview size bounded by `max_edge` while preserving aspect ratio.
pub fn fit_even_dimensions(w: u32, h: u32, max_edge: u32) -> Option<(u32, u32)> {
    if w < 2 || h < 2 {
        return None;
    }
    let scale = (max_edge as f64 / w.max(h) as f64).min(1.0);
    let cw = (((w as f64 * scale).round() as u32) & !1).max(2);
    let ch = (((h as f64 * scale).round() as u32) & !1).max(2);
    Some((cw, ch))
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


