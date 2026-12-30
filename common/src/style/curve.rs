//! The corner of the macOS style's surfaces: a curve that starts softly on the straight edge (a superellipse), not a
//! quarter of a circle. rust-glass draws its rim along the same curve, so a window cut with it keeps the rim whole.

/// A rectangle of `w` x `h` px with corners that look as round as a circle of `radius`.
#[derive(Clone, Copy, Debug)]
pub struct Curve {
    half: (f32, f32),
    r: f32,
    n: f32,
}

impl Curve {
    /// The numbers are those of rust-glass's `Corner::Radius` (a test of oxid-settings compares them).
    pub fn new(w: f32, h: f32, radius: f32) -> Self {
        let half = (w * 0.5, h * 0.5);
        let short = half.0.min(half.1);
        let want = radius * 1.35;
        let k = ((short - radius).max(0.0) / (want - radius).max(0.01)).clamp(0.0, 1.0);
        let round = radius.min(short);
        Self { half, r: (round + (want - round) * k).min(short).max(0.01), n: 2.0 + 0.83 * k }
    }

    /// How far the curve reaches along an edge, px, and its exponent.
    pub fn parts(&self) -> (f32, f32) {
        (self.r, self.n)
    }

    /// How far (x, y), counted from the top left corner, is from the outline: negative inside. None: beside a straight
    /// edge, where a window needs no cutting.
    pub fn corner(&self, x: f32, y: f32) -> Option<f32> {
        let q = |v: f32, half: f32| (v - half).abs() - (half - self.r);
        let (qx, qy) = (q(x, self.half.0), q(y, self.half.1));
        if qx <= 0.0 || qy <= 0.0 {
            return None;
        }
        let (u, v) = (qx / self.r, qy / self.r);
        let l = (u.powf(self.n) + v.powf(self.n)).powf(1.0 / self.n);
        let k = l.powf(1.0 - self.n) / self.r;
        let slope = (u.powf(self.n - 1.0) * k).hypot(v.powf(self.n - 1.0) * k);
        Some((l - 1.0) / slope.max(1e-5))
    }

    /// The same distance at any place, straight edges too.
    pub fn distance(&self, x: f32, y: f32) -> f32 {
        self.corner(x, y).unwrap_or_else(|| ((x - self.half.0).abs() - self.half.0).max((y - self.half.1).abs() - self.half.1))
    }
}

/// How much of a pixel whose middle is `d` px from the outline is covered: a little softer than one pixel, as in rust-glass.
pub fn coverage(d: f32) -> f32 {
    let t = ((0.72 - d) / 1.44).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_meets_the_circle_on_the_diagonal_and_leaves_the_edge_earlier() {
        let c = Curve::new(400.0, 60.0, 17.0);
        let diagonal = 17.0 * (1.0 - std::f32::consts::FRAC_1_SQRT_2);
        assert!(c.corner(diagonal, diagonal).unwrap().abs() < 0.25);
        assert!(c.parts().0 > 17.0 * 1.3);
        assert_eq!(c.corner(200.0, 0.5), None); // a straight edge
        assert_eq!(c.distance(200.0, 0.5), -0.5);
        assert!(c.distance(200.0, 30.0) < -20.0 && c.distance(0.0, 0.0) > 3.0);
    }

    #[test]
    fn the_four_corners_are_alike() {
        let c = Curve::new(301.0, 64.0, 26.0);
        for (x, y) in [(2.5, 3.5), (9.5, 0.5), (0.5, 14.5)] {
            let d = c.corner(x, y).unwrap();
            for (a, b) in [(301.0 - x, y), (x, 64.0 - y), (301.0 - x, 64.0 - y)] {
                assert!((c.corner(a, b).unwrap() - d).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn coverage_goes_from_full_to_none_around_the_outline() {
        assert_eq!((coverage(-1.0), coverage(1.0)), (1.0, 0.0));
        assert!((coverage(0.0) - 0.5).abs() < 1e-6);
    }
}
