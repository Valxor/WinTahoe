//! Hit testing, clicks and the window procedure.
use super::*;

pub(crate) unsafe fn hit(hwnd: HWND, lp: isize) -> Option<usize> {
    let (x, y) = ((lp & 0xFFFF) as i16 as f32, ((lp >> 16) & 0xFFFF) as i16 as f32);
    let mut rc: RECT = zeroed();
    let s = scale();
    GetClientRect(hwnd, &mut rc);
    let w = rc.right as f32 / s;
    let inside = |b: Box4| x >= b[0] * s && x <= b[2] * s && y >= b[1] * s && y <= b[3] * s;
    if let Some(i) = SETTINGS.get() {
        return hit_settings_panel(w, i, inside);
    }
    if DIALOG.with_borrow(|d| d.is_some()) {
        let (_, cancel, ok) = dialog_boxes(w);
        return if inside(ok) { Some(ID_OK) } else if inside(cancel) { Some(ID_CANCEL) } else { None };
    }
    if BUSY.load(Relaxed) {
        return None;
    }
    if !(greeting() && PAGE.get() == 3) && inside(lang_box()) {
        return Some(ID_LANG);
    }
    let st = State::read();
    let n_inst = any_installed();
    match st.page {
        _ if greeting() => {
            if END.get() == End::Welcome && st.page == 3 && inside(options_box()) {
                return Some(ID_BACK);
            }
            inside(button_box()).then_some(ID_MAIN)
        }
        0 => {
            if let Some(i) = desk::gear_at(inside).filter(|_| !st.upd) {
                return Some(ID_GEAR + i);
            }
            if let Some(id) = kind::at(inside).filter(|_| !st.upd) {
                return Some(id);
            }
            if let Some(i) = desk::part_at(inside) {
                return (!st.upd || STALE[i].load(Relaxed)).then_some(ID_CHECK + i);
            }
            if !st.upd && n_inst && inside(rollback_box()) {
                return Some(ID_ROLLBACK);
            }
            if !st.upd && !n_inst && inside(wide_link_box()) {
                return Some(ID_TRY);
            }
            if inside(back_box()) {
                return desk::secondary().map(|(id, _)| id);
            }
            (inside(primary_box()) && desk::primary().1 != 3).then_some(ID_MAIN)
        }
        3 => {
            if let Some(i) = desk::part_at(inside) {
                return RESULTS.lock().unwrap().iter().any(|r| r.0 == i && r.2.is_some()).then_some(ID_CHECK + i);
            }
            if inside(back_box()) {
                return Some(ID_BACK);
            }
            inside(primary_box()).then_some(ID_MAIN)
        }
        _ => None,
    }
}

fn toggle_component(i: usize) {
    MSG.lock().unwrap().0.clear();
    let on = !SELECTED[i].fetch_xor(true, Relaxed);
    let link = linked(PLUGINS[i].name, on).and_then(|(other, v)| Some((PLUGINS.iter().position(|p| p.name == other)?, v)));
    let (set, memory) = drag(DRAGGED.get(), i, link, |o| SELECTED[o].load(Relaxed));
    if let Some((o, v)) = set {
        SELECTED[o].store(v, Relaxed);
    }
    DRAGGED.set(memory);
}

pub(crate) unsafe fn click(hwnd: HWND, id: usize) {
    if let Some(i) = SETTINGS.get() {
        click_settings_panel(hwnd, i, id);
        return;
    }
    if id == ID_OK || id == ID_CANCEL {
        return close_dialog(hwnd, id == ID_OK);
    }
    if BUSY.load(Relaxed) {
        return;
    }
    let repaint = || InvalidateRect(hwnd, null(), 0);
    match (PAGE.get(), id) {
        (_, ID_LANG) => { open_lang_list(hwnd); HOVER.set(None); repaint(); }
        (HELLO, ID_MAIN) => { PAGE.set(0); MSG.lock().unwrap().0.clear(); HOVER.set(None); repaint(); }
        (0, ID_UPD_PAGE) => { open_update_page(); repaint(); }
        (0, ID_MAIN) if !UPD_ONLY.get() && diff() == (vec![], vec![]) && any_stale() => { open_update_page(); repaint(); }
        (0, ID_TRY) => {
            match env::current_exe().and_then(|e| Command::new(e).arg("try").spawn()) {
                Ok(_) => { ShowWindow(hwnd, SW_MINIMIZE); }
                Err(e) => *MSG.lock().unwrap() = (tf!("Ошибка: {e}", "Error: {e}", ar: "خطأ: {e}", ja: "エラー: {e}", pt: "Erro: {e}", zh: "错误：{e}", es: "Error: {e}", de: "Fehler: {e}", fr: "Erreur : {e}", tr: "Hata: {e}", tw: "錯誤：{e}", uk: "Помилка: {e}", pl: "Błąd: {e}", cs: "Chyba: {e}", ko: "오류: {e}"), false),
            }
            repaint();
        }
        (0, ID_ROLLBACK) => { confirm_rollback(hwnd); }
        (0, kind::ID_FULL | kind::ID_MINIMAL) => { kind::choose(id); repaint(); }
        (0, ID_BACK) => { UPD_ONLY.set(false); HOVER.set(None); repaint(); }
        (0, i) if (ID_GEAR..ID_GEAR + PLUGINS.len()).contains(&i) => { SETTINGS.set(Some(i - ID_GEAR)); HOVER.set(None); repaint(); }
        (0, i) if (ID_CHECK..ID_CHECK + PLUGINS.len()).contains(&i) && UPD_ONLY.get() => {
            let idx = i - ID_CHECK;
            if STALE[idx].load(Relaxed) {
                PICK[idx].fetch_xor(true, Relaxed);
            }
            repaint();
        }
        (0, ID_MAIN) if UPD_ONLY.get() => { confirm_update(hwnd); }
        (0, i) if (ID_CHECK..ID_CHECK + PLUGINS.len()).contains(&i) => {
            toggle_component(i - ID_CHECK);
            repaint();
        }
        (0, ID_MAIN) => { confirm_apply(hwnd); }
        (3, ID_BACK) => { reset_selection(); MSG.lock().unwrap().0.clear(); PAGE.set(0); HOVER.set(None); repaint(); }
        (3, ID_MAIN) => { DestroyWindow(hwnd); }
        _ => {}
    }
}

pub(crate) unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if let Some(r) = window::message(hwnd, msg, wp, lp) { return r; }
    match msg {
        WM_PAINT => paint(hwnd),
        WM_ERASEBKGND => return 1,
        WM_MOUSEMOVE => {
            let h = hit(hwnd, lp);
            if h != HOVER.get() {
                HOVER.set(h);
                InvalidateRect(hwnd, null(), 0);
            }
            let mut t = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
            TrackMouseEvent(&mut t);
        }
        WM_SETCURSOR if (lp & 0xFFFF) as u32 == HTCLIENT => {
            SetCursor(LoadCursorW(null_mut(), if HOVER.get().is_some() { IDC_HAND } else { IDC_ARROW }));
            return 1;
        }
        WM_MOUSELEAVE => { HOVER.set(None); InvalidateRect(hwnd, null(), 0); }
        WM_LBUTTONUP => {
            if let Some(i) = hit(hwnd, lp) {
                click(hwnd, i);
            } else if SETTINGS.get().is_some() {
                close_settings_if_outside(hwnd, lp);
            }
        }
        WM_KEYDOWN if SETTINGS.get().is_some() && wp as u16 == VK_ESCAPE => { SETTINGS.set(None); InvalidateRect(hwnd, null(), 0); }
        WM_KEYDOWN if DIALOG.with_borrow(|d| d.is_some()) => match wp as u16 {
            VK_ESCAPE => close_dialog(hwnd, false),
            VK_RETURN if DIALOG.with_borrow(|d| d.as_ref().is_some_and(|d| !d.danger)) => close_dialog(hwnd, true),
            _ => {}
        },
        WM_KEYDOWN if wp as u16 == VK_RETURN && greeting() => click(hwnd, ID_MAIN),
        WM_LANG_DONE => lang_changed(hwnd, wp != 0),
        WM_DONE => finished(hwnd),
        WM_TIMER if wp == 1 => { InvalidateRect(hwnd, null(), 0); }
        WM_TIMER if wp == 2 => tick(hwnd),
        WM_CLOSE if BUSY.load(Relaxed) => {}
        WM_DESTROY => {
            LANG_OPEN.with(|o| if let Some(h) = o.take() { DestroyWindow(h); });
            PostQuitMessage(0)
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}
