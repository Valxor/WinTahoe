//! What the window shows, shared with the thread that works.
use super::*;
use i18n::install::PRODUCT_VERSION;

pub(super) const CHANGED: u32 = WM_APP + 40; // the state is another one: paint again

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Step {
    Looking,
    Latest,          // nothing to do
    Found,           // the button waits
    Working(Phase),
    Done,
    Failed(String),
}

pub(super) struct State {
    pub step: Step,
    pub feed: Option<Feed>,
    pub apps: Vec<usize>, // the components that change, places in PLUGINS
}

pub(super) static STATE: Mutex<State> = Mutex::new(State { step: Step::Looking, feed: None, apps: Vec::new() });

pub(super) fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

fn tell(hwnd: isize) {
    unsafe { PostMessageW(hwnd as HWND, CHANGED, 0, 0) };
}

/// Reads what the newest release says.
pub(super) fn begin_look(hwnd: HWND) {
    let h = hwnd as isize;
    state().step = Step::Looking;
    tell(h);
    thread::spawn(move || {
        let found = if i18n::online::available() { update::look().map(Some) } else { Ok(None) };
        let mut s = state();
        match found {
            Ok(Some((feed, news))) => {
                s.apps = if news { update::outdated(&feed) } else { Vec::new() };
                s.step = if news { Step::Found } else { Step::Latest };
                s.feed = Some(feed);
            }
            Ok(None) => s.step = Step::Latest,
            Err(e) => s.step = Step::Failed(e),
        }
        drop(s);
        tell(h);
    });
}

/// Puts the release in.
pub(super) fn begin_update(hwnd: HWND) {
    let h = hwnd as isize;
    let Some(feed) = state().feed.clone() else { return begin_look(hwnd) };
    state().step = Step::Working(Phase::Download(0.0));
    tell(h);
    thread::spawn(move || {
        #[cfg(debug_assertions)]
        if env::var_os("WINTAHOE_PAGE").is_some() {
            return pretend(h);
        }
        let r = update::apply_release(&feed, &|p| {
            state().step = Step::Working(p);
            tell(h);
        });
        state().step = r.map_or_else(Step::Failed, |()| Step::Done);
        tell(h);
    });
}

/// `WINTAHOE_PAGE=update` in a debug build: the whole way with nothing touched, to look at it.
#[cfg(debug_assertions)]
fn pretend(h: isize) {
    let steps = (0..=40).map(|i| Phase::Download(i as f32 / 40.0)).chain([Phase::Install, Phase::Restart]);
    for p in steps {
        state().step = Step::Working(p);
        tell(h);
        thread::sleep(std::time::Duration::from_millis(if matches!(p, Phase::Download(_)) { 60 } else { 1200 }));
    }
    state().step = Step::Done;
    tell(h);
}

/// How full the progress bar is: the download is most of the time.
pub(super) fn part(p: Phase) -> f32 {
    match p {
        Phase::Download(d) => d * 0.8,
        Phase::Install => 0.86,
        Phase::Restart => 0.95,
    }
}

/// The version this PC has.
pub(super) fn own() -> &'static str {
    PRODUCT_VERSION
}
