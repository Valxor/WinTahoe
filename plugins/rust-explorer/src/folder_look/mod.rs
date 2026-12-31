//! rust-explorer: "Customize folder…", the window that gives a folder a colour and an emoji, as in the Finder of macOS Tahoe.
//! A small pane of glass near the pointer: every pick is on the folder at once, Esc or a click elsewhere closes it.
//! What it draws: `view.rs`; where the looks are kept: `labels.rs`.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use super::ui::{folder_icon::Look, sc};
use windows_sys::Win32::{Graphics::{Dwm::DwmFlush, Gdi::*}, UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_ADD, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_NEXT, VK_OEM_MINUS, VK_OEM_PLUS, VK_PRIOR, VK_RETURN, VK_RIGHT, VK_SUBTRACT, VK_UP}};
use winrust_common::folder_look::{LARGEST, SMALLEST};
use winrust_common::glass::screen::{Backdrop, Place, on as glass_on};

mod view;
pub(crate) use view::done_label;
use view::{CATS, Hit, Lay, ROWS, hit, last_top, lay};

const WM_MOUSELEAVE: u32 = 0x02A3; // not exported under the enabled features

struct Win {
    asked: HWND, // the window it was opened from
    folder: PathBuf,
    look: Look,
    cat: u8,
    shown: Vec<&'static str>, // the emoji of `cat` this Windows can draw
    top: usize, // the first row on screen
    hot: Option<Hit>,
    tracking: bool,
    drag: Option<i32>, // the scroll thumb is held; where on it
    sizing: bool, // the emoji's size is being dragged
    ground: Vec<u32>, // the empty pane, premultiplied 0xAARRGGBB
    done: bool,
}

thread_local! { static WIN: RefCell<Option<Win>> = const { RefCell::new(None) }; }

fn of(cat: u8) -> Vec<&'static str> {
    use winrust_common::emoji::{EMOJIS, has};
    EMOJIS.iter().filter(|e| e.cat == cat && has(e.ch)).map(|e| e.ch).collect()
}

impl Win {
    fn go(&mut self, cat: u8) { (self.cat, self.shown, self.top) = (cat, of(cat), 0); }

    fn scroll(&mut self, rows: i32) { self.top = (self.top as i32 + rows).clamp(0, last_top(self.shown.len()) as i32) as usize; }

    /// What a click on `what` does to the look; the one that is on comes off.
    fn pick(&mut self, what: Hit) -> bool {
        let was = self.look.clone();
        match what {
            Hit::Tone(4) => self.look.tone = None, // blue is what a folder is
            Hit::Tone(t) => self.look.tone = Some(t),
            Hit::Emoji(i) => if let Some(&ch) = self.shown.get(i) {
                if self.look.emoji == ch { (self.look.emoji, self.look.size) = (String::new(), LARGEST); } else { self.look.emoji = ch.into(); }
            },
            Hit::Reset => self.look = Look::default(),
            Hit::Done => self.done = true,
            Hit::Cat(c) => self.go(c),
            Hit::Bar | Hit::Size => {}
        }
        self.look != was
    }
}

/// Makes the emoji `by` percent larger and keeps that.
unsafe fn grow(h: HWND, by: i32) {
    with(h, |w| if !w.look.emoji.is_empty() { w.look.size = (i32::from(w.look.size) + by).clamp(SMALLEST.into(), LARGEST.into()) as u8; });
    keep();
}

/// Gives the folder the look in the window.
fn keep() {
    let now = WIN.with_borrow(|w| w.as_ref().map(|w| (w.asked, w.folder.clone(), w.look.clone())));
    if let Some((asked, folder, look)) = now { labels::set_look(asked, &folder, look); }
}

/// Runs `f` on the open window's state and paints it anew.
unsafe fn with(h: HWND, f: impl FnOnce(&mut Win)) {
    WIN.with_borrow_mut(|w| if let Some(w) = w { f(w) });
    show(h);
}

unsafe fn show(h: HWND) { ui::at_dpi_of(h, || WIN.with_borrow(|w| if let Some(w) = w { view::show(h, w) })); }

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let at = || (lp as i16 as i32, (lp >> 16) as i16 as i32);
    let find = |(x, y): (i32, i32)| ui::at_dpi_of(h, || WIN.with_borrow(|w| w.as_ref().and_then(|w| hit(&lay(sc(1000)), w.shown.len(), w.top, x, y))));
    match m {
        WM_MOUSEMOVE => {
            let (what, y) = (find(at()), at().1);
            let l = ui::at_dpi_of(h, || lay(sc(1000)));
            let (mut paint, mut track) = (false, false);
            WIN.with_borrow_mut(|w| if let Some(w) = w {
                if w.sizing {
                    w.look.size = view::sized(&l, at().0);
                    paint = true;
                } else if let Some(grip) = w.drag {
                    w.top = view::dragged(&l, w.shown.len(), y - grip);
                    paint = true;
                } else if w.hot != what { w.hot = what; paint = true; }
                track = !std::mem::replace(&mut w.tracking, true);
            });
            if track { TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }); }
            if paint { show(h); }
        }
        WM_MOUSELEAVE => with(h, |w| (w.hot, w.tracking) = (None, false)),
        WM_LBUTTONDOWN => {
            let l = ui::at_dpi_of(h, || lay(sc(1000)));
            match find(at()) {
                Some(Hit::Size) if WIN.with_borrow(|w| w.as_ref().is_some_and(|w| !w.look.emoji.is_empty())) => {
                    SetCapture(h);
                    with(h, |w| (w.sizing, w.look.size) = (true, view::sized(&l, at().0)));
                }
                Some(Hit::Bar) => {
                    SetCapture(h);
                    with(h, |w| {
                        let thumb = view::thumb(&l, w.shown.len(), w.top);
                        let y = at().1;
                        let grip = if y >= thumb.top && y < thumb.bottom { y - thumb.top } else { (thumb.bottom - thumb.top) / 2 };
                        w.drag = Some(grip);
                        w.top = view::dragged(&l, w.shown.len(), y - grip);
                    });
                }
                _ => {}
            }
        }
        WM_LBUTTONUP => {
            let held = WIN.with_borrow_mut(|w| w.as_mut().and_then(|w| w.drag.take())).is_some();
            if WIN.with_borrow(|w| w.as_ref().is_some_and(|w| w.sizing)) { ReleaseCapture(); return 0; } // WM_CAPTURECHANGED keeps it
            if held { ReleaseCapture(); return 0; }
            let Some(what) = find(at()) else { return 0 };
            let mut save = false;
            with(h, |w| save = w.pick(what));
            if save { keep(); }
        }
        WM_CAPTURECHANGED => {
            let sized = WIN.with_borrow_mut(|w| w.as_mut().is_some_and(|w| { w.drag = None; std::mem::take(&mut w.sizing) }));
            if sized { show(h); keep(); }
        }
        WM_MOUSEWHEEL => {
            thread_local!(static REST: std::cell::Cell<i32> = const { std::cell::Cell::new(0) });
            let (steps, rest) = wheel_steps(REST.get(), (wp >> 16) as i16 as i32 * 2); // two rows a notch
            REST.set(rest);
            with(h, |w| w.scroll(-steps));
        }
        WM_KEYDOWN => match wp as u16 {
            VK_ESCAPE | VK_RETURN => WIN.with_borrow_mut(|w| if let Some(w) = w { w.done = true; }),
            VK_UP => with(h, |w| w.scroll(-1)),
            VK_DOWN => with(h, |w| w.scroll(1)),
            VK_PRIOR => with(h, |w| w.scroll(-ROWS)),
            VK_NEXT => with(h, |w| w.scroll(ROWS)),
            VK_LEFT => with(h, |w| w.go((w.cat + CATS - 2) % CATS + 1)),
            VK_RIGHT => with(h, |w| w.go(w.cat % CATS + 1)),
            VK_ADD | VK_OEM_PLUS => grow(h, 5),
            VK_SUBTRACT | VK_OEM_MINUS => grow(h, -5),
            _ => {}
        },
        WM_ACTIVATE if wp & 0xFFFF == 0 => WIN.with_borrow_mut(|w| if let Some(w) = w { w.done = true; }), // a click elsewhere
        WM_CLOSE => WIN.with_borrow_mut(|w| if let Some(w) = w { w.done = true; }),
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    0
}

/// The empty pane at (x, y): the glass of the menus over the screen, or a plain one.
unsafe fn ground(x: i32, y: i32, l: &Lay, scale: f32) -> Vec<u32> {
    let room = (winrust_common::glass::screen::ROOM as f32 * scale).ceil() as i32;
    let glass = if glass_on() { Backdrop::take(x - room, y - room, l.w + 2 * room, l.h + 2 * room) } else { None };
    if let Some(b) = glass { return b.pane(Place { x, y, w: l.w, h: l.h, radius: l.radius }, scale, true); }
    let [r, g, b, _] = ui::pal().bg.to_le_bytes();
    let mut px = vec![0xFF00_0000 | (r as u32) << 16 | (g as u32) << 8 | b as u32; (l.w * l.h) as usize];
    winrust_common::glass::corner::cut(&mut px, l.w, l.h, l.radius);
    px
}

/// The window for `folder`, near `at` (None: the pointer). Returns when it is closed.
pub(crate) fn open(h: HWND, folder: &Path, at: Option<POINT>) {
    if WIN.with_borrow(Option::is_some) { return; }
    unsafe {
        let owner = GetAncestor(h, GA_ROOT);
        let at = at.unwrap_or_else(|| { let mut p = POINT::default(); GetCursorPos(&mut p); p });
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..std::mem::zeroed() };
        if GetMonitorInfoW(MonitorFromPoint(at, MONITOR_DEFAULTTONEAREST), &mut mi) == 0 { return; }
        let (inst, class) = (GetModuleHandleW(ptr::null()), w("RxFolderLook"));
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), hCursor: LoadCursorW(0 as _, IDC_ARROW), ..std::mem::zeroed() });
        let win = CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW, class.as_ptr(), w(labels::menu_label()).as_ptr(), WS_POPUP, at.x, at.y, 1, 1, owner, ptr::null_mut(), inst, ptr::null());
        if win.is_null() { return; }
        ui::at_dpi_of(win, || {
            let (l, work) = (lay(sc(1000)), mi.rcWork);
            let x = (at.x - l.w / 2).clamp(work.left + sc(8), (work.right - l.w - sc(8)).max(work.left + sc(8)));
            let y = (at.y - sc(60)).clamp(work.top + sc(8), (work.bottom - l.h - sc(8)).max(work.top + sc(8)));
            for _ in 0..3 { DwmFlush(); } // the menu that was picked from leaves the screen first
            let look = labels::look(folder).unwrap_or_default();
            let cat = winrust_common::emoji::EMOJIS.iter().find(|e| e.ch == look.emoji).map_or(7, |e| e.cat); // the objects: what one marks folders with
            let mut state = Win { asked: h, folder: folder.into(), look, cat, shown: of(cat), top: 0, hot: None, tracking: false, drag: None, sizing: false, ground: ground(x, y, &l, ui::scale()), done: false };
            if let Some(i) = state.shown.iter().position(|&ch| ch == state.look.emoji) { state.scroll(i as i32 / view::COLS - ROWS / 2); }
            WIN.set(Some(state));
            SetWindowPos(win, HWND_TOPMOST, x, y, l.w, l.h, SWP_NOACTIVATE);
        });
        show(win);
        ShowWindow(win, SW_SHOW);
        SetForegroundWindow(win);
        SetFocus(win);
        let mut msg: MSG = std::mem::zeroed();
        while WIN.with_borrow(|w| w.as_ref().is_some_and(|w| !w.done)) {
            if GetMessageW(&mut msg, ptr::null_mut(), 0, 0) <= 0 { PostQuitMessage(msg.wParam as i32); break; }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let ours = GetForegroundWindow() == win;
        WIN.set(None);
        DestroyWindow(win);
        if ours && !desk() { SetForegroundWindow(owner); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pick_sets_the_look_and_a_second_one_takes_the_emoji_off() {
        let mut w = Win { asked: ptr::null_mut(), folder: "C:\\a".into(), look: Look::default(), cat: 1, shown: vec!["x", "y"], top: 0, hot: None, tracking: false, drag: None, sizing: false, ground: vec![], done: false };
        assert!(w.pick(Hit::Tone(0)) && w.pick(Hit::Emoji(1)));
        assert_eq!(w.look, Look { tone: Some(0), emoji: "y".into(), size: LARGEST });
        w.look.size = 30;
        assert!(!w.pick(Hit::Emoji(9)) && !w.pick(Hit::Tone(0)));
        assert!(w.pick(Hit::Emoji(1)) && w.look.emoji.is_empty() && w.look.size == LARGEST);
        assert!(w.pick(Hit::Tone(4)));
        assert_eq!(w.look, Look::default(), "blue is the usual look");
        assert!(!w.pick(Hit::Reset) && !w.done);
        w.pick(Hit::Done);
        assert!(w.done);
    }

    #[test]
    fn every_kind_of_emoji_has_some_and_the_arrows_go_round() {
        for cat in 1..=CATS { assert!(of(cat).len() > 20, "{cat}"); }
        assert_eq!([1u8, 9].map(|c| (c + CATS - 2) % CATS + 1), [9, 8]);
        assert_eq!([1u8, 9].map(|c| c % CATS + 1), [2, 1]);
    }
}
