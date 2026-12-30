//! What Windows opens at sign-in: the Run keys, the two Startup folders and the tasks of Store apps, as Windows' own list.
use winrust_common::{reg, startup::{self, Scope, apps, store}};

const SCOPES: [Scope; 5] = [Scope::HkcuRun, Scope::HkcuStartupFolder, Scope::HklmRun, Scope::HklmRun32, Scope::HklmStartupFolder];

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Origin {
    Classic(Scope),
    Store(String), // the key of its state
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Entry {
    pub name: String, // of the registry value, the file or the app
    pub command: String,
    pub exe: String, // what carries its icon and its name
    pub origin: Origin,
    pub on: bool,
}

impl Entry {
    /// Tells it apart from all the others, and is all the elevated copy gets.
    pub fn key(&self) -> String {
        match &self.origin {
            Origin::Classic(s) => format!("{}|{}", SCOPES.iter().position(|x| x == s).unwrap_or(9), self.name),
            Origin::Store(k) => k.clone(),
        }
    }

    /// It opens for every user of the PC: only an administrator may switch it.
    pub fn for_all(&self) -> bool {
        matches!(self.origin, Origin::Classic(s) if s.is_hklm())
    }

    pub fn set(&self, on: bool) -> Result<(), u32> {
        match &self.origin {
            Origin::Classic(s) => startup::set_approved(*s, &self.name, on),
            Origin::Store(k) => store::set(k, on),
        }
    }

    /// Its program is gone: it opens nothing. A file that only may not be read is there.
    pub fn dead(&self) -> bool {
        !self.exe.is_empty() && matches!(std::path::Path::new(&self.exe).try_exists(), Ok(false))
    }

    pub fn found(&self, query: &str, shown: &str) -> bool {
        let q = query.trim().to_lowercase();
        q.is_empty() || [&self.name, &self.command, shown].iter().any(|t| t.to_lowercase().contains(&q))
    }
}

pub(crate) fn list() -> Vec<Entry> {
    let mut v = Vec::new();
    for s in SCOPES {
        let origin = Origin::Classic(s);
        if let Some(path) = s.run_path() {
            for (name, command) in startup::parse_run_values(&reg::values(&path)) {
                let exe = startup::exe_from_command(&command).unwrap_or_default();
                v.push(Entry { on: startup::is_approved(s, &name), name, command, exe, origin: origin.clone() });
            }
        } else if let Some(dir) = s.folder_path() {
            for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let name = e.file_name().to_string_lossy().into_owned();
                if name.eq_ignore_ascii_case("desktop.ini") { continue; }
                let path = e.path().display().to_string();
                v.push(Entry { on: startup::is_approved(s, &name), name, command: path.clone(), exe: path, origin: origin.clone() });
            }
        }
    }
    v.extend(apps::tasks().into_iter().map(|t| Entry {
        name: store::title(&t.full, &t.title, &t.package), command: t.command(), exe: t.exe, origin: Origin::Store(t.key), on: t.enabled,
    }));
    v.sort_by_key(|e| (e.name.to_lowercase(), e.key()));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(origin: Origin) -> Entry {
        Entry { name: "OneDrive".into(), command: r#""C:\x\OneDrive.exe" /background"#.into(), exe: String::new(), origin, on: true }
    }

    #[test]
    fn the_same_name_in_two_places_is_two_entries() {
        let [a, b] = [Scope::HkcuRun, Scope::HklmRun32].map(|s| entry(Origin::Classic(s)));
        assert_ne!(a.key(), b.key());
        assert_eq!((a.for_all(), b.for_all(), entry(Origin::Store("k".into())).for_all()), (false, true, false));
    }

    #[test]
    fn search_takes_the_name_shown_and_the_command() {
        let e = entry(Origin::Classic(Scope::HkcuRun));
        assert_eq!(["", "onedrive", "BACKGROUND", "microsoft", "zed"].map(|q| e.found(q, "Microsoft OneDrive")), [true, true, true, true, false]);
    }

    #[test]
    fn an_entry_without_its_program_is_dead() {
        let at = |exe: String| Entry { exe, ..entry(Origin::Classic(Scope::HkcuRun)) }.dead();
        let here = std::env::current_exe().unwrap().display().to_string();
        assert_eq!((at(here), at(String::new()), at(r"C:\none\such.exe".into())), (false, false, true));
    }

    #[test]
    fn the_list_of_this_pc_has_no_entry_twice() {
        let mut keys: Vec<String> = list().iter().map(Entry::key).collect();
        let n = keys.len();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), n);
    }
}
