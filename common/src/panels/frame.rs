//! The window the smaller panels have in common: without a frame of Windows, round, modal to its owner. A panel only
//! draws itself and says what a click or a key does; nothing is borrowed while it is asked.
use crate::{alert, shape::Plus, style::{mac_light, mix, on_accent, pal, rgb}};
use std::{cell::RefCell, collections::VecDeque, mem::zeroed, ptr::{null, null_mut}};
use windows_sys::Win32::{
    Foundation::*, Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*}, System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub(super) fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

pub(super) fn has(r: &RECT, x: i32, y: i32) -> bool { x >= r.left && x < r.right && y >= r.top && y < r.bottom }

/// The ground of the fields to type in.
pub(super) fn field() -> u32 { if mac_light() { rgb(255, 255, 255) } else { mix(pal().bg, pal().text, 0.10) } }

pub(super) unsafe fn text(dc: HDC, s: &str, font: HFONT, mut r: RECT, ink: u32, flags: u32) {
    unsafe {
        let old = SelectObject(dc, font);
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, ink);
        DrawTextW(dc, wide(s).as_ptr(), -1, &mut r, flags | DT_SINGLELINE | DT_VCENTER | DT_NOPREFIX | DT_END_ELLIPSIS);
        SelectObject(dc, old);
    }
}

pub(super) unsafe fn fill(dc: HDC, r: RECT, color: u32) { unsafe { let b = CreateSolidBrush(color); FillRect(dc, &r, b); DeleteObject(b); } }

/// A capsule with a word on it; `main` is the blue one.
pub(super) unsafe fn button(dc: HDC, r: RECT, label: &str, font: HFONT, main: bool, hot: bool) {
    let c = pal();
    let radius = (r.bottom - r.top) as f32 / 2.0;
    let (ground, ink) = if main { (c.accent, on_accent()) } else { (mix(c.bg, c.text, if mac_light() { 0.07 } else { 0.11 }), c.text) };
    unsafe {
        crate::shape::round(dc, r, radius, ground, 255, 0.0);
        if hot { crate::shape::round(dc, r, radius, if main { rgb(255, 255, 255) } else { c.text }, 22, 0.0); }
        text(dc, label, font, r, ink, DT_CENTER);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mouse { Down, Twice, Move, Up, Leave, Wheel(i32) }

pub(super) trait Panel {
    /// The window is there: its fields can be made.
    fn start(&self, _: HWND) {}
    fn draw(&self, dc: HDC, w: i32, h: i32);
    fn mouse(&self, h: HWND, what: Mouse, x: i32, y: i32);
    /// What a key does; false: it goes to the field that has the keyboard. Return and Escape come here too.
    fn key(&self, h: HWND, vk: u16, in_field: bool) -> bool;
    fn typed(&self, _: HWND, _: char) {}
    /// The person changed the text of a field.
    fn changed(&self, _: HWND) {}
    /// Whether the window is moved by this place.
    fn grip(&self, x: i32, y: i32) -> bool;
    /// The answer: taken or not.
    fn done(&self) -> Option<bool>;
}

enum Event { Mouse(Mouse, i32, i32), Char(char), Changed, Close }

struct Shared<'a> { panel: &'a dyn Panel, events: RefCell<VecDeque<Event>>, ground: HBRUSH }

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let Some(sh) = (GetWindowLongPtrW(h, GWLP_USERDATA) as *const Shared).as_ref() else { return DefWindowProcW(h, msg, wp, lp) };
        let push = |e: Event| sh.events.borrow_mut().push_back(e);
        let (x, y) = (i32::from(lp as i16), i32::from((lp >> 16) as i16));
        match msg {
            WM_NCCALCSIZE if wp != 0 => return 0,
            WM_NCACTIVATE | WM_ERASEBKGND => return 1,
            WM_NCHITTEST => {
                let mut p = POINT { x, y };
                ScreenToClient(h, &mut p);
                return if sh.panel.grip(p.x, p.y) { HTCAPTION } else { HTCLIENT } as LRESULT;
            }
            WM_PAINT => {
                let (mut ps, mut r): (PAINTSTRUCT, RECT) = (zeroed(), RECT::default());
                let dc = BeginPaint(h, &mut ps);
                GetClientRect(h, &mut r);
                let mem = CreateCompatibleDC(dc);
                let bmp = CreateCompatibleBitmap(dc, r.right.max(1), r.bottom.max(1));
                let old = SelectObject(mem, bmp);
                sh.panel.draw(mem, r.right, r.bottom);
                BitBlt(dc, 0, 0, r.right, r.bottom, mem, 0, 0, SRCCOPY);
                SelectObject(mem, old);
                DeleteObject(bmp);
                DeleteDC(mem);
                EndPaint(h, &ps);
            }
            WM_CTLCOLOREDIT => {
                SetTextColor(wp as HDC, pal().text);
                SetBkColor(wp as HDC, field());
                return sh.ground as LRESULT;
            }
            WM_COMMAND if lp != 0 && (wp >> 16) as u32 == EN_CHANGE => push(Event::Changed),
            WM_LBUTTONDOWN => { SetCapture(h); push(Event::Mouse(Mouse::Down, x, y)); }
            WM_LBUTTONDBLCLK => { SetCapture(h); push(Event::Mouse(Mouse::Twice, x, y)); }
            WM_LBUTTONUP => { ReleaseCapture(); push(Event::Mouse(Mouse::Up, x, y)); }
            WM_MOUSEMOVE => {
                TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 });
                push(Event::Mouse(Mouse::Move, x, y));
            }
            windows_sys::Win32::UI::Controls::WM_MOUSELEAVE => push(Event::Mouse(Mouse::Leave, -1, -1)),
            WM_MOUSEWHEEL => push(Event::Mouse(Mouse::Wheel(i32::from((wp >> 16) as i16)), 0, 0)),
            WM_CHAR => if let Some(c) = char::from_u32(wp as u32) { push(Event::Char(c)); },
            WM_CLOSE => push(Event::Close),
            _ => return DefWindowProcW(h, msg, wp, lp),
        }
        PostMessageW(h, WM_NULL, 0, 0);
        0
    }
}

/// A field of one line with the look of the panel.
pub(super) unsafe fn edit(h: HWND, font: HFONT, r: RECT, value: &str) -> HWND {
    unsafe {
        let e = CreateWindowExW(0, wide("EDIT").as_ptr(), wide(value).as_ptr(), WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32, r.left, r.top, r.right - r.left, r.bottom - r.top, h, 1 as HMENU, GetModuleHandleW(null()), null());
        SendMessageW(e, WM_SETFONT, font as usize, 0);
        e
    }
}

pub(super) unsafe fn value(e: HWND) -> String {
    let mut b = [0u16; 256];
    let n = unsafe { GetWindowTextW(e, b.as_mut_ptr(), 256) } as usize;
    String::from_utf16_lossy(&b[..n])
}

/// Shows the panel `make` gives for the scale of the screen, `size` logical px large, and waits. None: not shown.
pub(super) fn modal<P: Panel>(owner: HWND, title: &str, size: (i32, i32), make: impl FnOnce(f32) -> P) -> Option<(bool, P)> {
    unsafe {
        let ctx = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let plus = Plus::start();
        let r = show(owner, title, size, make);
        drop(plus);
        SetThreadDpiAwarenessContext(ctx);
        r
    }
}

unsafe fn show<P: Panel>(owner: HWND, title: &str, size: (i32, i32), make: impl FnOnce(f32) -> P) -> Option<(bool, P)> {
    unsafe {
        let owner = if !owner.is_null() && IsWindow(owner) != 0 { GetAncestor(owner, GA_ROOT) } else { null_mut() };
        let mine = !owner.is_null() && GetWindowThreadProcessId(owner, null_mut()) == GetCurrentThreadId();
        let (work, s) = alert::screen_of(owner);
        let panel = make(s);
        let (w, h) = ((size.0 as f32 * s) as i32, (size.1 as f32 * s) as i32);
        let mut over = work;
        if !owner.is_null() && IsWindowVisible(owner) != 0 && IsIconic(owner) == 0 { GetWindowRect(owner, &mut over); }
        let x = (over.left + (over.right - over.left - w) / 2).clamp(work.left, (work.right - w).max(work.left));
        let y = (over.top + (over.bottom - over.top - h) / 2).clamp(work.top, (work.bottom - h).max(work.top));
        let (inst, class) = (GetModuleHandleW(null()), wide("WinTahoePanel"));
        RegisterClassW(&WNDCLASSW { style: CS_DBLCLKS, lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), hCursor: LoadCursorW(null_mut(), IDC_ARROW), ..zeroed() });
        let hwnd = CreateWindowExW(if mine { 0 } else { WS_EX_TOPMOST }, class.as_ptr(), wide(title).as_ptr(), WS_POPUP | WS_CAPTION | WS_CLIPCHILDREN, x, y, w, h, if mine { owner } else { null_mut() }, null_mut(), inst, null());
        if hwnd.is_null() { return None; }
        for (what, v) in [(20u32, i32::from(!mac_light())), (33, 2)] { DwmSetWindowAttribute(hwnd, what, (&raw const v).cast(), 4); }
        let ground = CreateSolidBrush(field());
        let mut quit = None;
        {
            let sh = Shared { panel: &panel, events: RefCell::default(), ground };
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, (&raw const sh) as isize);
            SetWindowPos(hwnd, null_mut(), x, y, w, h, SWP_NOZORDER | SWP_FRAMECHANGED);
            panel.start(hwnd);
            sh.events.borrow_mut().clear(); // the texts the fields began with are no change
            let disabled = mine && EnableWindow(owner, 0) == 0;
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
            SetFocus(hwnd);
            let mut msg: MSG = zeroed();
            while panel.done().is_none() {
                if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 { quit = Some(msg.wParam); break; }
                let child = IsChild(hwnd, msg.hwnd) != 0;
                if !(msg.message == WM_KEYDOWN && (child || msg.hwnd == hwnd) && panel.key(hwnd, msg.wParam as u16, child)) {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                loop {
                    let next = sh.events.borrow_mut().pop_front();
                    match next {
                        None => break,
                        Some(Event::Mouse(m, x, y)) => panel.mouse(hwnd, m, x, y),
                        Some(Event::Char(c)) => panel.typed(hwnd, c),
                        Some(Event::Changed) => panel.changed(hwnd),
                        Some(Event::Close) => { panel.key(hwnd, VK_ESCAPE, false); }
                    }
                }
            }
            if disabled { EnableWindow(owner, 1); }
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        }
        DestroyWindow(hwnd);
        DeleteObject(ground);
        if mine { SetActiveWindow(owner); }
        if let Some(code) = quit { PostQuitMessage(code as i32); }
        Some((panel.done().unwrap_or(false), panel))
    }
}

/// A panel as a picture: (pixels 0x00RRGGBB, width, height).
pub(super) fn preview<P: Panel>(size: (i32, i32), s: f32, make: impl FnOnce(f32) -> P) -> (Vec<u32>, i32, i32) {
    unsafe {
        let _plus = Plus::start();
        let panel = make(s);
        let (w, h) = ((size.0 as f32 * s) as i32, (size.1 as f32 * s) as i32);
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..zeroed() }, ..zeroed() };
        let mut bits = null_mut();
        let dc = CreateCompatibleDC(null_mut());
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let old = SelectObject(dc, bmp);
        panel.draw(dc, w, h);
        GdiFlush();
        let px = std::slice::from_raw_parts(bits.cast::<u32>(), (w * h) as usize).to_vec();
        SelectObject(dc, old);
        DeleteObject(bmp);
        DeleteDC(dc);
        (px, w, h)
    }
}
