//! Which components the installer window and the command line pick, and what follows from a click.

pub(crate) const RUST_EXPLORER: &str = "rust-explorer";

/// Resolve explicit names and "all" in installer table order, regardless of the argument order.
pub(crate) fn install_order<'a, I: Iterator<Item = usize>>(
    names: &[&'a str],
    defaults: impl Fn() -> I,
    find: impl Fn(&str) -> Option<usize>,
) -> Result<Vec<usize>, &'a str> {
    let mut indices = Vec::new();
    for &name in names {
        if name == "all" {
            indices.extend(defaults());
        } else {
            indices.push(find(name).ok_or(name)?);
        }
    }
    indices.sort_unstable();
    indices.dedup();
    Ok(indices)
}

/// What the window's button does with the switches: (to remove, to install). A switch says "I want this installed", so
/// only the difference is touched. `rows` is in install order; removal runs backwards (rust-explorer before topbar).
pub(crate) fn plan(rows: &[usize], installed: impl Fn(usize) -> bool, wanted: impl Fn(usize) -> bool) -> (Vec<usize>, Vec<usize>) {
    let remove = rows.iter().rev().copied().filter(|&i| installed(i) && !wanted(i)).collect();
    let install = rows.iter().copied().filter(|&i| !installed(i) && wanted(i)).collect();
    (remove, install)
}

/// A switch that drags another along: rust-explorer needs topbar (on pulls topbar on, topbar off pulls rust-explorer off).
pub(crate) fn linked(name: &str, on: bool) -> Option<(&'static str, bool)> {
    match (name, on) {
        (RUST_EXPLORER, true) => Some(("topbar", true)),
        ("topbar", false) => Some((RUST_EXPLORER, false)),
        _ => None,
    }
}

/// What the last linked click changed besides itself: (clicked, dragged along, its switch before).
pub(crate) type Dragged = Option<(usize, usize, bool)>;

/// The other switch to set after `i` was clicked, and what to remember. A second click on `i` puts back what the first
/// one dragged along: without it, topbar off and on again left the Explorer replacement marked for removal.
pub(crate) fn drag(memory: Dragged, i: usize, link: Option<(usize, bool)>, ticked: impl Fn(usize) -> bool) -> (Option<(usize, bool)>, Dragged) {
    match (memory, link) {
        (Some((by, other, was)), _) if by == i => (Some((other, was)), None),
        (_, Some((o, v))) if ticked(o) != v => (Some((o, v)), Some((i, o, ticked(o)))),
        (m, _) => (None, m.filter(|&(_, other, _)| other != i)), // the user decided about the dragged one
    }
}

/// Replaces nothing in Windows: the window installs it without questions.
pub(crate) fn replaces_nothing(name: &str) -> bool {
    matches!(name, "rust-settings" | "photoview" | "wiztree" | "rust-shortcuts")
}

/// What the window has picked when it opens: what is installed, and on a system without WinTahoe all of it, because the look
/// is only whole with every part.
pub(crate) fn preselected(installed: bool, fresh: bool) -> bool {
    installed || fresh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_order_expands_defaults_and_deduplicates_in_table_order() {
        let plugins = ["rust-search", "topbar", RUST_EXPLORER, "purge"];
        let defaults = || [0, 1].into_iter();
        let find = |name: &str| plugins.iter().position(|&plugin| plugin == name);
        assert_eq!(install_order(&[RUST_EXPLORER, "all", "topbar"], defaults, find), Ok(vec![0, 1, 2]));
        assert_eq!(install_order(&["purge", "unknown"], defaults, find), Err("unknown"));
    }

    #[test]
    fn plan_touches_only_the_difference() {
        // 0 installed+wanted, 1 installed+unwanted, 2 new+wanted, 3 new+unwanted, 4 installed+unwanted
        let inst = [true, true, false, false, true];
        let want = [true, false, true, false, false];
        let (rm, add) = plan(&[0, 1, 2, 3, 4], |i| inst[i], |i| want[i]);
        assert_eq!(rm, vec![4, 1]); // backwards
        assert_eq!(add, vec![2]);
    }

    #[test]
    fn explorer_and_topbar_go_together() {
        assert_eq!(linked(RUST_EXPLORER, true), Some(("topbar", true)));
        assert_eq!(linked("topbar", false), Some((RUST_EXPLORER, false)));
        assert_eq!(linked("topbar", true), None);
    }

    #[test]
    fn a_second_click_puts_the_dragged_switch_back() {
        // 0 = topbar, 1 = explorer, both on: topbar off drags explorer off, topbar on brings it back
        let (set, memory) = drag(None, 0, Some((1, false)), |_| true);
        assert_eq!((set, memory), (Some((1, false)), Some((0, 1, true))));
        assert_eq!(drag(memory, 0, None, |_| false), (Some((1, true)), None));
        // an unrelated click keeps the memory, a click on the dragged one drops it
        assert_eq!(drag(memory, 5, None, |_| false), (None, memory));
        assert_eq!(drag(memory, 1, Some((0, true)), |_| false), (Some((0, true)), Some((1, 0, false))));
        // nothing was dragged: nothing to put back
        assert_eq!(drag(None, 0, Some((1, false)), |_| false), (None, None));
    }

    #[test]
    fn a_fresh_system_gets_the_whole_look_and_another_one_starts_as_it_is() {
        assert!(preselected(false, true));
        assert!(preselected(true, false));
        assert!(!preselected(false, false)); // removed on purpose earlier: not picked again
    }

    #[test]
    fn what_changes_nothing_in_windows_installs_without_a_question() {
        for name in ["rust-settings", "photoview", "wiztree", "rust-shortcuts"] {
            assert!(replaces_nothing(name), "{name}");
        }
        for name in ["rust-search", "topbar", RUST_EXPLORER, "wintools"] {
            assert!(!replaces_nothing(name), "{name}");
        }
    }
}
