use std::io::Read;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};

use crate::{ChildHandle, RepaintNotifier, RgbaFrame, hidden_ffmpeg};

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
    pub image: RgbaFrame,
}

pub(crate) struct SeekRequest {
    asset_id: u64,
    path: String,
    pub(crate) time_secs: f64,
    target_phys: (u32, u32),
    pub(crate) mode: SeekMode,
    generation: u64,
    notify_repaint: RepaintNotifier,
}

pub(crate) struct SeekWorkerShared {
    pub(crate) pending: Option<SeekRequest>,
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
    pub(crate) state: Arc<(Mutex<SeekWorkerShared>, Condvar)>,
    pub(crate) generation: Arc<AtomicU64>,
    active_child: ChildHandle,
    pub(crate) latest_result: Arc<Mutex<Option<(u64, SeekResult)>>>,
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
        notify_repaint: RepaintNotifier,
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
                notify_repaint,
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
    pub(crate) fn enqueue_without_spawn_for_test(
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
            notify_repaint: crate::noop_notifier(),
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
                (req.notify_repaint)();
            }
        }
    }
}

fn decode_seek_frame_cancellable(
    req: &SeekRequest,
    cancel: &AtomicBool,
    child_handle: &ChildHandle,
) -> Option<RgbaFrame> {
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
        Some(RgbaFrame::from_rgba(cw, ch, buf))
    } else {
        None
    }
}


