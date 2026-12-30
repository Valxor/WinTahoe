//! Monitor: what the PC is doing, in one calm window. The look and the pages are in `ui/`, the numbers come from `data/`.
//! Installed, it takes the place of Windows' Task Manager (`launch.rs`); any other copy is just a window.
#![cfg_attr(not(test), windows_subsystem = "windows")]
#[macro_use]
extern crate winrust_common;

mod actions;
mod admin;
mod data;
mod format;
mod gfx;
mod icons;
mod jobs;
mod launch;
mod model;
mod ui;
mod wnd;

use data::{History, Machine, Sample, services::Service, startup::Entry};
use gfx::{Gfx, R};
use model::{Col, Group};
use std::{cell::RefCell, collections::HashSet, sync::{Arc, mpsc::{Receiver, Sender}}};
use ui::{Act, Page};

/// How the traffic lights look now: HT* code of the one held down.
#[derive(Clone, Copy, Default)]
pub(crate) struct Lights {
    pub active: bool,
    pub hot: bool,
    pub held: u32,
}

pub(crate) struct App {
    pub gfx: Gfx,
    pub samples: Receiver<Sample>,
    pub sample: Arc<Sample>,
    pub hist: History,
    pub machine: Machine,
    pub library: icons::Library,
    pub page: Page,
    pub groups: Vec<Group>, // the lines of the table, in order
    pub sort: Col,
    pub flip: bool,
    pub only: bool,
    pub query: String,
    pub pick: Option<String>,
    pub unfolded: HashSet<String>,
    pub armed: bool, // "force quit" waits for its second click
    pub scroll: f32,
    pub hits: Vec<(R, Act)>,
    pub clip: Option<R>, // while the lines of the table are painted: nothing outside can be clicked
    pub mouse: (f32, f32),
    pub lights: Lights,
    pub wide: bool, // the table has room for one more column
    pub admin: bool,
    pub news: (Sender<jobs::News>, Receiver<jobs::News>),
    pub loading: bool, // a list is being read
    pub busy: Option<String>, // what is being changed
    pub turn: u32, // samples taken
    pub startup: Option<Arc<Vec<Entry>>>,
    pub services: Option<Arc<Vec<Service>>>,
    pub service: Option<(String, String)>, // the picked one and what it is for
    pub added: bool,
}

thread_local! { pub(crate) static APP: RefCell<Option<App>> = const { RefCell::new(None) } }

impl App {
    pub fn over(&self, q: R) -> bool {
        q.has(self.mouse) && self.clip.is_none_or(|c| c.has(self.mouse))
    }

    pub fn hit(&mut self, q: R, act: Act) {
        self.hits.push((q, act));
    }

    /// What a click at `p` does: the last thing painted there.
    pub fn at(&self, p: (f32, f32)) -> Option<Act> {
        self.hits.iter().rev().find(|h| h.0.has(p)).map(|h| h.1.clone())
    }

    pub fn picked(&self) -> Option<&Group> {
        let k = self.pick.as_ref()?;
        self.groups.iter().find(|g| g.key == *k)
    }

    /// Makes the lines of the table anew. With `hold` they stay in their order: nothing jumps away under the pointer.
    pub fn regroup(&mut self, hold: bool) {
        let mut v = model::groups(&self.sample.procs, |p| model::plain(p).map(String::from).or_else(|| self.library.get(p).map(|a| a.name)));
        // the other page shows them all, sorted by itself
        if self.page == Page::Apps { v.retain(|g| (!self.only || g.window) && model::found(g, &self.query)); }
        model::sort(&mut v, self.sort, self.flip);
        if hold {
            let before: Vec<String> = self.groups.iter().map(|g| g.key.clone()).collect();
            model::keep_order(&mut v, &before);
        }
        self.groups = v;
        if self.picked().is_none() { (self.pick, self.armed) = (None, false); }
    }

    /// Takes the samples that came. True: there was one.
    pub fn take(&mut self) -> bool {
        let mut any = false;
        while let Ok(s) = self.samples.try_recv() {
            // the first one measures mostly the start of this program itself
            if !self.sample.procs.is_empty() { self.hist.add(&s); }
            self.hist.warm(ui::heat::readings(&s, &self.machine));
            self.sample = Arc::new(s);
            self.turn += 1;
            any = true;
        }
        if any {
            let hold = self.page == Page::Apps && self.hits.iter().any(|h| matches!(h.1, Act::Pick(_)) && h.0.has(self.mouse));
            self.regroup(hold);
            if self.page == Page::Services && self.turn.is_multiple_of(3) { jobs::load(self); }
        }
        any
    }

    /// Temperatures are read all the time only while a page shows them.
    pub fn watch(&self) {
        data::heat::WATCHED.store(matches!(self.page, Page::Heat | Page::Gpu), std::sync::atomic::Ordering::Relaxed);
    }

    pub fn act(&mut self, act: Act) {
        let armed = std::mem::take(&mut self.armed);
        match act {
            Act::Go(p) => {
                if self.page != p { self.query.clear(); }
                (self.page, self.scroll) = (p, 0.0);
                self.watch();
                jobs::load(self);
                self.regroup(false);
            }
            Act::Sort(c) => {
                self.flip = self.sort == c && !self.flip;
                (self.sort, self.scroll) = (c, 0.0);
                self.regroup(false);
            }
            Act::Only(on) => {
                (self.only, self.scroll) = (on, 0.0);
                self.regroup(false);
            }
            Act::Pick(k) => {
                if self.page != Page::Apps {
                    (self.page, self.only, self.scroll) = (Page::Apps, false, 0.0);
                    self.query.clear();
                    self.pick = Some(k);
                } else {
                    self.pick = (self.pick.as_ref() != Some(&k)).then_some(k);
                }
                self.regroup(true);
            }
            Act::Unfold(k) => if !self.unfolded.remove(&k) { self.unfolded.insert(k); },
            Act::Clear => {
                self.query.clear();
                self.regroup(false);
            }
            Act::Folder => if let Some(g) = self.picked() { actions::folder(g) },
            Act::Quit => if let Some(g) = self.picked() { actions::quit(g) },
            Act::Service(n) => self.service = if self.service.as_ref().is_some_and(|s| s.0 == n) { None } else { Some((n.clone(), data::services::about(&n))) },
            Act::Added(on) => (self.added, self.scroll) = (on, 0.0),
            Act::Change(c) => jobs::change(self, c),
            Act::Elevate => jobs::elevate(self),
            Act::Link(site) => ui::heat::open(site),
            Act::None => {}
            Act::Force if !armed => self.armed = self.pick.is_some(),
            Act::Force => if let Some(g) = self.picked() {
                if actions::force(g) > 0 { wnd::say(t!("Windows не разрешила завершить часть процессов: они принадлежат системе или администратору.", "Windows did not let some of the processes be ended: they belong to the system or to an administrator.", fr: "Windows a refusé d’arrêter certains processus : ils appartiennent au système ou à un administrateur.", ja: "一部のプロセスは Windows により終了できませんでした。システムまたは管理者のものです。", pt: "O Windows não permitiu encerrar alguns processos: eles pertencem ao sistema ou a um administrador.", zh: "Windows 不允许结束部分进程：它们属于系统或管理员。", cs: "Systém Windows nedovolil ukončit některé procesy: patří systému nebo správci.", es: "Windows no dejó finalizar algunos procesos: pertenecen al sistema o a un administrador.", de: "Windows hat das Beenden einiger Prozesse verweigert: Sie gehören dem System oder einem Administrator.", tr: "Windows bazı işlemlerin sonlandırılmasına izin vermedi: sisteme veya bir yöneticiye aitler.", tw: "Windows 不允許結束部分處理程序：它們屬於系統或系統管理員。", ko: "일부 프로세스는 Windows에서 종료를 허용하지 않았습니다. 시스템이나 관리자의 프로세스입니다.", uk: "Windows не дала завершити деякі процеси: вони належать системі або адміністратору.", ar: "لم يسمح Windows بإنهاء بعض العمليات: فهي تخص النظام أو مسؤولًا.", pl: "System Windows nie pozwolił zakończyć niektórych procesów: należą do systemu lub administratora.").into()); }
            },
        }
    }

    /// A typed character goes to the search: that of the page, or that of the programs.
    pub fn typed(&mut self, c: char) {
        match c {
            '\u{8}' => { self.query.pop(); }
            '\u{1b}' => if self.query.is_empty() { (self.pick, self.service) = (None, None) } else { self.query.clear() },
            c if !c.is_control() && self.query.chars().count() < 60 => self.query.push(c),
            _ => return,
        }
        if !matches!(self.page, Page::Apps | Page::Startup | Page::Services) && !self.query.is_empty() { (self.page, self.only) = (Page::Apps, false); }
        self.scroll = 0.0;
        self.regroup(false);
    }
}

/// Now as FILETIME: 100 ns since 1601.
pub(crate) fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64 / 100 + 116_444_736_000_000_000)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == admin::FLAG) { std::process::exit(admin::run_cli(&args[1..]) as i32); }
    if let Some(page) = launch::begin(&args) { wnd::run(page); }
}
