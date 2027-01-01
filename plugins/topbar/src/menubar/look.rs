//! `topbar --preview dock|menubar|about` with OXID_PREVIEW_SHOT=<file.bmp>: the dock or the menu bar drawn into a picture. No
//! window is shown, no hook is set and nothing of the desktop is touched, so a change of the look can be seen without
//! starting the bar. The dock holds a few programs every Windows has.
use super::*;

/// The icon of `file` at `px`, from its first icon group.
unsafe fn icon_from(file: &str, px: i32) -> HICON {
    let mut path = [0u16; 260];
    let w = wide(file);
    path[..w.len().min(259)].copy_from_slice(&w[..w.len().min(259)]);
    let mut ic: HICON = null_mut();
    PrivateExtractIconsW(path.as_ptr(), 0, px, px, &mut ic, null_mut(), 1, 0);
    ic
}

fn programs() -> Vec<String> {
    let win = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let mut v = Vec::new();
    // our own programs, when they were built next to this one
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(PathBuf::from)) {
        v.extend(["rust-explorer.exe", "rust-settings.exe", "monitor.exe", "photoview.exe", "wiztree.exe", "wintools.exe", "rust-shortcuts.exe"].map(|f| dir.join(f)).into_iter().filter(|p| p.is_file()).map(|p| p.to_string_lossy().into_owned()));
    }
    v.extend(["regedit.exe", r"System32\mspaint.exe", r"System32\cmd.exe", r"System32\mmc.exe", r"System32\charmap.exe", r"System32\msinfo32.exe", "hh.exe"].map(|f| format!(r"{win}\{f}")));
    v.retain(|p| std::path::Path::new(p).is_file());
    v
}

unsafe fn dock() {
    let px = mac::icon_load_px();
    let desk = GetDesktopWindow();
    let mut list = vec![Btn { pin: None, wins: Vec::new(), icon: null_mut(), mon: 0, title: String::new() }]; // Start
    // OXID_PREVIEW_APPS: other programs or entries of the Apps folder, with `;` between them
    let asked: Vec<String> = std::env::var("OXID_PREVIEW_APPS").map(|v| v.split(';').map(String::from).collect()).unwrap_or_default();
    let shown = if asked.is_empty() { programs() } else { asked.clone() };
    for (i, p) in shown.iter().enumerate() {
        let icon = if asked.is_empty() { icon_from(p, px) } else { item_icon(p, px) };
        if !icon.is_null() {
            let finder = p.ends_with("rust-explorer.exe");
            if finder {
                PINS.set(vec![Pin { lnk: Vec::new(), target: p.to_lowercase(), args: String::new(), aumid: String::new(), icon, file_manager: true }]);
            }
            list.push(Btn { pin: finder.then_some(0), wins: if i % 3 == 0 { vec![desk] } else { Vec::new() }, icon, mon: 0, title: String::new() });
        }
    }
    PRIMARY_N.set(list.len());
    BTNS.set(list);
    let class = wide("topbar_look");
    let hi = GetModuleHandleW(null());
    RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(DefWindowProcW), hInstance: hi, lpszClassName: class.as_ptr(), ..zeroed() });
    let (x, w) = bar_x_w();
    let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED, class.as_ptr(), null(), WS_POPUP, x, bar_top(), w, bar_h(), null_mut(), null_mut(), hi, null());
    liquid::warm();
    // the graphics card takes a moment to start; the frame after it is ready is the one with the glass
    let mut left = 300;
    while left > 0 && !liquid::ready() {
        thread::sleep(std::time::Duration::from_millis(100));
        left -= 1;
    }
    for _ in 0..12 {
        paint(hwnd);
        thread::sleep(std::time::Duration::from_millis(120));
    }
    println!("dock {x} {} {w} {}", bar_top(), bar_h());
}

/// Draws `what` into `file`; its place on the screen goes to the standard output for whoever puts the pieces together.
pub(crate) unsafe fn picture(what: &str, file: &std::path::Path) {
    match what {
        "dock" => return dock(),
        "about" => return about::picture(file),
        _ => {}
    }
    let w = barmon::width();
    let pct = std::env::var("OXID_PREVIEW_BATTERY").ok(); // "78", or "78+" while it charges
    let pct = pct.as_deref().unwrap_or("78");
    BAT.set((pct.trim_end_matches('+').parse().unwrap_or(78), pct.ends_with('+')));
    VOL.set((60, false));
    let dark = std::env::var_os("OXID_PREVIEW_DARK_INK").is_some();
    let (px, h) = draw::preview(mac::FINDER, dark, w);
    liquid::save_picture(file, &px, w, h);
    println!("menubar 0 0 {w} {h}");
}
