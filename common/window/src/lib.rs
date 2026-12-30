//! The WinTahoe window for the programs that paint themselves with GDI: no Windows caption but a head of their own with the
//! three buttons, anti-aliased round shapes, text and icons. Other styles keep Windows' frame: `on()` says which it is.
mod ink;

pub use ink::Ink;
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::{HDC, InvalidateRect, ScreenToClient},
    UI::WindowsAndMessaging::*,
};
use winrust_common::{caption, style::{self, LIGHTS_W, Style}};

/// The height of a head and where its own things may begin, right of the three buttons (logical px).
pub const HEAD: i32 = 52;
pub const EDGE: i32 = 20;
pub const LEFT: i32 = EDGE + LIGHTS_W + 16;

/// The windows have the macOS look (not with a contrast theme: its colours and frame are Windows').
pub fn on() -> bool {
    style::style() == Style::Mac && !style::high_contrast()
}

pub fn inside(r: &RECT, (x, y): (i32, i32)) -> bool {
    x >= r.left && x < r.right && y >= r.top && y < r.bottom
}

/// The point of a mouse message.
pub fn point(lp: LPARAM) -> (i32, i32) {
    ((lp & 0xFFFF) as i16 as i32, (lp >> 16) as i16 as i32)
}

fn framed(h: HWND) -> bool {
    on() && unsafe { GetWindowLongW(h, GWL_STYLE) } as u32 & WS_CAPTION == WS_CAPTION // full screen has no frame
}

fn rects(dpi: i32) -> [(u32, RECT); 3] {
    style::light_rects(EDGE * dpi / 96, HEAD * dpi / 96 / 2, dpi)
}

/// Paints the three buttons; nothing where Windows draws the caption.
pub fn lights(h: HWND, dc: HDC, dpi: i32) {
    if framed(h) {
        unsafe { style::paint_lights(dc, &rects(dpi), &caption::lights(h)) };
    }
}

/// Call right after the window was made: it loses the caption at once.
pub fn dress(h: HWND) {
    if on() {
        unsafe { SetWindowPos(h, std::ptr::null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED) };
    }
}

/// The frame's messages, before the window sees them. `used`: whether the head has something of its own at a client point; the
/// rest of it moves the window.
///
/// # Safety
/// The arguments must be those of a window procedure of a window of this thread.
pub unsafe fn message(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM, dpi: i32, used: impl Fn((i32, i32)) -> bool) -> Option<LRESULT> {
    if !framed(h) {
        return None;
    }
    unsafe {
        match msg {
            WM_NCHITTEST => {
                let def = DefWindowProcW(h, msg, wp, lp);
                if def != HTCLIENT as LRESULT {
                    return Some(def);
                }
                let (x, y) = point(lp);
                let mut p = POINT { x, y };
                ScreenToClient(h, &mut p);
                Some(if let Some(b) = style::light_at(&rects(dpi), p.x, p.y) {
                    b
                } else if p.y >= HEAD * dpi / 96 {
                    HTCLIENT
                } else if p.y < 5 * dpi / 96 && IsZoomed(h) == 0 {
                    HTTOP
                } else if used((p.x, p.y)) {
                    HTCLIENT
                } else {
                    HTCAPTION
                } as LRESULT)
            }
            WM_ACTIVATE => {
                InvalidateRect(h, std::ptr::null(), 0);
                None
            }
            _ => caption::message(h, msg, wp, lp),
        }
    }
}
