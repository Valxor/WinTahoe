//! Draws the panel.
use super::{Field, Part, Planner, size, texts};
use crate::{alert::{self, Rc, Sign}, panels::frame::{button, fill, text, wide}, power::plan, shape::round, style::{BAD, mix, on_accent, pal, ui_face}};
use std::ptr::null_mut;
use windows_sys::Win32::{Foundation::RECT, Globalization::GetLocaleInfoW, Graphics::{Gdi::*, GdiPlus::*}};

pub(super) fn fonts(s: f32) -> [HFONT; 3] {
    [(13.0, 400), (15.0, 600), (11.0, 400)].map(|(px, weight)| unsafe { CreateFontW(-(px * s).round() as i32, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, wide(ui_face()).as_ptr()) })
}

fn locale(id: u32, what: u32) -> String {
    let mut b = [0u16; 32];
    let n = unsafe { GetLocaleInfoW(id, what, b.as_mut_ptr(), 32) };
    String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize])
}

/// As Windows is set: 0 = Monday.
pub(super) fn first_weekday() -> i32 { locale(0x0400, 0x100C).parse().unwrap_or(0) } // LOCALE_IFIRSTDAYOFWEEK

impl Planner {
    fn hot(&self, p: Part) -> bool { self.hot.get() == Some(p) }

    pub(super) unsafe fn paint(&self, dc: HDC, w: i32, h: i32) {
        let c = pal();
        let [font, bold, small] = self.fonts;
        let wide_row = |t: i32, high: i32| self.r(16, t, super::WIDE - 16, t + high);
        unsafe {
            fill(dc, RECT { left: 0, top: 0, right: w, bottom: h }, c.bg);
            let mut g = null_mut();
            GdipCreateFromHDC(dc, &mut g);
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            let at = self.r((super::WIDE - 48) / 2, 16, (super::WIDE + 48) / 2, 64);
            let glyph = if self.restart { '\u{E777}' } else { '\u{E7E8}' };
            alert::draw_sign(g, dc, Rc { l: at.left, t: at.top, r: at.right, b: at.bottom }, Sign::Glyph(glyph, BAD));
            GdipDeleteGraphics(g);
            text(dc, texts::title(self.restart), bold, wide_row(70, 28), c.text, DT_CENTER);

            if self.restart { self.number(dc, Field::Every, texts::every(), 108); } else { self.month(dc); }
            let t = self.time_top();
            self.number(dc, Field::Hour, if self.restart { texts::from() } else { texts::time() }, t);
            text(dc, ":", font, self.r(228, t, 240, t + 32), c.text, DT_CENTER);

            let plan = self.plan();
            let mut y = t + 40;
            if self.restart && plan.is_some() { text(dc, texts::next(), small, wide_row(y, 18), c.dim, DT_CENTER); y += 18; }
            match plan {
                Some(p) => {
                    text(dc, &plan::text(p.at), font, wide_row(y, 20), c.text, DT_CENTER);
                    text(dc, &texts::left((p.at - (self.now)() + 59) / 60), small, wide_row(y + 20, 18), c.dim, DT_CENTER);
                }
                None => text(dc, &if self.restart { texts::hours() } else { texts::passed().into() }, font, wide_row(y + 6, 20), BAD, DT_CENTER),
            }
            if self.old.is_some() {
                let r = self.rect(Part::Off);
                button(dc, r, "", font, false, self.hot(Part::Off));
                text(dc, texts::off(self.restart), font, r, BAD, DT_CENTER);
            }
            button(dc, self.rect(Part::Cancel), alert::cancel(), font, false, self.hot(Part::Cancel));
            button(dc, self.rect(Part::Ok), texts::set(), font, plan.is_some(), plan.is_some() && self.hot(Part::Ok));
            debug_assert!(h >= self.p(size(self.restart, self.old.is_some()).1) - 1);
        }
    }

    /// A row: what it is, the box (two for a time) and the small arrows, which move the box that is chosen.
    unsafe fn number(&self, dc: HDC, f: Field, label: &str, t: i32) {
        let c = pal();
        let font = self.fonts[0];
        let one = |f: Field, value: String| {
            let (r, on) = (self.rect(Part::Box(f)), self.field.get() == f);
            unsafe {
                round(dc, r, 8.0 * self.s, if on { c.accent } else { mix(c.bg, c.text, 0.10) }, 255, 0.0);
                if self.hot(Part::Box(f)) && !on { round(dc, r, 8.0 * self.s, c.text, 18, 0.0); }
                text(dc, &value, font, r, if on { on_accent() } else { c.text }, DT_CENTER);
            }
        };
        unsafe { text(dc, label, font, self.r(25, t, if f == Field::Every { 206 } else { 178 }, t + 32), c.text, DT_LEFT) };
        let moved = if f == Field::Every {
            one(f, if self.every.get() == 0 { String::new() } else { self.every.get().to_string() });
            f
        } else {
            one(Field::Hour, format!("{:02}", self.hour.get()));
            one(Field::Minute, format!("{:02}", self.minute.get()));
            if self.field.get() == Field::Minute { Field::Minute } else { Field::Hour }
        };
        for (part, up) in [(Part::Up(moved), true), (Part::Down(moved), false)] { unsafe { self.arrow(dc, self.rect(part), if up { [(0.28, 0.66), (0.5, 0.38), (0.72, 0.66)] } else { [(0.28, 0.34), (0.5, 0.62), (0.72, 0.34)] }, self.hot(part), 255) }; }
    }

    /// A small arrow of two strokes.
    unsafe fn arrow(&self, dc: HDC, r: RECT, points: [(f32, f32); 3], hot: bool, alpha: u8) {
        let c = pal();
        let (w, h) = ((r.right - r.left) as f32, (r.bottom - r.top) as f32);
        unsafe {
            if hot { round(dc, r, 6.0 * self.s, c.text, 28, 0.0); }
            let (mut g, mut pen) = (null_mut(), null_mut());
            GdipCreateFromHDC(dc, &mut g);
            GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
            GdipCreatePen1(crate::style::argb_u8(c.text, alpha), 1.6 * self.s, UnitPixel, &mut pen);
            GdipSetPenStartCap(pen, LineCapRound);
            GdipSetPenEndCap(pen, LineCapRound);
            GdipSetPenLineJoin(pen, LineJoinRound);
            let v = points.map(|(x, y)| PointF { X: r.left as f32 + x * w, Y: r.top as f32 + y * h });
            GdipDrawLines(g, pen, v.as_ptr(), 3);
            GdipDeletePen(pen);
            GdipDeleteGraphics(g);
        }
    }

    unsafe fn month(&self, dc: HDC) {
        let c = pal();
        let [font, bold, small] = self.fonts;
        let ((y, m), today) = (self.month.get(), (self.now)().div_euclid(plan::DAY) * plan::DAY);
        unsafe {
            let name = plan::day_text(plan::at(y, m, 1, 0, 0), 8); // DATE_YEARMONTH
            let mut letters = name.chars();
            let name = letters.next().map_or(String::new(), |a| a.to_uppercase().chain(letters).collect());
            text(dc, &name, bold, self.r(25, 106, 246, 134), c.text, DT_LEFT);
            self.arrow(dc, self.rect(Part::Before), [(0.58, 0.30), (0.40, 0.5), (0.58, 0.70)], self.hot(Part::Before), if self.open(0) { 255 } else { 70 });
            self.arrow(dc, self.rect(Part::After), [(0.42, 0.30), (0.60, 0.5), (0.42, 0.70)], self.hot(Part::After), 255);
            for i in 0..7 {
                // LOCALE_SSHORTESTDAYNAME1 is Monday
                text(dc, &locale(crate::date_locale(), 0x60 + ((i + self.first) % 7) as u32), small, self.r(25 + i * 40, 136, 65 + i * 40, 156), c.dim, DT_CENTER);
            }
            for d in 1..=plan::month_days(y, m) {
                let (r, t) = (self.rect(Part::Day(d)), plan::at(y, m, d, 0, 0));
                let (half, cx, cy) = (self.p(14), (r.left + r.right) / 2, (r.top + r.bottom) / 2);
                let disc = RECT { left: cx - half, top: cy - half, right: cx + half, bottom: cy + half };
                let on = t == self.day.get();
                if on { round(dc, disc, half as f32, c.accent, 255, 0.0); } else if self.hot(Part::Day(d)) { round(dc, disc, half as f32, c.text, 24, 0.0); }
                let ink = if on { on_accent() } else if !self.open(d) { mix(c.bg, c.text, 0.35) } else if t == today { c.accent } else { c.text };
                text(dc, &d.to_string(), font, r, ink, DT_CENTER);
            }
        }
    }
}
