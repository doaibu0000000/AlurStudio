use std::collections::HashMap;
use std::io::Read;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

use capcut_core::editor::{ImportedMediaAsset, MediaAssetKind};

use crate::probe::{compute_playback_dimensions, compute_viewport_playback_dimensions};
use crate::{ChildHandle, FrameCache, RepaintNotifier, RgbaFrame, hidden_ffmpeg};

/// Maximum number of videos simultaneously cached in RAM.
pub const MAX_CACHED_SCRUB_VIDEOS: usize = 2;
/// Upper bound on cached scrub frames per video.
pub const MAX_SCRUB_FRAMES_PER_VIDEO: usize = 240;
/// RAM cap per cached video (~220 MB).
pub const MAX_SCRUB_CACHE_BYTES_PER_VIDEO: usize = 220 * 1024 * 1024;
/// Minimum scrub frame count even on very large HiDPI viewports.
pub const MIN_SCRUB_FRAMES_PER_VIDEO: usize = 60;

// ---------------------------------------------------------------------------
// 1. Streaming In-Memory Scrub Frame Cache (`0ms` realtime playhead scrubbing)
// ---------------------------------------------------------------------------

/// Sampling plan computed for a video asset's in-memory scrub frame cache.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScrubCachePlan {
    pub width: u32,
    pub height: u32,
    pub sample_fps: f64,
    pub max_frames: usize,
    pub keyframe_only: bool,
}

/// Computes an adaptive scrub-cache sampling plan locked 1:1 to the Player's physical viewport
/// dimensions (`SetPreviewSize`, matching CapCut 9.9 unified preview sharpness across scrub & play):
/// - Uses exact `compute_viewport_playback_dimensions(src_w, src_h, target_phys.0, target_phys.1)`
///   with Lanczos-3 so scrubbing is pixel-identical to playback (zero blur while dragging).
/// - Caps per-video RAM cleanly via `MAX_SCRUB_CACHE_BYTES_PER_VIDEO`.
/// - Clips `> 120s` switch to keyframe-only (`-skip_frame nokey`) decoding.
pub fn compute_scrub_cache_plan(
    duration_secs: f64,
    src_w: u32,
    src_h: u32,
    target_phys: (u32, u32),
) -> ScrubCachePlan {
    let dur = duration_secs.max(0.25);
    let (width, height) = if target_phys.0 >= 2 && target_phys.1 >= 2 {
        compute_viewport_playback_dimensions(src_w, src_h, target_phys.0, target_phys.1)
    } else {
        compute_playback_dimensions(src_w, src_h, 960)
    };
    let frame_bytes = ((width as usize) * (height as usize) * 3).max(1);
    let max_frames = (MAX_SCRUB_CACHE_BYTES_PER_VIDEO / frame_bytes)
        .clamp(MIN_SCRUB_FRAMES_PER_VIDEO, MAX_SCRUB_FRAMES_PER_VIDEO);
    if dur > 120.0 {
        let sample_fps = (max_frames as f64 / dur).clamp(0.15, 2.0);
        ScrubCachePlan {
            width,
            height,
            sample_fps,
            max_frames,
            keyframe_only: true,
        }
    } else {
        let sample_fps = (max_frames as f64 / dur).clamp(2.0, 15.0);
        ScrubCachePlan {
            width,
            height,
            sample_fps,
            max_frames,
            keyframe_only: false,
        }
    }
}

struct ScrubFrame {
    time_secs: f64,
    width: u32,
    height: u32,
    /// Packed RGB24 (`width * height * 3` bytes) — 25% smaller than RGBA in RAM.
    rgb24: Vec<u8>,
}

#[derive(Default)]
struct ScrubCacheEntry {
    frames: Vec<ScrubFrame>,
    complete: bool,
}

impl ScrubCacheEntry {
    /// Binary-searches the nearest cached frame to `target_secs` within `max_delta_secs`.
    fn nearest_index(&self, target_secs: f64, max_delta_secs: f64) -> Option<usize> {
        if self.frames.is_empty() {
            return None;
        }
        let pos = self.frames.partition_point(|f| f.time_secs < target_secs);
        let best = match (pos.checked_sub(1), self.frames.get(pos)) {
            (Some(l), Some(_)) => {
                let dl = (self.frames[l].time_secs - target_secs).abs();
                let dr = (self.frames[pos].time_secs - target_secs).abs();
                if dl <= dr { l } else { pos }
            }
            (Some(l), None) => l,
            (None, Some(_)) => pos,
            (None, None) => return None,
        };
        let delta = (self.frames[best].time_secs - target_secs).abs();
        (delta <= max_delta_secs).then_some(best)
    }
}

struct ScrubCacheSlot {
    target_w: u32,
    target_h: u32,
    generation: u64,
    entry: Arc<RwLock<ScrubCacheEntry>>,
    /// Keeps the previous resolution readable during a live window-resize cache upgrade so
    /// scrubbing stays 60fps with zero stalls; automatically freed once `entry.complete == true`.
    fallback: Option<(u64, Arc<RwLock<ScrubCacheEntry>>)>,
    cancel: Arc<AtomicBool>,
    child: ChildHandle,
    last_used_tick: u64,
}

impl ScrubCacheSlot {
    fn abort(&self) {
        self.cancel.store(true, Ordering::Release);
        self.child.kill_now();
    }
}

/// Manages streaming per-video in-memory 1:1 Lanczos-3 scrub caches so dragging the Timeline
/// playhead back and forth updates the Player preview synchronously at 60+ FPS with exact
/// playback-identical sharpness and zero per-frame subprocess spawns.
pub struct ScrubCacheManager {
    slots: HashMap<u64, ScrubCacheSlot>,
    playback_active: Arc<AtomicBool>,
    lru_clock: u64,
    next_gen: u64,
}

impl Default for ScrubCacheManager {
    fn default() -> Self {
        Self {
            slots: HashMap::new(),
            playback_active: Arc::new(AtomicBool::new(false)),
            lru_clock: 0,
            next_gen: 1,
        }
    }
}

impl ScrubCacheManager {
    /// Tells background cache builders whether live playback is active so they yield CPU immediately.
    pub fn set_playback_active(&self, active: bool) {
        self.playback_active.store(active, Ordering::Release);
    }

    /// Starts streaming background 1:1 Lanczos-3 decode for `asset` at `target_phys`, or hot-upgrades
    /// the cached resolution when the Player viewport grows/shrinks by more than `16px`.
    pub fn ensure_cached(
        &mut self,
        asset: &ImportedMediaAsset,
        target_phys: (u32, u32),
        notify_repaint: RepaintNotifier,
    ) {
        if asset.kind != MediaAssetKind::Video
            || asset.duration_secs <= 0.05
            || asset.width == 0
            || asset.height == 0
        {
            return;
        }
        let plan = compute_scrub_cache_plan(asset.duration_secs, asset.width, asset.height, target_phys);
        self.lru_clock = self.lru_clock.wrapping_add(1);
        let tick = self.lru_clock;

        let mut preserved_fallback: Option<(u64, Arc<RwLock<ScrubCacheEntry>>)> = None;
        if let Some(slot) = self.slots.get_mut(&asset.id) {
            slot.last_used_tick = tick;
            let size_matches = (slot.target_w as i32 - plan.width as i32).abs() <= 16
                && (slot.target_h as i32 - plan.height as i32).abs() <= 16;
            if size_matches {
                // Free any completed resize fallback once the upgraded cache finishes streaming.
                if slot.fallback.is_some()
                    && slot.entry.read().is_ok_and(|g| g.complete)
                {
                    slot.fallback = None;
                }
                return;
            }
            if let Some(old) = self.slots.remove(&asset.id) {
                old.abort();
                let old_has_frames = old.entry.read().is_ok_and(|g| !g.frames.is_empty());
                if old_has_frames {
                    preserved_fallback = Some((old.generation, old.entry));
                } else {
                    preserved_fallback = old.fallback;
                }
            }
        }

        // Evict least-recently-used video cache when exceeding `MAX_CACHED_SCRUB_VIDEOS`.
        while self.slots.len() >= MAX_CACHED_SCRUB_VIDEOS {
            if let Some(evict_id) = self
                .slots
                .iter()
                .min_by_key(|(_, s)| s.last_used_tick)
                .map(|(&id, _)| id)
            {
                if let Some(old) = self.slots.remove(&evict_id) {
                    old.abort();
                }
            } else {
                break;
            }
        }

        let entry = Arc::new(RwLock::new(ScrubCacheEntry::default()));
        let cancel = Arc::new(AtomicBool::new(false));
        let child = ChildHandle::default();
        let gen_id = self.next_gen;
        self.next_gen = self.next_gen.wrapping_add(1);

        let b_entry = Arc::clone(&entry);
        let b_cancel = Arc::clone(&cancel);
        let b_child = child.clone();
        let b_play = Arc::clone(&self.playback_active);
        let path = asset.path.clone();

        std::thread::spawn(move || {
            run_scrub_cache_builder(
                &path,
                plan,
                &b_entry,
                &b_cancel,
                &b_child,
                &b_play,
                &notify_repaint,
            );
        });

        self.slots.insert(
            asset.id,
            ScrubCacheSlot {
                target_w: plan.width,
                target_h: plan.height,
                generation: gen_id,
                entry,
                fallback: preserved_fallback,
                cancel,
                child,
                last_used_tick: tick,
            },
        );
    }

    /// Returns `(cache_gen, frame_idx)` for the nearest cached frame (without copying pixels) if
    /// covered within `max_delta_secs`. Prefers the latest 1:1 resolution and falls back seamlessly
    /// during resize upgrades.
    pub fn lookup_nearest_key(
        &mut self,
        asset_id: u64,
        target_secs: f64,
        max_delta_secs: f64,
    ) -> Option<(u64, usize)> {
        let slot = self.slots.get_mut(&asset_id)?;
        self.lru_clock = self.lru_clock.wrapping_add(1);
        slot.last_used_tick = self.lru_clock;
        if let Ok(guard) = slot.entry.read() {
            if guard.complete && slot.fallback.is_some() {
                drop(guard);
                slot.fallback = None;
                let guard = slot.entry.read().ok()?;
                return guard
                    .nearest_index(target_secs, max_delta_secs)
                    .map(|idx| (slot.generation, idx));
            }
            if let Some(idx) = guard.nearest_index(target_secs, max_delta_secs) {
                return Some((slot.generation, idx));
            }
        }
        if let Some((fb_gen, ref fb_entry)) = slot.fallback {
            if let Ok(guard) = fb_entry.read() {
                if let Some(idx) = guard.nearest_index(target_secs, max_delta_secs) {
                    return Some((fb_gen, idx));
                }
            }
        }
        None
    }

    /// Reads the cached RGB24 frame at `(cache_gen, frame_idx)` as an `egui::ColorImage`.
    pub fn frame_image(&self, asset_id: u64, cache_gen: u64, frame_idx: usize) -> Option<RgbaFrame> {
        let slot = self.slots.get(&asset_id)?;
        let entry = if slot.generation == cache_gen {
            &slot.entry
        } else if let Some((fb_gen, ref fb_entry)) = slot.fallback {
            if fb_gen == cache_gen {
                fb_entry
            } else {
                return None;
            }
        } else {
            return None;
        };
        let guard = entry.read().ok()?;
        let f = guard.frames.get(frame_idx)?;
        Some(RgbaFrame::from_rgb24(f.width, f.height, &f.rgb24))
    }

    pub fn lookup_nearest(
        &mut self,
        asset_id: u64,
        target_secs: f64,
        max_delta_secs: f64,
    ) -> Option<(usize, RgbaFrame)> {
        let (gen_id, idx) = self.lookup_nearest_key(asset_id, target_secs, max_delta_secs)?;
        let img = self.frame_image(asset_id, gen_id, idx)?;
        Some((idx, img))
    }

    #[cfg(test)]
    pub(crate) fn insert_test_frames(&mut self, asset_id: u64, times: &[f64]) {
        let frames = times
            .iter()
            .map(|&t| ScrubFrame {
                time_secs: t,
                width: 2,
                height: 2,
                rgb24: vec![128; 2 * 2 * 3],
            })
            .collect();
        let gen_id = self.next_gen;
        self.next_gen = self.next_gen.wrapping_add(1);
        self.slots.insert(
            asset_id,
            ScrubCacheSlot {
                target_w: 2,
                target_h: 2,
                generation: gen_id,
                entry: Arc::new(RwLock::new(ScrubCacheEntry {
                    frames,
                    complete: true,
                })),
                fallback: None,
                cancel: Arc::new(AtomicBool::new(false)),
                child: ChildHandle::default(),
                last_used_tick: 1,
            },
        );
    }
}

impl Drop for ScrubCacheManager {
    fn drop(&mut self) {
        for slot in self.slots.values() {
            slot.abort();
        }
    }
}

fn run_scrub_cache_builder(
    path: &str,
    plan: ScrubCachePlan,
    entry: &RwLock<ScrubCacheEntry>,
    cancel: &AtomicBool,
    child_handle: &ChildHandle,
    playback_active: &AtomicBool,
    notify_repaint: &RepaintNotifier,
) {
    let mut cmd = hidden_ffmpeg();
    cmd.args([
        "-v",
        "error",
        "-analyzeduration",
        "200000",
        "-probesize",
        "500000",
        "-threads",
        "0",
    ]);
    if plan.keyframe_only {
        cmd.args(["-skip_frame", "nokey"]);
    }
    // Exact same Lanczos-3 + accurate_rnd + full_chroma_int scaler as `VideoPlaybackEngine`
    // so scrubbing never softens text or drops quality relative to live playback.
    let vf = format!(
        "fps={:.4},scale={}:{}:flags=lanczos+accurate_rnd+full_chroma_int",
        plan.sample_fps, plan.width, plan.height
    );
    let Ok(mut child) = cmd
        .args(["-i", path, "-an", "-vf", &vf])
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "pipe:1"])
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

    if !child_handle.install_or_kill(child, cancel) {
        return;
    }

    let frame_bytes = (plan.width as usize) * (plan.height as usize) * 3;
    let mut buf = vec![0u8; frame_bytes];
    let mut idx = 0usize;

    while idx < plan.max_frames && !cancel.load(Ordering::Acquire) {
        // Yield CPU cleanly whenever real-time video+audio playback is running.
        while playback_active.load(Ordering::Acquire) && !cancel.load(Ordering::Acquire) {
            std::thread::sleep(Duration::from_millis(25));
        }
        if cancel.load(Ordering::Acquire) {
            break;
        }
        if stdout.read_exact(&mut buf).is_err() {
            break;
        }
        let time_secs = (idx as f64) / plan.sample_fps;
        let rgb24 = buf.clone();
        if let Ok(mut g) = entry.write() {
            g.frames.push(ScrubFrame {
                time_secs,
                width: plan.width,
                height: plan.height,
                rgb24,
            });
        }
        if idx == 0 || idx % 24 == 0 {
            notify_repaint();
        }
        idx += 1;
    }

    child_handle.take_and_reap();
    if !cancel.load(Ordering::Acquire) {
        if let Ok(mut g) = entry.write() {
            g.complete = true;
        }
        notify_repaint();
    }
}

// ---------------------------------------------------------------------------


impl FrameCache for ScrubCacheManager {
    fn lookup_nearest(&mut self, asset_id: u64, time_secs: f64, max_diff_secs: f64) -> Option<RgbaFrame> {
        ScrubCacheManager::lookup_nearest(self, asset_id, time_secs, max_diff_secs).map(|(_, img)| img)
    }
}
