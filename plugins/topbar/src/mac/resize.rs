//! The macOS dock's size. Its divider is dragged up and down as on a Mac: the dock and every icon on it, pinned or only
//! running, take the new size at once. Settings writes the same two numbers (`glass.txt`) and tells the bar.
use super::*;
use i18n::style::{DOCK_RANGE, old_dock_icon, resize_dock, save_glass, shared_cfg};

pub(crate) const SHARP: usize = 91; // the bar's timer: the size stands still, the icons are loaded again for it

/// The divider is held: where the pointer took it (screen px) and the dock's height then.
#[derive(Clone, Copy)]
struct Held { y: i32, dock: f32 }

thread_local! {
    static HELD: Cell<Option<Held>> = const { Cell::new(None) };
    static SHOWN: Cell<(f32, f32)> = const { Cell::new((0.0, 0.0)) }; // the sizes the bar has now
}

/// The dock's height with the pointer `up` px above where it took the divider, `scale` px per logical one.
fn dragged(dock: f32, up: i32, scale: f32) -> u8 {
    (dock + up as f32 / scale).round().clamp(DOCK_RANGE.0.into(), DOCK_RANGE.1.into()) as u8
}

/// Whether the client point x is on the divider before the Trash.
unsafe fn on_divider(hwnd: HWND, x: i32) -> bool {
    if !mac_dock() || !crate::menubar::moved() || crate::opt(crate::Opt::NoTrayLine) != 0 { return false; }
    let mut cr: RECT = zeroed();
    GetClientRect(hwnd, &mut cr);
    let l = layout(cr.right);
    let n = primary_n() as i32;
    n > 1 && x >= (apps_x0() + (n - 1) * l.bw).min(l.apps.0 - divider_room()) && x < l.apps.0
}

unsafe fn pointer() -> POINT { let mut p: POINT = zeroed(); GetCursorPos(&mut p); p }

/// The pointer over the divider says that it can be dragged. True: it was set.
pub(crate) unsafe fn cursor(hwnd: HWND) -> bool {
    let mut p = pointer();
    ScreenToClient(hwnd, &mut p);
    if HELD.get().is_none() && !on_divider(hwnd, p.x) { return false; }
    SetCursor(LoadCursorW(null_mut(), IDC_SIZENS));
    true
}

/// The left button went down at x: takes the divider if it is there.
pub(crate) unsafe fn press(hwnd: HWND, x: i32) -> bool {
    if !on_divider(hwnd, x) { return false; }
    HELD.set(Some(Held { y: pointer().y, dock: sizes().1 }));
    SetCapture(hwnd);
    true
}

/// The pointer moved. True: with the divider, nothing else is to see to.
pub(crate) unsafe fn drag(hwnd: HWND) -> bool {
    let Some(held) = HELD.get() else { return false };
    let mut cfg = shared_cfg();
    let dock = dragged(held.dock, held.y - pointer().y, crate::display_scale());
    if cfg.dock != dock {
        resize_dock(&mut cfg, dock, old_dock_icon());
        if save_glass(&cfg).is_ok() { follow(hwnd); }
    }
    true
}

/// The button was let go. True: it had the divider.
pub(crate) unsafe fn release() -> bool {
    let held = HELD.take().is_some();
    if held { ReleaseCapture(); }
    held
}

/// The sizes changed: the dock takes them now, with the icons it has; sharp ones follow once it stands still.
pub(crate) unsafe fn follow(hwnd: HWND) {
    if !mac_dock() { return; }
    let (now, was) = (sizes(), SHOWN.replace(sizes()));
    if now == was || was.0 == 0.0 { return; }
    crate::settings::relook(false);
    second::invalidate();
    SetTimer(hwnd, SHARP, 220, None);
}

pub(crate) unsafe fn sharpen(hwnd: HWND) {
    KillTimer(hwnd, SHARP);
    crate::reload_icons();
}

#[cfg(test)]
mod tests {
    use super::*;
    use i18n::style::{GLASS_DEFAULT, dock_sizes, resize_dock_icons};

    #[test]
    fn the_divider_follows_the_pointer_within_the_range() {
        assert_eq!((dragged(64.0, 0, 1.5), dragged(64.0, 15, 1.5), dragged(64.0, -15, 1.5)), (64, 74, 54));
        assert_eq!((dragged(64.0, 900, 1.0), dragged(64.0, -900, 1.0)), (DOCK_RANGE.1, DOCK_RANGE.0));
    }

    #[test]
    fn icons_keep_their_share_and_always_fit() {
        for dock in DOCK_RANGE.0..=DOCK_RANGE.1 {
            let mut c = GLASS_DEFAULT; // 48 in 64
            resize_dock(&mut c, dock, 30.0);
            assert_eq!(c.dock, dock);
            assert!((f32::from(c.icon) / f32::from(dock) - 0.75).abs() < 0.03, "{dock}: {}", c.icon);
            assert_eq!(dock_sizes(c.icon, c.dock, 0.0), (c.icon.into(), dock.into()), "drawn as set");
        }
        let mut c = GLASS_DEFAULT;
        resize_dock_icons(&mut c, 70, 30.0);
        assert_eq!((c.icon, c.dock), (70, 79), "the dock grows with them");
        resize_dock_icons(&mut c, 30, 30.0);
        assert_eq!((c.icon, c.dock), (30, 79), "and stays when they get smaller");
        let mut old = i18n::style::GlassCfg { icon: 0, dock: 0, ..GLASS_DEFAULT }; // never set
        resize_dock(&mut old, 78, 30.0);
        assert_eq!((old.icon, old.dock), (60, 78));
    }
}
