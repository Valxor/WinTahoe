//! The viewer in WinTahoe: a head with the three buttons, the picture's name and round buttons, and under the picture the
//! folder as a strip of small pictures. Both leave in full screen, where only the picture and its floating buttons stay.
mod strip;

use crate::{APP, App, full, go, menu, open, wndproc::{KeyAction, run}};
use std::{cell::Cell, path::{Path, PathBuf}, ptr::null};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::{Controls::Dialogs::*, WindowsAndMessaging::*}};
use winrust_common::{style::{mix, pal}, t, tf};
use winrust_window::{self as win, HEAD, Ink, LEFT, inside, point};

pub(crate) use strip::WM_THUMB;

const STRIP: i32 = 84;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Part {
    Open,
    Act(KeyAction),
    Menu,
    Thumb(usize),
}

/// The round buttons at the right end of the head, from the left.
const BUTTONS: [(Part, &str); 7] = [
    (Part::Open, "\u{E8E5}"),
    (Part::Act(KeyAction::Zoom(false)), "\u{E71F}"),
    (Part::Act(KeyAction::Zoom(true)), "\u{E8A3}"),
    (Part::Act(KeyAction::Slides), "\u{E768}"),
    (Part::Act(KeyAction::FullScreen), "\u{E740}"),
    (Part::Act(KeyAction::Delete), "\u{E74D}"),
    (Part::Menu, "\u{E712}"),
];

thread_local!(static HOT: Cell<Option<Part>> = const { Cell::new(None) });

fn shown() -> bool {
    win::on() && !full::on()
}

/// What the head and the strip take from the top and the bottom of the client area, px.
pub(crate) fn insets(a: &App) -> (i32, i32) {
    if a.dpi == 0 || !shown() {
        return (0, 0);
    }
    (HEAD * a.dpi / 96, if a.files.len() > 1 { STRIP * a.dpi / 96 } else { 0 })
}

/// Where the picture may be in a client area `ch` high: its top and its height.
pub(crate) fn area(a: &App, ch: f64) -> (f64, f64) {
    let (top, bottom) = insets(a);
    (top as f64, (ch - (top + bottom) as f64).max(1.0))
}

fn size(h: HWND) -> (i32, i32) {
    let mut r = RECT::default();
    unsafe { GetClientRect(h, &mut r) };
    (r.right, r.bottom)
}

fn button(i: usize, cw: i32, dpi: i32) -> RECT {
    let (side, step) = (32 * dpi / 96, 38 * dpi / 96);
    let right = cw - 14 * dpi / 96 - (BUTTONS.len() - 1 - i) as i32 * step;
    let top = (HEAD * dpi / 96 - side) / 2;
    RECT { left: right - side, top, right, bottom: top + side }
}

/// A button with nothing to act on is grey.
fn usable(a: &App, p: Part) -> bool {
    match p {
        Part::Open => true,
        Part::Act(KeyAction::Slides) => a.files.len() > 1,
        Part::Act(KeyAction::Zoom(_)) => a.img.is_some(),
        _ => !a.files.is_empty(),
    }
}

fn hit(h: HWND, p: (i32, i32)) -> Option<Part> {
    if !shown() {
        return None;
    }
    let (cw, ch) = size(h);
    APP.with_borrow(|a| {
        let (_, bottom) = insets(a);
        if bottom > 0 && p.1 >= ch - bottom {
            return strip::hit(a, cw, ch - bottom, p.0).map(Part::Thumb);
        }
        (0..BUTTONS.len()).find(|&i| inside(&button(i, cw, a.dpi), p)).map(|i| BUTTONS[i].0).filter(|&b| usable(a, b))
    })
}

fn redraw(h: HWND) {
    unsafe { InvalidateRect(h, null(), 0) };
}

/// Sees every message first; Some = it was for the head or the strip.
pub(crate) unsafe fn message(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> Option<LRESULT> {
    if !win::on() {
        return None;
    }
    let dpi = APP.with_borrow(|a| a.dpi.max(96));
    if let Some(r) = unsafe { win::message(h, msg, wp, lp, dpi, |p| hit(h, p).is_some()) } {
        return Some(r);
    }
    match msg {
        WM_THUMB => {
            strip::arrived(lp);
            redraw(h);
            return Some(0);
        }
        WM_MOUSEMOVE => {
            let hot = hit(h, point(lp));
            if HOT.replace(hot) != hot {
                redraw(h);
            }
        }
        0x02A3 if HOT.take().is_some() => redraw(h), // WM_MOUSELEAVE
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK if shown() => {
            let p = point(lp);
            let (top, bottom) = APP.with_borrow(insets);
            match hit(h, p) {
                Some(Part::Open) => ask(h),
                Some(Part::Act(a)) => run(h, a),
                Some(Part::Menu) => {
                    let r = button(BUTTONS.len() - 1, size(h).0, dpi);
                    let mut q = POINT { x: r.left, y: r.bottom + 4 };
                    unsafe { ClientToScreen(h, &mut q) };
                    menu::open(h, (q.x & 0xFFFF) as isize | ((q.y & 0xFFFF) as isize) << 16);
                }
                Some(Part::Thumb(i)) => go(h, |_, _| i),
                None if p.1 >= top && p.1 < size(h).1 - bottom => return None, // on the picture
                None => {}
            }
            return Some(0);
        }
        // over the strip the wheel goes through the pictures
        WM_MOUSEWHEEL if shown() => {
            let (x, y) = point(lp);
            let mut p = POINT { x, y };
            unsafe { ScreenToClient(h, &mut p) };
            let bottom = APP.with_borrow(insets).1;
            if bottom > 0 && p.y >= size(h).1 - bottom {
                run(h, if (wp >> 16) as i16 > 0 { KeyAction::Prev } else { KeyAction::Next });
                return Some(0);
            }
        }
        _ => {}
    }
    None
}

/// Windows' own window to choose a picture.
fn ask(h: HWND) {
    let filter: String = format!("{}\0{}\0\0", t!("Фото", "Pictures", ar: "الصور", ja: "画像", pt: "Fotos", zh: "图片", es: "Imágenes", de: "Bilder", fr: "Photos", tr: "Resimler", tw: "圖片", uk: "Фото", pl: "Obrazy", ko: "사진", cs: "Obrázky"), crate::EXTS.map(|e| format!("*.{e}")).join(";"));
    let filter: Vec<u16> = filter.encode_utf16().collect();
    let mut b = [0u16; 2048];
    let mut o: OPENFILENAMEW = unsafe { std::mem::zeroed() };
    o.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    (o.hwndOwner, o.lpstrFilter, o.lpstrFile, o.nMaxFile) = (h, filter.as_ptr(), b.as_mut_ptr(), b.len() as u32);
    o.Flags = OFN_FILEMUSTEXIST | OFN_EXPLORER | OFN_NOCHANGEDIR | OFN_HIDEREADONLY;
    if unsafe { GetOpenFileNameW(&mut o) } != 0 {
        let n = b.iter().position(|&c| c == 0).unwrap_or(0);
        open(h, Path::new(&String::from_utf16_lossy(&b[..n])));
    }
}

/// Started without a picture the viewer shows the person's own ones.
pub(crate) fn home() -> Option<PathBuf> {
    use windows::Win32::{System::Com::CoTaskMemFree, UI::Shell::{FOLDERID_Pictures, KF_FLAG_DEFAULT, SHGetKnownFolderPath}};
    if !win::on() {
        return None;
    }
    let p = unsafe { SHGetKnownFolderPath(&FOLDERID_Pictures, KF_FLAG_DEFAULT, None) }.ok()?;
    let dir = unsafe { p.to_string() }.ok();
    unsafe { CoTaskMemFree(Some(p.0 as _)) };
    dir.map(PathBuf::from).filter(|d| !crate::album::pictures(d).is_empty())
}

/// The name of the picture, and in small what the title bar of the other styles says after it.
fn words(a: &App, cw: i32, ch: i32) -> (String, String) {
    let Some(p) = a.files.get(a.idx) else {
        return (t!("Фото", "Photos", ar: "الصور", ja: "フォト", pt: "Fotos", zh: "照片", es: "Fotos", de: "Fotos", fr: "Photos", tr: "Fotoğraflar", tw: "相片", uk: "Фото", pl: "Zdjęcia", cs: "Fotky", ko: "사진").into(), String::new());
    };
    let (n, all) = (a.idx + 1, a.files.len());
    let mut about = tf!("{n} из {all}", "{n} of {all}", ar: "{n} من {all}", ja: "{n} / {all}", pt: "{n} de {all}", zh: "{n} / {all}", es: "{n} de {all}", de: "{n} von {all}", fr: "{n} sur {all}", tr: "{n} / {all}", tw: "{n} / {all}", uk: "{n} з {all}", pl: "{n} z {all}", cs: "{n} z {all}", ko: "{n} / {all}");
    if let Some(i) = &a.img {
        about += &format!("   {} × {}", i.w, i.h);
    }
    if let Some((z, ..)) = crate::view(a, cw as f64, ch as f64) {
        about += &format!("   {} %", (z * 100.0).round());
    }
    (p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(), about)
}

/// Paints the head and the strip over the picture's canvas.
pub(crate) fn paint(h: HWND, dc: HDC, cw: i32, ch: i32) {
    if !shown() {
        return;
    }
    let missing = APP.with_borrow(|a| {
        let (ink, p) = (Ink::new(dc, a.dpi), pal());
        let px = |v| ink.px(v);
        let (top, bottom) = insets(a);
        ink.fill(RECT { left: 0, top: 0, right: cw, bottom: top }, p.bg);
        let (name, about) = words(a, cw, ch);
        let end = button(0, cw, a.dpi).left - px(12);
        let left = DT_LEFT;
        if about.is_empty() {
            ink.line(&name, RECT { left: px(LEFT), top: 0, right: end, bottom: top }, p.text, 15, 600, left);
        } else {
            ink.line(&name, RECT { left: px(LEFT), top: px(7), right: end, bottom: px(28) }, p.text, 14, 600, left);
            ink.line(&about, RECT { left: px(LEFT), top: px(27), right: end, bottom: px(45) }, p.dim, 12, 400, left);
        }
        for (i, (part, sign)) in BUTTONS.iter().enumerate() {
            let r = button(i, cw, a.dpi);
            let ok = usable(a, *part);
            let back = mix(p.bg, p.text, if ok && HOT.get() == Some(*part) { 0.20 } else { 0.09 });
            ink.round(r, back, r.bottom - r.top);
            ink.glyph(sign, r, if ok { p.text } else { mix(p.bg, p.text, 0.35) }, 14);
        }
        win::lights(h, dc, a.dpi);
        if bottom > 0 { strip::paint(a, &ink, cw, ch - bottom, ch, match HOT.get() { Some(Part::Thumb(i)) => Some(i), _ => None }) } else { vec![] }
    });
    strip::want(h, missing);
}

/// The canvas behind the picture: a shade darker than the head.
pub(crate) fn canvas() -> Option<u32> {
    (win::on() && !full::on()).then(|| mix(pal().bg, 0, if winrust_common::style::style().light() { 0.04 } else { 0.28 }))
}
