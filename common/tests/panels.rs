//! The alerts and the panels as they are on a screen, answered with keys and clicks, on a desktop of their own that is
//! never shown: whoever sits at the computer sees nothing of it.
use std::{path::PathBuf, ptr::{null, null_mut}, thread, time::{Duration, Instant}};
use windows_sys::{Win32::{Foundation::*, System::StationsAndDesktops::*, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}}, core::w};
use winrust_common::{alert, panels::{color, files::{self, Answer, Ask, Mode}, font::{self, Font}}};

fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

/// The window of class `class`, once it is there and shown.
fn find(class: &str) -> HWND {
    let (class, t) = (wide(class), Instant::now());
    loop {
        let h = unsafe { FindWindowW(class.as_ptr(), null()) };
        if !h.is_null() && unsafe { IsWindowVisible(h) } != 0 { return h; }
        assert!(t.elapsed().as_secs() < 8, "no window");
        thread::sleep(Duration::from_millis(5));
    }
}

fn gone(h: HWND) {
    let t = Instant::now();
    while unsafe { IsWindow(h) } != 0 { assert!(t.elapsed().as_secs() < 8, "the window stays"); thread::sleep(Duration::from_millis(5)); }
}

fn key(h: HWND, vk: u16) { unsafe { PostMessageW(h, WM_KEYDOWN, vk as usize, 0) }; }

/// Runs `drive` on the same desktop while `show` waits for its answer.
fn with<T>(desk: isize, drive: impl FnOnce() + Send + 'static, show: impl FnOnce() -> T) -> T {
    let t = thread::spawn(move || { assert_ne!(unsafe { SetThreadDesktop(desk as _) }, 0); drive(); });
    let r = show();
    t.join().unwrap();
    r
}

#[test]
fn they_answer_to_keys_and_clicks() {
    let root = std::env::temp_dir().join(format!("wintahoe-panels-{}", std::process::id()));
    std::fs::create_dir_all(root.join("Inside")).unwrap();
    for f in ["a.txt", "b.txt", "c.png"] { std::fs::write(root.join(f), "x").unwrap(); }
    let desk = unsafe {
        let d = CreateDesktopW(wide(&format!("WinTahoePanels{}", std::process::id())).as_ptr(), null(), null(), 0, GENERIC_ALL, null());
        assert!(!d.is_null());
        d
    };
    let d = desk as isize;
    let dir = root.clone();
    // a thread that has no window yet can change its desktop
    thread::spawn(move || unsafe {
        assert_ne!(SetThreadDesktop(d as _), 0);
        let owner = CreateWindowExW(0, w!("STATIC"), w!("Test"), WS_POPUP | WS_VISIBLE, 0, 0, 500, 400, null_mut(), null_mut(), null_mut(), null()) as isize;
        let ask = |flags| alert::message_box(owner as HWND, wide("Erase it?\n\nIt is gone then.").as_ptr(), wide("Test").as_ptr(), flags);

        assert_eq!(with(d, || key(find("WinTahoeAlert"), VK_RETURN), || ask(MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2)), IDNO);
        assert_eq!(with(d, || { let h = find("WinTahoeAlert"); key(h, VK_TAB); key(h, VK_RETURN); }, || ask(MB_YESNO | MB_DEFBUTTON2)), IDYES);
        assert_eq!(with(d, || key(find("WinTahoeAlert"), VK_ESCAPE), || ask(MB_OKCANCEL)), IDCANCEL);
        // Escape is no answer to yes or no; the owner is disabled meanwhile and wakes up after
        let r = with(d, move || {
            let h = find("WinTahoeAlert");
            key(h, VK_ESCAPE);
            thread::sleep(Duration::from_millis(80));
            assert!(IsWindow(h) != 0 && IsWindowEnabled(owner as HWND) == 0);
            // the right one of two, near the lower right corner of the card
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            let s = r.right as f32 / 368.0;
            let at = ((r.right as f32 - 90.0 * s) as u16 as isize) | (((r.bottom as f32 - 70.0 * s) as u16 as isize) << 16);
            for m in [WM_MOUSEMOVE, WM_LBUTTONDOWN, WM_LBUTTONUP] { PostMessageW(h, m, 0, at); }
        }, || ask(MB_YESNO));
        assert_eq!((r, IsWindowEnabled(owner as HWND) != 0), (IDYES, true));

        let filter = "Text|*.txt|All|*.*|";
        let at = |mode, name: &'static str| Ask { mode, filter, folder: Some(&dir), name, ..Ask::default() };
        let wait = || thread::sleep(Duration::from_millis(250)); // the folder is read on another thread
        let got = with(d, move || { let h = find("WinTahoeFiles"); wait(); key(h, VK_END); key(h, VK_RETURN); }, || files::ask(owner as HWND, &at(Mode::Open, "")));
        assert_eq!(got, Answer::Path(dir.join("b.txt"))); // the picture is not among the texts
        assert_eq!(with(d, || key(find("WinTahoeFiles"), VK_ESCAPE), || files::ask(owner as HWND, &at(Mode::Open, ""))), Answer::Cancelled);
        let got = with(d, move || { let h = find("WinTahoeFiles"); wait(); key(h, VK_HOME); key(h, VK_RETURN); wait(); PostMessageW(h, WM_NULL, 0, 0); key(h, VK_ESCAPE); }, || files::ask(owner as HWND, &at(Mode::Open, "")));
        assert_eq!(got, Answer::Cancelled); // Enter on a folder goes into it

        // a name that is taken is asked about, and gets its extension
        let got = with(d, move || {
            let h = find("WinTahoeFiles");
            wait();
            let name = GetDlgItem(h, 2);
            for (text, taken) in [("a", true), ("new", false)] {
                SendMessageW(name, WM_SETTEXT, 0, wide(text).as_ptr() as isize);
                key(name, VK_RETURN);
                if taken { let a = find("WinTahoeAlert"); key(a, VK_ESCAPE); gone(a); assert_ne!(IsWindow(h), 0); }
            }
        }, || files::ask(owner as HWND, &at(Mode::Save, "old.txt")));
        assert_eq!(got, Answer::Path(dir.join("new.txt")));

        let got = with(d, move || { let h = find("WinTahoeFiles"); wait(); key(h, VK_HOME); key(h, VK_RETURN); wait(); key(h, VK_RETURN); }, || files::ask(owner as HWND, &at(Mode::Folder, "")));
        assert_eq!(got, Answer::Path(dir.join("Inside")));

        let got = with(d, || {
            let h = find("WinTahoePanel");
            SendMessageW(GetDlgItem(h, 1), WM_SETTEXT, 0, wide("#102030").as_ptr() as isize);
            thread::sleep(Duration::from_millis(50));
            key(h, VK_RETURN);
        }, || color::ask(owner as HWND, 0x00FF_FFFF));
        assert_eq!(got, Some(0x0030_2010));
        let font = Font { name: "Arial".into(), size: Some(11), bold: true, italic: false };
        assert_eq!(with(d, || key(find("WinTahoePanel"), VK_RETURN), || font::ask(owner as HWND, font.clone())), Some(font.clone()));
        assert_eq!(with(d, || key(find("WinTahoePanel"), VK_ESCAPE), || font::ask(owner as HWND, font.clone())), None);
        DestroyWindow(owner as HWND);
    }).join().unwrap();
    unsafe { CloseDesktop(desk) };
    let me = std::env::current_exe().unwrap().file_stem().unwrap().to_string_lossy().to_lowercase();
    winrust_common::reg::delete_value(r"HKCU\Software\WinRust\Panels", &me);
    let files: Vec<PathBuf> = ["a.txt", "b.txt", "c.png"].iter().map(|f| root.join(f)).collect();
    for f in files { std::fs::remove_file(f).unwrap(); }
    std::fs::remove_dir(root.join("Inside")).unwrap();
    std::fs::remove_dir(&root).unwrap();
}
