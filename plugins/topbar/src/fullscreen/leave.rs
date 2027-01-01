//! topbar: the Win key over an app in full screen (a game, a film, a page) goes back to the desktop and does nothing else.
use super::*;

/// Minimizes the app that covers the whole screen; true when there was one.
pub(crate) unsafe fn leave() -> bool {
    let w = GetForegroundWindow();
    if w.is_null() || desktop_class(w) || !covers_own_monitor(w) {
        return false;
    }
    if tray::window_pid(w) == windows_sys::Win32::System::Threading::GetCurrentProcessId() {
        return false;
    }
    activate::minimize(w);
    ShowWindowAsync(w, SW_MINIMIZE); // many games do not listen to the command above
    true
}

/// Start it with a fullscreen window of another program in front: that window is minimized.
#[test]
#[ignore = "minimizes the window in front"]
fn the_app_in_front_is_minimized() {
    unsafe {
        let w = GetForegroundWindow();
        assert!(leave());
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert!(IsIconic(w) != 0);
    }
}
