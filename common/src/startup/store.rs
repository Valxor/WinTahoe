//! The name of a Store startup task (`apps::Task`) and its switch.
use crate::reg;

// StartupTaskState of Windows
const OFF_BY_USER: u32 = 1;
const ON: u32 = 2;

/// What `SHLoadIndirectString` needs for a text of a manifest; None: the text is no reference.
fn indirect(full: &str, text: &str) -> Option<String> {
    let key = text.strip_prefix("ms-resource:")?;
    let name = full.split('_').next()?;
    let uri = match key {
        k if k.starts_with("//") => text.to_string(),
        k if k.contains('/') => format!("ms-resource://{name}/{}", k.trim_start_matches('/')),
        k => format!("ms-resource://{name}/Resources/{k}"),
    };
    Some(format!("@{{{full}?{uri}}}"))
}

fn load_indirect(source: &str) -> Option<String> {
    let wide: Vec<u16> = source.encode_utf16().chain([0]).collect();
    let mut buf = [0u16; 512];
    if unsafe { windows_sys::Win32::UI::Shell::SHLoadIndirectString(wide.as_ptr(), buf.as_mut_ptr(), buf.len() as u32, std::ptr::null()) } < 0 {
        return None;
    }
    let text = String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0)?]);
    (!text.trim().is_empty() && !text.starts_with('@')).then_some(text)
}

/// The name to show: the task's own, else the package's, else the last part of the package name ("YourPhone").
pub fn title(full: &str, task: &str, package: &str) -> String {
    let shown = |t: &str| match indirect(full, t) {
        Some(source) => load_indirect(&source),
        None => (!t.trim().is_empty()).then(|| t.to_string()),
    };
    shown(task).or_else(|| shown(package)).unwrap_or_else(|| {
        let name = full.split('_').next().unwrap_or(full);
        name.rsplit('.').next().unwrap_or(name).to_string()
    })
}

/// The state to write; Err(1260) when a policy decides (ERROR_ACCESS_DISABLED_BY_POLICY).
fn changed(state: u32, on: bool) -> Result<u32, u32> {
    match state {
        0..=2 => Ok(if on { ON } else { OFF_BY_USER }),
        _ => Err(1260),
    }
}

/// Turns the task `key` (`Task::key`) on or off. Err: a Win32 error, 2 when there is no such task any more.
pub fn set(key: &str, on: bool) -> Result<(), u32> {
    let state = changed(reg::get_dword(key, "State").ok_or(2u32)?, on)?;
    if reg::set_dword(key, "State", state) { Ok(()) } else { Err(5) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resource_names_of_a_package() {
        let full = "Microsoft.YourPhone_1.2.3.4_x64__8wekyb3d8bbwe";
        assert_eq!(indirect(full, "ms-resource:AppName").unwrap(), format!("@{{{full}?ms-resource://Microsoft.YourPhone/Resources/AppName}}"));
        assert_eq!(indirect(full, "ms-resource:Main/AppName").unwrap(), format!("@{{{full}?ms-resource://Microsoft.YourPhone/Main/AppName}}"));
        assert_eq!(indirect(full, "ms-resource://X/R/N").unwrap(), format!("@{{{full}?ms-resource://X/R/N}}"));
        assert_eq!(indirect(full, "Phone Link"), None);
        // no such package here: the text cannot be loaded, and a reference must never be shown
        assert_eq!(title(full, "ms-resource:No", "Phone Link"), "Phone Link");
        assert_eq!(title(full, "", ""), "YourPhone");
    }

    #[test]
    fn states_are_those_of_windows() {
        assert_eq!((changed(0, true), changed(2, false), changed(1, true)), (Ok(ON), Ok(OFF_BY_USER), Ok(ON)));
        assert_eq!((changed(3, true), changed(4, false)), (Err(1260), Err(1260)));
    }
}
