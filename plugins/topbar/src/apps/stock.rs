//! Windows' own tools in the macOS style: rounded squares like every other app of the dock and the Launchpad, in place of
//! icons from ten versions of Windows. The pictures are resources drawn by scripts/make-app-icons.py.
use super::*;

use i18n::app_tile::tools::{FIRST, tool_of};
#[cfg(test)]
use i18n::app_tile::tools::{FILES, IDS, LINKS};

/// The picture for `path` about `px` large, or larger; null: it is none of Windows' tools, or the style has no tiles.
pub(super) unsafe fn icon(path: &str, px: i32) -> HICON {
    use windows_sys::Win32::UI::WindowsAndMessaging::{IMAGE_ICON, LoadImageW};
    if i18n::style::style() != i18n::style::Style::Mac { return null_mut(); }
    let Some(tool) = tool_of(path) else { return null_mut() };
    let size = match px { ..=48 => 48, 49..=96 => 96, _ => 256 }; // the sizes drawn: Windows would scale them badly
    LoadImageW(GetModuleHandleW(null()), (FIRST + tool as usize) as *const u16, IMAGE_ICON, size, size, 0) as HICON
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_has_its_picture_among_the_resources() {
        let rc = include_str!("../../app.rc");
        for (i, tool) in FILES.iter().chain(&IDS).chain(&LINKS).map(|t| (t.1 as usize, t.1)) {
            let snake: String = format!("{tool:?}").chars().enumerate().map(|(k, c)| if k > 0 && c.is_uppercase() { format!("_{}", c.to_lowercase()) } else { c.to_lowercase().to_string() }).collect();
            assert!(rc.contains(&format!("{} ICON \"icons/{snake}.ico\"", FIRST + i)), "{tool:?}");
        }
    }
}
