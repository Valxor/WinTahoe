//! What the parts of the little desktop look like. All shapes are drawn here, no pictures: nothing in them is Apple's.
use super::*;

const WHITE: u32 = rgb(255, 255, 255);
const ROUND: f32 = 18.0; // a window's corners
const LINE: u32 = rgb(196, 198, 206); // a line of text, drawn as a bar
const BLUE: u32 = rgb(64, 156, 255);
const TILES: [u32; 6] = [rgb(10, 132, 255), rgb(52, 199, 89), rgb(255, 149, 0), rgb(175, 82, 222), rgb(255, 55, 95), rgb(90, 200, 250)];

/// Grey for what is not picked.
fn tint(c: u32, on: bool) -> u32 {
    if on { c } else { rgb(176, 180, 188) }
}

/// The left edge of the content beside the sidebar.
pub(super) fn content_left(name: &str) -> f32 {
    if name == "rust-explorer" { 162.0 } else { 118.0 }
}

/// Light from the top left and soft waves of blue below.
pub(super) unsafe fn wallpaper(ui: &Ui) {
    ui.gradient([0.0, 0.0, DESK_W, WIN_H], rgb(150, 214, 255), rgb(18, 74, 190));
    let waves: [(f32, f32, f32, f32, u32, u8); 5] = [
        (150.0, 60.0, 0.0052, 0.4, rgb(94, 184, 255), 150),
        (250.0, 72.0, 0.0044, 2.2, rgb(52, 146, 246), 170),
        (350.0, 54.0, 0.0061, 4.0, rgb(28, 112, 226), 190),
        (430.0, 40.0, 0.0050, 0.9, rgb(18, 84, 196), 210),
        (525.0, 34.0, 0.0067, 3.1, rgb(12, 58, 156), 225),
    ];
    for (base, high, freq, phase, c, a) in waves {
        let mut pts: Vec<(f32, f32)> = (0..=98).map(|k| {
            let x = k as f32 * 10.0;
            (x, base + high * (x * freq + phase).sin() + high * 0.3 * (x * freq * 2.3 + phase * 1.7).sin())
        }).collect();
        pts.extend([(DESK_W, WIN_H), (0.0, WIN_H)]);
        ui.polygon(&pts, argb(c, a));
    }
}

unsafe fn body(ui: &Ui, b: Box4, rad: f32, on: bool) {
    ui.shape(b, rad, argb(WHITE, if on { 250 } else { 190 }));
}

/// The sidebar of a window: it reaches the edges and follows the window's round corners, with the three buttons on top.
unsafe fn sidebar(ui: &Ui, b: Box4, width: f32, on: bool) {
    let arc = |cy: f32, from: f32| (0..=12).map(move |k| {
        let a = (from + k as f32 * 7.5).to_radians();
        (b[0] + ROUND - ROUND * a.cos(), cy + ROUND * a.sin())
    });
    let mut pts: Vec<(f32, f32)> = arc(b[3] - ROUND, 0.0).collect();
    pts.reverse();
    pts.extend(arc(b[1] + ROUND, -90.0).collect::<Vec<_>>().into_iter().rev());
    pts.extend([(b[0] + width, b[1]), (b[0] + width, b[3])]);
    ui.polygon(&pts, argb(rgb(228, 236, 247), if on { 255 } else { 150 }));
    for (k, c) in [rgb(255, 95, 87), rgb(254, 188, 46), rgb(40, 200, 64)].into_iter().enumerate() {
        let x = b[0] + 20.0 + k as f32 * 18.0;
        ui.shape([x, b[1] + 20.0, x + 11.0, b[1] + 31.0], 5.5, argb(tint(c, on), 255));
    }
}

unsafe fn bar(ui: &Ui, x: f32, y: f32, w: f32) {
    ui.shape([x, y, x + w, y + 6.0], 3.0, argb(LINE, 255));
}

unsafe fn folder(ui: &Ui, x: f32, y: f32, on: bool) {
    let (dark, light) = (tint(rgb(46, 134, 240), on), tint(BLUE, on));
    ui.shape([x, y, x + 26.0, y + 16.0], 5.0, argb(dark, 255));
    ui.shape([x, y + 5.0, x + 60.0, y + 44.0], 6.0, argb(dark, 255));
    ui.shape([x, y + 10.0, x + 60.0, y + 46.0], 6.0, argb(light, 255));
}

pub(super) unsafe fn winder(ui: &Ui, b: Box4, on: bool) {
    body(ui, b, ROUND, on);
    sidebar(ui, b, 146.0, on);
    for (k, w) in [62.0, 48.0, 74.0, 56.0, 68.0, 44.0].into_iter().enumerate() {
        let y = b[1] + 56.0 + k as f32 * 34.0;
        if k == 1 {
            ui.shape([b[0] + 16.0, y - 9.0, b[0] + 130.0, y + 19.0], 8.0, argb(tint(BLUE, on), 60));
        }
        ui.shape([b[0] + 26.0, y - 1.0, b[0] + 38.0, y + 11.0], 4.0, argb(tint(BLUE, on), 255));
        bar(ui, b[0] + 46.0, y + 2.0, w);
    }
    for k in 0..6 {
        let (x, y) = (b[0] + 172.0 + (k % 3) as f32 * 84.0, b[1] + 72.0 + (k / 3) as f32 * 98.0);
        folder(ui, x, y, on);
        bar(ui, x + 8.0, y + 56.0, 44.0);
    }
}

pub(super) unsafe fn settings(ui: &Ui, b: Box4, on: bool) {
    body(ui, b, ROUND, on);
    sidebar(ui, b, 102.0, on);
    for (k, c) in TILES.into_iter().take(3).enumerate() {
        let y = b[1] + 52.0 + k as f32 * 34.0;
        ui.shape([b[0] + 20.0, y, b[0] + 38.0, y + 18.0], 5.0, argb(tint(c, on), 255));
        bar(ui, b[0] + 46.0, y + 6.0, if k % 2 == 0 { 42.0 } else { 34.0 });
    }
    let (l, r) = (b[0] + 116.0, b[2] - 14.0);
    for (top, rows, first) in [(58.0, 3, 0)] {
        let t = b[1] + top;
        ui.shape([l, t, r, t + rows as f32 * 38.0 - 4.0], 12.0, argb(rgb(240, 241, 245), if on { 255 } else { 140 }));
        for k in 0..rows {
            let y = t + 10.0 + k as f32 * 37.0;
            bar(ui, l + 12.0, y + 5.0, if (k + first) % 2 == 0 { 58.0 } else { 44.0 });
            let up = (k + first) % 3 != 1;
            ui.shape([r - 44.0, y - 1.0, r - 14.0, y + 17.0], 9.0, argb(if up { tint(rgb(10, 132, 255), on) } else { rgb(206, 208, 214) }, 255));
            let x = if up { r - 30.0 } else { r - 42.0 };
            ui.shape([x, y + 1.0, x + 14.0, y + 15.0], 7.0, argb(WHITE, 255));
        }
    }
}

/// Three graphs under the title, as the window's overview.
pub(super) unsafe fn monitor(ui: &Ui, b: Box4, on: bool) {
    body(ui, b, ROUND, on);
    for (k, c) in [rgb(255, 95, 87), rgb(254, 188, 46), rgb(40, 200, 64)].into_iter().enumerate() {
        let x = b[0] + 20.0 + k as f32 * 18.0;
        ui.shape([x, b[1] + 20.0, x + 11.0, b[1] + 31.0], 5.5, argb(tint(c, on), 255));
    }
    let w = (b[2] - b[0] - 32.0 - 16.0) / 3.0;
    for (k, c) in [TILES[0], TILES[3], TILES[1]].into_iter().enumerate() {
        let (l, t, d) = (b[0] + 16.0 + k as f32 * (w + 8.0), b[1] + 50.0, b[3] - 12.0);
        ui.shape([l, t, l + w, d], 8.0, argb(rgb(240, 241, 245), if on { 255 } else { 140 }));
        let mut pts: Vec<(f32, f32)> = (0..=20).map(|n| {
            let x = n as f32 / 20.0;
            (l + 6.0 + x * (w - 12.0), d - 9.0 - 9.0 * ((x * 9.0 + k as f32 * 2.1).sin() * 0.6 + (x * 17.0).sin() * 0.4 + 0.6).max(0.0))
        }).collect();
        pts.extend([(l + w - 6.0, d - 4.0), (l + 6.0, d - 4.0)]);
        ui.polygon(&pts, argb(tint(c, on), 210));
    }
}

/// The sign and the colour of a small program, which stands on the desktop as an icon with its name.
pub(super) fn app_icon(name: &str) -> Option<(&'static str, u32)> {
    Some(match name {
        "wintools" => ("\u{E70F}", TILES[2]),
        "photoview" => ("\u{E91B}", TILES[4]),
        "wiztree" => ("\u{EDA2}", TILES[3]),
        "rust-shortcuts" => ("\u{E765}", TILES[1]),
        _ => return None,
    })
}

pub(super) unsafe fn app(ui: &Ui, b: Box4, name: &str, on: bool) {
    let Some((sign, c)) = app_icon(name) else { return };
    body(ui, b, ROUND, on);
    let (x, y, c) = (b[0] + 10.0, b[1] + 10.0, tint(c, on));
    let r = [x, y, x + 42.0, y + 42.0];
    ui.shape(r, 11.0, argb(lerp(c, WHITE, 0.3), 255));
    ui.shape([x, y + 1.0, x + 42.0, y + 42.0], 11.0, argb(c, 255));
    ui.text_in(sign, r, 20.0, 400, WHITE, DT_CENTER | DT_VCENTER | DT_SINGLELINE, winrust_common::style::icon_face());
}

pub(super) unsafe fn search(ui: &Ui, b: Box4, on: bool) {
    body(ui, b, (b[3] - b[1]) / 2.0, on);
    ui.text_in("\u{E721}", [b[0] + 20.0, b[1], b[0] + 48.0, b[3]], 20.0, 400, tint(rgb(90, 92, 100), on), DT_CENTER | DT_VCENTER | DT_SINGLELINE, winrust_common::style::icon_face());
}

pub(super) unsafe fn dock(ui: &Ui, b: Box4, on: bool) {
    ui.shape(b, 22.0, argb(rgb(214, 232, 255), if on { 255 } else { 120 }));
    ui.shape([b[0] + 1.0, b[1] + 1.0, b[2] - 1.0, b[3] - 1.0], 21.0, argb(rgb(150, 190, 244), if on { 255 } else { 60 }));
    let icons = [("\u{E8B7}", TILES[5]), ("\u{E80A}", rgb(120, 124, 134)), ("\u{E774}", TILES[0]), ("\u{E715}", rgb(40, 150, 250)), ("\u{E8BD}", TILES[1]), ("\u{E91B}", TILES[2]), ("\u{E8D6}", TILES[4]), ("\u{E713}", rgb(100, 104, 114))];
    let (size, gap) = (46.0, (b[2] - b[0] - 8.0 * 46.0) / 9.0);
    for (k, (glyph, c)) in icons.into_iter().enumerate() {
        let (x, y) = (b[0] + gap + k as f32 * (size + gap), (b[1] + b[3] - size) / 2.0 - 1.0);
        let c = tint(c, on);
        ui.shape([x, y + 1.5, x + size, y + size + 1.5], 11.0, argb(0, 40));
        ui.shape([x, y, x + size, y + size], 11.0, argb(lerp(c, WHITE, 0.3), 255));
        ui.shape([x, y + 1.0, x + size, y + size], 11.0, argb(c, 255));
        ui.text_in(glyph, [x, y, x + size, y + size], 21.0, 400, WHITE, DT_CENTER | DT_VCENTER | DT_SINGLELINE, winrust_common::style::icon_face());
    }
}

pub(super) unsafe fn menu_bar(ui: &Ui, on: bool, hot: bool) {
    ui.shape([0.0, 0.0, DESK_W, MENU_B], 0.0, argb(WHITE, if hot { 130 } else if on { 90 } else { 45 }));
    let fg = if on { rgb(20, 28, 44) } else { rgb(74, 96, 130) };
    for (x, y) in [(0.0, 9.0), (7.0, 9.0), (0.0, 16.0), (7.0, 16.0)] {
        ui.shape([AFTER_LIGHTS + x, y, AFTER_LIGHTS + x + 6.0, y + 6.0], 1.0, argb(fg, 255));
    }
    let mid = DT_VCENTER | DT_SINGLELINE;
    ui.text("Winder", [AFTER_LIGHTS + 28.0, 0.0, AFTER_LIGHTS + 112.0, MENU_B], 13.0, 700, fg, DT_LEFT | mid);
    ui.text("9:41", [DESK_W - 62.0, 0.0, DESK_W - 18.0, MENU_B], 13.0, 600, fg, DT_RIGHT | mid);
    for (k, glyph) in ["\u{E9E9}", "\u{E721}", "\u{E701}", "\u{E83F}"].into_iter().enumerate() {
        let x = DESK_W - 92.0 - k as f32 * 32.0;
        ui.text_in(glyph, [x, 0.0, x + 22.0, MENU_B], 14.0, 400, fg, DT_CENTER | mid, winrust_common::style::icon_face());
    }
}
