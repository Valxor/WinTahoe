//! The "Properties" window: where everything is and how it is drawn.
#![allow(unsafe_op_in_unsafe_fn)]
use super::{Win, facts::{Act, Line}, texts};
use crate::{details, folder_look, ui::{self, fill, mix, pal, sc}, *};
use windows_sys::Win32::Graphics::Gdi::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Hit { Close, More, Done, Act(Act), Text(usize) }

/// A line's own places: all of it, its text and its button or switch.
pub(super) struct Spot { pub(super) row: RECT, val: RECT, btn: RECT }

pub(super) struct Lay {
    close: RECT,
    cards: Vec<RECT>,
    pub(super) spots: Vec<Spot>, // of the lines of all cards, one after the other
    body: RECT, // what scrolls
    pub(super) all: i32, // the height of everything in it
    more: RECT,
    done: RECT,
}

pub(super) const WIDTH: i32 = 400;
const HEAD: i32 = 124; // the caption and the icon with the name
const FOOT: i32 = 62;
const ROW: i32 = 30;

fn rect(l: i32, t: i32, r: i32, b: i32) -> RECT { RECT { left: l, top: t, right: r, bottom: b } }
pub(super) fn inside(r: &RECT, x: i32, y: i32) -> bool { x >= r.left && x < r.right && y >= r.top && y < r.bottom }

fn act_text(a: Act) -> &'static str {
    match a { Act::Customize => texts::customize(), Act::Choose => texts::choose(), Act::Show => texts::show(), _ => "" }
}

/// The height the window wants for its contents.
pub(super) fn wanted(l: &Lay) -> i32 { sc(HEAD) + l.all + sc(FOOT) }

/// The places in a window `h` px high, scrolled by `top`. `size` measures a text in at most so many px: width and height.
pub(super) fn lay(cards: &[Vec<Line>], h: i32, top: i32, size: &dyn Fn(&str, i32) -> (i32, i32)) -> Lay {
    let (w, m, pad) = (sc(WIDTH), sc(16), sc(12));
    let body = rect(0, sc(HEAD), w, h - sc(FOOT));
    let (mut y, mut boxes, mut spots) = (body.top - top, vec![], vec![]);
    let left = m + sc(134); // where the texts begin
    for card in cards {
        let start = y;
        for line in card {
            let btn = match (line.act, line.on) {
                (_, Some(_)) => sc(38),
                (Some(a), None) => size(act_text(a), w).0 + sc(22),
                _ => 0,
            };
            let right = w - m - pad - if btn > 0 { btn + sc(8) } else { 0 };
            let tall = if line.val.is_empty() { 0 } else { size(&line.val, right - left).1.min(sc(17 * 4)) };
            let high = (tall + sc(13)).max(sc(ROW));
            let mid = y + high / 2;
            let half = if line.on.is_some() { sc(11) } else { sc(12) };
            spots.push(Spot { row: rect(m, y, w - m, y + high), val: rect(left, mid - tall / 2, right, mid - tall / 2 + tall), btn: rect(w - m - pad - btn, mid - half, w - m - pad, mid + half) });
            y += high;
        }
        boxes.push(rect(m, start, w - m, y));
        y += sc(10);
    }
    let foot = h - sc(46);
    let more = rect(m, foot, m + size(texts::more(), w).0 + sc(30), foot + sc(30));
    Lay { close: rect(sc(18), sc(18), sc(34), sc(34)), cards: boxes, spots, body, all: y + top - body.top, more, done: rect(w - m - sc(104), foot, w - m, foot + sc(30)) }
}

/// What is at (x, y).
pub(super) fn hit(l: &Lay, cards: &[Vec<Line>], x: i32, y: i32) -> Option<Hit> {
    for (r, what) in [(&l.close, Hit::Close), (&l.more, Hit::More), (&l.done, Hit::Done)] { if inside(r, x, y) { return Some(what); } }
    if !inside(&l.body, x, y) { return None; }
    let (i, (line, spot)) = cards.iter().flatten().zip(&l.spots).enumerate().find(|(_, (_, s))| inside(&s.row, x, y))?;
    match line.act {
        Some(a) if line.on.is_some() || inside(&spot.btn, x, y) => Some(Hit::Act(a)),
        _ => (!line.val.is_empty()).then_some(Hit::Text(i)),
    }
}

/// How large `s` is on at most `w` px a line, in the font of `dc`.
unsafe fn measure(dc: HDC, s: &str, w: i32) -> (i32, i32) {
    let (mut r, text) = (rect(0, 0, w, 0), crate::w(s));
    DrawTextW(dc, text.as_ptr(), text.len() as i32 - 1, &mut r, DT_CALCRECT | DT_WORDBREAK | DT_EDITCONTROL | DT_NOPREFIX);
    (r.right, r.bottom)
}

/// The places with the texts measured as they are drawn. In the scale of the window.
pub(super) unsafe fn measured(cards: &[Vec<Line>], h: i32, top: i32) -> Lay {
    let dc = CreateCompatibleDC(ptr::null_mut());
    let old = SelectObject(dc, ui::kept_font(13, 400, ui::ui_face()) as _);
    let l = lay(cards, h, top, &|s, w| measure(dc, s, w));
    SelectObject(dc, old);
    DeleteDC(dc);
    l
}

unsafe fn draw_switch(dc: HDC, r: RECT, on: bool, hot: bool) {
    let off = mix(pal().bg, pal().text, if hot { 0.34 } else { 0.26 });
    let high = r.bottom - r.top;
    fill(dc, r, if on { mix(pal().accent, pal().text, if hot { 0.10 } else { 0.0 }) } else { off }, high);
    let (gap, d) = (sc(2), high - 2 * sc(2));
    let x = if on { r.right - gap - d } else { r.left + gap };
    fill(dc, rect(x, r.top + gap, x + d, r.top + gap + d), 0x00FF_FFFF, d);
}

pub(super) unsafe fn draw(dc: HDC, cr: RECT, w: &Win) {
    let l = measured(&w.facts.cards, cr.bottom, w.top);
    let hot = |h: Hit| w.hot == Some(h);
    fill(dc, cr, pal().bg, 0);
    SetBkMode(dc, TRANSPARENT as i32);
    let was = SelectObject(dc, ui::kept_font(13, 400, ui::ui_face()) as _);
    // the lines, in cards
    IntersectClipRect(dc, l.body.left, l.body.top, l.body.right, l.body.bottom);
    for c in &l.cards { fill(dc, *c, mix(pal().bg, pal().text, 0.055), sc(20)); }
    let last: Vec<usize> = w.facts.cards.iter().scan(0, |n, c| { *n += c.len(); Some(*n - 1) }).collect();
    for (i, (line, s)) in w.facts.cards.iter().flatten().zip(&l.spots).enumerate() {
        if s.row.bottom < l.body.top || s.row.top > l.body.bottom { continue; }
        if hot(Hit::Text(i)) { fill(dc, rect(s.row.left + sc(4), s.row.top + sc(2), s.row.right - sc(4), s.row.bottom - sc(2)), mix(pal().bg, pal().text, 0.11), sc(12)); }
        let cap = rect(s.row.left + sc(12), s.row.top, if line.on.is_some() { s.btn.left - sc(8) } else { s.val.left - sc(8) }, s.row.bottom);
        ui::text(dc, line.cap, cap, if line.on.is_some() { pal().text } else { pal().dim }, DT_LEFT);
        if w.copied == Some(i) {
            ui::text(dc, texts::copied(), rect(s.val.left, s.row.top, s.val.right, s.row.bottom), pal().accent, DT_LEFT);
        } else if !line.val.is_empty() {
            let (mut r, text) = (s.val, crate::w(&line.val));
            SetTextColor(dc, pal().text);
            DrawTextW(dc, text.as_ptr(), text.len() as i32 - 1, &mut r, DT_WORDBREAK | DT_EDITCONTROL | DT_NOPREFIX | DT_END_ELLIPSIS);
        }
        match (line.act, line.on) {
            (Some(a), Some(on)) => draw_switch(dc, s.btn, on, hot(Hit::Act(a))),
            (Some(a), None) => {
                fill(dc, s.btn, mix(pal().bg, pal().text, if hot(Hit::Act(a)) { 0.24 } else { 0.15 }), s.btn.bottom - s.btn.top);
                ui::text(dc, act_text(a), s.btn, pal().text, DT_CENTER);
            }
            _ => {}
        }
        if !last.contains(&i) { ui::fill_rect_solid(dc, &rect(s.row.left + sc(12), s.row.bottom - 1, s.row.right - sc(12), s.row.bottom), mix(pal().bg, pal().text, 0.11)); }
    }
    SelectClipRgn(dc, ptr::null_mut());
    let high = l.body.bottom - l.body.top;
    if l.all > high {
        let size = (high * high / l.all).max(sc(24));
        let y = l.body.top + (high - size) * w.top / (l.all - high).max(1);
        fill(dc, rect(cr.right - sc(9), y, cr.right - sc(4), y + size), mix(pal().bg, pal().text, 0.35), sc(5));
    }
    head(dc, &l, w);
    let button = |r: RECT, s: &str, h: Hit, main: bool| {
        let base = if main { pal().accent } else { mix(pal().bg, pal().text, 0.11) };
        fill(dc, r, if hot(h) { mix(base, pal().text, 0.12) } else { base }, r.bottom - r.top);
        ui::text(dc, s, r, if main { 0x00FF_FFFF } else { pal().text }, DT_CENTER);
    };
    SelectObject(dc, ui::kept_font(13, 400, ui::ui_face()) as _);
    button(l.more, texts::more(), Hit::More, false);
    button(l.done, folder_look::done_label(), Hit::Done, true);
    SelectObject(dc, was);
}

/// The close button, the title and the icon with its name.
unsafe fn head(dc: HDC, l: &Lay, w: &Win) {
    let right = sc(WIDTH) - sc(16);
    fill(dc, l.close, 0x0057_5FFF, l.close.right - l.close.left);
    if w.hot == Some(Hit::Close) {
        SelectObject(dc, ui::kept_font(8, 600, winrust_common::style::icon_face()) as _);
        ui::text(dc, "\u{E8BB}", l.close, 0x0010_1060, DT_CENTER);
    }
    SelectObject(dc, ui::kept_font(13, 600, ui::ui_face()) as _);
    ui::text(dc, crate::properties_label(), rect(sc(44), sc(14), sc(WIDTH) - sc(44), sc(38)), pal().dim, DT_CENTER);
    details::paint_icon(dc, w.facts.icon, sc(20), sc(48), sc(64));
    SelectObject(dc, ui::kept_font(16, 600, ui::ui_face()) as _);
    let kind = !w.facts.kind.is_empty();
    ui::text(dc, &w.facts.name, rect(sc(98), sc(if kind { 56 } else { 68 }), right, sc(if kind { 80 } else { 92 })), pal().text, DT_LEFT);
    SelectObject(dc, ui::kept_font(13, 400, ui::ui_face()) as _);
    ui::text(dc, &w.facts.kind, rect(sc(98), sc(80), right, sc(100)), pal().dim, DT_LEFT);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cards() -> Vec<Vec<Line>> {
        let l = |val: &str, act, on| Line { cap: "c", val: val.into(), act, on };
        vec![vec![l("short", None, None), l(&"long ".repeat(60), None, None), l("", Some(Act::Customize), None)], vec![l("", Some(Act::Hidden), Some(false))]]
    }

    /// Letters 7 px wide on lines of 17.
    fn size(s: &str, w: i32) -> (i32, i32) { let n = s.chars().count() as i32 * 7; (n.min(w), 17 * (n / w.max(1) + 1)) }

    #[test]
    fn lines_follow_one_another_and_a_long_text_stops_at_four() {
        let l = lay(&cards(), 2000, 0, &size);
        assert_eq!((l.cards.len(), l.spots.len()), (2, 4));
        assert!(l.spots.windows(2).all(|s| s[1].row.top >= s[0].row.bottom));
        assert_eq!(l.spots[1].row.bottom - l.spots[1].row.top, 17 * 4 + 13);
        assert!(l.spots.iter().all(|s| s.val.right <= s.btn.left && s.row.right <= WIDTH));
        assert_eq!(wanted(&l), HEAD + FOOT + l.all);
    }

    #[test]
    fn a_click_finds_what_is_drawn_there() {
        let (c, l) = (cards(), lay(&cards(), 2000, 0, &size));
        let mid = |r: &RECT| ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
        let at = |r: &RECT| { let (x, y) = mid(r); hit(&l, &c, x, y) };
        assert_eq!([at(&l.close), at(&l.more), at(&l.done)], [Some(Hit::Close), Some(Hit::More), Some(Hit::Done)]);
        assert_eq!(at(&l.spots[0].val), Some(Hit::Text(0)));
        assert_eq!((at(&l.spots[2].btn), at(&l.spots[2].val)), (Some(Hit::Act(Act::Customize)), None));
        assert_eq!(hit(&l, &c, l.spots[3].row.left + 3, mid(&l.spots[3].row).1), Some(Hit::Act(Act::Hidden)), "the whole line switches");
        let far = lay(&cards(), HEAD + FOOT + 40, 0, &size);
        assert_eq!(hit(&far, &c, mid(&far.spots[3].row).0, mid(&far.spots[3].row).1), None, "scrolled out of sight");
    }
}
