//! The WinTahoe frame of a tool: no Windows caption but a head of our own with the three buttons, the title and the menus as
//! capsules. The head is inside the client area: `gui::client` and `gui::place` leave it out, so a tool lays its controls out as
//! if it were not there. Notepad and the player paint their own head and only take the buttons (`Head::Own`).
use crate::{draw, gdip, gui::*, theme};
use std::cell::Cell;
use std::ptr::null_mut;
use windows_sys::Win32::{Graphics::Gdi::*, UI::Shell::{DefSubclassProc, SetWindowSubclass}};
use winrust_common::{caption, style::{self, LIGHTS_W, Style, pal}};

const HEAD: i32 = 52;
const FRAME_ID: usize = 7;
const EDGE: i32 = 20; // the buttons from the left edge
/// Where a head's own things may begin, right of the three buttons (logical px).
pub const LEFT: i32 = EDGE + LIGHTS_W + 16;

/// Who paints the head: this module, or the tool, whose head is this many logical px high.
#[derive(Clone, Copy, PartialEq)]
pub enum Head {
    Ours,
    Own(i32),
}

/// Paints a tool's own things into the head painted here, in the place of the title.
type Decor = fn(HWND, HDC, RECT);

thread_local! {
    static HOT: Cell<Option<usize>> = const { Cell::new(None) }; // the menu capsule under the pointer
    static DECOR: Cell<Option<(isize, Decor)>> = const { Cell::new(None) };
}

pub fn decorate(h: HWND, f: Decor) {
    DECOR.set(Some((h as isize, f)));
}

pub fn decor(h: HWND) -> Option<Decor> {
    DECOR.get().filter(|d| d.0 == h as isize).map(|d| d.1)
}

/// Where the free part of the head ends, left of the menus.
pub fn free_end(h: HWND) -> i32 {
    capsules(h).first().map_or(client(h).0 - px(14), |c| c.0.left) - px(12)
}

fn prop(h: HWND, name: &str) -> isize {
    unsafe { GetPropW(h, w(name).as_ptr()) as isize }
}

fn set_prop(h: HWND, name: &str, v: isize) {
    unsafe { SetPropW(h, w(name).as_ptr(), v as HANDLE) };
}

pub fn on() -> bool {
    style::style() == Style::Mac && !style::high_contrast()
}

/// How much of the top of `h` is the head painted here, px: 0 for every other window.
pub fn head(h: HWND) -> i32 {
    prop(h, "wr-head") as i32
}

/// The window takes the frame; call once, right after it was made.
pub fn dress(h: HWND, kind: Head) {
    if !on() {
        return;
    }
    let cap = match kind {
        Head::Ours => HEAD,
        Head::Own(v) => v,
    };
    set_prop(h, "wr-cap", px(cap) as isize);
    if kind == Head::Ours {
        set_prop(h, "wr-head", px(cap) as isize);
    }
    unsafe {
        SetWindowSubclass(h, Some(proc), FRAME_ID, 0);
        SetWindowPos(h, null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
        SendMessageW(h, WM_SIZE, 0, 0);
    }
}

/// The menus of `h`: Windows' menu bar, or the capsules of the head.
pub fn menu_of(h: HWND) -> HMENU {
    match prop(h, "wr-menu") {
        0 => unsafe { GetMenu(h) },
        m => m as HMENU,
    }
}

/// Puts the menus on the window.
pub fn set_menu(h: HWND, bar: HMENU) {
    if on() { set_prop(h, "wr-menu", bar as isize) } else { unsafe { SetMenu(h, bar) }; }
}

fn lights(h: HWND) -> [(u32, RECT); 3] {
    style::light_rects(px(EDGE), prop(h, "wr-cap") as i32 / 2, px(96))
}

/// A head painted by the tool itself has its own things up to `x`: the rest moves the window.
pub fn uses(h: HWND, x: i32) {
    set_prop(h, "wr-used", x as isize);
}

/// The three buttons, for a tool that paints its own head.
pub fn paint_lights(h: HWND, dc: HDC) {
    if prop(h, "wr-cap") > 0 {
        unsafe { style::paint_lights(dc, &lights(h), &caption::lights(h)) };
    }
}

/// The capsules at the right end of the head, in the order of the menus.
fn capsules(h: HWND) -> Vec<(RECT, String)> {
    let bar = menu_of(h);
    if bar.is_null() || head(h) == 0 {
        return vec![];
    }
    let mut r: RECT = unsafe { std::mem::zeroed() };
    unsafe { GetClientRect(h, &mut r) };
    let (top, tall) = ((head(h) - px(32)) / 2, px(32));
    let names: Vec<String> = (0..unsafe { GetMenuItemCount(bar) }.max(0)).map(|i| theme::menu_label(bar, i as u32)).collect();
    let font = draw::Font::new(theme::ui_face(), 10, 400);
    let dc = unsafe { GetDC(h) };
    let mut right = r.right - px(14);
    let mut v: Vec<(RECT, String)> = names.into_iter().rev().map(|n| {
        let left = right - draw::width(dc, &n, &font) - px(44);
        let b = RECT { left, top, right, bottom: top + tall };
        right = left - px(8);
        (b, n)
    }).collect();
    unsafe { ReleaseDC(h, dc) };
    v.reverse();
    v
}

fn capsule_at(h: HWND, p: (i32, i32)) -> Option<usize> {
    if p.1 >= head(h) { None } else { capsules(h).iter().position(|c| draw::inside(&c.0, p)) }
}

fn open_menu(h: HWND, i: usize) {
    let Some((r, _)) = capsules(h).into_iter().nth(i) else { return };
    unsafe {
        let sub = GetSubMenu(menu_of(h), i as i32);
        theme::menu_bg(sub);
        let mut p = POINT { x: r.right, y: r.bottom + px(4) };
        ClientToScreen(h, &mut p);
        TrackPopupMenu(sub, TPM_RIGHTALIGN | TPM_TOPALIGN, p.x, p.y, 0, h, std::ptr::null());
    }
    set_hot(h, None);
}

fn set_hot(h: HWND, hot: Option<usize>) {
    if HOT.replace(hot) != hot {
        let mut r: RECT = unsafe { std::mem::zeroed() };
        unsafe {
            GetClientRect(h, &mut r);
            r.bottom = head(h);
            InvalidateRect(h, &r, 0);
        }
    }
}

fn paint_head(h: HWND, dc: HDC) {
    let mut r: RECT = unsafe { std::mem::zeroed() };
    unsafe { GetClientRect(h, &mut r) };
    r.bottom = head(h);
    let p = pal();
    let one = DT_SINGLELINE | DT_VCENTER;
    draw::buffered(dc, r, |dc, r| {
        draw::fill(dc, &r, p.bg);
        let caps = capsules(h);
        let active = unsafe { GetForegroundWindow() } == h;
        if let Some(f) = decor(h) { f(h, dc, r) } else { draw::text(dc, &text(h), RECT { left: px(LEFT), right: free_end(h), ..r }, if active { p.text } else { p.dim }, &draw::Font::new(theme::ui_face(), 11, 600), DT_LEFT | DT_END_ELLIPSIS | one) };
        let font = draw::Font::new(theme::ui_face(), 10, 400);
        for (i, (b, name)) in caps.iter().enumerate() {
            let back = crate::anim::mix(p.bg, p.text, if HOT.get() == Some(i) { 0.17 } else { 0.10 });
            gdip::round_fill(dc, *b, back, b.bottom - b.top);
            draw::text(dc, name, RECT { left: b.left + px(16), ..*b }, p.text, &font, DT_LEFT | one);
            draw::glyph(dc, "\u{E70D}", RECT { left: b.right - px(26), right: b.right - px(10), ..*b }, p.dim, 6);
        }
        paint_lights(h, dc);
    });
}

// ---- the capsule around a text field ----

/// A text field of one line stands in a capsule that the window paints: the field itself keeps clear of its round ends.
/// The place of the field in `r`, the capsule.
pub fn pill(field: HWND, r: RECT) -> RECT {
    if !is_pill(field) {
        return r;
    }
    let tall = draw::line_height(field).min(r.bottom - r.top);
    let air = (r.bottom - r.top - tall) / 2;
    set_prop(field, "wr-pill", 1 + air as isize);
    RECT { left: r.left + px(14), right: r.right - px(14), top: r.top + air, bottom: r.top + air + tall }
}

/// `field` never gets a capsule.
pub fn plain(field: HWND) {
    set_prop(field, "wr-plain", 1);
}

pub fn is_pill(field: HWND) -> bool {
    let mut name = [0u16; 16];
    unsafe { GetClassNameW(field, name.as_mut_ptr(), 16) };
    from_w(&name).eq_ignore_ascii_case("edit")
        && unsafe { GetWindowLongW(field, GWL_STYLE) } & ES_MULTILINE == 0
        && prop(field, "wr-plain") == 0
        && prop(unsafe { GetParent(field) }, "wr-cap") > 0
}

pub fn pill_colour() -> u32 {
    crate::anim::mix(pal().bg, pal().text, 0.08)
}

/// The capsules around the visible fields of `h`, with their fields.
fn pills(h: HWND) -> Vec<(HWND, RECT)> {
    let mut v = vec![];
    let mut c = unsafe { GetWindow(h, GW_CHILD) };
    while !c.is_null() {
        let air = prop(c, "wr-pill") as i32 - 1;
        if air >= 0 && unsafe { IsWindowVisible(c) } != 0 {
            let mut r: RECT = unsafe { std::mem::zeroed() };
            unsafe {
                GetWindowRect(c, &mut r);
                MapWindowPoints(null_mut(), h, &mut r as *mut RECT as *mut POINT, 2);
            }
            v.push((c, RECT { left: r.left - px(14), right: r.right + px(14), top: r.top - air, bottom: r.bottom + air }));
        }
        c = unsafe { GetWindow(c, GW_HWNDNEXT) };
    }
    v
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _: usize, _: usize) -> LRESULT {
    let here = draw::point(lp);
    match msg {
        WM_NCHITTEST => {
            let def = unsafe { DefSubclassProc(h, msg, wp, lp) };
            if def != HTCLIENT as LRESULT || unsafe { GetWindowLongW(h, GWL_STYLE) } as u32 & WS_CAPTION != WS_CAPTION {
                return def; // the player in full screen has no frame
            }
            let mut p = POINT { x: here.0, y: here.1 };
            unsafe { ScreenToClient(h, &mut p) };
            if let Some(b) = style::light_at(&lights(h), p.x, p.y) {
                return b as LRESULT;
            }
            if p.y >= prop(h, "wr-cap") as i32 {
                return def;
            }
            if p.y < px(5) && unsafe { IsZoomed(h) } == 0 {
                return HTTOP as LRESULT;
            }
            let used = capsule_at(h, (p.x, p.y)).is_some() || prop(h, "wr-used") as i32 > p.x;
            return if used { HTCLIENT } else { HTCAPTION } as LRESULT;
        }
        WM_NCCALCSIZE if unsafe { GetWindowLongW(h, GWL_STYLE) } as u32 & WS_CAPTION != WS_CAPTION => {}
        WM_PAINT => {
            let done = unsafe { DefSubclassProc(h, msg, wp, lp) };
            unsafe {
                let dc = GetDC(h);
                if head(h) > 0 {
                    paint_head(h, dc);
                }
                for (_, r) in pills(h) {
                    gdip::round_fill(dc, r, pill_colour(), r.bottom - r.top);
                }
                ReleaseDC(h, dc);
            }
            return done;
        }
        WM_SETTEXT => {
            let done = unsafe { DefSubclassProc(h, msg, wp, lp) };
            unsafe { InvalidateRect(h, std::ptr::null(), 0) };
            return done;
        }
        WM_MOUSEMOVE if head(h) > 0 => {
            set_hot(h, capsule_at(h, here));
            draw::track_leave(h);
        }
        WM_MOUSELEAVE => set_hot(h, None),
        WM_LBUTTONDOWN => {
            if let Some(i) = capsule_at(h, here) {
                open_menu(h, i);
                return 0;
            }
            if let Some((field, _)) = pills(h).into_iter().find(|p| draw::inside(&p.1, here)) {
                unsafe { SetFocus(field) };
                return 0;
            }
        }
        // Alt or F10 opened Windows' menu bar
        WM_SYSCOMMAND if wp & 0xFFF0 == SC_KEYMENU as usize && lp != b' ' as isize && head(h) > 0 => {
            open_menu(h, 0);
            return 0;
        }
        WM_GETMINMAXINFO => unsafe {
            let done = DefSubclassProc(h, msg, wp, lp);
            let least = &mut (*(lp as *mut MINMAXINFO)).ptMinTrackSize;
            *least = POINT { x: least.x.max(px(420)), y: least.y.max(px(260)) };
            return done;
        },
        _ => {
            if let Some(r) = unsafe { caption::message(h, msg, wp, lp) } {
                return r;
            }
        }
    }
    unsafe { DefSubclassProc(h, msg, wp, lp) }
}

const WM_MOUSELEAVE: u32 = 0x02A3;
