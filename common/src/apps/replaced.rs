//! The apps of Windows that WinTahoe has one of its own for. With "only WinTahoe's own apps" (the full installation, or
//! the switch in Settings) the search, the app list, "Open with" and a double click in the file manager stop offering
//! them. Nothing is taken off the PC and nothing of Windows is changed: without the switch, or without our app, they are
//! offered again.
use std::path::Path;

/// `%ProgramData%\WinRust\only-ours.txt`: "1" while the switch is on.
pub const FILE: &str = "only-ours.txt";

/// An app of ours: its program under Program Files and the class its files are opened with ("": it opens none).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ours {
    pub exe: &'static str,
    pub class: &'static str,
}

const NOTEPAD: Ours = Ours { exe: r"wintools\wintools.exe", class: crate::assoc::WT_TYPES[0].0 };
const PLAYER: Ours = Ours { exe: r"wintools\wintools.exe", class: crate::assoc::WT_TYPES[1].0 };
const CALCULATOR: Ours = Ours { exe: r"wintools\wintools.exe", class: "" };
const PHOTOS: Ours = Ours { exe: r"photoview\photoview.exe", class: crate::assoc::PV_PROG };

/// Part of the app id or of the program's path, lower case. Only what has a full replacement: Paint, the Snipping Tool, the
/// Store, Terminal and everything Windows needs itself stay.
const THEIRS: [(&str, Ours); 6] = [
    ("microsoft.windowsnotepad_", NOTEPAD),
    ("microsoft.windowscalculator_", CALCULATOR),
    ("microsoft.windows.photos_", PHOTOS),
    ("microsoft.zunemusic_", PLAYER),
    ("microsoft.windows.mediaplayer32", PLAYER),
    (r"\windows media player\wmplayer.exe", PLAYER),
];

/// Our app for the one of Windows with this app id or program path.
fn stand_in(theirs: &str) -> Option<Ours> {
    let theirs = theirs.to_lowercase();
    THEIRS.iter().find(|(part, _)| theirs.contains(part)).map(|t| t.1)
}

pub fn enabled() -> bool {
    crate::style::data_file(FILE).and_then(|f| std::fs::read_to_string(f).ok()).is_some_and(|s| s.trim() == "1")
}

pub fn set_enabled(on: bool) -> std::io::Result<()> {
    let f = crate::style::data_file(FILE).ok_or(std::io::ErrorKind::NotFound)?;
    crate::style::write_atomic_bytes(&f, if on { b"1" } else { b"0" })
}

/// What takes the place of the app of Windows with this app id or program path: ours, with the switch on and our app there.
pub fn instead_of(theirs: &str) -> Option<Ours> {
    let ours = stand_in(theirs)?;
    (enabled() && Path::new(&crate::launch::program_files_dir()).join(ours.exe).is_file()).then_some(ours)
}

/// The app is not to be offered.
pub fn hidden(theirs: &str) -> bool {
    instead_of(theirs).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_is_known_by_its_id_and_by_its_program() {
        for (theirs, class) in [
            ("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "WinRustText"),
            (r"C:\Program Files\WindowsApps\Microsoft.WindowsNotepad_11.2609.11.0_x64__8wekyb3d8bbwe\Notepad\Notepad.exe", "WinRustText"),
            ("Microsoft.Windows.Photos_8wekyb3d8bbwe!App", "WinRustPhoto"),
            ("Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic", "WinRustMedia"),
            (r"C:\Program Files\Windows Media Player\wmplayer.exe", "WinRustMedia"),
            ("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", ""),
        ] {
            assert_eq!(stand_in(theirs).map(|o| o.class), Some(class), "{theirs}");
        }
    }

    #[test]
    fn what_we_have_nothing_for_stays() {
        for theirs in [
            "Microsoft.Paint_8wekyb3d8bbwe!App", "Microsoft.ScreenSketch_8wekyb3d8bbwe!App", "Microsoft.WindowsStore_8wekyb3d8bbwe!App",
            "Microsoft.WindowsTerminal_8wekyb3d8bbwe!App", "windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel",
            "WinRust.notepad", r"C:\Program Files\wintools\wintools.exe", r"C:\Program Files\Notepad++\notepad++.exe", "",
        ] {
            assert_eq!(stand_in(theirs), None, "{theirs}");
        }
    }
}
