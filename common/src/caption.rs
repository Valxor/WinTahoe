//! The caption of a window that draws its own title bar: the client area reaches the top edge, and the buttons drawn there are
//! answered as Windows' own (snap layouts, the system menu, dragging and double clicks keep working).
use std::cell::Cell;
use std::ptr::null;
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    Graphics::Gdi::InvalidateRect,
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

const WM_NCMOUSELEAVE: u32 = 0x02A2;

thread_local! {
    /// (the caption button under the pointer, the one held down) as HT* codes, 0: none.
    static BTN: Cell<(u32, u32)> = const { Cell::new((0, 0)) };
}

/// (the caption button under the pointer, the one held down) as HT* codes, 0: none.
pub fn state() -> (u32, u32) {
    BTN.get()
}

/// How the traffic lights of `hwnd` look now.
pub fn lights(hwnd: HWND) -> crate::style::Lights {
    let (hot, held) = BTN.get();
    crate::style::Lights { hot: hot != 0, held, active: unsafe { GetForegroundWindow() } == hwnd, light: crate::style::style().light() }
}

fn is_button(h: usize) -> bool {
    matches!(h as u32, HTMINBUTTON | HTMAXBUTTON | HTCLOSE)
}

/// WM_NCCALCSIZE: the client area keeps Windows' side and bottom borders (they resize) and takes the caption's place.
unsafe fn calc_size(hwnd: HWND, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if wp == 0 {
            return DefWindowProcW(hwnd, WM_NCCALCSIZE, wp, lp);
        }
        let r = &mut (*(lp as *mut NCCALCSIZE_PARAMS)).rgrc[0];
        let top = r.top;
        let res = DefWindowProcW(hwnd, WM_NCCALCSIZE, wp, lp);
        // a maximized window hangs over the screen's edges by its border, measured at the window's DPI
        let dpi = match GetDpiForWindow(hwnd) {
            0 => 96,
            d => d,
        };
        r.top = top + if IsZoomed(hwnd) != 0 {
            GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
        } else {
            0
        };
        res
    }
}

/// The messages of the frame except WM_NCHITTEST; None leaves the message to the window procedure.
///
/// # Safety
/// The arguments must be those of a window procedure of a window of this thread.
pub unsafe fn message(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    let set = |v: (u32, u32)| {
        if BTN.replace(v) != v {
            unsafe { InvalidateRect(hwnd, null(), 0) };
        }
    };
    unsafe {
        match msg {
            WM_NCCALCSIZE => Some(calc_size(hwnd, wp, lp)),
            WM_NCMOUSEMOVE => {
                set((if is_button(wp) { wp as u32 } else { 0 }, BTN.get().1));
                let mut te = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE | TME_NONCLIENT, hwndTrack: hwnd, dwHoverTime: 0 };
                TrackMouseEvent(&mut te);
                is_button(wp).then_some(0)
            }
            WM_NCMOUSELEAVE => {
                set((0, 0));
                None
            }
            // the buttons of an inactive window are grey
            WM_NCACTIVATE => {
                InvalidateRect(hwnd, null(), 0);
                None
            }
            // Windows' own handling would draw its old buttons over the page
            WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK if is_button(wp) => {
                set((wp as u32, wp as u32));
                Some(0)
            }
            WM_NCLBUTTONUP if is_button(wp) => {
                let held = BTN.get().1;
                set((wp as u32, 0));
                if held == wp as u32 {
                    let cmd = match held {
                        HTMINBUTTON => SC_MINIMIZE,
                        HTMAXBUTTON if IsZoomed(hwnd) != 0 => SC_RESTORE,
                        HTMAXBUTTON => SC_MAXIMIZE,
                        _ => SC_CLOSE,
                    };
                    PostMessageW(hwnd, WM_SYSCOMMAND, cmd as usize, 0);
                }
                Some(0)
            }
            _ => None,
        }
    }
}
