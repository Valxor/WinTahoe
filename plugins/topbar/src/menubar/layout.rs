//! Where the menu bar's items stand: pure arithmetic, tested on any host.

/// One item of the menu bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Item {
    /// The mark at the left end: the system's own menu.
    Logo,
    /// The name of the app in front.
    App,
    /// One of the app's menus, by its place in `menus::TITLES`.
    Menu(usize),
    /// The tray's overflow.
    Chevron,
    /// A tray icon kept on the bar, by its place in `bar_idx()`.
    Tray(usize),
    Lang,
    Volume,
    Battery,
    Network,
    Search,
    Control,
    Clock,
    /// The clear stretch in the middle, with the bar's own menu. Never laid out.
    Clear,
}

/// An item and the stretch it takes, client px.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Slot {
    pub(crate) item: Item,
    pub(crate) x: i32,
    pub(crate) w: i32,
}

/// Lays `left` out from the left end and `right` from the right one, `pad` px off the screen's edges. The status items
/// always stay: menus that would run into them are left out from the last one back, as on a Mac with a narrow screen.
pub(crate) fn lay(width: i32, pad: i32, left: &[(Item, i32)], right: &[(Item, i32)]) -> Vec<Slot> {
    let mut out = Vec::with_capacity(left.len() + right.len());
    let mut x = width - pad;
    for &(item, w) in right.iter().rev().filter(|i| i.1 > 0) {
        x -= w;
        out.push(Slot { item, x, w });
    }
    let end = x;
    out.reverse();
    let mut x = pad;
    let mut lead = Vec::with_capacity(left.len());
    for &(item, w) in left.iter().filter(|i| i.1 > 0) {
        if x + w > end {
            break;
        }
        lead.push(Slot { item, x, w });
        x += w;
    }
    lead.extend(out);
    lead
}

/// The item under client `x`. The bar's two corners belong to their last items: a pointer thrown there hits them.
pub(crate) fn hit(slots: &[Slot], x: i32, width: i32) -> Option<Item> {
    if x < 0 || x >= width {
        return None;
    }
    let (first, last) = (slots.first()?, slots.last()?);
    if x < first.x + first.w && first.item == Item::Logo {
        return Some(first.item);
    }
    if x >= last.x && last.item == Item::Clock {
        return Some(last.item);
    }
    slots.iter().find(|s| x >= s.x && x < s.x + s.w).map(|s| s.item)
}

/// The clear stretch between the menus and the status items: (where the menus end, where the status items begin).
pub(crate) fn clear(slots: &[Slot]) -> Option<(i32, i32)> {
    let first = slots.iter().position(|s| !matches!(s.item, Item::Logo | Item::App | Item::Menu(_)))?;
    let end = first.checked_sub(1).map_or(0, |i| slots[i].x + slots[i].w);
    Some((end, slots[first].x))
}

/// Whether what lies under the bar asks for dark text: its mean brightness `lum` (0..255), with some room around the
/// middle so that a wallpaper right at the limit does not flip the text back and forth.
pub(crate) fn dark_ink(lum: u32, was_dark: bool) -> bool {
    lum > if was_dark { 140 } else { 165 }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: [(Item, i32); 4] = [(Item::Logo, 40), (Item::App, 80), (Item::Menu(0), 60), (Item::Menu(1), 60)];
    const RIGHT: [(Item, i32); 3] = [(Item::Volume, 0), (Item::Control, 30), (Item::Clock, 120)];

    #[test]
    fn both_ends_are_filled_and_a_hidden_item_takes_no_room() {
        let s = lay(1000, 8, &LEFT, &RIGHT);
        assert_eq!(s.iter().map(|s| (s.item, s.x)).collect::<Vec<_>>(), [
            (Item::Logo, 8), (Item::App, 48), (Item::Menu(0), 128), (Item::Menu(1), 188), (Item::Control, 842), (Item::Clock, 872),
        ]);
        assert_eq!(s.last().unwrap().x + 120, 992);
    }

    #[test]
    fn a_narrow_screen_drops_the_last_menus_and_keeps_the_status_items() {
        let s = lay(380, 8, &LEFT, &RIGHT);
        assert_eq!(s.iter().map(|s| s.item).collect::<Vec<_>>(), [Item::Logo, Item::App, Item::Menu(0), Item::Control, Item::Clock]);
    }

    #[test]
    fn the_clear_stretch_is_what_neither_end_takes() {
        assert_eq!(clear(&lay(1000, 8, &LEFT, &RIGHT)), Some((248, 842)));
        assert_eq!(clear(&lay(1000, 8, &[], &RIGHT)), Some((0, 842)));
        assert_eq!(clear(&lay(1000, 8, &LEFT, &[])), None);
    }

    #[test]
    fn the_corners_belong_to_the_logo_and_the_clock() {
        let s = lay(1000, 8, &LEFT, &RIGHT);
        assert_eq!((hit(&s, 0, 1000), hit(&s, 999, 1000)), (Some(Item::Logo), Some(Item::Clock)));
        assert_eq!((hit(&s, 130, 1000), hit(&s, 500, 1000)), (Some(Item::Menu(0)), None));
        assert_eq!((hit(&s, -1, 1000), hit(&s, 1000, 1000), hit(&[], 5, 1000)), (None, None, None));
    }

    #[test]
    fn the_ink_does_not_flicker_on_a_middling_wallpaper() {
        assert!(dark_ink(200, false) && !dark_ink(60, true));
        assert!(dark_ink(150, true) && !dark_ink(150, false));
    }
}
