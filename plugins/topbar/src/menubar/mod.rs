//! The Mac's menu bar: a clear strip along the top of the main bar's monitor. Left: the mark, the app in front and its
//! menus. Right: the tray icons, the language, sound, battery, network, search, the control centre and the clock, which
//! the dock then leaves out (`moved`). It is only there with the macOS dock and can be switched off
//! (`topbar-no-menubar.txt`), which puts everything back on the dock, or told to hide until it is needed (`hide`).
use super::*;

mod about;
mod battery;
mod draw;
mod hide;
mod layout;
mod look;
mod menus;
mod wnd;

use layout::{Item, Slot};

/// The bar's height, logical px.
const HEIGHT: i32 = 28;

/// The app the menus belong to: the last window in front that is not one of the bar's own.
#[derive(Clone, Default)]
struct Front {
    window: isize, // 0: the desktop, or nothing yet
    name: String,
}

thread_local! {
    static WND: Cell<HWND> = const { Cell::new(null_mut()) };
    static SLOTS: RefCell<Vec<Slot>> = const { RefCell::new(Vec::new()) };
    static FRONT: RefCell<Front> = const { RefCell::new(Front { window: 0, name: String::new() }) };
    static OPEN: Cell<Option<Item>> = const { Cell::new(None) }; // whose menu or panel is open
    static ANCHOR: Cell<Option<i32>> = const { Cell::new(None) }; // the left edge (screen x) of the menu about to open
    static DARK: Cell<bool> = const { Cell::new(false) }; // dark text: the wallpaper under the bar is a light one
}

/// The menu bar is part of the look now.
pub(crate) fn on() -> bool {
    mac_dock() && opt(Opt::NoMenuBar) == 0
}

/// The dock being laid out is the main one, and its tray, status icons and clock are up here instead.
pub(crate) fn moved() -> bool {
    on() && !second::lent()
}

/// The bar's height, px (0: no menu bar).
pub(crate) fn height() -> i32 {
    if on() { sc(HEIGHT) } else { 0 }
}

/// The strip the bar keeps free of windows at the top of its monitor, px: none while it hides.
pub(crate) fn strip() -> i32 {
    if hide::enabled() { 0 } else { height() }
}

/// `w` is the menu bar's window.
pub(crate) fn is(w: HWND) -> bool {
    !w.is_null() && w == WND.get()
}

/// The menu bar's window (null: none).
pub(crate) fn window() -> HWND {
    WND.get()
}

/// The left edge of a menu asked for from up here; taken by the panel that opens (`fly::open`).
pub(crate) fn take_anchor() -> Option<i32> {
    ANCHOR.take()
}

/// Opens what `f` opens under the menu bar, its left edge at screen `x`.
pub(crate) fn anchored(x: i32, f: impl FnOnce()) {
    ANCHOR.set(Some(x));
    f();
    ANCHOR.set(None); // nothing opened: the dock's next menu must not come up here
}

/// Where tray icon `k` of `bar_idx()` is on screen (None: the chevron), for the apps that ask where their icon is.
pub(crate) unsafe fn tray_rect(k: Option<usize>) -> Option<RECT> {
    let w = WND.get();
    if w.is_null() || IsWindowVisible(w) == 0 {
        return None;
    }
    let want = k.map_or(Item::Chevron, Item::Tray);
    let s = SLOTS.with_borrow(|s| s.iter().find(|s| s.item == want).copied())?;
    let mut r: RECT = zeroed();
    GetWindowRect(w, &mut r);
    Some(RECT { left: r.left + s.x, right: r.left + s.x + s.w, ..r })
}

/// The middle of the tray's chevron, screen px.
pub(crate) unsafe fn chevron_cx() -> Option<i32> {
    tray_rect(None).map(|r| (r.left + r.right) / 2)
}

/// Where the notifications come down from: the bar's rectangle on screen while it is there.
pub(crate) unsafe fn area() -> Option<[i32; 4]> {
    if !on() {
        return None;
    }
    let [l, t, r, _] = barmon::rect();
    Some([l, t, r, t + if hide::away() { 0 } else { height() }])
}

/// The Win key alone in this look: the search card in the middle of the screen, like Spotlight. The Apps panel keeps its
/// button on the dock. In a fullscreen game it goes back to the desktop too. False: the caller opens or closes that panel (it is open, or no search card is running).
pub(crate) unsafe fn spotlight() -> bool {
    if !on() || fly::is_open(fly::Kind::Start) {
        return false;
    }
    let card = crate::run::launcher_hwnd();
    if card.is_null() {
        return false;
    }
    fly::close();
    if IsWindowVisible(card) == 0 { fullscreen::leave_game(); } // out of a game to the desktop first
    crate::launch::show_launcher(card, crate::launch::LAUNCHER_SEARCH);
    true
}

pub(crate) use look::picture;
pub(crate) use wnd::{remove, sync};
