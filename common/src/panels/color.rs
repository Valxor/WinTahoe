//! The colour panel: a field of strength and light, the hues, some colours to begin with and the number of the colour.
//! Colours are COLORREFs (0x00BBGGRR), as Windows' own dialog gives them.
use super::frame::{self, Mouse, Panel, button, field, fill, has, text};
use crate::{alert, shape::round, style::{pal, rgb, ui_face}, t};
use std::cell::{Cell, RefCell};
use windows_sys::Win32::{Foundation::{HWND, RECT}, Graphics::Gdi::*, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::SetWindowTextW}};

const SIZE: (i32, i32) = (300, 390);
/// Those of Apple's palette, and greys.
const READY: [u32; 16] = [
    rgb(255, 69, 58), rgb(255, 159, 10), rgb(255, 214, 10), rgb(48, 209, 88), rgb(102, 212, 207), rgb(10, 132, 255), rgb(94, 92, 230), rgb(191, 90, 242),
    rgb(255, 55, 95), rgb(172, 142, 104), rgb(255, 255, 255), rgb(199, 199, 204), rgb(142, 142, 147), rgb(72, 72, 74), rgb(28, 28, 30), rgb(0, 0, 0),
];

/// Hue 0 to 360, strength and light 0 to 1.
fn to_hsv(c: u32) -> [f32; 3] {
    let [r, g, b] = [c & 255, c >> 8 & 255, c >> 16 & 255].map(|v| v as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = if d == 0.0 { 0.0 } else if max == r { ((g - b) / d).rem_euclid(6.0) } else if max == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    [h * 60.0, if max == 0.0 { 0.0 } else { d / max }, max]
}

fn from_hsv([h, s, v]: [f32; 3]) -> u32 {
    let k = |n: f32| { let k = (n + h / 60.0).rem_euclid(6.0); ((v - v * s * k.min(4.0 - k).clamp(0.0, 1.0)) * 255.0).round() as u8 };
    rgb(k(5.0), k(3.0), k(1.0))
}

fn hex(c: u32) -> String { format!("#{:02X}{:02X}{:02X}", c & 255, c >> 8 & 255, c >> 16 & 255) }

/// "#0A84FF", "0a84ff" or "fff".
fn of_hex(s: &str) -> Option<u32> {
    let s = s.trim().trim_start_matches('#');
    if !s.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
    let n = u32::from_str_radix(s, 16).ok()?;
    let b = |v: u32| (v & 255) as u8;
    match s.len() { 6 => Some(rgb(b(n >> 16), b(n >> 8), b(n))), 3 => Some(rgb((n >> 8 & 15) as u8 * 17, (n >> 4 & 15) as u8 * 17, (n & 15) as u8 * 17)), _ => None }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part { Square, Hue, Ready(usize), Cancel, Ok }

struct Colors {
    s: f32,
    font: HFONT,
    hsv: Cell<[f32; 3]>,
    held: Cell<Option<Part>>,
    hot: Cell<Option<Part>>,
    edit: Cell<isize>,
    own: Cell<bool>, // the number is being written by us, not typed
    done: Cell<Option<bool>>,
    field: RefCell<(f32, Vec<u32>)>, // the hue and its picture
}

impl Drop for Colors { fn drop(&mut self) { unsafe { DeleteObject(self.font) }; } }

impl Colors {
    fn new(start: u32, s: f32) -> Self {
        let font = unsafe { CreateFontW(-(13.0 * s).round() as i32, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, frame::wide(ui_face()).as_ptr()) };
        Self { s, font, hsv: Cell::new(to_hsv(start)), held: Cell::default(), hot: Cell::default(), edit: Cell::default(), own: Cell::default(), done: Cell::default(), field: RefCell::new((-1.0, vec![])) }
    }

    fn r(&self, l: i32, t: i32, r: i32, b: i32) -> RECT { let p = |n: i32| (n as f32 * self.s).round() as i32; RECT { left: p(l), top: p(t), right: p(r), bottom: p(b) } }

    fn rect(&self, part: Part) -> RECT {
        match part {
            Part::Square => self.r(18, 18, 282, 178),
            Part::Hue => self.r(18, 192, 282, 208),
            Part::Ready(i) => { let (x, y) = (18 + (i as i32 % 8) * 34, 224 + (i as i32 / 8) * 32); self.r(x, y, x + 26, y + 26) }
            Part::Cancel => self.r(18, 342, 146, 374),
            Part::Ok => self.r(154, 342, 282, 374),
        }
    }

    fn at(&self, x: i32, y: i32) -> Option<Part> {
        [Part::Square, Part::Hue, Part::Cancel, Part::Ok].into_iter().chain((0..READY.len()).map(Part::Ready)).find(|&p| has(&self.rect(p), x, y))
    }

    fn set(&self, h: HWND, hsv: [f32; 3], number: bool) {
        self.hsv.set(hsv);
        if number && self.edit.get() != 0 {
            self.own.set(true);
            unsafe { SetWindowTextW(self.edit.get() as HWND, frame::wide(&hex(from_hsv(hsv))).as_ptr()) };
        }
        unsafe { InvalidateRect(h, std::ptr::null(), 0) };
    }

    fn drag(&self, h: HWND, part: Part, x: i32, y: i32) {
        let r = self.rect(part);
        let k = |v: i32, a: i32, b: i32| ((v - a) as f32 / (b - a) as f32).clamp(0.0, 1.0);
        let [hue, s, v] = self.hsv.get();
        match part {
            Part::Square => self.set(h, [hue, k(x, r.left, r.right), 1.0 - k(y, r.top, r.bottom)], true),
            Part::Hue => self.set(h, [k(x, r.left, r.right) * 359.9, s, v], true),
            _ => {}
        }
    }
}

/// A picture of `at(x, y)` (0 to 1 each) in `r`.
unsafe fn paint(dc: HDC, r: RECT, px: &[u32]) {
    let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: r.right - r.left, biHeight: r.top - r.bottom, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
    unsafe { SetDIBitsToDevice(dc, r.left, r.top, (r.right - r.left) as u32, (r.bottom - r.top) as u32, 0, 0, 0, (r.bottom - r.top) as u32, px.as_ptr().cast(), &bi, DIB_RGB_COLORS) };
}

fn swap(c: u32) -> u32 { (c & 255) << 16 | c & 0xFF00 | c >> 16 & 255 } // COLORREF to the order of a picture

impl Panel for Colors {
    fn start(&self, h: HWND) {
        let e = unsafe { frame::edit(h, self.font, self.r(66, 302, 180, 320), &hex(from_hsv(self.hsv.get()))) };
        self.edit.set(e as isize);
    }

    fn draw(&self, dc: HDC, w: i32, h: i32) {
        let c = pal();
        let [hue, s, v] = self.hsv.get();
        let now = from_hsv([hue, s, v]);
        unsafe {
            fill(dc, RECT { left: 0, top: 0, right: w, bottom: h }, c.bg);
            let r = self.rect(Part::Square);
            let (rw, rh) = (r.right - r.left, r.bottom - r.top);
            let mut f = self.field.borrow_mut();
            if f.0 != hue { *f = (hue, (0..rw * rh).map(|i| swap(from_hsv([hue, (i % rw) as f32 / (rw - 1) as f32, 1.0 - (i / rw) as f32 / (rh - 1) as f32]))).collect()); }
            paint(dc, r, &f.1);
            let q = self.rect(Part::Hue);
            let (qw, qh) = (q.right - q.left, q.bottom - q.top);
            paint(dc, q, &(0..qw * qh).map(|i| swap(from_hsv([(i % qw) as f32 / qw as f32 * 360.0, 1.0, 1.0]))).collect::<Vec<_>>());
            // the corners of both, by a thick line in the colour of the ground around them
            for (r, rad) in [(r, 10.0), (q, 8.0)] {
                let o = (6.0 * self.s) as i32;
                let keep = SaveDC(dc);
                IntersectClipRect(dc, r.left, r.top, r.right, r.bottom);
                round(dc, RECT { left: r.left - o, top: r.top - o, right: r.right + o, bottom: r.bottom + o }, rad * self.s + o as f32, c.bg, 255, o as f32);
                RestoreDC(dc, keep);
            }
            let ring = |x: i32, y: i32, rad: f32, color: u32| {
                let d = (rad * self.s) as i32;
                let b = RECT { left: x - d, top: y - d, right: x + d, bottom: y + d };
                round(dc, b, d as f32, color, 255, 0.0);
                round(dc, b, d as f32, rgb(255, 255, 255), 255, 2.5 * self.s);
                round(dc, RECT { left: b.left - 1, top: b.top - 1, right: b.right + 1, bottom: b.bottom + 1 }, d as f32 + 1.0, 0, 70, 1.0);
            };
            ring(r.left + (s * rw as f32) as i32, r.top + ((1.0 - v) * rh as f32) as i32, 8.0, now);
            ring(q.left + (hue / 360.0 * qw as f32) as i32, (q.top + q.bottom) / 2, 9.0, from_hsv([hue, 1.0, 1.0]));
            for (i, &color) in READY.iter().enumerate() {
                let r = self.rect(Part::Ready(i));
                round(dc, r, 13.0 * self.s, color, 255, 0.0);
                if color == now { round(dc, r, 13.0 * self.s, c.accent, 255, 2.5 * self.s); } else { round(dc, r, 13.0 * self.s, c.text, if self.hot.get() == Some(Part::Ready(i)) { 130 } else { 40 }, 1.0); }
            }
            round(dc, self.r(18, 296, 46, 324), 7.0 * self.s, now, 255, 0.0);
            round(dc, self.r(18, 296, 46, 324), 7.0 * self.s, c.text, 40, 1.0);
            round(dc, self.r(56, 296, 190, 326), 7.0 * self.s, field(), 255, 0.0);
            round(dc, self.r(56, 296, 190, 326), 7.0 * self.s, c.text, 36, 1.0);
            button(dc, self.rect(Part::Cancel), alert::cancel(), self.font, false, self.hot.get() == Some(Part::Cancel));
            button(dc, self.rect(Part::Ok), "OK", self.font, true, self.hot.get() == Some(Part::Ok));
            if self.edit.get() == 0 { text(dc, &hex(now), self.font, self.r(66, 296, 180, 326), c.text, DT_LEFT); } // a picture has no field
        }
    }

    fn mouse(&self, h: HWND, what: Mouse, x: i32, y: i32) {
        match what {
            Mouse::Down | Mouse::Twice => {
                unsafe { SetFocus(h) };
                let on = self.at(x, y);
                self.held.set(on);
                match on {
                    Some(Part::Ready(i)) => { self.set(h, to_hsv(READY[i]), true); if what == Mouse::Twice { self.done.set(Some(true)); } }
                    Some(p) => self.drag(h, p, x, y),
                    None => {}
                }
            }
            Mouse::Move => {
                if let Some(p) = self.held.get() { self.drag(h, p, x, y); }
                let on = self.at(x, y);
                if self.hot.replace(on) != on { unsafe { InvalidateRect(h, std::ptr::null(), 0) }; }
            }
            Mouse::Up => match self.held.take() {
                Some(Part::Cancel) if self.at(x, y) == Some(Part::Cancel) => self.done.set(Some(false)),
                Some(Part::Ok) if self.at(x, y) == Some(Part::Ok) => self.done.set(Some(true)),
                _ => {}
            },
            Mouse::Leave => { self.hot.set(None); unsafe { InvalidateRect(h, std::ptr::null(), 0) }; }
            Mouse::Wheel(_) => {}
        }
    }

    fn key(&self, h: HWND, vk: u16, in_field: bool) -> bool {
        let [hue, s, v] = self.hsv.get();
        match vk {
            VK_RETURN => self.done.set(Some(true)),
            VK_ESCAPE => self.done.set(Some(false)),
            VK_TAB => unsafe { SetFocus(if in_field { h } else { self.edit.get() as HWND }); },
            _ if in_field => return false,
            VK_LEFT => self.set(h, [hue, (s - 0.02).max(0.0), v], true),
            VK_RIGHT => self.set(h, [hue, (s + 0.02).min(1.0), v], true),
            VK_UP => self.set(h, [hue, s, (v + 0.02).min(1.0)], true),
            VK_DOWN => self.set(h, [hue, s, (v - 0.02).max(0.0)], true),
            VK_PRIOR => self.set(h, [(hue + 5.0) % 360.0, s, v], true),
            VK_NEXT => self.set(h, [(hue + 355.0) % 360.0, s, v], true),
            _ => return false,
        }
        true
    }

    fn changed(&self, h: HWND) {
        if self.own.take() { return; }
        if let Some(c) = of_hex(&unsafe { frame::value(self.edit.get() as HWND) }) { self.set(h, to_hsv(c), false); }
    }

    fn grip(&self, x: i32, y: i32) -> bool { self.at(x, y).is_none() }

    fn done(&self) -> Option<bool> { self.done.get() }
}

fn title() -> &'static str {
    t!("Цвета", "Colors", ar: "الألوان", ja: "カラー", pt: "Cores", zh: "颜色", es: "Colores", de: "Farben", fr: "Couleurs", tr: "Renkler", tw: "顏色", ko: "색상", uk: "Кольори", pl: "Kolory", cs: "Barvy")
}

/// Asks for a colour, beginning with `start`. None when it was cancelled.
pub fn ask(owner: HWND, start: u32) -> Option<u32> {
    let (taken, p) = frame::modal(owner, title(), SIZE, |s| Colors::new(start, s))?;
    taken.then(|| from_hsv(p.hsv.get()))
}

pub fn preview(start: u32, s: f32) -> (Vec<u32>, i32, i32) { frame::preview(SIZE, s, |s| Colors::new(start, s)) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_survives_the_way_there_and_back() {
        for c in READY.into_iter().chain([rgb(1, 2, 3), rgb(250, 128, 7), rgb(12, 200, 90)]) { assert_eq!(from_hsv(to_hsv(c)), c, "{}", hex(c)); }
    }

    #[test]
    fn the_number_is_read_in_both_lengths() {
        assert_eq!(of_hex(" #0A84ff"), Some(rgb(10, 132, 255)));
        assert_eq!(of_hex("f80"), Some(rgb(255, 136, 0)));
        assert_eq!((of_hex(""), of_hex("12345"), of_hex("xyzxyz")), (None, None, None));
        assert_eq!(hex(rgb(10, 132, 255)), "#0A84FF");
    }
}
