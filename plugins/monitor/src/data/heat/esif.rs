//! Intel's thermal framework (DPTF / Dynamic Tuning), which most Intel laptops carry: its driver tells Windows (WMI, class
//! `EsifDeviceInformation`) the temperature and the power of the parts it looks after. Only an administrator may read it.
//!
//! The parts have numbers, not names. What tells them apart is their power: the processor draws the most, and what follows it
//! with the same temperature are its cores and its graphics. The memory is the only other part with a power of its own.
use super::sane;
use windows::{
    Win32::System::{Com::*, Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE}, Variant::VARIANT, Wmi::*},
    core::{BSTR, HSTRING},
};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Reading {
    heat: Option<f32>,
    watts: f32,
}

#[derive(Debug, Default, PartialEq)]
pub(super) struct Found {
    pub cpu: Option<f32>,
    pub watts: Option<f32>,
    pub ram: Option<f32>,
    pub board: Vec<f32>,
}

/// Intel writes "in 1/10 K", and many drivers give plain °C.
fn celsius(raw: u32) -> Option<f32> {
    sane(if raw > 1000 { raw as f32 / 10.0 - 273.15 } else { raw as f32 })
}

/// Learns which part is which from the power each has drawn so far.
#[derive(Default)]
struct Parts {
    drawn: Vec<f32>,
    memory: bool, // the framework looks after the memory on this PC
}

impl Parts {
    fn sort(&mut self, now: &[Reading]) -> Found {
        if self.drawn.len() != now.len() { self.drawn = vec![0.0; now.len()]; }
        for (d, n) in self.drawn.iter_mut().zip(now) { *d += n.watts; }
        let board = |but: &dyn Fn(usize) -> bool| now.iter().enumerate().filter(|(k, _)| !but(*k)).filter_map(|(_, r)| r.heat).collect();
        let most = (0..now.len()).filter(|&k| now[k].heat.is_some()).max_by(|&a, &b| self.drawn[a].total_cmp(&self.drawn[b]));
        let Some(cpu) = most.filter(|&k| self.drawn[k] > 0.0) else { return Found { board: board(&|_| false), ..Found::default() } };
        let near = |k: usize| matches!((now[k].heat, now[cpu].heat), (Some(a), Some(b)) if (a - b).abs() <= 1.0);
        let end = (cpu + 1..now.len()).find(|&k| !near(k)).unwrap_or(now.len());
        let ram = (0..now.len()).filter(|k| !(cpu..end).contains(k) && self.drawn[*k] > 0.0 && now[*k].heat.is_some()).max_by(|&a, &b| self.drawn[a].total_cmp(&self.drawn[b]));
        // two that draw about the same: not sure yet
        if ram.is_some_and(|r| self.drawn[r] * 1.5 > self.drawn[cpu]) { return Found::default(); }
        let ram = ram.filter(|_| self.memory);
        Found { cpu: now[cpu].heat, watts: Some(now[cpu].watts), ram: ram.and_then(|r| now[r].heat), board: board(&|k| (cpu..end).contains(&k) || Some(k) == ram) }
    }
}

pub(super) struct Esif {
    wmi: IWbemServices,
    parts: Parts,
}

/// The named numbers of every object of a WMI class.
fn rows<const N: usize>(wmi: &IWbemServices, class: &str, names: [&str; N]) -> Vec<[u32; N]> {
    let mut v = Vec::new();
    unsafe {
        let wql = format!("SELECT * FROM {class}");
        let Ok(list) = wmi.ExecQuery(&BSTR::from("WQL"), &BSTR::from(wql), WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY, None) else { return v };
        loop {
            let (mut one, mut n) = ([None], 0);
            if list.Next(5000, &mut one, &mut n).is_err() || n == 0 { return v; }
            let Some(o) = one[0].take() else { return v };
            v.push(names.map(|p| {
                let mut x = VARIANT::default();
                if o.Get(&HSTRING::from(p), 0, &mut x, None, None).is_err() { return 0; }
                u32::try_from(&x).unwrap_or(0)
            }));
        }
    }
}

fn connect(space: &str) -> Option<IWbemServices> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let l: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).ok()?;
        let s = l.ConnectServer(&BSTR::from(space), &BSTR::new(), &BSTR::new(), &BSTR::new(), 0, &BSTR::new(), None).ok()?;
        CoSetProxyBlanket(&s, RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE, None, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, None, EOAC_NONE).ok()?;
        Some(s)
    }
}

impl Esif {
    /// None: this PC has no such framework, or it tells nothing.
    pub fn new() -> Option<Self> {
        let memory = winrust_common::reg::has_subkeys(r"HKLM\SYSTEM\CurrentControlSet\Enum\ACPI\INT3402");
        let mut e = Esif { wmi: connect(r"root\WMI")?, parts: Parts { memory, ..Parts::default() } };
        e.take()?;
        Some(e)
    }

    pub fn take(&mut self) -> Option<Found> {
        let now: Vec<Reading> = rows(&self.wmi, "EsifDeviceInformation", ["Temperature", "Power"]).iter().map(|r| Reading { heat: celsius(r[0]), watts: r[1] as f32 / 10.0 }).collect();
        now.iter().any(|r| r.heat.is_some()).then(|| self.parts.sort(&now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(v: &[(u32, u32)]) -> Vec<Reading> {
        v.iter().map(|&(t, p)| Reading { heat: celsius(t), watts: p as f32 / 10.0 }).collect()
    }

    #[test]
    fn a_dell_laptop_tells_its_processor_from_its_memory() {
        let mut p = Parts { memory: true, ..Parts::default() };
        // as read on a Vostro 5481: at first the processor and the memory draw the same, a moment later it is clear
        assert_eq!(p.sort(&all(&[(48, 0), (43, 0), (41, 1), (0, 0), (50, 1), (50, 0), (50, 0)])), Found::default());
        let f = p.sort(&all(&[(49, 0), (43, 0), (41, 6), (0, 0), (51, 47), (51, 27), (51, 3)]));
        assert_eq!(f, Found { cpu: Some(51.0), watts: Some(4.7), ram: Some(41.0), board: vec![49.0, 43.0] });
    }

    #[test]
    fn without_a_memory_part_none_is_claimed() {
        let f = Parts::default().sort(&all(&[(41, 6), (60, 150)]));
        assert_eq!((f.cpu, f.ram, f.board), (Some(60.0), None, vec![41.0]));
        let f = Parts::default().sort(&all(&[(41, 0), (60, 0)]));
        assert_eq!((f.cpu, f.board.len()), (None, 2), "no power at all: nobody knows which one it is");
    }

    #[test]
    fn both_units_are_read() {
        assert_eq!((celsius(50), celsius(3232).map(f32::round), celsius(0)), (Some(50.0), Some(50.0), None));
    }

    #[test]
    fn wmi_answers() {
        let w = connect(r"root\cimv2").unwrap();
        let r = rows(&w, "Win32_ComputerSystem", ["NumberOfLogicalProcessors", "NoSuchThing"]);
        assert!(r.len() == 1 && r[0][0] > 0 && r[0][1] == 0);
    }
}
