//! Draws the alerts and the panels into pictures, without showing a window: `cargo run -p winrust-common --features dwrite
//! --example panels -- <folder> [scale]`. The language and the look are those of WinTahoe on this computer.
use winrust_common::{alert::{self, Alert, Sign, Button}, panels::{color, files::{self, Ask, Mode}, font::{self, Font}, plan}, power::{Action, plan::{Plan, now}}};

/// A 32-bit BMP, from the top down.
fn save(file: &std::path::Path, px: &[u32], w: i32, h: i32) {
    let mut b = b"BM".to_vec();
    for v in [54 + px.len() as u32 * 4, 0, 54, 40, w as u32, (-h) as u32, 32 << 16 | 1, 0, 0, 0, 0, 0, 0] { b.extend(v.to_le_bytes()); }
    b.extend(px.iter().flat_map(|p| p.to_le_bytes()));
    std::fs::write(file, b).unwrap();
}

/// Over a middle blue, as on a desktop.
fn over(px: &[u32]) -> Vec<u32> {
    px.iter().map(|&p| { let a = 255 - (p >> 24); [(16, 70), (8, 110), (0, 160)].iter().map(|&(s, g)| ((p >> s & 255) + g * a / 255).min(255) << s).sum() }).collect()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = std::path::PathBuf::from(args.next().expect("a folder for the pictures"));
    let s: f32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let warn = |default| Alert { default, sign: Sign::Caution, ..Alert::new("Delete “Holiday.mov” for good?", "It does not go to the Recycle Bin and cannot be brought back.", vec![Button { danger: true, ..Button::new(1, alert::yes()) }, Button::new(2, alert::no())]) };
    let mut more = warn(2);
    more.check = Some("Do this for the other files too".into());
    more.buttons.push(Button::new(3, alert::cancel()));
    more.sign = Sign::Question;
    let busy = Alert { progress: Some(0.4), ..Alert::new("Calculating the checksum…", "Windows11.iso", vec![Button::new(1, alert::cancel())]) };
    let one = |sign| Alert { sign, ..Alert::new(format!("{sign:?}"), "", vec![Button::new(1, "OK")]) };
    for (i, sign) in [Sign::Info, Sign::Question, Sign::Done, Sign::Caution, Sign::Stop, Sign::POWER, Sign::DELETE, Sign::REMINDER].into_iter().enumerate() {
        let (px, w, h) = alert::picture(&one(sign), s).unwrap();
        save(&dir.join(format!("sign-{i}.bmp")), &over(&px), w, h);
    }
    for (name, a) in [("alert", warn(2)), ("alert-check", more), ("alert-progress", busy)] {
        let (px, w, h) = alert::picture(&a, s).unwrap();
        save(&dir.join(format!("{name}.bmp")), &over(&px), w, h);
    }
    let filter = "Pictures (*.png;*.jpg)|*.png;*.jpg|All files|*.*|";
    for (name, mode) in [("files-open", Mode::Open), ("files-save", Mode::Save), ("files-folder", Mode::Folder)] {
        let (px, w, h) = files::preview(&Ask { mode, filter, name: "Notes.txt", folder: Some(&std::env::current_dir().unwrap()), title: "" }, s);
        save(&dir.join(format!("{name}.bmp")), &px, w, h);
    }
    let (px, w, h) = color::preview(0x00FF_840A, s);
    save(&dir.join("color.bmp"), &px, w, h);
    for (name, action, old) in [("plan-off", Action::ShutDown, None), ("plan-off-set", Action::ShutDown, Some(0)), ("plan-restart", Action::Restart, None), ("plan-restart-set", Action::Restart, Some(24))] {
        let (px, w, h) = plan::preview(action, old.map(|every| Plan { action, at: now() + 130_000, every }), s);
        save(&dir.join(format!("{name}.bmp")), &px, w, h);
    }
    let (px, w, h) = font::preview(Font { name: "Consolas".into(), size: Some(12), bold: false, italic: false }, s);
    save(&dir.join("font.bmp"), &px, w, h);
}
