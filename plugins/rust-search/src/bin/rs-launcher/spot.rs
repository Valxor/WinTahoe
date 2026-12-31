//! The card of the macOS style, as Spotlight: a bar of glass in the middle of the screen that grows with what it finds.
//! Its window has an alpha of its own (`UpdateLayeredWindow`), so the round corners are smooth. The glass is the one of the
//! bar's panels (`winrust_common::glass`), over a copy of the screen taken when the card opens.
use crate::*;
use winrust_common::glass::screen::{self, Backdrop, Place, ROOM};
use winrust_common::style::{Curve, coverage, mac_light};

const RADIUS: f32 = 26.0;

/// What the card is made of: the screen behind its place, the pane worked out last, and what of it the frame shows.
#[derive(Default)]
struct Glass {
    behind: Option<Backdrop>,
    at: Option<(Place, f32)>,
    pane: Vec<u32>, // premultiplied 0xAARRGGBB
    shown: Vec<u32>, // the pane at the height of this frame
}

struct Frame {
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut u32,
    w: i32,
    h: i32,
}

thread_local! {
    static GLASS: RefCell<Glass> = RefCell::default();
    static FRAME: Cell<Option<Frame>> = const { Cell::new(None) };
}

unsafe fn dib(w: i32, h: i32) -> Option<Frame> {
    let mut bi: BITMAPINFO = zeroed();
    bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..zeroed() };
    let mut bits = null_mut();
    let bmp = CreateDIBSection(null_mut(), &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if bmp.is_null() || bits.is_null() {
        return None;
    }
    let dc = CreateCompatibleDC(null_mut());
    SelectObject(dc, bmp);
    Some(Frame { dc, bmp, bits: bits as *mut u32, w, h })
}

unsafe fn drop_frame(f: Frame) {
    DeleteDC(f.dc); // first: a bitmap still selected is not deleted
    DeleteObject(f.bmp);
}

/// Where the card goes in the work area: its bar in the middle of the screen, or higher when a full list needs the room.
pub(crate) fn top(work: &RECT, scale: f32) -> i32 {
    let p = |v: i32| (v as f32 * scale).round() as i32;
    let high = work.bottom - work.top;
    let full = p(INPUT_H + PAD + MAX_ROWS as i32 * ROW_H + 2 * FOOT_H + 2 * PAD);
    work.top + ((high - p(INPUT_H)) / 2).min(high - full).max(high / 5)
}

/// Copies what is behind the card's place, before it shows there.
pub(crate) fn look(x: i32, y: i32, w: i32, h: i32) {
    let room = (ROOM as f32 * st(|s| s.scale)).round() as i32;
    let behind = screen::on().then(|| Backdrop::take(x - room, y - room, w + 2 * room, h + 2 * room)).flatten();
    GLASS.set(Glass { behind, ..Glass::default() });
}

/// `pane` (`w` px wide) at the lesser height `h`: its upper part and its lower edge, one fading into the other.
fn shorter(pane: &[u32], w: i32, h: i32, scale: f32) -> Vec<u32> {
    let high = pane.len() as i32 / w.max(1);
    if h >= high { return pane.to_vec(); }
    let edge = ((40.0 * scale) as i32).min(h / 2);
    let fade = ((24.0 * scale) as i32).min(h / 2 - edge).max(0);
    let row = |y: i32| &pane[(y * w) as usize..((y + 1) * w) as usize];
    let mut out = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        let (above, below) = (row(y), row(high - h + y));
        let k = (y - (h - edge - fade)) * 256 / (fade + 1);
        match k {
            ..=0 => out.extend_from_slice(above),
            256.. => out.extend_from_slice(below),
            k => out.extend(above.iter().zip(below).map(|(&a, &b)| {
                let c = |s: u32| ((a >> s & 255) * (256 - k as u32) + (b >> s & 255) * k as u32) >> 8 << s;
                c(24) | c(16) | c(8) | c(0)
            })),
        }
    }
    out
}

/// Lays the glass under a frame `w` x `h` whose place on the screen is (x, y). While the card moves to the height `goal`
/// one pane is cut to every height on the way. False: no glass, a plain ground.
fn under(out: &mut [u32], (x, y, w, h): (i32, i32, i32, i32), goal: i32, scale: f32) -> bool {
    GLASS.with_borrow_mut(|g| {
        let place = |h| Place { x, y, w, h, radius: (RADIUS * scale).round() as i32 };
        // on the way down the pane of before is tall enough; else the one the card comes to rest with
        let fits = g.at.is_some_and(|(p, s)| s == scale && place(p.h) == p && if h == goal { p.h == h } else { p.h >= h.max(goal) });
        if !fits {
            let want = place(if h == goal { h } else { h.max(goal) });
            g.pane = g.behind.as_ref().map(|b| b.pane(want, scale, true)).unwrap_or_default();
            g.at = Some((want, scale));
        }
        if g.pane.len() < out.len() || g.pane.is_empty() {
            out.fill(argb(c_bg()));
            return false;
        }
        g.shown = shorter(&g.pane, w, h, scale);
        out.copy_from_slice(&g.shown);
        true
    })
}

/// Puts the alpha right that GDI left at 0 where it drew: solid inside, the soft corners as they were cut.
fn settle(out: &mut [u32]) {
    GLASS.with_borrow(|g| {
        for (p, &glass) in out.iter_mut().zip(&g.shown) {
            *p = if glass >> 24 == 255 { *p | 0xFF00_0000 } else { glass };
        }
    });
}

/// The same for a plain card: solid, a fine light line along the edge, soft round corners.
fn finish(out: &mut [u32], w: i32, h: i32, scale: f32, light: bool) {
    let curve = Curve::new(w as f32, h as f32, (RADIUS * scale).min(h as f32 / 2.0));
    let reach = curve.parts().0.ceil() as i32;
    let edge = 3;
    let strength = if light { 0.55 } else { 0.24 };
    for y in 0..h {
        let row = &mut out[(y * w) as usize..(y * w + w) as usize];
        row.iter_mut().for_each(|p| *p |= 0xFF00_0000);
        let side = if y < reach || y >= h - reach { reach } else { edge };
        let whole = y < edge || y >= h - edge;
        for x in 0..w {
            if !whole && x >= side && x < w - side {
                continue;
            }
            let d = curve.distance(x as f32 + 0.5, y as f32 + 0.5);
            let a = coverage(d);
            let line = strength * (-((d + 0.6) / 0.75).powi(2)).exp();
            let p = row[x as usize];
            let k = |s: u32| { let c = (p >> s & 255) as f32; ((c + (255.0 - c) * line) * a).round() as u32 };
            row[x as usize] = ((a * 255.0).round() as u32) << 24 | k(16) << 16 | k(8) << 8 | k(0);
        }
    }
}

/// Paints the card at its present size and strength and hands it to Windows.
pub(crate) unsafe fn present(h: HWND) {
    let (w, hgt, goal, scale, alpha, at) = st(|s| ((W as f32 * s.scale) as i32, s.height.round() as i32, s.th.round() as i32, s.scale, s.alpha, (s.x, s.y)));
    if w <= 0 || hgt <= 0 {
        return;
    }
    let mut frame = FRAME.take();
    if frame.as_ref().is_none_or(|f| f.w != w || f.h < hgt) {
        if let Some(f) = frame.take() {
            drop_frame(f);
        }
        frame = dib(w, hgt.max(st(|s| s.room)));
    }
    let Some(f) = frame else { return };
    paint_into(&f, hgt, goal, at, scale, &view());
    let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (alpha * 255.0).round() as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
    UpdateLayeredWindow(h, null_mut(), null(), &SIZE { cx: w, cy: hgt }, f.dc, &POINT { x: 0, y: 0 }, 0, &blend, ULW_ALPHA);
    FRAME.set(Some(f));
}

unsafe fn paint_into(f: &Frame, h: i32, goal: i32, (x, y): (i32, i32), scale: f32, v: &View) {
    GdiFlush();
    let px = std::slice::from_raw_parts_mut(f.bits, (f.w * h.min(f.h)) as usize);
    let glass = under(px, (x, y, f.w, h.min(f.h)), goal, scale);
    draw(f.dc, f.w, h, v);
    GdiFlush();
    if glass { settle(px) } else { finish(px, f.w, h.min(f.h), scale, mac_light()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_is_in_the_middle_unless_a_full_list_needs_the_room() {
        let screen = |h: i32| RECT { left: 0, top: 28, right: 2560, bottom: 28 + h };
        assert_eq!(top(&screen(1300), 1.0), 28 + (1300 - INPUT_H) / 2);
        let small = screen(813);
        let y = top(&small, 1.0);
        assert!(y > 28 + 813 / 5 && y < 28 + 813 / 2);
        let mut s = St { scale: 1.0, spot: true, text: vec![97], results: vec![String::new(); 20], missing: vec!['D'], ..St::default() };
        s.room = small.bottom - y;
        assert!(target_height(&s) <= s.room as f32);
    }

    #[test]
    fn the_glass_follows_the_height_and_takes_its_colour_from_behind() {
        let behind = || Some(Backdrop::of(260, 200, vec![0x0020_40C0; 260 * 200]));
        GLASS.set(Glass { behind: behind(), ..Glass::default() });
        for h in [64, 120] {
            let mut px = vec![0u32; (200 * h) as usize];
            assert!(under(&mut px, (30, 30, 200, h), h, 1.0));
            let mid = px[(h / 2 * 200 + 100) as usize];
            assert!(mid & 255 > (mid >> 16 & 255) + 20, "{mid:x}");
            px[(h / 2 * 200 + 100) as usize] = 0x0011_2233; // as GDI leaves it
            settle(&mut px);
            assert_eq!((px[(h / 2 * 200 + 100) as usize], px[0]), (0xFF11_2233, 0));
        }
        GLASS.set(Glass::default());
        assert!(!under(&mut [0; 200 * 64], (0, 0, 200, 64), 64, 1.0), "nothing copied: a plain card");
    }

    #[test]
    fn the_frame_is_solid_inside_and_clear_at_the_corners() {
        let (w, h) = (200, 64);
        let mut px = vec![0x0020_2020u32; (w * h) as usize];
        finish(&mut px, w, h, 1.0, false);
        let at = |x: i32, y: i32| px[(y * w + x) as usize];
        assert_eq!((at(0, 0), at(100, 32)), (0, 0xFF20_2020));
        assert!(at(100, 0) >> 24 > 230 && at(100, 0) & 255 > 0x30); // the light line
        assert!(px.iter().all(|p| p & 255 <= p >> 24)); // premultiplied
    }

    #[test]
    fn a_moving_card_keeps_its_upper_part_and_its_lower_edge() {
        let (w, high) = (4, 300);
        let pane: Vec<u32> = (0..w * high).map(|i| 0xFF00_0000 | (i / w) as u32 >> 1).collect();
        for h in [64, 150, 299] {
            let v = shorter(&pane, w, h, 1.0);
            assert_eq!((v.len(), v[0], v.last()), ((w * h) as usize, pane[0], pane.last()), "{h}");
            assert!(v.windows(2).all(|p| p[0] <= p[1]), "{h}: the way from one to the other is even");
        }
        assert_eq!(shorter(&pane, w, high, 1.0), pane);
    }

    /// RS_SPOT_SHOT=<file.bmp>, RS_SPOT_ROWS=<n>: the card over a colourful ground, to look at.
    #[test]
    #[ignore = "writes a picture"]
    fn picture() {
        let Some(file) = std::env::var_os("RS_SPOT_SHOT") else { return };
        let rows: usize = std::env::var("RS_SPOT_ROWS").ok().and_then(|n| n.parse().ok()).unwrap_or(0);
        unsafe {
            let (mut token, mut input): (usize, GdiplusStartupInput) = (0, zeroed());
            input.GdiplusVersion = 1;
            GdiplusStartup(&mut token, &input, null_mut());
            st(|s| {
                (s.scale, s.spot, s.caret) = (1.0, true, true);
                s.results = (0..rows).map(|i| format!(r"C:\Users\Me\Documents\File {i}.txt")).collect();
                if rows > 0 { s.text = "file".encode_utf16().collect(); s.reset_edit(false); }
                s.height = target_height(s);
            });
            apply_style(null_mut());
            let (w, h) = (W, st(|s| s.height as i32));
            // RS_SPOT_GROUND=<file.bmp>: 32 bits, as large as the card
            let file_ground = std::env::var_os("RS_SPOT_GROUND").and_then(|f| fs::read(f).ok()).map(|b| b[54..].chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], 0])).collect::<Vec<u32>>());
            let ground = file_ground.filter(|g| g.len() >= (w * h) as usize).map_or_else(|| (0..w * h).map(|i| { let (x, y) = (i % w, i / w); ((x * 90 / w) as u32) << 16 | ((40 + y * 60 / h.max(1)) as u32) << 8 | (120 + x * 120 / w) as u32 }).collect(), |mut g: Vec<u32>| { g.truncate((w * h) as usize); g });
            GLASS.set(Glass { behind: Some(Backdrop::of(w, h, ground.clone())), ..Glass::default() });
            let t = std::time::Instant::now();
            assert!(under(&mut vec![0; (w * h) as usize], (0, 0, w, h), h, 1.0));
            println!("glass {w} x {h}: {:?}", t.elapsed());
            if h > 100 {
                let t = std::time::Instant::now();
                assert!(under(&mut vec![0; (w * (h - 40)) as usize], (0, 0, w, h - 40), h, 1.0));
                println!("on the way there: {:?}", t.elapsed());
            }
            let f = dib(w, h).unwrap();
            paint_into(&f, h, h, (0, 0), 1.0, &view());
            let px = std::slice::from_raw_parts(f.bits, (w * h) as usize);
            let bytes = (w * h * 4) as u32;
            let mut out = b"BM".to_vec();
            for v in [54 + bytes, 0, 54, 40, w as u32, (-h) as u32] { out.extend_from_slice(&v.to_le_bytes()); }
            out.extend_from_slice(&[1, 0, 32, 0]);
            for v in [0u32, bytes, 2835, 2835, 0, 0] { out.extend_from_slice(&v.to_le_bytes()); }
            for (&p, &g) in px.iter().zip(&ground) {
                let a = p >> 24;
                let c = |s: u32| (p >> s & 255) + (g >> s & 255) * (255 - a) / 255;
                out.extend_from_slice(&(0xFF00_0000 | c(16) << 16 | c(8) << 8 | c(0)).to_le_bytes());
            }
            fs::write(file, out).unwrap();
            drop_frame(f);
            st(|s| *s = St::default());
        }
    }
}
