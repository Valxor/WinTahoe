//! The ground of the popup menus in the macOS style: the bar's own panel glass over the screen as it was before the menu
//! opened. The menus stay Windows' own windows, so every row puts its part of the picture under itself.
#![allow(unsafe_op_in_unsafe_fn)]
use super::{chrome, draw::popups, sc};
use std::cell::{Cell, RefCell};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};
use winrust_common::glass::screen::{Backdrop, Place, on};
use winrust_common::style::{Curve, coverage, style};

const MN_GETHMENU: u32 = 0x01E1; // the menu a popup window shows

struct Pane {
    at: Place,
    px: Vec<u32>, // 0xFFRRGGBB, top row first
}

thread_local! {
    static BEHIND: RefCell<Option<Backdrop>> = const { RefCell::new(None) };
    static PANES: RefCell<Vec<Pane>> = const { RefCell::new(Vec::new()) }; // the open menu and its submenus
    static EARLY: Cell<(usize, Option<Place>)> = const { Cell::new((0, None)) }; // a submenu drawn before it was placed, and where it was taken to be
    // the menu whose row was lit last, and where that row is on the screen: a submenu opens beside it. Asking Windows for the
    // place of a row (`GetMenuItemRect`) while it opens one leaves the submenu white
    static LIT: Cell<(HMENU, RECT)> = const { Cell::new((std::ptr::null_mut(), RECT { left: 0, top: 0, right: 0, bottom: 0 })) };
    static FOREIGN: Cell<bool> = const { Cell::new(false) }; // a program's own rows are in the menu: they paint a plain ground
}

/// Copies the monitor under `pt`. Call it right before the menu opens.
pub(super) unsafe fn begin(pt: POINT) {
    end();
    if !on() { return; }
    let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..std::mem::zeroed() };
    if GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mut mi) == 0 { return; }
    let r = mi.rcMonitor;
    BEHIND.set(Backdrop::take(r.left, r.top, r.right - r.left, r.bottom - r.top));
}

/// The menu is closed: the pictures go.
pub(super) fn end() {
    BEHIND.set(None);
    PANES.take();
    FOREIGN.set(false);
}

/// A row that is not ours is in the menu: glass around its plain ground would look torn, so the whole menu stays plain.
pub(super) fn foreign() { FOREIGN.set(true); }

pub(super) fn active() -> bool { !FOREIGN.get() && BEHIND.with_borrow(Option::is_some) }

/// Glass menus open at once, as on a Mac: for its fade Windows has a menu drawn before it is at its place, and the glass
/// would show another part of the screen.
pub(super) fn still() -> u32 { if active() { TPM_NOANIMATION } else { 0 } }

/// The corner radius of the bar's menus.
fn radius() -> i32 { sc(12) }

/// The diameter the popup window is cut with: a little outside the glass, whose own soft corner is in the picture.
pub(super) fn cut_diameter() -> i32 { radius() * 11 / 10 }

/// Where the visible part of popup window `hwnd` is.
unsafe fn place(hwnd: HWND) -> Place {
    let mut r = RECT::default();
    GetWindowRect(hwnd, &mut r);
    let i = chrome::frame_inset();
    Place { x: r.left + i, y: r.top + i, w: r.right - r.left - 2 * i, h: r.bottom - r.top - 2 * i, radius: radius() }
}

/// Where a submenu `w` x `h` (its window) opens beside its row: right of the menu that has it, or left when there is no room.
fn beside(row: RECT, w: i32, h: i32, screen: RECT) -> (i32, i32) {
    let frame = unsafe { GetSystemMetrics(SM_CXFIXEDFRAME) };
    let x = if row.right - frame + w <= screen.right { row.right - frame } else { row.left + frame - w };
    (x.max(screen.left), (row.top - frame).min(screen.bottom - h).max(screen.top))
}

/// The place that popup `hwnd` of `menu` will have. For its fade Windows has a submenu drawn before it is put there.
unsafe fn foreseen(hwnd: HWND, menu: HMENU) -> Option<Place> {
    let (parent, row) = LIT.get();
    if parent.is_null() || !(0..GetMenuItemCount(parent)).any(|i| GetSubMenu(parent, i) == menu) { return None; }
    let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..std::mem::zeroed() };
    if GetMonitorInfoW(MonitorFromRect(&row, MONITOR_DEFAULTTONEAREST), &mut mi) == 0 { return None; }
    let now = place(hwnd);
    let i = chrome::frame_inset();
    let (x, y) = beside(row, now.w + 2 * i, now.h + 2 * i, mi.rcMonitor);
    Some(Place { x: x + i, y: y + i, ..now })
}

/// The submenu is up: when it is not where it was taken to be, its glass is drawn again.
unsafe extern "system" fn placed(_: HWND, _: u32, id: usize, _: u32) {
    let (hwnd, at) = EARLY.get();
    if hwnd != 0 && IsWindow(hwnd as HWND) != 0 && IsWindowVisible(hwnd as HWND) == 0 { return; } // the next tick
    KillTimer(std::ptr::null_mut(), id);
    EARLY.set((0, None));
    if hwnd != 0 && at != Some(place(hwnd as HWND)) { InvalidateRect(hwnd as HWND, std::ptr::null(), 0); }
}

/// Mixes `ink` (0x00RRGGBB) into the round box `r` of a picture `w` px wide.
pub(crate) fn lit(px: &mut [u32], w: i32, r: RECT, rad: i32, ink: u32, strength: f32) {
    let curve = Curve::new((r.right - r.left) as f32, (r.bottom - r.top) as f32, rad as f32);
    let h = px.len() as i32 / w.max(1);
    for y in r.top.max(0)..r.bottom.min(h) {
        for x in r.left.max(0)..r.right.min(w) {
            let a = strength * coverage(curve.distance((x - r.left) as f32 + 0.5, (y - r.top) as f32 + 0.5));
            let p = &mut px[(y * w + x) as usize];
            let k = |s: u32| { let c = (*p >> s & 255) as f32; (c + ((ink >> s & 255) as f32 - c) * a).round() as u32 };
            *p = 0xFF00_0000 | k(16) << 16 | k(8) << 8 | k(0);
        }
    }
}

/// What a row shows of its own on the glass.
pub(super) enum Mark { None, Lit { box_: RECT, radius: i32 }, Line(RECT) }

/// Puts the glass under row `r` of `menu` (client px of its popup). False: there is none, the caller paints a plain ground.
pub(super) unsafe fn under(dc: HDC, menu: HMENU, r: RECT, mark: Mark) -> bool {
    if !active() { return false; }
    let Some(hwnd) = popups().find(|&h| SendMessageW(h, MN_GETHMENU, 0, 0) == menu as isize) else { return false };
    let real = place(hwnd);
    let mut at = real;
    if IsWindowVisible(hwnd) == 0 {
        at = foreseen(hwnd, menu).unwrap_or(real);
        if EARLY.get().0 != hwnd as usize { SetTimer(std::ptr::null_mut(), 0, 15, Some(placed)); }
        EARLY.set((hwnd as usize, Some(at)));
    }
    let mut origin = POINT::default();
    ClientToScreen(hwnd, &mut origin);
    if matches!(mark, Mark::Lit { .. }) && at == real {
        LIT.set((menu, RECT { left: origin.x + r.left, top: origin.y + r.top, right: origin.x + r.right, bottom: origin.y + r.bottom }));
    }
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    if w <= 0 || h <= 0 { return true; }
    PANES.with_borrow_mut(|panes| {
        if !panes.iter().any(|p| p.at == at) {
            let px = BEHIND.with_borrow(|b| b.as_ref().map(|b| b.pane(at, super::popup_dpi() as f32 / 96.0, false))).unwrap_or_default();
            if px.is_empty() { return false; }
            if panes.len() >= 8 { panes.remove(0); }
            panes.push(Pane { at, px });
        }
        let Some(p) = panes.iter().find(|p| p.at == at) else { return false };
        let (dx, dy) = (origin.x + r.left - real.x, origin.y + r.top - real.y);
        let mut row = Vec::with_capacity((w * h) as usize);
        for y in 0..h {
            let from = ((dy + y).clamp(0, at.h - 1) * at.w) as usize;
            row.extend((0..w).map(|x| p.px[from + (dx + x).clamp(0, at.w - 1) as usize]));
        }
        let (ink, light) = if style().light() { (0x0014_1822, true) } else { (0x00FF_FFFF, false) };
        let here = |b: RECT| RECT { left: b.left - r.left, top: b.top - r.top, right: b.right - r.left, bottom: b.bottom - r.top };
        match mark {
            Mark::None => {}
            Mark::Lit { box_, radius } => lit(&mut row, w, here(box_), radius, ink, if light { 0.11 } else { 0.17 }),
            Mark::Line(b) => lit(&mut row, w, here(b), 0, ink, if light { 0.12 } else { 0.16 }),
        }
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB, ..std::mem::zeroed() };
        SetDIBitsToDevice(dc, r.left, r.top, w as u32, h as u32, 0, 0, 0, h as u32, row.as_ptr().cast(), &bi, DIB_RGB_COLORS) != 0
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lit_row_is_brighter_inside_its_round_box_only() {
        let mut px = vec![0xFF20_2020u32; 60 * 20];
        lit(&mut px, 60, RECT { left: 4, top: 1, right: 56, bottom: 19 }, 6, 0x00FF_FFFF, 0.2);
        assert_eq!((px[0], px[60 + 4]), (0xFF20_2020, 0xFF20_2020));
        assert!(px[10 * 60 + 30] & 255 > 0x40);
    }

    #[test]
    fn a_submenu_opens_right_of_its_row_or_left_without_room() {
        let screen = RECT { left: 0, top: 0, right: 1000, bottom: 800 };
        let f = unsafe { GetSystemMetrics(SM_CXFIXEDFRAME) };
        assert_eq!(beside(RECT { left: 100, top: 300, right: 400, bottom: 330 }, 200, 250, screen), (400 - f, 300 - f));
        assert_eq!(beside(RECT { left: 600, top: 700, right: 900, bottom: 730 }, 200, 250, screen), (400 + f, 550));
    }

    #[test]
    fn a_menu_with_rows_of_another_program_stays_plain() {
        BEHIND.set(Some(Backdrop::of(4, 4, vec![0; 16])));
        assert!(active());
        foreign();
        assert!(!active());
        end();
        assert!(!active());
    }
}
