//! NVIDIA cards through the library of their driver (nvapi64.dll): some laptop cards tell their temperature only here.
use super::sane;
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};

type Query = unsafe extern "C" fn(u32) -> *const ();
type Init = unsafe extern "C" fn() -> i32;
type List = unsafe extern "C" fn(*mut usize, *mut u32) -> i32;
type Name = unsafe extern "C" fn(usize, *mut u8) -> i32;
type Thermal = unsafe extern "C" fn(usize, u32, *mut Settings) -> i32;

/// NV_GPU_THERMAL_SETTINGS, version 2.
#[repr(C)]
#[derive(Default)]
struct Settings {
    version: u32,
    count: u32,
    sensors: [Sensor; 3],
}

#[repr(C)]
#[derive(Default)]
struct Sensor {
    controller: i32,
    lowest: i32,
    highest: i32,
    now: i32,
    target: i32, // 1: the chip itself
}

pub(super) struct Nvidia {
    cards: Vec<(usize, String)>,
    thermal: Thermal,
}

impl Nvidia {
    pub fn open() -> Option<Self> {
        unsafe {
            let file: Vec<u16> = "nvapi64.dll\0".encode_utf16().collect();
            // System32 only: this may run as administrator, and a bare name is looked for in every folder of the PATH
            let lib = LoadLibraryExW(file.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32);
            if lib.is_null() { return None; }
            let query: Query = std::mem::transmute(GetProcAddress(lib, c"nvapi_QueryInterface".as_ptr().cast())?);
            let at = |id: u32| Some(query(id)).filter(|p| !p.is_null());
            let init: Init = std::mem::transmute(at(0x0150_E828)?);
            let list: List = std::mem::transmute(at(0xE5AC_921F)?);
            let name: Name = std::mem::transmute(at(0xCEEE_8E9F)?);
            let thermal: Thermal = std::mem::transmute(at(0xE364_0A56)?);
            if init() != 0 { return None; }
            let (mut ids, mut n) = ([0usize; 64], 0u32);
            if list(ids.as_mut_ptr(), &mut n) != 0 { return None; }
            let cards = ids.iter().take(n as usize).map(|&id| {
                let mut s = [0u8; 64];
                name(id, s.as_mut_ptr());
                (id, String::from_utf8_lossy(&s).trim_end_matches('\0').to_string())
            }).collect();
            Some(Nvidia { cards, thermal })
        }
    }

    /// Name and temperature of each card.
    pub fn take(&self) -> Vec<(String, Option<f32>)> {
        self.cards.iter().map(|(id, name)| {
            let mut s = Settings { version: size_of::<Settings>() as u32 | 2 << 16, ..Settings::default() };
            let ok = unsafe { (self.thermal)(*id, 15 /* every sensor */, &mut s) } == 0;
            let chip = s.sensors.iter().take(s.count as usize).find(|t| t.target == 1).filter(|_| ok);
            (name.clone(), chip.and_then(|t| sane(t.now as f32)))
        }).collect()
    }
}

/// The temperature of the card Windows calls `name`; of two cards with one name, each is given once.
pub(super) fn pick(all: &mut Vec<(String, Option<f32>)>, name: &str) -> Option<f32> {
    let at = all.iter().position(|(n, _)| !n.is_empty() && name.to_lowercase().contains(&n.to_lowercase()))?;
    all.remove(at).1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_are_found_by_name_and_twins_apart() {
        assert_eq!(size_of::<Settings>(), 68);
        let mut v = vec![("GeForce RTX 4090".to_string(), Some(60.0)), ("GeForce RTX 4090".to_string(), Some(70.0))];
        let mut next = |n: &str| pick(&mut v, n);
        assert_eq!([next("Intel UHD Graphics"), next("NVIDIA GeForce RTX 4090"), next("NVIDIA GeForce RTX 4090"), next("NVIDIA GeForce RTX 4090")], [None, Some(60.0), Some(70.0), None]);
    }
}
