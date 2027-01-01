//! The message box of WinTahoe, as an alert on macOS Tahoe: a pane of glass with a picture of what kind of message it is, a bold line, what
//! there is to know, and capsules to answer with. `message_box` takes the arguments of `MessageBoxW` and gives the same
//! answers, so a program only changes the name it calls. This file is what an alert says and where things are; `wnd`
//! shows it, `paint` draws it.
mod paint;
mod sign;
mod texts;
mod wnd;

pub use sign::Sign;
pub(crate) use sign::draw as draw_sign;
pub use texts::{cancel, close, no, retry, yes};
pub(crate) use wnd::screen_of;
pub use wnd::{message_box, picture, set_icon, show, show_live};

#[derive(Clone, Debug, PartialEq)]
pub struct Button {
    pub id: i32,
    pub label: String,
    /// A second, smaller line: what the answer does.
    pub note: String,
    /// It destroys something: red, and never the one Enter presses unless it was asked for.
    pub danger: bool,
    /// The letter that answers with it.
    pub key: Option<char>,
}

impl Button {
    pub fn new(id: i32, label: impl Into<String>) -> Self { Self { id, label: label.into(), note: String::new(), danger: false, key: None } }

    /// A label as menus have them: `&` marks its letter ("&Restart"), which may stand in brackets behind it ("再起動(&R)").
    pub fn keyed(id: i32, label: &str) -> Self {
        let key = label.split_once('&').and_then(|(_, r)| r.chars().next());
        let shown = key.map_or(label.to_string(), |k| label.replace(&format!("(&{k})"), "").replace('&', ""));
        Self { key: key.and_then(|k| k.to_lowercase().next()), ..Self::new(id, shown) }
    }
}

#[derive(Clone, Debug)]
pub struct Alert {
    pub heading: String,
    pub body: String,
    /// The main answer first. Two short ones stand side by side, the one Enter presses at the right, as on a Mac.
    pub buttons: Vec<Button>,
    /// The blue one, pressed by Enter.
    pub default: i32,
    /// What Escape answers; None: it must be answered.
    pub cancel: Option<i32>,
    pub sign: Sign,
    /// The words beside a check box over the buttons.
    pub check: Option<String>,
    /// A bar under the text, 0 to 1.
    pub progress: Option<f32>,
}

impl Alert {
    pub fn new(heading: impl Into<String>, body: impl Into<String>, buttons: Vec<Button>) -> Self {
        let default = buttons.first().map_or(0, |b| b.id);
        Self { heading: heading.into(), body: body.into(), buttons, default, cancel: None, sign: Sign::Info, check: None, progress: None }
    }
}

/// Whether the text stands in the middle under its sign. A long one is easier to read from the left.
fn centered(a: &Alert) -> bool { a.body.chars().count() <= 260 && a.body.lines().count() <= 8 }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Rc { pub l: i32, pub t: i32, pub r: i32, pub b: i32 }

impl Rc {
    pub fn w(self) -> i32 { self.r - self.l }
    pub fn h(self) -> i32 { self.b - self.t }
    pub fn has(self, x: i32, y: i32) -> bool { x >= self.l && x < self.r && y >= self.t && y < self.b }
}

#[derive(Clone, Debug, Default)]
pub struct Layout {
    pub w: i32,
    pub h: i32,
    pub icon: Rc,
    pub heading: Rc,
    pub body: Rc,
    pub bar: Rc,
    pub check: Rc,
    pub buttons: Vec<Rc>, // in the order of `Alert::buttons`
}

/// The three sizes of text of an alert.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Text { Heading, Body, Label, Note }

/// Where everything is, for a scale (1 = 96 dpi) and the height there is on the screen. `measure(text, kind, width)`
/// gives the size of a text broken at a width.
pub fn layout(a: &Alert, scale: f32, room: i32, measure: impl Fn(&str, Text, i32) -> (i32, i32)) -> Layout {
    let p = |v: i32| (v as f32 * scale).round() as i32;
    let mut lo = Layout::default();
    // a longer text gets a wider card before it gets a card too tall for the screen
    let long = a.body.chars().count();
    let first = if long > 700 { 2 } else if long > 260 { 1 } else { 0 };
    for (i, w) in [300, 380, 480, 640].into_iter().enumerate().skip(first) {
        lo = place(a, p(w), &p, &measure);
        if lo.h <= room || i == 3 { break; }
    }
    if lo.h > room { // the text ends in dots, the buttons stay on the screen
        let over = (lo.h - room).min(lo.body.h() - p(40)).max(0);
        lo.h -= over;
        lo.body.b -= over;
        for r in lo.buttons.iter_mut().chain([&mut lo.check, &mut lo.bar]) { (r.t, r.b) = (r.t - over, r.b - over); }
    }
    lo
}

fn place(a: &Alert, w: i32, p: &impl Fn(i32) -> i32, measure: &impl Fn(&str, Text, i32) -> (i32, i32)) -> Layout {
    let (pad, gap) = (p(22), p(8));
    let inner = w - 2 * pad;
    let side = p(56);
    let icon = Rc { l: (w - side) / 2, t: pad, r: (w - side) / 2 + side, b: pad + side };
    let mut y = icon.b + p(14);
    let mut text = |s: &str, kind: Text, before: i32| {
        if s.is_empty() { return Rc { l: pad, t: y, r: pad + inner, b: y }; }
        let r = Rc { l: pad, t: y + before, r: pad + inner, b: y + before + measure(s, kind, inner).1 };
        y = r.b;
        r
    };
    let heading = text(&a.heading, Text::Heading, 0);
    let body = text(&a.body, Text::Body, if a.heading.is_empty() { 0 } else { p(6) });
    let mut bar = Rc::default();
    if a.progress.is_some() {
        bar = Rc { l: pad, t: y + p(16), r: pad + inner, b: y + p(22) };
        y = bar.b;
    }
    let mut check = Rc::default();
    if let Some(s) = &a.check {
        let h = measure(s, Text::Body, inner - p(26)).1.max(p(18));
        let free = (inner - p(28) - measure(s, Text::Body, 0).0).max(0); // in the middle as well, when it is one line
        check = Rc { l: pad + free / 2, t: y + p(14), r: pad + inner - free / 2, b: y + p(14) + h };
        y = check.b;
    }
    y += p(20);
    let mut buttons = vec![Rc::default(); a.buttons.len()];
    let half = (inner - gap) / 2;
    let short = a.buttons.iter().all(|b| b.note.is_empty() && measure(&b.label, Text::Label, 0).0 + p(24) <= half);
    if a.buttons.len() == 2 && short {
        let main = usize::from(a.buttons[1].id == a.default); // the blue one stands at the right
        buttons[1 - main] = Rc { l: pad, t: y, r: pad + half, b: y + p(32) };
        buttons[main] = Rc { l: w - pad - half, t: y, r: w - pad, b: y + p(32) };
        y += p(32);
    } else {
        for (i, (r, b)) in buttons.iter_mut().zip(&a.buttons).enumerate() {
            if i > 0 { y += gap; }
            let lines = measure(&b.label, Text::Label, inner - p(24)).1;
            let note = if b.note.is_empty() { 0 } else { p(2) + measure(&b.note, Text::Note, inner - p(28)).1 };
            let h = p(32).max(lines + note + p(14));
            *r = Rc { l: pad, t: y, r: pad + inner, b: y + h };
            y += h;
        }
    }
    Layout { w, h: y + p(20), icon, heading, body, bar, check, buttons }
}

/// The text of a message box as an alert's: its first paragraph is the bold line when it is short enough to be one,
/// else the title of the box is.
pub fn split(text: &str, title: &str) -> (String, String) {
    let text = text.replace("\r\n", "\n");
    let text = text.trim();
    let cut = text.split_once("\n\n").or_else(|| text.split_once('\n'));
    let (head, rest) = cut.unwrap_or((text, ""));
    if head.chars().count() <= 130 { (head.trim().into(), rest.trim().into()) } else { (title.trim().into(), text.into()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(s: &str, kind: Text, w: i32) -> (i32, i32) {
        let size = if kind == Text::Note { 6 } else { 7 };
        let full = s.chars().count() as i32 * size;
        if w <= 0 { (full, 17) } else { (full.min(w), ((full + w - 1) / w).max(1) * 17) }
    }

    fn alert(body: &str, labels: &[&str]) -> Alert {
        Alert::new("Delete it?", body, labels.iter().zip(1..).map(|(l, i)| Button::new(i, *l)).collect())
    }

    #[test]
    fn two_short_answers_stand_side_by_side_the_main_one_at_the_right() {
        let lo = layout(&alert("It cannot be undone.", &["Delete", "Cancel"]), 1.0, 900, fake);
        assert!(lo.buttons[1].r < lo.buttons[0].l && lo.buttons[0].t == lo.buttons[1].t);
        assert_eq!((lo.buttons[1].l, lo.w - lo.buttons[0].r), (22, 22));
        assert_eq!(lo.icon.l, lo.w - lo.icon.r, "the sign is in the middle");
    }

    #[test]
    fn three_answers_or_a_long_one_stand_in_a_column() {
        for labels in [&["Save", "Do not save", "Cancel"][..], &["Replace the file in the folder", "Cancel"]] {
            let lo = layout(&alert("", labels), 1.5, 900, fake);
            assert!(lo.buttons.windows(2).all(|b| b[0].b < b[1].t && b[0].l == b[1].l), "{labels:?}");
            assert!(lo.buttons.last().unwrap().b < lo.h);
        }
    }

    #[test]
    fn a_text_longer_than_the_screen_leaves_the_buttons_on_it() {
        let lo = layout(&alert(&"word ".repeat(4000), &["OK"]), 1.0, 700, fake);
        assert_eq!((lo.w, lo.h), (640, 700));
        assert!(lo.body.b < lo.buttons[0].t && lo.buttons[0].b < 700);
    }

    #[test]
    fn a_long_text_is_not_centered() {
        assert!(centered(&alert("It cannot be undone.", &["OK"])) && !centered(&alert(&"word ".repeat(80), &["OK"])) && !centered(&alert(&"a\n".repeat(12), &["OK"])));
    }

    #[test]
    fn a_check_box_has_its_own_line() {
        let a = Alert { check: Some("Do this for all of them".into()), ..alert("Two files", &["Yes", "No"]) };
        let lo = layout(&a, 1.0, 900, fake);
        assert!(lo.body.b < lo.check.t && lo.check.b < lo.buttons[0].t);
    }

    #[test]
    fn a_label_tells_its_letter() {
        let b = |s| { let b = Button::keyed(1, s); (b.label, b.key) };
        assert_eq!(b("&Restart"), ("Restart".into(), Some('r')));
        assert_eq!(b("再起動(&R)"), ("再起動".into(), Some('r')));
        assert_eq!(b("Se déc&onnecter"), ("Se déconnecter".into(), Some('o')));
        assert_eq!(b("OK"), ("OK".into(), None));
    }

    #[test]
    fn the_first_paragraph_is_the_bold_line_unless_it_is_long() {
        assert_eq!(split("Not saved\r\n\r\nThe disk is full.\nTry again.", "Notepad"), ("Not saved".into(), "The disk is full.\nTry again.".into()));
        assert_eq!(split("Done", "Notepad"), ("Done".into(), String::new()));
        let long = "x".repeat(200);
        assert_eq!(split(&long, "Notepad"), ("Notepad".into(), long.clone()));
    }
}
