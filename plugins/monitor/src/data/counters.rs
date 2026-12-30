//! Windows' performance counters (PDH): the graphics cards, the disks and the clock of the processor.
use std::{collections::HashMap, ptr::null};
use windows_sys::Win32::System::Performance::*;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// One counter over all its instances.
struct Counter(PDH_HCOUNTER);

impl Counter {
    fn values(&self, buf: &mut Vec<u64>) -> Vec<(String, f64)> {
        const NOCAP100: u32 = 0x8000; // PDH_FMT_NOCAP100: a process may use more than one core
        const MORE: u32 = 0x8000_07D2; // PDH_MORE_DATA
        let (mut size, mut n) = ((buf.len() * 8) as u32, 0u32);
        for _ in 0..4 {
            let items = if buf.is_empty() { std::ptr::null_mut() } else { buf.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>() };
            match unsafe { PdhGetFormattedCounterArrayW(self.0, PDH_FMT_DOUBLE | NOCAP100, &mut size, &mut n, items) } {
                0 if !items.is_null() => {
                    let v = unsafe { std::slice::from_raw_parts(items, n as usize) };
                    return v.iter().filter(|i| i.FmtValue.CStatus <= 1).map(|i| unsafe {
                        let len = (0..).take_while(|&k| *i.szName.add(k) != 0).count();
                        (String::from_utf16_lossy(std::slice::from_raw_parts(i.szName, len)), i.FmtValue.Anonymous.doubleValue)
                    }).collect();
                }
                MORE => buf.resize(size as usize / 8 + 64, 0),
                _ => return Vec::new(),
            }
            size = (buf.len() * 8) as u32;
        }
        Vec::new()
    }

    fn sum(&self, buf: &mut Vec<u64>) -> f64 {
        self.values(buf).iter().map(|v| v.1).sum()
    }
}

/// Which card an instance belongs to: the two parts of the LUID in its name.
pub(super) type Luid = (u32, i32);

pub(super) fn luid(name: &str) -> Option<Luid> {
    let mut it = name.get(name.find("luid_0x")? + 7..)?.splitn(3, "_0x");
    let high = u32::from_str_radix(it.next()?, 16).ok()?;
    let low = u32::from_str_radix(it.next()?.split('_').next()?, 16).ok()?;
    Some((low, high as i32))
}

#[derive(Default)]
pub(super) struct Counts {
    pub by_pid: HashMap<u32, f32>,
    pub cards: HashMap<Luid, f32>,
    pub engines: Vec<(String, f32)>,
    pub dedicated: HashMap<Luid, u64>,
    pub shared: HashMap<Luid, u64>,
    pub disk: f32,
    pub read: f64,
    pub write: f64,
    /// Memory with nothing in it: the rest of what is available is a cache.
    pub empty: u64,
    /// The clock in percent of the base clock.
    pub speed: f32,
    /// The hottest thermal zone, in tenths of a kelvin.
    pub zone: f64,
}

/// A card has many engines with a load of their own, and an instance for each process and engine. As in Windows' Task
/// Manager the load of a card, a kind of work or a process is that of the busiest engine: engines are never added up.
fn fold(engines: &[(String, f64)], c: &mut Counts) {
    let mut sums: HashMap<&str, f64> = HashMap::new();
    for (name, v) in engines {
        *sums.entry(&name[name.find("luid_").unwrap_or(0)..]).or_default() += v;
        if let Some(pid) = name.strip_prefix("pid_").and_then(|r| r.split('_').next()).and_then(|p| p.parse().ok()) {
            let e = c.by_pid.entry(pid).or_insert(0.0f32);
            *e = e.max(v.min(100.0) as f32);
        }
    }
    let mut kinds: HashMap<&str, f32> = HashMap::new();
    for (engine, v) in sums {
        let v = v.min(100.0) as f32;
        if let Some(l) = luid(engine) {
            let e = c.cards.entry(l).or_insert(0.0);
            *e = e.max(v);
        }
        if let Some((_, kind)) = engine.rsplit_once("engtype_").filter(|k| !k.1.is_empty()) {
            let e = kinds.entry(kind).or_insert(0.0);
            *e = e.max(v);
        }
    }
    c.engines = kinds.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    c.engines.sort_by(|a, b| a.0.cmp(&b.0));
}

pub(super) struct Counters {
    query: PDH_HQUERY,
    list: Vec<Counter>,
    buf: Vec<u64>,
}

impl Counters {
    pub fn new() -> Self {
        let mut query = std::ptr::null_mut();
        unsafe { PdhOpenQueryW(null(), 0, &mut query) };
        let list = [
            r"\GPU Engine(*)\Utilization Percentage",
            r"\GPU Adapter Memory(*)\Dedicated Usage",
            r"\GPU Adapter Memory(*)\Shared Usage",
            r"\PhysicalDisk(_Total)\% Idle Time",
            r"\PhysicalDisk(_Total)\Disk Read Bytes/sec",
            r"\PhysicalDisk(_Total)\Disk Write Bytes/sec",
            r"\Processor Information(_Total)\% Processor Performance",
            r"\Memory\Free & Zero Page List Bytes",
            r"\Thermal Zone Information(*)\High Precision Temperature",
        ].map(|p| {
            let mut c = std::ptr::null_mut();
            unsafe { PdhAddEnglishCounterW(query, wide(p).as_ptr(), 0, &mut c) }; // a counter this PC lacks gives nothing
            Counter(c)
        });
        unsafe { PdhCollectQueryData(query) };
        Counters { query, list: list.into(), buf: vec![0; 4096] }
    }

    pub fn take(&mut self) -> Counts {
        let mut c = Counts::default();
        unsafe { PdhCollectQueryData(self.query) };
        let (l, b) = (&self.list, &mut self.buf);
        fold(&l[0].values(b), &mut c);
        for (counter, to) in [(&l[1], &mut c.dedicated), (&l[2], &mut c.shared)] {
            for (name, v) in counter.values(b) {
                if let Some(id) = luid(&name) { *to.entry(id).or_default() += v as u64; }
            }
        }
        if let Some((_, idle)) = l[3].values(b).first() { c.disk = (100.0 - idle).clamp(0.0, 100.0) as f32; }
        (c.read, c.write, c.speed, c.empty) = (l[4].sum(b), l[5].sum(b), l[6].sum(b) as f32, l[7].sum(b) as u64);
        c.zone = l[8].values(b).iter().map(|v| v.1).fold(0.0, f64::max);
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processes_add_up_within_one_engine_and_cards_stay_apart() {
        let i = |pid: u32, card: &str, n: u32, kind: &str, v: f64| (format!("pid_{pid}_luid_0x00000000_0x{card}_phys_0_eng_{n}_engtype_{kind}"), v);
        let mut c = Counts::default();
        fold(&[i(4, "0000E4F8", 0, "3D", 40.0), i(9, "0000E4F8", 0, "3D", 20.0), i(9, "0000E4F8", 6, "Copy", 30.0), i(4, "0001A2B3", 0, "3D", 45.0), ("junk".into(), 9.0)], &mut c);
        assert_eq!((c.cards[&(0xE4F8, 0)], c.cards[&(0x1A2B3, 0)]), (60.0, 45.0));
        assert_eq!((c.by_pid[&4], c.by_pid[&9]), (45.0, 30.0));
        assert_eq!(c.engines, [("3D".to_string(), 60.0), ("Copy".to_string(), 30.0)]);
    }

    #[test]
    fn a_card_is_named_by_both_halves() {
        assert_eq!(luid("luid_0x00000001_0x0000E4F8_phys_0"), Some((0xE4F8, 1)));
        assert_eq!((luid("nothing"), luid("luid_0xZZ_0x1")), (None, None));
    }
}
