//! What Rusty lyrics of WinRust left in the mods folder: WinTahoe does not ship the program, it only takes this away. A test target, `std` only.
use std::{fs, path::Path};

const MOD: &str = "rusty-lyrics.txt";
const SETTINGS: &str = r"settings\rusty-lyrics.ini"; // the program makes it on its first run

/// The mod file, with which the search starts the program at logon, and its settings.
pub(crate) fn remove(mods: &Path) {
    for f in [MOD, SETTINGS] {
        let _ = fs::remove_file(mods.join(f));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_files_of_the_lyrics_go() {
        let mods = std::env::temp_dir().join(format!("winrust-lyrics-{}", std::process::id()));
        for f in [MOD, SETTINGS, "other.txt"] {
            fs::create_dir_all(mods.join(f).parent().unwrap()).unwrap();
            fs::write(mods.join(f), "x").unwrap();
        }
        remove(&mods);
        let left = [MOD, SETTINGS, "other.txt"].map(|f| mods.join(f).exists());
        let _ = fs::remove_dir_all(&mods);
        assert_eq!(left, [false, false, true]);
    }
}
