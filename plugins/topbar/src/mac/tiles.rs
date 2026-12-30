//! The dock's icons as macOS Tahoe has them: every one a rounded square of the same size. An icon that already is a
//! square fills it and gets the shape cut in; any other (a round logo, a bare glyph) stands on a plain tile, as a Mac
//! does with apps that bring no icon of the right shape. Also the two icons that are the dock's own: Winder and Trash.
use super::*;
use super::icons::load_bitmap;
use windows_sys::Win32::Graphics::GdiPlus::{GdipDrawPath, GdipGetImageGraphicsContext, GdipGetImageHeight, GdipGetImageWidth};

const ARGB: i32 = 0x0026_200A; // PixelFormat32bppARGB

/// The icons the dock draws itself.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Own {
    Finder,
    Trash { full: bool },
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    App(isize),
    Own(Own),
}

/// A GDI+ bitmap and the pixels it reads from.
type Tile = (usize, Vec<u8>);

thread_local! {
    static TILES: RefCell<HashMap<(Key, i32, bool), Tile>> = RefCell::new(HashMap::new());
}

/// Drops the made tiles (the icons were loaded again: their handles may be reused).
pub(super) unsafe fn forget() {
    for (_, (b, _)) in TILES.take() {
        GdipDisposeImage(b as *mut GpImage);
    }
}

/// How much of the point (x, y), both -1..1 from the middle, is inside the shape: Apple's corners are a superellipse.
fn edge(x: f32, y: f32) -> f32 {
    (x.abs().powi(5) + y.abs().powi(5)).powf(0.2)
}

/// The shape as alpha 0..1 for an `n` px square, its edges smoothed over a pixel.
fn mask(n: i32) -> Vec<f32> {
    let half = n as f32 / 2.0;
    (0..n * n)
        .map(|i| {
            let (x, y) = (((i % n) as f32 + 0.5 - half) / half, ((i / n) as f32 + 0.5 - half) / half);
            ((1.0 - edge(x, y)) * half + 0.5).clamp(0.0, 1.0)
        })
        .collect()
}

/// What an icon's pixels say about its shape.
#[derive(Debug, PartialEq)]
struct Shape {
    /// The part that is not empty: left, top, width, height.
    area: [i32; 4],
    /// It fills that part like a (rounded) square does.
    square: bool,
    /// Its colours are light and pale: it needs a dark tile to be seen.
    pale: bool,
}

/// `px`: straight BGRA, `w` x `h`.
fn shape_of(px: &[u8], w: i32, h: i32) -> Option<Shape> {
    let (mut l, mut t, mut r, mut b) = (w, h, -1, -1);
    let (mut solid, mut lum, mut colour) = (0i64, 0i64, 0i64);
    for (i, p) in px.chunks_exact(4).enumerate() {
        if p[3] > 40 {
            let (x, y) = (i as i32 % w, i as i32 / w);
            (l, t, r, b) = (l.min(x), t.min(y), r.max(x), b.max(y));
            if p[3] > 200 {
                solid += 1;
            }
            let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
            lum += (i64::from(p[2]) * 299 + i64::from(p[1]) * 587 + i64::from(p[0]) * 114) / 1000;
            colour += i64::from(hi - lo);
        }
    }
    if r < l {
        return None;
    }
    let (aw, ah) = (r - l + 1, b - t + 1);
    let n = px.chunks_exact(4).filter(|p| p[3] > 40).count().max(1) as i64;
    let long = aw.max(ah) as f32;
    let square = (aw - ah).abs() as f32 <= long * 0.07 && solid as f32 >= aw as f32 * ah as f32 * 0.88;
    Some(Shape { area: [l, t, aw, ah], square, pale: lum / n > 205 && colour / n < 26 })
}

/// A rim of light along the upper left and lower right edge, as if the tile were glass. `px`: straight BGRA.
fn finish(px: &mut [u8], n: i32) {
    let shape = mask(n);
    let half = n as f32 / 2.0;
    let line = (n as f32 / 52.0).max(1.0);
    for (i, p) in px.chunks_exact_mut(4).enumerate() {
        let (x, y) = (((i as i32 % n) as f32 + 0.5 - half) / half, ((i as i32 / n) as f32 + 0.5 - half) / half);
        let deep = (1.0 - edge(x, y)) * half; // px from the edge inwards
        let near = (1.0 - (deep - 0.3).abs() / line).clamp(0.0, 1.0);
        let facing = ((x * 0.5 + y * 0.87).abs() / 1.1).clamp(0.0, 1.0).powi(2);
        let k = near * facing * 0.42;
        for c in &mut p[..3] {
            *c = (f32::from(*c) + (255.0 - f32::from(*c)) * k) as u8;
        }
        p[3] = (f32::from(p[3]) * shape[i]).round() as u8;
    }
}

/// A new straight-alpha picture of `n` px that `f` draws on.
unsafe fn picture(n: i32, f: impl FnOnce(*mut GpGraphics)) -> Option<Tile> {
    let mut px = vec![0u8; (n * n * 4) as usize];
    let mut b: *mut GpBitmap = null_mut();
    if GdipCreateBitmapFromScan0(n, n, n * 4, ARGB, px.as_mut_ptr(), &mut b) != 0 || b.is_null() {
        return None;
    }
    let mut g: *mut GpGraphics = null_mut();
    if GdipGetImageGraphicsContext(b as *mut GpImage, &mut g) == 0 && !g.is_null() {
        GdipSetSmoothingMode(g, SmoothingModeAntiAlias);
        GdipSetInterpolationMode(g, InterpolationModeHighQualityBicubic);
        GdipSetPixelOffsetMode(g, PixelOffsetModeHighQuality);
        f(g);
        GdipDeleteGraphics(g);
    }
    Some((b as usize, px))
}

/// An upright gradient over the whole picture, 0xRRGGBB at the top and at the bottom.
fn gradient(px: &mut [u8], n: i32, top: u32, bottom: u32) {
    for (i, p) in px.chunks_exact_mut(4).enumerate() {
        let k = (i as i32 / n) as f32 / (n - 1).max(1) as f32;
        for (c, s) in [0, 8, 16].into_iter().enumerate() {
            let (a, b) = ((top >> s & 255) as f32, (bottom >> s & 255) as f32);
            p[c] = (a + (b - a) * k).round() as u8;
        }
        p[3] = 255;
    }
}

/// `over` (straight BGRA) laid on the opaque `under`.
fn lay(under: &mut [u8], over: &[u8]) {
    for (u, o) in under.chunks_exact_mut(4).zip(over.chunks_exact(4)) {
        let a = u32::from(o[3]);
        for c in 0..3 {
            u[c] = ((u32::from(o[c]) * a + u32::from(u[c]) * (255 - a) + 127) / 255) as u8;
        }
    }
}

unsafe fn app_tile(ic: HICON, n: i32, dark: bool) -> Option<Tile> {
    let (b, px) = load_bitmap(ic)?;
    let (mut w, mut h) = (0u32, 0u32);
    GdipGetImageWidth(b as *mut GpImage, &mut w);
    GdipGetImageHeight(b as *mut GpImage, &mut h);
    let shape = shape_of(&px, w as i32, h as i32);
    let made = shape.and_then(|s| {
        let [l, t, aw, ah] = s.area.map(|v| v as f32);
        let fit = if s.square { n as f32 } else { n as f32 * 0.72 };
        let k = fit / aw.max(ah);
        let (dw, dh) = (aw * k, ah * k);
        // a square one runs a little over the edges: its own rounded corners are then outside the shape cut in below
        let grow = if s.square { n as f32 * 0.035 } else { 0.0 };
        let (x, y) = ((n as f32 - dw) / 2.0 - grow, (n as f32 - dh) / 2.0 - grow);
        let art = picture(n, |g| {
            GdipDrawImageRectRect(g, b as *mut GpImage, x, y, dw + 2.0 * grow, dh + 2.0 * grow, l, t, aw, ah, UnitPixel, null_mut(), 0, null_mut());
        })?;
        GdipDisposeImage(art.0 as *mut GpImage);
        let (top, bottom) = if s.pale || dark && !s.square { (0x46_46_4A, 0x1F_1F_22) } else { (0xFF_FF_FF, 0xE6_E7_EB) };
        let (tile, mut px) = picture(n, |_| {})?;
        if s.square {
            px.copy_from_slice(&art.1);
        } else {
            gradient(&mut px, n, top, bottom);
            lay(&mut px, &art.1);
        }
        finish(&mut px, n);
        Some((tile, px))
    });
    GdipDisposeImage(b as *mut GpImage);
    made
}

unsafe fn solid(g: *mut GpGraphics, c: u32, path: *mut GpPath) {
    let mut br: *mut GpSolidFill = null_mut();
    GdipCreateSolidFill(c, &mut br);
    GdipFillPath(g, br as *mut GpBrush, path);
    GdipDeleteBrush(br as *mut GpBrush);
}

/// Winder: its folder.
unsafe fn finder(n: i32) -> Option<Tile> {
    let (tile, mut px) = picture(n, |_| {})?;
    px.copy_from_slice(&face::pixels(n));
    finish(&mut px, n);
    Some((tile, px))
}

/// Whether the button is the file manager's, Windows' or ours: it gets Winder's icon.
pub(super) unsafe fn is_finder(b: &Btn) -> bool {
    if let Some(p) = b.pin {
        return PINS.with_borrow(|pins| pins.get(p).is_some_and(|p| p.file_manager));
    }
    b.wins.first().is_some_and(|&w| {
        let mut c = [0u16; 32];
        let n = GetClassNameW(w, c.as_mut_ptr(), c.len() as i32).max(0) as usize;
        matches!(String::from_utf16_lossy(&c[..n]).as_str(), "CabinetWClass" | "RustExplorer")
    })
}

/// The bin: a glass bucket, wider at the top; crumpled paper looks out of a full one.
unsafe fn trash(n: i32, full: bool) -> Option<Tile> {
    let s = n as f32;
    picture(n, |g| {
        let quad = |p: [f32; 8]| {
            let mut path: *mut GpPath = null_mut();
            GdipCreatePath(FillModeAlternate, &mut path);
            for i in 0..4 {
                let j = (i + 1) % 4;
                windows_sys::Win32::Graphics::GdiPlus::GdipAddPathLine(path, p[i * 2] * s, p[i * 2 + 1] * s, p[j * 2] * s, p[j * 2 + 1] * s);
            }
            GdipClosePathFigure(path);
            path
        };
        let mut pen: *mut GpPen = null_mut();
        GdipCreatePen1(0xE6FF_FFFF, (s * 0.028).max(1.0), UnitPixel, &mut pen);
        if full {
            for (x, y, r, c) in [(0.27, 0.06, 0.24, 0xFFF4_F5F8), (0.46, 0.02, 0.27, 0xFFFF_FFFF), (0.38, 0.12, 0.24, 0xFFDD_E0E6)] {
                let p = round_path(x * s, y * s, r * s, r * s, r * s * 0.3);
                solid(g, c, p);
                GdipDeletePath(p);
            }
        }
        let body = quad([0.14, 0.20, 0.86, 0.20, 0.76, 0.96, 0.24, 0.96]);
        solid(g, 0x9CE9_EDF3, body);
        GdipDrawPath(g, pen, body);
        GdipDeletePath(body);
        // the ribs, and the shine down the left side
        for (x, c) in [(0.36, 0x55FF_FFFFu32), (0.50, 0x55FF_FFFF), (0.64, 0x55FF_FFFF)] {
            let lean = (x - 0.5) * 0.24;
            let p = quad([x - 0.018, 0.30, x + 0.018, 0.30, x + 0.014 - lean, 0.88, x - 0.014 - lean, 0.88]);
            solid(g, c, p);
            GdipDeletePath(p);
        }
        let rim = round_path(0.10 * s, 0.14 * s, 0.80 * s, 0.11 * s, 0.055 * s);
        solid(g, 0xF2F7_F8FB, rim);
        GdipDeletePath(rim);
        GdipDeletePen(pen);
    })
}

unsafe fn show(dc: HDC, key: Key, x: f32, y: f32, s: f32, pressed: f32, make: impl FnOnce(i32, bool) -> Option<Tile>) -> bool {
    let (n, dark) = ((s.round() as i32).max(8), !style().light());
    let id = (key, n, dark);
    let known = TILES.with_borrow(|m| m.get(&id).map(|t| t.0));
    let b = match known {
        Some(b) => b,
        None => {
            let Some(t) = make(n, dark) else { return false };
            let b = t.0;
            TILES.with_borrow_mut(|m| {
                if m.len() > 300 {
                    m.drain().for_each(|(_, (b, _))| { GdipDisposeImage(b as *mut GpImage); });
                }
                m.insert(id, t);
            });
            b
        }
    };
    icons::draw_bitmap(dc, b as *mut GpBitmap, x, y, s, pressed)
}

/// Draws the app icon `ic` as a tile `s` px wide at (x, y); `pressed` 0..1 dims it.
pub(crate) unsafe fn draw_tile(dc: HDC, ic: HICON, x: f32, y: f32, s: f32, pressed: f32) {
    if ic.is_null() || !show(dc, Key::App(ic as isize), x, y, s, pressed, |n, dark| app_tile(ic, n, dark)) {
        draw_icon(dc, ic, x, y, s, pressed);
    }
}

/// Draws one of the dock's own icons.
pub(crate) unsafe fn draw_own(dc: HDC, own: Own, x: f32, y: f32, s: f32, pressed: f32) {
    show(dc, Key::Own(own), x, y, s, pressed, |n, _| match own {
        Own::Finder => finder(n),
        Own::Trash { full } => trash(n, full),
    });
}

/// Something is in the Recycle Bin. Asked every few seconds at most, away from the paint thread.
pub(crate) fn bin_full() -> bool {
    static FULL: AtomicBool = AtomicBool::new(false);
    static AT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    static BUSY: AtomicBool = AtomicBool::new(false);
    let now = unsafe { now_ms() };
    if now.saturating_sub(AT.load(Relaxed)) > 4000 || AT.load(Relaxed) == 0 {
        AT.store(now.max(1), Relaxed);
        crate::shared::spawn_one(&BUSY, || unsafe {
            let mut i: windows_sys::Win32::UI::Shell::SHQUERYRBINFO = zeroed();
            i.cbSize = size_of::<windows_sys::Win32::UI::Shell::SHQUERYRBINFO>() as u32;
            if windows_sys::Win32::UI::Shell::SHQueryRecycleBinW(null(), &mut i) == 0 {
                let full = i.i64NumItems > 0;
                if FULL.swap(full, Relaxed) != full {
                    InvalidateRect(BAR.load(Relaxed) as HWND, null(), 0);
                }
            }
        });
    }
    FULL.load(Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn icon(n: i32, inside: impl Fn(f32, f32) -> bool, c: [u8; 3]) -> Vec<u8> {
        (0..n * n)
            .flat_map(|i| {
                let (x, y) = (((i % n) as f32 + 0.5) / n as f32 * 2.0 - 1.0, ((i / n) as f32 + 0.5) / n as f32 * 2.0 - 1.0);
                [c[0], c[1], c[2], if inside(x, y) { 255 } else { 0 }]
            })
            .collect()
    }

    #[test]
    fn a_rounded_square_is_told_from_a_disc_and_a_wide_logo() {
        let red = [40, 40, 220];
        let of = |px: Vec<u8>| shape_of(&px, 64, 64).unwrap();
        assert!(of(icon(64, |x, y| edge(x, y) < 1.0, red)).square);
        assert!(!of(icon(64, |x, y| x.hypot(y) < 1.0, red)).square);
        assert!(!of(icon(64, |_, y| y.abs() < 0.4, red)).square);
        assert!(shape_of(&icon(64, |_, _| false, red), 64, 64).is_none());
    }

    #[test]
    fn a_square_with_air_around_it_is_measured_without_the_air() {
        let s = shape_of(&icon(64, |x, y| x.abs() < 0.5 && y.abs() < 0.5, [200, 60, 20]), 64, 64).unwrap();
        assert_eq!((s.area, s.square, s.pale), ([16, 16, 32, 32], true, false));
    }

    #[test]
    fn a_white_glyph_asks_for_a_dark_tile() {
        let glyph = |c| shape_of(&icon(64, |x, y| x.hypot(y) < 0.8, c), 64, 64).unwrap().pale;
        assert!(glyph([250, 250, 250]) && !glyph([0, 200, 255]) && !glyph([20, 20, 20]));
    }

    #[test]
    fn the_shape_is_full_in_the_middle_and_empty_in_the_corners() {
        let m = mask(48);
        assert_eq!((m[24 * 48 + 24], m[24 * 48 + 1]), (1.0, 1.0));
        assert_eq!((m[0], m[47], m[47 * 48]), (0.0, 0.0, 0.0));
    }
}
