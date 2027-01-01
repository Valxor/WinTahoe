use super::*;

/// Friday, January 1, 2027, 15:02.
fn clock() -> Secs { plan::at(2027, 1, 1, 15, 2) }

fn planner(action: Action, old: Option<Plan>) -> Planner { Planner::new(action, old, clock, 1.0) }

fn keys(p: &Planner, typed: &str) { typed.chars().for_each(|c| p.typed(std::ptr::null_mut(), c)); }

fn press(p: &Planner, vk: u16) { p.key(std::ptr::null_mut(), vk, false); }

#[test]
fn it_begins_with_something_sensible() {
    assert_eq!(planner(Action::ShutDown, None).plan(), Some(Plan { action: Action::ShutDown, at: plan::at(2027, 1, 1, 16, 5), every: 0 }));
    assert_eq!(planner(Action::Restart, None).plan(), Some(Plan { action: Action::Restart, at: plan::at(2027, 1, 2, 2, 0), every: 24 }));
}

#[test]
fn a_time_is_typed_as_on_a_clock() {
    let p = planner(Action::ShutDown, None);
    keys(&p, "2330");
    assert_eq!(p.plan().unwrap().at, plan::at(2027, 1, 1, 23, 30));
    p.go(Field::Hour);
    keys(&p, "905"); // no hour begins with a 9
    assert_eq!((p.hour.get(), p.minute.get()), (9, 5));
    assert_eq!(p.plan(), None); // gone for today
    press(&p, VK_RETURN);
    assert_eq!(p.done.get(), None);
    p.go(Field::Day);
    press(&p, VK_RIGHT);
    assert_eq!(p.plan().unwrap().at, plan::at(2027, 1, 2, 9, 5));
    press(&p, VK_RETURN);
    assert_eq!(p.done.get(), Some(true));
}

#[test]
fn days_gone_cannot_be_chosen() {
    let p = planner(Action::ShutDown, None);
    p.go(Field::Day);
    press(&p, VK_UP);
    assert_eq!(p.day.get(), plan::at(2027, 1, 1, 0, 0));
    assert!(p.open(1) && !p.open(0)); // nor the month before this one
    for _ in 0..5 { press(&p, VK_DOWN); }
    assert_eq!((plan::date(p.day.get()), p.month.get()), ((2027, 2, 5), (2027, 2)));
}

#[test]
fn every_day_of_every_month_has_a_place_of_its_own() {
    let p = planner(Action::ShutDown, None);
    for _ in 0..14 {
        let (y, m) = p.month.get();
        for d in 1..=plan::month_days(y, m) {
            let r = p.rect(Part::Day(d));
            assert_eq!(p.hit((r.left + r.right) / 2, (r.top + r.bottom) / 2), Some(Part::Day(d)));
            assert!(r.bottom <= p.rect(Part::Box(Field::Hour)).top);
        }
        p.turn(1);
    }
}

#[test]
fn the_hours_between_two_restarts_have_their_bounds() {
    let p = planner(Action::Restart, None);
    keys(&p, "6");
    assert_eq!(p.plan().unwrap().every, 6);
    press(&p, VK_BACK);
    assert_eq!(p.plan(), None);
    keys(&p, "720");
    assert_eq!(p.plan().unwrap().every, 720);
    press(&p, VK_UP);
    assert_eq!(p.every.get(), 720);
    keys(&p, "0");
    assert_eq!(p.plan(), None);
}

#[test]
fn a_plan_looked_at_and_left_alone_keeps_its_time() {
    let old = Plan { action: Action::Restart, at: plan::at(2027, 1, 20, 2, 0), every: 480 };
    let p = planner(Action::Restart, Some(old));
    assert_eq!(p.plan(), Some(old));
    p.step(Field::Hour, 1);
    assert_eq!(p.plan().unwrap().at, plan::at(2027, 1, 2, 3, 0));
}

#[test]
fn what_is_drawn_fits_in_the_window() {
    for (action, old) in [(Action::ShutDown, false), (Action::ShutDown, true), (Action::Restart, false), (Action::Restart, true)] {
        let old = old.then(|| Plan { action, at: clock() + HOUR, every: 24 });
        let p = planner(action, old);
        let last = p.time_top() + 40 + if p.restart { 18 } else { 0 } + 38;
        assert!(last <= p.rect(if old.is_some() { Part::Off } else { Part::Cancel }).top, "{action:?}");
        assert!(p.rect(Part::Off).bottom < p.rect(Part::Ok).top && p.rect(Part::Ok).bottom < size(p.restart, old.is_some()).1);
    }
}
