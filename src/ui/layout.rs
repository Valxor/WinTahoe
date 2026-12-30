//! Where everything stands on the installer's desktop, logical px. Pure: tested on its own (`[[test]] installer-desktop`).

pub(crate) const DESK_W: f32 = 980.0;
/// The picture ends here and the footer with the buttons starts.
pub(crate) const DESK_H: f32 = 638.0;
/// The menu bar on top of the picture: with the Dock, the topbar component.
pub(crate) const MENU_B: f32 = 30.0;
/// Below the windows: the headline and the summary / hover description.
pub(crate) const SAY_T: f32 = 446.0;
/// The Dock: left, top, right, bottom.
pub(crate) const DOCK: [f32; 4] = [236.0, 554.0, 744.0, 622.0];
const _: () = assert!(MENU_B < SAY_T && SAY_T < DOCK[1] && DOCK[3] < DESK_H && DOCK[2] < DESK_W);

/// A component on the desktop: left, top, right, bottom. None = the menu bar and the Dock (topbar), or one nobody placed.
pub(crate) fn place(name: &str) -> Option<[f32; 4]> {
    let (l, t, w, h) = match name {
        "rust-explorer" => (40.0, 58.0, 430.0, 286.0),
        "rust-settings" => (492.0, 58.0, 262.0, 178.0),
        "monitor" => (492.0, 250.0, 262.0, 94.0),
        // the small programs, one under the other as icons on a desktop
        "wintools" => (778.0, 58.0, 166.0, 62.0),
        "photoview" => (778.0, 132.7, 166.0, 62.0),
        "wiztree" => (778.0, 207.3, 166.0, 62.0),
        "rust-shortcuts" => (778.0, 282.0, 166.0, 62.0),
        "rust-search" => (230.0, 368.0, 520.0, 58.0),
        _ => return None,
    };
    Some([l, t, l + w, t + h])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `name: ..` of every component that is offered; the ones that can only be removed are `legacy(..)` lines.
    fn plugin_names() -> Vec<&'static str> {
        let table = include_str!("../main.rs").split_once("const PLUGINS").unwrap().1;
        let names: Vec<&str> = table.lines().filter_map(|l| l.trim().strip_prefix("name: ")).map(|n| match n.split(',').next().unwrap() {
            "RUST_EXPLORER" => "rust-explorer",
            quoted => quoted.trim_matches('"'),
        }).collect();
        assert!(names.contains(&"topbar") && names.len() >= 4, "the PLUGINS table was not read: {names:?}");
        names
    }

    #[test]
    fn every_component_has_a_place() {
        for n in plugin_names() {
            assert!(n == "topbar" || place(n).is_some(), "{n} has no place on the installer's desktop: the window could not install it");
        }
    }

    #[test]
    fn components_stay_on_the_desktop_and_apart() {
        let all: Vec<_> = plugin_names().into_iter().filter_map(|n| Some((n, place(n)?))).collect();
        for (k, (n, a)) in all.iter().enumerate() {
            assert!(a[0] >= 0.0 && a[1] >= MENU_B && a[2] <= DESK_W && a[3] <= SAY_T, "{n} leaves the desktop");
            for (m, b) in &all[k + 1..] {
                assert!(a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1], "{n} covers {m}");
            }
        }
    }
}
