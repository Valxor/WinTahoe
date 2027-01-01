//! Where the parts of the window are, and how they look.
pub(super) use crate::panels::frame::{field, has, text, wide};
use super::{Item, Mode, Sort, View, size_text, texts};
use crate::{shape::round, style::{icon_face, mac_light, mix, on_accent, pal, rgb, ui_face}};
use std::{collections::HashMap, path::Path, ptr::{null, null_mut}};
use windows_sys::Win32::{Foundation::{FILETIME, RECT, SYSTEMTIME}, Globalization::*, Graphics::Gdi::*, Storage::FileSystem::{FILE_ATTRIBUTE_NORMAL, FileTimeToLocalFileTime}, System::Time::FileTimeToSystemTime, UI::{Shell::*, WindowsAndMessaging::DestroyIcon}};

/// What is under the pointer.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(super) enum Hit { #[default] None, Head, Back, Up, Place(usize), Column(Sort), Row(usize), Thumb, List, NewFolder, Filter, Cancel, Accept }

#[derive(Clone, Default)]
pub(super) struct Lay {
    pub side: RECT,
    pub places: Vec<RECT>,
    pub back: RECT,
    pub up: RECT,
    pub title: RECT,
    pub search: RECT,
    pub name: RECT,
    pub cols: [(RECT, Option<Sort>); 3],
    pub list: RECT,
    pub new_folder: RECT,
    pub filter: RECT,
    pub cancel: RECT,
    pub ok: RECT,
    pub row: i32,
}

pub(super) struct Fonts { pub text: HFONT, pub bold: HFONT, pub small: HFONT, pub glyph: HFONT }

impl Fonts {
    pub fn new(s: f32) -> Self {
        let f = |size: f32, weight, face: &str| unsafe { CreateFontW(-(size * s).round() as i32, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, wide(face).as_ptr()) };
        Self { text: f(13.0, 400, ui_face()), bold: f(14.0, 700, ui_face()), small: f(11.5, 600, ui_face()), glyph: f(14.0, 400, icon_face()) }
    }
}

impl Drop for Fonts {
    fn drop(&mut self) { for f in [self.text, self.bold, self.small, self.glyph] { unsafe { DeleteObject(f) }; } }
}

pub(super) fn width(font: HFONT, text: &str) -> i32 {
    unsafe {
        let dc = CreateCompatibleDC(null_mut());
        let old = SelectObject(dc, font);
        let mut r = RECT::default();
        DrawTextW(dc, wide(text).as_ptr(), -1, &mut r, DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX);
        SelectObject(dc, old);
        DeleteDC(dc);
        r.right
    }
}

impl Lay {
    pub fn new(v: &View, w: i32, h: i32) -> Self {
        let p = |n: i32| (n as f32 * v.s).round() as i32;
        let r = |left, top, right, bottom| RECT { left, top, right, bottom };
        let side = r(0, 0, p(186), h);
        let mut y = p(14);
        let mut places = vec![];
        for i in 0..v.places.len() {
            if i == v.own { y += p(14); }
            places.push(r(p(10), y, side.right - p(10), y + p(28)));
            y += p(30);
        }
        let (l, right) = (side.right + p(16), w - p(16));
        let back = r(l, p(12), l + p(30), p(42));
        let up = r(l + p(34), p(12), l + p(64), p(42));
        let search = r((right - p(200)).max(up.right + p(80)), p(12), right, p(42));
        let title = r(up.right + p(12), p(12), search.left - p(12), p(42));
        let mut top = p(54);
        let mut name = RECT::default();
        if v.mode == Mode::Save {
            name = r(l + width(v.fonts.text, texts::name()) + p(12), top, right, top + p(30));
            top += p(42);
        }
        let list = r(side.right + p(8), top + p(26), w - p(8), h - p(58));
        let size = if w - side.right < p(420) { 0 } else { p(86) };
        let date = if w - side.right < p(340) { 0 } else { p(138) };
        let (a, b) = (list.right - size - date - p(8), list.right - size - p(8));
        let cols = [(r(l, top, a, top + p(24)), Some(Sort::Name)), (r(a, top, b, top + p(24)), Some(Sort::Time)), (r(b, top, list.right - p(8), top + p(24)), Some(Sort::Size))];
        let (t, b) = (h - p(45), h - p(13));
        let wide_of = |s: &str| (width(v.fonts.text, s) + p(34)).max(p(92));
        let ok = r(right - wide_of(texts::action(v.mode)), t, right, b);
        let cancel = r(ok.left - p(8) - wide_of(crate::alert::cancel()), t, ok.left - p(8), b);
        let new_folder = if v.mode == Mode::Open { RECT::default() } else { r(l, t, l + wide_of(texts::new_folder()), b) };
        let from = if v.mode == Mode::Open { l } else { new_folder.right + p(8) };
        let filter = if v.filters.len() < 2 || v.mode == Mode::Folder { RECT::default() } else {
            let want = v.filters.get(v.filter).map_or(0, |f| width(v.fonts.text, &f.0)) + p(46);
            r(from, t, (from + want).min(cancel.left - p(8)).max(from), b)
        };
        Lay { side, places, back, up, title, search, name, cols, list, new_folder, filter, cancel, ok, row: p(26) }
    }

    /// The handle of the scroll bar, when the list is longer than its place.
    pub fn thumb(&self, count: usize, top: i32) -> Option<RECT> {
        let (all, high) = (count as i32 * self.row, self.list.bottom - self.list.top);
        if all <= high { return None; }
        let size = (high * high / all).max(self.row);
        let y = self.list.top + (high - size) * top / (all - high).max(1);
        Some(RECT { left: self.list.right - self.row / 3, top: y, right: self.list.right, bottom: y + size })
    }

    pub fn hit(&self, v: &View, x: i32, y: i32) -> Hit {
        let on = |r: &RECT| has(r, x, y);
        if let Some(i) = self.places.iter().position(on) { return Hit::Place(i); }
        for (r, h) in [(&self.back, Hit::Back), (&self.up, Hit::Up), (&self.new_folder, Hit::NewFolder), (&self.filter, Hit::Filter), (&self.cancel, Hit::Cancel), (&self.ok, Hit::Accept)] {
            if on(r) { return h; }
        }
        if let Some((_, Some(s))) = self.cols.iter().find(|c| on(&c.0)) { return Hit::Column(*s); }
        if on(&self.list) {
            if self.thumb(v.shown.len(), v.top).is_some_and(|t| x >= t.left - self.row / 6) { return Hit::Thumb; }
            let i = ((y - self.list.top + v.top) / self.row) as usize;
            return if i < v.shown.len() { Hit::Row(i) } else { Hit::List };
        }
        if y < self.search.bottom + self.row / 4 && x > self.side.right { Hit::Head } else { Hit::None }
    }
}

/// The pictures of the list, premultiplied, by what they show.
#[derive(Default)]
pub(super) struct Icons { made: HashMap<String, Vec<u32>>, looks: Option<String> }

/// `px` (`w` x `h`) as `n` x `n`: every point the mean of what it covers.
fn shrink(px: &[u32], w: i32, h: i32, n: i32) -> Vec<u32> {
    let at = |x: i32, y: i32| px[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize];
    (0..n * n).map(|i| {
        let (x, y) = (i % n, i / n);
        let (x0, x1) = (x * w / n, ((x + 1) * w + n - 1).div_euclid(n).max(x * w / n + 1));
        let (y0, y1) = (y * h / n, ((y + 1) * h + n - 1).div_euclid(n).max(y * h / n + 1));
        let mut sum = [0u32; 4];
        for yy in y0..y1 { for xx in x0..x1 { let c = crate::app_tile::premultiplied(at(xx, yy)); for (k, s) in sum.iter_mut().enumerate() { *s += c >> (8 * k) & 255; } } }
        let count = ((x1 - x0) * (y1 - y0)) as u32;
        sum.iter().enumerate().map(|(k, s)| (s / count) << (8 * k)).sum()
    }).collect()
}

impl Icons {
    fn of(&mut self, dir: &Path, i: &Item, n: i32) -> &[u32] {
        let ext = if i.dir { "\\" } else { i.lower.rsplit_once('.').map_or("", |e| e.1) };
        let own = i.dir || matches!(ext, "exe" | "lnk" | "ico" | "scr" | "url");
        let path = dir.join(&i.name);
        let key = if own { format!("{}|{n}", path.display()) } else { format!(".{ext}|{n}") };
        if self.made.len() > 2000 { self.made.clear(); }
        if !self.made.contains_key(&key) {
            let px = if i.dir { self.folder(&path, n) } else { None }.or_else(|| Self::shell(&path, own, ext, n)).unwrap_or_default();
            self.made.insert(key.clone(), px);
        }
        &self.made[&key]
    }

    #[cfg(feature = "dwrite")]
    fn folder(&mut self, path: &Path, n: i32) -> Option<Vec<u32>> {
        use crate::folder_look;
        if crate::style::style() != crate::style::Style::Mac { return None; }
        let list = self.looks.get_or_insert_with(|| std::fs::read_to_string(folder_look::file()).unwrap_or_default());
        let look = folder_look::find(list, &path.to_string_lossy()).unwrap_or_default();
        Some(folder_look::pixels(n, &look).into_iter().map(crate::app_tile::premultiplied).collect())
    }

    #[cfg(not(feature = "dwrite"))]
    fn folder(&mut self, _: &Path, _: i32) -> Option<Vec<u32>> { self.looks = None; None }

    fn shell(path: &Path, own: bool, ext: &str, n: i32) -> Option<Vec<u32>> {
        if own && matches!(ext, "exe" | "lnk") && crate::app_tile::shaped() && let Some(t) = crate::app_tile::drawn(&path.to_string_lossy(), n) {
            return Some(t.into_iter().map(crate::app_tile::premultiplied).collect());
        }
        unsafe {
            let mut info: SHFILEINFOW = std::mem::zeroed();
            let name = if own { path.to_string_lossy().into_owned() } else { format!("x.{ext}") };
            let flags = SHGFI_ICON | if n > 16 { SHGFI_LARGEICON } else { SHGFI_SMALLICON } | if own { 0 } else { SHGFI_USEFILEATTRIBUTES };
            if SHGetFileInfoW(wide(&name).as_ptr(), FILE_ATTRIBUTE_NORMAL, &mut info, size_of::<SHFILEINFOW>() as u32, flags) == 0 || info.hIcon.is_null() { return None; }
            let px = crate::app_tile::pixels(info.hIcon);
            DestroyIcon(info.hIcon);
            let (px, w, h) = px?;
            let tile = if matches!(ext, "exe" | "scr") && crate::app_tile::shaped() { crate::app_tile::tile(&px, w, h, n) } else { None };
            Some(tile.map_or_else(|| shrink(&px, w, h, n), |t| t.into_iter().map(crate::app_tile::premultiplied).collect()))
        }
    }
}

unsafe fn blit(dc: HDC, x: i32, y: i32, n: i32, px: &[u32], alpha: u8) {
    if px.len() != (n * n) as usize { return; }
    unsafe {
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: n, biHeight: -n, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut bits = null_mut();
        let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if bmp.is_null() { return; }
        std::ptr::copy_nonoverlapping(px.as_ptr(), bits.cast(), px.len());
        let mem = CreateCompatibleDC(dc);
        let old = SelectObject(mem, bmp);
        AlphaBlend(dc, x, y, n, n, mem, 0, 0, n, n, BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: alpha, AlphaFormat: AC_SRC_ALPHA as u8 });
        SelectObject(mem, old);
        DeleteDC(mem);
        DeleteObject(bmp);
    }
}

fn when(time: u64) -> String {
    let (mut local, mut st) = (FILETIME::default(), SYSTEMTIME::default());
    let ft = FILETIME { dwLowDateTime: time as u32, dwHighDateTime: (time >> 32) as u32 };
    let lcid = crate::date_locale();
    unsafe {
        if FileTimeToLocalFileTime(&ft, &mut local) == 0 || FileTimeToSystemTime(&local, &mut st) == 0 { return String::new(); }
        let (mut d, mut t) = ([0u16; 40], [0u16; 20]);
        let n = GetDateFormatW(lcid, DATE_SHORTDATE, &st, null(), d.as_mut_ptr(), 40).max(1) as usize - 1;
        let m = GetTimeFormatW(lcid, TIME_NOSECONDS, &st, null(), t.as_mut_ptr(), 20).max(1) as usize - 1;
        format!("{}  {}", String::from_utf16_lossy(&d[..n]), String::from_utf16_lossy(&t[..m]))
    }
}

pub(super) unsafe fn draw(dc: HDC, v: &View, icons: &mut Icons, lay: &Lay, w: i32, h: i32) {
    let c = pal();
    let p = |n: i32| (n as f32 * v.s).round() as i32;
    let soft = mix(c.bg, c.text, if mac_light() { 0.07 } else { 0.11 });
    let hot = |x: Hit| v.hover == x;
    unsafe {
        let fill = |r: RECT, color: u32| { let b = CreateSolidBrush(color); FillRect(dc, &r, b); DeleteObject(b); };
        fill(RECT { left: 0, top: 0, right: w, bottom: h }, c.bg);
        fill(lay.side, mix(c.bg, c.text, 0.045));
        fill(RECT { left: lay.side.right - 1, ..lay.side }, c.line);
        for (i, (pl, &r)) in v.places.iter().zip(&lay.places).enumerate() {
            if pl.path == v.folder { round(dc, r, 7.0 * v.s, c.text, 34, 0.0); } else if hot(Hit::Place(i)) { round(dc, r, 7.0 * v.s, c.text, 16, 0.0); }
            text(dc, pl.glyph, v.fonts.glyph, RECT { left: r.left + p(8), right: r.left + p(28), ..r }, c.accent, DT_CENTER);
            text(dc, &pl.label, v.fonts.text, RECT { left: r.left + p(34), right: r.right - p(6), ..r }, c.text, DT_LEFT);
        }
        for (r, glyph, x, on) in [(lay.back, "\u{E72B}", Hit::Back, !v.back.is_empty()), (lay.up, "\u{E74A}", Hit::Up, v.folder.parent().is_some())] {
            if on { round(dc, r, 15.0 * v.s, c.text, if hot(x) { 38 } else { 20 }, 0.0); }
            text(dc, glyph, v.fonts.glyph, r, if on { c.text } else { mix(c.bg, c.text, 0.35) }, DT_CENTER);
        }
        text(dc, &v.heading(), v.fonts.bold, lay.title, c.text, DT_LEFT);
        for (r, id) in [(lay.search, super::wnd::SEARCH), (lay.name, super::wnd::NAME)] {
            if r.right == 0 { continue; }
            let rad = if id == super::wnd::SEARCH { 15.0 } else { 7.0 } * v.s;
            round(dc, r, rad, field(), 255, 0.0);
            if v.focus == id { round(dc, r, rad, c.accent, 200, 2.0 * v.s); } else { round(dc, r, rad, c.text, 36, 1.0); }
        }
        text(dc, "\u{E721}", v.fonts.glyph, RECT { left: lay.search.left + p(8), right: lay.search.left + p(28), ..lay.search }, c.dim, DT_CENTER);
        if v.mode == Mode::Save { text(dc, texts::name(), v.fonts.text, RECT { left: lay.side.right + p(16), right: lay.name.left, ..lay.name }, c.text, DT_LEFT); }
        for ((r, s), label) in lay.cols.iter().zip([texts::name(), texts::date(), texts::size()]) {
            if r.right <= r.left { continue; }
            let end = *s == Some(Sort::Size);
            let mark = if *s == Some(v.sort) { if v.down { " \u{25BE}" } else { " \u{25B4}" } } else { "" };
            text(dc, &format!("{label}{mark}"), v.fonts.small, *r, if hot(Hit::Column(s.unwrap_or(Sort::Name))) { c.text } else { c.dim }, if end { DT_RIGHT } else { DT_LEFT });
        }
        fill(RECT { left: lay.list.left + p(8), top: lay.list.top - p(2), right: lay.list.right - p(8), bottom: lay.list.top - p(2) + 1 }, c.line);
        let keep = SaveDC(dc);
        IntersectClipRect(dc, lay.list.left, lay.list.top, lay.list.right, lay.list.bottom);
        let n = p(18);
        let first = (v.top / lay.row).max(0) as usize;
        for (i, &at) in v.shown.iter().enumerate().skip(first).take(((lay.list.bottom - lay.list.top) / lay.row) as usize + 2) {
            let item = &v.items[at];
            let y = lay.list.top + i as i32 * lay.row - v.top;
            let r = RECT { left: lay.list.left, top: y, right: lay.list.right - p(8), bottom: y + lay.row };
            let on = v.sel == Some(i);
            let lit = v.focus == 0;
            if on { round(dc, r, 6.0 * v.s, if lit { c.accent } else { c.text }, if lit { 255 } else { 40 }, 0.0); } else if hot(Hit::Row(i)) { round(dc, r, 6.0 * v.s, c.text, 14, 0.0); }
            let off = v.mode == Mode::Folder && !item.dir;
            let ink = if on && lit { on_accent() } else if off { mix(c.bg, c.text, 0.4) } else { c.text };
            let faint = if on && lit { mix(on_accent(), c.accent, 0.2) } else if off { ink } else { c.dim };
            blit(dc, lay.cols[0].0.left, y + (lay.row - n) / 2, n, icons.of(&v.folder, item, n), if off { 110 } else { 255 });
            text(dc, &item.name, v.fonts.text, RECT { left: lay.cols[0].0.left + n + p(8), right: lay.cols[0].0.right - p(8), ..r }, ink, DT_LEFT);
            if lay.cols[1].0.right > lay.cols[1].0.left { text(dc, &when(item.time), v.fonts.text, RECT { left: lay.cols[1].0.left, right: lay.cols[1].0.right, ..r }, faint, DT_LEFT); }
            if !item.dir && lay.cols[2].0.right - lay.cols[2].0.left > p(20) { text(dc, &size_text(item.size), v.fonts.text, RECT { left: lay.cols[2].0.left, right: lay.cols[2].0.right - p(4), ..r }, faint, DT_RIGHT); }
        }
        RestoreDC(dc, keep);
        if v.shown.is_empty() && !v.loading {
            let what = v.error.as_deref().unwrap_or(if v.query.is_empty() { texts::empty() } else { texts::nothing() });
            text(dc, what, v.fonts.text, RECT { bottom: lay.list.top + (lay.list.bottom - lay.list.top) * 4 / 5, ..lay.list }, c.dim, DT_CENTER);
        }
        if let Some(t) = lay.thumb(v.shown.len(), v.top) {
            let thin = RECT { left: t.right - p(if hot(Hit::Thumb) || v.drag.is_some() { 8 } else { 6 }), ..t };
            round(dc, thin, 4.0 * v.s, c.text, if hot(Hit::Thumb) || v.drag.is_some() { 120 } else { 70 }, 0.0);
        }
        fill(RECT { left: lay.side.right, top: h - p(58), right: w, bottom: h - p(58) + 1 }, c.line);
        let button = |r: RECT, label: &str, x: Hit, main: bool, on: bool| {
            if r.right <= r.left { return; }
            let (ground, ink) = if main && on { (c.accent, on_accent()) } else { (soft, if on { c.text } else { mix(c.bg, c.text, 0.35) }) };
            round(dc, r, 16.0 * v.s, ground, 255, 0.0);
            if on && hot(x) { round(dc, r, 16.0 * v.s, if main { rgb(255, 255, 255) } else { c.text }, 22, 0.0); }
            text(dc, label, v.fonts.text, RECT { left: r.left + p(12), right: r.right - p(12), ..r }, ink, DT_CENTER);
        };
        button(lay.ok, texts::action(v.mode), Hit::Accept, true, v.can_accept());
        button(lay.cancel, crate::alert::cancel(), Hit::Cancel, false, true);
        button(lay.new_folder, texts::new_folder(), Hit::NewFolder, false, v.error.is_none());
        if let Some(f) = v.filters.get(v.filter) { button(lay.filter, &format!("{}  \u{25BE}", f.0), Hit::Filter, false, true); }
    }
}
