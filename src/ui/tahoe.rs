//! The picture in the window: a little Tahoe desktop. Each component of WinTahoe is drawn where it will be, and a click on it
//! picks it: the menu bar with the Dock, the Winder window, Settings and the search bar.
use super::*;
pub(super) use tahoe_art::wallpaper;
use tahoe_art::*;

const INK: u32 = rgb(29, 29, 31); // text on a light window
const INK_2: u32 = rgb(110, 110, 118); // its second line
const OFF: u32 = rgb(142, 142, 147); // the badge of a component that is not picked
const FAIL: u32 = rgb(255, 69, 58);

pub(super) unsafe fn paint(ui: &Ui, s: &State, hover: Option<usize>) {
    for i in rows() {
        let (l, name) = (s.look(i), PLUGINS[i].name);
        let hot = hover == Some(ID_CHECK + i) || hover == Some(ID_GEAR + i);
        let b = part_box(name);
        let rad = match name {
            "rust-search" => (b[3] - b[1]) / 2.0,
            "topbar" => 22.0,
            _ => 18.0,
        };
        if name == "topbar" {
            menu_bar(ui, l.on, hot);
        }
        frame(ui, b, rad, &l, hot);
        match name {
            "rust-explorer" => winder(ui, b, l.on),
            "rust-settings" => settings(ui, b, l.on),
            "monitor" => monitor(ui, b, l.on),
            "rust-search" => search(ui, b, l.on),
            n if app_icon(n).is_some() => app(ui, b, n, l.on),
            _ => dock(ui, b, l.on),
        }
        caption(ui, i, b, &l, s.page == 0 && !s.upd);
        if PLUGINS[i].settings && s.page == 0 && !s.upd {
            let g = desk::gear_box(name);
            let on_wallpaper = name == "topbar";
            if on_wallpaper || hover == Some(ID_GEAR + i) {
                ui.shape(g, 14.0, argb(rgb(255, 255, 255), if hover == Some(ID_GEAR + i) { 120 } else { 60 }));
            }
            let fg = if on_wallpaper { ON_ACCENT } else { INK_2 };
            ui.text_in("\u{E713}", g, 14.0, 400, fg, DT_CENTER | DT_VCENTER | DT_SINGLELINE, winrust_common::style::icon_face());
        }
        if l.faded {
            ui.shape(b, rad, argb(rgb(20, 80, 160), 130));
        }
        let (cx, cy) = if name == "rust-search" { (b[2] - 14.0, b[1] + 5.0) } else { (b[2] - 8.0, b[1] + 8.0) };
        badge(ui, cx, cy, l.on);
    }
    let part = |base: usize| hover.filter(|h| (base..base + PLUGINS.len()).contains(h)).map(|h| h - base);
    if s.page == 0 && !s.upd {
        kind::paint(ui, hover);
    }
    desk_headline::headline(ui, s, part(ID_CHECK).or(part(ID_GEAR)), hover.filter(|_| s.page == 0 && !s.upd).and_then(kind::about));
}

/// The shadow, and the ring: white under the pointer, pulsing while the component is worked on, red after a failure.
unsafe fn frame(ui: &Ui, b: Box4, rad: f32, l: &Look, hot: bool) {
    let grow = |d: f32| [b[0] - d, b[1] - d, b[2] + d, b[3] + d];
    for (d, a) in [(8.0, 10), (5.0, 14), (2.0, 20)] {
        let g = grow(d);
        ui.shape([g[0], g[1] + 6.0, g[2], g[3] + 6.0], rad + d, argb(0, a));
    }
    let ring = if l.now {
        Some(argb(ON_ACCENT, 90 + (165.0 * pulse()) as u8))
    } else if l.word.is_some_and(|w| w.1) {
        Some(argb(FAIL, 255))
    } else {
        hot.then_some(argb(ON_ACCENT, 210))
    };
    if let Some(c) = ring {
        ui.shape(grow(3.0), rad + 3.0, c);
    }
}

/// Picked or not: a blue tick or a grey plus on the corner.
unsafe fn badge(ui: &Ui, cx: f32, cy: f32, on: bool) {
    let r = |d: f32| [cx - d, cy - d, cx + d, cy + d];
    ui.shape(r(13.0), 13.0, argb(ON_ACCENT, 255));
    ui.shape(r(11.5), 11.5, argb(if on { ACCENT } else { OFF }, 255));
    let glyph = if on { "\u{E73E}" } else { "\u{E710}" };
    ui.text_in(glyph, r(11.0), 11.0, 600, ON_ACCENT, DT_CENTER | DT_VCENTER | DT_SINGLELINE, winrust_common::style::icon_face());
}

/// The name of the component and what happens to it.
unsafe fn caption(ui: &Ui, i: usize, b: Box4, l: &Look, gear: bool) {
    let (name, title) = (PLUGINS[i].name, PLUGINS[i].title.get());
    let (word, bad) = l.word.unwrap_or(("", false));
    let left = DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS;
    let word_fg = if bad { rgb(200, 30, 20) } else { INK_2 };
    match name {
        "rust-search" => {
            let r = b[2] - if gear { 60.0 } else { 34.0 };
            let w = if word.is_empty() { 0.0 } else { ui.width(word, 11.5, 400) + 14.0 };
            ui.text(title, [b[0] + 56.0, b[1], r - w, b[3]], 17.0, 400, if l.on { INK } else { INK_2 }, left);
            ui.text(word, [r - w, b[1], r, b[3]], 11.5, 400, word_fg, DT_RIGHT | DT_VCENTER | DT_SINGLELINE);
        }
        "topbar" => {
            let c = [b[2] + 14.0, b[1] + 14.0, DESK_W - 8.0, b[1] + 34.0];
            ui.text(title, c, 12.5, 600, ON_ACCENT, left);
            ui.text(word, [c[0], c[3], c[2], c[3] + 18.0], 11.5, 400, if bad { rgb(255, 176, 168) } else { SOFT }, left);
        }
        n if app_icon(n).is_some() => {
            let (x, up) = (b[0] + 62.0, if word.is_empty() { 0.0 } else { 8.0 });
            ui.text(title, [x, b[1] - up, b[2] - 12.0, b[3] - up], 13.5, 600, if l.on { INK } else { INK_2 }, left);
            ui.text(word, [x, b[1] + 10.0, b[2] - 8.0, b[3] + 10.0], 11.0, 400, word_fg, left);
        }
        _ => {
            let x = b[0] + content_left(name);
            ui.text(title, [x, b[1] + 12.0, b[2] - 24.0, b[1] + 32.0], 14.5, 600, if l.on { INK } else { INK_2 }, left);
            ui.text(word, [x, b[1] + 31.0, b[2] - 24.0, b[1] + 47.0], 11.0, 400, word_fg, left);
        }
    }
}
