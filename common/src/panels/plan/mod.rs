//! The panel that plans a shut down (a day in a month, an hour and a minute) or a restart every so many hours from an hour on.
//! Each number is a box of its own: type it, use the arrow keys, the wheel or the two small arrows.
mod paint;
mod texts;
#[cfg(test)]
mod tests;

use super::frame::{self, Mouse, Panel, has};
use crate::power::{Action, plan::{self, DAY, HOUR, MOST_HOURS, Plan, Secs}};
use std::{cell::Cell, ptr::null};
use windows_sys::Win32::{Foundation::{HWND, RECT}, Graphics::Gdi::*, UI::Input::KeyboardAndMouse::*};

const WIDE: i32 = 330;

/// What the person wants.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Answer { Set(Plan), /// The plan there is goes.
    Off }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Field { Day, Every, Hour, Minute }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Part { Day(i32), Before, After, Box(Field), Up(Field), Down(Field), Off, Cancel, Ok }

struct Planner {
    s: f32,
    fonts: [HFONT; 3], // text, bold, small
    restart: bool,
    old: Option<Plan>,
    now: fn() -> Secs,
    day: Cell<Secs>,          // the chosen one, at 0:00
    month: Cell<(i32, i32)>,  // the one in view
    first: i32,               // the day a week begins with, 0 = Monday
    every: Cell<i32>,
    hour: Cell<i32>,
    minute: Cell<i32>,
    field: Cell<Field>,
    fresh: Cell<bool>, // the next digit begins the number anew
    hot: Cell<Option<Part>>,
    held: Cell<Option<Part>>,
    done: Cell<Option<bool>>,
    off: Cell<bool>,
}

impl Drop for Planner { fn drop(&mut self) { for f in self.fonts { unsafe { DeleteObject(f) }; } } }

fn size(restart: bool, old: bool) -> (i32, i32) { (WIDE, if restart { 316 } else { 500 } + if old { 40 } else { 0 }) }

impl Planner {
    fn new(action: Action, old: Option<Plan>, now: fn() -> Secs, s: f32) -> Self {
        let restart = action == Action::Restart;
        // an hour from now, at a round time; a restart while everybody sleeps
        let at = old.map_or_else(|| if restart { plan::next_time(now(), 2, 0) } else { (now() + HOUR + 299) / 300 * 300 }, |p| p.at);
        let (y, m, _) = plan::date(at);
        let of_day = at.rem_euclid(DAY);
        Self {
            s, fonts: paint::fonts(s), restart, old, now, day: Cell::new(at - of_day), month: Cell::new((y, m)), first: paint::first_weekday(),
            every: Cell::new(old.map_or(24, |p| p.every as i32)), hour: Cell::new((of_day / HOUR) as i32), minute: Cell::new((of_day % HOUR / 60) as i32),
            field: Cell::new(if restart { Field::Every } else { Field::Hour }), fresh: Cell::new(true), hot: Cell::default(), held: Cell::default(), done: Cell::default(), off: Cell::default(),
        }
    }

    fn action(&self) -> Action { if self.restart { Action::Restart } else { Action::ShutDown } }

    /// The plan as the fields say it; None: its time has passed, or a number is missing.
    fn plan(&self) -> Option<Plan> {
        let (now, of_day) = ((self.now)(), Secs::from(self.hour.get()) * HOUR + Secs::from(self.minute.get()) * 60);
        if !self.restart { return Some(Plan { action: self.action(), at: self.day.get() + of_day, every: 0 }).filter(|p| p.at > now); }
        let every = u32::try_from(self.every.get()).ok().filter(|n| (1..=MOST_HOURS).contains(n))?;
        // nothing changed: the next time stays, also when it is days away
        if let Some(p) = self.old.filter(|p| p.every == every && p.at.rem_euclid(DAY) == of_day && p.at > now) { return Some(p); }
        Some(Plan { action: self.action(), at: plan::next_time(now, self.hour.get(), self.minute.get()), every })
    }

    fn p(&self, n: i32) -> i32 { (n as f32 * self.s).round() as i32 }

    fn r(&self, l: i32, t: i32, r: i32, b: i32) -> RECT { RECT { left: self.p(l), top: self.p(t), right: self.p(r), bottom: self.p(b) } }

    /// The top of the row with the time, and of what stands under it.
    fn time_top(&self) -> i32 { if self.restart { 150 } else { 342 } }

    fn rect(&self, part: Part) -> RECT {
        let (t, low) = (self.time_top(), size(self.restart, self.old.is_some()).1);
        let row = |f| if f == Field::Every { 108 } else { t };
        match part {
            Part::Before => self.r(250, 106, 278, 134),
            Part::After => self.r(280, 106, 308, 134),
            Part::Day(d) => {
                let (y, m) = self.month.get();
                let i = (plan::weekday(plan::at(y, m, 1, 0, 0)) - self.first).rem_euclid(7) + d - 1;
                self.r(25 + i % 7 * 40, 158 + i / 7 * 30, 65 + i % 7 * 40, 188 + i / 7 * 30)
            }
            Part::Box(Field::Hour) => self.r(184, t, 228, t + 32),
            Part::Box(Field::Minute) => self.r(240, t, 284, t + 32),
            Part::Box(_) => self.r(212, 108, 284, 140),
            Part::Up(f) => self.r(288, row(f), 308, row(f) + 16),
            Part::Down(f) => self.r(288, row(f) + 16, 308, row(f) + 32),
            Part::Off => self.r(22, low - 92, WIDE - 22, low - 60),
            Part::Cancel => self.r(22, low - 50, 160, low - 18),
            Part::Ok => self.r(170, low - 50, WIDE - 22, low - 18),
        }
    }

    /// A day before today cannot be chosen.
    fn open(&self, d: i32) -> bool { let (y, m) = self.month.get(); plan::at(y, m, d, 0, 0) / DAY >= (self.now)() / DAY }

    /// The part at a place, when it does something.
    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        let timed = if matches!(self.field.get(), Field::Hour | Field::Minute) { self.field.get() } else { Field::Hour };
        let mut all = vec![Part::Box(Field::Hour), Part::Box(Field::Minute), Part::Up(timed), Part::Down(timed), Part::Cancel, Part::Ok];
        if self.restart { all.extend([Part::Box(Field::Every), Part::Up(Field::Every), Part::Down(Field::Every)]); } else {
            let (y, m) = self.month.get();
            all.extend((1..=plan::month_days(y, m)).filter(|&d| self.open(d)).map(Part::Day));
            all.push(Part::After);
            if self.open(0) { all.push(Part::Before); }
        }
        if self.old.is_some() { all.push(Part::Off); }
        all.into_iter().find(|&p| has(&self.rect(p), x, y))
    }

    fn turn(&self, by: i32) {
        let (y, m) = self.month.get();
        let n = y * 12 + m - 1 + by;
        self.month.set((n.div_euclid(12), n.rem_euclid(12) + 1));
    }

    fn pick(&self, day: Secs) {
        let day = day.max((self.now)().div_euclid(DAY) * DAY);
        let (y, m, _) = plan::date(day);
        if y > 9998 { return; }
        self.day.set(day);
        self.month.set((y, m));
    }

    fn go(&self, to: Field) { self.field.set(to); self.fresh.set(true); }

    fn fields(&self) -> &'static [Field] { if self.restart { &[Field::Every, Field::Hour, Field::Minute] } else { &[Field::Day, Field::Hour, Field::Minute] } }

    fn step(&self, f: Field, by: i32) {
        match f {
            Field::Day => self.pick(self.day.get() + Secs::from(by) * DAY),
            Field::Every => self.every.set((self.every.get() + by).clamp(1, MOST_HOURS as i32)),
            Field::Hour => self.hour.set((self.hour.get() + by).rem_euclid(24)),
            Field::Minute => self.minute.set((self.minute.get() + by).rem_euclid(60)),
        }
        self.fresh.set(true);
    }

    fn digit(&self, d: i32) {
        let (cell, most) = match self.field.get() { Field::Day => return, Field::Every => (&self.every, MOST_HOURS as i32), Field::Hour => (&self.hour, 23), Field::Minute => (&self.minute, 59) };
        let n = if self.fresh.replace(false) { d } else { cell.get() * 10 + d };
        cell.set(if n > most { d } else { n });
        // a full hour goes on to the minutes, as on any clock
        if self.field.get() == Field::Hour && (n > most || n * 10 > most) { self.go(Field::Minute); }
    }

    fn finish(&self, part: Part) {
        match part {
            Part::Ok => if self.plan().is_some() { self.done.set(Some(true)); },
            Part::Off => { self.off.set(true); self.done.set(Some(true)); }
            _ => self.done.set(Some(false)),
        }
    }

    fn redraw(&self, h: HWND) { unsafe { InvalidateRect(h, null(), 0) }; }
}

impl Panel for Planner {
    fn draw(&self, dc: HDC, w: i32, h: i32) { unsafe { self.paint(dc, w, h) }; }

    fn mouse(&self, h: HWND, what: Mouse, x: i32, y: i32) {
        match what {
            Mouse::Down | Mouse::Twice => {
                let Some(on) = self.hit(x, y) else { return };
                self.held.set(Some(on));
                match on {
                    Part::Day(d) => { let (y, m) = self.month.get(); self.pick(plan::at(y, m, d, 0, 0)); self.go(Field::Day); }
                    Part::Before => self.turn(-1),
                    Part::After => self.turn(1),
                    Part::Box(f) => self.go(f),
                    Part::Up(f) => { self.go(f); self.step(f, 1); }
                    Part::Down(f) => { self.go(f); self.step(f, -1); }
                    Part::Off | Part::Cancel | Part::Ok => {}
                }
            }
            Mouse::Move => { let on = self.hit(x, y); if self.hot.replace(on) == on { return; } }
            Mouse::Up => if let Some(p @ (Part::Off | Part::Cancel | Part::Ok)) = self.held.take() && self.hit(x, y) == Some(p) { self.finish(p); },
            Mouse::Leave => self.hot.set(None),
            Mouse::Wheel(d) => match self.hot.get() {
                Some(Part::Box(f) | Part::Up(f) | Part::Down(f)) => self.step(f, d.signum()),
                Some(Part::Day(_) | Part::Before | Part::After) if d < 0 || self.open(0) => self.turn(-d.signum()),
                _ => return,
            },
        }
        self.redraw(h);
    }

    fn key(&self, h: HWND, vk: u16, _: bool) -> bool {
        let (f, all) = (self.field.get(), self.fields());
        let i = all.iter().position(|&x| x == f).unwrap_or(0);
        let day = f == Field::Day;
        match vk {
            VK_RETURN => self.finish(Part::Ok),
            VK_ESCAPE => self.finish(Part::Cancel),
            VK_TAB => self.go(all[(i + if unsafe { GetKeyState(i32::from(VK_SHIFT)) } < 0 { all.len() - 1 } else { 1 }) % all.len()]),
            VK_UP => self.step(f, if day { -7 } else { 1 }),
            VK_DOWN => self.step(f, if day { 7 } else { -1 }),
            VK_LEFT if day => self.step(f, -1),
            VK_RIGHT if day => self.step(f, 1),
            VK_LEFT => self.go(all[i.saturating_sub(1)]),
            VK_RIGHT => self.go(all[(i + 1).min(all.len() - 1)]),
            VK_BACK if f == Field::Every => { self.every.set(self.every.get() / 10); self.fresh.set(false); }
            _ => return false,
        }
        self.redraw(h);
        true
    }

    fn typed(&self, h: HWND, c: char) {
        if let Some(d) = c.to_digit(10) { self.digit(d as i32); } else if c == ':' { self.go(Field::Minute); } else { return; }
        self.redraw(h);
    }

    fn grip(&self, x: i32, y: i32) -> bool { self.hit(x, y).is_none() }

    fn done(&self) -> Option<bool> { self.done.get() }
}

/// Asks when to shut down, or how often to restart, beginning with the plan there is. None: nothing is to change.
pub fn ask(owner: HWND, action: Action, old: Option<Plan>) -> Option<Answer> {
    let restart = action == Action::Restart;
    let (taken, p) = frame::modal(owner, texts::title(restart), size(restart, old.is_some()), |s| Planner::new(action, old, plan::now, s))?;
    if !taken { return None; }
    if p.off.get() { Some(Answer::Off) } else { p.plan().map(Answer::Set) }
}

pub fn preview(action: Action, old: Option<Plan>, s: f32) -> (Vec<u32>, i32, i32) {
    frame::preview(size(action == Action::Restart, old.is_some()), s, |s| Planner::new(action, old, plan::now, s))
}
