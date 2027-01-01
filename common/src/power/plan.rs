//! A shut down at a chosen time, or a restart every so many hours: when it is due, and as a line of a file. Times are those of
//! the clock on the wall, so "every 24 hours from 02:00" stays at 02:00 when daylight saving begins or ends. No Windows call
//! but the two that read the clock and write a date.
use super::Action;
use windows_sys::Win32::{Foundation::SYSTEMTIME, Globalization::{GetDateFormatW, GetTimeFormatW}, System::SystemInformation::GetLocalTime};

/// Seconds of the local clock, counted from 1970.
pub type Secs = i64;

pub const HOUR: Secs = 3600;
pub const DAY: Secs = 24 * HOUR;
/// The most hours between two restarts: thirty days.
pub const MOST_HOURS: u32 = 720;
/// How long before its time it is announced.
pub const NOTICE: Secs = 60;
/// How late it still happens: the PC slept, or was off, over the time.
const LATE: Secs = 5 * 60;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Plan {
    /// Shut down or restart.
    pub action: Action,
    /// The next time.
    pub at: Secs,
    /// Hours from one time to the next; 0: once.
    pub every: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Due {
    /// Not yet.
    Wait,
    /// Time to announce it; it happens at this moment.
    Soon(Secs),
    /// Its time passed while nobody was there to do it.
    Missed,
}

impl Plan {
    pub fn due(&self, now: Secs) -> Due {
        match self.at - now {
            left if left > NOTICE => Due::Wait,
            left if left < -LATE => Due::Missed,
            left => Due::Soon(if left >= NOTICE / 4 { self.at } else { now + NOTICE }), // never without a fair warning
        }
    }

    /// What is left of it after this time: nothing of a single one, its next time of one that repeats.
    pub fn after(self, now: Secs) -> Option<Plan> {
        let step = Secs::from(self.every) * HOUR;
        (step > 0).then(|| Plan { at: self.at + ((now - self.at).div_euclid(step) + 1).max(1) * step, ..self })
    }

    pub fn line(&self) -> String {
        let (y, m, d) = date(self.at);
        let s = self.at.rem_euclid(DAY);
        format!("{} {y:04}-{m:02}-{d:02} {:02}:{:02} {}\n", if self.action == Action::Restart { "restart" } else { "shutdown" }, s / HOUR, s % HOUR / 60, self.every)
    }

    /// None: not such a line.
    pub fn read(line: &str) -> Option<Plan> {
        let v: Vec<&str> = line.split_whitespace().collect();
        let [action, day, time, every] = v[..] else { return None };
        let numbers = |s: &str, by: char| s.split(by).map(|n| n.parse::<i32>().ok()).collect::<Option<Vec<_>>>();
        let (day, time) = (numbers(day, '-')?, numbers(time, ':')?);
        let (&[y, m, d], &[h, min]) = (&day[..], &time[..]) else { return None };
        if !(1970..=9999).contains(&y) || !(1..=12).contains(&m) || !(1..=month_days(y, m)).contains(&d) || !(0..24).contains(&h) || !(0..60).contains(&min) { return None; }
        let action = match action { "shutdown" => Action::ShutDown, "restart" => Action::Restart, _ => return None };
        Some(Plan { action, at: at(y, m, d, h, min), every: every.parse().ok().filter(|&n| n <= MOST_HOURS)? })
    }
}

/// Days from 1970-01-01 to a date of the Gregorian calendar (Howard Hinnant's `days_from_civil`).
fn days(y: i32, m: i32, d: i32) -> i64 {
    let y = i64::from(if m < 3 { y - 1 } else { y });
    let (m, d) = (i64::from(m), i64::from(d));
    let era = y.div_euclid(400);
    let of_era = y.rem_euclid(400);
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + (153 * ((m + 9) % 12) + 2) / 5 + d - 1 - 719_468
}

pub fn at(y: i32, m: i32, d: i32, hour: i32, minute: i32) -> Secs { days(y, m, d) * DAY + Secs::from(hour) * HOUR + Secs::from(minute) * 60 }

/// The year, month and day of a moment.
pub fn date(t: Secs) -> (i32, i32, i32) {
    let z = t.div_euclid(DAY) + 719_468;
    let of_era = z.rem_euclid(146_097);
    let y = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let day = of_era - (365 * y + y / 4 - y / 100);
    let m = (5 * day + 2) / 153;
    let (d, m) = (day - (153 * m + 2) / 5 + 1, if m < 10 { m + 3 } else { m - 9 });
    ((z.div_euclid(146_097) * 400 + y + i64::from(m < 3)) as i32, m as i32, d as i32)
}

/// 0 = Monday.
pub fn weekday(t: Secs) -> i32 { (t.div_euclid(DAY) + 3).rem_euclid(7) as i32 }

pub fn month_days(y: i32, m: i32) -> i32 { let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) }; (days(ny, nm, 1) - days(y, m, 1)) as i32 }

/// The first time the clock shows `hour`:`minute` after `now`.
pub fn next_time(now: Secs, hour: i32, minute: i32) -> Secs {
    let today = now.div_euclid(DAY) * DAY + Secs::from(hour) * HOUR + Secs::from(minute) * 60;
    if today > now { today } else { today + DAY }
}

pub fn now() -> Secs {
    let mut t = SYSTEMTIME::default();
    unsafe { GetLocalTime(&mut t) };
    at(t.wYear.into(), t.wMonth.into(), t.wDay.into(), t.wHour.into(), t.wMinute.into()) + Secs::from(t.wSecond)
}

fn system(t: Secs) -> SYSTEMTIME {
    let ((y, m, d), s) = (date(t), t.rem_euclid(DAY));
    SYSTEMTIME { wYear: y as u16, wMonth: m as u16, wDay: d as u16, wDayOfWeek: ((weekday(t) + 1) % 7) as u16, wHour: (s / HOUR) as u16, wMinute: (s % HOUR / 60) as u16, ..Default::default() }
}

/// The date in the language of WinTahoe: `flags` as of GetDateFormat (1 the short one, 2 the long one, 8 month and year).
pub fn day_text(t: Secs, flags: u32) -> String {
    let mut b = [0u16; 96];
    let n = unsafe { GetDateFormatW(crate::date_locale(), flags, &system(t), std::ptr::null(), b.as_mut_ptr(), 96) };
    String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize])
}

/// "Saturday, January 2, 2027, 2:00 AM", the time as Windows is set to write it.
pub fn text(t: Secs) -> String { written(t, 2) }

/// "1/2/2027, 2:00 AM".
pub fn short(t: Secs) -> String { written(t, 1) }

fn written(t: Secs, flags: u32) -> String {
    let mut b = [0u16; 40];
    let n = unsafe { GetTimeFormatW(0x0400, 2, &system(t), std::ptr::null(), b.as_mut_ptr(), 40) }; // without seconds
    format!("{}, {}", day_text(t, flags), String::from_utf16_lossy(&b[..(n.max(1) - 1) as usize]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_go_there_and_back() {
        assert_eq!((at(1970, 1, 1, 0, 0), at(2000, 3, 1, 0, 0) / DAY), (0, 11_017));
        for t in (-200..40_000).map(|d| d * DAY * 7 / 5) {
            let (y, m, d) = date(t);
            assert_eq!(at(y, m, d, 0, 0), t.div_euclid(DAY) * DAY);
            assert!((1..=month_days(y, m)).contains(&d));
        }
        assert_eq!((month_days(2028, 2), month_days(2027, 2), month_days(2100, 2), month_days(2027, 12)), (29, 28, 28, 31));
        assert_eq!((weekday(at(2027, 1, 1, 23, 59)), weekday(at(2027, 1, 4, 0, 0))), (4, 0)); // a Friday, a Monday
    }

    #[test]
    fn a_line_is_read_as_it_was_written_and_junk_is_not() {
        for p in [Plan { action: Action::ShutDown, at: at(2027, 1, 2, 23, 5), every: 0 }, Plan { action: Action::Restart, at: at(2028, 2, 29, 2, 0), every: 24 }] { assert_eq!(Plan::read(&p.line()), Some(p)); }
        assert_eq!(Plan { action: Action::Restart, at: at(2027, 1, 2, 2, 0), every: 24 }.line(), "restart 2027-01-02 02:00 24\n");
        for junk in ["", "shutdown", "sleep 2027-01-02 02:00 0", "shutdown 2027-02-29 02:00 0", "shutdown 2027-01-02 24:00 0", "shutdown 2027-01-02 02:00 -1", "restart 2027-01-02 02:00 721", "restart 2027-01-02 02:00"] { assert_eq!(Plan::read(junk), None, "{junk}"); }
    }

    #[test]
    fn it_is_announced_a_minute_before_and_never_done_hours_late() {
        let p = Plan { action: Action::ShutDown, at: at(2027, 1, 2, 2, 0), every: 0 };
        assert_eq!(p.due(p.at - 61), Due::Wait);
        assert_eq!(p.due(p.at - 60), Due::Soon(p.at));
        assert_eq!(p.due(p.at - 3), Due::Soon(p.at + 57)); // set for the very next minute, or the bar has just started
        assert_eq!(p.due(p.at + 300), Due::Soon(p.at + 360)); // woken a little later
        assert_eq!(p.due(p.at + 301), Due::Missed); // switched on in the morning: it stays on
        assert_eq!(p.after(p.at), None);
    }

    #[test]
    fn a_repeating_one_goes_to_its_next_time_however_long_the_pc_was_off() {
        let p = Plan { action: Action::Restart, at: at(2027, 1, 2, 2, 0), every: 24 };
        assert_eq!(p.after(p.at - 40).unwrap().at, at(2027, 1, 3, 2, 0)); // called off before its time
        assert_eq!(p.after(p.at).unwrap().at, at(2027, 1, 3, 2, 0));
        assert_eq!(p.after(at(2027, 1, 9, 9, 0)).unwrap().at, at(2027, 1, 10, 2, 0));
        let six = Plan { every: 6, ..p };
        assert_eq!(six.after(at(2027, 1, 2, 13, 59)).unwrap().at, at(2027, 1, 2, 14, 0));
        assert_eq!(six.after(at(2027, 1, 2, 14, 0)).unwrap().at, at(2027, 1, 2, 20, 0));
    }

    #[test]
    fn the_first_time_is_today_or_tomorrow() {
        let now = at(2026, 12, 31, 15, 0);
        assert_eq!((next_time(now, 2, 0), next_time(now, 15, 0), next_time(now, 15, 1)), (at(2027, 1, 1, 2, 0), at(2027, 1, 1, 15, 0), now + 60));
    }

    #[test]
    fn windows_writes_the_date() {
        let s = text(at(2027, 1, 2, 2, 0));
        assert!(s.contains("2027") && s.contains(", "), "{s}");
    }
}
