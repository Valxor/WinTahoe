//! rust-explorer: "Properties" of files and folders as a window of our own, like "Get Info" in the Finder. In the macOS
//! style only; Windows' property sheet (security, sharing, compatibility) is one button away. Every window has a thread of
//! its own. What it tells and changes: `facts.rs`; how it looks: `view.rs`; its words: `texts.rs`.
#![allow(unsafe_op_in_unsafe_fn)]
use super::{ui::sc, *};
use std::sync::{Arc, atomic::AtomicI32};
use windows_sys::Win32::{Graphics::Gdi::*, UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_DOWN, VK_ESCAPE, VK_RETURN, VK_UP}};

mod facts;
mod texts;
mod view;
use facts::{Act, Facts, Total};
use view::Hit;

const WM_MOUSELEAVE: u32 = 0x02A3; // not exported under the enabled features
const COUNT: usize = 1; // timers: the running total
const COPIED: usize = 2; // the word "Copied" goes again

pub(super) struct Win {
    paths: Vec<PathBuf>,
    facts: Facts,
    total: Option<Arc<Total>>, // folders are counted, or several things
    hot: Option<Hit>,
    tracking: bool,
    copied: Option<usize>,
    top: i32, // scrolled by so many px
}

thread_local! { static WIN: RefCell<Option<Win>> = const { RefCell::new(None) }; }
static NEXT: AtomicI32 = AtomicI32::new(0); // each window a little lower than the one before

/// Whether the window can tell something about `p`: a file or a folder on a drive or a share, not a drive, a phone or
/// something inside an archive.
fn fits(p: &Path) -> bool {
    p.is_absolute() && p.parent().is_some() && !p.to_string_lossy().contains("::") && !no_folder(p) && !is_bin(p) && !sh::is_portable(&p.to_path_buf()) && !exact::beyond_shell(p)
}

/// Opens the window for `paths`. False: this is for Windows' own.
pub(crate) fn open(paths: &[PathBuf]) -> bool {
    if !ui::own_head() || paths.is_empty() || !paths.iter().all(|p| fits(p)) { return false; }
    if paths.len() == 1 && zipx::split_zip(&paths[0]).is_some_and(|z| !z.1.is_empty()) { return false; }
    let paths = paths.to_vec();
    std::thread::spawn(move || unsafe { run(paths) });
    true
}

impl Win {
    /// Reads everything again; what was counted stays.
    fn read(&mut self) {
        if let Some(f) = facts::of(&self.paths) { self.facts = f; }
        self.sum();
    }

    /// Puts the running total into its two lines. True: it is the last one.
    fn sum(&mut self) -> bool {
        let Some(t) = &self.total else { return true };
        let done = t.done.load(Relaxed); // before the texts: they are then complete
        for (line, text) in self.facts.cards[0].iter_mut().zip(t.texts()) { line.val = text; }
        done
    }
}

unsafe fn client(h: HWND) -> RECT { let mut r = RECT::default(); GetClientRect(h, &mut r); r }

fn with<T>(f: impl FnOnce(&mut Win) -> T) -> Option<T> { WIN.with_borrow_mut(|w| w.as_mut().map(f)) }

unsafe fn find(h: HWND, lp: LPARAM) -> Option<Hit> {
    let (x, y, high) = (lp as i16 as i32, (lp >> 16) as i16 as i32, client(h).bottom);
    ui::at_dpi_of(h, || with(|w| view::hit(&view::measured(&w.facts.cards, high, w.top), &w.facts.cards, x, y))).flatten()
}

/// The window as high as its contents, as far as the screen allows, and not outside it.
unsafe fn resize(h: HWND) {
    let mut mi = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..std::mem::zeroed() };
    if GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut mi) == 0 { return; }
    let (area, mut r) = (mi.rcWork, RECT::default());
    GetWindowRect(h, &mut r);
    ui::at_dpi_of(h, || {
        let Some(want) = with(|w| view::wanted(&view::measured(&w.facts.cards, 0, 0))) else { return };
        let (ww, wh) = (sc(view::WIDTH), want.min(area.bottom - area.top - sc(16)));
        let (x, y) = (r.left.clamp(area.left, (area.right - ww).max(area.left)), r.top.clamp(area.top + sc(8), (area.bottom - wh - sc(8)).max(area.top + sc(8))));
        SetWindowPos(h, ptr::null_mut(), x, y, ww, wh, SWP_NOZORDER | SWP_NOACTIVATE);
    });
    scroll(h, 0);
}

unsafe fn scroll(h: HWND, by: i32) {
    let high = client(h).bottom;
    ui::at_dpi_of(h, || with(|w| {
        let l = view::measured(&w.facts.cards, high, 0);
        w.top = (w.top + by).clamp(0, (view::wanted(&l) - high).max(0));
    }));
    InvalidateRect(h, ptr::null(), 0);
}

/// Does what was clicked.
unsafe fn act(h: HWND, what: Hit) {
    let Some((paths, target)) = with(|w| (w.paths.clone(), w.facts.target.clone())) else { return };
    match what {
        Hit::Close | Hit::Done => { DestroyWindow(h); }
        Hit::More => match paths.as_slice() { [p] => windows_properties(p), many => windows_properties_of(h, many) },
        Hit::Text(i) => {
            let Some(text) = with(|w| w.facts.cards.iter().flatten().nth(i).map(|l| l.val.clone())).flatten() else { return };
            if sh::clip_text(h as _, &text).is_ok() {
                with(|w| w.copied = Some(i));
                SetTimer(h, COPIED, 900, None);
                InvalidateRect(h, ptr::null(), 0);
            }
        }
        Hit::Act(Act::Show) => if let Some(t) = target { show_in_folder(&t); },
        Hit::Act(Act::Customize) => { folder_look::open(h, &paths[0], None); with(Win::read); InvalidateRect(h, ptr::null(), 0); }
        Hit::Act(Act::Choose) => { ui::at_dpi_of(h, || appchooser::choose(h, &paths[0])); with(Win::read); resize(h); }
        Hit::Act(a) => {
            let on = with(|w| w.facts.cards.iter().flatten().find(|l| l.act == Some(a)).and_then(|l| l.on)).flatten().unwrap_or(false);
            if let Err(e) = facts::set(&paths[0], a, !on) { warn(h, &e.to_string()); }
            with(Win::read);
            resize(h);
        }
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let (wdc, cr) = (BeginPaint(h, &mut ps), client(h));
            let (dc, bmp) = (CreateCompatibleDC(wdc), CreateCompatibleBitmap(wdc, cr.right, cr.bottom));
            let old = SelectObject(dc, bmp);
            ui::at_dpi_of(h, || WIN.with_borrow(|w| if let Some(w) = w { view::draw(dc, cr, w); }));
            BitBlt(wdc, 0, 0, cr.right, cr.bottom, dc, 0, 0, SRCCOPY);
            SelectObject(dc, old);
            DeleteObject(bmp);
            DeleteDC(dc);
            EndPaint(h, &ps);
        }
        WM_ERASEBKGND => return 1,
        WM_DPICHANGED => { ui::take_dpi_rect(h, lp); resize(h); }
        WM_MOUSEMOVE => {
            let hot = find(h, lp);
            let (paint, track) = with(|w| (std::mem::replace(&mut w.hot, hot) != hot, !std::mem::replace(&mut w.tracking, true))).unwrap_or_default();
            if paint { InvalidateRect(h, ptr::null(), 0); }
            if track { TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }); }
        }
        WM_MOUSELEAVE => { with(|w| (w.hot, w.tracking) = (None, false)); InvalidateRect(h, ptr::null(), 0); }
        WM_LBUTTONUP => if let Some(what) = find(h, lp) { act(h, what); },
        WM_MOUSEWHEEL => ui::at_dpi_of(h, || scroll(h, -((wp >> 16) as i16 as i32) * sc(48) / 120)),
        WM_KEYDOWN => match wp as u16 {
            VK_ESCAPE | VK_RETURN => { DestroyWindow(h); }
            VK_UP => ui::at_dpi_of(h, || scroll(h, -sc(40))),
            VK_DOWN => ui::at_dpi_of(h, || scroll(h, sc(40))),
            _ => {}
        },
        WM_TIMER if wp == COUNT => {
            if with(Win::sum).unwrap_or(true) { KillTimer(h, COUNT); resize(h); }
            InvalidateRect(h, ptr::null(), 0);
        }
        WM_TIMER if wp == COPIED => { KillTimer(h, COPIED); with(|w| w.copied = None); InvalidateRect(h, ptr::null(), 0); }
        // the window is moved by everything that is not there to be clicked
        WM_NCHITTEST => {
            let mut p = POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 };
            ScreenToClient(h, &mut p);
            let there = find(h, (p.x & 0xFFFF | p.y << 16) as LPARAM);
            return if there.is_some() { HTCLIENT as LRESULT } else { HTCAPTION as LRESULT };
        }
        WM_NCLBUTTONDBLCLK => {} // a caption would maximize it
        WM_DESTROY => {
            if let Some(w) = WIN.take() && let Some(t) = w.total { t.stop.store(true, Relaxed); }
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    0
}

/// The thread of one window.
unsafe fn run(paths: Vec<PathBuf>) {
    use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};
    let _ = OleInitialize(None); // the clipboard and the shell's icons
    let Some(facts) = facts::of(&paths) else {
        if let [p] = paths.as_slice() { windows_properties(p); } // Windows says what is wrong
        return OleUninitialize();
    };
    let count = paths.len() > 1 || paths[0].is_dir();
    let total = count.then(|| { let t = Arc::new(Total::default()); t.clone().count(paths.clone()); t });
    let title = format!("{} - {}", properties_label(), facts.name);
    let mut state = Win { paths, facts, total, hot: None, tracking: false, copied: None, top: 0 };
    let done = state.sum();
    WIN.set(Some(state));
    let (inst, class) = (GetModuleHandleW(ptr::null()), w("RxInfo"));
    RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), hCursor: LoadCursorW(0 as _, IDC_ARROW), ..std::mem::zeroed() });
    ui::init_scale();
    let mut at = POINT::default();
    GetCursorPos(&mut at);
    let step = NEXT.fetch_add(1, Relaxed) % 8 * sc(26);
    let win = CreateWindowExW(WS_EX_APPWINDOW, class.as_ptr(), w(&title).as_ptr(), WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX, at.x + sc(24) + step, at.y - sc(120) + step, sc(view::WIDTH), sc(300), ptr::null_mut(), ptr::null_mut(), inst, ptr::null());
    if !win.is_null() {
        ui::dark_title(win);
        resize(win);
        if !done { SetTimer(win, COUNT, 120, None); }
        ShowWindow(win, SW_SHOW);
        SetForegroundWindow(win);
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    OleUninitialize();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_files_and_folders_have_the_window() {
        for (p, yes) in [(r"C:\Windows", true), (r"C:\Windows\notepad.exe", true), (r"\\nas\share\a", true), (r"C:\", false), (r"\\nas\share", false), ("a.txt", false), (THIS_PC, false), ("::{645FF040-5081-101B-9F08-00AA002F954E}", false)] {
            assert_eq!(fits(Path::new(p)), yes, "{p}");
        }
    }

    /// The window as a picture for the paths in `RX_INFO` (with `;` between them): `RX_INFO_OUT` names the .bmp.
    #[test]
    #[ignore]
    fn picture() {
        let paths: Vec<PathBuf> = env::var("RX_INFO").unwrap().split(';').map(PathBuf::from).collect();
        ui::set_dpi(192);
        unsafe {
            let _ = windows::Win32::System::Ole::OleInitialize(None);
            ui::gdiplus_start();
            let (facts, total) = (facts::of(&paths).unwrap(), Arc::new(Total::default()));
            let count = paths.len() > 1 || paths[0].is_dir();
            if count { total.clone().count(paths.clone()); while !total.done.load(Relaxed) { std::thread::sleep(std::time::Duration::from_millis(20)); } }
            let mut win = Win { paths, facts, total: count.then_some(total), hot: None, tracking: false, copied: None, top: 0 };
            win.sum();
            let (wide, high) = (sc(view::WIDTH), view::wanted(&view::measured(&win.facts.cards, 0, 0)));
            let screen = GetDC(ptr::null_mut());
            let (dc, bmp) = (CreateCompatibleDC(screen), CreateCompatibleBitmap(screen, wide, high));
            let old = SelectObject(dc, bmp);
            view::draw(dc, RECT { left: 0, top: 0, right: wide, bottom: high }, &win);
            SelectObject(dc, old);
            let mut head: BITMAPINFO = std::mem::zeroed();
            head.bmiHeader = BITMAPINFOHEADER { biSize: 40, biWidth: wide, biHeight: -high, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
            let mut px = vec![0u32; (wide * high) as usize];
            GetDIBits(dc, bmp, 0, high as u32, px.as_mut_ptr() as _, &mut head, DIB_RGB_COLORS);
            let mut v = Vec::from(*b"BM");
            for n in [54 + px.len() as u32 * 4, 0, 54, 40, wide as u32, (-high) as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { v.extend(n.to_le_bytes()); }
            for p in px { v.extend(p.to_le_bytes()); }
            fs::write(env::var("RX_INFO_OUT").unwrap(), v).unwrap();
        }
    }
}
