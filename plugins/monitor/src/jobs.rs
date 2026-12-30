//! Work that may take long, each on a thread of its own: reading the startup entries and the services, changing one of them.
use crate::{App, admin::{self, Change}, data::{services::{self, Service}, startup::{self, Entry}}, ui::Page, wnd};
use std::sync::Arc;

pub(crate) enum News {
    Startup(Vec<Entry>),
    Services(Vec<Service>),
    Done(Result<(), u32>),
    Leave, // the copy with administrator rights runs: this one goes
}

fn run(a: &App, f: impl FnOnce(&dyn Fn(News)) + Send + 'static) {
    let to = a.news.0.clone();
    std::thread::spawn(move || f(&|n| {
        let _ = to.send(n);
        wnd::news();
    }));
}

/// Reads the list the page shows, unless that is being done.
pub(crate) fn load(a: &mut App) {
    if a.loading { return; }
    match a.page {
        Page::Startup => run(a, |tell| tell(News::Startup(startup::list()))),
        Page::Services => run(a, |tell| tell(News::Services(services::list()))),
        _ => return,
    }
    a.loading = true;
}

/// Makes the change, then reads the list again. One at a time.
pub(crate) fn change(a: &mut App, c: Change) {
    if a.busy.is_some() { return; }
    let (Change::Startup(key, _) | Change::Service(key, _)) = &c;
    a.busy = Some(key.clone());
    run(a, move |tell| {
        let r = c.run(wnd::window());
        tell(match c {
            Change::Startup(..) => News::Startup(startup::list()),
            Change::Service(..) => News::Services(services::list()),
        });
        tell(News::Done(r));
    });
}

/// Opens this program again as administrator, on the same page.
pub(crate) fn elevate(a: &mut App) {
    if a.busy.is_some() { return; }
    a.busy = Some(String::new());
    let page = a.page.word();
    run(a, move |tell| tell(match admin::elevated(wnd::window(), page, false) {
        Ok(_) => News::Leave,
        Err(e) => News::Done(Err(e)),
    }));
}

/// Takes what the threads found out. True: this window is to close.
pub(crate) fn take(a: &mut App) -> bool {
    while let Ok(n) = a.news.1.try_recv() {
        match n {
            News::Startup(v) => (a.startup, a.loading) = (Some(Arc::new(v)), false),
            News::Services(v) => (a.services, a.loading) = (Some(Arc::new(v)), false),
            News::Done(r) => {
                a.busy = None;
                if let Some(t) = r.err().and_then(admin::why) { wnd::say(t); }
            }
            News::Leave => return true,
        }
    }
    false
}
