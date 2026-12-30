//! How the program starts when it is installed in the place of Windows' Task Manager: one window, administrator rights through
//! the task its installer made, and Windows' own Task Manager when this one fails.
use crate::ui::Page;
use std::{ptr::{null, null_mut}, time::{Duration, Instant}};
use windows_sys::Win32::{
    Foundation::*,
    Security::{GetTokenInformation, TOKEN_ELEVATION_TYPE, TOKEN_QUERY, TokenElevationType, TokenElevationTypeLimited},
    System::{Diagnostics::Debug::{DebugActiveProcessStop, DebugSetProcessKillOnExit}, Threading::*},
    UI::WindowsAndMessaging::*,
};

/// The scheduled task of the installer (`src/install/monitor.rs`): this program, for this user, with administrator rights.
const TASK: &str = "WinTahoe-monitor";
const KEY: &str = r"HKCU\Software\WinRust\Monitor";
const MUTEX: &str = "Local\\WinTahoeMonitor-Window";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// The page asked for: by name, or as Windows asks its Task Manager ("...\taskmgr.exe /7 /startup").
pub(crate) fn page(args: &[String]) -> Option<Page> {
    if instead(args) { return args.iter().any(|a| a.eq_ignore_ascii_case("/startup")).then_some(Page::Startup); }
    args.first().and_then(|a| Page::ALL.into_iter().find(|p| p.word() == a))
}

/// Windows started this program when Task Manager was asked for.
pub(crate) fn instead(args: &[String]) -> bool {
    args.first().is_some_and(|a| a.trim_matches('"').to_lowercase().ends_with("taskmgr.exe"))
}

fn installed() -> bool {
    let own = std::path::Path::new(&winrust_common::launch::program_files_dir()).join(r"wintahoe-monitor\monitor.exe");
    std::env::current_exe().is_ok_and(|e| e.to_string_lossy().eq_ignore_ascii_case(&own.to_string_lossy()))
}

/// The user is an administrator whose programs run without those rights: only then the task gives more.
fn may_rise() -> bool {
    unsafe {
        let mut t = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut t) == 0 { return false; }
        let (mut kind, mut n): (TOKEN_ELEVATION_TYPE, u32) = (0, 0);
        let ok = GetTokenInformation(t, TokenElevationType, (&raw mut kind).cast(), size_of::<TOKEN_ELEVATION_TYPE>() as u32, &mut n) != 0;
        CloseHandle(t);
        ok && kind == TokenElevationTypeLimited
    }
}

/// Another copy has its window: also one with more rights, whose mutex this one may not open.
fn running() -> bool {
    unsafe {
        let m = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, wide(MUTEX).as_ptr());
        if m.is_null() { return GetLastError() == ERROR_ACCESS_DENIED; }
        CloseHandle(m);
        true
    }
}

/// Takes the mutex for as long as the program runs. False: another copy has it.
fn claim() -> bool {
    unsafe {
        let m = CreateMutexW(null(), 0, wide(MUTEX).as_ptr());
        let taken = m.is_null() || GetLastError() == ERROR_ALREADY_EXISTS;
        if taken && !m.is_null() { CloseHandle(m); }
        !taken
    }
}

/// What another copy sends to the open window: come to the front, on the page in the registry if there is one.
pub(crate) fn show_message() -> u32 {
    unsafe { RegisterWindowMessageW(wide("WinTahoeMonitor-Show").as_ptr()) }
}

/// The page a copy without rights asked for, once.
pub(crate) fn wanted() -> Option<Page> {
    let w = winrust_common::reg::get_text(KEY, "Page")?;
    winrust_common::reg::delete_value(KEY, "Page");
    Page::ALL.into_iter().find(|p| p.word() == w)
}

/// Decides what this copy does. None: another one shows the window. A copy that is not installed is always a window of its own.
pub(crate) fn begin(args: &[String]) -> Option<Page> {
    let asked = page(args);
    if !installed() { return Some(asked.unwrap_or(Page::Overview)); }
    if instead(args) { watch(); }
    if asked.is_some() && !instead(args) {
        // its own copy with more rights: the old window closes by itself, and then this one is the only one
        std::thread::spawn(|| (0..50).any(|_| { std::thread::sleep(Duration::from_millis(100)); claim() }));
        return asked;
    }
    if let Some(p) = asked { winrust_common::reg::set_text(KEY, "Page", p.word()); }
    if running() {
        unsafe {
            AllowSetForegroundWindow(ASFW_ANY);
            PostMessageW(FindWindowW(wide("WinTahoeMonitor").as_ptr(), null()), show_message(), 0, 0);
        }
        return None;
    }
    if !winrust_common::launch::elevated() && may_rise() && rise() { return None; }
    claim().then(|| wanted().unwrap_or(Page::Overview))
}

/// Starts the task and waits until its window is really there: Windows also says yes when nothing comes of it.
fn rise() -> bool {
    use std::os::windows::process::CommandExt;
    let run = std::process::Command::new(winrust_common::launch::system_program("schtasks")).args(["/run", "/tn", TASK]).creation_flags(CREATE_NO_WINDOW).output();
    if !run.is_ok_and(|o| o.status.success()) { return false; }
    let end = Instant::now() + Duration::from_secs(5);
    while Instant::now() < end {
        if running() { return true; }
        std::thread::sleep(Duration::from_millis(60));
    }
    false
}

/// Ctrl+Shift+Esc must never stay without an answer: if this program crashes, Windows' own Task Manager opens.
fn watch() {
    std::panic::set_hook(Box::new(|_| { original(); }));
}

/// Starts Windows' own Task Manager. Windows would start this program in its place again, but not for a debugger: so it is
/// begun as one and let go at once.
pub(crate) fn original() -> bool {
    let exe = format!(r"{}\System32\Taskmgr.exe", std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()));
    unsafe {
        let mut s: STARTUPINFOW = std::mem::zeroed();
        s.cb = size_of::<STARTUPINFOW>() as u32;
        let mut p: PROCESS_INFORMATION = std::mem::zeroed();
        let mut line = wide(&format!("\"{exe}\""));
        if CreateProcessW(wide(&exe).as_ptr(), line.as_mut_ptr(), null(), null(), 0, DEBUG_ONLY_THIS_PROCESS, null(), null(), &s, &mut p) == 0 { return false; }
        DebugSetProcessKillOnExit(0);
        DebugActiveProcessStop(p.dwProcessId);
        CloseHandle(p.hThread);
        CloseHandle(p.hProcess);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(a: &[&str]) -> Option<Page> {
        page(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn windows_and_people_can_name_a_page() {
        assert_eq!((at(&["heat"]), at(&["nonsense"]), at(&[])), (Some(Page::Heat), None, None));
        assert_eq!(at(&[r"C:\WINDOWS\system32\taskmgr.exe", "/7", "/startup"]), Some(Page::Startup));
        assert_eq!(at(&[r#""C:\Windows\System32\Taskmgr.exe""#, "/4"]), None);
        assert!(instead(&[r"C:\WINDOWS\system32\taskmgr.exe".into()]) && !instead(&["apps".into()]));
    }

    #[test]
    fn every_page_has_a_word_of_its_own() {
        let mut w: Vec<_> = Page::ALL.iter().map(|p| p.word()).collect();
        w.sort_unstable();
        w.dedup();
        assert_eq!(w.len(), Page::ALL.len());
        assert!(Page::ALL.into_iter().all(|p| at(&[p.word()]) == Some(p)));
    }
}
