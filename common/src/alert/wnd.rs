//! The window of an alert: modal to its owner, moved by its ground, answered with the mouse or the keyboard.
use super::{Alert, Sign, Button, Layout, layout, split, texts};
use super::paint::{self, Fonts, Look, NONE, wide};
use crate::{glass::screen::{self, Backdrop, ROOM}, shape::Plus};
use std::{mem::zeroed, ptr::{null, null_mut}, sync::atomic::{AtomicU16, Ordering::Relaxed}};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::{DataExchange::*, LibraryLoader::{GetModuleFileNameW, GetModuleHandleW}, Memory::*, Threading::GetCurrentThreadId},
    UI::{Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

static ICON: AtomicU16 = AtomicU16::new(1);

/// The icon alerts of this program show, by the number `icons::apply` takes. 1 unless a program holds several tools.
pub fn set_icon(id: u16) { ICON.store(id, Relaxed); }

struct Pic { dc: HDC, bmp: HBITMAP, bits: *mut u32, w: i32, h: i32 }

impl Pic {
    fn new(w: i32, h: i32) -> Option<Self> {
        unsafe {
            let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..zeroed() }, ..zeroed() };
            let mut bits = null_mut();
            let bmp = CreateDIBSection(null_mut(), &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bmp.is_null() || bits.is_null() { return None; }
            let dc = CreateCompatibleDC(null_mut());
            SelectObject(dc, bmp);
            Some(Self { dc, bmp, bits: bits.cast(), w, h })
        }
    }

    fn px(&mut self) -> &mut [u32] { unsafe { std::slice::from_raw_parts_mut(self.bits, (self.w * self.h) as usize) } }
}

impl Drop for Pic {
    fn drop(&mut self) { unsafe { DeleteDC(self.dc); DeleteObject(self.bmp); } }
}

struct State {
    alert: Alert,
    lo: Layout,
    fonts: Fonts,
    icon: HICON,
    scale: f32,
    ground: Vec<u32>,
    card: Pic,
    whole: Pic,
    look: Look,
    alpha: f32,
    answer: Option<i32>,
    tracking: bool,
}

/// The program's own picture at a size: one of its resources, else that of its window, else the file's first.
unsafe fn icon(owner: HWND, sign: Sign, size: i32) -> HICON {
    unsafe {
        let own = match sign { Sign::App => crate::icons::resource(ICON.load(Relaxed)), Sign::Picture(id) => id, _ => return null_mut() };
        let from = LoadImageW(GetModuleHandleW(null()), own as usize as *const u16, IMAGE_ICON, size, size, 0);
        if !from.is_null() { return from; }
        let mut file = [0u16; 260];
        let mut ic: HICON = null_mut();
        if GetModuleFileNameW(null_mut(), file.as_mut_ptr(), 259) > 0 && PrivateExtractIconsW(file.as_ptr(), 0, size, size, &mut ic, null_mut(), 1, 0) == 1 && !ic.is_null() { return ic; }
        let mut big = 0usize;
        if !owner.is_null() { SendMessageTimeoutW(owner, WM_GETICON, ICON_BIG as usize, 0, SMTO_ABORTIFHUNG, 100, &mut big); }
        if big == 0 { null_mut() } else { CopyIcon(big as HICON) }
    }
}

impl State {
    fn new(alert: Alert, icon: HICON, scale: f32, room: i32) -> Option<Self> {
        let fonts = Fonts::new(scale);
        let lo = unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let lo = layout(&alert, scale, room, |s, k, w| fonts.measure(dc, s, k, w));
            DeleteDC(dc);
            lo
        };
        let m = paint::margin(scale);
        let focus = alert.buttons.iter().position(|b| b.id == alert.default).unwrap_or(0);
        Some(Self {
            card: Pic::new(lo.w, lo.h)?, whole: Pic::new(lo.w + 2 * m, lo.h + 2 * m)?, alert, lo, fonts, icon, scale,
            ground: vec![], look: Look { hot: NONE, down: NONE, focus, ring: false, checked: false }, alpha: 1.0, answer: None, tracking: false,
        })
    }

    fn paint(&mut self) {
        unsafe { GdiFlush() };
        self.card.px().copy_from_slice(&self.ground);
        paint::draw(self.card.dc, &self.alert, &self.lo, &self.fonts, self.icon, self.look, self.scale);
        for (p, &under) in self.card.px().iter_mut().zip(&self.ground) { *p = if under >> 24 == 255 { *p | 0xFF00_0000 } else { under }; }
        let size = (self.lo.w, self.lo.h);
        paint::compose(self.whole.px(), self.card.px(), size, self.scale);
    }

    fn present(&self, h: HWND) {
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (self.alpha * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
        unsafe { UpdateLayeredWindow(h, null_mut(), null(), &SIZE { cx: self.whole.w, cy: self.whole.h }, self.whole.dc, &POINT { x: 0, y: 0 }, 0, &blend, ULW_ALPHA) };
    }

    fn change(&mut self, h: HWND, look: Look) {
        if look != self.look { self.look = look; self.paint(); self.present(h); }
    }

    /// The button at a point of the window; the check box comes after the last.
    fn at(&self, lp: LPARAM) -> usize {
        let m = paint::margin(self.scale);
        let (x, y) = (i32::from(lp as i16) - m, i32::from((lp >> 16) as i16) - m);
        self.lo.buttons.iter().position(|r| r.has(x, y)).or_else(|| (self.alert.check.is_some() && self.lo.check.has(x, y)).then_some(self.alert.buttons.len())).unwrap_or(NONE)
    }

    fn press(&mut self, h: HWND, i: usize) {
        if let Some(b) = self.alert.buttons.get(i) { self.answer = Some(b.id); } else if i != NONE { self.change(h, Look { checked: !self.look.checked, ..self.look }); }
    }

    fn key(&mut self, h: HWND, vk: u16) {
        let count = self.alert.buttons.len() + usize::from(self.alert.check.is_some());
        let step = |by: usize| (self.look.focus + by) % count;
        let shift = unsafe { GetKeyState(VK_SHIFT as i32) } < 0;
        // side by side the first button is at the right: the arrows go where they point
        let row = self.lo.buttons.len() == 2 && self.lo.buttons[0].t == self.lo.buttons[1].t;
        let focus = match vk {
            VK_RETURN => return self.press(h, if self.look.focus < self.alert.buttons.len() { self.look.focus } else { self.alert.buttons.iter().position(|b| b.id == self.alert.default).unwrap_or(0) }),
            VK_SPACE => return self.press(h, self.look.focus),
            VK_ESCAPE => { if let Some(id) = self.alert.cancel { self.answer = Some(id); } return; }
            0x43 if unsafe { GetKeyState(VK_CONTROL as i32) } < 0 => return unsafe { copy(h, &self.text()) },
            VK_TAB if shift => step(count - 1),
            VK_TAB | VK_DOWN => step(1),
            VK_UP => step(count - 1),
            VK_LEFT => step(if row { 1 } else { count - 1 }),
            VK_RIGHT => step(if row { count - 1 } else { 1 }),
            _ => return,
        };
        self.change(h, Look { focus, ring: true, ..self.look });
    }

    /// Another alert in the place of this one: the same window, as tall as the new one needs.
    fn turn(&mut self, h: HWND, alert: Alert, behind: Option<&Backdrop>, room: i32) {
        let Some(mut s) = State::new(alert, self.icon, self.scale, room) else { return };
        (s.alpha, s.tracking, s.look.checked) = (self.alpha, self.tracking, self.look.checked);
        if (s.lo.w, s.lo.h) == (self.lo.w, self.lo.h) {
            s.ground = std::mem::take(&mut self.ground);
            s.look = Look { hot: self.look.hot, down: self.look.down, ..s.look };
        } else {
            let (mut r, m) = (RECT::default(), paint::margin(self.scale));
            unsafe { GetWindowRect(h, &mut r) };
            let (x, y) = (r.left + (self.whole.w - s.whole.w) / 2, r.top);
            s.ground = paint::ground(behind, (x + m, y + m, s.lo.w, s.lo.h), self.scale);
            unsafe { SetWindowPos(h, null_mut(), x, y, s.whole.w, s.whole.h, SWP_NOZORDER | SWP_NOACTIVATE) };
        }
        *self = s;
        self.paint();
        self.present(h);
    }

    fn text(&self) -> String { format!("{}\r\n\r\n{}", self.alert.heading, self.alert.body.replace('\n', "\r\n")).trim().to_string() }
}

/// Ctrl+C takes the text, as in a message box of Windows.
unsafe fn copy(h: HWND, text: &str) {
    let w = wide(text);
    unsafe {
        if OpenClipboard(h) == 0 { return; }
        EmptyClipboard();
        let mem = GlobalAlloc(GMEM_MOVEABLE, w.len() * 2);
        let to = if mem.is_null() { null_mut() } else { GlobalLock(mem) };
        if !to.is_null() {
            std::ptr::copy_nonoverlapping(w.as_ptr(), to.cast(), w.len());
            GlobalUnlock(mem);
            if SetClipboardData(13, mem).is_null() { GlobalFree(mem); } // CF_UNICODETEXT
        }
        CloseClipboard();
    }
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let Some(s) = (GetWindowLongPtrW(h, GWLP_USERDATA) as *mut State).as_mut() else { return DefWindowProcW(h, msg, wp, lp) };
        match msg {
            WM_MOUSEMOVE => {
                if !s.tracking {
                    let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                    s.tracking = TrackMouseEvent(&mut t) != 0;
                }
                let hot = s.at(lp);
                s.change(h, Look { hot, ..s.look });
            }
            WM_MOUSELEAVE => { s.tracking = false; s.change(h, Look { hot: NONE, ..s.look }); }
            WM_LBUTTONDOWN => {
                let i = s.at(lp);
                if i == NONE { // the ground moves the card
                    ReleaseCapture();
                    SendMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
                } else {
                    SetCapture(h);
                    s.change(h, Look { hot: i, down: i, ring: false, ..s.look });
                }
            }
            WM_LBUTTONUP => {
                let (i, down) = (s.at(lp), s.look.down);
                ReleaseCapture();
                s.change(h, Look { down: NONE, ..s.look });
                if i == down { s.press(h, i); }
            }
            WM_KEYDOWN => s.key(h, wp as u16),
            WM_CHAR => {
                let c = char::from_u32(wp as u32).and_then(|c| c.to_lowercase().next());
                if let Some(b) = s.alert.buttons.iter().find(|b| b.key.is_some() && b.key == c) { s.answer = Some(b.id); }
            }
            WM_CLOSE => if let Some(id) = s.alert.cancel { s.answer = Some(id); },
            WM_MOUSEACTIVATE => return MA_ACTIVATE as LRESULT,
            _ => return DefWindowProcW(h, msg, wp, lp),
        }
        0
    }
}

/// Fades the window; at once when animations are off.
unsafe fn fade(h: HWND, s: &mut State, up: bool) {
    let steps = if crate::motion::enabled() { if up { 9 } else { 6 } } else { 1 };
    for i in 1..=steps {
        let k = i as f32 / steps as f32;
        s.alpha = if up { 1.0 - (1.0 - k).powi(2) } else { 1.0 - k };
        s.present(h);
        if i < steps { std::thread::sleep(std::time::Duration::from_millis(11)); }
    }
}

/// The monitor an alert comes up on: that of its owner, else the pointer's. (Work area, scale.)
pub(crate) unsafe fn screen_of(owner: HWND) -> (RECT, f32) {
    unsafe {
        let mut p = POINT::default();
        GetCursorPos(&mut p);
        let mon = if owner.is_null() { MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST) } else { MonitorFromWindow(owner, MONITOR_DEFAULTTONEAREST) };
        let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..zeroed() };
        GetMonitorInfoW(mon, &mut mi);
        let (mut dx, mut dy) = (96, 96);
        GetDpiForMonitor(mon, MDT_EFFECTIVE_DPI, &mut dx, &mut dy);
        (mi.rcWork, dx.max(96) as f32 / 96.0)
    }
}

/// Shows an alert over `owner` and waits. (The id of the answer, whether the box was checked); None when it could not
/// be shown.
pub fn show(owner: HWND, alert: &Alert) -> Option<(i32, bool)> { up(owner, alert, false, None) }

/// The same for one that changes: `tick` is asked ten times a second, the first time when the window is up, and may give
/// another alert to show in its place. It gets the window.
pub fn show_live(owner: HWND, alert: &Alert, tick: &mut dyn FnMut(HWND) -> Option<Alert>) -> Option<(i32, bool)> { up(owner, alert, false, Some(tick)) }

type Tick<'a> = Option<&'a mut dyn FnMut(HWND) -> Option<Alert>>;

fn up(owner: HWND, alert: &Alert, top: bool, tick: Tick) -> Option<(i32, bool)> {
    unsafe {
        let ctx = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let plus = Plus::start();
        let r = run(owner, alert, top, tick);
        drop(plus);
        SetThreadDpiAwarenessContext(ctx);
        r
    }
}

unsafe fn run(owner: HWND, alert: &Alert, top: bool, mut tick: Tick) -> Option<(i32, bool)> {
    unsafe {
        let owner = if !owner.is_null() && IsWindow(owner) != 0 { GetAncestor(owner, GA_ROOT) } else { null_mut() };
        // a window of another thread cannot own it: the two would share one input queue
        let mine = !owner.is_null() && GetWindowThreadProcessId(owner, null_mut()) == GetCurrentThreadId();
        let (work, scale) = screen_of(owner);
        let pic = icon(owner, alert.sign, (56.0 * scale).round() as i32);
        let high = ((work.bottom - work.top) as f32 * 0.86) as i32;
        let mut s = State::new(alert.clone(), pic, scale, high)?;
        let (w, h, m) = (s.lo.w, s.lo.h, paint::margin(scale));
        // over the middle of its window, a little high, as on a Mac; in the middle of the screen without one
        let mut over = work;
        if !owner.is_null() && IsWindowVisible(owner) != 0 && IsIconic(owner) == 0 { GetWindowRect(owner, &mut over); }
        let x = (over.left + (over.right - over.left - w) / 2).clamp(work.left, (work.right - w).max(work.left));
        let y = (over.top + (over.bottom - over.top - h) * 2 / 5).clamp(work.top, (work.bottom - h).max(work.top));
        // one that changes may grow: more of the screen is kept for it
        let room = ((ROOM + if tick.is_some() { 260 } else { 0 }) as f32 * scale).round() as i32;
        let behind = screen::on().then(|| Backdrop::take(x - room, y - room, w + 2 * room, h + 2 * room)).flatten();
        s.ground = paint::ground(behind.as_ref(), (x, y, w, h), scale);

        let (inst, class) = (GetModuleHandleW(null()), wide("WinTahoeAlert"));
        let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), hCursor: LoadCursorW(null_mut(), IDC_ARROW), ..zeroed() };
        RegisterClassW(&wc); // fails when it is there already
        let ex = WS_EX_LAYERED | if top || !mine { WS_EX_TOPMOST } else { 0 };
        // its name is what a screen reader says
        let hwnd = CreateWindowExW(ex, class.as_ptr(), wide(&s.text()).as_ptr(), WS_POPUP, x - m, y - m, w + 2 * m, h + 2 * m, if mine { owner } else { null_mut() }, null_mut(), inst, null());
        if hwnd.is_null() { if !pic.is_null() { DestroyIcon(pic); } return None; }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (&raw mut s) as isize);
        let disabled = mine && EnableWindow(owner, 0) == 0;
        s.paint();
        s.alpha = 0.0;
        s.present(hwnd);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        SetFocus(hwnd);
        fade(hwnd, &mut s, true);
        let state = &raw mut s; // the window procedure writes to it while messages are handed out
        let mut msg: MSG = zeroed();
        let mut quit = None;
        if tick.is_some() { SetTimer(hwnd, 1, 100, None); }
        let mut first = true;
        while (*state).answer.is_none() && IsWindow(hwnd) != 0 {
            if (first || (msg.hwnd == hwnd && msg.message == WM_TIMER)) && let Some(next) = tick.as_mut().and_then(|t| t(hwnd)) { (*state).turn(hwnd, next, behind.as_ref(), high); }
            first = false;
            if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 { quit = Some(msg.wParam); break; }
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        if disabled { EnableWindow(owner, 1); } // before the window goes, or another program comes to the front
        if IsWindow(hwnd) != 0 { fade(hwnd, &mut *state, false); }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        DestroyWindow(hwnd);
        if mine { SetActiveWindow(owner); }
        if !pic.is_null() { DestroyIcon(pic); }
        if let Some(code) = quit { PostQuitMessage(code as i32); }
        Some(((*state).answer.or((*state).alert.cancel).unwrap_or((*state).alert.default), (*state).look.checked))
    }
}

/// `MessageBoxW` as an alert: the same arguments and the same answers.
///
/// # Safety
/// `text` and `title` are null or end with a 0.
pub unsafe fn message_box(owner: HWND, text: *const u16, title: *const u16, flags: u32) -> i32 {
    let read = |p: *const u16| if p.is_null() { String::new() } else {
        unsafe { String::from_utf16_lossy(std::slice::from_raw_parts(p, (0..).take_while(|&i| *p.add(i) != 0).count())) }
    };
    let Some(alert) = of_flags(&read(text), &read(title), flags) else { return unsafe { MessageBoxW(owner, text, title, flags) } };
    if flags & MB_ICONMASK != 0 { unsafe { windows_sys::Win32::System::Diagnostics::Debug::MessageBeep(flags & MB_ICONMASK) }; }
    match up(owner, &alert, flags & (MB_TOPMOST | MB_SYSTEMMODAL) != 0, None) {
        Some((id, _)) => id,
        None => unsafe { MessageBoxW(owner, text, title, flags) }, // no room for a picture: rather Windows' than none
    }
}

/// None for the kinds nobody uses here.
fn of_flags(text: &str, title: &str, flags: u32) -> Option<Alert> {
    let b = |id: i32| Button::new(id, match id { IDYES => texts::yes(), IDNO => texts::no(), IDCANCEL => texts::cancel(), IDRETRY => texts::retry(), _ => "OK" });
    let (ids, cancel): (&[i32], _) = match flags & 0xF {
        MB_OK => (&[IDOK], Some(IDOK)),
        MB_OKCANCEL => (&[IDOK, IDCANCEL], Some(IDCANCEL)),
        MB_YESNO => (&[IDYES, IDNO], None),
        MB_YESNOCANCEL => (&[IDYES, IDNO, IDCANCEL], Some(IDCANCEL)),
        MB_RETRYCANCEL => (&[IDRETRY, IDCANCEL], Some(IDCANCEL)),
        _ => return None,
    };
    let mut buttons: Vec<Button> = ids.iter().map(|&id| b(id)).collect();
    let default = ids[((flags & 0xF00) >> 8).min(ids.len() as u32 - 1) as usize];
    let kind = flags & MB_ICONMASK;
    // a warning whose first answer is not the one Enter gives: that answer does the harm
    if kind == MB_ICONWARNING && default != ids[0] && ids[0] != IDRETRY { buttons[0].danger = true; }
    let (heading, body) = split(text, title);
    let sign = match kind { MB_ICONWARNING => Sign::Caution, MB_ICONERROR => Sign::Stop, MB_ICONQUESTION => Sign::Question, MB_ICONINFORMATION => Sign::Info, _ if ids.len() > 1 => Sign::Question, _ => Sign::Info };
    Some(Alert { default, cancel, sign, ..Alert::new(heading, body, buttons) })
}

/// An alert as a picture, for a look at it without showing it: (pixels, premultiplied 0xAARRGGBB; width; height).
pub fn picture(alert: &Alert, scale: f32) -> Option<(Vec<u32>, i32, i32)> {
    unsafe {
        let plus = Plus::start();
        let pic = icon(null_mut(), alert.sign, (56.0 * scale).round() as i32);
        let out = State::new(alert.clone(), pic, scale, 1000).map(|mut s| {
            s.ground = paint::ground(None, (0, 0, s.lo.w, s.lo.h), scale);
            s.paint();
            let (w, h) = (s.whole.w, s.whole.h);
            (s.whole.px().to_vec(), w, h)
        });
        if !pic.is_null() { DestroyIcon(pic); }
        drop(plus);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answers_are_those_of_the_message_box() {
        let a = of_flags("Close it?", "Notepad", MB_YESNOCANCEL | MB_ICONQUESTION).unwrap();
        assert_eq!((a.buttons.iter().map(|b| b.id).collect::<Vec<_>>(), a.default, a.cancel), (vec![IDYES, IDNO, IDCANCEL], IDYES, Some(IDCANCEL)));
        let a = of_flags("Done", "x", MB_OK).unwrap();
        assert_eq!((a.default, a.cancel, a.sign), (IDOK, Some(IDOK), Sign::Info));
        assert!(of_flags("", "", MB_ABORTRETRYIGNORE).is_none());
    }

    #[test]
    fn each_kind_of_message_has_its_sign() {
        for (flags, sign) in [(MB_ICONERROR, Sign::Stop), (MB_ICONWARNING, Sign::Caution), (MB_ICONINFORMATION, Sign::Info), (MB_YESNO | MB_ICONQUESTION, Sign::Question), (MB_YESNO, Sign::Question), (MB_OK, Sign::Info)] {
            let a = of_flags("Text", "x", flags).unwrap();
            assert_eq!(a.sign, sign);
            let (px, w, _) = picture(&a, 1.0).unwrap();
            let y = paint::margin(1.0) + 22 + 28; // the middle of the sign: none of them is empty
            assert_ne!(px[(y * w + w / 2) as usize], px[(y * w + w / 2 - 60) as usize], "{sign:?}");
        }
    }

    #[test]
    fn a_warning_that_defaults_to_no_marks_the_harmful_answer() {
        let a = of_flags("Erase the disk?", "Disks", MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2 | MB_TOPMOST).unwrap();
        assert_eq!((a.default, a.cancel, a.buttons[0].danger, a.buttons[1].danger, a.sign), (IDNO, None, true, false, Sign::Caution));
    }

    #[test]
    fn it_is_drawn_solid_inside_and_clear_outside() {
        let a = of_flags("Erase the disk?\n\nNothing on it can be brought back.", "Disks", MB_YESNO | MB_ICONWARNING).unwrap();
        let (px, w, h) = picture(&a, 1.0).unwrap();
        assert_eq!((px.len() as i32, px[0] >> 24), (w * h, 0));
        assert_eq!(px[(h / 2 * w + w / 2) as usize] >> 24, 255);
    }
}
