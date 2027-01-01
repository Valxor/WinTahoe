//! The font panel: the families of this computer, each written in itself, and for a text its size and style.
use super::frame::{self, Mouse, Panel, button, fill, has, text, wide};
use crate::{alert, shape::round, style::{mix, on_accent, pal, ui_face}, t};
use std::{cell::{Cell, RefCell}, collections::HashMap, ptr::null_mut};
use windows_sys::Win32::{Foundation::{HWND, LPARAM, RECT}, Graphics::Gdi::*, UI::Input::KeyboardAndMouse::*};

const SIZE: (i32, i32) = (400, 470);
const ROW: i32 = 30;
const SIZES: [i32; 16] = [8, 9, 10, 11, 12, 13, 14, 16, 18, 20, 24, 28, 36, 48, 60, 72];

#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Font { pub name: String, /// In points; None: only a family is asked for.
    pub size: Option<i32>, pub bold: bool, pub italic: bool }

/// The next size up or down, from any there is now.
fn step(now: i32, up: bool) -> i32 {
    let mut all = SIZES.into_iter();
    if up { all.find(|&s| s > now).unwrap_or(now) } else { all.rev().find(|&s| s < now).unwrap_or(now) }
}

unsafe extern "system" fn found(f: *const LOGFONTW, _: *const TEXTMETRICW, _: u32, to: LPARAM) -> i32 {
    let face = unsafe { &(*f).lfFaceName };
    let n = face.iter().position(|&c| c == 0).unwrap_or(face.len());
    if n > 0 && face[0] != u16::from(b'@') { unsafe { (*(to as *mut Vec<String>)).push(String::from_utf16_lossy(&face[..n])) }; }
    1
}

fn families() -> Vec<String> {
    let mut v: Vec<String> = vec![];
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let any = LOGFONTW { lfCharSet: DEFAULT_CHARSET, ..Default::default() };
        EnumFontFamiliesExW(dc, &any, Some(found), (&raw mut v) as LPARAM, 0);
        DeleteDC(dc);
    }
    v.sort_by_key(|n| n.to_lowercase());
    v.dedup();
    v
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part { Row(usize), Thumb, Less, More, Bold, Italic, Cancel, Ok }

struct Fonts {
    s: f32,
    ui: HFONT,
    all: Vec<String>,
    font: RefCell<Font>,
    top: Cell<i32>,
    hot: Cell<Option<Part>>,
    held: Cell<Option<(Part, i32)>>,
    faces: RefCell<HashMap<usize, isize>>,
    ahead: RefCell<(String, u64)>,
    done: Cell<Option<bool>>,
}

impl Drop for Fonts {
    fn drop(&mut self) { for f in self.faces.borrow().values().copied().chain([self.ui as isize]) { unsafe { DeleteObject(f as HFONT) }; } }
}

impl Fonts {
    fn new(start: Font, s: f32) -> Self {
        let me = Self { s, ui: Self::face(ui_face(), 13.0 * s, 400, false), all: families(), font: RefCell::new(start), top: Cell::default(), hot: Cell::default(), held: Cell::default(), faces: RefCell::default(), ahead: RefCell::default(), done: Cell::default() };
        if let Some(i) = me.at_name() { me.top.set((i as i32 * me.p(ROW) - me.p(120)).clamp(0, me.most())); }
        me
    }

    fn face(name: &str, px: f32, weight: i32, italic: bool) -> HFONT { unsafe { CreateFontW(-px.round() as i32, 0, 0, 0, weight, u32::from(italic), 0, 0, 1, 0, 0, 5, 0, wide(name).as_ptr()) } }

    fn p(&self, n: i32) -> i32 { (n as f32 * self.s).round() as i32 }

    fn r(&self, l: i32, t: i32, r: i32, b: i32) -> RECT { RECT { left: self.p(l), top: self.p(t), right: self.p(r), bottom: self.p(b) } }

    fn sized(&self) -> bool { self.font.borrow().size.is_some() }

    fn list(&self) -> RECT { self.r(10, 44, 390, if self.sized() { 314 } else { 404 }) }

    fn most(&self) -> i32 { let l = self.list(); (self.all.len() as i32 * self.p(ROW) - (l.bottom - l.top)).max(0) }

    fn at_name(&self) -> Option<usize> { let f = self.font.borrow(); self.all.iter().position(|n| n.eq_ignore_ascii_case(&f.name)) }

    fn thumb(&self) -> Option<RECT> {
        let (l, most) = (self.list(), self.most());
        if most == 0 { return None; }
        let high = l.bottom - l.top;
        let size = (high * high / (most + high)).max(self.p(28));
        let y = l.top + (high - size) * self.top.get() / most;
        Some(RECT { left: l.right - self.p(8), top: y, right: l.right - self.p(1), bottom: y + size })
    }

    fn rect(&self, part: Part) -> RECT {
        match part {
            Part::Less => self.r(20, 326, 50, 356),
            Part::More => self.r(104, 326, 134, 356),
            Part::Bold => self.r(150, 326, 184, 356),
            Part::Italic => self.r(190, 326, 224, 356),
            Part::Cancel => self.r(168, 422, 270, 454),
            Part::Ok => self.r(278, 422, 380, 454),
            Part::Row(_) | Part::Thumb => RECT::default(),
        }
    }

    fn at(&self, x: i32, y: i32) -> Option<Part> {
        let l = self.list();
        if has(&l, x, y) {
            if self.most() > 0 && x >= l.right - self.p(12) { return Some(Part::Thumb); }
            let i = ((y - l.top + self.top.get()) / self.p(ROW)) as usize;
            return (i < self.all.len()).then_some(Part::Row(i));
        }
        let more: &[Part] = if self.sized() { &[Part::Less, Part::More, Part::Bold, Part::Italic, Part::Cancel, Part::Ok] } else { &[Part::Cancel, Part::Ok] };
        more.iter().copied().find(|&p| has(&self.rect(p), x, y))
    }

    fn pick(&self, h: HWND, i: usize) {
        if self.all.is_empty() { return; }
        let i = i.min(self.all.len() - 1);
        self.font.borrow_mut().name = self.all[i].clone();
        let (l, row) = (self.list(), self.p(ROW));
        self.top.set(self.top.get().clamp((i as i32 + 1) * row - (l.bottom - l.top), i as i32 * row).clamp(0, self.most()));
        self.redraw(h);
    }

    fn redraw(&self, h: HWND) { unsafe { InvalidateRect(h, std::ptr::null(), 0) }; }
}

impl Panel for Fonts {
    fn draw(&self, dc: HDC, w: i32, h: i32) {
        let c = pal();
        let (l, row, now) = (self.list(), self.p(ROW), self.at_name());
        unsafe {
            fill(dc, RECT { left: 0, top: 0, right: w, bottom: h }, c.bg);
            text(dc, title(), self.ui, self.r(20, 8, 380, 40), c.text, DT_CENTER);
            let keep = SaveDC(dc);
            IntersectClipRect(dc, l.left, l.top, l.right, l.bottom);
            for i in (self.top.get() / row) as usize..self.all.len() {
                let y = l.top + i as i32 * row - self.top.get();
                if y >= l.bottom { break; }
                let r = RECT { left: l.left, top: y, right: l.right - self.p(12), bottom: y + row };
                let on = now == Some(i);
                if on { round(dc, r, 6.0 * self.s, c.accent, 255, 0.0); } else if self.hot.get() == Some(Part::Row(i)) { round(dc, r, 6.0 * self.s, c.text, 16, 0.0); }
                let face = *self.faces.borrow_mut().entry(i).or_insert_with(|| Self::face(&self.all[i], 15.0 * self.s, 400, false) as isize);
                text(dc, &self.all[i], self.ui, RECT { left: r.left + self.p(10), right: r.left + self.p(200), ..r }, if on { on_accent() } else { c.text }, DT_LEFT);
                text(dc, "AaBbCc 123", face as HFONT, RECT { left: r.left + self.p(208), right: r.right - self.p(8), ..r }, if on { on_accent() } else { c.dim }, DT_LEFT);
            }
            RestoreDC(dc, keep);
            if let Some(t) = self.thumb() { round(dc, t, 4.0 * self.s, c.text, if self.hot.get() == Some(Part::Thumb) { 120 } else { 70 }, 0.0); }
            let f = self.font.borrow();
            if let Some(size) = f.size {
                for (part, label, on) in [(Part::Less, "\u{2212}", false), (Part::More, "+", false), (Part::Bold, "B", f.bold), (Part::Italic, "I", f.italic)] {
                    let r = self.rect(part);
                    round(dc, r, 8.0 * self.s, if on { c.accent } else { mix(c.bg, c.text, 0.12) }, 255, 0.0);
                    if self.hot.get() == Some(part) { round(dc, r, 8.0 * self.s, c.text, 22, 0.0); }
                    let face = Self::face(ui_face(), 14.0 * self.s, if part == Part::Bold { 700 } else { 400 }, part == Part::Italic);
                    text(dc, label, face, r, if on { on_accent() } else { c.text }, DT_CENTER);
                    DeleteObject(face);
                }
                text(dc, &size.to_string(), self.ui, self.r(50, 326, 104, 356), c.text, DT_CENTER);
                // the text as it will be, at most as tall as its place
                let face = Self::face(&f.name, (size as f32 * 4.0 / 3.0 * self.s).min(38.0 * self.s), if f.bold { 700 } else { 400 }, f.italic);
                text(dc, &f.name, face, self.r(20, 362, 380, 412), c.text, DT_LEFT);
                DeleteObject(face);
            }
            button(dc, self.rect(Part::Cancel), alert::cancel(), self.ui, false, self.hot.get() == Some(Part::Cancel));
            button(dc, self.rect(Part::Ok), "OK", self.ui, true, self.hot.get() == Some(Part::Ok));
        }
    }

    fn mouse(&self, h: HWND, what: Mouse, x: i32, y: i32) {
        match what {
            Mouse::Down | Mouse::Twice => {
                let Some(on) = self.at(x, y) else { return };
                let from = self.thumb().filter(|t| y >= t.top && y < t.bottom).map_or_else(|| self.thumb().map_or(0, |t| (t.bottom - t.top) / 2), |t| y - t.top);
                self.held.set(Some((on, from)));
                match on {
                    Part::Row(i) => { self.pick(h, i); if what == Mouse::Twice { self.done.set(Some(true)); } }
                    Part::Thumb => self.mouse(h, Mouse::Move, x, y),
                    Part::Less | Part::More => { let mut f = self.font.borrow_mut(); f.size = f.size.map(|s| step(s, on == Part::More)); }
                    Part::Bold => { let mut f = self.font.borrow_mut(); f.bold = !f.bold; }
                    Part::Italic => { let mut f = self.font.borrow_mut(); f.italic = !f.italic; }
                    Part::Cancel | Part::Ok => {}
                }
            }
            Mouse::Move => {
                if let (Some((Part::Thumb, from)), Some(t)) = (self.held.get(), self.thumb()) {
                    let l = self.list();
                    let room = (l.bottom - l.top - (t.bottom - t.top)).max(1);
                    self.top.set((y - from - l.top).clamp(0, room) * self.most() / room);
                } else {
                    let on = self.at(x, y);
                    if self.hot.replace(on) == on { return; }
                }
            }
            Mouse::Up => match self.held.take() {
                Some((p @ (Part::Cancel | Part::Ok), _)) if self.at(x, y) == Some(p) => self.done.set(Some(p == Part::Ok)),
                _ => {}
            },
            Mouse::Leave => self.hot.set(None),
            Mouse::Wheel(d) => self.top.set((self.top.get() - d * 3 * self.p(ROW) / 120).clamp(0, self.most())),
        }
        self.redraw(h);
    }

    fn key(&self, h: HWND, vk: u16, _: bool) -> bool {
        let (i, l) = (self.at_name().unwrap_or(0), self.list());
        let page = ((l.bottom - l.top) / self.p(ROW)).max(1) as usize;
        match vk {
            VK_RETURN => self.done.set(Some(true)),
            VK_ESCAPE => self.done.set(Some(false)),
            VK_DOWN => self.pick(h, i + 1),
            VK_UP => self.pick(h, i.saturating_sub(1)),
            VK_NEXT => self.pick(h, i + page),
            VK_PRIOR => self.pick(h, i.saturating_sub(page)),
            VK_HOME => self.pick(h, 0),
            VK_END => self.pick(h, usize::MAX),
            _ => return false,
        }
        true
    }

    fn typed(&self, h: HWND, c: char) {
        if c.is_control() { return; }
        let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() };
        let i = {
            let mut a = self.ahead.borrow_mut();
            if now - a.1 > 900 { a.0.clear(); }
            a.0.extend(c.to_lowercase());
            a.1 = now;
            self.all.iter().position(|n| n.to_lowercase().starts_with(&a.0))
        };
        if let Some(i) = i { self.pick(h, i); }
    }

    fn grip(&self, x: i32, y: i32) -> bool { self.at(x, y).is_none() && !has(&self.list(), x, y) }

    fn done(&self) -> Option<bool> { self.done.get() }
}

fn title() -> &'static str {
    t!("Шрифты", "Fonts", ar: "الخطوط", ja: "フォント", pt: "Fontes", zh: "字体", es: "Fuentes", de: "Schriften", fr: "Polices", tr: "Yazı tipleri", tw: "字型", ko: "서체", uk: "Шрифти", pl: "Czcionki", cs: "Písma")
}

/// Asks for a font, beginning with `start`. None when it was cancelled.
pub fn ask(owner: HWND, start: Font) -> Option<Font> {
    let (taken, p) = frame::modal(owner, title(), SIZE, |s| Fonts::new(start, s))?;
    let font = p.font.borrow().clone();
    (taken && !font.name.is_empty()).then_some(font)
}

pub fn preview(start: Font, s: f32) -> (Vec<u32>, i32, i32) { frame::preview(SIZE, s, |s| Fonts::new(start, s)) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_size_goes_through_the_usual_ones() {
        assert_eq!((step(11, true), step(11, false), step(15, true), step(15, false)), (12, 10, 16, 14));
        assert_eq!((step(72, true), step(8, false), step(100, true)), (72, 8, 100));
    }

    #[test]
    fn this_computer_has_fonts() {
        let all = families();
        assert!(all.iter().any(|n| n == "Segoe UI" || n == "Arial") && all.iter().all(|n| !n.starts_with('@')));
    }
}
