//! What several pages are made of: cards, buttons, switches, the search field, lists that scroll.
use super::*;

/// Title of the page, what it is about, and its big number on the right.
pub(super) fn head(a: &mut App, i: &Ink, q: R, title: &str, about: &str, value: &str) {
    let vw = if value.is_empty() { 0.0 } else { a.gfx.width(value, 30.0, SEMI) + 12.0 };
    a.gfx.text(title, r(q.x, 18.0, q.w - vw, 32.0), 22.0, SEMI, At::Left, i.text);
    a.gfx.text(about, r(q.x, 48.0, q.w - vw, 20.0), 12.5, NORMAL, At::Left, i.dim);
    if vw > 0.0 { a.gfx.text(value, r(q.right() - vw, 20.0, vw, 44.0), 30.0, SEMI, At::Right, i.text); }
}

pub(super) fn card(a: &mut App, i: &Ink, q: R) {
    a.gfx.fill(q, 14.0, i.card);
    a.gfx.stroke(q, 14.0, i.wash.a(0.07), 1.0);
}

/// The search field at the top left of a page.
pub(super) fn search(a: &mut App, i: &Ink, q: R, hint: &str) {
    let f = r(q.x, HEAD, (q.w - 260.0).clamp(160.0, 320.0), 32.0);
    a.gfx.fill(f, 16.0, i.wash.a(0.07));
    a.gfx.glyph("\u{E721}", r(f.x + 8.0, f.y, 20.0, 32.0), 12.0, i.dim);
    let t = r(f.x + 32.0, f.y, f.w - 60.0, 32.0);
    if a.query.is_empty() {
        a.gfx.text(hint, t, 12.5, NORMAL, At::Left, i.dim);
        return;
    }
    let query = a.query.clone();
    a.gfx.text(&query, t, 12.5, NORMAL, At::Left, i.text);
    let x = t.x + a.gfx.width(&query, 12.5, NORMAL).min(t.w) + 1.0;
    a.gfx.line((x, f.y + 8.0), (x, f.bottom() - 8.0), i.accent, 1.5);
    let c = r(f.right() - 28.0, f.y + 4.0, 24.0, 24.0);
    a.gfx.glyph("\u{E711}", c, 9.0, i.dim);
    a.hit(c, Act::Clear);
}

/// One of several, side by side in one pill.
pub(super) fn choice<const N: usize>(a: &mut App, i: &Ink, b: R, v: [(&str, bool, Act); N]) {
    a.gfx.fill(b, b.h / 2.0, i.wash.a(0.07));
    let w = (b.w - 4.0) / N as f32;
    for (k, (name, on, act)) in v.into_iter().enumerate() {
        let c = r(b.x + 2.0 + k as f32 * w, b.y + 2.0, w, b.h - 4.0);
        if on { a.gfx.fill(c, c.h / 2.0, i.wash.a(0.16)) } else if a.over(c) { a.gfx.fill(c, c.h / 2.0, i.wash.a(0.06)) }
        a.gfx.text(name, c, 12.5, if on { SEMI } else { NORMAL }, At::Mid, if on { i.text } else { i.dim });
        a.hit(c, act);
    }
}

pub(super) fn button(a: &mut App, i: &Ink, q: R, text: &str, c: Option<C>, act: Act) {
    let k = if a.over(q) { 1.35 } else { 1.0 };
    a.gfx.fill(q, q.h / 2.0, c.map_or(i.wash.a(0.11 * k), |c| c.a((0.86 * k).min(1.0))));
    a.gfx.text(text, q, 12.5, SEMI, At::Mid, if c.is_some() { C(1.0, 1.0, 1.0, 1.0) } else { i.text });
    a.hit(q, act);
}

/// Buttons from right to left, the last one ending at `right`.
pub(super) fn buttons(a: &mut App, i: &Ink, right: f32, y: f32, v: Vec<(&str, Option<C>, Act)>) {
    let mut x = right;
    for (t, c, act) in v {
        let w = a.gfx.width(t, 12.5, SEMI) + 32.0;
        x -= w;
        button(a, i, r(x, y, w, 30.0), t, c, act);
        x -= 8.0;
    }
}

/// A switch with its middle at `y`, its right end at `right`. `act` None: it cannot be used now.
pub(super) fn switch(a: &mut App, i: &Ink, right: f32, y: f32, on: bool, act: Option<Act>) {
    let q = r(right - 40.0, y - 12.0, 40.0, 24.0);
    let k = if act.is_some() { 1.0 } else { 0.45 };
    a.gfx.fill(q, 12.0, if on { C::hex(0x30D158).a(k) } else { i.wash.a(0.22 * k) });
    a.gfx.disc(if on { q.right() - 12.0 } else { q.x + 12.0 }, y, 10.0, C(1.0, 1.0, 1.0, k.max(0.7)));
    if let Some(act) = act { a.hit(q.inset(-6.0, -6.0), act); }
}

/// The lines of a list: `n` of them, `h` high, only those in view. `line` paints one.
pub(super) fn rows(a: &mut App, i: &Ink, view: R, n: usize, h: f32, mut line: impl FnMut(&mut App, R, usize)) {
    a.gfx.clip(view);
    a.clip = Some(view);
    for k in 0..n {
        let y = view.y + 4.0 - a.scroll + k as f32 * h;
        if y + h > view.y && y < view.bottom() { line(a, r(view.x + 6.0, y, view.w - 12.0, h), k); }
    }
    a.clip = None;
    a.gfx.unclip();
    thumb(a, i, view, n as f32 * h + 8.0);
    if n == 0 {
        a.gfx.text(t!("Ничего не найдено", "Nothing found", fr: "Rien trouvé", ja: "見つかりません", pt: "Nada encontrado", zh: "未找到任何内容", cs: "Nic nenalezeno", es: "No se encontró nada", de: "Nichts gefunden", tr: "Bir şey bulunamadı", tw: "找不到任何項目", ko: "검색 결과가 없습니다", uk: "Нічого не знайдено", ar: "لم يتم العثور على شيء", pl: "Nic nie znaleziono"), r(view.x, view.y + 20.0, view.w, 30.0), 13.0, NORMAL, At::Mid, i.dim);
    }
}

/// The scroll thumb of a list `all` high.
pub(super) fn thumb(a: &mut App, i: &Ink, view: R, all: f32) {
    let max = all - view.h;
    if max > 0.0 {
        let len = (view.h * view.h / all).max(30.0);
        a.gfx.fill(r(view.right() - 6.0, view.y + 3.0 + (view.h - len - 6.0) * (a.scroll / max).min(1.0), 4.0, len), 2.0, i.wash.a(0.28));
    }
}

/// `text` over at most `lines` lines of `q`, 17 px each; the last one ends in "…" when there is more.
pub(super) fn wrapped(a: &mut App, text: &str, q: R, lines: usize, c: C) {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut at = 0;
    for l in 0..lines {
        let mut n = at;
        let mut s = String::new();
        while n < words.len() {
            let more = if s.is_empty() { words[n].to_string() } else { format!("{s} {}", words[n]) };
            if l + 1 < lines && !s.is_empty() && a.gfx.width(&more, 12.0, NORMAL) > q.w { break; }
            if l + 1 == lines && s.len() > 400 { break; }
            (s, n) = (more, n + 1);
        }
        a.gfx.text(&s, r(q.x, q.y + l as f32 * 17.0, q.w, 17.0), 12.0, NORMAL, At::Left, c);
        at = n;
    }
}
