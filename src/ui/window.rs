//! The frame of the installer: no Windows caption, the three buttons of WinTahoe over the picture, corners rounded by Windows.
use super::*;
use winrust_common::{caption, style::{LIGHTS_W, light_at, light_rects, paint_lights}};

#[link(name = "dwmapi")]
unsafe extern "system" {
    fn DwmExtendFrameIntoClientArea(h: HWND, margins: *const [i32; 4]) -> i32; // windows-sys keeps MARGINS behind another feature
}

/// Where the menu bar's own things begin, right of the buttons.
pub(crate) const AFTER_LIGHTS: f32 = 20.0 + LIGHTS_W as f32 + 14.0;

/// Where a window of the picture's size stands in the middle of the screen: left, top, width, height.
pub(crate) fn middle() -> [i32; 4] {
    unsafe {
        let s = scale();
        let (w, h) = ((WIN_W * s) as i32, (WIN_H * s) as i32);
        let mut wa: RECT = zeroed();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut wa as *mut _ as *mut _, 0);
        [wa.left + (wa.right - wa.left - w) / 2, wa.top + ((wa.bottom - wa.top - h) / 2).max(0), w, h]
    }
}

/// The frame is asked for again without its caption; the shadow and the round corners stay.
pub(crate) unsafe fn dress(hwnd: HWND) {
    DwmSetWindowAttribute(hwnd, 20, &1i32 as *const i32 as *const _, 4); // dark
    DwmSetWindowAttribute(hwnd, 33, &2i32 as *const i32 as *const _, 4); // round corners (Windows 11; ignored on 10)
    DwmExtendFrameIntoClientArea(hwnd, &[0, 0, 1, 0]);
    SetWindowPos(hwnd, null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED);
}

fn lights() -> [(u32, RECT); 3] {
    let s = scale();
    light_rects((20.0 * s) as i32, (if greeting() { 22.0 } else { MENU_B / 2.0 } * s) as i32, (96.0 * s) as i32)
}

pub(crate) unsafe fn paint_buttons(ui: &Ui, hwnd: HWND) {
    let mut r = lights();
    // the picture has one size: the green button is off, as on a Mac window that cannot grow
    let (q, s) = (std::mem::take(&mut r[2].1), ui.s);
    paint_lights(ui.dc, &r, &winrust_common::style::Lights { light: true, ..caption::lights(hwnd) });
    ui.shape([q.left as f32 / s, q.top as f32 / s, q.right as f32 / s, q.bottom as f32 / s], 8.0, argb(rgb(206, 206, 208), 255));
}

/// The messages of the frame; None leaves the message to the window procedure.
pub(crate) unsafe fn message(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    match msg {
        WM_NCCALCSIZE if wp != 0 => Some(0), // the picture takes the whole window
        WM_NCHITTEST => {
            let mut pt = POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 };
            ScreenToClient(hwnd, &mut pt);
            if let Some(h) = light_at(&lights(), pt.x, pt.y).filter(|&h| h != HTMAXBUTTON) {
                return Some(h as LRESULT);
            }
            let modal = SETTINGS.get().is_some() || DIALOG.with_borrow(|d| d.is_some());
            let free = !modal && (greeting() || pt.y < (MENU_B * scale()) as i32);
            let at = ((pt.y as isize) << 16) | (pt.x as isize & 0xFFFF);
            Some(if free && hit(hwnd, at).is_none() { HTCAPTION } else { HTCLIENT } as LRESULT)
        }
        _ => caption::message(hwnd, msg, wp, lp),
    }
}
