//! Monitor, the task manager of WinTahoe: Windows starts it in the place of taskmgr.exe through an IFEO "Debugger". The system
//! file stays untouched, so this is fully reversible.
use crate::*;
use super::taskmgr_debugger as debugger;

const STATE: &str = r"HKLM\SOFTWARE\plugin-launcher\monitor";
/// `plugins/monitor/src/launch.rs` runs it.
const TASK: &str = "WinTahoe-monitor";
const LINK: &str = "Monitor";

mod first;
pub(crate) use first::installed as mn_first_install;

pub(crate) fn mn_dir() -> PathBuf {
    program_files().join("wintahoe-monitor")
}

fn exe() -> PathBuf {
    mn_dir().join("monitor.exe")
}

/// Windows starts Monitor when Task Manager is asked for.
pub(crate) fn mn_in_place() -> bool {
    reg_str(TM_KEY, "Debugger").is_some_and(|d| debugger::is(&d, &exe()))
}

/// The replacement that was there before (WinRust's own, Process Explorer ..) and comes back when Monitor goes.
pub(crate) fn mn_before() -> Option<String> {
    i18n::reg::get_text(STATE, "Debugger")
}

/// The replacement Monitor remembers was removed itself: `next` is what it had remembered in turn.
pub(crate) fn mn_forget_before(next: Option<&str>) -> Result<(), String> {
    match next {
        Some(old) => reg_add_str(STATE, "Debugger", old),
        None => reg_del_val(STATE, "Debugger"),
    }
}

pub(crate) fn mn_install() -> Result<(), String> {
    first::hand_over()?;
    with_payload(&["monitor.exe"], |d| {
        let dst = exe();
        i18n::proc::kill_exe(&dst); // an update: a running exe cannot be overwritten
        fs::create_dir_all(mn_dir()).map_err(|e| e.to_string())?;
        put(&d.join("monitor.exe"), &dst)?;
        soft(LINK, shortcut(&start_lnk(LINK), &dst, ""));
        // administrator rights without a question each time, as Windows' own Task Manager has them; the exe is in a folder only
        // administrators can write to, and the task takes no arguments
        soft(TASK, user_task(TASK, &dst, "", true, crate::task::When::OnDemand));
        // last: from here on Ctrl+Shift+Esc opens it
        if let Some(old) = i18n::reg::get_text(TM_KEY, "Debugger").filter(|d| !debugger::is(d, &dst)) {
            reg_add_str(STATE, "Debugger", &old)?;
        }
        reg_add_str(TM_KEY, "Debugger", &format!("\"{}\"", dst.display()))
    })?;
    first::remove();
    Ok(())
}

pub(crate) fn mn_uninstall() -> Result<(), String> {
    first::hand_over()?;
    // the registry first: if it cannot be put back, everything stays and removing again retries. Only our own value: the key
    // may hold other settings, and another program may have taken the place since
    if mn_in_place() {
        match mn_before().filter(|d| debugger::works(d)) {
            Some(old) => reg_add_str(TM_KEY, "Debugger", &old)?,
            None => reg_del_val(TM_KEY, "Debugger")?,
        }
    }
    let _ = reg_del_tree(STATE);
    let _ = crate::task::delete(TASK);
    first::remove();
    tool_remove("monitor")
}
