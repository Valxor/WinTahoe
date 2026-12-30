//! The menu bar that gets out of the way (`topbar-menubar-hide.txt`), like "Automatically hide the menu bar" on a Mac:
//! windows get the whole height, the bar slides down when the pointer rests against the top of the screen and goes up
//! again when it has left. A full-screen app keeps its screen: there nothing comes down.
use super::*;
use crate::edge::{edge_distance, edge_ms};
use crate::fullscreen::{AutoHideState, any_under, classic_menu_on};
use crate::workarea::Edge;

pub(super) const WATCH: usize = 3; // the timer: the pointer, and the frames of the slide
const STEP_MS: u32 = 10;
const SLIDE_MS: f32 = 220.0;
const LEAVE_MS: u64 = 350; // it stays this long after the pointer has gone
const DWELL_MS: u64 = 100; // a pointer that only bumps into the edge on its way does not call it
const TOUCH_PX: i32 = 2;

#[derive(Clone, Copy)]
struct Slide {
    from: f32,
    to: f32,
    since: u64,
}

thread_local! {
    static PART: Cell<f32> = const { Cell::new(1.0) }; // how much of the bar is out: 0 away, 1 in place
    static SLIDE: Cell<Option<Slide>> = const { Cell::new(None) };
    static KEPT: Cell<AutoHideState> = const { Cell::new(AutoHideState::new()) };
    static TOUCH: Cell<Option<u64>> = const { Cell::new(None) }; // since when the pointer rests against the edge
    static BACKED: Cell<bool> = const { Cell::new(false) }; // a window lies under the bar: it needs a ground of its own
}

/// The setting, while there is a menu bar.
pub(crate) fn enabled() -> bool {
    on() && opt(Opt::MenuBarHide) != 0
}

/// The bar is off the screen now.
pub(super) fn away() -> bool {
    enabled() && PART.get() <= 0.0 && SLIDE.get().is_none()
}

pub(super) fn part() -> f32 {
    if enabled() { PART.get() } else { 1.0 }
}

/// How many of the bar's `h` rows are still above the screen.
pub(super) fn above(h: i32) -> i32 {
    ((1.0 - part()) * h as f32).round() as i32
}

/// The ground under the text (premultiplied): none over the wallpaper, a nearly solid one over a window.
pub(super) fn ground() -> u32 {
    match (enabled() && BACKED.get(), style().light()) {
        (false, _) => 0x0100_0000, // not quite clear: a fully clear pixel lets the click through to the window below
        (true, true) => premultiplied(0xF4, 0x00F6_F6F8),
        (true, false) => premultiplied(0xEE, 0x001E_1E21),
    }
}

fn premultiplied(a: u32, rgb: u32) -> u32 {
    let ch = |s: u32| (((rgb >> s & 255) * a + 127) / 255) << s;
    a << 24 | ch(16) | ch(8) | ch(0)
}

/// Where a slide is after `ms`.
fn slid(s: Slide, ms: u64) -> f32 {
    let left = 1.0 - (ms as f32 / SLIDE_MS).min(1.0);
    s.to + (s.from - s.to) * left * left * left
}

/// Whether something asks for the bar: the pointer resting on the edge calls it, one anywhere on it keeps it.
fn wanted(shown: bool, inside: bool, rested: Option<u64>, held: bool) -> bool {
    held || if shown { inside } else { rested.is_some_and(|ms| ms >= DWELL_MS) }
}

/// Text and symbols are dark on a light ground: the wallpaper's, or the bar's own over a window.
pub(super) unsafe fn choose_ink(hwnd: HWND) {
    if enabled() {
        let [l, t, r, _] = barmon::rect();
        BACKED.set(any_under(barmon::hmon() as isize, [l, t, r, t + height()]));
        if BACKED.get() {
            return DARK.set(style().light());
        }
    }
    draw::sample_wallpaper(hwnd);
}

/// The now-playing widget stands on the bar and is a program of its own: it slides along.
unsafe fn tell_widget() {
    const HWND_MESSAGE: HWND = -3isize as HWND;
    let w = FindWindowExW(HWND_MESSAGE, null_mut(), wide("ViewBarSpotify").as_ptr(), wide("View Bar Spotify main").as_ptr());
    if !w.is_null() {
        PostMessageW(w, RegisterWindowMessageW(wide("WinRustMenuBarMoved").as_ptr()), 0, 0);
    }
}

/// The widget's own card or menu, under the pointer: the bar it hangs from stays.
unsafe fn over_widget(pt: POINT) -> bool {
    let mut name = [0u16; 32];
    let n = GetClassNameW(WindowFromPoint(pt), name.as_mut_ptr(), 32).max(0) as usize;
    String::from_utf16_lossy(&name[..n]) == "ViewBarSpotify"
}

/// Starts or stops the watch, as the setting asks. Called whenever the bar is placed.
pub(super) unsafe fn sync(hwnd: HWND) {
    if enabled() {
        SetTimer(hwnd, WATCH, STEP_MS, None);
        return;
    }
    KillTimer(hwnd, WATCH);
    SLIDE.set(None);
    if PART.replace(1.0) < 1.0 {
        super::wnd::repaint(hwnd);
        tell_widget();
    }
}

/// One look at the pointer, or one frame of the slide.
pub(super) unsafe fn watch(hwnd: HWND) {
    if !enabled() {
        return sync(hwnd);
    }
    let now = now_ms();
    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    let dist = barmon::with_others(|o| edge_distance(Edge::Top, barmon::rect(), o, (pt.x, pt.y)));
    let shown = SLIDE.get().map_or(PART.get() > 0.0, |s| s.to > 0.0);
    // a window being dragged to the top is not a call for the bar
    let touching = dist.is_some_and(|(d, _)| d < TOUCH_PX) && (shown || GetAsyncKeyState(VK_LBUTTON as i32) >= 0);
    if !touching {
        TOUCH.set(None);
    } else if TOUCH.get().is_none() {
        TOUCH.set(Some(now));
    }
    let inside = dist.is_some_and(|(d, _)| d < height());
    let covered = FULLSCREEN.load(Relaxed) && !bar_revealed();
    let held = bar_revealed() || shown && (OPEN.get().is_some() || over_widget(pt) || classic_menu_on(barmon::hmon()));
    let want = wanted(shown, inside, TOUCH.get().map(|t| now.saturating_sub(t)), held);
    let mut kept = KEPT.get();
    let show = !covered && kept.should_show_secondary(want, shown, now, LEAVE_MS);
    KEPT.set(kept);
    if show != shown {
        start(hwnd, show, now);
    }
    if SLIDE.get().is_some() {
        step(hwnd, now);
    }
    SetTimer(hwnd, WATCH, if SLIDE.get().is_some() { STEP_MS } else { edge_ms(dist, show) }, None);
}

unsafe fn start(hwnd: HWND, show: bool, now: u64) {
    let to = if show { 1.0 } else { 0.0 };
    if show && PART.get() <= 0.0 {
        super::wnd::follow_front();
        choose_ink(hwnd);
    }
    let still = !winrust_common::motion::enabled();
    SLIDE.set(Some(Slide { from: PART.get(), to, since: if still { 0 } else { now } }));
}

unsafe fn step(hwnd: HWND, now: u64) {
    let Some(s) = SLIDE.get() else { return };
    let ms = now.saturating_sub(s.since);
    PART.set(slid(s, ms));
    if ms as f32 >= SLIDE_MS {
        PART.set(s.to);
        SLIDE.set(None);
    }
    if away() {
        ShowWindow(hwnd, SW_HIDE);
        draw::publish_part(hwnd);
    } else {
        super::wnd::repaint(hwnd);
        if IsWindowVisible(hwnd) == 0 {
            super::wnd::raise(hwnd);
        }
    }
    tell_widget();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slide_starts_where_the_bar_is_and_ends_in_place() {
        let down = Slide { from: 0.0, to: 1.0, since: 0 };
        assert_eq!((slid(down, 0), slid(down, 220), slid(down, 9000)), (0.0, 1.0, 1.0));
        assert!(slid(down, 60) > 0.5, "it answers at once and settles gently");
        let up = Slide { from: 0.6, to: 0.0, since: 0 }; // turned round on its way down
        assert_eq!((slid(up, 0), slid(up, 220)), (0.6, 0.0));
        assert!((0..22).all(|i| slid(up, i * 10) >= slid(up, i * 10 + 10)));
    }

    #[test]
    fn only_a_pointer_that_rests_on_the_edge_calls_the_bar() {
        assert!(!wanted(false, true, None, false), "near the top, not against it");
        assert!(!wanted(false, true, Some(40), false), "on its way");
        assert!(wanted(false, true, Some(100), false));
        assert!(wanted(true, true, None, false), "anywhere on the bar keeps it");
        assert!(!wanted(true, false, None, false));
        assert!(wanted(true, false, None, true), "a menu of its is open");
    }

    #[test]
    fn the_ground_is_premultiplied() {
        assert_eq!(premultiplied(0xFF, 0x0012_3456), 0xFF12_3456);
        assert_eq!(premultiplied(0x80, 0x00FF_FFFF), 0x8080_8080);
        assert_eq!(premultiplied(0, 0x00FF_FFFF), 0);
    }
}
