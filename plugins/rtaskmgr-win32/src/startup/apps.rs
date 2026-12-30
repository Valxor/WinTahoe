//! Task Manager display names and toggles for packaged startup tasks.
use super::{APP, Item};
use winrust_common::startup::{apps::tasks, store};

pub(super) fn apps() -> Vec<(String, Item)> {
    tasks().into_iter().map(|t| {
        let item = Item { name: store::title(&t.full, &t.title, &t.package), command: t.command(), source: APP, enabled: t.enabled };
        (t.key, item)
    }).collect()
}

pub(super) fn set(it: &Item, on: bool) -> Result<(), u32> {
    const GONE: u32 = 2; // ERROR_FILE_NOT_FOUND: removed or updated since the list was read
    let (key, _) = apps().into_iter().find(|a| a.1.key() == it.key()).ok_or(GONE)?;
    store::set(&key, on)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "reads the Store apps of this PC and prints them with the time it took"]
    fn live_apps() {
        for _ in 0..3 {
            let t = std::time::Instant::now();
            let n = apps().len();
            println!("{n} startup tasks in {:?}", t.elapsed());
        }
        for (key, i) in apps() {
            println!("{} | {} | {} | {}", i.enabled, i.name, key, i.command);
        }
        let t = std::time::Instant::now();
        println!("whole list: {} in {:?}", super::super::list().len(), t.elapsed());
    }
}
