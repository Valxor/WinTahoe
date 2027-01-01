//! Drawing the menu bar. It has no background of its own: the wallpaper shows through, as in macOS Tahoe. Text and
//! symbols are drawn white on black first, and how bright a pixel came out is how much of the ink colour it gets.
use super::*;
use super::layout::lay;
use windows_sys::Win32::Graphics::GdiPlus::{
    GdipCreateBitmapFromScan0, GdipDisposeImage, GdipDrawEllipse, GdipDrawPath, GdipGetImageGraphicsContext, GpBitmap, GpImage,
};

const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E_200B;
const WHITE: u32 = 0x00FF_FFFF;
const GREY: u32 = 0x0060_6060; // a switched-off part of a symbol, on the black layer

/// The bar's fonts: text, the app's name, small text, symbols.
unsafe fn fonts() -> [HFONT; 4] {
    thread_local! { static SET: Cell<([HFONT; 4], u64)> = const { Cell::new(([null_mut(); 4], 0)) }; }
    let key = key_of((SCALE.get().to_bits(), ui_face(), winrust_common::style::icon_face(), "menubar"));
    let (old, k) = SET.get();
    if k == key {
        return old;
    }
    old.iter().filter(|f| !f.is_null()).for_each(|&f| { DeleteObject(f); });
    let (face, glyphs) = (wide(ui_face()), wide(winrust_common::style::icon_face()));
    let font = |f: &[u16], px: f32, wt: i32| CreateFontW(-((px * SCALE.get()).round() as i32).max(1), 0, 0, 0, wt, 0, 0, 0, 1, 0, 0, 5, 0, f.as_ptr());
    let set = [font(&face, 13.0, 500), font(&face, 13.0, 700), font(&face, 11.0, 500), font(&glyphs, 15.0, 400)];
    SET.set((set, key));
    set
}

/// "Mon Dec 29  11:36", the day and the month in the order the region writes them.
unsafe fn clock_text() -> String {
    let time = clock_texts().0;
    if opt(Opt::NoClock) != 0 {
        return String::new();
    }
    let t = display_now();
    let mut order = [0u16; 4];
    GetLocaleInfoW(0x0400, 0x21, order.as_mut_ptr(), 4); // LOCALE_IDATE: 0 = the month first
    let format = if order[0] == b'0' as u16 { "ddd MMM d" } else { "ddd d MMM" };
    let mut b = [0u16; 60];
    let n = GetDateFormatW(winrust_common::date_locale(), 0, &t, wide(format).as_ptr(), b.as_mut_ptr(), 60).max(1) as usize - 1;
    format!("{}   {time}", String::from_utf16_lossy(&b[..n]))
}

/// Everything a frame shows, as one number: the bar is painted again when it changes.
pub(super) unsafe fn key() -> u64 {
    let (vol, muted) = VOL.get();
    let icons = bar_idx();
    let tray: Vec<isize> = TAPPS.with_borrow(|t| icons.iter().map(|&i| t[i].icon as isize).collect());
    let open = OPEN.get().map(|o| format!("{o:?}"));
    let net = format!("{:?}", net_key());
    key_of((FRONT.with_borrow(|f| f.name.clone()), clock_text(), (vol, muted), (BAT.get(), opt(Opt::NoBatteryPct)), net, tray, chevron_shown(), open, lang_text(), DARK.get(), (barmon::width(), SCALE.get().to_bits(), hide::ground())))
}

fn net_key() -> (u8, i32) {
    match net() {
        Link::Wifi(q) => (0, arcs_lit(q)),
        Link::NoInternet(q) => (1, arcs_lit(q)),
        Link::Offline => (2, 0),
        Link::Cable => (3, 0),
    }
}

/// How bright the wallpaper is under the bar, read off the bar's topmost row: nothing is ever drawn there.
pub(super) unsafe fn sample_wallpaper(hwnd: HWND) {
    let mut r: RECT = zeroed();
    GetWindowRect(hwnd, &mut r);
    let w = r.right - r.left;
    if w < 16 {
        return;
    }
    let screen = GetDC(null_mut());
    let dc = CreateCompatibleDC(screen);
    let (bmp, bits) = mac::dib(screen, w, 1);
    if !bits.is_null() {
        let old = SelectObject(dc, bmp);
        BitBlt(dc, 0, 0, w, 1, screen, r.left, r.top, SRCCOPY);
        GdiFlush();
        let row = std::slice::from_raw_parts(bits, w as usize);
        DARK.set(super::layout::dark_ink(brightness(row), DARK.get()));
        SelectObject(dc, old);
    }
    DeleteObject(bmp);
    DeleteDC(dc);
    ReleaseDC(null_mut(), screen);
}

/// The mean brightness of `px` (0xRRGGBB), 0 to 255.
fn brightness(px: &[u32]) -> u32 {
    let sum: u64 = px.iter().step_by(8).map(|p| u64::from((p >> 16 & 255) * 299 + (p >> 8 & 255) * 587 + (p & 255) * 114)).sum();
    (sum / 1000 / px.len().div_ceil(8).max(1) as u64) as u32
}

/// Measures the items and lays them out for a bar `w` px wide.
unsafe fn slots(dc: HDC, w: i32, f: &[HFONT; 4]) -> Vec<Slot> {
    let wide_of = |font: HFONT, s: &str| if s.is_empty() { 0 } else { text_size(dc, font, s).0 };
    let air = sc(20);
    let name = FRONT.with_borrow(|f| f.name.clone());
    let mut left = vec![(Item::Logo, sc(40)), (Item::App, wide_of(f[1], &name) + air)];
    left.extend(menus::titles().iter().enumerate().map(|(i, t)| (Item::Menu(i), wide_of(f[0], t) + air)));
    let mut right = Vec::new();
    // the language first: the now-playing widget stands right beside it (`publish`)
    if opt(Opt::NoLang) == 0 {
        right.push((Item::Lang, wide_of(f[2], &lang_text()) + sc(16)));
    }
    if chevron_shown() {
        right.push((Item::Chevron, sc(24)));
    }
    right.extend((0..bar_idx().len()).map(|k| (Item::Tray(k), sc(28))));
    if opt(Opt::NoSound) == 0 {
        right.push((Item::Volume, sc(30)));
    }
    if BAT.get().0 >= 0 {
        right.push((Item::Battery, battery::width(dc, f[0])));
    }
    if opt(Opt::NoNet) == 0 {
        right.push((Item::Network, sc(32)));
    }
    right.extend([(Item::Search, sc(30)), (Item::Control, sc(32))]);
    let clock = wide_of(f[0], &clock_text());
    if clock > 0 {
        right.push((Item::Clock, clock + sc(18)));
    }
    lay(w, sc(6), &left, &right)
}

/// The mark: Windows 11's four squares around (cx, cy), on whole pixels so that the gap between them stays sharp.
unsafe fn windows_logo(dc: HDC, cx: f32, cy: f32) {
    for r in logo_squares(cx, cy, SCALE.get()) {
        fill(dc, r, WHITE, 0);
    }
}

fn logo_squares(cx: f32, cy: f32, scale: f32) -> [RECT; 4] {
    let (side, gap) = ((7.0 * scale).round() as i32, scale.round().max(1.0) as i32);
    let all = 2 * side + gap;
    let (x, y) = ((cx - all as f32 / 2.0).round() as i32, (cy - all as f32 / 2.0).round() as i32);
    [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(i, j)| {
        let (l, t) = (x + i * (side + gap), y + j * (side + gap));
        RECT { left: l, top: t, right: l + side, bottom: t + side }
    })
}

/// The control centre: two switches, one on and one off.
unsafe fn switches(dc: HDC, cx: f32, cy: f32) {
    let u = SCALE.get();
    let (w, h, gap) = (15.0 * u, 6.0 * u, 2.0 * u);
    let g = mac::canvas(dc);
    if g.is_null() {
        return;
    }
    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(0xFFFF_FFFF, 1.2 * u, UnitPixel, &mut pen);
    let mut white: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(0xFFFF_FFFF, &mut white);
    let mut black: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(0xFF00_0000, &mut black);
    let x = cx - w / 2.0;
    for (i, on) in [(0, false), (1, true)] {
        let y = cy - h - gap / 2.0 + i as f32 * (h + gap);
        let pill = mac::round_path(x, y, w, h, h / 2.0);
        let r = h * 0.5;
        if on {
            GdipFillPath(g, white as *mut GpBrush, pill);
            GdipFillEllipse(g, black as *mut GpBrush, x + w - h + r * 0.5, y + r * 0.5, r, r);
        } else {
            GdipDrawPath(g, pen, pill);
            GdipFillEllipse(g, white as *mut GpBrush, x + r * 0.5, y + r * 0.5, r, r);
        }
        GdipDeletePath(pill);
    }
    GdipDeletePen(pen);
    GdipDeleteBrush(white as *mut GpBrush);
    GdipDeleteBrush(black as *mut GpBrush);
    GdipDeleteGraphics(g);
}

unsafe fn lens(dc: HDC, cx: f32, cy: f32) {
    let g = mac::canvas(dc);
    if g.is_null() {
        return;
    }
    let u = SCALE.get();
    let mut pen: *mut GpPen = null_mut();
    GdipCreatePen1(0xFFFF_FFFF, 1.6 * u, UnitPixel, &mut pen);
    GdipSetPenEndCap(pen, LineCapRound);
    let d = 9.5 * u;
    let (x, y) = (cx - 6.5 * u, cy - 6.5 * u);
    GdipDrawEllipse(g, pen, x, y, d, d);
    GdipDrawLine(g, pen, x + d * 0.87, y + d * 0.87, x + 13.0 * u, y + 13.0 * u);
    GdipDeletePen(pen);
    GdipDeleteGraphics(g);
}

/// The ink layer: text and symbols, white on black.
unsafe fn ink(dc: HDC, slots: &[Slot], h: i32, f: &[HFONT; 4]) {
    let mid = h as f32 / 2.0;
    let put = |font: HFONT, s: &str, sl: &Slot| {
        SelectObject(dc, font);
        text(dc, s, RECT { left: sl.x, top: 0, right: sl.x + sl.w, bottom: h }, WHITE, DT_CENTER | DT_NOCLIP);
    };
    let titles = menus::titles();
    for s in slots {
        let cx = s.x as f32 + s.w as f32 / 2.0;
        match s.item {
            Item::Logo => windows_logo(dc, cx, mid),
            Item::App => put(f[1], &FRONT.with_borrow(|f| f.name.clone()), s),
            Item::Menu(i) => put(f[0], titles[i], s),
            Item::Chevron => chevron(dc, cx as i32, mid as i32, sc(4), 180.0, WHITE),
            Item::Tray(_) | Item::Clear => {} // the icons in their own colours, over the finished layer
            Item::Lang => put(f[2], &lang_text(), s),
            Item::Volume => {
                let (vol, muted) = VOL.get();
                put(f[3], if muted || vol == 0 { "\u{E74F}" } else if vol < 34 { "\u{E993}" } else if vol < 67 { "\u{E994}" } else { "\u{E995}" }, s);
            }
            Item::Battery => battery::draw(dc, s.x, h, f[0]),
            Item::Network => match net() {
                Link::Wifi(q) => wifi_glyph(dc, cx as i32, mid as i32, sc(12), arcs_lit(q), WHITE, GREY, 0),
                Link::NoInternet(q) => wifi_glyph(dc, cx as i32, mid as i32, sc(12), arcs_lit(q), GREY, GREY, 2),
                Link::Offline => wifi_glyph(dc, cx as i32, mid as i32, sc(12), 0, WHITE, GREY, 1),
                Link::Cable => put(f[3], "\u{E839}", s),
            },
            Item::Search => lens(dc, cx, mid),
            Item::Control => switches(dc, cx, mid),
            Item::Clock => put(f[0], &clock_text(), s),
        }
    }
    GdiFlush();
}

/// A pixel of the ink layer as the finished one: `ink` as strong as the layer is bright there, over `under`.
fn over(under: u32, ink: u32, layer: u32) -> u32 {
    let a = (layer >> 16 & 255).max(layer >> 8 & 255).max(layer & 255);
    let ch = |s: u32| ((ink >> s & 255) * a + (under >> s & 255) * (255 - a) + 127) / 255;
    ((a * 255 + (under >> 24) * (255 - a) + 127) / 255) << 24 | ch(16) << 16 | ch(8) << 8 | ch(0)
}

/// Draws the whole bar into `out` (premultiplied BGRA, `w` x `h`).
unsafe fn frame(out: &mut [u32], w: i32, h: i32) -> Vec<Slot> {
    let f = fonts();
    let screen = GetDC(null_mut());
    let dc = CreateCompatibleDC(screen);
    let (bmp, bits) = mac::dib(screen, w, h);
    ReleaseDC(null_mut(), screen);
    if bits.is_null() {
        DeleteObject(bmp);
        DeleteDC(dc);
        return Vec::new();
    }
    let old = SelectObject(dc, bmp);
    SetBkMode(dc, TRANSPARENT as i32);
    let list = slots(dc, w, &f);
    let layer = std::slice::from_raw_parts_mut(bits, (w * h) as usize);
    // the open item's capsule
    let ground = hide::ground();
    out.fill(ground);
    if ground >> 24 > 1 {
        // over a window: a hairline where the bar ends
        let line = if DARK.get() { 0 } else { 0x00FF_FFFF };
        out[((h - 1) * w) as usize..].iter_mut().for_each(|o| *o = over(*o, line, 28));
    }
    if let Some(s) = OPEN.get().and_then(|o| list.iter().find(|s| s.item == o)) {
        layer.fill(0);
        mac::fill_round(dc, s.x as f32, sc(3) as f32, s.w as f32, (h - 2 * sc(3)) as f32, (h - 2 * sc(3)) as f32 / 2.0, WHITE, 1.0);
        GdiFlush();
        for (o, &l) in out.iter_mut().zip(layer.iter()) {
            let a = (l & 255) * if DARK.get() { 26 } else { 56 } / 255;
            if a > 1 {
                *o = over(*o, if DARK.get() { 0 } else { 0x00FF_FFFF }, a);
            }
        }
    }
    layer.fill(0);
    ink(dc, &list, h, &f);
    let colour = if DARK.get() { 0x0010_1012 } else { 0x00FF_FFFF };
    for (o, &l) in out.iter_mut().zip(layer.iter()) {
        if l & 0x00FF_FFFF != 0 {
            *o = over(*o, colour, l);
        }
    }
    SelectObject(dc, old);
    DeleteObject(bmp);
    DeleteDC(dc);
    tray_icons(out, w, h, &list);
    list
}

unsafe fn tray_icons(out: &mut [u32], w: i32, h: i32, list: &[Slot]) {
    let icons = bar_idx();
    if icons.is_empty() {
        return;
    }
    let mut b: *mut GpBitmap = null_mut();
    if GdipCreateBitmapFromScan0(w, h, w * 4, PIXEL_FORMAT_32BPP_PARGB, out.as_mut_ptr() as *mut u8, &mut b) != 0 || b.is_null() {
        return;
    }
    let mut g: *mut GpGraphics = null_mut();
    if GdipGetImageGraphicsContext(b as *mut GpImage, &mut g) == 0 && !g.is_null() {
        let size = sc(tray_px()) as f32;
        for s in list {
            let Item::Tray(k) = s.item else { continue };
            let ic = icons.get(k).and_then(|&i| TAPPS.with_borrow(|t| t.get(i).map(|t| t.icon))).unwrap_or(null_mut());
            mac::draw_tray_icon_on(g, ic, s.x as f32 + (s.w as f32 - size) / 2.0, (h as f32 - size) / 2.0, size);
        }
        GdipDeleteGraphics(g);
    }
    GdipDisposeImage(b as *mut GpImage);
}

/// Tells the now-playing widget, a program of its own, which part of the bar is free (client px) and the ink's colour:
/// properties of the window, as other programs can read them without asking the bar.
unsafe fn publish(hwnd: HWND, list: &[Slot]) {
    let Some((from, to)) = super::layout::clear(list) else { return };
    for (name, v) in [("WinRustMenusEnd", from.max(1)), ("WinRustStatusLeft", to.max(1)), ("WinRustInk", 1 + i32::from(DARK.get()))] {
        SetPropW(hwnd, wide(name).as_ptr(), v as isize as _);
    }
    publish_part(hwnd);
}

/// How much of the bar is out, 1 (nothing) to 1001 (all of it): the widget slides with it.
pub(super) unsafe fn publish_part(hwnd: HWND) {
    SetPropW(hwnd, wide("WinRustBarPart").as_ptr(), (1 + (hide::part() * 1000.0) as isize) as _);
}

/// On its way in or out the bar shows its lower rows only, at the top of its window, which stays where it is: moved up
/// it would show on a monitor above.
fn slide_up(px: &mut [u32], gone: usize) {
    let (all, gone) = (px.len(), gone.min(px.len()));
    if gone > 0 {
        px.copy_within(gone.., 0);
        px[all - gone..].fill(0);
    }
}

pub(super) unsafe fn paint(hwnd: HWND) {
    let mut r: RECT = zeroed();
    GetWindowRect(hwnd, &mut r);
    let (w, h) = (r.right - r.left, r.bottom - r.top);
    if w < 16 || h < 8 {
        return;
    }
    let screen = GetDC(null_mut());
    let dc = CreateCompatibleDC(screen);
    let (bmp, bits) = mac::dib(screen, w, h);
    if !bits.is_null() {
        let old = SelectObject(dc, bmp);
        let px = std::slice::from_raw_parts_mut(bits, (w * h) as usize);
        let list = frame(px, w, h);
        slide_up(px, (hide::above(h) * w) as usize);
        publish(hwnd, &list);
        SLOTS.set(list);
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        UpdateLayeredWindow(hwnd, null_mut(), &POINT { x: r.left, y: r.top }, &SIZE { cx: w, cy: h }, dc, &POINT { x: 0, y: 0 }, 0, &blend, ULW_ALPHA);
        SelectObject(dc, old);
    }
    DeleteObject(bmp);
    DeleteDC(dc);
    ReleaseDC(null_mut(), screen);
}

/// The bar as it would be painted, `w` px wide, with its first menu's title pressed: (premultiplied BGRA, height).
pub(super) unsafe fn preview(app: &str, dark: bool, w: i32) -> (Vec<u32>, i32) {
    FRONT.set(Front { window: 0, name: app.into() });
    DARK.set(dark);
    OPEN.set(Some(Item::Menu(0)));
    let h = sc(HEIGHT);
    let mut px = vec![0u32; (w * h) as usize];
    frame(&mut px, w, h);
    (px, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_ink_covers_and_no_ink_leaves_what_was_there() {
        assert_eq!(over(0x0100_0000, 0x00FF_FFFF, 0x00FF_FFFF), 0xFFFF_FFFF);
        assert_eq!(over(0x3838_3838, 0x0010_1012, 0), 0x3838_3838);
        let half = over(0, 0x00FF_FFFF, 0x0080_8080);
        assert_eq!((half >> 24, half & 255), (128, 128)); // premultiplied: the colour never exceeds the alpha
    }

    #[test]
    fn a_sliding_bar_shows_its_lower_rows_first() {
        let mut px = [1, 1, 2, 2, 3, 3];
        slide_up(&mut px, 4);
        assert_eq!(px, [3, 3, 0, 0, 0, 0]);
        slide_up(&mut px, 99);
        assert_eq!(px, [0; 6]);
    }

    #[test]
    fn the_logo_is_four_equal_squares_in_the_middle_at_any_scale() {
        for scale in [1.0, 1.25, 1.5, 2.0] {
            let q = logo_squares(20.0 * scale, 14.0 * scale, scale);
            let side = q[0].right - q[0].left;
            assert!(q.iter().all(|r| r.right - r.left == side && r.bottom - r.top == side));
            assert!(q[1].left > q[0].right && q[1].left - q[0].right == q[2].top - q[0].bottom); // one gap, both ways
            assert!(((q[0].left + q[3].right) as f32 / 2.0 - 20.0 * scale).abs() <= 1.0);
            assert!(q[0].top >= 0 && q[3].bottom <= (HEIGHT as f32 * scale) as i32);
        }
    }

    #[test]
    fn brightness_is_the_mean_of_the_row() {
        assert_eq!(brightness(&[0x00FF_FFFF; 64]), 255);
        assert_eq!(brightness(&[0; 64]), 0);
        assert_eq!(brightness(&[0x0000_80FF; 64]), (128 * 587 + 255 * 114) / 1000);
    }
}
