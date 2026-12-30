//! The memory, the network, the battery, the drives and the names of the hardware.
use super::{Battery, Machine, Sample, Volume};
use super::counters::Luid;
use std::ptr::null_mut;
use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1};
use windows_sys::Win32::{
    NetworkManagement::{IpHelper::*, Ndis::IfOperStatusUp},
    Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives},
    System::{
        Power::{CallNtPowerInformation, GetSystemPowerStatus, SYSTEM_BATTERY_STATE, SYSTEM_POWER_STATUS, SystemBatteryState},
        ProcessStatus::{GetPerformanceInfo, PERFORMANCE_INFORMATION},
        SystemInformation::*,
    },
};

pub(super) fn machine() -> Machine {
    const KEY: &str = r"HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0";
    let name = winrust_common::reg::get_text(KEY, "ProcessorNameString").unwrap_or_default();
    let mut m = Machine {
        cpu: name.replace("(R)", "").replace("(TM)", "").split('@').next().unwrap_or("").trim_end_matches(" CPU ").trim().to_string(),
        base_mhz: winrust_common::reg::get_dword(KEY, "~MHz").unwrap_or(0),
        logical: std::thread::available_parallelism().map_or(1, |n| n.get() as u32),
        physical: 0,
        ..Machine::default()
    };
    let ram = winrust_common::smbios::memory_hw();
    m.ram = modules(&ram);
    m.ram_mhz = u32::from(ram.speed());
    m.ram_best = ram.dimms.iter().map(|d| u32::from(d.speed)).filter(|&s| s > 0).min().unwrap_or(0);
    unsafe {
        let mut len = 0;
        GetLogicalProcessorInformation(null_mut(), &mut len);
        let one = size_of::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION>();
        let mut v: Vec<SYSTEM_LOGICAL_PROCESSOR_INFORMATION> = vec![std::mem::zeroed(); len as usize / one + 1];
        len = (v.len() * one) as u32;
        if GetLogicalProcessorInformation(v.as_mut_ptr(), &mut len) != 0 {
            m.physical = v[..len as usize / one].iter().filter(|i| i.Relationship == RelationProcessorCore).count() as u32;
        }
    }
    m
}

/// "DDR4, 2 × 8 GB", or "DDR4, 16 + 8 GB".
fn modules(m: &winrust_common::smbios::MemHw) -> String {
    use crate::format::bytes;
    let v: Vec<String> = m.dimms.iter().map(|d| bytes(d.size_mb << 20).replace(",0 ", " ").replace(".0 ", " ")).collect();
    let Some(first) = v.first() else { return String::new() };
    let sizes = if v.len() == 1 { first.clone() } else if v.iter().all(|x| x == first) { format!("{} × {first}", v.len()) } else { v.join(" + ") };
    if m.kind().is_empty() { sizes } else { format!("{}, {sizes}", m.kind()) }
}

pub(super) fn memory(s: &mut Sample) {
    unsafe {
        let mut p: PERFORMANCE_INFORMATION = std::mem::zeroed();
        p.cb = size_of::<PERFORMANCE_INFORMATION>() as u32;
        if GetPerformanceInfo(&mut p, p.cb) == 0 {
            return;
        }
        let b = |pages: usize| pages as u64 * p.PageSize as u64;
        s.mem_total = b(p.PhysicalTotal);
        s.mem_used = b(p.PhysicalTotal.saturating_sub(p.PhysicalAvailable));
        s.commit = (b(p.CommitTotal), b(p.CommitLimit));
        (s.threads, s.handles) = (p.ThreadCount, p.HandleCount);
        s.uptime = GetTickCount64() / 1000;
    }
}

pub(super) fn drives() -> Vec<Volume> {
    let mask = unsafe { GetLogicalDrives() };
    (0..26u32).filter(|i| mask >> i & 1 != 0).filter_map(|i| {
        let letter = (b'A' + i as u8) as char;
        let root: Vec<u16> = format!("{letter}:\\").encode_utf16().chain([0]).collect();
        let (mut free, mut total) = (0u64, 0u64);
        // 3: a fixed drive; a USB stick or a network drive may take long to answer
        let ok = unsafe { GetDriveTypeW(root.as_ptr()) == 3 && GetDiskFreeSpaceExW(root.as_ptr(), null_mut(), &mut total, &mut free) != 0 };
        ok.then_some(Volume { letter, free, total })
    }).collect()
}

pub(super) fn battery() -> Option<Battery> {
    unsafe {
        let mut p: SYSTEM_POWER_STATUS = std::mem::zeroed();
        if GetSystemPowerStatus(&mut p) == 0 || p.BatteryFlag & 128 != 0 || p.BatteryLifePercent > 100 {
            return None;
        }
        let mut b: SYSTEM_BATTERY_STATE = std::mem::zeroed();
        let known = CallNtPowerInformation(SystemBatteryState, std::ptr::null(), 0, (&raw mut b).cast(), size_of::<SYSTEM_BATTERY_STATE>() as u32) == 0 && b.MaxCapacity > 0;
        let rate = b.Rate as i32; // mW, negative while it is drained; the lowest number: not known
        Some(Battery {
            percent: p.BatteryLifePercent,
            plugged: p.ACLineStatus == 1,
            charging: p.BatteryFlag & 8 != 0,
            seconds: (p.BatteryLifeTime != u32::MAX).then_some(p.BatteryLifeTime),
            watts: if known && rate != i32::MIN { -rate as f32 / 1000.0 } else { 0.0 },
            health: known.then_some((b.MaxCapacity as f32 / 1000.0, b.RemainingCapacity as f32 / 1000.0)),
        })
    }
}

/// Bytes in and out over the real network cards since Windows started, and the name of the busiest one.
pub(super) fn network() -> (u64, u64, String) {
    let mut out = (0, 0, String::new());
    unsafe {
        let mut t: *mut MIB_IF_TABLE2 = null_mut();
        if GetIfTable2(&mut t) != 0 || t.is_null() {
            return out;
        }
        let rows = std::slice::from_raw_parts((*t).Table.as_ptr(), (*t).NumEntries as usize);
        let mut most = 0;
        for r in rows {
            // bit 0: hardware, bit 1: a filter on top of a card, which counts the same bytes again
            let flags = r.InterfaceAndOperStatusFlags._bitfield;
            if flags & 3 != 1 || r.OperStatus != IfOperStatusUp { continue; }
            out.0 += r.InOctets;
            out.1 += r.OutOctets;
            if r.InOctets + r.OutOctets >= most {
                most = r.InOctets + r.OutOctets;
                let n = r.Alias.iter().position(|&c| c == 0).unwrap_or(r.Alias.len());
                out.2 = String::from_utf16_lossy(&r.Alias[..n]);
            }
        }
        FreeMibTable(t.cast());
    }
    out
}

/// This PC's address on the way out. Choosing the way sends nothing.
pub(super) fn address() -> String {
    let find = || {
        let s = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
        s.connect("192.0.2.1:9").ok()?;
        Some(s.local_addr().ok()?.ip().to_string())
    };
    find().unwrap_or_default()
}

/// The graphics cards: how the counters call them, their name, their own memory.
pub(super) fn cards() -> Vec<(Luid, String, u64)> {
    let mut v = Vec::new();
    unsafe {
        let Ok(f) = CreateDXGIFactory1::<IDXGIFactory1>() else { return v };
        while let Ok(a) = f.EnumAdapters1(v.len() as u32) {
            let Ok(d) = a.GetDesc1() else { break };
            if d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 { break; } // the last one: "Microsoft Basic Render Driver"
            let n = d.Description.iter().position(|&c| c == 0).unwrap_or(d.Description.len());
            let name = String::from_utf16_lossy(&d.Description[..n]).replace("(R)", "").replace("(TM)", "");
            v.push(((d.AdapterLuid.LowPart, d.AdapterLuid.HighPart), name, d.DedicatedVideoMemory as u64));
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modules_are_told_as_people_count_them() {
        use winrust_common::smbios::{Dimm, MemHw};
        let of = |v: &[u64]| modules(&MemHw { dimms: v.iter().map(|&gb| Dimm { size_mb: gb << 10, kind: "DDR4", ..Dimm::default() }).collect(), slots: 2 });
        assert_eq!([of(&[8, 8]), of(&[16, 8]), of(&[16]), of(&[])], ["DDR4, 2 × 8 ГБ", "DDR4, 16 ГБ + 8 ГБ", "DDR4, 16 ГБ", ""]);
    }

    #[test]
    fn the_machine_and_its_memory_make_sense() {
        let m = machine();
        assert!(!m.cpu.is_empty() && !m.cpu.contains('@') && m.physical >= 1 && m.logical >= m.physical);
        let mut s = Sample::default();
        memory(&mut s);
        assert!(s.mem_total > 1 << 30 && s.mem_used > 0 && s.mem_used <= s.mem_total);
        assert!(s.commit.0 <= s.commit.1 && s.threads > 10);
        assert!(drives().iter().all(|d| d.free <= d.total && d.total > 0));
    }
}
