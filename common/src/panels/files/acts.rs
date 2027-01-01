//! What the events and the keys of the window do.
use super::paint::{Hit, Lay, has, wide};
use super::wnd::{Event, LOADED, NAME, REMEMBER, RENAME, SEARCH, Shared, View, field, program, redraw, size, typed, write};
use super::{Answer, Mode, extension, free_name, is_path, read, target, texts};
use crate::alert::{self, Alert, Sign, Button};
use std::{path::{Path, PathBuf}, ptr::null};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::ClientToScreen, UI::{Controls::EM_SETSEL, Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};

/// Reads `dir` on a thread of its own: a sleeping disk or a far server must not hold the window.
pub(super) fn go(h: HWND, sh: &Shared, dir: PathBuf, history: bool) {
    let round = {
        let mut v = sh.view.borrow_mut();
        if history && v.folder != dir && !v.folder.as_os_str().is_empty() { let from = v.folder.clone(); v.back.push(from); }
        v.folder = dir.clone();
        (v.items, v.shown, v.sel, v.top, v.error) = (vec![], vec![], None, 0, None);
        (v.loading, v.round, v.query) = (true, v.round + 1, String::new());
        v.round
    };
    write(h, SEARCH, "");
    let (inbox, to) = (sh.inbox.clone(), h as isize);
    std::thread::spawn(move || {
        let r = read(&dir);
        let mut slot = inbox.lock().unwrap();
        if slot.as_ref().is_none_or(|(n, _)| *n <= round) { *slot = Some((round, r)); }
        drop(slot);
        unsafe { PostMessageW(to as HWND, LOADED, 0, 0) };
    });
    redraw(h);
}

fn show_row(h: HWND, v: &mut View) {
    let (w, hh) = size(h);
    let lay = Lay::new(v, w, hh);
    let high = lay.list.bottom - lay.list.top;
    if let Some(i) = v.sel { v.top = v.top.clamp((i as i32 + 1) * lay.row - high, i as i32 * lay.row); }
    v.top = v.top.clamp(0, (v.shown.len() as i32 * lay.row - high).max(0));
}

fn select(h: HWND, sh: &Shared, i: usize) {
    let mut v = sh.view.borrow_mut();
    if v.shown.is_empty() { return; }
    v.sel = Some(i.min(v.shown.len() - 1));
    show_row(h, &mut v);
    let name = v.picked().filter(|i| v.mode == Mode::Save && !i.dir).map(|i| i.name.clone());
    drop(v);
    if let Some(n) = name { write(h, NAME, &n); }
    redraw(h);
}

/// Turns the row into a field for its new name.
fn rename(h: HWND, sh: &Shared) {
    let (name, r, font) = {
        let mut v = sh.view.borrow_mut();
        let Some(name) = v.picked().map(|i| i.name.clone()) else { return };
        v.renaming = Some(name.clone());
        let (w, hh) = size(h);
        let (lay, p) = (Lay::new(&v, w, hh), |n: i32| (n as f32 * v.s).round() as i32);
        let y = lay.list.top + v.sel.unwrap_or(0) as i32 * lay.row - v.top;
        (name, RECT { left: lay.cols[0].0.left + p(24), top: y + p(3), right: lay.cols[0].0.right - p(8), bottom: y + lay.row - p(3) }, v.fonts.text)
    };
    unsafe {
        let e = field(h, RENAME, font);
        SetWindowPos(e, HWND_TOP, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_SHOWWINDOW);
        write(h, RENAME, &name);
        SendMessageW(e, EM_SETSEL, 0, -1);
        SetFocus(e);
    }
}

fn end_rename(h: HWND, sh: &Shared, keep: bool) {
    let Some(old) = sh.view.borrow_mut().renaming.take() else { return };
    let new = typed(h, RENAME);
    unsafe { DestroyWindow(GetDlgItem(h, RENAME)); SetFocus(h); }
    let dir = sh.view.borrow().folder.clone();
    if !keep || new.trim() == old { return; }
    let Some(to) = target(&dir, &new, None).filter(|_| !new.contains(['\\', '/'])) else { return tell(h, texts::bad_name(), "") };
    match std::fs::rename(dir.join(&old), &to) {
        Ok(()) => { sh.view.borrow_mut().after = Some((new.trim().into(), false)); go(h, sh, dir, false); }
        Err(e) => tell(h, texts::bad_name(), &e.to_string()),
    }
}

fn tell(h: HWND, heading: &str, body: &str) {
    alert::show(h, &Alert { cancel: Some(1), sign: Sign::Caution, ..Alert::new(heading, body, vec![Button::new(1, "OK")]) });
}

/// A thing that was pressed twice, or Enter in the list: into a folder, or this file.
fn open(h: HWND, sh: &Shared) {
    let (path, dir) = { let v = sh.view.borrow(); let Some(i) = v.picked() else { return }; (v.folder.join(&i.name), i.dir) };
    if dir { go(h, sh, path, true) } else if sh.view.borrow().mode != Mode::Folder { accept(h, sh) }
}

fn accept(h: HWND, sh: &Shared) {
    let (mode, folder, item, ext, can) = {
        let v = sh.view.borrow();
        (v.mode, v.folder.clone(), v.picked().map(|i| (i.name.clone(), i.dir)), extension(v.masks()).map(String::from), v.can_accept())
    };
    if !can { return; }
    let path = match (mode, item) {
        (Mode::Folder, Some((n, true))) => folder.join(n),
        (Mode::Folder, _) => folder.clone(),
        (Mode::Open, Some((n, true))) => return go(h, sh, folder.join(n), true),
        (Mode::Open, Some((n, false))) => folder.join(n),
        (Mode::Open, None) => return,
        (Mode::Save, _) => {
            let text = typed(h, NAME);
            let Some(p) = target(&folder, &text, None) else { return tell(h, texts::bad_name(), "") };
            if p.is_dir() { write(h, NAME, ""); return go(h, sh, p, true); }
            let Some(p) = target(&folder, &text, ext.as_deref()) else { return };
            let Some(dir) = p.parent().filter(|d| d.is_dir()) else { return tell(h, &texts::missing(&p.parent().unwrap_or(&p).to_string_lossy()), "") };
            if p.exists() {
                let replace = Button { danger: true, ..Button::new(1, texts::replace()) };
                let a = Alert { default: 2, cancel: Some(2), sign: Sign::Caution, ..Alert::new(texts::exists(&p.file_name().unwrap_or_default().to_string_lossy()), texts::lost(), vec![replace, Button::new(2, alert::cancel())]) };
                if alert::show(h, &a).is_none_or(|r| r.0 != 1) { return; }
            }
            remember(dir);
            p
        }
    };
    if mode != Mode::Save { remember(&folder); }
    sh.view.borrow_mut().answer = Some(Answer::Path(path));
}

fn remember(dir: &Path) { crate::reg::set_text(REMEMBER, &program(), &dir.to_string_lossy()); }

fn new_folder(h: HWND, sh: &Shared) {
    let dir = sh.view.borrow().folder.clone();
    let name = free_name(&dir, texts::new_folder());
    match std::fs::create_dir(dir.join(&name)) {
        Ok(()) => { sh.view.borrow_mut().after = Some((name, true)); go(h, sh, dir, false); }
        Err(e) => tell(h, texts::new_folder(), &e.to_string()),
    }
}

fn choose_filter(h: HWND, sh: &Shared) {
    unsafe {
        let m = CreatePopupMenu();
        let at = {
            let v = sh.view.borrow();
            for (i, f) in v.filters.iter().enumerate() { AppendMenuW(m, MF_STRING | if i == v.filter { MF_CHECKED } else { 0 }, i + 1, wide(&f.0.replace('&', "&&")).as_ptr()); }
            let (w, hh) = size(h);
            let r = Lay::new(&v, w, hh).filter;
            let mut p = POINT { x: r.left, y: r.top };
            ClientToScreen(h, &mut p);
            p
        };
        ReleaseCapture();
        let i = TrackPopupMenu(m, TPM_RETURNCMD | TPM_BOTTOMALIGN, at.x, at.y, 0, h, null());
        DestroyMenu(m);
        if i > 0 { let mut v = sh.view.borrow_mut(); v.filter = i as usize - 1; v.top = 0; v.refill(); }
    }
    redraw(h);
}

pub(super) fn act(h: HWND, sh: &Shared, e: Event) {
    let hit = |x, y| { let v = sh.view.borrow(); let (w, hh) = size(h); let l = Lay::new(&v, w, hh); (l.hit(&v, x, y), l.thumb(v.shown.len(), v.top)) };
    match e {
        Event::Click(x, y, twice) => {
            if sh.view.borrow().renaming.is_some() { end_rename(h, sh, true); }
            let (on, thumb) = hit(x, y);
            match on {
                Hit::Row(i) => { unsafe { SetFocus(h) }; select(h, sh, i); if twice { open(h, sh); } }
                Hit::List => { unsafe { SetFocus(h) }; sh.view.borrow_mut().sel = None; }
                Hit::Place(i) => { let p = sh.view.borrow().places[i].path.clone(); go(h, sh, p, true); }
                Hit::Back => back(h, sh),
                Hit::Up => up(h, sh),
                Hit::Column(s) => { let mut v = sh.view.borrow_mut(); v.down = v.sort == s && !v.down; v.sort = s; v.refill(); show_row(h, &mut v); }
                Hit::Thumb => if let Some(t) = thumb {
                    // beside the handle: it comes under the pointer
                    sh.view.borrow_mut().drag = Some(if has(&RECT { left: 0, ..t }, x, y) { y - t.top } else { (t.bottom - t.top) / 2 });
                    act(h, sh, Event::Move(x, y));
                },
                Hit::NewFolder => new_folder(h, sh),
                Hit::Filter => choose_filter(h, sh),
                Hit::Cancel => sh.view.borrow_mut().answer = Some(Answer::Cancelled),
                Hit::Accept => accept(h, sh),
                Hit::Head | Hit::None => {}
            }
        }
        Event::Move(x, y) => {
            let (on, thumb) = hit(x, y);
            let mut v = sh.view.borrow_mut();
            if let (Some(held), Some(t)) = (v.drag, thumb) {
                let (w, hh) = size(h);
                let l = Lay::new(&v, w, hh);
                let high = l.list.bottom - l.list.top;
                let (room, all) = ((high - (t.bottom - t.top)).max(1), v.shown.len() as i32 * l.row - high);
                v.top = ((y - held - l.list.top).clamp(0, room) as i64 * i64::from(all) / i64::from(room)) as i32;
            } else if v.hover != on { v.hover = on; } else { return; }
        }
        Event::Up => sh.view.borrow_mut().drag = None,
        Event::Leave => sh.view.borrow_mut().hover = Hit::None,
        Event::Wheel(d) => {
            if sh.view.borrow().renaming.is_some() { end_rename(h, sh, true); }
            let mut v = sh.view.borrow_mut();
            let (w, hh) = size(h);
            let l = Lay::new(&v, w, hh);
            v.top = (v.top - d * 3 * l.row / 120).clamp(0, (v.shown.len() as i32 * l.row - (l.list.bottom - l.list.top)).max(0));
        }
        Event::Char('\u{8}') => back(h, sh),
        Event::Char(c) => ahead(h, sh, c),
        Event::Changed(SEARCH) => {
            let t = typed(h, SEARCH);
            let mut v = sh.view.borrow_mut();
            v.query = if is_path(&t) { String::new() } else { t.trim().to_string() };
            (v.sel, v.top) = (None, 0);
            v.refill();
        }
        Event::Changed(NAME) => { let t = typed(h, NAME); sh.view.borrow_mut().typed = t; }
        Event::Changed(_) => return,
        Event::Loaded => {
            let got = sh.inbox.lock().unwrap().take();
            let Some((n, r)) = got else { return };
            let mut v = sh.view.borrow_mut();
            if n != v.round { return; }
            v.loading = false;
            match r { Ok(items) => v.items = items, Err(e) => v.error = Some(e.to_string()) }
            v.refill();
            if let Some((name, change)) = v.after.take() {
                v.sel = v.shown.iter().position(|&i| v.items[i].name == name);
                show_row(h, &mut v);
                drop(v);
                if change { rename(h, sh); }
            }
        }
        Event::Close => sh.view.borrow_mut().answer = Some(Answer::Cancelled),
    }
    redraw(h);
}

fn back(h: HWND, sh: &Shared) { let p = sh.view.borrow_mut().back.pop(); if let Some(p) = p { go(h, sh, p, false); } }

fn up(h: HWND, sh: &Shared) {
    let (p, from) = { let v = sh.view.borrow(); (v.folder.parent().map(PathBuf::from), v.folder.file_name().map(|n| n.to_string_lossy().into_owned())) };
    if let Some(p) = p { sh.view.borrow_mut().after = from.map(|n| (n, false)); go(h, sh, p, true); }
}

/// Letters typed in the list select the first name that begins with them.
fn ahead(h: HWND, sh: &Shared, c: char) {
    if c.is_control() { return; }
    let i = {
        let mut v = sh.view.borrow_mut();
        let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() } as u32;
        if now.wrapping_sub(v.ahead.1) > 900 { v.ahead.0.clear(); }
        v.ahead.0.extend(c.to_lowercase());
        v.ahead.1 = now;
        v.shown.iter().position(|&i| v.items[i].lower.starts_with(&v.ahead.0))
    };
    if let Some(i) = i { select(h, sh, i); }
}

/// What a key does; false: it goes to the field that has the keyboard.
pub(super) fn key(h: HWND, sh: &Shared, vk: u16, focus: i32) -> bool {
    let down = |k: u16| unsafe { GetKeyState(i32::from(k)) } < 0;
    let (ctrl, alt, shift) = (down(VK_CONTROL), down(VK_MENU), down(VK_SHIFT));
    let list = focus == 0;
    let (sel, count, rows) = { let v = sh.view.borrow(); let (w, hh) = size(h); let l = Lay::new(&v, w, hh); (v.sel, v.shown.len(), ((l.list.bottom - l.list.top) / l.row).max(1) as usize) };
    let first = |i: usize| if sel.is_none() { 0 } else { i };
    let at = sel.unwrap_or(0);
    match vk {
        VK_ESCAPE if focus == RENAME => end_rename(h, sh, false),
        VK_ESCAPE if focus == SEARCH && !typed(h, SEARCH).is_empty() => write(h, SEARCH, ""),
        VK_ESCAPE => sh.view.borrow_mut().answer = Some(Answer::Cancelled),
        VK_RETURN if focus == RENAME => end_rename(h, sh, true),
        VK_RETURN if focus == SEARCH => {
            let t = typed(h, SEARCH);
            let p = PathBuf::from(t.trim());
            if !is_path(&t) { select(h, sh, 0); unsafe { SetFocus(h) }; }
            else if p.is_dir() { go(h, sh, p, true); unsafe { SetFocus(h) }; }
            else if p.is_file() && sh.view.borrow().mode == Mode::Open { sh.view.borrow_mut().answer = Some(Answer::Path(p)); }
            else { tell(h, &texts::missing(t.trim()), ""); }
        }
        VK_RETURN if list && sel.is_some() => { let dir = sh.view.borrow().picked().is_some_and(|i| i.dir); if dir { open(h, sh) } else { accept(h, sh) } }
        VK_RETURN => accept(h, sh),
        VK_TAB => {
            let mut stops = vec![0, SEARCH];
            if sh.view.borrow().mode == Mode::Save { stops.insert(0, NAME); }
            let i = stops.iter().position(|&s| s == focus).unwrap_or(0);
            let to = stops[(i + if shift { stops.len() - 1 } else { 1 }) % stops.len()];
            unsafe { SetFocus(if to == 0 { h } else { GetDlgItem(h, to) }) };
        }
        VK_F5 => { let p = sh.view.borrow().folder.clone(); go(h, sh, p, false); }
        VK_F2 if list && sh.view.borrow().mode != Mode::Open => rename(h, sh),
        VK_UP if alt => up(h, sh),
        VK_LEFT if alt => back(h, sh),
        0x46 if ctrl => unsafe { SetFocus(GetDlgItem(h, SEARCH)); }, // F
        0x4C if ctrl => unsafe { // L
            let p = sh.view.borrow().folder.display().to_string();
            write(h, SEARCH, &p);
            let e = GetDlgItem(h, SEARCH);
            SendMessageW(e, EM_SETSEL, 0, -1);
            SetFocus(e);
        },
        0x4E if ctrl && shift && sh.view.borrow().mode != Mode::Open => new_folder(h, sh), // N
        VK_DOWN if focus != RENAME => { if !list { unsafe { SetFocus(h) }; } select(h, sh, first(at + usize::from(list))) }
        VK_UP if list => select(h, sh, at.saturating_sub(1)),
        VK_NEXT if list => select(h, sh, at + rows),
        VK_PRIOR if list => select(h, sh, at.saturating_sub(rows)),
        VK_HOME if list => select(h, sh, 0),
        VK_END if list => select(h, sh, count),
        _ => return false,
    }
    redraw(h);
    true
}
