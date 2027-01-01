//! The window. Its procedure only writes down what happened (`Event`); the loop of `show` acts on it afterwards (`acts`),
//! when nothing is borrowed any more.
use super::paint::{self, Fonts, Hit, Icons, Lay, has, wide};
use super::places::{self, Place};
use super::{Answer, Ask, Item, Mode, Sort, acts::{act, go, key}, filters, passes, read, sort, texts};
use crate::{alert, shape::Plus, style::{mac_light, pal}};
use std::{cell::{Cell, RefCell}, collections::VecDeque, io, mem::zeroed, path::{Path, PathBuf}, ptr::{null, null_mut}, sync::{Arc, Mutex}};
use windows_sys::Win32::{
    Foundation::*, Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*}, System::{Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize}, LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
    UI::{Controls::{EM_SETSEL, WM_MOUSELEAVE}, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub(super) const SEARCH: i32 = 1;
pub(super) const NAME: i32 = 2;
pub(super) const RENAME: i32 = 3;
pub(super) const LOADED: u32 = WM_APP + 1;
pub(super) const REMEMBER: &str = r"HKCU\Software\WinRust\Panels"; // the last folder of each program

pub(super) enum Event { Click(i32, i32, bool), Move(i32, i32), Up, Leave, Wheel(i32), Char(char), Changed(i32), Loaded, Close }

type Inbox = Arc<Mutex<Option<(u32, io::Result<Vec<Item>>)>>>;

pub(super) struct View {
    pub mode: Mode,
    pub filters: Vec<(String, Vec<String>)>,
    pub filter: usize,
    pub folder: PathBuf,
    pub back: Vec<PathBuf>,
    pub items: Vec<Item>,
    pub shown: Vec<usize>,
    pub sort: Sort,
    pub down: bool,
    pub sel: Option<usize>,
    pub top: i32,
    pub hover: Hit,
    pub drag: Option<i32>, // the scroll handle is held this far below its top
    pub places: Vec<Place>,
    pub own: usize, // so many of the places are the person's, the rest are drives
    pub query: String,
    pub focus: i32, // the field with the keyboard, 0: the list
    pub loading: bool,
    pub error: Option<String>,
    pub fonts: Fonts,
    pub s: f32,
    pub typed: String, // the name to save under
    title: String,
    pub round: u32, // which reading of a folder is the present one
    pub after: Option<(String, bool)>, // what to select once it is read, and whether to rename it
    pub renaming: Option<String>,
    pub answer: Option<Answer>,
    pub ahead: (String, u32), // letters typed in the list, and when
}

impl View {
    pub fn heading(&self) -> String { places::title(&self.folder, &self.places) }

    pub fn picked(&self) -> Option<&Item> { self.shown.get(self.sel?).map(|&i| &self.items[i]) }

    pub fn can_accept(&self) -> bool {
        match self.mode { Mode::Open => self.picked().is_some(), Mode::Save => !self.typed.trim().is_empty(), Mode::Folder => self.error.is_none() }
    }

    pub fn masks(&self) -> &[String] { self.filters.get(self.filter).map_or(&[], |f| &f.1) }

    /// The list again, after another search, filter or order; the same item stays selected.
    pub fn refill(&mut self) {
        let kept = self.picked().map(|i| i.name.clone());
        sort(&mut self.items, self.sort, self.down);
        let words = self.query.to_lowercase();
        let masks = if self.mode == Mode::Folder { &[][..] } else { self.masks() };
        self.shown = (0..self.items.len()).filter(|&i| { let x = &self.items[i]; x.lower.contains(&words) && (x.dir || passes(&x.lower, masks)) }).collect();
        self.sel = kept.and_then(|n| self.shown.iter().position(|&i| self.items[i].name == n));
    }
}

pub(super) struct Shared { pub view: RefCell<View>, events: RefCell<VecDeque<Event>>, icons: RefCell<Icons>, ground: Cell<HBRUSH>, pub inbox: Inbox }

unsafe fn shared<'a>(h: HWND) -> Option<&'a Shared> { unsafe { (GetWindowLongPtrW(h, GWLP_USERDATA) as *const Shared).as_ref() } }

pub(super) fn size(h: HWND) -> (i32, i32) {
    let mut r = RECT::default();
    unsafe { GetClientRect(h, &mut r) };
    (r.right, r.bottom)
}

pub(super) fn redraw(h: HWND) { unsafe { InvalidateRect(h, null(), 0) }; }

/// Puts the fields to type in where the layout has them.
unsafe fn arrange(h: HWND, v: &View) {
    let (w, hh) = size(h);
    let lay = Lay::new(v, w, hh);
    let p = |n: i32| (n as f32 * v.s).round() as i32;
    let high = p(18);
    unsafe {
        for (id, r, left) in [(SEARCH, lay.search, p(30)), (NAME, lay.name, p(9))] {
            let e = GetDlgItem(h, id);
            if !e.is_null() { SetWindowPos(e, null_mut(), r.left + left, r.top + (r.bottom - r.top - high) / 2, (r.right - r.left - left - p(10)).max(0), high, SWP_NOZORDER | SWP_NOACTIVATE); }
        }
    }
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let Some(sh) = shared(h) else { return DefWindowProcW(h, msg, wp, lp) };
        let push = |e: Event| sh.events.borrow_mut().push_back(e);
        let (x, y) = (i32::from(lp as i16), i32::from((lp >> 16) as i16));
        match msg {
            WM_NCCALCSIZE if wp != 0 => return 0, // no frame of Windows: the shadow and the round corners stay
            WM_NCACTIVATE => return 1,
            WM_NCHITTEST => {
                let mut p = POINT { x, y };
                ScreenToClient(h, &mut p);
                let (w, hh) = size(h);
                let e = 6;
                let side = |v: i32, max: i32| if v < e { 0 } else if v >= max - e { 2 } else { 1 };
                let edge = [[HTTOPLEFT, HTTOP, HTTOPRIGHT], [HTLEFT, 0, HTRIGHT], [HTBOTTOMLEFT, HTBOTTOM, HTBOTTOMRIGHT]][side(p.y, hh)][side(p.x, w)];
                if edge != 0 { return edge as LRESULT; }
                let on = sh.view.try_borrow().is_ok_and(|v| {
                    let lay = Lay::new(&v, w, hh);
                    let free = matches!(lay.hit(&v, p.x, p.y), Hit::Head) && !has(&lay.search, p.x, p.y);
                    free || (has(&lay.side, p.x, p.y) && lay.hit(&v, p.x, p.y) == Hit::None)
                });
                return if on { HTCAPTION } else { HTCLIENT } as LRESULT;
            }
            WM_GETMINMAXINFO => {
                let s = sh.view.try_borrow().map_or(1.0, |v| v.s);
                (*(lp as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: (560.0 * s) as i32, y: (360.0 * s) as i32 };
            }
            WM_SIZE => { if let Ok(v) = sh.view.try_borrow() { arrange(h, &v); } redraw(h); }
            WM_ERASEBKGND => return 1,
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = zeroed();
                let dc = BeginPaint(h, &mut ps);
                let (w, hh) = size(h);
                if let Ok(v) = sh.view.try_borrow() { picture(dc, &v, &mut sh.icons.borrow_mut(), w, hh); }
                EndPaint(h, &ps);
            }
            WM_CTLCOLOREDIT => {
                SetTextColor(wp as HDC, pal().text);
                SetBkColor(wp as HDC, paint::field());
                return sh.ground.get() as LRESULT;
            }
            WM_COMMAND if lp != 0 => match (wp >> 16) as u32 {
                EN_CHANGE => push(Event::Changed((wp & 0xFFFF) as i32)),
                EN_SETFOCUS | EN_KILLFOCUS => redraw(h),
                _ => {}
            },
            WM_SETFOCUS | WM_KILLFOCUS => redraw(h),
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => { SetCapture(h); push(Event::Click(x, y, msg == WM_LBUTTONDBLCLK)); }
            WM_LBUTTONUP => { ReleaseCapture(); push(Event::Up); }
            WM_XBUTTONUP if wp >> 16 == 1 => push(Event::Char('\u{8}')),
            WM_MOUSEMOVE => {
                TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 });
                push(Event::Move(x, y));
            }
            WM_MOUSELEAVE => push(Event::Leave),
            WM_MOUSEWHEEL => push(Event::Wheel(i32::from((wp >> 16) as i16))),
            WM_CHAR => if let Some(c) = char::from_u32(wp as u32) { push(Event::Char(c)); },
            LOADED => push(Event::Loaded),
            WM_CLOSE => push(Event::Close),
            _ => return DefWindowProcW(h, msg, wp, lp),
        }
        PostMessageW(h, WM_NULL, 0, 0); // the loop looks at the events, also when this was sent to us
        0
    }
}

/// Draws the window through a picture of its own, so that nothing flickers.
unsafe fn picture(dc: HDC, v: &View, icons: &mut Icons, w: i32, h: i32) {
    unsafe {
        let mem = CreateCompatibleDC(dc);
        let bmp = CreateCompatibleBitmap(dc, w.max(1), h.max(1));
        let old = SelectObject(mem, bmp);
        paint::draw(mem, v, icons, &Lay::new(v, w, h), w, h);
        BitBlt(dc, 0, 0, w, h, mem, 0, 0, SRCCOPY);
        SelectObject(mem, old);
        DeleteObject(bmp);
        DeleteDC(mem);
    }
}

pub(super) fn typed(h: HWND, id: i32) -> String {
    unsafe {
        let e = GetDlgItem(h, id);
        let mut b = vec![0u16; GetWindowTextLengthW(e) as usize + 1];
        let n = GetWindowTextW(e, b.as_mut_ptr(), b.len() as i32) as usize;
        String::from_utf16_lossy(&b[..n])
    }
}

pub(super) fn write(h: HWND, id: i32, s: &str) { unsafe { SetWindowTextW(GetDlgItem(h, id), wide(s).as_ptr()) }; }

pub(super) fn program() -> String { std::env::current_exe().ok().and_then(|p| Some(p.file_stem()?.to_string_lossy().to_lowercase())).unwrap_or_default() }

pub(super) unsafe fn field(h: HWND, id: i32, font: HFONT) -> HWND {
    unsafe {
        let e = CreateWindowExW(0, wide("EDIT").as_ptr(), null(), WS_CHILD | ES_AUTOHSCROLL as u32 | if id == RENAME { 0 } else { WS_VISIBLE }, 0, 0, 10, 10, h, id as usize as HMENU, GetModuleHandleW(null()), null());
        SendMessageW(e, WM_SETFONT, font as usize, 0);
        e
    }
}

pub(super) fn run(owner: HWND, a: &Ask) -> Answer {
    unsafe {
        let ctx = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let com = CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) >= 0;
        let plus = Plus::start();
        let r = show(owner, a);
        drop(plus);
        if com { CoUninitialize(); }
        SetThreadDpiAwarenessContext(ctx);
        r
    }
}

/// The view before anything is read, and the folder to begin in.
fn view(a: &Ask, s: f32) -> (View, PathBuf) {
    let (mut own, drives) = places::all();
    let count = own.len();
    own.extend(drives);
    let name = Path::new(a.name);
    let start = name.is_absolute().then(|| name.parent()).flatten().or(a.folder).map(PathBuf::from)
        .or_else(|| crate::reg::get_text(REMEMBER, &program()).map(PathBuf::from))
        .filter(|p| p.is_dir()).unwrap_or_else(places::documents);
    let v = View {
        mode: a.mode, filters: filters(a.filter), filter: 0, folder: PathBuf::new(), back: vec![], items: vec![], shown: vec![], sort: Sort::Name, down: false, sel: None, top: 0,
        hover: Hit::None, drag: None, places: own, own: count, query: String::new(), focus: 0, loading: true, error: None, fonts: Fonts::new(s), s,
        typed: name.file_name().unwrap_or_default().to_string_lossy().into_owned(), title: if a.title.is_empty() { texts::title(a.mode).into() } else { a.title.into() },
        round: 0, after: None, renaming: None, answer: None, ahead: Default::default(),
    };
    (v, start)
}

unsafe fn show(owner: HWND, a: &Ask) -> Answer {
    unsafe {
        let owner = if !owner.is_null() && IsWindow(owner) != 0 { GetAncestor(owner, GA_ROOT) } else { null_mut() };
        let mine = !owner.is_null() && GetWindowThreadProcessId(owner, null_mut()) == GetCurrentThreadId();
        let (work, s) = alert::screen_of(owner);
        let (v, start) = view(a, s);
        let (title, name, font) = (v.title.clone(), v.typed.clone(), v.fonts.text);
        let sh = Shared { view: RefCell::new(v), events: RefCell::default(), icons: RefCell::default(), ground: Cell::new(CreateSolidBrush(paint::field())), inbox: Inbox::default() };
        let (inst, class) = (GetModuleHandleW(null()), wide("WinTahoeFiles"));
        RegisterClassW(&WNDCLASSW { style: CS_DBLCLKS, lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), hCursor: LoadCursorW(null_mut(), IDC_ARROW), ..zeroed() });
        let (w, h) = (((840.0 * s) as i32).min(work.right - work.left), ((520.0 * s) as i32).min(work.bottom - work.top));
        let mut over = work;
        if !owner.is_null() && IsWindowVisible(owner) != 0 && IsIconic(owner) == 0 { GetWindowRect(owner, &mut over); }
        let x = (over.left + (over.right - over.left - w) / 2).clamp(work.left, work.right - w);
        let y = (over.top + (over.bottom - over.top - h) / 2).clamp(work.top, work.bottom - h);
        let hwnd = CreateWindowExW(if mine { 0 } else { WS_EX_TOPMOST }, class.as_ptr(), wide(&title).as_ptr(), WS_POPUP | WS_CAPTION | WS_THICKFRAME | WS_CLIPCHILDREN, x, y, w, h, if mine { owner } else { null_mut() }, null_mut(), inst, null());
        if hwnd.is_null() { DeleteObject(sh.ground.get()); return Answer::NotShown; }
        for (what, value) in [(20u32, i32::from(!mac_light())), (33, 2)] { DwmSetWindowAttribute(hwnd, what, (&raw const value).cast(), 4); }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (&raw const sh) as isize);
        field(hwnd, SEARCH, font);
        if a.mode == Mode::Save { field(hwnd, NAME, font); }
        SetWindowPos(hwnd, null_mut(), x, y, w, h, SWP_NOZORDER | SWP_FRAMECHANGED);
        arrange(hwnd, &sh.view.borrow());
        write(hwnd, NAME, &name);
        go(hwnd, &sh, start, false);
        let disabled = mine && EnableWindow(owner, 0) == 0;
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        if a.mode == Mode::Save {
            let e = GetDlgItem(hwnd, NAME);
            SetFocus(e);
            SendMessageW(e, EM_SETSEL, 0, name.rfind('.').map_or(-1, |i| name[..i].encode_utf16().count() as isize)); // the extension stays
        } else { SetFocus(hwnd); }
        let mut msg: MSG = zeroed();
        let mut quit = None;
        while sh.view.borrow().answer.is_none() {
            if GetMessageW(&mut msg, null_mut(), 0, 0) <= 0 { quit = Some(msg.wParam); break; }
            let ours = msg.hwnd == hwnd || IsChild(hwnd, msg.hwnd) != 0;
            let on = GetFocus();
            let focus = if on == hwnd || on.is_null() { 0 } else { GetDlgCtrlID(on) };
            sh.view.borrow_mut().focus = focus;
            if !(ours && matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN) && key(hwnd, &sh, msg.wParam as u16, focus)) {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            loop {
                let next = sh.events.borrow_mut().pop_front(); // not in the condition: the borrow would last through the act
                let Some(e) = next else { break };
                act(hwnd, &sh, e);
            }
        }
        if disabled { EnableWindow(owner, 1); }
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
        DestroyWindow(hwnd);
        DeleteObject(sh.ground.get());
        if mine { SetActiveWindow(owner); }
        if let Some(code) = quit { PostQuitMessage(code as i32); }
        sh.view.into_inner().answer.unwrap_or(Answer::Cancelled)
    }
}

/// The window as a picture, for a look at it without showing it: (pixels 0x00RRGGBB, width, height).
pub fn preview(a: &Ask, s: f32) -> (Vec<u32>, i32, i32) {
    unsafe {
        let _plus = Plus::start();
        let (mut v, start) = view(a, s);
        v.items = read(&start).unwrap_or_default();
        (v.folder, v.loading) = (start, false);
        v.refill();
        v.sel = (!v.shown.is_empty()).then_some(0);
        let (w, h) = ((840.0 * s) as i32, (520.0 * s) as i32);
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..zeroed() }, ..zeroed() };
        let mut bits = null_mut();
        let dc = CreateCompatibleDC(null_mut());
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let old = SelectObject(dc, bmp);
        paint::draw(dc, &v, &mut Icons::default(), &Lay::new(&v, w, h), w, h);
        GdiFlush();
        let px = std::slice::from_raw_parts(bits.cast::<u32>(), (w * h) as usize).to_vec();
        SelectObject(dc, old);
        DeleteObject(bmp);
        DeleteDC(dc);
        (px, w, h)
    }
}
