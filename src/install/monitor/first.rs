//! WinTahoe 1.0 had the program under a French name. An update, an install or a removal takes that one away.
use super::*;
use super::super::owned;

const STATE: &str = r"HKLM\SOFTWARE\plugin-launcher\moniteur";
const TASK: &str = "WinTahoe-moniteur";
const LINK: &str = "Moniteur";

fn exe() -> PathBuf {
    program_files().join(r"moniteur\moniteur.exe")
}

pub(crate) fn installed() -> bool {
    exe().is_file()
}

/// Windows' Task Manager goes back to what was there before the French one, so that the program of today remembers that and not
/// its own forerunner.
pub(super) fn hand_over() -> Result<(), String> {
    if reg_str(TM_KEY, "Debugger").is_some_and(|d| debugger::is(&d, &exe())) {
        match i18n::reg::get_text(STATE, "Debugger").filter(|d| debugger::works(d)) {
            Some(old) => reg_add_str(TM_KEY, "Debugger", &old)?,
            None => reg_del_val(TM_KEY, "Debugger")?,
        }
    }
    Ok(())
}

/// Everything else of it. Called when the new one is in place, or with it on removal.
pub(super) fn remove() {
    let files = crate::update::target_files(&exe());
    let (Some(dir), false) = (exe().parent().map(Path::to_path_buf), files.is_empty()) else { return };
    let _ = reg_del_tree(STATE);
    let _ = crate::task::delete(TASK);
    let link = start_lnk(LINK);
    if leads_to(&link, &exe()) {
        soft(LINK, owned::remove_file(&link));
    }
    i18n::proc::kill_exe(&exe());
    let _ = run("logman", &["stop", "MoniteurNet", "-ets"]); // its trace session outlives it when it is ended this way
    soft(LINK, owned::remove(&dir, &files));
}
