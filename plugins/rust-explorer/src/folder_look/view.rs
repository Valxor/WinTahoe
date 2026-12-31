//! The "Customize folder…" window: where everything is and how it is drawn.
#![allow(unsafe_op_in_unsafe_fn)]
use super::*;
use crate::menu::lit;
use crate::ui::folder_icon;
use windows_sys::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};

pub(super) const CATS: u8 = 9;
pub(super) const COLS: i32 = 8;
pub(super) const ROWS: i32 = 6;
/// What stands for each kind of emoji, in the order of `Entry::cat`.
const KINDS: [&str; CATS as usize] = ["\u{1F600}", "\u{1F44B}", "\u{1F43B}", "\u{1F354}", "\u{1F697}", "\u{26BD}", "\u{1F4A1}", "\u{2764}\u{FE0F}", "\u{1F3C1}"];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Hit { Tone(usize), Cat(u8), Emoji(usize), Bar, Size, Reset, Done }

pub(super) struct Lay {
    pub(super) w: i32,
    pub(super) h: i32,
    pub(super) radius: i32,
    folder: RECT,
    name: RECT,
    tones: [RECT; labels::TONES],
    size: [RECT; 3], // the slider: what it is, the track, the percentage
    cats: [RECT; CATS as usize],
    grid: RECT,
    cell: i32,
    bar: RECT,
    reset: RECT,
    done: RECT,
}

/// The places at `k` thousandths of a pixel per DIP.
pub(super) fn lay(k: i32) -> Lay {
    let d = |v: i32| (v * k + 500) / 1000;
    let at = |x: i32, y: i32, w: i32, h: i32| RECT { left: d(x), top: d(y), right: d(x) + d(w), bottom: d(y) + d(h) };
    let cell = d(38);
    let grid = RECT { left: d(16), top: d(256), right: d(16) + COLS * cell, bottom: d(256) + ROWS * cell };
    Lay {
        w: d(344), h: d(542), radius: d(20),
        folder: at(124, 12, 96, 96), name: at(16, 106, 312, 20),
        tones: std::array::from_fn(|i| at(46 + i as i32 * 38, 138, 24, 24)),
        size: [at(16, 174, 118, 26), at(140, 174, 136, 26), at(280, 174, 48, 26)],
        cats: std::array::from_fn(|i| at(19 + i as i32 * 34, 212, 34, 32)),
        grid, cell, bar: RECT { left: grid.right + d(4), top: grid.top, right: grid.right + d(16), bottom: grid.bottom },
        reset: at(16, 496, 150, 30), done: at(178, 496, 150, 30),
    }
}

fn inside(r: &RECT, x: i32, y: i32) -> bool { x >= r.left && x < r.right && y >= r.top && y < r.bottom }

fn grown(r: &RECT, by: i32) -> RECT { RECT { left: r.left - by, top: r.top - by, right: r.right + by, bottom: r.bottom + by } }

/// The last row that can be the first one on screen.
pub(super) fn last_top(count: usize) -> usize { count.div_ceil(COLS as usize).saturating_sub(ROWS as usize) }

/// What is at (x, y) with `count` emoji scrolled to row `top`.
pub(super) fn hit(l: &Lay, count: usize, top: usize, x: i32, y: i32) -> Option<Hit> {
    if let Some(i) = l.tones.iter().position(|r| inside(&grown(r, (r.right - r.left) / 5), x, y)) { return Some(Hit::Tone(i)); }
    if let Some(i) = l.cats.iter().position(|r| inside(r, x, y)) { return Some(Hit::Cat(i as u8 + 1)); }
    if inside(&grown(&l.size[1], l.cell / 5), x, y) { return Some(Hit::Size); }
    if inside(&l.reset, x, y) { return Some(Hit::Reset); }
    if inside(&l.done, x, y) { return Some(Hit::Done); }
    if last_top(count) > 0 && inside(&l.bar, x, y) { return Some(Hit::Bar); }
    if !inside(&l.grid, x, y) { return None; }
    let i = (top as i32 + (y - l.grid.top) / l.cell) * COLS + (x - l.grid.left) / l.cell;
    ((i as usize) < count).then_some(Hit::Emoji(i as usize))
}

/// The scroll thumb.
pub(super) fn thumb(l: &Lay, count: usize, top: usize) -> RECT {
    let (all, high) = (last_top(count) as i32 + ROWS, l.bar.bottom - l.bar.top);
    let size = (high * ROWS / all).max(l.cell / 2);
    let y = l.bar.top + (high - size) * top as i32 / (all - ROWS).max(1);
    let (mid, half) = ((l.bar.left + l.bar.right) / 2, l.cell / 14);
    RECT { left: mid - half, top: y, right: mid + half, bottom: y + size }
}

/// The first row when the thumb's upper edge is dragged to `y`.
pub(super) fn dragged(l: &Lay, count: usize, y: i32) -> usize {
    let t = thumb(l, count, 0);
    let (way, last) = ((l.bar.bottom - l.bar.top - (t.bottom - t.top)).max(1), last_top(count) as i32);
    (((y - l.bar.top) * last + way / 2) / way).clamp(0, last) as usize
}

/// The knob of the size slider and where its middle can go, left and right.
fn knob(l: &Lay, size: u8) -> (RECT, i32, i32) {
    let (t, half) = (l.size[1], l.cell / 5);
    let (from, to, y) = (t.left + half, t.right - half, (t.top + t.bottom) / 2);
    let x = from + (to - from) * i32::from(size.clamp(SMALLEST, LARGEST) - SMALLEST) / i32::from(LARGEST - SMALLEST);
    (RECT { left: x - half, top: y - half, right: x + half, bottom: y + half }, from, to)
}

/// The size with the knob's middle at `x`.
pub(super) fn sized(l: &Lay, x: i32) -> u8 {
    let (_, from, to) = knob(l, LARGEST);
    let (way, all) = ((to - from).max(1), i32::from(LARGEST - SMALLEST));
    SMALLEST + (((x - from) * all + way / 2).div_euclid(way)).clamp(0, all) as u8
}

fn size_label() -> &'static str { t!("Размер эмодзи", "Emoji size", ar: "حجم الرمز", ja: "絵文字のサイズ", pt: "Tamanho do emoji", zh: "表情大小", es: "Tamaño del emoji", de: "Emoji-Größe", fr: "Taille de l’emoji", tr: "Emoji boyutu", tw: "表情大小", uk: "Розмір емодзі", pl: "Rozmiar emoji", cs: "Velikost emoji", ko: "이모지 크기") }
fn reset_label() -> &'static str { t!("Сбросить", "Reset", ar: "إعادة تعيين", ja: "リセット", pt: "Redefinir", zh: "重置", es: "Restablecer", de: "Zurücksetzen", fr: "Réinitialiser", tr: "Sıfırla", tw: "重設", uk: "Скинути", pl: "Resetuj", cs: "Obnovit", ko: "초기화") }
pub(crate) fn done_label() -> &'static str { t!("Готово", "Done", ar: "تم", ja: "完了", pt: "Concluído", zh: "完成", es: "Listo", de: "Fertig", fr: "Terminé", tr: "Bitti", tw: "完成", uk: "Готово", pl: "Gotowe", cs: "Hotovo", ko: "완료") }

/// The accent as 0x00RRGGBB.
fn accent() -> u32 {
    let [r, g, b, _] = ui::pal().accent.to_le_bytes();
    (r as u32) << 16 | (g as u32) << 8 | b as u32
}

/// The shapes under the texts.
fn shapes(px: &mut [u32], l: &Lay, w: &Win) {
    let light = ui::pal().text & 255 < 128;
    let ink = if light { 0x0014_1822 } else { 0x00FF_FFFF };
    let soft = |on: bool| if on { 0.20 } else { 0.10 };
    let half = |r: &RECT| (r.right - r.left) / 2;
    let folder = l.folder.right - l.folder.left;
    for (i, p) in folder_icon::pixels(folder, &w.look).into_iter().enumerate() {
        let o = &mut px[((l.folder.top + i as i32 / folder) * l.w + l.folder.left + i as i32 % folder) as usize];
        let a = p >> 24;
        let c = |s: u32| ((p >> s & 255) * a + (*o >> s & 255) * (255 - a)) / 255;
        *o = 0xFF00_0000 | c(16) << 16 | c(8) << 8 | c(0);
    }
    for (i, r) in l.tones.iter().enumerate() {
        let on = w.look.tone.unwrap_or(4) == i;
        if on || w.hot == Some(Hit::Tone(i)) { // a ring around it
            let ring = grown(r, half(r) / 3);
            lit(px, l.w, ring, half(&ring), ink, if on { 0.85 } else { 0.30 });
            let gap = grown(r, half(r) / 6);
            let ground: Vec<u32> = (gap.top..gap.bottom).flat_map(|y| (gap.left..gap.right).map(move |x| (y * l.w + x) as usize)).map(|i| w.ground[i]).collect();
            let mid = ground[ground.len() / 2 + (gap.right - gap.left) as usize / 2] & 0x00FF_FFFF;
            lit(px, l.w, gap, half(&gap), mid, 1.0);
        }
        let [cr, cg, cb] = labels::rgb(i).unwrap_or_default().map(|v| v as u32);
        lit(px, l.w, *r, half(r), cr << 16 | cg << 8 | cb, 1.0);
    }
    if !w.look.emoji.is_empty() {
        let (k, from, to) = knob(l, w.look.size);
        let (mid, thin) = ((k.top + k.bottom) / 2, (l.cell / 19).max(1));
        let line = |a: i32, b: i32| RECT { left: a - thin, top: mid - thin, right: b + thin, bottom: mid + thin };
        lit(px, l.w, line(from, to), thin, ink, 0.22);
        lit(px, l.w, line(from, (k.left + k.right) / 2), thin, accent(), 1.0);
        lit(px, l.w, grown(&k, thin / 2), half(&k) + thin / 2, 0x0000_0000, 0.22); // its edge
        lit(px, l.w, k, half(&k), 0x00FF_FFFF, if w.sizing || w.hot == Some(Hit::Size) { 1.0 } else { 0.94 });
    }
    let r8 = l.cell / 5;
    for (i, r) in l.cats.iter().enumerate() {
        let c = i as u8 + 1;
        if w.cat == c || w.hot == Some(Hit::Cat(c)) { lit(px, l.w, *r, r8, ink, soft(w.cat == c)); }
    }
    for (i, r) in cells(l, w) {
        let on = w.shown[i] == w.look.emoji;
        if on || w.hot == Some(Hit::Emoji(i)) { lit(px, l.w, grown(&r, -l.cell / 20), r8, ink, soft(on)); }
    }
    if last_top(w.shown.len()) > 0 {
        let t = thumb(l, w.shown.len(), w.top);
        lit(px, l.w, t, half(&t), ink, if w.drag.is_some() || w.hot == Some(Hit::Bar) { 0.5 } else { 0.28 });
    }
    let high = (l.done.bottom - l.done.top) / 2;
    lit(px, l.w, l.reset, high, ink, soft(w.hot == Some(Hit::Reset)));
    lit(px, l.w, l.done, high, accent(), if w.hot == Some(Hit::Done) { 1.0 } else { 0.88 });
}

/// The emoji on screen and their cells.
fn cells<'a>(l: &'a Lay, w: &'a Win) -> impl Iterator<Item = (usize, RECT)> + 'a {
    let first = w.top * COLS as usize;
    (first..w.shown.len().min(first + (COLS * ROWS) as usize)).map(move |i| {
        let k = (i - first) as i32;
        let (x, y) = (l.grid.left + k % COLS * l.cell, l.grid.top + k / COLS * l.cell);
        (i, RECT { left: x, top: y, right: x + l.cell, bottom: y + l.cell })
    })
}

unsafe fn texts(dc: HDC, l: &Lay, w: &Win) {
    use winrust_common::dwrite::draw_text;
    let middle = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
    let old = SelectObject(dc, ui::kept_font(20, 400, "Segoe UI Emoji") as HGDIOBJ);
    for (i, r) in cells(l, w) { draw_text(dc, w.shown[i], r, 0x00FF_FFFF, middle | DT_NOCLIP); }
    SelectObject(dc, ui::kept_font(16, 400, "Segoe UI Emoji") as HGDIOBJ);
    for (ch, r) in KINDS.iter().zip(l.cats) { draw_text(dc, ch, r, 0x00FF_FFFF, middle | DT_NOCLIP); }
    SelectObject(dc, ui::kept_font(13, 600, "Segoe UI") as HGDIOBJ);
    let name = w.folder.file_name().unwrap_or(w.folder.as_os_str()).to_string_lossy();
    draw_text(dc, &name, l.name, ui::pal().text, middle | DT_END_ELLIPSIS);
    if !w.look.emoji.is_empty() {
        SelectObject(dc, ui::kept_font(12, 400, "Segoe UI") as HGDIOBJ);
        draw_text(dc, size_label(), l.size[0], ui::pal().text, DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS);
        draw_text(dc, &format!("{} %", w.look.size), l.size[2], ui::pal().dim, DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(dc, ui::kept_font(13, 600, "Segoe UI") as HGDIOBJ);
    }
    draw_text(dc, reset_label(), l.reset, ui::pal().text, middle);
    draw_text(dc, done_label(), l.done, 0x00FF_FFFF, middle);
    SelectObject(dc, old);
}

/// Draws the window into a picture of its own; `use_it` gets the DC that holds it.
unsafe fn paint(l: &Lay, w: &Win, use_it: impl FnOnce(HDC, &[u32])) {
    let mut bi: BITMAPINFO = std::mem::zeroed();
    bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: l.w, biHeight: -l.h, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
    let mut bits = ptr::null_mut();
    let (dc, bmp) = (CreateCompatibleDC(ptr::null_mut()), CreateDIBSection(ptr::null_mut(), &bi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0));
    if !dc.is_null() && !bmp.is_null() && !bits.is_null() && w.ground.len() == (l.w * l.h) as usize {
        let old = SelectObject(dc, bmp);
        SetBkMode(dc, TRANSPARENT as i32);
        let px = std::slice::from_raw_parts_mut(bits as *mut u32, w.ground.len());
        px.copy_from_slice(&w.ground);
        shapes(px, l, w);
        {
            let _alpha = winrust_common::dwrite::premultiplied_scope(true);
            texts(dc, l, w);
        }
        GdiFlush();
        use_it(dc, std::slice::from_raw_parts(bits as *const u32, w.ground.len()));
        SelectObject(dc, old);
    }
    DeleteObject(bmp);
    DeleteDC(dc);
}

pub(super) unsafe fn show(h: HWND, w: &Win) {
    let l = lay(sc(1000));
    paint(&l, w, |dc, _| {
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        UpdateLayeredWindow(h, ptr::null_mut(), ptr::null(), &SIZE { cx: l.w, cy: l.h }, dc, &POINT { x: 0, y: 0 }, 0, &blend, ULW_ALPHA);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_is_on_the_pane_and_found_where_it_is_drawn() {
        for k in [1000, 1250, 1500, 2000] {
            let l = lay(k);
            let mid = |r: &RECT| ((r.left + r.right) / 2, (r.top + r.bottom) / 2);
            let at = |r: &RECT| { let (x, y) = mid(r); hit(&l, 100, 1, x, y) };
            for r in l.tones.iter().chain(&l.cats).chain(&l.size).chain([&l.folder, &l.name, &l.grid, &l.bar, &l.reset, &l.done]) {
                assert!(r.left >= 0 && r.top >= 0 && r.right <= l.w && r.bottom <= l.h, "{k}");
            }
            assert_eq!((at(&l.tones[6]), at(&l.cats[8]), at(&l.reset), at(&l.done), at(&l.bar)), (Some(Hit::Tone(6)), Some(Hit::Cat(9)), Some(Hit::Reset), Some(Hit::Done), Some(Hit::Bar)));
            assert_eq!(hit(&l, 100, 1, l.grid.left + 1, l.grid.top + 1), Some(Hit::Emoji(8)));
            assert_eq!(hit(&l, 9, 0, l.grid.left + 2 * l.cell, l.grid.top + l.cell), None, "no emoji there");
        }
    }

    #[test]
    fn the_size_slider_reaches_every_percent_it_shows() {
        for k in [1000, 2000] {
            let l = lay(k);
            assert_eq!((sized(&l, -99), sized(&l, 9999)), (SMALLEST, LARGEST));
            for size in SMALLEST..=LARGEST {
                let r = knob(&l, size).0;
                assert!(sized(&l, (r.left + r.right) / 2).abs_diff(size) <= 1, "{size}");
            }
            let t = &l.size[1];
            assert_eq!(hit(&l, 100, 0, (t.left + t.right) / 2, (t.top + t.bottom) / 2), Some(Hit::Size));
        }
    }

    #[test]
    fn the_thumb_goes_from_end_to_end() {
        let l = lay(1000);
        let last = last_top(200);
        assert_eq!((last_top(48), last_top(49), last), (0, 1, 19));
        assert_eq!((thumb(&l, 200, 0).top, thumb(&l, 200, last).bottom), (l.bar.top, l.bar.bottom));
        assert_eq!((dragged(&l, 200, -50), dragged(&l, 200, 9999)), (0, last));
        for top in 0..=last { assert_eq!(dragged(&l, 200, thumb(&l, 200, top).top), top); }
    }

    /// The window as a picture: `RX_LOOK_OUT` names the .bmp.
    #[test]
    #[ignore]
    fn picture() {
        let l = lay(2000);
        ui::set_dpi(192);
        let px = (0..l.w * l.h).map(|i| if (i % l.w + i / l.w) / 90 % 2 == 0 { 0x0030_60A0 } else { 0x0080_4050 }).collect();
        let ground = Backdrop::of(l.w, l.h, px).pane(Place { x: 0, y: 0, w: l.w, h: l.h, radius: l.radius }, 2.0, true);
        let w = Win { asked: ptr::null_mut(), folder: "C:\\Projects".into(), look: Look { tone: Some(5), emoji: "\u{1F680}".into(), size: 60 }, cat: 7, shown: of(7), top: 2, hot: Some(Hit::Emoji(20)), tracking: false, drag: None, sizing: false, ground, done: false };
        let now = std::time::Instant::now();
        unsafe { paint(&l, &w, |_, px| {
            println!("{:?}", now.elapsed());
            let mut v = Vec::from(*b"BM");
            for n in [54 + px.len() as u32 * 4, 0, 54, 40, l.w as u32, (-l.h) as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { v.extend(n.to_le_bytes()); }
            for p in px { v.extend(p.to_le_bytes()); }
            fs::write(env::var("RX_LOOK_OUT").unwrap(), v).unwrap();
        }) };
    }
}
