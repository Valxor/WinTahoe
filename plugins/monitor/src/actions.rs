//! What the buttons under the list do to a program.
use crate::model::{Group, vital};
use std::{collections::HashSet, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{CloseHandle, FILETIME, HWND, LPARAM},
    System::Threading::*,
    UI::WindowsAndMessaging::*,
};

/// Asks the program's windows to close, as their red button does: it may still ask to save.
pub(crate) fn quit(g: &Group) {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> i32 {
        unsafe {
            let mut pid = 0;
            GetWindowThreadProcessId(h, &mut pid);
            if (*(l as *const HashSet<u32>)).contains(&pid) && IsWindowVisible(h) != 0 && GetWindow(h, GW_OWNER).is_null() {
                PostMessageW(h, WM_CLOSE, 0, 0);
            }
        }
        1
    }
    let pids: HashSet<u32> = g.procs.iter().map(|p| p.pid).collect();
    unsafe { EnumWindows(Some(each), &raw const pids as LPARAM) };
}

/// Ends every process of the program at once. Gives back how many would not go (they belong to Windows or an administrator).
pub(crate) fn force(g: &Group) -> usize {
    if vital(g) {
        return g.procs.len();
    }
    g.procs.iter().filter(|p| !unsafe { end(p.pid, p.started) }).count()
}

/// Ends `pid` if it is still the process that began at `started`: Windows gives the numbers of ended ones to new ones.
unsafe fn end(pid: u32, started: u64) -> bool {
    unsafe {
        let h = OpenProcess(PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let mut t: [FILETIME; 4] = std::mem::zeroed();
        let [a, b, c, d] = &mut t;
        let same = GetProcessTimes(h, a, b, c, d) != 0 && (u64::from(a.dwHighDateTime) << 32 | u64::from(a.dwLowDateTime)) == started;
        let mut critical = 0; // ending such a one is a blue screen
        let ok = same && IsProcessCritical(h, &mut critical) != 0 && critical == 0 && TerminateProcess(h, 1) != 0;
        CloseHandle(h);
        ok
    }
}

/// Shows the program's file in its folder.
pub(crate) fn folder(g: &Group) {
    let arg: Vec<u16> = format!("/select,\"{}\"", g.path).encode_utf16().chain([0]).collect();
    let [open, exe] = ["open", "explorer.exe"].map(|s| s.encode_utf16().chain([0]).collect::<Vec<u16>>());
    unsafe { windows_sys::Win32::UI::Shell::ShellExecuteW(null_mut(), open.as_ptr(), exe.as_ptr(), arg.as_ptr(), std::ptr::null(), SW_SHOWNORMAL) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Proc;

    #[test]
    fn a_number_given_to_another_process_is_left_alone_and_the_right_one_ends() {
        let mut child = std::process::Command::new("ping.exe").args(["-n", "30", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        let started = unsafe {
            let mut t: [FILETIME; 4] = std::mem::zeroed();
            let [a, b, c, d] = &mut t;
            GetProcessTimes(std::os::windows::io::AsRawHandle::as_raw_handle(&child) as _, a, b, c, d);
            u64::from(a.dwHighDateTime) << 32 | u64::from(a.dwLowDateTime)
        };
        let group = |started| crate::model::groups(&[Proc { pid: child.id(), image: "ping.exe".into(), path: r"C:\x\ping.exe".into(), started, ..Proc::default() }], |_| None).remove(0);
        assert_eq!(force(&group(started + 1)), 1);
        let right = group(started);
        assert!(child.try_wait().unwrap().is_none(), "still running");
        assert_eq!(force(&right), 0);
        assert_eq!(child.wait().unwrap().code(), Some(1));
    }
}
