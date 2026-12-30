//! Winder's icon in the Tahoe dock: a white folder with the four panes of Windows on a blue tile. Drawn here.

/// Whether the point is inside the rounded box from (l, t) to (r, b), all in shares of the icon.
fn within(u: f32, v: f32, [l, t, r, b]: [f32; 4], round: f32) -> bool {
    let dx = (l + round - u).max(u - (r - round)).max(0.0);
    let dy = (t + round - v).max(v - (b - round)).max(0.0);
    dx.hypot(dy) <= round
}

fn mix(top: [f32; 3], bottom: [f32; 3], k: f32) -> [f32; 3] {
    std::array::from_fn(|i| top[i] + (bottom[i] - top[i]) * k.clamp(0.0, 1.0))
}

const FRONT: [f32; 4] = [0.17, 0.375, 0.83, 0.775];

/// The colour (r, g, b) at a point.
fn colour(u: f32, v: f32) -> [f32; 3] {
    let tile = mix([74.0, 200.0, 255.0], [0.0, 88.0, 232.0], v);
    let pane = [(0.405, 0.48), (0.51, 0.48), (0.405, 0.585), (0.51, 0.585)].iter().any(|&(x, y)| within(u, v, [x, y, x + 0.085, y + 0.085], 0.012));
    if pane {
        return mix([40.0, 160.0, 255.0], [0.0, 100.0, 236.0], (v - 0.48) / 0.19);
    }
    if within(u, v, FRONT, 0.065) {
        return mix([255.0, 255.0, 255.0], [222.0, 238.0, 255.0], (v - FRONT[1]) / (FRONT[3] - FRONT[1]));
    }
    // the folder's back with its tab, darker right above the front
    if within(u, v, [0.17, 0.235, 0.47, 0.45], 0.055) || within(u, v, [0.17, 0.295, 0.83, 0.6], 0.055) {
        return mix([186.0, 228.0, 255.0], [128.0, 194.0, 250.0], (v - 0.27) / 0.11);
    }
    // its shadow on the tile
    let deep = ((v - 0.70) / 0.09).clamp(0.0, 1.0) * if within(u, v, [0.18, 0.4, 0.82, 0.815], 0.08) { 0.22 } else { 0.0 };
    mix(tile, [0.0, 40.0, 130.0], deep)
}

/// The icon as opaque BGRA over the whole `n` x `n` square; the caller cuts the tile's shape in.
pub(super) fn pixels(n: i32) -> Vec<u8> {
    const S: i32 = 4;
    (0..n * n)
        .flat_map(|i| {
            let mut sum = [0.0f32; 3];
            for k in 0..S * S {
                let at = |p: i32, q: i32| (p as f32 + (q as f32 + 0.5) / S as f32) / n as f32;
                let c = colour(at(i % n, k % S), at(i / n, k / S));
                for j in 0..3 { sum[j] += c[j]; }
            }
            let c = sum.map(|v| (v / (S * S) as f32).round() as u8);
            [c[2], c[1], c[0], 255]
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_white_folder_with_blue_panes_stands_on_a_blue_tile() {
        let (n, px) = (50usize, pixels(50));
        let at = |x: usize, y: usize| &px[(y * n + x) * 4..][..4];
        let blue = |p: &[u8]| p[0] > 200 && p[2] < 120;
        assert_eq!(px.len(), n * n * 4);
        assert!(blue(at(3, 25)) && blue(at(22, 26)), "the tile and a pane");
        assert!(at(12, 25).iter().all(|&c| c > 200), "the folder");
        assert!(at(35, 13)[2] < 120 && at(14, 13)[2] > 120, "the tab stands on the left only");
    }
}
