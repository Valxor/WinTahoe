//! The rounded corners of a glass surface, cut along the very curve its rim was drawn on (`Curve`).
use winrust_common::style::{Curve, coverage};

/// Cuts the rounded corners into an opaque picture: soft edges, alpha premultiplied. Returns the solid span of each row.
pub(super) fn cut(px: &mut [u32], w: i32, h: i32, radius: i32) -> Vec<(i32, i32)> {
    let r = radius.clamp(0, w.min(h) / 2);
    let mut spans = vec![(0, w); h as usize];
    if r == 0 {
        return spans;
    }
    let curve = Curve::new(w as f32, h as f32, r as f32);
    let reach = (curve.parts().0.ceil() as i32).min(w / 2);
    for y in 0..h {
        if y >= reach && y < h - reach {
            continue;
        }
        let mut first = 0;
        for x in 0..reach {
            let Some(d) = curve.corner(x as f32 + 0.5, y as f32 + 0.5) else { continue };
            let a = coverage(d);
            if a >= 0.998 {
                continue;
            }
            first = x + 1;
            // the same on both sides: the left corner's pixel x mirrors to w - 1 - x
            for i in [(y * w + x) as usize, (y * w + w - 1 - x) as usize] {
                let p = px[i];
                let k = |c: u32| ((c & 255) as f32 * a).round() as u32;
                px[i] = ((a * 255.0).round() as u32) << 24 | k(p >> 16) << 16 | k(p >> 8) << 8 | k(p);
            }
        }
        spans[y as usize] = (first, w - first);
    }
    spans
}

/// Takes the backdrop back out of the corner pixels that the glass covers only in part. The render has it mixed in, and
/// `cut` lets the real one through: with both, the rim would fade twice there and look like a stair. `px` and `bg` are
/// RGBA rows of `row` px, `shape` the glass in them: x, y, width, height, corner radius.
pub(super) fn lift(px: &mut [u8], bg: &[u8], row: usize, shape: [f32; 5]) {
    let [x0, y0, w, h, radius] = shape;
    if radius <= 0.0 || w <= 0.0 || h <= 0.0 || px.len() != bg.len() {
        return;
    }
    let curve = Curve::new(w, h, radius);
    let reach = curve.parts().0.ceil() as usize;
    let (left, top, wide, high) = (x0 as usize, y0 as usize, w as usize, h as usize);
    for y in (0..high).filter(|&y| y < reach || y + reach >= high) {
        for x in (0..wide).filter(|&x| x < reach || x + reach >= wide) {
            let a = curve.corner(x as f32 + 0.5, y as f32 + 0.5).map_or(1.0, coverage);
            let i = ((top + y) * row + left + x) * 4;
            if !(0.02..0.998).contains(&a) || i + 3 >= px.len() {
                continue;
            }
            for c in i..i + 3 {
                px[c] = ((px[c] as f32 - bg[c] as f32 * (1.0 - a)) / a).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corners_are_cut_softly_and_straight_edges_stay_solid() {
        let (w, h) = (120, 56);
        let mut px = vec![0xFFFF_FFFFu32; (w * h) as usize];
        let spans = cut(&mut px, w, h, 17);
        let at = |x: i32, y: i32| px[(y * w + x) as usize] >> 24;
        assert_eq!((at(0, 0), at(w - 1, h - 1), at(w / 2, 0), at(0, h / 2)), (0, 0, 255, 255));
        for y in 0..h {
            assert!((0..w).all(|x| at(x, y) == at(w - 1 - x, y) && at(x, y) == at(x, h - 1 - y)));
            let (a, b) = spans[y as usize];
            assert!((a..b).all(|x| at(x, y) == 255));
        }
        // no jump from one row to the next: every row of a corner has a half covered pixel
        assert!((1..15).all(|y| (0..w / 2).any(|x| (20..236).contains(&at(x, y)))));
    }

    #[test]
    fn a_lifted_edge_pixel_is_the_glass_alone() {
        let (w, h) = (80usize, 60usize);
        let curve = Curve::new(w as f32, h as f32, 17.0);
        let bg = vec![40u8; w * h * 4];
        let mut px: Vec<u8> = (0..w * h).flat_map(|i| {
            let a = curve.corner((i % w) as f32 + 0.5, (i / w) as f32 + 0.5).map_or(1.0, coverage);
            [(200.0 * a + 40.0 * (1.0 - a)).round() as u8; 4]
        }).collect();
        lift(&mut px, &bg, w, [0.0, 0.0, w as f32, h as f32, 17.0]);
        for (i, p) in px.chunks(4).enumerate() {
            let a = curve.corner((i % w) as f32 + 0.5, (i / w) as f32 + 0.5).map_or(1.0, coverage);
            assert!(a < 0.15 || p[0].abs_diff(200) <= 4, "{} at coverage {a}", p[0]);
        }
    }
}
