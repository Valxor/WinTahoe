//! Files no program has claimed: Windows would show its own "How do you want to open this?" window; the file manager's chooser
//! takes its place through the user's own classes. The types somebody has claimed, and Windows' protected choices for them, are
//! not touched. The machine's key stays as it is, so removing ours brings Windows' window back.
use super::*;
use winrust_common::reg;

const CLASSES: &str = r"HKCU\Software\Classes";
/// Classes the chooser made for the button "Always" (`plugins/rust-explorer/src/appchooser/always.rs`).
const MADE: &str = "WinRust.OpenWith.";

fn verb(sid: &str) -> String { reg::for_user(&format!(r"{CLASSES}\Unknown\shell\openas"), sid) }

fn ours(command: &str) -> bool {
    folder_backup::uses_executable(command, &rx_dir().join("rust-explorer.exe").to_string_lossy())
}

/// Another program's window for these files, if it has set one, stays.
pub(super) fn take(sid: &str) -> Result<(), String> {
    let key = format!(r"{}\command", verb(sid));
    if reg::exists(&verb(sid), None) && !reg::get_text(&key, "").is_some_and(|c| ours(&c)) { return Ok(()); }
    // DelegateExecute empty on purpose: while the machine's one is seen, Windows ignores the command
    reg_add_str(&key, "DelegateExecute", "")?;
    reg_add_str(&key, "", &format!("\"{}\" --open-with \"%1\"", rx_dir().join("rust-explorer.exe").display()))
}

/// For every signed-in user: our window goes, and with it the types that "Always" gave to a program.
pub(super) fn give_back() {
    for sid in reg::subkeys("HKU").iter().filter(|s| reg::valid_sid(s)) {
        if reg::get_text(&format!(r"{}\command", verb(sid)), "").is_some_and(|c| ours(&c)) {
            let _ = reg_del_tree(&verb(sid));
            for k in [r"Unknown\shell", "Unknown"].map(|k| reg::for_user(&format!(r"{CLASSES}\{k}"), sid)) {
                if !reg::has_subkeys(&k) && reg::values(&k).is_empty() { let _ = reg_del_tree(&k); }
            }
        }
        let classes = reg::for_user(CLASSES, sid);
        for class in reg::subkeys(&classes) {
            let Some(ext) = made_for(&class) else { continue };
            let dot = format!(r"{classes}\.{ext}");
            if reg::get_text(&dot, "").is_some_and(|v| v == class) { let _ = reg_del_val(&dot, ""); }
            let _ = reg_del_tree(&format!(r"{classes}\{class}"));
        }
    }
}

/// The type such a class was made for. Names come from the user's part of the registry: only a plain one is used in a path.
fn made_for(class: &str) -> Option<&str> {
    class.strip_prefix(MADE).filter(|e| !e.is_empty() && !e.contains('\\'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_choosers_own_classes_are_removed() {
        assert_eq!(made_for("WinRust.OpenWith.abc"), Some("abc"));
        for c in ["WinRust.OpenWith.", "txtfile", "WinRust.PhotoView", r"WinRust.OpenWith.a\b"] { assert_eq!(made_for(c), None, "{c}"); }
    }
}
