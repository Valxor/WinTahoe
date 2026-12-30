//! The processor's own sensor, for PCs where Windows tells nothing: AMD ones, and Intel desktops. It takes a kernel driver.
//! PawnIO is a signed one that runs only signed modules; this program uses it when it is there and never installs it.
use super::sane;
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE, WAIT_ABANDONED, WAIT_OBJECT_0},
    Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING},
    System::{IO::DeviceIoControl, Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject}},
};

const LOAD: u32 = 41394 << 16 | 0x821 << 2;
const EXECUTE: u32 = 41394 << 16 | 0x841 << 2;

/// Where people get the driver.
pub(crate) const SITE: &str = "https://pawnio.eu";

pub(super) struct Chip {
    device: isize,
    amd: bool,
    offset: f32, // some first Ryzen processors tell more than they have
    limit: f32,  // Intel tells how far below its limit it is
}

/// The maker and the name of the processor.
fn brand() -> (String, String) {
    #[cfg(target_arch = "x86_64")]
    {
        use std::arch::x86_64::__cpuid;
        let text = |v: &[u32]| String::from_utf8_lossy(&v.iter().flat_map(|r| r.to_le_bytes()).collect::<Vec<_>>()).trim_matches(['\0', ' ']).to_string();
        let m = __cpuid(0);
        let name = if __cpuid(0x8000_0000).eax >= 0x8000_0004 { (0x8000_0002..=0x8000_0004).flat_map(|k| { let c = __cpuid(k); [c.eax, c.ebx, c.ecx, c.edx] }).collect() } else { Vec::new() };
        (text(&[m.ebx, m.edx, m.ecx]), text(&name))
    }
    #[cfg(not(target_arch = "x86_64"))]
    (String::new(), String::new())
}

/// As Linux' k10temp: what to take off for a processor of this name.
fn offset(name: &str) -> f32 {
    if ["1600X", "1700X", "1800X"].iter().any(|n| name.contains(n)) { 20.0 } else if name.contains("2700X") { 10.0 } else if name.contains("Threadripper 19") || name.contains("Threadripper 29") { 27.0 } else { 0.0 }
}

/// AMD's THM_TCON_CUR_TMP: eighths of a degree in the top bits, from -49 when one of the range flags is set.
fn amd(register: u32) -> f32 {
    let low = register & 1 << 19 != 0 || register & 3 << 16 == 3 << 16;
    (register >> 21) as f32 * 0.125 - if low { 49.0 } else { 0.0 }
}

/// Intel's IA32_PACKAGE_THERM_STATUS: degrees below the limit, valid with the top bit.
fn intel(status: u64, limit: f32) -> Option<f32> {
    (status & 1 << 31 != 0).then_some(limit - (status >> 16 & 0x7F) as f32)
}

impl Chip {
    /// None: no driver, no rights, or a processor its modules do not know.
    pub fn open() -> Option<Self> {
        let (maker, name) = brand();
        let (blob, is_amd): (&[u8], bool) = match maker.as_str() {
            "GenuineIntel" => (include_bytes!("../../../assets/pawnio/IntelMSR.bin"), false),
            "AuthenticAMD" => (include_bytes!("../../../assets/pawnio/AMDFamily17.bin"), true),
            _ => return None,
        };
        let path: Vec<u16> = "\\\\?\\GLOBALROOT\\Device\\PawnIO\0".encode_utf16().collect();
        let h = unsafe { CreateFileW(path.as_ptr(), GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut()) };
        if h == INVALID_HANDLE_VALUE { return None; }
        let mut c = Chip { device: h as isize, amd: is_amd, offset: offset(&name), limit: 100.0 };
        let mut n = 0;
        if unsafe { DeviceIoControl(h, LOAD, blob.as_ptr().cast(), blob.len() as u32, null_mut(), 0, &mut n, null_mut()) } == 0 { return None; }
        if !is_amd {
            let target = (c.call(b"ioctl_read_msr", 0x1A2)? >> 16 & 0xFF) as f32; // MSR_TEMPERATURE_TARGET
            if target > 50.0 { c.limit = target; }
        }
        c.heat()?;
        Some(c)
    }

    /// Runs a function of the module: its name in 32 bytes, then its number; one number comes back.
    fn call(&self, function: &[u8], arg: u64) -> Option<u64> {
        let mut i = [0u8; 40];
        i[..function.len()].copy_from_slice(function);
        i[32..].copy_from_slice(&arg.to_le_bytes());
        let (mut o, mut n) = (0u64, 0u32);
        let ok = unsafe { DeviceIoControl(self.device as HANDLE, EXECUTE, i.as_ptr().cast(), 40, (&raw mut o).cast(), 8, &mut n, null_mut()) };
        (ok != 0 && n == 8).then_some(o)
    }

    pub fn heat(&self) -> Option<f32> {
        if !self.amd { return intel(self.call(b"ioctl_read_msr", 0x1B1)?, self.limit).and_then(sane); }
        unsafe {
            // the register is read in two steps: every monitoring program takes this mutex around them
            let name: Vec<u16> = "Global\\Access_PCI\0".encode_utf16().collect();
            let m = CreateMutexW(null(), 0, name.as_ptr());
            if m.is_null() { return None; }
            let mine = matches!(WaitForSingleObject(m, 200), WAIT_OBJECT_0 | WAIT_ABANDONED);
            let r = if mine { self.call(b"ioctl_read_smn", 0x59800) } else { None };
            if mine { ReleaseMutex(m); }
            CloseHandle(m);
            sane(amd(r? as u32) - self.offset)
        }
    }
}

impl Drop for Chip {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.device as HANDLE) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_become_degrees() {
        assert_eq!(amd(400 << 21), 50.0);
        assert_eq!((amd(800 << 21 | 1 << 19), amd(800 << 21 | 3 << 16)), (51.0, 51.0), "the range that begins at -49");
        assert_eq!((intel(1 << 31 | 45 << 16, 100.0), intel(45 << 16, 100.0)), (Some(55.0), None));
        assert_eq!((offset("AMD Ryzen 7 2700X Eight-Core"), offset("AMD Ryzen 7 5800X")), (10.0, 0.0));
    }

    #[test]
    fn this_processor_has_a_maker_and_a_name() {
        let (m, n) = brand();
        assert!(!cfg!(target_arch = "x86_64") || m.len() == 12 && !n.is_empty(), "{m} {n}");
    }

    #[test]
    fn without_the_driver_there_is_nothing() {
        if !winrust_common::launch::elevated() { assert!(Chip::open().is_none()); }
    }
}
