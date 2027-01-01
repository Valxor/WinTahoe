//! The questions of the bar: a WinTahoe alert (`winrust_common::alert`) on the screen of the pointer.
use super::*;
use winrust_common::alert::{self, Alert, Button, Sign};

const ACTION: i32 = 101;
const MORE: i32 = 102;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Choice { No, Yes, /// The third button.
    More }

/// Cancel is the button Enter presses: the bar may ask while somebody types elsewhere.
fn question(text: &str, verb: &str, danger: bool, sign: Sign, more: Option<&str>) -> Alert {
    let (heading, body) = alert::split(text, winrust_common::install::PRODUCT);
    let action = Button { danger, ..Button::new(ACTION, verb) };
    let buttons = [Some(action), more.map(|m| Button::new(MORE, m)), Some(Button::new(IDCANCEL, power_cancel()))].into_iter().flatten().collect();
    Alert { default: IDCANCEL, cancel: Some(IDCANCEL), sign, ..Alert::new(heading, body, buttons) }
}

/// Asks with a `verb` button beside Cancel. True = the button was chosen.
pub(crate) fn confirm(text: &str, verb: &str, danger: bool, sign: Sign) -> bool { choose(text, verb, danger, sign, None) == Choice::Yes }

/// Asks with a `verb` button beside Cancel, and `more` between them. One question at a time: the bar goes on working behind
/// it, and a second one is answered with no.
pub(super) fn choose(text: &str, verb: &str, danger: bool, sign: Sign, more: Option<&str>) -> Choice {
    thread_local! { static UP: Cell<bool> = const { Cell::new(false) }; }
    if UP.replace(true) {
        return Choice::No;
    }
    let answer = alert::show(null_mut(), &question(text, verb, danger, sign, more));
    UP.set(false);
    match answer { Some((ACTION, _)) => Choice::Yes, Some((MORE, _)) => Choice::More, _ => Choice::No }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_and_escape_never_restart_the_pc() {
        let a = question("Restart?\nPrograms will be closed.", "Restart", true, Sign::POWER, Some("Later…"));
        assert_eq!((a.default, a.cancel), (IDCANCEL, Some(IDCANCEL)));
        assert_eq!((a.heading.as_str(), a.body.as_str()), ("Restart?", "Programs will be closed."));
        assert!(a.buttons.iter().any(|b| b.id == ACTION && b.danger));
        assert_eq!(a.buttons.iter().map(|b| b.id).collect::<Vec<_>>(), [ACTION, MORE, IDCANCEL]);
    }
}
