//! The thread that works out the glass (`winrust_common::glass`), so that the bar never waits for it.
use super::*;
use winrust_common::glass::{Glass, corner, render};
pub(super) struct Job {
    /// The surface it is for: painted again when the answer is there.
    pub(super) hwnd: isize,
    pub(super) w: u32,
    pub(super) h: u32,
    pub(super) ppp: f32,
    pub(super) bg: Vec<u8>,
    /// The glass, in pixels of the frame: x, y, width, height, corner radius.
    pub(super) shape: [f32; 5],
    pub(super) mat: Mat,
    pub(super) tint: f32,
    pub(super) clarity: f32,
    pub(super) light: bool,
}
pub(super) static TX: Mutex<Option<SyncSender<(Job, SyncSender<Vec<u8>>)>>> = Mutex::new(None);
/// Which worker the statics below speak for: `stop` moves it on, so that a retiring one leaves them alone.
static EPOCH: AtomicU32 = AtomicU32::new(0);
pub(super) static READY: AtomicBool = AtomicBool::new(false);
/// 0 = not started, 1 = starting, 2 = running, 3 = it is gone.
pub(super) static STATE: AtomicU8 = AtomicU8::new(0);
pub(super) static FAILS: AtomicU32 = AtomicU32::new(0); // ms waited in a row for glass that did not come
pub(super) static PAUSED: AtomicU64 = AtomicU64::new(0); // plain surfaces until this moment, ms
/// Starts the worker; it is ready at once. Safe to call often.
pub(crate) fn warm() {
    if unsafe { crate::now_ms() } < PAUSED.load(Relaxed) {
        return;
    }
    if STATE.compare_exchange(0, 1, Relaxed, Relaxed).is_err() {
        return;
    }
    let (tx, rx) = sync_channel::<(Job, SyncSender<Vec<u8>>)>(4);
    let mine = {
        let mut slot = TX.lock().unwrap_or_else(|e| e.into_inner());
        *slot = Some(tx);
        READY.store(true, Relaxed);
        STATE.store(2, Relaxed);
        EPOCH.load(Relaxed)
    };
    std::thread::spawn(move || {
        // Bound before `reset` so `reset` clears `TX` and updates `STATE` before `rx` closes.
        let rx = rx;
        struct Reset(u32);
        impl Drop for Reset {
            fn drop(&mut self) {
                if_current(self.0, |slot| {
                    *slot = None;
                    READY.store(false, Relaxed);
                    PAUSED.store(unsafe { crate::now_ms() } + 30_000, Relaxed);
                    STATE.store(0, Relaxed);
                });
            }
        }
        let _reset = Reset(mine);
        while let Ok((mut job, mut reply)) = rx.recv() {
            if EPOCH.load(Relaxed) != mine {
                break;
            }
            // only the newest is wanted: a surface whose glass is dropped here asks again
            while let Ok(newer) = rx.try_recv() {
                let other = job.hwnd;
                (job, reply) = newer; // the older one's reply goes: its surface finds that out and asks again
                if other != job.hwnd {
                    unsafe { invalidate_if_visible(other as HWND) };
                }
            }
            let glass = Glass::new(job.mat == Mat::Bar, job.light, job.tint, job.clarity, job.shape, job.ppp);
            let mut px = render(&job.bg, job.w as usize, job.h as usize, &glass);
            corner::lift(&mut px, &job.bg, job.w as usize, job.shape);
            let _ = reply.send(px);
            unsafe { invalidate_if_visible(job.hwnd as HWND) };
        }
    });
}
/// Stops only the worker thread; `warm` starts a new one.
pub(crate) fn stop_worker() {
    let mut slot = TX.lock().unwrap_or_else(|e| e.into_inner());
    let had = slot.take().is_some() || STATE.load(Relaxed) != 0 || READY.load(Relaxed);
    if had {
        EPOCH.fetch_add(1, Relaxed);
    }
    READY.store(false, Relaxed);
    STATE.store(0, Relaxed);
    FAILS.store(0, Relaxed);
    PAUSED.store(0, Relaxed);
}

/// Lets the worker go (the style has no glass any more) and releases cached surface buffers, tilt frame, and pacer.
pub(crate) fn stop() {
    super::capture::CACHE.with_borrow_mut(|c| {
        c.clear();
        c.shrink_to_fit();
    });
    super::tilt_fill::clear_tilt();
    unsafe { super::fade::shutdown() };
    stop_worker();
}

/// Releases the worker and the glass caches whenever the active style or glass settings no longer need them.
pub(crate) fn sync_worker() {
    let style_glass = crate::style().glass();
    if !style_glass {
        stop();
    } else if !wanted() {
        stop_worker();
    }
}

fn if_current(mine: u32, set: impl FnOnce(&mut Option<SyncSender<(Job, SyncSender<Vec<u8>>)>>)) {
    let mut slot = TX.lock().unwrap_or_else(|e| e.into_inner());
    if EPOCH.load(Relaxed) == mine {
        set(&mut slot);
    }
}

pub(crate) fn ready() -> bool {
    READY.load(Relaxed) && STATE.load(Relaxed) == 2 && unsafe { crate::now_ms() } >= PAUSED.load(Relaxed)
}

pub(super) unsafe fn invalidate_if_visible(hwnd: HWND) {
    if !hwnd.is_null() && IsWindowVisible(hwnd) != 0 {
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
}

/// Reason a glass job did not produce usable pixels on this paint.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Miss {
    Pending { hung: bool, waited_ms: u32 },
    Superseded,
    QueueFull,
    BadReply,
    Unavailable,
}

/// Computes `(next_fails, pause, retry_paint)` after glass that did not come.
/// Only a superseded job on a healthy, visible window triggers an immediate repaint;
/// a full queue, invalid reply, or paused worker never spins in a tight `WM_PAINT` loop.
pub(super) fn miss_action(miss: Miss, prev_fails: u32, worker_ready: bool, visible: bool) -> (u32, bool, bool) {
    let (cost, hung, retry_candidate) = match miss {
        Miss::Pending { hung, waited_ms } => (waited_ms.saturating_add(1), hung, false),
        Miss::Superseded => (1, false, true),
        Miss::QueueFull | Miss::BadReply => (250, false, false),
        Miss::Unavailable => (1000, true, false),
    };
    let next_fails = prev_fails.saturating_add(cost);
    let pause = hung || next_fails >= 1000;
    let retry = retry_candidate && !pause && worker_ready && visible;
    (if pause { 0 } else { next_fails }, pause, retry)
}
