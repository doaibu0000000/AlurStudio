//! Real-time video + stereo audio playback, streaming scrub-frame cache, and coalesced seek worker
//! for the Editor Player panel.
//!
//! Architecture matched to CapCut Desktop 9.9 REA evidence:
//! - `videoeditor.dll` `lvve::PlayerWin::SeekTime(int64, SeekMode)` + `FlushSeekCmd()` +
//!   `CancelSpecificFramesAsync(...)` + `Play()` / `Pause()`
//! - `VECreator.dll` `PreviewSeekController` / `lyra::player::SeekMode`
//! - `PlayerSeekBar.qml` / `PlayerToolbar.qml` continuous scrub (`done=false`) vs exact settle (`done=true`)
//!
//! Uses `ffmpeg` raw RGBA/RGB24 pipes and Win32 `winmm.dll` (`waveOut*`), requiring zero new Cargo crates.

use std::collections::{HashMap, VecDeque};
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::time::{Duration, Instant};

use capcut_core::editor::{ImportedMediaAsset, MediaAssetKind};
use eframe::egui;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Maximum startup bridge window (seconds) before Lanczos-3 frame #0 arrives.
const PLAYBACK_BRIDGE_MAX_SECS: f64 = 0.45;
/// Maximum number of videos kept simultaneously in RAM by `ScrubCacheManager`.
const MAX_CACHED_SCRUB_VIDEOS: usize = 2;
/// Maximum number of scrub frames stored per video asset.
const MAX_SCRUB_FRAMES_PER_VIDEO: usize = 240;
/// RAM budget per video for crisp 1:1 viewport Lanczos-3 RGB24 scrub frames (~220 MB).
const MAX_SCRUB_CACHE_BYTES_PER_VIDEO: usize = 220 * 1024 * 1024;
/// Minimum scrub frame count even on very large HiDPI viewports.
const MIN_SCRUB_FRAMES_PER_VIDEO: usize = 60;

fn hidden_ffmpeg() -> Command {
    let mut cmd = Command::new("ffmpeg");
    #[cfg(target_os = "windows")]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

/// Thread-safe handle to a running `ffmpeg` child process enabling instantaneous `< 0.1ms`
/// termination (`TerminateProcess` on Windows) to unblock `stdout.read_exact()` immediately.
#[derive(Default, Clone)]
struct ChildHandle {
    inner: Arc<Mutex<Option<Child>>>,
}

impl ChildHandle {
    /// Installs `child` unless `cancel` is already set, in which case it kills & reaps immediately.
    /// Checking `cancel` under the mutex eliminates any race with `kill_now()`.
    fn install_or_kill(&self, mut child: Child, cancel: &AtomicBool) -> bool {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if cancel.load(Ordering::Acquire) {
            drop(guard);
            let _ = child.kill();
            let _ = child.wait();
            return false;
        }
        *guard = Some(child);
        true
    }

    /// Terminates the running child without blocking on `wait()`, closing its stdout pipe instantly.
    fn kill_now(&self) {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(ref mut child) = *guard {
            let _ = child.kill();
        }
    }

    /// Takes the stored child (if present), ensures termination, and reaps the OS handle.
    fn take_and_reap(&self) {
        let child = self.inner.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(mut c) = child {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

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
        ctx: egui::Context,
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
            run_scrub_cache_builder(&path, plan, &b_entry, &b_cancel, &b_child, &b_play, &ctx);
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
    pub fn frame_image(&self, asset_id: u64, cache_gen: u64, frame_idx: usize) -> Option<egui::ColorImage> {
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
        Some(egui::ColorImage::from_rgb(
            [f.width as usize, f.height as usize],
            &f.rgb24,
        ))
    }

    #[cfg(test)]
    pub fn lookup_nearest(
        &mut self,
        asset_id: u64,
        target_secs: f64,
        max_delta_secs: f64,
    ) -> Option<(usize, egui::ColorImage)> {
        let (gen_id, idx) = self.lookup_nearest_key(asset_id, target_secs, max_delta_secs)?;
        let img = self.frame_image(asset_id, gen_id, idx)?;
        Some((idx, img))
    }

    #[cfg(test)]
    fn insert_test_frames(&mut self, asset_id: u64, times: &[f64]) {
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
    ctx: &egui::Context,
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
            ctx.request_repaint();
        }
        idx += 1;
    }

    child_handle.take_and_reap();
    if !cancel.load(Ordering::Acquire) {
        if let Ok(mut g) = entry.write() {
            g.complete = true;
        }
        ctx.request_repaint();
    }
}

// ---------------------------------------------------------------------------
// 2. Coalesced Single-Worker Seek Engine (`lvve::PlayerWin::SeekTime` + `FlushSeekCmd`)
// ---------------------------------------------------------------------------

/// Mirrors CapCut `lvve::adapter::SeekMode` / `lyra::player::SeekMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeekMode {
    /// Fast keyframe-assisted preview seek while dragging (fallback before scrub cache finishes).
    FastScrub,
    /// Exact 1:1 physical-pixel Lanczos-3 still decode when resting or clicking a target frame.
    Exact,
}

/// Decoded single-frame result returned by `SeekFrameWorker::poll_result`.
pub struct SeekResult {
    pub asset_id: u64,
    pub mode: SeekMode,
    pub image: egui::ColorImage,
}

struct SeekRequest {
    asset_id: u64,
    path: String,
    time_secs: f64,
    target_phys: (u32, u32),
    mode: SeekMode,
    generation: u64,
    ctx: egui::Context,
}

struct SeekWorkerShared {
    pending: Option<SeekRequest>,
    in_flight: Option<(u64, SeekMode)>,
    active_job_cancel: Option<Arc<AtomicBool>>,
    shutdown: bool,
}

/// Single persistent latest-wins seek worker replacing per-frame uncancellable `ffmpeg` spawns.
///
/// Matches CapCut 9.9's `lvve::PlayerWin::FlushSeekCmd()` + `CancelSpecificFramesAsync()`:
/// - At most ONE seek `ffmpeg` process ever runs at a time (zero process storms).
/// - New seek requests overwrite any unstarted pending request (latest-wins coalescing).
/// - `flush_and_cancel()` terminates any active `ffmpeg` seek in `< 0.1ms` so starting playback
///   immediately gets 100% CPU with zero lingering seek jobs.
pub struct SeekFrameWorker {
    state: Arc<(Mutex<SeekWorkerShared>, Condvar)>,
    generation: Arc<AtomicU64>,
    active_child: ChildHandle,
    latest_result: Arc<Mutex<Option<(u64, SeekResult)>>>,
    worker_started: bool,
}

impl Default for SeekFrameWorker {
    fn default() -> Self {
        Self {
            state: Arc::new((
                Mutex::new(SeekWorkerShared {
                    pending: None,
                    in_flight: None,
                    active_job_cancel: None,
                    shutdown: false,
                }),
                Condvar::new(),
            )),
            generation: Arc::new(AtomicU64::new(1)),
            active_child: ChildHandle::default(),
            latest_result: Arc::new(Mutex::new(None)),
            worker_started: false,
        }
    }
}

impl SeekFrameWorker {
    fn ensure_started(&mut self) {
        if self.worker_started {
            return;
        }
        self.worker_started = true;
        let state = Arc::clone(&self.state);
        let generation = Arc::clone(&self.generation);
        let active_child = self.active_child.clone();
        let latest_result = Arc::clone(&self.latest_result);
        std::thread::spawn(move || {
            run_seek_worker_loop(&state, &generation, &active_child, &latest_result);
        });
    }

    /// Submits a coalesced seek request.
    ///
    /// - For `SeekMode::Exact`: cancels any in-flight decode immediately so the exact frame starts now.
    /// - For `SeekMode::FastScrub`: lets an in-flight `FastScrub` for the same asset complete (~40ms)
    ///   so rapid dragging sees continuous live updates instead of starving, while overwriting any
    ///   queued pending request with the newest timestamp.
    pub fn request(
        &mut self,
        asset_id: u64,
        path: String,
        time_secs: f64,
        target_phys: (u32, u32),
        mode: SeekMode,
        ctx: egui::Context,
    ) {
        self.ensure_started();
        let req_gen = self.generation.load(Ordering::Acquire);
        let (lock, cv) = &*self.state;
        let mut should_kill = false;
        {
            let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((in_asset, in_mode)) = g.in_flight {
                let abort_in_flight = match mode {
                    SeekMode::Exact => true,
                    SeekMode::FastScrub => in_asset != asset_id || in_mode == SeekMode::Exact,
                };
                if abort_in_flight {
                    if let Some(ref c) = g.active_job_cancel {
                        c.store(true, Ordering::Release);
                    }
                    should_kill = true;
                }
            }
            g.pending = Some(SeekRequest {
                asset_id,
                path,
                time_secs: time_secs.max(0.0),
                target_phys,
                mode,
                generation: req_gen,
                ctx,
            });
        }
        if should_kill {
            self.active_child.kill_now();
        }
        cv.notify_one();
    }

    /// CapCut `lvve::PlayerWin::FlushSeekCmd()` + `CancelSpecificFramesAsync()` equivalent:
    /// discards queued/completed seek frames and kills any in-flight seek `ffmpeg` in `< 0.1ms`.
    pub fn flush_and_cancel(&mut self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        let (lock, _) = &*self.state;
        {
            let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
            g.pending = None;
            if let Some(ref c) = g.active_job_cancel {
                c.store(true, Ordering::Release);
            }
        }
        if let Ok(mut res) = self.latest_result.lock() {
            *res = None;
        }
        self.active_child.kill_now();
    }

    /// Polls the newest completed seek frame matching the current non-flushed generation.
    pub fn poll_result(&self) -> Option<SeekResult> {
        let cur_gen = self.generation.load(Ordering::Acquire);
        let mut guard = self.latest_result.lock().ok()?;
        let (res_gen, res) = guard.take()?;
        (res_gen == cur_gen).then_some(res)
    }

    #[cfg(test)]
    fn enqueue_without_spawn_for_test(
        &mut self,
        asset_id: u64,
        time_secs: f64,
        mode: SeekMode,
    ) {
        let req_gen = self.generation.load(Ordering::Acquire);
        let (lock, _) = &*self.state;
        let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
        g.pending = Some(SeekRequest {
            asset_id,
            path: String::new(),
            time_secs,
            target_phys: (320, 180),
            mode,
            generation: req_gen,
            ctx: egui::Context::default(),
        });
    }
}

impl Drop for SeekFrameWorker {
    fn drop(&mut self) {
        self.generation.fetch_add(1, Ordering::SeqCst);
        let (lock, cv) = &*self.state;
        {
            let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
            g.shutdown = true;
            g.pending = None;
            if let Some(ref c) = g.active_job_cancel {
                c.store(true, Ordering::Release);
            }
        }
        self.active_child.kill_now();
        cv.notify_all();
    }
}

fn run_seek_worker_loop(
    state: &(Mutex<SeekWorkerShared>, Condvar),
    generation: &AtomicU64,
    active_child: &ChildHandle,
    latest_result: &Mutex<Option<(u64, SeekResult)>>,
) {
    let (lock, cv) = state;
    loop {
        let (req, job_cancel) = {
            let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
            while g.pending.is_none() && !g.shutdown {
                g = cv.wait(g).unwrap_or_else(|e| e.into_inner());
            }
            if g.shutdown {
                return;
            }
            let req = g.pending.take().unwrap();
            let cancel = Arc::new(AtomicBool::new(false));
            g.in_flight = Some((req.asset_id, req.mode));
            g.active_job_cancel = Some(Arc::clone(&cancel));
            (req, cancel)
        };

        let decoded = decode_seek_frame_cancellable(&req, &job_cancel, active_child);

        {
            let mut g = lock.lock().unwrap_or_else(|e| e.into_inner());
            g.in_flight = None;
            g.active_job_cancel = None;
        }

        if let Some(image) = decoded {
            if !job_cancel.load(Ordering::Acquire)
                && req.generation == generation.load(Ordering::Acquire)
            {
                if let Ok(mut out) = latest_result.lock() {
                    *out = Some((
                        req.generation,
                        SeekResult {
                            asset_id: req.asset_id,
                            mode: req.mode,
                            image,
                        },
                    ));
                }
                req.ctx.request_repaint();
            }
        }
    }
}

fn decode_seek_frame_cancellable(
    req: &SeekRequest,
    cancel: &AtomicBool,
    child_handle: &ChildHandle,
) -> Option<egui::ColorImage> {
    if cancel.load(Ordering::Acquire) {
        return None;
    }
    // Both FastScrub and Exact decode at 1:1 physical viewport pixels with Lanczos-3 so text
    // stays razor-sharp even while dragging before the streaming scrub cache finishes.
    let cw = (req.target_phys.0.min(1920) & !1).max(2);
    let ch = (req.target_phys.1.min(1920) & !1).max(2);
    let vf = format!("scale={cw}:{ch}:flags=lanczos+accurate_rnd+full_chroma_int");
    let seek = format!("{:.3}", req.time_secs.max(0.0));
    let mut cmd = hidden_ffmpeg();
    match req.mode {
        SeekMode::FastScrub => {
            cmd.args([
                "-v",
                "error",
                "-analyzeduration",
                "100000",
                "-probesize",
                "250000",
                "-threads",
                "0",
                "-noaccurate_seek",
                "-ss",
                &seek,
                "-i",
                &req.path,
                "-an",
                "-frames:v",
                "1",
                "-vf",
                &vf,
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "pipe:1",
            ]);
        }
        SeekMode::Exact => {
            cmd.args([
                "-v",
                "error",
                "-analyzeduration",
                "200000",
                "-probesize",
                "500000",
                "-threads",
                "0",
                "-ss",
                &seek,
                "-i",
                &req.path,
                "-an",
                "-frames:v",
                "1",
                "-vf",
                &vf,
                "-f",
                "rawvideo",
                "-pix_fmt",
                "rgba",
                "pipe:1",
            ]);
        }
    }

    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    };
    if !child_handle.install_or_kill(child, cancel) {
        return None;
    }

    let expected = (cw as usize) * (ch as usize) * 4;
    let mut buf = vec![0u8; expected];
    let ok = stdout.read_exact(&mut buf).is_ok() && !cancel.load(Ordering::Acquire);
    child_handle.take_and_reap();
    if ok {
        Some(egui::ColorImage::from_rgba_unmultiplied(
            [cw as usize, ch as usize],
            &buf,
        ))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 3. Instant-Cancel & Zero-Stall Real-Time Video + Audio Playback Engine
// ---------------------------------------------------------------------------

/// Snapshot polled once per UI frame from the active playback engine.
pub struct PlaybackUpdate {
    pub frame: Option<egui::ColorImage>,
    pub current_time_secs: f64,
    pub audio_levels: [f32; 2],
    pub finished: bool,
    /// `true` during the brief `~0..95ms` ffmpeg warm-up before Lanczos-3 frame #0 arrives,
    /// signaling the Player to advance seamlessly using `ScrubCacheManager` frames.
    pub using_bridge: bool,
}

struct PlaybackShared {
    latest_frame: Option<(u32, u32, Vec<u8>)>,
    current_time_secs: f64,
    start_secs: f64,
    duration_secs: f64,
    started_at: Instant,
    has_video: bool,
    first_video_frame_ready: bool,
    audio_levels: [f32; 2],
    finished: bool,
}

/// Active background video + audio playback session for one imported media asset.
pub struct VideoPlaybackEngine {
    pub asset_id: u64,
    pub target_w: u32,
    pub target_h: u32,
    stop_flag: Arc<AtomicBool>,
    audio_gain_bits: Arc<AtomicU32>,
    video_child: ChildHandle,
    audio_child: ChildHandle,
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
        let audio_gain_bits = Arc::new(AtomicU32::new(1.0_f32.to_bits()));
        let video_child = ChildHandle::default();
        let audio_child = ChildHandle::default();
        let started_at = Instant::now();
        let duration_secs = asset.duration_secs.max(0.1);
        let has_video = asset.kind == MediaAssetKind::Video;
        let shared = Arc::new(Mutex::new(PlaybackShared {
            latest_frame: None,
            current_time_secs: start_secs,
            start_secs,
            duration_secs,
            started_at,
            has_video,
            first_video_frame_ready: false,
            audio_levels: [0.0, 0.0],
            finished: false,
        }));

        let path = asset.path.clone();
        let play_fps = asset.fps.clamp(15.0, 30.0) as f64;
        let (play_w, play_h) = compute_viewport_playback_dimensions(
            asset.width,
            asset.height,
            target_phys.0,
            target_phys.1,
        );

        let video_thread = if has_video {
            let v_stop = Arc::clone(&stop_flag);
            let v_child = video_child.clone();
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
                    started_at,
                    &v_stop,
                    &v_child,
                    &v_shared,
                    &v_ctx,
                );
            }))
        } else {
            None
        };

        let audio_thread = if asset.kind == MediaAssetKind::Video || asset.kind == MediaAssetKind::Audio {
            let a_stop = Arc::clone(&stop_flag);
            let a_gain = Arc::clone(&audio_gain_bits);
            let a_child = audio_child.clone();
            let a_shared = Arc::clone(&shared);
            let a_path = path;
            let a_ctx = ctx;
            let mark_eof = asset.kind == MediaAssetKind::Audio;
            Some(std::thread::spawn(move || {
                run_audio_playback_loop(
                    &a_path,
                    start_secs,
                    started_at,
                    mark_eof,
                    &a_stop,
                    &a_gain,
                    &a_child,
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
            audio_gain_bits,
            video_child,
            audio_child,
            shared,
            video_thread,
            audio_thread,
        }
    }

    /// Updates live stereo PCM output gain lock-free (`0.0` = muted, `1.0` = `0.0dB`, `10.0` = `+20.0dB`).
    pub fn set_audio_gain(&self, gain: f32) {
        let clamped = if gain.is_finite() { gain.clamp(0.0, 10.0) } else { 1.0 };
        self.audio_gain_bits.store(clamped.to_bits(), Ordering::Relaxed);
    }

    /// Takes any newly decoded RGBA frame + current playback time, stereo audio levels, and EOF flag.
    pub fn poll(&self) -> PlaybackUpdate {
        let mut guard = self.shared.lock().unwrap_or_else(|e| e.into_inner());
        let frame = guard.latest_frame.take().map(|(w, h, rgba)| {
            egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba)
        });
        let (current_time_secs, using_bridge) =
            if guard.has_video && !guard.first_video_frame_ready && !guard.finished {
                let bridge = guard
                    .started_at
                    .elapsed()
                    .as_secs_f64()
                    .min(PLAYBACK_BRIDGE_MAX_SECS);
                (
                    (guard.start_secs + bridge).min(guard.duration_secs),
                    true,
                )
            } else {
                (guard.current_time_secs, false)
            };
        PlaybackUpdate {
            frame,
            current_time_secs,
            audio_levels: guard.audio_levels,
            finished: guard.finished,
            using_bridge,
        }
    }

    /// Terminates running `ffmpeg` video/audio children immediately (`< 0.1ms`) so blocked pipe reads
    /// and `waveOut` tear down instantaneously without stalling the UI thread or overlapping the next play.
    pub fn stop_nonblocking(&mut self) {
        self.stop_flag.store(true, Ordering::Release);
        self.video_child.kill_now();
        self.audio_child.kill_now();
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

/// CapCut 9.9 master output peak limiter matched to `audioeffect.dll` (`ae_climiter.cpp` / `ClimiterV2`:
/// `lookahead_time_ms` + `setHardlimit`): stereo-linked `5.0 ms` lookahead brickwall peak limiter
/// with `10 ms` per-sample gain smoothing, `0.9 ms` lookahead attack, `85 ms` distortion-free release,
/// and `-1.0 dBFS` ceiling + smooth `tanh` soft-knee safety ceiling so boosting clips to `+20.0 dB`
/// (`10.0×` gain) stays loud and clean with zero harsh square-wave clipping ("gember") or zipper clicks.
pub struct AudioMasterLimiter {
    delay_line: Vec<(f32, f32)>,
    delay_pos: usize,
    peak_window: VecDeque<(u64, f32)>,
    sample_index: u64,
    smoothed_gain: f32,
    limiter_gain: f32,
    gain_slew_alpha: f32,
    attack_alpha: f32,
    release_alpha: f32,
}

impl AudioMasterLimiter {
    /// Target peak ceiling (`-1.0 dBFS` ≈ `0.8913`) preserving `1.0 dBTP` headroom for Windows
    /// audio mixing and laptop speaker amplifiers.
    pub const CEILING: f32 = 0.891_25;
    /// Absolute soft-knee safety ceiling (`-0.4 dBFS` ≈ `0.955`) preventing digital `i16::MAX` clipping.
    pub const HARD_MAX: f32 = 0.955;

    pub fn new(sample_rate: u32, initial_gain: f32) -> Self {
        let sr = sample_rate.max(8_000) as f32;
        // 5.0 ms lookahead (`220` stereo frames @ 44.1 kHz).
        let lookahead_frames = ((sr * 0.005).round() as usize).max(16);
        let alpha_from_ms = |ms: f32| -> f32 {
            1.0 - (-1.0_f32 / ((ms * 0.001) * sr).max(1.0)).exp()
        };
        Self {
            delay_line: vec![(0.0, 0.0); lookahead_frames],
            delay_pos: 0,
            peak_window: VecDeque::with_capacity(lookahead_frames + 2),
            sample_index: 0,
            smoothed_gain: initial_gain.max(0.0),
            limiter_gain: 1.0,
            gain_slew_alpha: alpha_from_ms(10.0),
            attack_alpha: alpha_from_ms(0.9),
            release_alpha: alpha_from_ms(85.0),
        }
    }

    #[inline]
    fn soft_clip_ceiling(x: f32) -> f32 {
        let ax = x.abs();
        if ax <= Self::CEILING {
            x
        } else {
            let knee = Self::HARD_MAX - Self::CEILING;
            let excess = (ax - Self::CEILING) / knee;
            x.signum() * (Self::CEILING + knee * excess.tanh())
        }
    }

    /// Processes an interleaved little-endian 16-bit stereo PCM buffer in-place with smooth gain
    /// ramping toward `target_gain` (`0.0` = mute, `1.0` = `0.0 dB`, `10.0` = `+20.0 dB`) followed
    /// by stereo-linked lookahead brickwall peak limiting.
    pub fn process_stereo_pcm16(&mut self, bytes: &mut [u8], target_gain: f32) {
        let target_gain = target_gain.max(0.0);
        let lookahead = self.delay_line.len();
        let lookahead_u64 = lookahead as u64;

        for frame in bytes.chunks_exact_mut(4) {
            let in_l = i16::from_le_bytes([frame[0], frame[1]]) as f32 / 32768.0;
            let in_r = i16::from_le_bytes([frame[2], frame[3]]) as f32 / 32768.0;

            // Smooth per-sample volume ramp (`10 ms`) eliminates clicks/zipper noise while dragging.
            self.smoothed_gain += (target_gain - self.smoothed_gain) * self.gain_slew_alpha;
            if self.smoothed_gain < 1e-6 && target_gain <= 1e-6 {
                self.smoothed_gain = 0.0;
            }
            let scaled_l = in_l * self.smoothed_gain;
            let scaled_r = in_r * self.smoothed_gain;

            // Push incoming stereo peak into O(1) monotonic sliding-window max covering `[idx - L ..= idx]`.
            let peak = scaled_l.abs().max(scaled_r.abs());
            let idx = self.sample_index;
            self.sample_index = self.sample_index.wrapping_add(1);
            while let Some(&(_, back_peak)) = self.peak_window.back() {
                if back_peak <= peak {
                    self.peak_window.pop_back();
                } else {
                    break;
                }
            }
            self.peak_window.push_back((idx, peak));
            while let Some(&(front_idx, _)) = self.peak_window.front() {
                if idx.wrapping_sub(front_idx) > lookahead_u64 {
                    self.peak_window.pop_front();
                } else {
                    break;
                }
            }
            let window_peak = self.peak_window.front().map_or(0.0, |&(_, p)| p);
            let desired_lim = if window_peak > Self::CEILING {
                Self::CEILING / window_peak
            } else {
                1.0
            };

            // Fast lookahead attack (`0.9 ms`) attenuates before the transient exits the `5.0 ms`
            // delay line; smooth `85 ms` release avoids low-frequency bass/vocal ripple ("gember").
            let coeff = if desired_lim < self.limiter_gain {
                self.attack_alpha
            } else {
                self.release_alpha
            };
            self.limiter_gain += (desired_lim - self.limiter_gain) * coeff;

            // Emit the `5.0 ms`-delayed stereo sample through the limiter gain + safety soft-knee.
            let (delayed_l, delayed_r) = self.delay_line[self.delay_pos];
            self.delay_line[self.delay_pos] = (scaled_l, scaled_r);
            self.delay_pos += 1;
            if self.delay_pos >= lookahead {
                self.delay_pos = 0;
            }

            let out_l = Self::soft_clip_ceiling(delayed_l * self.limiter_gain);
            let out_r = Self::soft_clip_ceiling(delayed_r * self.limiter_gain);
            let s_l = (out_l * 32767.0)
                .round()
                .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
            let s_r = (out_r * 32767.0)
                .round()
                .clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16;
            frame[0..2].copy_from_slice(&s_l.to_le_bytes());
            frame[2..4].copy_from_slice(&s_r.to_le_bytes());
        }
    }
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

#[allow(clippy::too_many_arguments)]
fn run_video_decode_loop(
    path: &str,
    start_secs: f64,
    duration_secs: f64,
    w: u32,
    h: u32,
    play_fps: f64,
    started_at: Instant,
    stop: &AtomicBool,
    child_handle: &ChildHandle,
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
        .args([
            "-v",
            "error",
            "-analyzeduration",
            "200000",
            "-probesize",
            "500000",
            "-threads",
            "0",
            "-fflags",
            "nobuffer",
            "-ss",
            &seek,
            "-i",
            path,
            "-an",
            "-vf",
            &vf,
        ])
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

    if !child_handle.install_or_kill(child, stop) {
        return;
    }

    let frame_bytes = (w as usize) * (h as usize) * 4;
    let mut buf = vec![0u8; frame_bytes];
    let mut anchor_opt: Option<Instant> = None;
    let mut frame_idx: u64 = 0;
    let mut catchup_skips: u32 = 0;
    let frame_period = 1.0 / play_fps;

    while !stop.load(Ordering::Acquire) {
        if stdout.read_exact(&mut buf).is_err() {
            break;
        }
        let anchor = *anchor_opt.get_or_insert_with(|| {
            let delay = started_at.elapsed().as_secs_f64();
            if delay <= PLAYBACK_BRIDGE_MAX_SECS {
                started_at
            } else {
                Instant::now()
                    .checked_sub(Duration::from_secs_f64(PLAYBACK_BRIDGE_MAX_SECS))
                    .unwrap_or(started_at)
            }
        });
        let target_elapsed = (frame_idx as f64) * frame_period;
        let elapsed_now = anchor.elapsed().as_secs_f64();

        // Catch up past the brief startup bridge (~2–3 frames) in a few milliseconds without
        // snapping the playhead backward or uploading already-passed frames.
        if elapsed_now > target_elapsed + frame_period * 1.25
            && catchup_skips < 15
            && (start_secs + target_elapsed + frame_period * 2.0) < duration_secs
        {
            catchup_skips += 1;
            frame_idx += 1;
            continue;
        }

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
            g.first_video_frame_ready = true;
        }
        ctx.request_repaint();
        frame_idx += 1;
    }

    child_handle.take_and_reap();

    if !stop.load(Ordering::Acquire) {
        if let Ok(mut g) = shared.lock() {
            g.finished = true;
            g.audio_levels = [0.0, 0.0];
        }
        ctx.request_repaint();
    }
}

#[cfg(target_os = "windows")]
#[allow(clippy::too_many_arguments)]
fn run_audio_playback_loop(
    path: &str,
    start_secs: f64,
    started_at: Instant,
    mark_eof: bool,
    stop: &AtomicBool,
    audio_gain_bits: &AtomicU32,
    child_handle: &ChildHandle,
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
        .args([
            "-v",
            "error",
            "-analyzeduration",
            "200000",
            "-probesize",
            "500000",
            "-threads",
            "0",
            "-fflags",
            "nobuffer",
            "-ss",
            &seek,
            "-i",
            path,
            "-vn",
        ])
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

    if !child_handle.install_or_kill(child, stop) {
        return;
    }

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
        child_handle.take_and_reap();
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
    let mut synced_initial = mark_eof; // Audio-only starts at 0; video+audio aligns to `started_at`.
    let initial_gain = f32::from_bits(audio_gain_bits.load(Ordering::Relaxed));
    let mut limiter = AudioMasterLimiter::new(SAMPLE_RATE, initial_gain);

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
        if !synced_initial {
            synced_initial = true;
            let delay = started_at.elapsed().as_secs_f64().min(PLAYBACK_BRIDGE_MAX_SECS);
            let mut skip_rem = (((delay * SAMPLE_RATE as f64).round() as usize)
                * (BLOCK_ALIGN as usize))
                & !3;
            let mut discard_buf = [0u8; 4096];
            if skip_rem >= filled {
                skip_rem -= filled;
                while skip_rem > 0 && !stop.load(Ordering::Acquire) {
                    let want = skip_rem.min(discard_buf.len());
                    match stdout.read(&mut discard_buf[..want]) {
                        Ok(0) | Err(_) => {
                            filled = 0;
                            break;
                        }
                        Ok(n) => skip_rem -= n,
                    }
                }
                if filled == 0 || stop.load(Ordering::Acquire) {
                    break;
                }
                continue;
            } else if skip_rem >= 4 {
                read_tmp.copy_within(skip_rem..filled, 0);
                filled -= skip_rem;
            }
        }

        // Align down to 4-byte stereo frame boundary.
        let valid_len = (filled / 4) * 4;
        if valid_len < 4 {
            continue;
        }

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

        // Apply real-time Timeline clip volume gain + CapCut `ClimiterV2`-style 5ms lookahead peak
        // limiter before both `waveOut` speaker output and VU metering (zero hard-clipping "gember").
        let gain = f32::from_bits(audio_gain_bits.load(Ordering::Relaxed));
        limiter.process_stereo_pcm16(&mut read_tmp[..valid_len], gain);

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

    child_handle.take_and_reap();

    if let Ok(mut g) = shared.lock() {
        g.audio_levels = [0.0, 0.0];
        if mark_eof && !stop.load(Ordering::Acquire) {
            g.finished = true;
        }
    }
    ctx.request_repaint();
}

#[cfg(not(target_os = "windows"))]
#[allow(clippy::too_many_arguments)]
fn run_audio_playback_loop(
    _path: &str,
    _start_secs: f64,
    _started_at: Instant,
    _mark_eof: bool,
    _stop: &AtomicBool,
    _audio_gain_bits: &AtomicU32,
    _child_handle: &ChildHandle,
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

        // Verify CapCut `ClimiterV2`-style 5ms lookahead limiter:
        // 1. At `0.0 dB` (`gain = 1.0`) moderate audio passes transparently without clipping.
        // 2. At `+20.0 dB` (`gain = 10.0`) a 440 Hz sine wave stays clean & loud (`> 27_000`) with
        //    ZERO samples hitting hard digital `i16::MAX` / `i16::MIN` clipping (no "gember").
        // 3. Muting (`gain = 0.0`) ramps smoothly to exact silence.
        let sample_rate = 44_100_u32;
        let frames = 2_205_usize; // 50 ms
        let make_sine = |amp: f32| -> Vec<u8> {
            let mut buf = Vec::with_capacity(frames * 4);
            for i in 0..frames {
                let t = (i as f32) / (sample_rate as f32);
                let s = ((2.0 * std::f32::consts::PI * 440.0 * t).sin() * amp * 32767.0).round() as i16;
                buf.extend_from_slice(&s.to_le_bytes());
                buf.extend_from_slice(&s.to_le_bytes());
            }
            buf
        };

        let mut limiter = AudioMasterLimiter::new(sample_rate, 1.0);
        let mut unity = make_sine(0.5);
        limiter.process_stereo_pcm16(&mut unity, 1.0);
        let unity_peak = unity
            .chunks_exact(2)
            .skip(600)
            .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs())
            .max()
            .unwrap_or(0);
        assert!(unity_peak >= 16_000 && unity_peak <= 16_600);

        let mut boosted = make_sine(0.5);
        limiter.process_stereo_pcm16(&mut boosted, 10.0);
        // Process a second 50ms chunk at steady +20 dB so the 10ms gain slew has settled.
        let mut boosted2 = make_sine(0.5);
        limiter.process_stereo_pcm16(&mut boosted2, 10.0);
        let max_boosted = boosted2
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs())
            .max()
            .unwrap_or(0);
        let hard_clipped = boosted2
            .chunks_exact(2)
            .filter(|c| {
                let s = i16::from_le_bytes([c[0], c[1]]);
                s == i16::MAX || s == i16::MIN
            })
            .count();
        assert_eq!(hard_clipped, 0, "lookahead limiter must prevent hard digital clipping");
        assert!(
            max_boosted >= 27_000 && max_boosted <= 31_500,
            "unexpected limited peak: {max_boosted}"
        );

        // Smooth decay to silence when muted (`gain = 0.0`).
        let mut muted = make_sine(0.5);
        limiter.process_stereo_pcm16(&mut muted, 0.0);
        let mut muted2 = make_sine(0.5);
        limiter.process_stereo_pcm16(&mut muted2, 0.0);
        let tail_peak = muted2
            .chunks_exact(2)
            .skip((frames - 200) * 2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs())
            .max()
            .unwrap_or(u16::MAX);
        assert!(tail_peak <= 20, "muted tail should decay cleanly to silence, got {tail_peak}");
    }

    #[test]
    fn scrub_cache_plan_matches_viewport_1to1_and_ram_budget() {
        // 20s 1080p vertical video in a maximized 1080p Player viewport (`480×854` physical px):
        // locks 1:1 to exact playback resolution (zero scrub blur) while honoring 220 MB RAM cap.
        let hi = compute_scrub_cache_plan(20.2, 1080, 1920, (480, 854));
        assert_eq!((hi.width, hi.height), (480, 854));
        assert!(!hi.keyframe_only);
        assert!(hi.max_frames >= 160 && hi.max_frames <= MAX_SCRUB_FRAMES_PER_VIDEO);
        assert!(hi.sample_fps >= 8.0 && hi.sample_fps <= 15.0);
        assert!((hi.width as usize) * (hi.height as usize) * 3 * hi.max_frames <= MAX_SCRUB_CACHE_BYTES_PER_VIDEO);

        // Standard compact window (`304×540`) fits full 240 frames (~11.9 fps).
        let compact = compute_scrub_cache_plan(20.2, 1080, 1920, (304, 540));
        assert_eq!((compact.width, compact.height), (304, 540));
        assert_eq!(compact.max_frames, MAX_SCRUB_FRAMES_PER_VIDEO);

        // Long 10-minute video switches to keyframe-only fast sampling
        let long = compute_scrub_cache_plan(600.0, 1920, 1080, (720, 406));
        assert_eq!((long.width, long.height), (720, 406));
        assert!(long.keyframe_only);
        assert!(long.sample_fps >= 0.3 && long.sample_fps <= 0.5);
    }

    #[test]
    fn scrub_cache_binary_search_finds_nearest_frame_within_tolerance() {
        let mut mgr = ScrubCacheManager::default();
        mgr.insert_test_frames(7, &[0.0, 0.1, 0.2, 0.3, 0.4, 0.5]);

        assert_eq!(mgr.lookup_nearest_key(7, 0.0, 0.2).map(|(_, i)| i), Some(0));
        assert_eq!(mgr.lookup_nearest_key(7, 0.24, 0.2).map(|(_, i)| i), Some(2));
        assert_eq!(mgr.lookup_nearest_key(7, 0.26, 0.2).map(|(_, i)| i), Some(3));
        assert_eq!(mgr.lookup_nearest_key(7, 0.55, 0.2).map(|(_, i)| i), Some(5));
        // Beyond tolerance returns None so FastScrub fallback triggers while cache is still streaming.
        assert_eq!(mgr.lookup_nearest_key(7, 5.0, 0.35), None);
        assert!(mgr.lookup_nearest(7, 0.31, 0.2).is_some());
    }

    #[test]
    fn seek_worker_coalesces_latest_and_flush_discards_stale_results() {
        let mut worker = SeekFrameWorker::default();
        worker.enqueue_without_spawn_for_test(1, 1.0, SeekMode::FastScrub);
        worker.enqueue_without_spawn_for_test(1, 4.5, SeekMode::FastScrub);
        worker.enqueue_without_spawn_for_test(1, 7.2, SeekMode::Exact);

        // Latest-wins: only the newest seek (`7.2s`, `Exact`) remains queued.
        {
            let g = worker.state.0.lock().unwrap();
            let req = g.pending.as_ref().expect("pending seek present");
            assert!((req.time_secs - 7.2).abs() < 1e-6);
            assert_eq!(req.mode, SeekMode::Exact);
        }

        // Simulate a completed frame from generation 1, then FlushSeekCmd (`flush_and_cancel`).
        let gen_before = worker.generation.load(Ordering::Acquire);
        {
            let mut out = worker.latest_result.lock().unwrap();
            *out = Some((
                gen_before,
                SeekResult {
                    asset_id: 1,
                    mode: SeekMode::Exact,
                    image: egui::ColorImage::example(),
                },
            ));
        }
        worker.flush_and_cancel();
        assert!(worker.state.0.lock().unwrap().pending.is_none());
        assert!(worker.poll_result().is_none());
        assert!(worker.generation.load(Ordering::Acquire) > gen_before);
    }
}
