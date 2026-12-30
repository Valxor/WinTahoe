//! Temperatures. Every PC tells them another way, so each part has several sources and the first that answers counts:
//!
//! | Part | Source, first to last |
//! |---|---|
//! | processor | Intel's thermal framework (`esif`, administrator), the PawnIO driver if it is installed (`pawnio`, administrator), a thermal zone that moves (`Zone`) |
//! | graphics | what the driver tells Windows (`card`: AMD, Intel, most NVIDIA), NVIDIA's own library (`nvidia`); a chip inside the processor has its temperature |
//! | disks | Windows' own query (NVMe), then SMART (SATA, hard disks) (`disk`) |
//! | memory | Intel's thermal framework |
//!
//! They are read by a thread of their own: a driver that hangs stops nothing else.
mod disk;
mod esif;
mod nvidia;
mod pawnio;

pub(crate) use pawnio::SITE;

use super::counters::Luid;
use std::{sync::{Arc, Mutex, atomic::{AtomicBool, Ordering::Relaxed}}, time::Duration};
use windows_sys::{Wdk::Graphics::Direct3D::*, Win32::{Foundation::LUID, System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS}}};

#[derive(Clone, Default, Debug, PartialEq)]
pub(crate) struct Disk {
    pub name: String,
    pub heat: Option<f32>, // °C
}

/// Everything in °C.
#[derive(Clone, Default, Debug, PartialEq)]
pub(crate) struct Heat {
    pub cpu: Option<f32>,
    pub watts: Option<f32>, // what the processor draws
    pub ram: Option<f32>,
    pub board: Vec<f32>,
    pub cards: Vec<Option<f32>>, // in the order of `system::cards`
    pub disks: Vec<Disk>,
    pub ready: bool, // everything was asked once
}

/// A page shows temperatures. Without that, a graphics card that sleeps on battery is not woken for its own.
pub(crate) static WATCHED: AtomicBool = AtomicBool::new(false);

/// Outside this no part of a PC runs: the driver answers without knowing.
fn sane(t: f32) -> Option<f32> {
    (t > 0.0 && t < 130.0).then_some(t)
}

/// What the driver of a graphics card tells Windows.
fn card(id: Luid) -> Option<f32> {
    unsafe {
        let mut open = D3DKMT_OPENADAPTERFROMLUID { AdapterLuid: LUID { LowPart: id.0, HighPart: id.1 }, hAdapter: 0 };
        if D3DKMTOpenAdapterFromLuid(&mut open) != 0 { return None; }
        let mut p: D3DKMT_ADAPTER_PERFDATA = std::mem::zeroed();
        let mut q = D3DKMT_QUERYADAPTERINFO { hAdapter: open.hAdapter, Type: KMTQAITYPE_ADAPTERPERFDATA, pPrivateDriverData: (&raw mut p).cast(), PrivateDriverDataSize: size_of::<D3DKMT_ADAPTER_PERFDATA>() as u32 };
        let ok = D3DKMTQueryAdapterInfo(&mut q) == 0;
        D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: open.hAdapter });
        if ok { sane(p.Temperature as f32 / 10.0) } else { None }
    }
}

/// The card is a part of the processor: Intel's own without memory of its own, or AMD's.
pub(crate) fn inside(name: &str, dedicated: u64) -> bool {
    let n = name.to_lowercase();
    dedicated < 1 << 30 && (n.contains("intel") && !n.contains("arc") || n.contains("radeon") && n.contains("graphics"))
}

fn on_battery() -> bool {
    let mut p: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    unsafe { GetSystemPowerStatus(&mut p) != 0 && p.ACLineStatus == 0 }
}

/// Reads them every two seconds for as long as somebody holds what it gives back.
pub(super) fn start(cards: Vec<(Luid, String, u64)>) -> Arc<Mutex<Heat>> {
    let out = Arc::new(Mutex::new(Heat { cards: vec![None; cards.len()], ..Heat::default() }));
    let to = Arc::downgrade(&out);
    std::thread::spawn(move || {
        let admin = winrust_common::launch::elevated();
        let mut intel = if admin { esif::Esif::new() } else { None };
        let chip = if admin && intel.is_none() { pawnio::Chip::open() } else { None };
        let green = if cards.iter().any(|c| c.1.to_lowercase().contains("nvidia")) { nvidia::Nvidia::open() } else { None };
        let mut h = Heat { cards: vec![None; cards.len()], ..Heat::default() };
        for turn in 0u64.. {
            if let Some(f) = intel.as_mut().and_then(esif::Esif::take) {
                (h.cpu, h.watts, h.ram, h.board) = (f.cpu, f.watts, f.ram, f.board);
            }
            if let Some(c) = &chip { h.cpu = c.heat(); }
            let rest = !WATCHED.load(Relaxed) && on_battery();
            if !rest {
                let mut own = green.as_ref().map(nvidia::Nvidia::take).unwrap_or_default();
                for ((id, name, dedicated), heat) in cards.iter().zip(&mut h.cards) {
                    *heat = card(*id).or_else(|| nvidia::pick(&mut own, name)).or(if inside(name, *dedicated) { h.cpu } else { None });
                }
            }
            if turn % 3 == 0 { h.disks = disk::all(); }
            h.ready = true;
            let Some(to) = to.upgrade() else { return };
            *to.lock().unwrap() = h.clone();
            drop(to);
            std::thread::sleep(Duration::from_secs(2));
        }
    });
    out
}

/// The thermal zone of the board. Many PCs answer with a number written in their firmware: until it has moved once it is
/// not taken for a measure.
#[derive(Default)]
pub(super) struct Zone {
    first: Option<f32>,
    moved: bool,
}

impl Zone {
    /// `kelvin`: tenths of a kelvin, 0 when the PC has no zone.
    pub fn take(&mut self, kelvin: f64) -> Option<f32> {
        let t = sane((kelvin / 10.0 - 273.15) as f32)?;
        self.moved |= (t - *self.first.get_or_insert(t)).abs() > 0.5;
        self.moved.then_some(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_zone_that_never_moves_is_no_measure() {
        let mut z = Zone::default();
        assert_eq!([0.0, 2982.0, 2982.0, 2982.0].map(|k| z.take(k)), [None; 4]);
        assert_eq!(z.take(3282.0).map(f32::round), Some(55.0));
        assert_eq!(z.take(2982.0).map(f32::round), Some(25.0), "now it is known to measure");
    }

    #[test]
    fn a_chip_inside_the_processor_is_told_from_a_card() {
        assert!(inside("Intel UHD Graphics 620", 128 << 20) && inside("AMD Radeon(TM) Graphics", 512 << 20));
        for (n, m) in [("NVIDIA GeForce MX130", 2 << 30), ("Intel Arc B580 Graphics", 12 << 30), ("AMD Radeon RX 7800 XT", 16 << 30)] { assert!(!inside(n, m), "{n}"); }
    }

    #[test]
    fn whatever_this_pc_tells_is_a_temperature() {
        let h = start(crate::data::system::cards());
        for _ in 0..100 {
            if h.lock().unwrap().ready { break; }
            std::thread::sleep(Duration::from_millis(50));
        }
        let h = h.lock().unwrap().clone();
        println!("{h:?}");
        assert!(h.ready && h.cards.iter().flatten().chain(h.disks.iter().flat_map(|d| &d.heat)).all(|t| (1.0..130.0).contains(t)));
    }
}
