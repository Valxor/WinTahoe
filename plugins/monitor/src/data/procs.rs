//! The processes, all from one call into the kernel, and what changed since the call before.
use super::Proc;
use std::collections::{HashMap, HashSet};
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND, LPARAM},
    Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute},
    System::Threading::{OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW},
    UI::WindowsAndMessaging::*,
};

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtQuerySystemInformation(class: i32, buf: *mut u8, len: u32, need: *mut u32) -> i32;
}

const PROCESSES: i32 = 5;
const PROCESSOR_TIMES: i32 = 8;

/// The kernel's process list; the buffer grows until it fits, and never past 64 MB.
fn query(buf: &mut Vec<u64>) -> Option<usize> {
    const MOST: usize = 8 << 20;
    if buf.is_empty() {
        buf.resize(1 << 16, 0);
    }
    loop {
        let mut need = 0;
        let st = unsafe { NtQuerySystemInformation(PROCESSES, buf.as_mut_ptr().cast(), (buf.len() * 8) as u32, &mut need) };
        if st >= 0 {
            return Some(need as usize);
        }
        if st as u32 != 0xC000_0004 || buf.len() >= MOST { // STATUS_INFO_LENGTH_MISMATCH
            return None;
        }
        buf.resize((need as usize / 8 + 8192).max(buf.len() * 2).min(MOST), 0);
    }
}

/// (idle, all) time of every logical processor.
pub(super) fn processor_times() -> Vec<(i64, i64)> {
    // idle, kernel (idle included), user, two more and a count: six words each. The size must be that of all of them exactly
    let n = std::thread::available_parallelism().map_or(1, |n| n.get());
    let (mut buf, mut need) = (vec![0u64; n * 6], 0);
    if unsafe { NtQuerySystemInformation(PROCESSOR_TIMES, buf.as_mut_ptr().cast(), (buf.len() * 8) as u32, &mut need) } < 0 {
        return Vec::new();
    }
    buf.chunks_exact(6).map(|c| (c[0] as i64, (c[1] + c[2]) as i64)).collect()
}

/// What the kernel's list says about one process; the offsets are those of SYSTEM_PROCESS_INFORMATION on 64-bit Windows.
struct Raw {
    pid: u32,
    image: String,
    busy: i64,
    created: u64,
    mem: u64,
    io: u64,
    threads: u32,
    handles: u32,
}

fn list(buf: &mut Vec<u64>) -> Vec<Raw> {
    let Some(n) = query(buf) else { return Vec::new() };
    let n = n.min(buf.len() * 8);
    let base = buf.as_ptr().cast::<u8>();
    let (mut out, mut at) = (Vec::with_capacity(300), 0usize);
    while at + 256 <= n {
        let u32_at = |o: usize| unsafe { base.add(at + o).cast::<u32>().read_unaligned() };
        let u64_at = |o: usize| unsafe { base.add(at + o).cast::<u64>().read_unaligned() };
        let (len, ptr) = ((u32_at(56) & 0xFFFF) as usize / 2, u64_at(64) as *const u16);
        // the name lies in the same buffer
        let inside = (ptr as usize) >= base as usize && ptr as usize + len * 2 <= base as usize + n;
        let image = if inside { String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(ptr, len) }) } else { String::new() };
        out.push(Raw { pid: u64_at(80) as u32, image, busy: (u64_at(40) + u64_at(48)) as i64, created: u64_at(32), mem: u64_at(8), io: u64_at(232) + u64_at(240), threads: u32_at(4), handles: u32_at(96) });
        match u32_at(0) {
            0 => break,
            next => at += next as usize,
        }
    }
    out
}

fn path_of(pid: u32) -> String {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return String::new();
        }
        let (mut b, mut n) = ([0u16; 1024], 1024u32);
        let ok = QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, b.as_mut_ptr(), &mut n);
        CloseHandle(h);
        if ok != 0 { String::from_utf16_lossy(&b[..n as usize]) } else { String::new() }
    }
}

/// The processes with a window a person can see.
fn with_windows() -> HashSet<u32> {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> i32 {
        unsafe {
            let mut cloaked = 0u32;
            DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, (&raw mut cloaked).cast(), 4);
            let tool = GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0;
            if IsWindowVisible(h) != 0 && cloaked == 0 && !tool && GetWindowTextLengthW(h) > 0 && GetWindow(h, GW_OWNER).is_null() {
                let mut pid = 0;
                GetWindowThreadProcessId(h, &mut pid);
                (*(l as *mut HashSet<u32>)).insert(pid);
            }
        }
        1
    }
    let mut set = HashSet::new();
    unsafe { EnumWindows(Some(each), &raw mut set as LPARAM) };
    set
}

/// Remembers the call before: speeds and shares are differences.
#[derive(Default)]
pub(super) struct Tracker {
    buf: Vec<u64>,
    last: HashMap<(u32, u64), (i64, u64)>, // (pid, created): processor time, bytes
    paths: HashMap<(u32, u64), String>,
}

impl Tracker {
    /// `secs` since the call before, `cores` logical processors.
    pub fn take(&mut self, secs: f64, cores: usize) -> Vec<Proc> {
        let windows = with_windows();
        let raw = list(&mut self.buf);
        let room = (secs * 1e7 * cores.max(1) as f64).max(1.0);
        let mut now = HashMap::with_capacity(raw.len());
        let mut paths = HashMap::with_capacity(raw.len());
        let procs = raw.into_iter().filter(|r| r.pid != 0).map(|r| {
            let id = (r.pid, r.created);
            let (busy, bytes) = self.last.get(&id).copied().unwrap_or((r.busy, r.io));
            now.insert(id, (r.busy, r.io));
            let path = self.paths.remove(&id).unwrap_or_else(|| path_of(r.pid));
            paths.insert(id, path.clone());
            Proc {
                pid: r.pid,
                path,
                cpu: ((r.busy - busy).max(0) as f64 * 100.0 / room).min(100.0) as f32,
                gpu: 0.0,
                mem: r.mem,
                io: r.io.saturating_sub(bytes) as f64 / secs.max(0.001),
                net: 0.0,
                links: 0,
                threads: r.threads,
                handles: r.handles,
                started: r.created,
                window: windows.contains(&r.pid),
                image: if r.image.is_empty() { "System".into() } else { r.image },
            }
        }).collect();
        (self.last, self.paths) = (now, paths);
        procs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_very_process_is_in_the_list_with_its_path_and_memory() {
        let mut t = Tracker::default();
        t.take(1.0, 4);
        let v = t.take(1.0, 4);
        let me = v.iter().find(|p| p.pid == std::process::id()).expect("not listed");
        let exe = std::env::current_exe().unwrap();
        assert!(me.path.eq_ignore_ascii_case(&exe.to_string_lossy()), "{}", me.path);
        assert!(exe.file_name().unwrap().to_string_lossy().eq_ignore_ascii_case(&me.image));
        assert!(me.mem > 100_000 && me.threads > 0 && me.handles > 0 && me.started > 0);
        assert!(v.iter().all(|p| (0.0..=100.0).contains(&p.cpu)));
    }

    #[test]
    fn the_buffer_stays_small_however_often_it_is_asked() {
        let mut buf = Vec::new();
        for _ in 0..50 {
            assert!(list(&mut buf).len() > 10);
        }
        assert!(buf.len() * 8 < 16 << 20, "{} bytes", buf.len() * 8);
    }

    #[test]
    fn every_logical_processor_has_its_times() {
        let n = std::thread::available_parallelism().unwrap().get();
        let v = processor_times();
        assert!(v.len() == n && v.iter().all(|&(idle, all)| idle > 0 && all >= idle));
    }
}
