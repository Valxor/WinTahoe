//! Windows' services: the list, and what can be done with one of them.
use std::{ptr::{null, null_mut}, time::{Duration, Instant}};
use windows_sys::Win32::{Foundation::GetLastError, System::Services::*};
use winrust_common::{reg, svc};

const KEY: &str = r"HKLM\SYSTEM\CurrentControlSet\Services";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Start { Auto, Later, Demand, Off }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum State { On, Off, Busy, Paused }

/// What a button asks of a service.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Todo { Run, Stop, Again, Auto, Demand, Never }

impl Todo {
    pub const ALL: [(Todo, &'static str); 6] = [(Todo::Run, "run"), (Todo::Stop, "stop"), (Todo::Again, "again"), (Todo::Auto, "auto"), (Todo::Demand, "demand"), (Todo::Never, "never")];

    pub fn word(self) -> &'static str {
        Todo::ALL.iter().find(|t| t.0 == self).map_or("", |t| t.1)
    }

    pub fn of(word: &str) -> Option<Todo> {
        Todo::ALL.iter().find(|t| t.1 == word).map(|t| t.0)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Service {
    pub name: String,
    pub title: String,
    pub state: State,
    pub start: Start,
    pub added: bool, // by a program, not a part of Windows
}

impl Service {
    pub fn found(&self, query: &str) -> bool {
        let q = query.trim().to_lowercase();
        q.is_empty() || self.title.to_lowercase().contains(&q) || self.name.to_lowercase().contains(&q)
    }
}

/// Services this PC does not work without, or that protect it. A service of one user ends in "_" and a number.
pub(crate) fn vital(name: &str) -> bool {
    const VITAL: [&str; 38] = [
        "appidsvc", "appinfo", "bfe", "brokerinfrastructure", "camsvc", "coremessagingregistrar", "cryptsvc", "dcomlaunch", "deviceinstall", "dhcp", "dnscache", "eventlog", "eventsystem", "gpsvc", "keyiso", "lsm",
        "mdcoresvc", "mpssvc", "netprofm", "nlasvc", "nsi", "plugplay", "power", "profsvc", "rpceptmapper", "rpcss", "samss", "schedule", "securityhealthservice", "sens", "sgrmbroker", "staterepository",
        "systemeventsbroker", "trustedinstaller", "usermanager", "wdnissvc", "windefend", "wscsvc",
    ];
    VITAL.contains(&name.to_lowercase().as_str())
}

/// Whether a program put the service there: its file is not in Windows' folder.
fn added(image: &str) -> bool {
    let i = image.to_lowercase();
    !(i.is_empty() || i.contains("\\windows\\") || ["system32", "\\systemroot", "%systemroot%", "%windir%"].iter().any(|p| i.trim_start_matches('"').starts_with(p)))
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

unsafe fn text(p: *const u16) -> String {
    if p.is_null() { return String::new(); }
    unsafe { String::from_utf16_lossy(std::slice::from_raw_parts(p, (0..).take_while(|&k| *p.add(k) != 0).count())) }
}

struct Handle(SC_HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() { unsafe { CloseServiceHandle(self.0) }; }
    }
}

impl Handle {
    fn open(name: &str, access: u32) -> Result<Handle, u32> {
        unsafe {
            let m = Handle(OpenSCManagerW(null(), null(), SC_MANAGER_CONNECT));
            if m.0.is_null() { return Err(GetLastError()); }
            let s = Handle(OpenServiceW(m.0, wide(name).as_ptr(), access));
            if s.0.is_null() { Err(GetLastError()) } else { Ok(s) }
        }
    }

    fn state(&self) -> Result<u32, u32> {
        unsafe {
            let mut s: SERVICE_STATUS = std::mem::zeroed();
            if QueryServiceStatus(self.0, &mut s) == 0 { Err(GetLastError()) } else { Ok(s.dwCurrentState) }
        }
    }

    /// Waits until the service is in `state`. Err(1053): it did not answer in time.
    fn wait(&self, state: u32) -> Result<(), u32> {
        let end = Instant::now() + Duration::from_secs(20);
        while Instant::now() < end {
            let now = self.state()?;
            if now == state { return Ok(()); }
            if state == SERVICE_RUNNING && now == SERVICE_STOPPED { return Err(1067); } // it began and ended at once
            std::thread::sleep(Duration::from_millis(150));
        }
        Err(1053)
    }

    fn stop(&self) -> Result<(), u32> {
        unsafe {
            let mut s: SERVICE_STATUS = std::mem::zeroed();
            if ControlService(self.0, SERVICE_CONTROL_STOP, &mut s) == 0 {
                let e = GetLastError();
                if e != 1062 { return Err(e); } // 1062: it does not run
            }
        }
        self.wait(SERVICE_STOPPED)
    }

    fn run(&self) -> Result<(), u32> {
        if unsafe { StartServiceW(self.0, 0, null()) } == 0 {
            let e = unsafe { GetLastError() };
            if e != 1056 { return Err(e); } // 1056: it runs already
        }
        self.wait(SERVICE_RUNNING)
    }
}

/// The service of one user ("BluetoothUserService_6de67") is often called by its number only: the name is that of its model.
fn title(name: &str, title: String) -> String {
    let model = || {
        let (base, _) = name.rsplit_once('_')?;
        let t = reg::get_text(&format!(r"{KEY}\{base}"), "DisplayName")?;
        if !t.starts_with('@') { return Some(t); }
        let mut buf = [0u16; 256];
        let ok = unsafe { windows_sys::Win32::UI::Shell::SHLoadIndirectString(wide(&t).as_ptr(), buf.as_mut_ptr(), buf.len() as u32, null()) } >= 0;
        ok.then(|| unsafe { text(buf.as_ptr()) })
    };
    if title == name { model().filter(|t| !t.is_empty()).unwrap_or(title) } else { title }
}

pub(crate) fn list() -> Vec<Service> {
    let mut v = Vec::new();
    unsafe {
        let m = Handle(OpenSCManagerW(null(), null(), SC_MANAGER_CONNECT | SC_MANAGER_ENUMERATE_SERVICE));
        if m.0.is_null() { return v; }
        let mut buf = vec![0u64; 32 * 1024]; // 256 KB, the most one call gives; u64: the entries hold pointers
        let mut next = 0;
        loop {
            let (mut need, mut n) = (0, 0);
            let done = EnumServicesStatusExW(m.0, SC_ENUM_PROCESS_INFO, SERVICE_WIN32, SERVICE_STATE_ALL, buf.as_mut_ptr().cast(), (buf.len() * 8) as u32, &mut need, &mut n, &mut next, null()) != 0;
            for e in std::slice::from_raw_parts(buf.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(), n as usize) {
                let name = text(e.lpServiceName);
                let key = format!(r"{KEY}\{name}");
                let start = match reg::get_dword(&key, "Start") {
                    Some(0..=2) if reg::get_dword(&key, "DelayedAutostart") == Some(1) => Start::Later,
                    Some(0..=2) => Start::Auto,
                    Some(4) => Start::Off,
                    _ => Start::Demand,
                };
                let state = match e.ServiceStatusProcess.dwCurrentState {
                    SERVICE_RUNNING => State::On,
                    SERVICE_STOPPED => State::Off,
                    SERVICE_PAUSED => State::Paused,
                    _ => State::Busy,
                };
                v.push(Service { title: title(&name, text(e.lpDisplayName)), state, start, added: added(&reg::get_text(&key, "ImagePath").unwrap_or_default()), name });
            }
            if done || n == 0 { break; }
        }
    }
    v.sort_by_key(|s| (s.title.to_lowercase(), s.name.clone()));
    v
}

/// What the service says it is for.
pub(crate) fn about(name: &str) -> String {
    let Ok(s) = Handle::open(name, SERVICE_QUERY_CONFIG) else { return String::new() };
    unsafe {
        let mut need = 0;
        QueryServiceConfig2W(s.0, SERVICE_CONFIG_DESCRIPTION, null_mut(), 0, &mut need);
        let mut buf = vec![0u64; need as usize / 8 + 1];
        if QueryServiceConfig2W(s.0, SERVICE_CONFIG_DESCRIPTION, buf.as_mut_ptr().cast(), (buf.len() * 8) as u32, &mut need) == 0 { return String::new(); }
        text((*buf.as_ptr().cast::<SERVICE_DESCRIPTIONW>()).lpDescription)
    }
}

/// Does it and waits for the result. Err: a Win32 error.
pub(crate) fn act(name: &str, what: Todo) -> Result<(), u32> {
    if vital(name) { return Err(5); }
    match what {
        Todo::Run => Handle::open(name, SERVICE_START | SERVICE_QUERY_STATUS)?.run(),
        Todo::Stop => Handle::open(name, SERVICE_STOP | SERVICE_QUERY_STATUS)?.stop(),
        Todo::Again => {
            let s = Handle::open(name, SERVICE_START | SERVICE_STOP | SERVICE_QUERY_STATUS)?;
            s.stop()?;
            s.run()
        }
        Todo::Auto => svc::set_start_err(name, "auto"),
        Todo::Demand => svc::set_start_err(name, "demand"),
        Todo::Never => svc::set_start_err(name, "disabled"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_pc_has_its_services() {
        let v = list();
        let log = v.iter().find(|s| s.name.eq_ignore_ascii_case("EventLog")).unwrap();
        assert!(v.len() > 50 && log.state == State::On && log.start == Start::Auto && !log.added && !about("EventLog").is_empty());
        assert!(log.found("EVENTLOG") && !log.found("no such text"));
    }

    #[test]
    fn what_windows_needs_is_never_touched() {
        assert!(vital("RpcSs") && vital("WinDefend") && !vital("Spooler"));
        assert_eq!(act("EventLog", Todo::Stop), Err(5));
        assert_eq!(act("No-Such-Service-WinRust", Todo::Run), Err(1060));
    }

    #[test]
    fn a_program_of_its_own_folder_was_added() {
        assert!(added(r#""C:\Program Files\Steam\steamservice.exe" /RunAsService"#));
        for w in [r"C:\WINDOWS\system32\svchost.exe -k netsvcs", r"%SystemRoot%\system32\x.exe", r"\SystemRoot\System32\y.exe", ""] { assert!(!added(w), "{w}"); }
    }

    #[test]
    fn words_go_both_ways() {
        assert!(Todo::ALL.iter().all(|t| Todo::of(t.0.word()) == Some(t.0)));
        assert_eq!(Todo::of("delete"), None);
    }
}
