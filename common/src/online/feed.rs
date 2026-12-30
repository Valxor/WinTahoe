//! `update.json`, what a release of WinTahoe says about itself: its version, the one file to download, the programs in it
//! with their hashes, and the whole changelog. Made by `winrust-sign publish` from `changelog.json`. Pure: no network here.
use serde_json::Value;

/// More than this is no feed of ours.
pub const MAX_BYTES: u64 = 2 * 1024 * 1024;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Feed {
    pub version: String,
    pub installer: File,
    pub apps: Vec<File>,
    pub changelog: Vec<Release>, // the newest first
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct File {
    pub name: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    pub date: String,
    pub title: String,
    pub new: Vec<String>,
    pub improved: Vec<String>,
    pub fixed: Vec<String>,
}

/// `1.2` or `v1.2.3` as numbers. Nothing else: a version ends up in a web address.
pub fn numbers(v: &str) -> Option<Vec<u64>> {
    let mut n = crate::install::parse_ver(v)?;
    while n.len() > 1 && n.last() == Some(&0) {
        n.pop(); // 1.1.0 is 1.1
    }
    Some(n)
}

pub fn is_newer(than: &str, v: &str) -> bool {
    numbers(v).zip(numbers(than)).is_some_and(|(v, than)| v > than)
}

/// A name ends up in a path and in a web address.
fn plain_name(n: &str) -> bool {
    n.len() < 64 && n.ends_with(".exe") && !n.starts_with(['.', ' ', '-']) && n.bytes().all(|b| b.is_ascii_alphanumeric() || b"._- ".contains(&b))
}

fn file(v: &Value) -> Option<File> {
    let (name, sha) = (v["name"].as_str()?, v["sha256"].as_str()?);
    let good = plain_name(name) && sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit());
    good.then(|| File { name: name.into(), sha256: sha.to_ascii_lowercase(), size: v["size"].as_u64().unwrap_or(0) })
}

/// One text, or one for each language: `"..."` or `{"fr": "...", "en": "..."}`.
fn text(v: &Value, lang: &str) -> Option<String> {
    let s = match v {
        Value::Object(o) => o.get(lang).or_else(|| o.get("en")).or_else(|| o.values().next())?.as_str()?,
        _ => v.as_str()?,
    };
    let s: String = s.chars().map(|c| if c.is_control() { ' ' } else { c }).take(600).collect();
    Some(s.trim().to_string()).filter(|s| !s.is_empty())
}

fn release(v: &Value, lang: &str) -> Option<Release> {
    let version = v["version"].as_str().filter(|s| numbers(s).is_some())?.trim_start_matches(['v', 'V']).to_string();
    let list = |k: &str| v[k].as_array().map(|a| a.iter().filter_map(|t| text(t, lang)).take(60).collect()).unwrap_or_default();
    Some(Release {
        version,
        date: text(&v["date"], lang).unwrap_or_default(),
        title: text(&v["title"], lang).unwrap_or_default(),
        new: list("new"),
        improved: list("improved"),
        fixed: list("fixed"),
    })
}

/// The releases of a changelog, `{"versions": [..]}` or the bare list, the newest first.
pub fn changelog(v: &Value, lang: &str) -> Vec<Release> {
    let list = v.get("versions").unwrap_or(v).as_array();
    let mut all: Vec<Release> = list.into_iter().flatten().filter_map(|r| release(r, lang)).take(200).collect();
    all.sort_by_key(|r| std::cmp::Reverse(numbers(&r.version)));
    all
}

/// Reads the feed; `lang` is the two-letter code its texts are wanted in.
pub fn parse(bytes: &[u8], lang: &str) -> Option<Feed> {
    let v: Value = serde_json::from_slice(bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes)).ok()?;
    if v["format"].as_u64()? != 1 {
        return None;
    }
    let version = v["version"].as_str().filter(|s| numbers(s).is_some())?.trim_start_matches(['v', 'V']).to_string();
    let apps = v["apps"].as_array()?.iter().map(file).collect::<Option<Vec<_>>>()?;
    Some(Feed { version, installer: file(&v["installer"])?, apps, changelog: changelog(&v["changelog"], lang) })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

    fn json(version: &str, name: &str) -> String {
        format!(
            r#"{{"format":1,"version":"{version}","installer":{{"name":"{name}","sha256":"{SHA}","size":48}},
            "apps":[{{"name":"topbar.exe","sha256":"{SHA}"}}],
            "changelog":[{{"version":"1.0","new":["a"]}},{{"version":"1.10","date":"2027-01-02","title":{{"fr":"Bonjour","en":"Hello"}},"fixed":["x",{{"en":"y"}},"  "]}}]}}"#
        )
    }

    #[test]
    fn a_feed_is_read_in_the_language_asked_for() {
        let f = parse(json("v1.10", "WinTahoe.exe").as_bytes(), "fr").unwrap();
        assert_eq!((f.version.as_str(), f.installer.size, f.apps.len()), ("1.10", 48, 1));
        assert_eq!(f.changelog.iter().map(|r| r.version.as_str()).collect::<Vec<_>>(), ["1.10", "1.0"], "the newest first");
        assert_eq!((f.changelog[0].title.as_str(), f.changelog[0].fixed.join(",")), ("Bonjour", "x,y".into()));
        assert_eq!(parse(json("1.1", "WinTahoe.exe").as_bytes(), "de").unwrap().changelog[0].title, "Hello");
    }

    #[test]
    fn versions_and_names_that_are_not_plain_are_refused() {
        for v in ["", "1.1/../x", "1.1 ", "latest", "1.1-rc"] {
            assert!(parse(json(v, "WinTahoe.exe").as_bytes(), "fr").is_none(), "{v:?}");
        }
        for n in ["a/b.exe", "..exe", "x.dll", "-o.exe", "C:x.exe"] {
            assert!(parse(json("1.1", n).as_bytes(), "fr").is_none(), "{n:?}");
        }
        assert!(parse(b"<html>404</html>", "fr").is_none());
    }

    #[test]
    fn versions_compare_by_number() {
        assert!(is_newer("1.0", "1.1") && is_newer("1.9", "1.10") && is_newer("1.0", "v2"));
        assert!(!is_newer("1.1", "1.1.0") && !is_newer("1.1", "1.0") && !is_newer("1.0", "x"));
    }
}
