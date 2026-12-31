//! How a folder looks in the macOS style: the blue folder, or the colour and the emoji the user gave it. Winder writes the
//! list (its `labels.rs`) and the dock reads it, so that a folder is the same in both.
//! `%APPDATA%\WinRust\folder-labels.txt`, one `colour<TAB>folder[<TAB>emoji[<TAB>size]]` per line, `-` for no colour.
mod draw;

pub use draw::pixels;
use std::path::PathBuf;

/// One of `COLORS` (None: the usual blue), what stands on the folder's front and how large, in percent of what fits there.
#[derive(Clone, PartialEq, Debug)]
pub struct Look { pub tone: Option<usize>, pub emoji: String, pub size: u8 }

impl Default for Look {
    fn default() -> Look { Look { tone: None, emoji: String::new(), size: LARGEST } }
}

pub const SMALLEST: u8 = 5;
pub const LARGEST: u8 = 100;

/// The colours, in the menu's order: name in the file, 0x00BBGGRR. Strong enough for light and dark windows.
pub const COLORS: [(&str, u32); 7] = [
    ("red", 0x4D48E5), ("orange", 0x156BF7), ("yellow", 0x03B2E2), ("green", 0x6CA430),
    ("blue", 0xF6823B), ("purple", 0xC64E8E), ("gray", 0x988D8B),
];

/// The colour of tone `t` as red, green, blue.
pub fn rgb(t: usize) -> Option<[f32; 3]> {
    COLORS.get(t).map(|c| { let [r, g, b, _] = c.1.to_le_bytes(); [r, g, b].map(f32::from) })
}

pub fn file() -> PathBuf { PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(r"WinRust\folder-labels.txt") }

/// Sent to every window when the list changed (and when Winder's pins did).
pub const CHANGED: &str = "WinRustQuickAccessChanged";

/// The folders of the list as they are written there, a folder may come twice: the first line counts.
pub fn entries(text: &str) -> impl Iterator<Item = (Look, &str)> {
    text.trim_start_matches('\u{feff}').lines().filter_map(|l| {
        let mut parts = l.split('\t');
        let (name, folder) = (parts.next()?, parts.next()?);
        let emoji = parts.next().unwrap_or("").trim();
        let tone = COLORS.iter().position(|c| c.0 == name);
        if tone.is_none() && (name != "-" || emoji.is_empty()) { return None; }
        let emoji: String = if emoji.chars().count() <= 16 { emoji.into() } else { String::new() }; // a family has 7 parts, a flag 7
        let size = if emoji.is_empty() { LARGEST } else { parts.next().and_then(|s| s.trim().parse().ok()).unwrap_or(LARGEST).clamp(SMALLEST, LARGEST) };
        Some((Look { tone, emoji, size }, folder))
    })
}

/// The look of exactly `folder` in the list `text`, not of the folders in it.
pub fn find(text: &str, folder: &str) -> Option<Look> {
    let key = |p: &str| p.replace('/', "\\").trim_end_matches('\\').to_lowercase();
    let folder = key(folder);
    entries(text).find(|e| key(e.1) == folder).map(|e| e.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_line_of_exactly_this_folder_counts() {
        let text = "\u{feff}green\tC:\\Work\t\u{1F44D}\r\nred\tC:\\Work\r\npink\tC:\\Nope\r\n-\tC:\\Bare\r\n-\tC:\\Games\t\u{1F3AE}\r\n";
        let look = |tone, emoji: &str| Some(Look { tone, emoji: emoji.into(), ..Look::default() });
        assert_eq!(find(text, r"c:\work\"), look(Some(3), "\u{1F44D}"));
        assert_eq!(find(text, "C:/Games"), look(None, "\u{1F3AE}"));
        let size = |s: &str| find(&format!("-\tC:\\a\tx\t{s}"), r"C:\a").unwrap().size;
        assert_eq!(["40", "2", "250", "", "x"].map(size), [40, 5, 100, 100, 100]);
        for none in [r"C:\Work\Inside", r"C:\Nope", r"C:\Bare", ""] { assert_eq!(find(text, none), None); }
    }
}
