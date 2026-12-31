//! topbar: the Win key in a fullscreen game goes back to the desktop, where the search card then opens. Over a game that owns
//! the screen the card would not be seen, and in a borderless one the game went on behind it.
use super::*;

/// A video or a page that a browser shows in full screen: the card opens over it, as over any window.
fn is_browser(class: &str) -> bool {
    class.starts_with("Chrome_WidgetWin") || class == "MozillaWindowClass"
}

/// Minimizes the fullscreen game in front; true when there was one.
pub(crate) unsafe fn leave_game() -> bool {
    let w = GetForegroundWindow();
    if w.is_null() || desktop_class(w) || !covers_own_monitor(w) {
        return false;
    }
    if tray::window_pid(w) == windows_sys::Win32::System::Threading::GetCurrentProcessId() {
        return false;
    }
    let mut class = [0u16; 64];
    let n = GetClassNameW(w, class.as_mut_ptr(), class.len() as i32).max(0) as usize;
    if is_browser(&String::from_utf16_lossy(&class[..n])) {
        return false;
    }
    activate::minimize(w);
    ShowWindowAsync(w, SW_MINIMIZE); // many games do not listen to the command above
    true
}

#[test]
fn a_browser_in_full_screen_is_no_game() {
    assert!(is_browser("Chrome_WidgetWin_1") && is_browser("MozillaWindowClass"));
    assert!(!is_browser("UnityWndClass") && !is_browser("UnrealWindow") && !is_browser("SDL_app"));
}

/// Start it with a fullscreen window of another program in front: that window is minimized.
#[test]
#[ignore = "minimizes the window in front"]
fn the_game_in_front_is_minimized() {
    unsafe {
        let w = GetForegroundWindow();
        assert!(leave_game());
        std::thread::sleep(std::time::Duration::from_millis(500));
        assert!(IsIconic(w) != 0);
    }
}
