//! The dock's icons as a Mac has them, all of the same size: a program is a rounded square (`app_tile`). A folder or a
//! document stands on the glass with its own outline, and so does a program when the switch in Settings is off.
//! Also the two icons that are the dock's own: Winder and Trash.
use super::*;
use super::icons::load_bitmap;
use i18n::app_tile::{self, edge};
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
    static TILES: RefCell<HashMap<(Key, i32, bool, bool), Tile>> = RefCell::new(HashMap::new());
}

/// Drops the made tiles (the icons were loaded again: their handles may be reused).
pub(super) unsafe fn forget() {
    for (_, (b, _)) in TILES.take() {
        GdipDisposeImage(b as *mut GpImage);
    }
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
}

/// `px`: straight BGRA, `w` x `h`.
fn shape_of(px: &[u8], w: i32, h: i32) -> Option<Shape> {
    let (mut l, mut t, mut r, mut b) = (w, h, -1, -1);
    let mut solid = 0i64;
    for (i, p) in px.chunks_exact(4).enumerate() {
        if p[3] > 40 {
            let (x, y) = (i as i32 % w, i as i32 / w);
            (l, t, r, b) = (l.min(x), t.min(y), r.max(x), b.max(y));
            if p[3] > 200 {
                solid += 1;
            }
        }
    }
    if r < l {
        return None;
    }
    let (aw, ah) = (r - l + 1, b - t + 1);
    let long = aw.max(ah) as f32;
    let square = (aw - ah).abs() as f32 <= long * 0.07 && solid as f32 >= aw as f32 * ah as f32 * 0.88;
    Some(Shape { area: [l, t, aw, ah], square })
}

/// A glyph all in black on dark glass, or all in white on light glass, cannot be seen: it takes the colour of the dock's
/// text. An icon with any other colour in it stays as it is. `px`: straight BGRA.
fn keep_visible(px: &mut [u8], dark: bool) {
    let lost = |p: &[u8]| {
        let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2]));
        hi - lo < 26 && if dark { hi < 62 } else { lo > 205 }
    };
    let (mut seen, mut faint) = (0usize, 0usize);
    for p in px.chunks_exact(4).filter(|p| p[3] > 96) {
        seen += 1;
        faint += usize::from(lost(p));
    }
    if seen == 0 || faint * 100 < seen * 97 {
        return;
    }
    let ink = if dark { [0xF5, 0xF5, 0xF5] } else { [0x24, 0x22, 0x22] };
    for p in px.chunks_exact_mut(4).filter(|p| p[3] > 0) {
        p[..3].copy_from_slice(&ink);
    }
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

/// A program's icon as a rounded square.
unsafe fn square(ic: HICON, n: i32) -> Option<Tile> {
    let (px, w, h) = app_tile::pixels(ic)?;
    let made = app_tile::tile(&px, w, h, n)?;
    let (b, mut px) = picture(n, |_| {})?;
    px.as_chunks_mut::<4>().0.iter_mut().zip(&made).for_each(|(p, c)| *p = c.to_le_bytes());
    Some((b, px))
}

unsafe fn bare(ic: HICON, n: i32, dark: bool, adapt: bool) -> Option<Tile> {
    let (b, px) = load_bitmap(ic)?;
    let (mut w, mut h) = (0u32, 0u32);
    GdipGetImageWidth(b as *mut GpImage, &mut w);
    GdipGetImageHeight(b as *mut GpImage, &mut h);
    let shape = shape_of(&px, w as i32, h as i32);
    let made = shape.and_then(|s| {
        let [l, t, aw, ah] = s.area.map(|v| v as f32);
        // a square one runs a little over the edges: its own rounded corners are then outside the shape cut in below.
        // Any other keeps a hair of air, for the soft edge or shadow it may have around it
        let k = n as f32 * if s.square { 1.07 } else { 0.96 } / aw.max(ah);
        let (x, y) = ((n as f32 - aw * k) / 2.0 - l * k, (n as f32 - ah * k) / 2.0 - t * k);
        let (w, h) = (w as f32, h as f32);
        let (tile, mut px) = picture(n, |g| {
            GdipDrawImageRectRect(g, b as *mut GpImage, x, y, w * k, h * k, 0.0, 0.0, w, h, UnitPixel, null_mut(), 0, null_mut());
        })?;
        if s.square {
            finish(&mut px, n);
        } else if adapt {
            keep_visible(&mut px, dark);
        }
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

/// Whether the button is a program's: anything but a pinned folder or document.
pub(super) fn is_app(b: &Btn) -> bool {
    b.pin.is_none_or(|p| PINS.with_borrow(|pins| pins.get(p).is_none_or(|p| p.target.is_empty() || app_tile::is_app(&p.target))))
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

unsafe fn show(dc: HDC, key: Key, x: f32, y: f32, s: f32, pressed: f32, make: impl FnOnce(i32, bool, bool) -> Option<Tile>) -> bool {
    let (n, dark, adapt) = ((s.round() as i32).max(8), !style().light(), opt(Opt::NoIconContrast) == 0);
    let id = (key, n, dark, adapt);
    let known = TILES.with_borrow(|m| m.get(&id).map(|t| t.0));
    let b = match known {
        Some(b) => b,
        None => {
            let Some(t) = make(n, dark, adapt) else { return false };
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

/// Draws the icon `ic` `s` px wide at (x, y); `pressed` 0..1 dims it. `app`: it is a program's.
pub(crate) unsafe fn draw_tile(dc: HDC, ic: HICON, x: f32, y: f32, s: f32, pressed: f32, app: bool) {
    let make = |n, dark, adapt| if app && app_tile::shaped() { square(ic, n) } else { bare(ic, n, dark, adapt) };
    if ic.is_null() || !show(dc, Key::App(ic as isize), x, y, s, pressed, make) {
        draw_icon(dc, ic, x, y, s, pressed);
    }
}

/// Draws one of the dock's own icons.
pub(crate) unsafe fn draw_own(dc: HDC, own: Own, x: f32, y: f32, s: f32, pressed: f32) {
    show(dc, Key::Own(own), x, y, s, pressed, |n, _, _| match own {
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
        assert_eq!((s.area, s.square), ([16, 16, 32, 32], true));
    }

    #[test]
    fn only_a_glyph_lost_on_the_glass_changes_its_colour() {
        let middle = |c, dark| {
            let mut px = icon(64, |x, y| x.hypot(y) < 0.8, c);
            keep_visible(&mut px, dark);
            assert_eq!(px[3], 0, "the corner stays transparent");
            px[(32 * 64 + 32) * 4]
        };
        assert_eq!((middle([250; 3], false), middle([10; 3], true)), (0x24, 0xF5));
        assert_eq!((middle([250; 3], true), middle([10; 3], false)), (250, 10));
        assert_eq!((middle([0, 200, 255], true), middle([0, 200, 255], false)), (0, 0));
        // a black disc with a white mark on it is seen by its mark
        let mut disc = icon(64, |x, y| x.hypot(y) < 0.8, [10; 3]);
        disc[30 * 64 * 4..34 * 64 * 4].chunks_exact_mut(4).filter(|p| p[3] > 0).for_each(|p| p[..3].fill(255));
        let before = disc.clone();
        keep_visible(&mut disc, true);
        assert_eq!(disc, before);
    }

    #[test]
    fn the_shape_is_full_in_the_middle_and_empty_in_the_corners() {
        let m = mask(48);
        assert_eq!((m[24 * 48 + 24], m[24 * 48 + 1]), (1.0, 1.0));
        assert_eq!((m[0], m[47], m[47 * 48]), (0.0, 0.0, 0.0));
    }
}
