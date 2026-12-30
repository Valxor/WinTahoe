//! The network by process. How much each one sends is only told to an administrator (an ETW session of the kernel's network
//! provider); how many connections it holds is told to everyone.
use std::{collections::HashMap, ptr::null, sync::{Mutex, atomic::{AtomicU64, Ordering::SeqCst}}};
use windows_sys::{Win32::{NetworkManagement::IpHelper::*, System::Diagnostics::Etw::*}, core::GUID};

const KERNEL_NETWORK: GUID = GUID { data1: 0x7DD42A49, data2: 0x5329, data3: 0x4832, data4: [0x8D, 0xFD, 0x43, 0xD9, 0x79, 0x15, 0x3A, 0x88] };
const SESSION: &str = "WinTahoeMonitorNet";

/// pid -> bytes received and sent since the last `drain`.
static TOTALS: Mutex<Option<HashMap<u32, (u64, u64)>>> = Mutex::new(None);
static HANDLE: AtomicU64 = AtomicU64::new(0);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// EVENT_TRACE_PROPERTIES with room for the session's name behind it.
fn properties(name: &[u16]) -> Vec<u64> {
    let head = size_of::<EVENT_TRACE_PROPERTIES>();
    let total = head + name.len() * 2;
    let mut buf = vec![0u64; total.div_ceil(8)];
    unsafe {
        let p = &mut *buf.as_mut_ptr().cast::<EVENT_TRACE_PROPERTIES>();
        p.Wnode.BufferSize = total as u32;
        p.Wnode.Flags = WNODE_FLAG_TRACED_GUID;
        p.Wnode.ClientContext = 1;
        p.LogFileMode = EVENT_TRACE_REAL_TIME_MODE;
        p.LoggerNameOffset = head as u32;
    }
    buf
}

/// (process, received, bytes) of an event. What stays within this PC (127.x, ::1) is not the network.
fn read(id: u16, d: &[u8]) -> Option<(u32, bool, u64)> {
    let received = match id {
        10 | 26 | 42 | 58 => false, // TCP and UDP, IPv4 and IPv6
        11 | 27 | 43 | 59 => true,
        _ => return None,
    };
    let n = |at: usize| Some(u32::from_le_bytes(d.get(at..at + 4)?.try_into().ok()?));
    let here = if matches!(id, 26 | 27 | 58 | 59) { d.get(8..24).is_some_and(|a| u128::from_be_bytes(a.try_into().unwrap_or_default()) == 1) } else { d.get(8) == Some(&127) };
    if here { return None; }
    Some((n(0)?, received, u64::from(n(4)?)))
}

unsafe extern "system" fn on_event(rec: *mut EVENT_RECORD) {
    let r = unsafe { &*rec };
    let (g, k) = (&r.EventHeader.ProviderId, &KERNEL_NETWORK);
    if (g.data1, g.data2, g.data3, g.data4) != (k.data1, k.data2, k.data3, k.data4) || r.UserData.is_null() { return; }
    let data = unsafe { std::slice::from_raw_parts(r.UserData as *const u8, r.UserDataLength as usize) };
    let Some((pid, received, size)) = read(r.EventHeader.EventDescriptor.Id, data) else { return };
    if let Ok(mut t) = TOTALS.lock() {
        let e = t.get_or_insert_default().entry(pid).or_default();
        *(if received { &mut e.0 } else { &mut e.1 }) += size;
    }
}

/// Begins to count. False: this program does not run as administrator.
pub(super) fn start() -> bool {
    let name = wide(SESSION);
    unsafe {
        // one left behind by a copy that was ended
        ControlTraceW(CONTROLTRACE_HANDLE { Value: 0 }, name.as_ptr(), properties(&name).as_mut_ptr().cast(), EVENT_TRACE_CONTROL_STOP);
        let mut h = CONTROLTRACE_HANDLE { Value: 0 };
        if StartTraceW(&mut h, name.as_ptr(), properties(&name).as_mut_ptr().cast()) != 0 { return false; }
        HANDLE.store(h.Value, SeqCst);
        if EnableTraceEx2(h, &KERNEL_NETWORK, EVENT_CONTROL_CODE_ENABLE_PROVIDER, TRACE_LEVEL_INFORMATION as u8, u64::MAX, 0, 0, null()) != 0 {
            stop();
            return false;
        }
    }
    std::thread::spawn(|| unsafe {
        let mut name = wide(SESSION);
        let mut f: EVENT_TRACE_LOGFILEW = std::mem::zeroed();
        f.LoggerName = name.as_mut_ptr();
        f.Anonymous1.ProcessTraceMode = PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD;
        f.Anonymous2.EventRecordCallback = Some(on_event);
        let h = OpenTraceW(&mut f);
        if h.Value != u64::MAX {
            ProcessTrace(&h, 1, null(), null()); // until the session stops
            CloseTrace(h);
        }
    });
    true
}

/// Windows keeps a session after the program that began it: the window stops it when it closes.
pub(crate) fn stop() {
    let h = HANDLE.swap(0, SeqCst);
    if h != 0 {
        unsafe { ControlTraceW(CONTROLTRACE_HANDLE { Value: h }, null(), properties(&wide(SESSION)).as_mut_ptr().cast(), EVENT_TRACE_CONTROL_STOP) };
    }
}

/// What was counted since the last call.
pub(super) fn drain() -> HashMap<u32, (u64, u64)> {
    TOTALS.lock().ok().and_then(|mut t| t.take()).unwrap_or_default()
}

/// One table of the TCP connections: family 2 or 23, the size of its rows and where they hold the state, the other end and the process.
fn table(family: u32, row: usize, state: usize, far: std::ops::Range<usize>, pid: usize, out: &mut HashMap<u32, u32>) {
    let mut buf = vec![0u32; 8192];
    for _ in 0..4 {
        let mut size = (buf.len() * 4) as u32;
        match unsafe { GetExtendedTcpTable(buf.as_mut_ptr().cast(), &mut size, 0, family, TCP_TABLE_OWNER_PID_CONNECTIONS, 0) } {
            0 => break,
            122 => buf.resize(size as usize / 4 + 1024, 0), // ERROR_INSUFFICIENT_BUFFER
            _ => return,
        }
        buf[0] = 0;
    }
    let bytes = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast::<u8>(), buf.len() * 4) };
    for r in bytes[4..].chunks_exact(row).take(buf[0] as usize) {
        let n = |at: usize| u32::from_le_bytes([r[at], r[at + 1], r[at + 2], r[at + 3]]);
        let a = &r[far.clone()];
        let here = if a.len() == 4 { a[0] == 127 } else { a[..15].iter().all(|&b| b == 0) && a[15] == 1 };
        if n(state) == 5 && !here { *out.entry(n(pid)).or_default() += 1; } // 5: established
    }
}

/// How many connections to other machines each process holds.
pub(super) fn links() -> HashMap<u32, u32> {
    let mut m = HashMap::new();
    table(2, size_of::<MIB_TCPROW_OWNER_PID>(), 0, 12..16, 20, &mut m);
    table(23, size_of::<MIB_TCP6ROW_OWNER_PID>(), 48, 24..40, 52, &mut m);
    m
}

const _: () = {
    assert!(size_of::<MIB_TCPROW_OWNER_PID>() == 24 && std::mem::offset_of!(MIB_TCPROW_OWNER_PID, dwRemoteAddr) == 12);
    assert!(size_of::<MIB_TCP6ROW_OWNER_PID>() == 56 && std::mem::offset_of!(MIB_TCP6ROW_OWNER_PID, ucRemoteAddr) == 24);
    assert!(std::mem::offset_of!(MIB_TCP6ROW_OWNER_PID, dwState) == 48 && std::mem::offset_of!(MIB_TCP6ROW_OWNER_PID, dwOwningPid) == 52);
};

#[cfg(test)]
mod tests {
    use super::*;

    fn event(pid: u32, size: u32, to: &[u8]) -> Vec<u8> {
        [&pid.to_le_bytes()[..], &size.to_le_bytes(), to].concat()
    }

    #[test]
    fn an_event_tells_who_how_much_and_which_way() {
        assert_eq!(read(10, &event(7, 1500, &[8, 8, 8, 8])), Some((7, false, 1500)));
        assert_eq!(read(59, &event(9, 40, &[0x2A; 16])), Some((9, true, 40)));
        assert_eq!(read(12, &event(7, 1500, &[8, 8, 8, 8])), None, "a connection that opens moves nothing");
        assert_eq!(read(11, &[1, 2, 3]), None, "too short");
    }

    #[test]
    fn what_stays_in_the_pc_does_not_count() {
        let mut one = [0u8; 16];
        one[15] = 1;
        assert_eq!((read(11, &event(7, 10, &[127, 0, 0, 1])), read(27, &event(7, 10, &one))), (None, None));
    }

    #[test]
    fn a_connection_within_the_pc_is_not_listed() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let _c = std::net::TcpStream::connect(l.local_addr().unwrap()).unwrap();
        assert_eq!(links().get(&std::process::id()), None);
    }
}
