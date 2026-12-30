//! Makes and signs what a release of WinTahoe says about itself (common/src/online, src/update).
//!   winrust-sign keygen <public key out>   new key pair; the private key goes to %USERPROFILE%\.wintahoe\update-signing.key
//!   winrust-sign publish <installer exe> <changelog.json> <payload folder> <out folder>
//!                                          update.json, update.json.sig and WinTahoe.exe, the three files of a release
//!   winrust-sign sign <file> <signature out>
//! The private key never goes into the repository. Lose it and installed copies can no longer be updated automatically
//! (they would need a new installer with a new public key): keep a backup somewhere offline.
use ed25519_dalek::{Signer, SigningKey};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{env, fs, path::{Path, PathBuf}, process::exit};
use winrust_common::online;

fn key_path() -> PathBuf {
    env::var_os("WINTAHOE_SIGNING_KEY").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(env::var_os("USERPROFILE").unwrap_or_default()).join(r".wintahoe\update-signing.key"))
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn fail(m: &str) -> ! {
    eprintln!("winrust-sign: {m}");
    exit(1)
}

fn load_from_hex(raw: &str) -> Result<SigningKey, String> {
    let s = raw.trim();
    if s.len() != 64 {
        return Err("the key must be 64 hex characters".into());
    }
    let b: Vec<u8> = (0..64).step_by(2).filter_map(|i| s.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok())).collect();
    let arr: [u8; 32] = b.try_into().map_err(|_| "the key file is damaged".to_string())?;
    Ok(SigningKey::from_bytes(&arr))
}

fn sign_with_expected_pub(raw_key: &str, data: &[u8], expected_pub: &str) -> Result<String, String> {
    let key = load_from_hex(raw_key)?;
    let want_pub = expected_pub.trim().to_ascii_lowercase();
    let got_pub = hex(key.verifying_key().as_bytes());
    if want_pub.len() != 64 || got_pub != want_pub {
        return Err("signing key does not match the committed public key".into());
    }
    Ok(hex(&key.sign(data).to_bytes()) + "\n")
}

fn load() -> SigningKey {
    let p = key_path();
    let s = fs::read_to_string(&p).unwrap_or_else(|e| fail(&format!("{}: {e}", p.display())));
    load_from_hex(&s).unwrap_or_else(|e| fail(&e))
}

/// `update.json`: the version is the newest one of the changelog.
fn feed(installer: &[u8], changelog: &str, apps: &[(String, Vec<u8>)]) -> Result<(String, String), String> {
    let log: Value = serde_json::from_str(changelog.trim_start_matches('\u{feff}')).map_err(|e| format!("changelog: {e}"))?;
    let releases = online::changelog(&log, "en");
    let said = log.get("versions").unwrap_or(&log).as_array().map_or(0, Vec::len);
    if releases.len() != said {
        return Err(format!("changelog: {} of {said} entries have no version like \"1.2\"", said - releases.len()));
    }
    let version = releases.first().ok_or("changelog: no version in it")?.version.clone();
    let file = |name: &str, b: &[u8]| json!({"name": name, "size": b.len(), "sha256": hex(&Sha256::digest(b))});
    let out = json!({
        "format": 1,
        "version": version,
        "installer": file("WinTahoe.exe", installer),
        "apps": apps.iter().map(|(n, b)| file(n, b)).collect::<Vec<_>>(),
        "changelog": log.get("versions").unwrap_or(&log),
    });
    let text = serde_json::to_string_pretty(&out).map_err(|e| e.to_string())? + "\n";
    online::parse(text.as_bytes(), "en").ok_or("the installer would not read this update.json")?;
    Ok((version, text))
}

/// Whether the installer has this very program inside.
fn carries(exe: &[u8], app: &[u8]) -> bool {
    // programs begin alike: the whole of it is compared wherever its middle is found
    let at = app.len() / 2;
    let probe = &app[at..(at + 32).min(app.len())];
    exe.windows(probe.len().max(1)).enumerate().any(|(i, w)| w == probe && i >= at && exe.get(i - at..i - at + app.len()) == Some(app))
}

fn publish(installer: &str, changelog: &str, payload: &str, out: &str) -> Result<String, String> {
    let read = |p: &Path| fs::read(p).map_err(|e| format!("{}: {e}", p.display()));
    let (exe, log) = (read(Path::new(installer))?, String::from_utf8(read(Path::new(changelog))?).map_err(|_| "changelog: not UTF-8")?);
    let mut apps = vec![];
    for e in fs::read_dir(payload).map_err(|e| format!("{payload}: {e}"))?.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.ends_with(".exe") {
            let bytes = read(&e.path())?;
            if !carries(&exe, &bytes) {
                return Err(format!("{name} is not in {installer}: build the installer again"));
            }
            apps.push((name, bytes));
        }
    }
    apps.sort_by(|a, b| a.0.cmp(&b.0));
    let (version, text) = feed(&exe, &log, &apps)?;
    // the version is also written in the programs: an installer of another version would offer itself for ever
    if version != winrust_common::install::PRODUCT_VERSION {
        return Err(format!("the changelog begins with {version}, but the programs were built as {}: change PRODUCT_VERSION and build again", winrust_common::install::PRODUCT_VERSION));
    }
    let out = Path::new(out);
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let put = |name: &str, b: &[u8]| fs::write(out.join(name), b).map_err(|e| format!("{name}: {e}"));
    put(online::FEED, text.as_bytes())?;
    put(online::SIGNATURE, format!("{}\n", hex(&load().sign(text.as_bytes()).to_bytes())).as_bytes())?;
    put("WinTahoe.exe", &exe)?;
    Ok(version)
}

fn main() {
    let a: Vec<String> = env::args().skip(1).collect();
    match a.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["keygen", out] => {
            let p = key_path();
            if p.exists() {
                fail(&format!("{} already exists: refusing to replace a key that installed copies trust", p.display()));
            }
            let mut seed = [0u8; 32];
            getrandom::getrandom(&mut seed).unwrap_or_else(|e| fail(&e.to_string()));
            let k = SigningKey::from_bytes(&seed);
            fs::create_dir_all(p.parent().unwrap()).unwrap_or_else(|e| fail(&e.to_string()));
            fs::write(&p, hex(&seed)).unwrap_or_else(|e| fail(&e.to_string()));
            fs::write(out, hex(k.verifying_key().as_bytes()) + "\n").unwrap_or_else(|e| fail(&e.to_string()));
            println!("private key: {} (back it up offline)\npublic key: {out}", p.display());
        }
        ["publish", installer, changelog, payload, out] => match publish(installer, changelog, payload, out) {
            Ok(v) => println!("{v}"),
            Err(e) => fail(&e),
        },
        ["sign", file, out] => {
            let data = fs::read(file).unwrap_or_else(|e| fail(&format!("{file}: {e}")));
            fs::write(out, hex(&load().sign(&data).to_bytes()) + "\n").unwrap_or_else(|e| fail(&e.to_string()));
        }
        ["sign-env", var, file, out, pub_file] => {
            let raw = env::var(var).unwrap_or_else(|_| fail(&format!("environment variable {var} is not set")));
            let want_pub = fs::read_to_string(pub_file).unwrap_or_else(|e| fail(&format!("{pub_file}: {e}")));
            let data = fs::read(file).unwrap_or_else(|e| fail(&format!("{file}: {e}")));
            let sig = sign_with_expected_pub(&raw, &data, &want_pub).unwrap_or_else(|e| fail(&e));
            fs::write(out, sig).unwrap_or_else(|e| fail(&e.to_string()));
        }
        _ => fail("usage: winrust-sign keygen <public key out> | publish <installer> <changelog.json> <payload folder> <out folder> | sign <file> <signature out> | sign-env <env var> <file> <signature out> <public key file>"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signature, Verifier};

    #[test]
    fn sign_env_verifies_matching_public_key_and_rejects_mismatch_or_bad_hex() {
        let sk = SigningKey::from_bytes(&[7u8; 32]);
        let sk_hex = hex(&[7u8; 32]);
        let pk_hex = hex(sk.verifying_key().as_bytes());
        let other_pk = hex(SigningKey::from_bytes(&[9u8; 32]).verifying_key().as_bytes());

        let sig_hex = sign_with_expected_pub(&sk_hex, b"manifest-body", &pk_hex).unwrap();
        let sig_bytes: [u8; 64] = (0..64).map(|i| u8::from_str_radix(&sig_hex[i * 2..i * 2 + 2], 16).unwrap()).collect::<Vec<_>>().try_into().unwrap();
        assert!(sk.verifying_key().verify(b"manifest-body", &Signature::from_bytes(&sig_bytes)).is_ok());

        assert!(sign_with_expected_pub(&sk_hex, b"manifest-body", &other_pk).is_err());
        assert!(sign_with_expected_pub(&sk_hex, b"manifest-body", "").is_err());
        assert!(sign_with_expected_pub("not-hex", b"manifest-body", &pk_hex).is_err());
    }

    #[test]
    fn a_feed_carries_the_newest_version_and_the_whole_changelog() {
        let log = r#"{"versions":[{"version":"1.0","new":["a"]},{"version":"1.1","fixed":["b"]}]}"#;
        let (v, text) = feed(b"exe", log, &[("topbar.exe".into(), b"bar".to_vec())]).unwrap();
        let f = online::parse(text.as_bytes(), "fr").unwrap();
        assert_eq!((v.as_str(), f.version.as_str(), f.changelog.len(), f.apps[0].name.as_str(), f.installer.size), ("1.1", "1.1", 2, "topbar.exe", 3));
        assert!(feed(b"exe", r#"{"versions":[]}"#, &[]).is_err());
        assert!(feed(b"exe", r#"{"versions":[{"version":"soon"}]}"#, &[]).is_err());
        assert!(carries(b"..program..", b"program") && !carries(b"..progrbm..", b"program"));
        assert!(feed(b"exe", "{", &[]).unwrap_err().starts_with("changelog"));
    }
}
