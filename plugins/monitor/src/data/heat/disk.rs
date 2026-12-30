//! The disks: their names and temperatures. They are opened for no access at all, which takes no rights.
use super::{Disk, sane};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::{CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, INVALID_HANDLE_VALUE},
    Storage::FileSystem::{BusTypeAta, BusTypeRAID, BusTypeSata, CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING},
    System::{IO::DeviceIoControl, Ioctl::*, Power::GetDevicePowerState},
};

unsafe fn ask(h: HANDLE, what: STORAGE_PROPERTY_ID, buf: &mut [u64]) -> usize {
    unsafe {
        let q = STORAGE_PROPERTY_QUERY { PropertyId: what, QueryType: PropertyStandardQuery, AdditionalParameters: [0] };
        let mut n = 0;
        let ok = DeviceIoControl(h, IOCTL_STORAGE_QUERY_PROPERTY, (&raw const q).cast(), size_of::<STORAGE_PROPERTY_QUERY>() as u32, buf.as_mut_ptr().cast(), (buf.len() * 8) as u32, &mut n, null_mut());
        if ok != 0 { n as usize } else { 0 }
    }
}

/// NVMe disks, and any other whose driver knows.
unsafe fn by_query(h: HANDLE) -> Option<f32> {
    unsafe {
        let mut buf = [0u64; 64];
        if ask(h, StorageDeviceTemperatureProperty, &mut buf) < size_of::<STORAGE_TEMPERATURE_DATA_DESCRIPTOR>() { return None; }
        let t = &*buf.as_ptr().cast::<STORAGE_TEMPERATURE_DATA_DESCRIPTOR>();
        if t.InfoCount > 0 { sane(f32::from(t.TemperatureInfo[0].Temperature)) } else { None }
    }
}

/// The temperature in a SMART table: attribute 194, or 190 where a maker put it there. Its raw value begins with °C, what
/// follows may be the lowest and the highest.
fn attribute(table: &[u8]) -> Option<f32> {
    let of = |id: u8| table.get(2..)?.chunks_exact(12).take(30).find(|a| a[0] == id).and_then(|a| sane(f32::from(a[5]))).filter(|&t| t < 100.0);
    of(194).or_else(|| of(190))
}

/// SATA disks, SSD or not.
unsafe fn by_smart(h: HANDLE) -> Option<f32> {
    unsafe {
        let mut buf = [0u8; 516]; // STORAGE_PREDICT_FAILURE: a number, then the table
        let mut n = 0;
        let ok = DeviceIoControl(h, IOCTL_STORAGE_PREDICT_FAILURE, null(), 0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut n, null_mut());
        if ok != 0 && n as usize == buf.len() { attribute(&buf[4..]) } else { None }
    }
}

/// The same table asked of the disk itself, for a driver that refuses the question above now and then (Intel RST). Reading
/// only, but Windows wants the disk opened for writing: administrators only.
unsafe fn by_ata(path: &[u16]) -> Option<f32> {
    unsafe {
        let h = CreateFileW(path.as_ptr(), GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut());
        if h == INVALID_HANDLE_VALUE { return None; }
        let mut ask = [0u8; 33]; // SENDCMDINPARAMS
        ask[..4].copy_from_slice(&512u32.to_le_bytes());
        ask[4..11].copy_from_slice(&[0xD0, 1, 1, 0x4F, 0xC2, 0xA0, 0xB0]); // SMART READ DATA
        let mut buf = [0u8; 16 + 512]; // SENDCMDOUTPARAMS: size and status, then the table
        let mut n = 0;
        let ok = DeviceIoControl(h, SMART_RCV_DRIVE_DATA, ask.as_ptr().cast(), ask.len() as u32, buf.as_mut_ptr().cast(), buf.len() as u32, &mut n, null_mut());
        CloseHandle(h);
        if ok != 0 && n as usize == buf.len() { attribute(&buf[16..]) } else { None }
    }
}

pub(super) fn all() -> Vec<Disk> {
    (0..16).filter_map(|i| unsafe {
        let path: Vec<u16> = format!(r"\\.\PhysicalDrive{i}").encode_utf16().chain([0]).collect();
        let h = CreateFileW(path.as_ptr(), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, null(), OPEN_EXISTING, 0, null_mut());
        if h == INVALID_HANDLE_VALUE { return None; }
        let mut d = Disk::default();
        let mut buf = [0u64; 128];
        let mut ata = false;
        if ask(h, StorageDeviceProperty, &mut buf) >= size_of::<STORAGE_DEVICE_DESCRIPTOR>() {
            let bytes = std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), buf.len() * 8);
            let at = (*buf.as_ptr().cast::<STORAGE_DEVICE_DESCRIPTOR>()).ProductIdOffset as usize;
            ata = [BusTypeAta, BusTypeSata, BusTypeRAID].contains(&(*buf.as_ptr().cast::<STORAGE_DEVICE_DESCRIPTOR>()).BusType);
            if at > 0 { d.name = bytes.iter().skip(at).take_while(|&&b| b != 0).map(|&b| b as char).collect::<String>().trim().to_string(); }
        }
        let mut awake = 1; // a hard disk that stands still is not started for this
        if GetDevicePowerState(h, &mut awake) == 0 || awake != 0 { d.heat = by_query(h).or_else(|| by_smart(h)).or_else(|| if ata && winrust_common::launch::elevated() { by_ata(&path) } else { None }); }
        CloseHandle(h);
        Some(d)
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(v: &[(u8, u8)]) -> Vec<u8> {
        let mut t = vec![0u8; 512];
        for (k, (id, raw)) in v.iter().enumerate() { (t[2 + k * 12], t[2 + k * 12 + 5]) = (*id, *raw); }
        t
    }

    #[test]
    fn smart_tells_it_in_one_of_two_places() {
        assert_eq!(attribute(&table(&[(5, 0), (9, 115), (194, 32)])), Some(32.0));
        assert_eq!(attribute(&table(&[(190, 41), (194, 0)])), Some(41.0), "194 is there but empty");
        assert_eq!((attribute(&table(&[(9, 50)])), attribute(&[]), attribute(&table(&[(194, 200)]))), (None, None, None));
    }
}
