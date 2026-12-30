//! rust-explorer: the "Choose an app" window of "Open with…" (#667), a small modal list like Windows' own picker: a search field, every
//! app that can open the file (what Windows knows for its type, Store apps too, and the desktop programs of the Start menu), "Browse…"
//! (the file dialog) and the two buttons "Just once" and "Always" (what is remembered: `always.rs`). Without Explorer as the shell Windows' picker does not work at all.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use super::ui::{pal, sc};
use winrust_common::apps::replaced::hidden;
use super::openwith::{App, enum_handlers, find_handler, run_exe, run_handler};
use std::{cell::RefCell, collections::HashMap, sync::{Arc, Mutex}};
use windows::Win32::{
    System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx},
    UI::Shell::{ASSOC_FILTER_NONE, ASSOC_FILTER_RECOMMENDED},
};
use windows_sys::Win32::{Graphics::Gdi::*, UI::Input::KeyboardAndMouse::{EnableWindow, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_DOWN, VK_ESCAPE, VK_NEXT, VK_PRIOR, VK_RETURN, VK_UP}};

use crate::wm::{WM_APPS, WM_KEYSTEP};
const WM_MOUSELEAVE: u32 = 0x02A3; // not exported under the enabled features
const EN_CHANGE: usize = 0x0300;
// what the pointer is over besides a row
pub(super) const HOT_LINK: i32 = -2; // "Browse…"
pub(super) const HOT_ALWAYS: i32 = -3;
pub(super) const HOT_ONCE: i32 = -4;
pub(super) const HOT_CLOSE: i32 = -5;
const TIMER_BROWSE: usize = 1;

pub(crate) mod always;
mod discovery;
mod view;
use discovery::{filter, fits_first, leading, merge, start_apps};
use view::{Lay, lay_of, paint, vis_of, visible};

// ---------- the window ----------

/// What was picked, and whether for every file of the type.
pub(super) struct Out { app: App, always: bool }

pub(super) struct Ch {
    win: HWND,
    edit: HWND,
    apps: Vec<App>,
    fits: usize, // so many at the start of apps are the ones made for the type
    shown: Vec<usize>, // indexes into apps: what the search leaves, in order
    q: String,
    sel: usize, // an index into shown
    top: usize, // the first row on screen, an index into shown
    hot: i32, // the row under the pointer (an index into shown), one of HOT_*, or -1
    file: String, // the name in the heading
    usual: Option<String>, // the name of the app "Always" was said for before
    tracking: bool,
    loading: bool,
    icons: HashMap<String, HBITMAP>, // by name, loaded when a row is first painted; null = none
    pill: isize, // the search field's brush
    inbox: Arc<Mutex<Option<Vec<App>>>>,
    out: Option<Out>,
    done: bool,
}

thread_local! { pub(super) static CH: RefCell<Option<Ch>> = const { RefCell::new(None) }; }


impl Ch {
    /// The selection stays on screen.
    fn reveal(&mut self, vis: usize) {
        self.sel = self.sel.min(self.shown.len().saturating_sub(1));
        if self.sel < self.top { self.top = self.sel; } else if self.sel >= self.top + vis { self.top = self.sel + 1 - vis; }
        self.top = self.top.min(self.shown.len().saturating_sub(vis));
    }

    /// The whole list is there: the selected app stays selected.
    fn grow(&mut self, all: Vec<App>, vis: usize) {
        let was = self.shown.get(self.sel).map(|&i| self.apps[i].name.clone());
        (self.apps, self.loading) = (all, false);
        self.refilter(vis, was);
    }

    /// The search text or the list changed. `was`: the app to stay on (the list only grew); else the first one is selected.
    fn refilter(&mut self, vis: usize, was: Option<String>) {
        let keep = was.is_some();
        self.shown = filter(&self.apps, &self.q);
        self.sel = was.and_then(|n| self.shown.iter().position(|&i| self.apps[i].name == n)).unwrap_or(0);
        if !keep { self.top = 0; }
        self.reveal(vis);
    }

    fn pick(&mut self, always: bool) {
        if let Some(&a) = self.shown.get(self.sel) { self.out = Some(Out { app: self.apps[a].clone(), always }); self.done = true; }
    }

    /// The list got a program that is not in it: it stands first and is selected.
    fn add(&mut self, app: App, vis: usize) {
        let fits = self.apps[..self.fits].iter().filter(|a| !a.exe.eq_ignore_ascii_case(&app.exe)).count();
        self.apps.retain(|a| !a.exe.eq_ignore_ascii_case(&app.exe));
        self.apps.insert(0, app);
        self.fits = fits + 1;
        self.q.clear();
        self.refilter(vis, None);
    }

    fn hit(&self, l: &Lay, x: i32, y: i32) -> i32 {
        let inside = |r: &RECT| x >= r.left && x < r.right && y >= r.top && y < r.bottom;
        for (r, what) in [(&l.link, HOT_LINK), (&l.always, HOT_ALWAYS), (&l.once, HOT_ONCE), (&l.close, HOT_CLOSE)] { if inside(r) { return what; } }
        if inside(&l.list) {
            let k = ((y - l.list.top) / l.row) as usize;
            if self.top + k < self.shown.len() && k < visible(l) { return (self.top + k) as i32; }
        }
        -1
    }
}

/// The search box in its field: when the window opens and when it comes to a monitor of another scale.
unsafe fn fit(h: HWND, edit: HWND) {
    let p = lay_of(h).pill;
    ui::at_dpi_of(h, || {
        let top = (p.top + p.bottom - sc(20)) / 2;
        ui::fit_edit(edit, RECT { left: p.left + sc(38), top, right: p.right - sc(12), bottom: top + sc(20) });
    });
}

/// Up, Down, Page Up / Down move the selection; Enter takes the selected app; Esc closes.
unsafe fn key(h: HWND, vk: u16) {
    let vis = vis_of(h);
    CH.with_borrow_mut(|c| if let Some(c) = c {
        let last = c.shown.len().saturating_sub(1);
        match vk {
            VK_ESCAPE => c.done = true,
            VK_RETURN => c.pick(false),
            VK_UP => c.sel = c.sel.saturating_sub(1),
            VK_DOWN => c.sel = (c.sel + 1).min(last),
            VK_PRIOR => c.sel = c.sel.saturating_sub(vis),
            VK_NEXT => c.sel = (c.sel + vis).min(last),
            _ => {}
        }
        c.reveal(vis);
    });
    InvalidateRect(h, ptr::null(), 0);
}

unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match m {
        WM_PAINT => ui::at_dpi_of(h, || paint(h)),
        WM_ERASEBKGND => return 1,
        WM_DPICHANGED => {
            ui::take_dpi_rect(h, lp);
            if let Some(e) = CH.with_borrow(|c| c.as_ref().map(|c| c.edit)) { fit(h, e); }
        }
        WM_SETFOCUS => { if let Some(e) = CH.with_borrow(|c| c.as_ref().map(|c| c.edit)) { SetFocus(e); } }
        WM_CTLCOLOREDIT => {
            SetTextColor(wp as HDC, pal().text);
            SetBkColor(wp as HDC, ui::pill());
            return CH.with_borrow(|c| c.as_ref().map_or(0, |c| c.pill));
        }
        WM_COMMAND if wp >> 16 == EN_CHANGE => {
            let mut buf = [0u16; 256];
            let n = GetWindowTextW(lp as HWND, buf.as_mut_ptr(), 256).max(0) as usize;
            let (q, vis) = (String::from_utf16_lossy(&buf[..n]), vis_of(h));
            CH.with_borrow_mut(|c| if let Some(c) = c { c.q = q; c.refilter(vis, None); });
            InvalidateRect(h, ptr::null(), 0);
        }
        WM_APPS => {
            let vis = vis_of(h);
            CH.with_borrow_mut(|c| if let Some(c) = c {
                if let Some(all) = c.inbox.lock().ok().and_then(|mut g| g.take()) { c.grow(all, vis); }
            });
            InvalidateRect(h, ptr::null(), 0);
        }
        WM_KEYSTEP => key(h, wp as u16),
        WM_KEYDOWN => key(h, wp as u16),
        WM_MOUSEMOVE => {
            let (x, y) = (lp as i16 as i32, (lp >> 16) as i16 as i32);
            let l = lay_of(h);
            let track = CH.with_borrow_mut(|c| c.as_mut().is_some_and(|c| {
                let hot = c.hit(&l, x, y);
                if hot != c.hot { c.hot = hot; InvalidateRect(h, ptr::null(), 0); }
                !std::mem::replace(&mut c.tracking, true)
            }));
            if track { TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: h, dwHoverTime: 0 }); }
        }
        WM_MOUSELEAVE => {
            CH.with_borrow_mut(|c| if let Some(c) = c { c.hot = -1; c.tracking = false; });
            InvalidateRect(h, ptr::null(), 0);
        }
        WM_LBUTTONDOWN => { if let Some(e) = CH.with_borrow(|c| c.as_ref().map(|c| c.edit)) { SetFocus(e); } }
        WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
            let (x, y) = (lp as i16 as i32, (lp >> 16) as i16 as i32);
            let l = lay_of(h);
            CH.with_borrow_mut(|c| if let Some(c) = c {
                match c.hit(&l, x, y) {
                    HOT_LINK if m == WM_LBUTTONUP => { SetTimer(h, TIMER_BROWSE, 1, None); } // once this borrow is over
                    HOT_ALWAYS => c.pick(true),
                    HOT_ONCE => c.pick(false),
                    HOT_CLOSE => c.done = true,
                    i if i >= 0 => { c.sel = i as usize; if m == WM_LBUTTONDBLCLK { c.pick(false); } }
                    _ => {}
                }
            });
            InvalidateRect(h, ptr::null(), 0);
        }
        WM_TIMER if wp == TIMER_BROWSE => {
            KillTimer(h, TIMER_BROWSE);
            browse(h);
        }
        // without a caption the heading moves the window
        WM_NCHITTEST if ui::own_head() => {
            let mut p = POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 };
            ScreenToClient(h, &mut p);
            let l = lay_of(h);
            let close = p.x >= l.close.left && p.x < l.close.right && p.y >= l.close.top && p.y < l.close.bottom;
            return if p.y < l.pill.top && !close { HTCAPTION as LRESULT } else { HTCLIENT as LRESULT };
        }
        WM_MOUSEWHEEL => {
            thread_local!(static REST: std::cell::Cell<i32> = const { std::cell::Cell::new(0) });
            let (steps, rest) = wheel_steps(REST.get(), (wp >> 16) as i16 as i32 * 3); // three rows a notch
            REST.set(rest);
            let vis = vis_of(h);
            CH.with_borrow_mut(|c| if let Some(c) = c { c.top = (c.top as i32 - steps).clamp(0, c.shown.len().saturating_sub(vis) as i32) as usize; });
            InvalidateRect(h, ptr::null(), 0);
        }
        winrust_common::touch::WM_GESTURENOTIFY => {
            winrust_common::touch::allow_vertical_pan(h);
            return DefWindowProcW(h, m, wp, lp);
        }
        winrust_common::touch::WM_GESTURE => {
            if let Some(steps) = winrust_common::touch::vertical_pan_steps(h, lp, 32) {
                if steps != 0 {
                    let vis = vis_of(h);
                    CH.with_borrow_mut(|c| if let Some(c) = c { c.top = (c.top as i32 + steps).clamp(0, c.shown.len().saturating_sub(vis) as i32) as usize; });
                    InvalidateRect(h, ptr::null(), 0);
                }
                return 0;
            }
            return DefWindowProcW(h, m, wp, lp);
        }
        WM_CLOSE => CH.with_borrow_mut(|c| if let Some(c) = c { c.done = true; }),
        _ => return DefWindowProcW(h, m, wp, lp),
    }
    0
}

/// The search field: the keys that move the list go to the window; typing stays here.
unsafe extern "system" fn edit_proc(h: HWND, m: u32, wp: WPARAM, lp: LPARAM, _id: usize, _data: usize) -> LRESULT {
    match m {
        WM_KEYDOWN if matches!(wp as u16, VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT | VK_RETURN | VK_ESCAPE) => { SendMessageW(GetParent(h), WM_KEYSTEP, wp, 0); return 0; }
        WM_CHAR if wp == 13 || wp == 27 => return 0, // no beep
        WM_CHAR if wp == winrust_common::edits::CTRL_BACKSPACE => { winrust_common::edits::delete_word(h); return 0; }
        WM_MOUSEWHEEL => { SendMessageW(GetParent(h), m, wp, lp); return 0; }
        _ => {}
    }
    DefSubclassProc(h, m, wp, lp)
}

/// Where a window of this size goes to be centred on `owner` (the desktop without one), kept on its monitor.
pub(super) unsafe fn centred(owner: HWND, w: i32, h: i32) -> (i32, i32) {
    let on = if owner.is_null() { GetDesktopWindow() } else { owner };
    let mut r: RECT = std::mem::zeroed();
    GetWindowRect(on, &mut r);
    let mut mi: MONITORINFO = std::mem::zeroed();
    mi.cbSize = size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(MonitorFromWindow(on, MONITOR_DEFAULTTONEAREST), &mut mi) == 0 { return ((r.left + r.right - w) / 2, (r.top + r.bottom - h) / 2); }
    let a = mi.rcWork;
    (((r.left + r.right - w) / 2).clamp(a.left, (a.right - w).max(a.left)), ((r.top + r.bottom - h) / 2).clamp(a.top, (a.bottom - h).max(a.top)))
}

/// "Browse…": a program from the disk goes into the list, so the two buttons work with it too.
unsafe fn browse(h: HWND) {
    let Some(path) = super::openwith::pick_program(h) else { return };
    let exe = path.to_string_lossy().into_owned();
    if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe")) { return super::openwith::cant_start(h, &exe); }
    let vis = vis_of(h);
    let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    let edit = CH.with_borrow(|c| c.as_ref().map(|c| c.edit));
    if let Some(e) = edit { SetWindowTextW(e, w("").as_ptr()); }
    CH.with_borrow_mut(|c| if let Some(c) = c { c.add(App { name, icon: Some((exe.clone(), 0)), exe, program: true }, vis); });
    InvalidateRect(h, ptr::null(), 0);
}

/// Runs what was picked and remembers it.
unsafe fn act(h: HWND, file: &Path, out: Out) {
    let Out { app, always } = out;
    if always && let Err(e) = always::remember(file, &app) { warn(h, &e.to_string()); }
    if app.exe == always::WINDOWS {
        crate::actions::shell_execute_windows(h, file, None, false);
    } else if app.program {
        run_exe(h, &app.exe, file);
    } else {
        match find_handler(file, &app) {
            Some(handler) => if let Err(e) = run_handler(&handler, file) { warn(h, &e.message()); },
            None => super::openwith::cant_start(h, &app.name),
        }
    }
}

/// The window from a thread or a program that has none of its own yet.
pub(crate) unsafe fn ask(h: HWND, file: &Path) {
    ui::init_scale();
    choose(h, file);
}

/// "Open with": the window; what is picked in it runs after it closes. Modal: `h` is disabled meanwhile.
pub(super) unsafe fn choose(h: HWND, file: &Path) {
    let usual = always::chosen(file);
    // the way back to what Windows would do, once something else was chosen for good
    let back: Vec<App> = usual.iter().map(|_| App { name: t!("Как в Windows", "Same as Windows", ar: "كما في Windows", ja: "Windows と同じ", pt: "Igual ao Windows", zh: "与 Windows 相同", es: "Igual que Windows", de: "Wie in Windows", fr: "Comme Windows", tr: "Windows ile aynı", tw: "與 Windows 相同", uk: "Як у Windows", pl: "Tak jak Windows", cs: "Stejně jako Windows", ko: "Windows와 동일").into(), exe: always::WINDOWS.into(), icon: None, program: false }).collect();
    let made: Vec<App> = enum_handlers(file, ASSOC_FILTER_RECOMMENDED).into_iter().map(|(a, _)| a).filter(|a| !hidden(&a.exe)).collect();
    // on top: what was chosen for good, else what Windows itself would take
    let lead = usual.as_ref().or(made.first()).map(|a| a.name.clone());
    let kept: Vec<App> = usual.iter().map(|a| App { icon: a.program.then(|| (a.exe.clone(), 0)), ..a.clone() }).collect();
    let first = leading(merge(vec![made, kept, back]), lead.as_deref());
    let inbox = Arc::new(Mutex::new(None));
    let (inst, class) = (GetModuleHandleW(ptr::null()), w("RxChooseApp"));
    RegisterClassW(&WNDCLASSW { style: CS_DBLCLKS, lpfnWndProc: Some(proc), hInstance: inst, lpszClassName: class.as_ptr(), hCursor: LoadCursorW(0 as _, IDC_ARROW), ..std::mem::zeroed() });
    let owner = if desk() { ptr::null_mut() } else { GetAncestor(h, GA_ROOT) };
    let pill = CreateSolidBrush(ui::pill()) as isize;
    let mut ch = Ch { win: ptr::null_mut(), edit: ptr::null_mut(), apps: first.clone(), fits: first.len(), file: file.file_name().unwrap_or_default().to_string_lossy().into_owned(), usual: usual.map(|a| a.name), shown: vec![], q: String::new(), sel: 0, top: 0, hot: -1, tracking: false, loading: true, icons: HashMap::new(), pill, inbox: inbox.clone(), out: None, done: false };
    ch.refilter(1, None);
    CH.set(Some(ch));
    let (style, ex) = if ui::own_head() { (WS_POPUP, 0) } else { (WS_POPUP | WS_CAPTION | WS_SYSMENU, WS_EX_DLGMODALFRAME) };
    let mut r = RECT { left: 0, top: 0, right: sc(440), bottom: sc(580) };
    AdjustWindowRectEx(&mut r, style, 0, ex);
    let (ww, wh) = (r.right - r.left, r.bottom - r.top);
    let (x, y) = centred(owner, ww, wh);
    let title = w(t!("Выберите приложение", "Choose an app", ar: "اختيار تطبيق", ja: "アプリを選択", pt: "Escolha um aplicativo", zh: "选择应用", es: "Elige una aplicación", de: "App auswählen", fr: "Choisir une application", tr: "Bir uygulama seçin", tw: "選擇應用程式", uk: "Виберіть програму", pl: "Wybierz aplikację", cs: "Vyberte aplikaci", ko: "앱 선택"));
    let win = CreateWindowExW(ex, class.as_ptr(), title.as_ptr(), style, x, y, ww, wh, owner, ptr::null_mut(), inst, ptr::null());
    if win.is_null() {
        CH.set(None);
        DeleteObject(pill as _);
        return;
    }
    let edit = CreateWindowExW(0, w("EDIT").as_ptr(), ptr::null(), WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL as u32, 0, 0, 0, 0, win, 0 as _, inst, ptr::null());
    fit(win, edit);
    SendMessageW(edit, 0x1501, 1, w(t!("Поиск приложений", "Search apps", ar: "البحث في التطبيقات", ja: "アプリを検索", pt: "Pesquisar aplicativos", zh: "搜索应用", es: "Buscar aplicaciones", de: "Apps suchen", fr: "Rechercher des applications", tr: "Uygulama ara", tw: "搜尋應用程式", uk: "Пошук програм", pl: "Szukaj aplikacji", cs: "Hledat aplikace", ko: "앱 검색")).as_ptr() as isize); // EM_SETCUEBANNER
    SetWindowSubclass(edit, Some(edit_proc), 1, 0);
    CH.with_borrow_mut(|c| if let Some(c) = c { c.win = win; c.edit = edit; });
    ui::dark_title(win);
    // the apps of the Start menu and everything Windows knows for the type take a moment: on a thread, the window is up at once
    let (id, file2) = (win as isize, file.to_path_buf());
    std::thread::spawn(move || {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let known: Vec<App> = enum_handlers(&file2, ASSOC_FILTER_NONE).into_iter().map(|(a, _)| a).filter(|a| !hidden(&a.exe)).collect();
        let all = fits_first(&first, merge(vec![first.clone(), known, start_apps()]));
        if let Ok(mut g) = inbox.lock() { *g = Some(all); }
        PostMessageW(id as HWND, WM_APPS, 0, 0);
    });
    if !owner.is_null() { EnableWindow(owner, 0); }
    ShowWindow(win, SW_SHOW);
    SetForegroundWindow(win);
    SetFocus(edit);
    let mut msg: MSG = std::mem::zeroed();
    while !CH.with_borrow(|c| c.as_ref().is_none_or(|c| c.done)) {
        let got = GetMessageW(&mut msg, ptr::null_mut(), 0, 0);
        if got <= 0 {
            if got == 0 { PostQuitMessage(msg.wParam as i32); } // not ours: the program is quitting
            break;
        }
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    if !owner.is_null() { EnableWindow(owner, 1); } // before the window goes: or another program's window comes to the front
    DestroyWindow(win);
    if !owner.is_null() { SetForegroundWindow(owner); }
    let Some(done) = CH.take() else { return };
    for b in done.icons.into_values().filter(|b| !b.is_null()) { DeleteObject(b as _); }
    DeleteObject(pill as _);
    if let Some(out) = done.out { act(h, file, out); }
}
