//! The "Debugger" value Windows starts instead of taskmgr.exe: whose it is, and whether it still works.
use std::path::{Path, PathBuf};

/// The program of the value: `"C:\a b\x.exe" /args` or `C:\a\x.exe`.
pub(crate) fn program(value: &str) -> PathBuf {
    let v = value.trim();
    PathBuf::from(match v.strip_prefix('"') {
        Some(rest) => rest.split('"').next().unwrap_or(""),
        None => v,
    })
}

pub(crate) fn is(value: &str, exe: &Path) -> bool {
    program(value).to_string_lossy().eq_ignore_ascii_case(&exe.to_string_lossy())
}

/// Its program is there. A value that leads nowhere would leave Ctrl+Shift+Esc without an answer.
pub(crate) fn works(value: &str) -> bool {
    program(value).is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_told_by_its_program() {
        let own = Path::new(r"C:\Program Files\wintahoe-monitor\monitor.exe");
        assert!(is(r#""C:\Program Files\WinTahoe-Monitor\monitor.exe""#, own) && is(r"C:\Program Files\wintahoe-monitor\monitor.exe", own));
        assert!(!is(r#""C:\Program Files\rtaskmgr\rtaskmgr-win32.exe""#, own) && !is("", own));
    }

    #[test]
    fn a_value_that_leads_nowhere_does_not_come_back() {
        let here = std::env::current_exe().unwrap();
        assert!(works(&format!("\"{}\" /x", here.display())));
        assert!(!works(r#""C:\none\procexp.exe""#) && !works(""));
    }
}
