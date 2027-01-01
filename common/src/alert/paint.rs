//! Draws an alert: the glass, its sign, the texts and the capsules.
use super::{Alert, Layout, Rc, Text, sign};
use crate::glass::screen::{Backdrop, Place};
use crate::style::{BAD, Curve, argb_u8, coverage, mac_light, mix, on_accent, pal, rgb, style, ui_face};
use std::ptr::null_mut;
use windows_sys::Win32::{Foundation::RECT, Graphics::{Gdi::*, GdiPlus::*}, UI::WindowsAndMessaging::{DI_NORMAL, DrawIconEx, HICON}};

const RADIUS: f32 = 26.0;
/// How much of the ground of the style lies over the glass: an alert has to be read, whatever is behind it.
const GROUND: f32 = 0.74;

pub(super) fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

/// The fonts of the texts, made once per alert.
pub(super) struct Fonts([HFONT; 4]);

impl Fonts {
    pub fn new(scale: f32) -> Self {
        let face = wide(ui_face());
        Self([(15.0, 700), (13.0, 400), (13.0, 600), (11.5, 400)].map(|(size, weight)| unsafe {
            CreateFontW(-(size * scale).round() as i32, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, ANTIALIASED_QUALITY as u32, 0, face.as_ptr())
        }))
    }

    fn of(&self, kind: Text) -> HFONT {
        self.0[match kind { Text::Heading => 0, Text::Body => 1, Text::Label => 2, Text::Note => 3 }]
    }

    pub fn measure(&self, dc: HDC, text: &str, kind: Text, w: i32) -> (i32, i32) {
        let mut r = RECT { right: w.max(1), ..Default::default() };
        let flags = DT_CALCRECT | DT_NOPREFIX | if w > 0 { DT_WORDBREAK | DT_EDITCONTROL } else { DT_SINGLELINE };
        unsafe {
            let old = SelectObject(dc, self.of(kind));
            DrawTextW(dc, wide(text).as_ptr(), -1, &mut r, flags);
            SelectObject(dc, old);
        }
        (r.right, r.bottom)
    }

    fn draw(&self, dc: HDC, text: &str, kind: Text, r: Rc, ink: u32, flags: u32) {
        if text.is_empty() { return; }
        let mut rc = RECT { left: r.l, top: r.t, right: r.r, bottom: r.b };
        let rtl = if crate::lang!() == crate::Lang::Ar { DT_RTLREADING | if flags & DT_CENTER == 0 { DT_RIGHT } else { 0 } } else { 0 };
        unsafe {
            let old = SelectObject(dc, self.of(kind));
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, ink);
            DrawTextW(dc, wide(text).as_ptr(), -1, &mut rc, flags | DT_NOPREFIX | rtl);
            SelectObject(dc, old);
        }
    }
}

impl Drop for Fonts {
    fn drop(&mut self) { for f in self.0 { unsafe { DeleteObject(f) }; } }
}

/// What changes while an alert is up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Look {
    pub hot: usize,     // the button under the pointer, NONE for none
    pub down: usize,    // the one held
    pub focus: usize,   // the one Enter presses; the check box comes after the buttons
    pub ring: bool,     // the keyboard was used: show where it is
    pub checked: bool,
}

pub(super) const NONE: usize = usize::MAX;

/// The card's ground at a place on the screen, premultiplied: glass where there is a picture of what is behind.
pub(super) fn ground(behind: Option<&Backdrop>, (x, y, w, h): (i32, i32, i32, i32), scale: f32) -> Vec<u32> {
    let radius = if style().square() { 0.0 } else { RADIUS * scale };
    let c = pal().bg;
    let bg = [c & 255, c >> 8 & 255, c >> 16 & 255]; // red, green, blue of a COLORREF
    if let Some(mut px) = behind.map(|b| b.pane(Place { x, y, w, h, radius: radius.round() as i32 }, scale, true)).filter(|p| p.len() == (w * h) as usize) {
        for p in &mut px {
            let a = *p >> 24;
            let k = |s: u32, g: u32| (((*p >> s & 255) as f32 * (1.0 - GROUND) + (g * a) as f32 / 255.0 * GROUND).round() as u32).min(a) << s;
            *p = a << 24 | k(16, bg[0]) | k(8, bg[1]) | k(0, bg[2]);
        }
        return px;
    }
    let curve = Curve::new(w as f32, h as f32, radius);
    let line = if mac_light() { 0.55 } else { 0.24 };
    let mut px = vec![0; (w * h) as usize];
    for (i, p) in px.iter_mut().enumerate() {
        let d = curve.distance((i as i32 % w) as f32 + 0.5, (i as i32 / w) as f32 + 0.5);
        let (a, l) = (coverage(d), line * (-((d + 0.6) / 0.75).powi(2)).exp());
        let k = |g: u32| ((g as f32 + (255.0 - g as f32) * l) * a).round() as u32;
        *p = ((a * 255.0).round() as u32) << 24 | k(bg[0]) << 16 | k(bg[1]) << 8 | k(bg[2]);
    }
    px
}

unsafe fn capsule(g: *mut GpGraphics, r: Rc, radius: f32, color: u32, alpha: u8, ring: f32) {
    unsafe { crate::shape::round_on(g, RECT { left: r.l, top: r.t, right: r.r, bottom: r.b }, radius, color, alpha, ring) };
}

/// Draws all of it over the ground that is in `dc`. GDI leaves the alpha of what it touches at 0: the caller puts it right.
pub(super) fn draw(dc: HDC, a: &Alert, lo: &Layout, fonts: &Fonts, icon: HICON, look: Look, scale: f32) {
    let c = pal();
    let light = mac_light();
    let grey = if light { 0 } else { rgb(255, 255, 255) };
    unsafe {
        let mut g = null_mut::<GpGraphics>();
        GdipCreateFromHDC(dc, &mut g);
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        if !icon.is_null() { DrawIconEx(dc, lo.icon.l, lo.icon.t, icon, lo.icon.w(), lo.icon.h(), 0, null_mut(), DI_NORMAL); }
        sign::draw(g, dc, lo.icon, a.sign);
        let middle = if super::centered(a) { DT_CENTER } else { 0 };
        fonts.draw(dc, &a.heading, Text::Heading, lo.heading, c.text, DT_CENTER | DT_WORDBREAK | DT_EDITCONTROL);
        let soft = if light { mix(c.text, c.bg, 0.18) } else { mix(c.text, c.bg, 0.12) };
        fonts.draw(dc, &a.body, Text::Body, lo.body, soft, middle | DT_WORDBREAK | DT_EDITCONTROL | DT_END_ELLIPSIS);
        let round = |r: Rc| if style().square() { 0.0 } else { (r.h() as f32 / 2.0).min(16.0 * scale) };
        if let Some(done) = a.progress {
            capsule(g, lo.bar, 99.0 * scale, grey, if light { 30 } else { 46 }, 0.0);
            let w = (lo.bar.w() as f32 * done.clamp(0.0, 1.0)) as i32;
            if w > 0 { capsule(g, Rc { r: lo.bar.l + w.max(lo.bar.h()), ..lo.bar }, 99.0 * scale, c.accent, 255, 0.0); }
        }
        if let Some(s) = &a.check {
            let side = (16.0 * scale).round() as i32;
            let r = Rc { l: lo.check.l, t: lo.check.t + (scale * 1.0) as i32, r: lo.check.l + side, b: lo.check.t + (scale * 1.0) as i32 + side };
            if look.checked { capsule(g, r, 5.0 * scale, c.accent, 255, 0.0); } else { capsule(g, r, 5.0 * scale, grey, if light { 34 } else { 52 }, 0.0); }
            if look.checked {
                let mut pen = null_mut();
                GdipCreatePen1(argb_u8(on_accent(), 255), 1.8 * scale, UnitPixel, &mut pen);
                let at = |x: f32, y: f32| PointF { X: r.l as f32 + side as f32 * x, Y: r.t as f32 + side as f32 * y };
                GdipDrawLines(g, pen, [at(0.24, 0.53), at(0.43, 0.72), at(0.77, 0.30)].as_ptr(), 3);
                GdipDeletePen(pen);
            }
            if look.ring && look.focus == a.buttons.len() { capsule(g, r, 5.0 * scale, c.accent, 150, 3.0 * scale); }
            fonts.draw(dc, s, Text::Body, Rc { l: r.r + (10.0 * scale) as i32, ..lo.check }, c.text, DT_WORDBREAK | DT_EDITCONTROL);
        }
        for (i, (b, &r)) in a.buttons.iter().zip(&lo.buttons).enumerate() {
            let main = b.id == a.default;
            let push = if look.down == i && look.hot == i { 46u8 } else if look.hot == i { 18 } else { 0 };
            let (fill, ink) = if main && b.danger { (BAD, rgb(255, 255, 255)) } else if main { (c.accent, on_accent()) } else { (grey, if b.danger { BAD } else { c.text }) };
            if main {
                capsule(g, r, round(r), fill, 255, 0.0);
                if push > 0 { capsule(g, r, round(r), if look.down == i { 0 } else { rgb(255, 255, 255) }, push, 0.0); }
            } else {
                capsule(g, r, round(r), fill, (if light { 20 } else { 34 }) + push, 0.0);
            }
            if look.ring && look.focus == i {
                let o = (2.0 * scale) as i32;
                capsule(g, Rc { l: r.l - o, t: r.t - o, r: r.r + o, b: r.b + o }, round(r) + o as f32, c.accent, 150, 3.0 * scale);
            }
            GdipFlush(g, FlushIntentionSync);
            let side = (12.0 * scale) as i32;
            let inner = Rc { l: r.l + side, r: r.r - side, ..r };
            let high = fonts.measure(dc, &b.label, Text::Label, inner.w()).1;
            let note = if b.note.is_empty() { 0 } else { (2.0 * scale) as i32 + fonts.measure(dc, &b.note, Text::Note, inner.w()).1 };
            let top = r.t + (r.h() - high - note) / 2;
            fonts.draw(dc, &b.label, Text::Label, Rc { t: top, b: top + high, ..inner }, ink, DT_CENTER | DT_WORDBREAK | DT_EDITCONTROL);
            fonts.draw(dc, &b.note, Text::Note, Rc { t: top + high + (2.0 * scale) as i32, ..inner }, if main { mix(ink, fill, 0.2) } else { c.dim }, DT_CENTER | DT_WORDBREAK | DT_EDITCONTROL);
        }
        GdipDeleteGraphics(g);
        GdiFlush();
    }
}

/// The room around the card its shadow falls in.
pub(super) fn margin(scale: f32) -> i32 { (34.0 * scale).round() as i32 }

/// Lays the card (`w` x `h`) with a soft shadow into the picture of the window, which has the margin all around.
pub(super) fn compose(out: &mut [u32], card: &[u32], (w, h): (i32, i32), scale: f32) {
    let m = margin(scale);
    let full = w + 2 * m;
    let curve = Curve::new(w as f32, h as f32, if style().square() { 0.0 } else { RADIUS * scale });
    let (soft, down) = (15.0 * scale, 8.0 * scale);
    for (i, p) in out.iter_mut().enumerate() {
        let (x, y) = (i as i32 % full - m, i as i32 / full - m);
        let inside = x >= 0 && x < w && y >= 0 && y < h;
        let c = if inside { card[(y * w + x) as usize] } else { 0 };
        let a = c >> 24;
        if a == 255 { *p = c; continue; }
        let d = curve.distance(x as f32 + 0.5, y as f32 + 0.5 - down).max(0.0);
        let shade = (0.34 * (-(d / soft).powi(2)).exp() * 255.0) as u32;
        *p = c + ((shade * (255 - a) / 255) << 24);
    }
}
