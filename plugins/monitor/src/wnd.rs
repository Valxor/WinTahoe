//! The window: its frame without a caption, its messages, its loop.
use crate::{APP, App, Lights, data, gfx::*, icons, jobs, model::Col, ui::{self, Page}};
use std::{collections::HashSet, ptr::{null, null_mut}, sync::{Arc, atomic::{AtomicIsize, Ordering::SeqCst}, mpsc}};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::GetModuleHandleW,
    UI::{Controls::WM_MOUSELEAVE, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

const WM_SAMPLE: u32 = WM_APP + 1;
const WM_NEWS: u32 = WM_APP + 2; // an icon was read
const WM_SAY: u32 = WM_APP + 3;
const WM_JOBS: u32 = WM_APP + 4;
const MIN: (i32, i32) = (860, 600);

static WINDOW: AtomicIsize = AtomicIsize::new(0);

pub(crate) fn window() -> isize {
    WINDOW.load(SeqCst)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn title() -> &'static str {
    t!("Монитор", "Monitor", fr: "Moniteur", ja: "モニター", pt: "Monitor", zh: "监视器", cs: "Monitor", es: "Monitor", de: "Monitor", tr: "Monitör", tw: "監視器", ko: "모니터", uk: "Монітор", ar: "المراقب", pl: "Monitor")
}

fn with<T>(f: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

fn repaint(h: HWND) {
    unsafe { InvalidateRect(h, null(), 0) };
}

/// Shows a message box, after what is being done now.
pub(crate) fn say(text: String) {
    let t = Box::into_raw(Box::new(text));
    unsafe { PostMessageW(window() as HWND, WM_SAY, 0, t as LPARAM) };
}

/// A thread of `jobs` found something out.
pub(crate) fn news() {
    unsafe { PostMessageW(window() as HWND, WM_JOBS, 0, 0) };
}

unsafe fn scale(h: HWND) -> f32 {
    unsafe { GetDpiForWindow(h) }.max(96) as f32 / 96.0
}

unsafe fn point(h: HWND, lp: LPARAM) -> (f32, f32) {
    let k = unsafe { scale(h) };
    (f32::from(lp as i16) / k, f32::from((lp >> 16) as i16) / k)
}

unsafe fn paint(h: HWND) {
    unsafe {
        let mut c: RECT = std::mem::zeroed();
        GetClientRect(h, &mut c);
        let (w, ht, k) = (c.right.max(1) as u32, c.bottom.max(1) as u32, scale(h));
        let l = winrust_common::caption::lights(h);
        let again = with(|a| {
            a.lights = Lights { active: l.active, hot: l.hot, held: l.held };
            let (lw, lh) = (w as f32 / k, ht as f32 / k);
            a.scroll = a.scroll.clamp(0.0, ui::max_scroll(a, lh));
            if a.gfx.begin(h as isize, w, ht, 96.0 * k, ui::ink().ground) {
                ui::paint(a, lw, lh);
                !a.gfx.end()
            } else {
                false
            }
        });
        ValidateRect(h, null());
        if again == Some(true) { repaint(h) }
    }
}

/// The lights, the edge at the top, the empty top as the caption, the rest.
unsafe fn hit(h: HWND, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        let def = DefWindowProcW(h, WM_NCHITTEST, wp, lp);
        if def != HTCLIENT as LRESULT { return def; }
        let mut pt = POINT { x: i32::from(lp as i16), y: i32::from((lp >> 16) as i16) };
        ScreenToClient(h, &mut pt);
        let dpi = GetDpiForWindow(h) as i32;
        let lights = winrust_common::style::light_rects(ui::LIGHTS.0 * dpi / 96, ui::LIGHTS.1 * dpi / 96, dpi);
        if let Some(b) = winrust_common::style::light_at(&lights, pt.x, pt.y) { return b as LRESULT; }
        let p = (pt.x as f32 * 96.0 / dpi as f32, pt.y as f32 * 96.0 / dpi as f32);
        if p.1 < 6.0 && IsZoomed(h) == 0 { return HTTOP as LRESULT; }
        let free = p.1 < ui::HEAD - 10.0 && with(|a| a.at(p).is_none()).unwrap_or(false);
        (if free { HTCAPTION } else { HTCLIENT }) as LRESULT
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        if m == WM_NCHITTEST { return hit(h, wp, lp); }
        if let Some(r) = winrust_common::caption::message(h, m, wp, lp) { return r; }
        if m >= 0xC000 && m == winrust_common::style::msg() {
            winrust_common::style::reload();
            repaint(h);
            return 0;
        }
        if m >= 0xC000 && m == crate::launch::show_message() {
            if IsIconic(h) != 0 { ShowWindow(h, SW_RESTORE); }
            if let Some(p) = crate::launch::wanted() { with(|a| a.act(ui::Act::Go(p))); }
            winrust_common::fg::force(h);
            repaint(h);
            return 0;
        }
        match m {
            WM_PAINT => paint(h),
            WM_ERASEBKGND => return 1,
            winrust_common::fg::WM_FORCE => winrust_common::fg::take_foreground(h),
            WM_SIZE => repaint(h),
            WM_GETMINMAXINFO => {
                let k = scale(h);
                (*(lp as *mut MINMAXINFO)).ptMinTrackSize = POINT { x: (MIN.0 as f32 * k) as i32, y: (MIN.1 as f32 * k) as i32 };
            }
            WM_DPICHANGED => {
                let r = &*(lp as *const RECT);
                SetWindowPos(h, null_mut(), r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE);
            }
            WM_SAMPLE => if with(|a| a.take()) == Some(true) { repaint(h) },
            WM_NEWS => {
                with(|a| a.regroup(true));
                repaint(h);
            }
            WM_JOBS => {
                if with(jobs::take) == Some(true) { PostMessageW(h, WM_CLOSE, 0, 0); }
                repaint(h);
            }
            WM_SAY => {
                let t = *Box::from_raw(lp as *mut String);
                winrust_common::alert::message_box(h, wide(&t).as_ptr(), wide(title()).as_ptr(), MB_ICONINFORMATION);
            }
            WM_MOUSEMOVE => {
                let p = point(h, lp);
                with(|a| a.mouse = p);
                let mut te = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 };
                TrackMouseEvent(&mut te);
                repaint(h);
            }
            WM_MOUSELEAVE => {
                with(|a| a.mouse = (-1.0, -1.0));
                repaint(h);
            }
            WM_LBUTTONDOWN => {
                let p = point(h, lp);
                with(|a| if let Some(act) = a.at(p) { a.act(act) });
                repaint(h);
            }
            WM_MOUSEWHEEL => {
                let by = f32::from((wp >> 16) as i16) / 120.0 * 108.0;
                with(|a| a.scroll -= by); // painting keeps it within the list
                repaint(h);
            }
            WM_CHAR => {
                if let Some(c) = char::from_u32(wp as u32) { with(|a| a.typed(c)); }
                repaint(h);
            }
            WM_DESTROY => {
                winrust_common::window_memory::save(h, "monitor");
                data::stop();
                PostQuitMessage(0);
            }
            _ => return DefWindowProcW(h, m, wp, lp),
        }
        0
    }
}

pub(crate) fn run(page: Page) {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        winrust_common::style::load_private_fonts();
        let inst = GetModuleHandleW(null());
        let class = wide("WinTahoeMonitor");
        RegisterClassW(&WNDCLASSW { style: 0, lpfnWndProc: Some(proc), hInstance: inst, hCursor: LoadCursorW(null_mut(), IDC_ARROW), hIcon: LoadIconW(inst, 1 as _), lpszClassName: class.as_ptr(), ..std::mem::zeroed() });
        let k = GetDpiForSystem().max(96) as f32 / 96.0;
        let (w, ht) = ((1060.0 * k) as i32, (740.0 * k) as i32);
        let Ok(gfx) = Gfx::new() else { return };
        let h = CreateWindowExW(0, class.as_ptr(), wide(title()).as_ptr(), WS_OVERLAPPEDWINDOW, (GetSystemMetrics(SM_CXSCREEN) - w) / 2, (GetSystemMetrics(SM_CYSCREEN) - ht) / 2, w, ht, null_mut(), null_mut(), inst, null());
        if h.is_null() { return; }
        WINDOW.store(h as isize, SeqCst);
        let (to, samples) = mpsc::channel();
        let window = h as isize;
        let post = move |m: u32| { PostMessageW(window as HWND, m, 0, 0); };
        APP.set(Some(App {
            gfx, samples, sample: Arc::default(), hist: data::History::default(), machine: data::machine(),
            library: icons::Library::new((36.0 * scale(h)) as i32, move || post(WM_NEWS)),
            page, groups: Vec::new(), sort: Col::Mem, flip: false, only: false, query: String::new(), pick: None, unfolded: HashSet::new(),
            armed: false, scroll: 0.0, hits: Vec::new(), clip: None, mouse: (-1.0, -1.0), lights: Lights::default(),
            wide: false, admin: winrust_common::launch::elevated(), news: mpsc::channel(), loading: false, busy: None, turn: 0,
            startup: None, services: None, service: None, added: false,
        }));
        with(|a| {
            a.watch();
            jobs::load(a);
        });
        // a copy without administrator rights may still ask this window to come forward
        ChangeWindowMessageFilterEx(h, crate::launch::show_message(), MSGFLT_ALLOW, null_mut());
        data::start(to, move || post(WM_SAMPLE));
        winrust_common::style::set_dark_title_bar(h, !winrust_common::style::style().light());
        SetWindowPos(h, null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED); // the caption is ours
        let show = winrust_common::window_memory::restore(h, "monitor");
        ShowWindow(h, show);
        winrust_common::fg::force(h); // the scheduler started it, not the person: Windows would leave it behind the others
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        APP.set(None);
    }
}
