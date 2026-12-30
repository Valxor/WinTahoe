//! The window as the Finder of macOS Tahoe: no caption, the traffic lights over a sidebar that takes the whole
//! height and reaches the window's edges, the tabs and the toolbar beside it. Only in the macOS style; every other style keeps Windows' own frame.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use winrust_common::{backbuf::BackBuffer, caption, style::{LIGHTS_W, Style, light_at, light_rects, paint_lights, style}};

const HEAD: i32 = 46; // the strip of the traffic lights over the sidebar

/// The Finder look is on: the macOS style, in a folder window.
pub(crate) fn on() -> bool {
    !cfg!(test) && !desk() && style() == Style::Mac
}

/// The program's small windows draw their own heading instead of Windows' caption, on the desktop too.
pub(crate) fn own_head() -> bool {
    !cfg!(test) && style() == Style::Mac && !winrust_common::style::high_contrast()
}

/// Where the tabs and the toolbar begin: at the sidebar's right edge (client px of the window).
pub(crate) fn chrome_left() -> i32 {
    if on() { NAV_LAST_NW.get().max(0) } else { 0 }
}

/// The height of the strip over the sidebar.
pub(crate) fn head() -> i32 { sc(HEAD) }

/// What the tabs leave free for the traffic lights when the sidebar is hidden.
pub(crate) fn tab_inset() -> i32 {
    if on() && NAV_LAST_NW.get() <= 0 { sc(20 + LIGHTS_W + 6) } else { 0 }
}

/// The ground of the tabs and the toolbar: the same as the files' in the Finder.
pub(crate) fn ground() -> u32 { if on() { listbg() } else { pal().bg } }

fn lights() -> [(u32, RECT); 3] { light_rects(sc(22), sc(26), sc(96)) }

/// The sidebar's ground and the line at its right; on the other sides its outline is the window's own, rounded by Windows.
pub(crate) unsafe fn paint_pane(dc: HDC, cr: &RECT) {
    fill_rect_solid(dc, cr, pal().bg);
    fill_rect_solid(dc, &rc(cr.right - 1, cr.top, cr.right, cr.bottom), mix(pal().bg, pal().text, 0.10));
}

/// The strip over the sidebar with the traffic lights; the window paints it itself.
pub(crate) unsafe fn paint_head(h: HWND, wdc: HDC) {
    let nw = chrome_left();
    if nw <= 0 { return; }
    thread_local!(static FRAME: BackBuffer = const { BackBuffer::new() });
    let dc = FRAME.with(|f| f.get(wdc, nw, head()));
    if dc.is_null() { return; }
    paint_pane(dc, &rc(0, 0, nw, head()));
    paint_lights(dc, &lights(), &caption::lights(h));
    BitBlt(wdc, 0, 0, nw, head(), dc, 0, 0, SRCCOPY);
}

/// The traffic lights over the tabs, when there is no sidebar to hold them.
pub(crate) unsafe fn paint_on_chrome(chrome: HWND, dc: HDC) {
    if tab_inset() > 0 { paint_lights(dc, &lights(), &caption::lights(GetParent(chrome))); }
}

/// A rounded ground behind a group of toolbar buttons that stand side by side.
pub(crate) unsafe fn capsule(dc: HDC, group: &[RECT]) {
    let shown = || group.iter().filter(|r| r.right > r.left);
    let (Some(l), Some(r), Some(any)) = (shown().map(|r| r.left).min(), shown().map(|r| r.right).max(), shown().next()) else { return };
    let q = rc(l, any.top, r, any.bottom);
    fill(dc, q, mix(capsule_color(), pal().text, 0.08), q.bottom - q.top);
    fill(dc, rc(q.left + 1, q.top + 1, q.right - 1, q.bottom - 1), capsule_color(), q.bottom - q.top - 2);
}

/// The colour of the toolbar's buttons at rest.
pub(crate) fn capsule_color() -> u32 {
    if !on() { pal().bg } else if style().light() { mix(listbg(), pal().text, 0.03) } else { mix(listbg(), pal().text, 0.09) }
}

/// The corner diameter of the toolbar's buttons.
pub(crate) fn button_round() -> i32 { sc(if on() { 36 } else { 8 }) }

/// What the client point (x, y) of the window is for Windows.
fn hit_at(x: i32, y: i32, zoomed: bool) -> u32 {
    if let Some(h) = light_at(&lights(), x, y) { return h; }
    if !zoomed && y < sc(5) { HTTOP } else { HTCAPTION }
}

/// The frame's messages of a folder window; None leaves the message to the window procedure.
pub(crate) unsafe fn message(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    if !on() { return None; }
    if m == WM_NCHITTEST {
        let def = DefWindowProcW(h, m, wp, lp);
        if def != HTCLIENT as LRESULT { return Some(def); }
        let mut pt = POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 };
        ScreenToClient(h, &mut pt);
        let mut cr = RECT::default();
        GetClientRect(h, &mut cr);
        let top = if pt.x < chrome_left() { head() } else { chrome_height(cr.right) };
        return Some(if pt.y < top { hit_at(pt.x, pt.y, IsZoomed(h) != 0) as LRESULT } else { def });
    }
    let before = caption::state();
    let r = caption::message(h, m, wp, lp);
    if tab_inset() > 0 && (m == WM_NCACTIVATE || caption::state() != before) {
        InvalidateRect(ST.with(|c| c.try_borrow().map_or(ptr::null_mut(), |s| s.tab)), ptr::null(), 0);
    }
    r
}

/// Whether the point (x, y) of the tabs and the toolbar belongs to the window's caption: nothing to click is there.
pub(crate) fn is_caption(l: &Layout, x: i32, y: i32) -> bool {
    on() && (y < sc(5) || (hit(l, x, y) == NONE && !inside(&l.pill, x, y)))
}

/// The style was switched, or the window is new: Windows asks again how much of it is the frame.
pub(crate) unsafe fn frame_changed(h: HWND) {
    SetWindowPos(h, ptr::null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
    let mut cr = RECT::default();
    GetClientRect(h, &mut cr);
    if cr.right > 0 { layout_children(cr.right, cr.bottom); }
}
