//! The icons of the MacTahoe theme, in a file of their own next to the bar: `topbar\app-icons.pack`, made by
//! scripts/make-icon-pack.py (the layout is described there). They are under the GPL (assets/icons/mactahoe), so they stay out of
//! the programs. Nothing is read before the first app that none of our own icons fits.
use super::pack::{Art, decode};
use std::{collections::HashMap, fs::File, io::{Read, Seek, SeekFrom}, path::PathBuf, sync::{Arc, Mutex}};

const MAGIC: &[u8; 8] = b"WTICONS1";
const LONGEST_LIST: u32 = 1 << 20;
const LARGEST_PICTURE: u32 = 1 << 20;

/// Where the picture of each name is, and how long.
struct List { names: HashMap<String, (u64, u32)>, starts: Vec<(String, (u64, u32))> }

static LIST: Mutex<Option<Arc<List>>> = Mutex::new(None);
static READ: Mutex<Option<HashMap<u64, Option<Arc<Art>>>>> = Mutex::new(None);

fn file() -> PathBuf { PathBuf::from(crate::launch::program_files_dir()).join(r"topbar\app-icons.pack") }

/// The list may have come with an update.
pub(super) fn forget() {
    *LIST.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *READ.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

fn list(mut f: impl Read) -> Option<List> {
    let mut head = [0u8; 12];
    f.read_exact(&mut head).ok()?;
    let n = u32::from_le_bytes(head[8..].try_into().ok()?);
    if &head[..8] != MAGIC || n > LONGEST_LIST { return None; }
    let mut text = vec![0u8; n as usize];
    f.read_exact(&mut text).ok()?;
    let mut all = List { names: HashMap::new(), starts: vec![] };
    for l in std::str::from_utf8(&text).ok()?.lines() {
        let mut part = l.split('\t');
        let (names, at, len) = (part.next()?, part.next()?.parse().ok()?, part.next()?.parse().ok()?);
        for name in names.split('|') {
            if name.ends_with('_') { all.starts.push((name.into(), (at, len))) } else { all.names.insert(name.into(), (at, len)); }
        }
    }
    Some(all)
}

impl List {
    fn of(&self, name: &str) -> Option<(u64, u32)> {
        self.names.get(name).copied().or_else(|| self.starts.iter().find(|s| name.starts_with(&s.0)).map(|s| s.1))
    }
}

fn bytes(at: u64, len: u32) -> Option<Vec<u8>> {
    if len > LARGEST_PICTURE { return None; }
    let mut f = File::open(file()).ok()?;
    f.seek(SeekFrom::Start(at)).ok()?;
    let mut b = vec![0u8; len as usize];
    f.read_exact(&mut b).ok()?;
    Some(b)
}

/// The picture for a program called `name` (lower case).
pub(super) fn of(name: &str) -> Option<Arc<Art>> {
    let all = LIST.lock().unwrap_or_else(|e| e.into_inner())
        .get_or_insert_with(|| Arc::new(File::open(file()).ok().and_then(list).unwrap_or(List { names: HashMap::new(), starts: vec![] }))).clone();
    let (at, len) = all.of(name)?;
    READ.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(HashMap::new).entry(at)
        .or_insert_with(|| bytes(at, len).and_then(|b| decode(&b)).map(Arc::new)).clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PACK: &[u8] = include_bytes!("../../../assets/icons/mactahoe/app-icons.pack");

    #[test]
    fn every_icon_of_the_pack_can_be_read() {
        let all = list(PACK).unwrap();
        let listed = include_str!("../../../assets/icons/mactahoe/names.txt").lines().filter(|l| !l.starts_with('#') && !l.is_empty());
        let mut n = 0;
        for id in listed.map(|l| l.split('=').next().unwrap().trim()) {
            let (at, len) = all.of(id).unwrap_or_else(|| panic!("{id}: run scripts/make-icon-pack.py"));
            assert!(len <= LARGEST_PICTURE && PACK[at as usize..][..8] == *b"\x89PNG\r\n\x1a\n", "{id}");
            n += 1;
        }
        assert!(n > 250);
        let (at, len) = all.of("notion").unwrap();
        let a = decode(&PACK[at as usize..][..len as usize]).unwrap();
        assert!(a.w > 150 && a.w == a.h && a.px.len() == (a.w * a.h) as usize && a.px[(a.h / 2 * a.w + a.w / 8) as usize] >> 24 == 255);
        assert_eq!(all.of("notionhq.notion_abc!app"), Some((at, len)));
    }

    #[test]
    fn a_name_is_of_the_pack_or_of_our_own_icons_not_of_both() {
        let all = list(PACK).unwrap();
        for name in super::super::pack::known_names() { assert!(all.of(name).is_none(), "{name}"); }
    }

    #[test]
    fn a_broken_file_gives_nothing() {
        for b in [&b""[..], b"WTICONS1", b"WTICONS1\xff\xff\xff\xff", b"NOTICONS\x00\x00\x00\x00", b"WTICONS1\x03\x00\x00\x00a\tb"] { assert!(list(b).is_none()); }
        assert!(decode(b"no picture").is_none() && decode(b"").is_none());
    }
}
