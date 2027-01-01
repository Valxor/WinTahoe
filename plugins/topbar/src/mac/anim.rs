//! topbar: macOS dock periodic tick and bounce animations.

use super::*;

thread_local! {
    static BOUNCE: RefCell<HashMap<isize, Icon>> = RefCell::new(HashMap::new()); // by button key
    static UNDER: Cell<(bool, [i32; 4])> = const { Cell::new((false, [0; 4])) }; // a window lies under the dock, and where
}

/// Releases Oxid-only GDI+ icon caches, bounce/seen maps, and hot-corner window when switching away from Oxid.
pub(crate) unsafe fn release_unused() {
    forget_icons();
    forget_tray_icons();
    corner::corner_destroy();
    BOUNCE.with_borrow_mut(|m| { m.clear(); m.shrink_to_fit(); });
    SEEN.with_borrow_mut(|m| { m.clear(); m.shrink_to_fit(); });
    UNDER.set((false, [0; 4]));
}

/// The apps on the dock, written down for Oxid's settings app when they change (it lists them for the exceptions).
unsafe fn seen_apps() {
    thread_local! { static LAST: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) }; }
    let n = BTNS.with_borrow(|b| b.len());
    let mut v: Vec<(String, String)> = vec![];
    for i in 1..n {
        let Some((p, w, pin_id, stem)) = button_app(i) else { continue };
        let file = p.rsplit('\\').next().unwrap_or("").to_lowercase();
        if file.ends_with(".exe") && !is_host(&p) && !v.iter().any(|x| x.0 == file) {
            let name = real_name(&p, w, &pin_id);
            v.push((file, if name.is_empty() { stem } else { name }));
        }
    }
    if LAST.with_borrow(|l| *l != v) {
        i18n::style::set_dock_seen(&v);
        LAST.set(v);
    }
}

/// Whether the window in front `fg` reaches under the dock `hwnd`, and where it is.
pub(crate) unsafe fn under(fg: HWND, hwnd: HWND) -> (bool, [i32; 4]) {
    let (mut over, mut at) = (false, [0; 4]);
    if !fg.is_null() && fg != hwnd && IsIconic(fg) == 0 && IsWindowVisible(fg) != 0 && IsWindowVisible(hwnd) != 0 {
        let (mut r, mut b): (RECT, RECT) = (zeroed(), zeroed());
        GetWindowRect(fg, &mut r);
        GetWindowRect(hwnd, &mut b);
        // a maximized window hangs over its edges by its (invisible) frame: that part does not count
        let frame = if IsZoomed(fg) != 0 {
            let mut mi: MONITORINFO = zeroed();
            mi.cbSize = size_of::<MONITORINFO>() as u32;
            let mon_left = if GetMonitorInfoW(MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST), &mut mi) != 0 { mi.rcMonitor.left } else { 0 };
            (mon_left - r.left).clamp(0, sc(16))
        } else {
            0
        };
        over = r.bottom - frame > b.top && r.top < b.bottom && r.right > b.left && r.left < b.right;
        at = [r.left, r.top, r.right, r.bottom];
    }
    (over, at)
}

/// Once a second: when the window in front lies under the bar (or just left), the glass copies the screen again.
/// A maximized window never does: the bar keeps its own strip.
pub(crate) unsafe fn tick(hwnd: HWND) {
    let fg = GetForegroundWindow();
    let (over, at) = under(fg, hwnd);
    // "fill the screen" switched, or the list of exceptions changed: the strip comes or goes, the windows follow
    thread_local! { static FIT: RefCell<Option<(bool, Vec<String>)>> = const { RefCell::new(None) }; }
    fit_app(fg);
    let now = (i18n::style::glass_cfg().fill, i18n::style::dock_apps());
    if FIT.with_borrow(|f| f.as_ref() != Some(&now)) {
        let first = FIT.replace(Some(now)).is_none();
        if !first {
            place(hwnd);
        }
        BTNS.with_borrow(|b| b.iter().flat_map(|b| &b.wins).for_each(|&w| fit_app(w)));
    }
    seen_apps();
    // what lies under the glass moves (a page scrolls): looked at again every other second (the setting: every one
    // to ten, or never), not while the bar is in use. The new look is blended in, not swapped (fade.rs).
    thread_local! { static AGE: Cell<u32> = const { Cell::new(0) }; }
    let age = AGE.get() + 1;
    AGE.set(age);
    let every = i18n::style::glass_cfg().look as u32;
    if over && every > 0 && age.is_multiple_of(every) && HOT.get() == NONE && !fly::any_open() {
        liquid::refresh(hwnd);
        InvalidateRect(hwnd, null(), 0);
    }
    corner_place(hwnd);
    // the bell's number: notif::poll asks Windows now and then (in a thread), the answer is counted here
    if i18n::style::glass_cfg().bell || second::any_bell() {
        let count = notif::LIST.lock().map(|l| l.as_ref().map_or(0, |v| v.len())).unwrap_or(0);
        if NOTES.replace(count) != count {
            InvalidateRect(hwnd, null(), 0);
            second::invalidate();
        }
    }
    if IsWindowVisible(hwnd) == 0 {
        return; // away, not moved off the window: bar_step has the glass look again when the dock comes back
    }
    let (was, was_at) = UNDER.replace((over, at));
    if over != was || (over && at != was_at) {
        liquid::refresh(hwnd);
        InvalidateRect(hwnd, null(), 0);
    }
}

/// The icon of an app starts to bounce: it was clicked and its window is not there yet.
pub(crate) unsafe fn bounce(key: isize) {
    BOUNCE.with_borrow_mut(|m| m.entry(key).or_default().hops = Some((now_ms(), false)));
    let bar = BAR.load(Relaxed) as HWND;
    InvalidateRect(bar, null(), 0);
}

/// How high the icon of `key` is in its bounce now (0 = resting). `running`: its window is up. With Windows' animation
/// effects off the icon rests, bounce asked for or not.
pub(super) unsafe fn hop(key: isize, running: bool, attention: bool) -> f32 {
    if !winrust_common::motion::enabled() {
        BOUNCE.with_borrow_mut(|m| m.clear());
        return 0.0;
    }
    let height = BOUNCE.with_borrow_mut(|m| {
        if !running && !attention && !m.contains_key(&key) { return None; }
        let icon = m.entry(key).or_default();
        let height = icon.step(now_ms(), running, attention);
        if !running && icon.hops.is_none() { m.remove(&key); }
        height
    });
    if height.is_some() { BUSY.set(true); }
    height.unwrap_or(0.0)
}

const PERIOD: u64 = 420; // of one hop, ms
const YOUNG: u64 = 10_000; // an app this long after its window came up is still opening

/// One icon: why and since when it hops, and what it did before.
#[derive(Default)]
struct Icon {
    hops: Option<(u64, bool)>, // since when, and whether for attention
    last: Option<u64>, // the hop after which it rests
    up: Option<u64>, // when its window came up
    answered: bool, // it has hopped for the attention that is still asked for
}

impl Icon {
    /// How high it is at `now`; None: it rests. An app that starts hops until its window shows up. One that wants attention
    /// hops three times and rests, however long it goes on asking (the dot below it does too). An app that has just opened
    /// asks only because Windows did not let it come to the front: that is no reason to hop.
    fn step(&mut self, now: u64, running: bool, attention: bool) -> Option<f32> {
        if !running { self.up = None; } else if self.up.is_none() { self.up = Some(now); }
        if !attention {
            self.answered = false;
        } else if !self.answered && self.hops.is_none() {
            self.answered = true;
            if self.up.is_none_or(|up| now.saturating_sub(up) >= YOUNG) { self.hops = Some((now, true)); }
        }
        let (since, asks) = self.hops?;
        let t = now.saturating_sub(since);
        // whatever ends it, the hop it is in is finished
        let over = if asks { t >= 2 * PERIOD || !attention } else { running || t > 12_000 };
        if !over { self.last = None; } else if self.last.is_none() { self.last = Some(t / PERIOD); }
        if self.last.is_some_and(|l| t / PERIOD > l) {
            (self.hops, self.last) = (None, None);
            return None;
        }
        let p = (t % PERIOD) as f32 / PERIOD as f32;
        Some((std::f32::consts::PI * p).sin() * if asks { 0.7 } else { 1.0 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_launch_hops_until_the_window_is_there() {
        let mut i = Icon { hops: Some((0, false)), ..Icon::default() };
        assert!(i.step(3000, false, false).is_some());
        assert!(i.step(3010, true, false).is_some(), "it lands first");
        assert!(i.step(3010 + PERIOD, true, false).is_none(), "open: it stops, nobody has to click it");
        let mut lost = Icon { hops: Some((0, false)), ..Icon::default() };
        lost.step(12_100, false, false);
        assert!(lost.step(12_100 + PERIOD, false, false).is_none(), "a program that never shows a window");
    }

    #[test]
    fn an_app_that_has_just_opened_does_not_hop_for_attention() {
        let mut i = Icon { hops: Some((0, false)), ..Icon::default() };
        i.step(2000, true, false);
        i.step(2000 + PERIOD, true, true);
        for t in (2500..60_000).step_by(100) { assert!(i.step(t, true, true).is_none(), "{t}"); }
    }

    #[test]
    fn attention_is_three_hops_and_again_only_when_it_is_asked_anew() {
        let mut i = Icon::default();
        i.step(0, true, false);
        assert!(i.step(20_000, true, true).is_some() && i.step(21_000, true, true).is_some());
        i.step(21_300, true, true);
        for t in (21_800..60_000).step_by(100) { assert!(i.step(t, true, true).is_none(), "{t}"); }
        assert!(i.step(60_000, true, false).is_none());
        assert!(i.step(61_000, true, true).is_some());
    }
}
