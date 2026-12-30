//! The menu bar's window: making and placing it, following the app in front, the pointer.
use super::*;

const TICK: usize = 1; // the app in front, the clock and the status icons
const LATER: usize = 2; // an action that waits for its window to be in front again

/// What a menu does to its app once that has the focus back.
#[derive(Clone, Copy)]
pub(super) enum Later {
    Keys(&'static [u16]),
    Arrow(u16),
}

thread_local! {
    static WAITING: Cell<Option<(isize, Later, u32)>> = const { Cell::new(None) }; // the window, what to do, tries so far
    static SHOWN: Cell<u64> = const { Cell::new(0) }; // what the last frame showed
    static AGE: Cell<u32> = const { Cell::new(0) };
    static HOVER: Cell<Option<Item>> = const { Cell::new(None) };
}

unsafe fn make() -> HWND {
    let hi = GetModuleHandleW(null());
    let class = wide("topbar_menubar");
    RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi, hCursor: LoadCursorW(null_mut(), IDC_ARROW), lpszClassName: class.as_ptr(), ..zeroed() });
    let w = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED, class.as_ptr(), class.as_ptr(), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), hi, null());
    if !w.is_null() {
        SetTimer(w, TICK, 250, None);
    }
    WND.set(w);
    w
}

/// Puts the bar up, moves it or takes it away, as the look asks. Called whenever the dock is placed.
pub(crate) unsafe fn sync() {
    if !on() {
        return remove();
    }
    let w = match WND.get() {
        w if w.is_null() || IsWindow(w) == 0 => make(),
        w => w,
    };
    if w.is_null() {
        return;
    }
    let [l, t, r, _] = barmon::rect();
    SetWindowPos(w, HWND_TOPMOST, l, t, r - l, height(), SWP_NOACTIVATE | SWP_NOZORDER);
    SHOWN.set(0);
    hide::sync(w);
    tick(w);
}

/// Takes the bar away (another style, or the dock closes).
pub(crate) unsafe fn remove() {
    let w = WND.replace(null_mut());
    if !w.is_null() {
        placement::explorer_appbar::remove(w);
        for name in ["WinRustMenusEnd", "WinRustStatusLeft", "WinRustInk", "WinRustBarPart"] {
            RemovePropW(w, wide(name).as_ptr());
        }
        DestroyWindow(w);
    }
    SLOTS.with_borrow_mut(Vec::clear);
    OPEN.set(None);
}

/// Follows the window in front. The bar's own panels do not count: the menus stay those of the app they opened over.
pub(super) unsafe fn follow_front() {
    let w = GetForegroundWindow();
    let mut pid = 0;
    GetWindowThreadProcessId(w, &mut pid);
    if w.is_null() || pid == windows_sys::Win32::System::Threading::GetCurrentProcessId() {
        return;
    }
    if FRONT.with_borrow(|f| f.window == w as isize && !f.name.is_empty()) {
        return;
    }
    let desktop = desktop_class(w);
    let name = if desktop { String::new() } else { mac::real_name(&exe_of(w), w, "") };
    let name = if desktop || name.is_empty() && win_title(w).is_empty() { mac::FINDER.to_string() } else if name.is_empty() { win_title(w) } else { name };
    FRONT.set(Front { window: if desktop { 0 } else { w as isize }, name });
}

unsafe fn tick(hwnd: HWND) {
    let hide = FULLSCREEN.load(Relaxed) && !bar_revealed() || hide::away();
    let visible = IsWindowVisible(hwnd) != 0;
    if hide {
        if visible {
            ShowWindow(hwnd, SW_HIDE);
        }
        return;
    }
    follow_front();
    if OPEN.get().is_some() && !fly::any_open() && IsWindowVisible(TRAYFLY.get()) == 0 {
        OPEN.set(None);
    }
    let age = AGE.get().wrapping_add(1);
    AGE.set(age);
    if age % 4 == 1 {
        hide::choose_ink(hwnd);
    }
    let key = draw::key();
    if SHOWN.replace(key) != key || !visible {
        draw::paint(hwnd);
    }
    if !visible {
        raise(hwnd);
    }
}

pub(super) unsafe fn raise(hwnd: HWND) {
    SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
}

/// The app in front gets `what` as soon as it has the focus back from the menu.
pub(super) unsafe fn after_focus(what: Later) {
    let w = FRONT.with_borrow(|f| f.window) as HWND;
    if w.is_null() || IsWindow(w) == 0 {
        return;
    }
    force_fg(w);
    WAITING.set(Some((w as isize, what, 0)));
    SetTimer(WND.get(), LATER, 40, None);
}

unsafe fn act_later(hwnd: HWND) {
    let Some((w, what, tries)) = WAITING.get() else {
        KillTimer(hwnd, LATER);
        return;
    };
    if GetForegroundWindow() as isize != w {
        // another window took the front: the keys must not go to it
        if tries >= 15 {
            WAITING.set(None);
            KillTimer(hwnd, LATER);
        } else {
            WAITING.set(Some((w, what, tries + 1)));
        }
        return;
    }
    WAITING.set(None);
    KillTimer(hwnd, LATER);
    match what {
        Later::Keys(k) => keys(k),
        Later::Arrow(k) => win_arrow(k as usize, false),
    }
}

unsafe fn item_at(hwnd: HWND, x: i32) -> Option<Item> {
    let mut r: RECT = zeroed();
    GetClientRect(hwnd, &mut r);
    SLOTS.with_borrow(|s| layout::hit(s, x, r.right))
}

/// The left edge of `item` on screen.
unsafe fn left_of(hwnd: HWND, item: Item) -> i32 {
    let mut r: RECT = zeroed();
    GetWindowRect(hwnd, &mut r);
    r.left + SLOTS.with_borrow(|s| s.iter().find(|s| s.item == item).map_or(0, |s| s.x))
}

fn is_menu(item: Item) -> bool {
    matches!(item, Item::Logo | Item::App | Item::Menu(_))
}

unsafe fn press_item(hwnd: HWND, item: Item, left: bool) {
    let was = OPEN.replace(None);
    if was == Some(item) && (fly::any_open() || IsWindowVisible(TRAYFLY.get()) != 0) && left {
        if fly::any_open() { fly::close(); } else { fly_toggle(); }
        return repaint(hwnd);
    }
    let x = left_of(hwnd, item);
    anchored(x, || match item {
        Item::Logo | Item::App | Item::Menu(_) => menus::open(item, x),
        Item::Chevron => click(TAPP, left, false),
        Item::Tray(k) => click(TAPP + 1 + k as i32, left, false),
        Item::Lang => click(LANG, left, false),
        Item::Volume => click(VOL_I, left, false),
        Item::Battery => click(BAT_I, left, false),
        Item::Network => fly::toggle_click(fly::Kind::Wifi),
        Item::Control => fly::toggle_click(fly::Kind::Quick),
        Item::Search => click(SEARCH, true, false),
        Item::Clock => click(CLOCK, left, false),
        Item::Clear => {}
    });
    if !matches!(item, Item::Tray(_) | Item::Search) {
        OPEN.set(Some(item));
    }
    repaint(hwnd);
}

pub(super) unsafe fn repaint(hwnd: HWND) {
    SHOWN.set(draw::key());
    draw::paint(hwnd);
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let x = (lp & 0xffff) as i16 as i32;
    match msg {
        WM_TIMER if wp == TICK => tick(hwnd),
        WM_TIMER if wp == LATER => act_later(hwnd),
        WM_TIMER if wp == hide::WATCH => hide::watch(hwnd),
        WM_MOUSEMOVE => {
            let at = item_at(hwnd, x);
            if HOVER.replace(at) != at {
                // with one menu open the others follow the pointer, as on a Mac
                if let (Some(open), Some(at)) = (OPEN.get(), at) {
                    if fly::is_open(fly::Kind::Menu) && is_menu(open) && is_menu(at) && open != at {
                        press_item(hwnd, at, true);
                    }
                }
            }
        }
        WM_LBUTTONDOWN | WM_RBUTTONDOWN => match item_at(hwnd, x) {
            Some(item) => press_item(hwnd, item, msg == WM_LBUTTONDOWN),
            None if fly::any_open() => fly::close(),
            None if msg == WM_RBUTTONDOWN => {
                let mut r: RECT = zeroed();
                GetWindowRect(hwnd, &mut r);
                anchored(r.left + x, || menus::open_bar(r.left + x));
                OPEN.set(Some(Item::Clear));
            }
            None => {}
        },
        WM_MOUSEWHEEL => {
            let steps = bar_input::wheel_notches(VOL_I, wp);
            if steps != 0 {
                add_volume(2 * steps);
                repaint(hwnd);
            }
        }
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}
