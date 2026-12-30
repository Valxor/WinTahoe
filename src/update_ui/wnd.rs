//! The window itself: its frame is the installer's (no Windows caption, our three buttons), a click, the wheel.
use super::*;
use winrust_common::{caption, style::{Lights, light_at, light_rects, paint_lights}};

thread_local! { static OVER: Cell<Option<usize>> = const { Cell::new(None) }; }

fn lights() -> [(u32, RECT); 3] {
    let s = scale();
    light_rects((20.0 * s) as i32, (24.0 * s) as i32, (96.0 * s) as i32)
}

pub(super) unsafe fn run() {
    let (mut token, mut input): (usize, GdiplusStartupInput) = (0, zeroed());
    input.GdiplusVersion = 1;
    GdiplusStartup(&mut token, &input, null_mut());
    let (hi, class) = (GetModuleHandleW(null()), wide("WinTahoeUpdate"));
    // one window is enough: the one that is open comes forward
    let open = FindWindowW(class.as_ptr(), null());
    if !open.is_null() {
        ShowWindow(open, SW_RESTORE);
        SetForegroundWindow(open);
        return;
    }
    let wc = WNDCLASSW { lpfnWndProc: Some(proc), hInstance: hi, hCursor: LoadCursorW(null_mut(), IDC_ARROW), lpszClassName: class.as_ptr(), ..zeroed() };
    RegisterClassW(&wc);
    let [x, y, w, h] = ui::middle();
    let title = wide(&format!("{} - {}", t!("Обновление", "Update", ar: "تحديث", ja: "更新", pt: "Atualização", zh: "更新", es: "Actualización", de: "Update", fr: "Mise à jour", tr: "Güncelleme", tw: "更新", uk: "Оновлення", pl: "Aktualizacja", cs: "Aktualizace", ko: "업데이트"), i18n::install::PRODUCT));
    let hwnd = CreateWindowExW(0, class.as_ptr(), title.as_ptr(), WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX, x, y, w, h, null_mut(), null_mut(), hi, null());
    winrust_common::icons::apply(hwnd, 1);
    ui::dress(hwnd);
    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);
    begin_look(hwnd);
    let mut m: MSG = zeroed();
    while winrust_common::msg::next(&mut m) {
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
}

unsafe fn paint(hwnd: HWND) {
    let mut ps: PAINTSTRUCT = zeroed();
    let hdc = BeginPaint(hwnd, &mut ps);
    let mut rc: RECT = zeroed();
    GetClientRect(hwnd, &mut rc);
    let s = scale();
    let mem = CreateCompatibleDC(hdc);
    let bmp = CreateCompatibleBitmap(hdc, rc.right, rc.bottom);
    let old = SelectObject(mem, bmp);
    ui::ground(mem, rc.right, rc.bottom, s);
    let mut g = null_mut::<GpGraphics>();
    GdipCreateFromHDC(mem, &mut g);
    GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
    let ui = Ui { dc: mem, g, s };
    paint::picture(&ui, &state(), OVER.get());
    let mut r = lights();
    let q = std::mem::take(&mut r[2].1); // the window has one size: the green button is off
    paint_lights(mem, &r, &Lights { light: true, ..caption::lights(hwnd) });
    ui.shape([q.left as f32 / s, q.top as f32 / s, q.right as f32 / s, q.bottom as f32 / s], 8.0, argb(rgb(206, 206, 208), 255));
    GdipDeleteGraphics(g);
    BitBlt(hdc, 0, 0, rc.right, rc.bottom, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old);
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(hwnd, &ps);
}

fn at(lp: isize) -> (f32, f32) {
    let s = scale();
    ((lp & 0xFFFF) as i16 as f32 / s, ((lp >> 16) & 0xFFFF) as i16 as f32 / s)
}

fn hit(x: f32, y: f32) -> Option<usize> {
    let inside = |b: Box4| x >= b[0] && x <= b[2] && y >= b[1] && y <= b[3];
    let s = state();
    if paint::main_button(&s.step).is_some() && inside(primary_box()) {
        Some(paint::GO)
    } else if paint::later(&s.step) && inside(back_box()) {
        Some(paint::LATER)
    } else {
        None
    }
}

unsafe fn click(hwnd: HWND, id: usize) {
    if id == paint::LATER {
        DestroyWindow(hwnd);
        return;
    }
    let step = state().step.clone();
    match step {
        Step::Found => begin_update(hwnd),
        Step::Failed(_) => begin_look(hwnd),
        Step::Latest | Step::Done => { DestroyWindow(hwnd); }
        Step::Looking | Step::Working(_) => {}
    }
}

/// The frame; None leaves the message to `proc`.
unsafe fn frame(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    match msg {
        WM_NCCALCSIZE if wp != 0 => Some(0), // the picture takes the whole window
        WM_NCHITTEST => {
            let mut pt = POINT { x: lp as i16 as i32, y: (lp >> 16) as i16 as i32 };
            ScreenToClient(hwnd, &mut pt);
            let button = light_at(&lights(), pt.x, pt.y).filter(|&h| h != HTMAXBUTTON);
            let top = pt.y < (50.0 * scale()) as i32;
            Some(button.unwrap_or(if top { HTCAPTION } else { HTCLIENT }) as LRESULT)
        }
        _ => caption::message(hwnd, msg, wp, lp),
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if let Some(r) = frame(hwnd, msg, wp, lp) {
        return r;
    }
    let repaint = || { InvalidateRect(hwnd, null(), 0); };
    let page = news::VIEW[3] - news::VIEW[1] - 40.0;
    match msg {
        WM_PAINT => paint(hwnd),
        WM_ERASEBKGND => return 1,
        CHANGED => {
            OVER.set(None);
            repaint();
        }
        WM_MOUSEMOVE => {
            let (x, y) = at(lp);
            let h = hit(x, y);
            if OVER.replace(h) != h {
                repaint();
            }
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
            TrackMouseEvent(&mut t);
        }
        WM_MOUSELEAVE => {
            OVER.set(None);
            repaint();
        }
        WM_SETCURSOR if (lp & 0xFFFF) as u32 == HTCLIENT => {
            SetCursor(LoadCursorW(null_mut(), if OVER.get().is_some() { IDC_HAND } else { IDC_ARROW }));
            return 1;
        }
        WM_LBUTTONUP => {
            let (x, y) = at(lp);
            if let Some(id) = hit(x, y) {
                click(hwnd, id);
            }
        }
        WM_MOUSEWHEEL if news::scroll(-((wp >> 16) as u16 as i16 as f32) / 120.0 * 64.0) => repaint(),
        WM_KEYDOWN => {
            let moved = match wp as u16 {
                VK_DOWN => news::scroll(40.0),
                VK_UP => news::scroll(-40.0),
                VK_NEXT => news::scroll(page),
                VK_PRIOR => news::scroll(-page),
                VK_RETURN => { click(hwnd, paint::GO); false }
                VK_ESCAPE if !matches!(state().step, Step::Working(_)) => { DestroyWindow(hwnd); false }
                _ => false,
            };
            if moved {
                repaint();
            }
        }
        // half an update would be left behind
        WM_CLOSE if matches!(state().step, Step::Working(_)) => {}
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}
