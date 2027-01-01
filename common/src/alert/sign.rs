//! The picture at the top of an alert: what kind of message it is, as a rounded square (a triangle for a warning, an octagon
//! for an error, as on a Mac). Only what is about a program itself shows that program.
use super::Rc;
use crate::style::{BAD, GOOD, WARN, argb_u8, icon_face_for, mix, rgb, ui_face};
use std::ptr::null_mut;
use windows_sys::Win32::{Foundation::RECT, Graphics::{Gdi::*, GdiPlus::*}};

const WHITE: u32 = rgb(255, 255, 255);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sign {
    /// The program's own icon.
    App,
    /// Another icon of the program, by its resource number.
    Picture(u16),
    Info,
    Question,
    Done,
    Caution,
    Stop,
    /// What the alert is about: a character of the icon font on a colour.
    Glyph(char, u32),
}

impl Sign {
    pub const POWER: Sign = Sign::Glyph('\u{E7E8}', rgb(255, 69, 58));
    pub const DELETE: Sign = Sign::Glyph('\u{E74D}', rgb(255, 69, 58));
    pub const REMINDER: Sign = Sign::Glyph('\u{EA8F}', rgb(255, 149, 0));
}

unsafe fn add(path: *mut GpPath, r: Rc, points: &[(f32, f32)]) {
    let (x, y, s) = (r.l as f32, r.t as f32, r.w() as f32);
    let v: Vec<PointF> = points.iter().map(|p| PointF { X: x + p.0 * s, Y: y + p.1 * s }).collect();
    unsafe { GdipAddPathPolygon(path, v.as_ptr(), v.len() as i32) };
}

/// A shape in `color`, lighter at its top; `round` is how much its corners are rounded, in parts of its size.
unsafe fn shape(g: *mut GpGraphics, r: Rc, color: u32, round: f32, points: &[(f32, f32)]) {
    let s = r.w() as f32;
    unsafe {
        let mut path = null_mut();
        GdipCreatePath(FillModeAlternate, &mut path);
        add(path, r, points);
        let (from, to) = (PointF { X: 0.0, Y: r.t as f32 - 1.0 }, PointF { X: 0.0, Y: r.b as f32 + 1.0 });
        let mut fill = null_mut();
        GdipCreateLineBrush(&from, &to, argb_u8(mix(color, WHITE, 0.22), 255), argb_u8(mix(color, 0, 0.06), 255), WrapModeTileFlipXY, &mut fill);
        let mut pen = null_mut();
        GdipCreatePen2(fill.cast(), s * round * 2.0, UnitPixel, &mut pen);
        GdipSetPenLineJoin(pen, LineJoinRound);
        GdipDrawPath(g, pen, path);
        GdipFillPath(g, fill.cast(), path);
        GdipDeletePen(pen);
        GdipDeleteBrush(fill.cast());
        GdipDeletePath(path);
    }
}

/// The outline of a macOS icon.
fn square() -> Vec<(f32, f32)> {
    (0..128).map(|i| {
        let (s, c) = (i as f32 / 128.0 * std::f32::consts::TAU).sin_cos();
        let to = |v: f32| 0.5 + 0.48 * v.signum() * v.abs().powf(0.4);
        (to(c), to(s))
    }).collect()
}

/// A bar and a dot, in parts of the size: "!" with the bar above, "i" with the dot above.
unsafe fn bar_and_dot(g: *mut GpGraphics, r: Rc, ink: u32, top: f32, dot_first: bool) {
    let (x, y, s) = (r.l as f32, r.t as f32, r.w() as f32);
    let (bar, dot) = if dot_first { (top + 0.17, top) } else { (top, top + 0.335) };
    unsafe {
        let mut fill = null_mut();
        GdipCreateSolidFill(argb_u8(ink, 255), &mut fill);
        let (w, d) = (0.092 * s, 0.112 * s);
        let (bx, by, bh) = (x + s / 2.0 - w / 2.0, y + bar * s, 0.285 * s);
        GdipFillEllipse(g, fill.cast(), bx, by, w, w);
        GdipFillRectangle(g, fill.cast(), bx, by + w / 2.0, w, bh - w);
        GdipFillEllipse(g, fill.cast(), bx, by + bh - w, w, w);
        GdipFillEllipse(g, fill.cast(), x + s / 2.0 - d / 2.0, y + dot * s, d, d);
        GdipDeleteBrush(fill.cast());
    }
}

unsafe fn letter(g: *mut GpGraphics, dc: HDC, r: Rc, text: &str, face: &str, part: f32, weight: i32) {
    unsafe {
        GdipFlush(g, FlushIntentionSync);
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let font = CreateFontW(-(r.h() as f32 * part).round() as i32, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, ANTIALIASED_QUALITY as u32, 0, wide(face).as_ptr());
        let old = SelectObject(dc, font);
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextColor(dc, WHITE);
        DrawTextW(dc, wide(text).as_ptr(), -1, &mut RECT { left: r.l, top: r.t, right: r.r, bottom: r.b }, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(dc, old);
        DeleteObject(font);
    }
}

/// Draws the sign into `r`. Nothing for an icon: the caller has it.
pub(crate) unsafe fn draw(g: *mut GpGraphics, dc: HDC, r: Rc, sign: Sign) {
    let blue = rgb(10, 132, 255);
    unsafe {
        match sign {
            Sign::App | Sign::Picture(_) => {}
            Sign::Info => { shape(g, r, blue, 0.0, &square()); bar_and_dot(g, r, WHITE, 0.27, true); }
            Sign::Question => { shape(g, r, rgb(94, 92, 230), 0.0, &square()); letter(g, dc, r, "?", ui_face(), 0.66, 700); }
            Sign::Done => { shape(g, r, mix(GOOD, 0, 0.12), 0.0, &square()); tick(g, r); }
            Sign::Caution => { shape(g, r, WARN, 0.08, &[(0.5, 0.15), (0.90, 0.84), (0.10, 0.84)]); bar_and_dot(g, r, rgb(44, 34, 0), 0.34, false); }
            Sign::Stop => {
                let (a, b) = (0.30, 0.70);
                shape(g, r, BAD, 0.02, &[(a, 0.04), (b, 0.04), (0.96, a), (0.96, b), (b, 0.96), (a, 0.96), (0.04, b), (0.04, a)]);
                bar_and_dot(g, r, WHITE, 0.27, false);
            }
            Sign::Glyph(c, color) => { shape(g, r, color, 0.0, &square()); letter(g, dc, r, &c.to_string(), icon_face_for(c), 0.52, 400); }
        }
    }
}

unsafe fn tick(g: *mut GpGraphics, r: Rc) {
    let at = |x: f32, y: f32| PointF { X: r.l as f32 + r.w() as f32 * x, Y: r.t as f32 + r.h() as f32 * y };
    unsafe {
        let mut pen = null_mut();
        GdipCreatePen1(argb_u8(WHITE, 255), r.w() as f32 * 0.095, UnitPixel, &mut pen);
        GdipSetPenLineJoin(pen, LineJoinRound);
        GdipSetPenStartCap(pen, LineCapRound);
        GdipSetPenEndCap(pen, LineCapRound);
        GdipDrawLines(g, pen, [at(0.28, 0.53), at(0.44, 0.69), at(0.73, 0.33)].as_ptr(), 3);
        GdipDeletePen(pen);
    }
}
