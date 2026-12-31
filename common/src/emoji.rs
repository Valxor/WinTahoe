//! The emoji list, shared by the bar's picker and Winder's folder icons.
#[cfg(feature = "dwrite")]
use std::sync::LazyLock;

#[path = "emoji_data.rs"]
mod emoji_data;
pub use emoji_data::EMOJIS;

#[derive(Clone, Copy)]
pub struct Entry {
    pub ch: &'static str,
    pub name: &'static str,
    pub kw: &'static str,
    /// 1 smileys, 2 people, 3 nature, 4 food, 5 travel, 6 activities, 7 objects, 8 symbols, 9 flags.
    pub cat: u8,
}

/// Joins and variants (ZWJ, VS16, the tags of a flag) have no picture of their own.
#[cfg(feature = "dwrite")]
fn joiner(c: char) -> bool { matches!(c, '\u{200D}' | '\u{FE0F}' | '\u{E0000}'..) }

#[cfg(feature = "dwrite")]
static MISSING: LazyLock<Vec<char>> = LazyLock::new(|| {
    let mut chars: Vec<char> = EMOJIS.iter().flat_map(|e| e.ch.chars()).filter(|c| !joiner(*c)).collect();
    chars.sort_unstable();
    chars.dedup();
    crate::dwrite::missing_glyphs("Segoe UI Emoji", chars)
});

/// Can this Windows draw every part of `ch`? Emoji newer than its emoji font would only be an empty box.
#[cfg(feature = "dwrite")]
pub fn has(ch: &str) -> bool { !ch.contains(MISSING.as_slice()) }

#[cfg(all(test, feature = "dwrite"))]
#[test]
fn common_emoji_are_never_left_out() {
    // seven that Windows 10 has; also true where the font is missing, as nothing is known then
    for ch in ["🔥", "👍", "😂", "🎉", "❤\u{FE0F}", "🦀", "🚀"] { assert!(has(ch), "{ch}"); }
    assert!(joiner('\u{E0067}') && !joiner('🔥'));
}
