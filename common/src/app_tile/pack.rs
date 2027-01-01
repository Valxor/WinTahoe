//! Icons drawn for macOS that stand in for those of well-known programs. WinTahoe brings one for each of `KNOWN`, as a resource
//! of the bar (`plugins/topbar/icons/apps`, where they come from: its CREDITS.txt), and more in bundle.rs. The user's own files go first:
//! `%ProgramData%\WinRust\app-icons\<name>.png`, any size with a transparent ground. `<name>` is one of `KNOWN`, or a program
//! as it is called itself: `gimp.png` is for a shortcut "GIMP" and for `gimp.exe`.
use std::{collections::HashMap, ffi::c_void, path::Path, ptr::null_mut, sync::{Arc, LazyLock, Mutex}};
use windows_sys::Win32::{Foundation::RECT, Graphics::GdiPlus::*, UI::Shell::SHCreateMemStream};

/// The resource number of the first of `KNOWN` in the bar, the others follow in order. The same as in its app.rc (a test compares).
const FIRST: usize = 500;

/// What a program is called: its shortcut, its file, the start of its id in the Apps folder. New ones go at the end.
const KNOWN: [(&str, &[&str]); 142] = [
    ("chrome", &["google chrome"]), ("firefox", &["mozilla firefox", "firefox private browsing", "navigation privée de firefox"]), ("opera", &["opera browser", "navigateur opera"]),
    ("opera-gx", &["opera gx", "opera gx browser", "navigateur opera gx"]), ("brave", &["brave browser"]), ("vivaldi", &[]), ("tor", &["tor browser"]),
    ("zen", &["zen browser"]), ("arc", &["thebrowsercompany.arc_"]), ("duckduckgo", &["duckduckgo.desktopbrowser_"]), ("edge", &["msedge", "microsoft edge"]),
    ("discord", &["com.squirrel.discord.discord"]), ("telegram", &["telegram desktop", "telegrammessengerllp.telegramdesktop_"]), ("whatsapp", &["whatsapp.root", "5319275a.whatsappdesktop_"]),
    ("signal", &[]), ("slack", &["com.tinyspeck.slackdesktop_"]), ("skype", &["microsoft.skypeapp_"]), ("zoom", &["zoom workplace"]),
    ("teams", &["ms-teams", "microsoft teams", "msteams_"]), ("messenger", &["facebook.317180b0bb486_"]),
    ("vscode", &["code", "visual studio code", "microsoft.visualstudiocode"]), ("visual-studio", &["devenv", "visual studio", "visual studio 2022", "visual studio 2026"]),
    ("github", &["githubdesktop", "github desktop"]), ("git", &["git-bash", "git bash", "git-gui", "git gui", "git cmd", "git-cmd"]), ("docker", &["docker desktop"]), ("postman", &[]),
    ("unity", &[]), ("unity-hub", &["unity hub", "unitytechnologies.unityhub_"]), ("unreal", &["unrealeditor", "unreal engine"]), ("android-studio", &["studio64", "android studio"]),
    ("intellij", &["idea64", "intellij idea", "intellij idea community edition"]), ("pycharm", &["pycharm64", "pycharm community edition"]),
    ("sublime", &["sublime_text", "sublime text"]), ("python", &["pythonw", "idle"]), ("filezilla", &["filezilla client"]), ("virtualbox", &["oracle virtualbox", "oracle vm virtualbox"]),
    ("nodejs", &["node", "node.js"]), ("cursor", &[]), ("notepad++", &[]),
    ("spotify", &["spotifyab.spotifymusic_"]), ("vlc", &["vlc media player", "vlc media player skinned"]), ("obs", &["obs64", "obs studio", "obs studio (64bit)"]), ("audacity", &[]),
    ("blender", &["blender-launcher"]), ("gimp", &["gimp-3", "gimp-2.10"]), ("krita", &[]), ("inkscape", &[]), ("photoshop", &["adobe photoshop"]), ("illustrator", &["adobe illustrator"]),
    ("premiere", &["adobe premiere pro"]), ("after-effects", &["afterfx", "adobe after effects"]), ("acrobat", &["acrord32", "adobe acrobat", "adobe acrobat reader"]),
    ("creative-cloud", &["creative cloud", "adobe creative cloud"]), ("resolve", &["davinci resolve"]), ("capcut", &[]), ("canva", &[]), ("figma", &["figma agent"]),
    ("deezer", &["deezer.62021768415af_"]), ("1password", &[]), ("twitch", &[]),
    ("steam", &[]), ("epic", &["epicgameslauncher", "epic games launcher"]), ("battle-net", &["battle.net", "battle.net launcher"]), ("ea", &["eadesktop", "ealauncher", "ea app"]),
    ("ubisoft", &["ubisoftconnect", "upc", "ubisoft connect"]), ("gog", &["galaxyclient", "gog galaxy"]), ("minecraft", &["minecraftlauncher", "minecraft launcher", "microsoft.4297127d64ec6_"]),
    ("roblox", &["robloxplayerbeta", "roblox player"]), ("xbox", &["xboxpcapp", "microsoft.gamingapp_"]), ("rockstar", &["rockstar games launcher"]),
    ("lol", &["leagueclient", "league of legends"]), ("nvidia", &["nvidia app", "nvidia geforce now", "geforcenow", "geforce now", "geforce experience", "nvidia control panel", "nvidiacorp.nvidiacontrolpanel_"]), ("curseforge", &[]),
    ("word", &["winword", "microsoft word"]), ("excel", &["microsoft excel"]), ("powerpoint", &["powerpnt", "microsoft powerpoint"]), ("outlook", &["olk", "microsoft outlook", "microsoft.outlookforwindows_"]),
    ("onenote", &["microsoft onenote"]), ("onedrive", &["microsoft onedrive"]), ("store", &["microsoft store", "microsoft.windowsstore_"]),
    ("libreoffice", &["soffice"]), ("thunderbird", &["mozilla thunderbird"]),
    ("7zip", &["7zfm", "7-zip file manager"]), ("winrar", &[]), ("teamviewer", &[]), ("anydesk", &[]), ("parsec", &["parsecd"]), ("claude", &["claude_"]), ("chatgpt", &["openai.chatgpt-desktop_"]),
    ("hp-smart", &["hp smart", "ad2f1837.hpprintercontrol_"]), ("visual-studio-installer", &["visual studio installer", "vs_installer"]),
    ("ccleaner", &["ccleaner64", "piriform.ccleaner_"]), ("malwarebytes", &["mbam"]), ("logitech-g-hub", &["lghub", "logitech g hub"]),
    ("tiktok", &["bytedancepte.ltd.tiktok_"]), ("bluestacks", &["hd-player", "bluestacks 5", "bluestacks x"]),
    ("amazon-music", &["amazon music", "amazonmobilellc.amazonmusic_"]), ("itunes", &["appleinc.itunes_"]),
    ("playstation", &["remoteplay", "ps remote play", "playstation plus"]), ("lunar-client", &["lunar client", "lunarclient"]),
    ("trello", &["45273liamforsyth.pawsfortrello_"]), ("miro", &[]), ("lightroom", &["adobe lightroom"]),
    ("lightroom-classic", &["lightroom classic", "adobe lightroom classic"]), ("indesign", &["adobe indesign"]), ("audition", &["adobe audition"]),
    ("bridge", &["adobe bridge"]), ("xd", &["adobe xd", "adobe.cc.xd_"]), ("media-encoder", &["media encoder", "adobe media encoder"]),
    ("access", &["msaccess", "microsoft access"]), ("to-do", &["microsoft to do", "to do", "microsoft.todos_"]),
    ("publisher", &["mspub", "microsoft publisher"]), ("defender", &["microsoft defender", "microsoft.6365217ce6eb4_"]),
    ("fl-studio", &["fl64", "fl studio", "fl studio 21", "fl studio 2024", "fl studio 2025"]),
    ("ableton-live", &["ableton live", "ableton live 11 suite", "ableton live 12 suite"]), ("affinity", &[]),
    ("affinity-designer", &["affinity designer", "affinity designer 2"]), ("affinity-photo", &["affinity photo", "affinity photo 2"]),
    ("sketchup", &[]), ("autocad", &["acad"]), ("expressvpn", &[]), ("cyberghost", &["cyberghost vpn", "cyberghost 8"]),
    ("avast", &["avastui", "avast free antivirus", "avast antivirus"]), ("facebook", &["facebook.facebook_"]), ("pinterest", &[]), ("snapchat", &[]),
    ("gemini", &["google gemini"]), ("grok", &[]), ("grammarly", &["grammarly.desktop", "grammarly for windows"]), ("deepl", &[]), ("shazam", &[]),
    ("asana", &[]), ("kindle", &["kindle for pc", "amazon kindle"]), ("solidworks", &["sldworks"]), ("coreldraw", &["coreldrw"]), ("zbrush", &[]),
    ("houdini", &["houdinifx"]), ("rhino", &["rhino 7", "rhino 8"]), ("fusion", &["fusion360", "autodesk fusion", "autodesk fusion 360"]),
    ("anaconda", &["anaconda-navigator", "anaconda navigator"]), ("riot", &["riotclientservices", "riot client", "riotclientux"]),
    ("valorant", &["valorant-win64-shipping"]),
];

/// The name of a program as its file gives it: no folder, no ending, lower case.
fn plain(path: &str) -> String {
    let p = path.trim().trim_matches('"').to_lowercase();
    // an id of the Apps folder: of a package, or "{a known folder}\\VLC\\vlc.exe"
    if let Some(id) = p.strip_prefix(r"shell:appsfolder\").filter(|id| !id.contains('\\')) { return id.to_string(); }
    let file = p.rsplit(['\\', '/']).next().unwrap_or_default();
    [".lnk", ".exe", ".url", ".appref-ms"].iter().find_map(|e| file.strip_suffix(e)).unwrap_or(file).trim().to_string()
}

/// The files that may hold the picture of `path`, the better one first, without their ending.
fn names(path: &str) -> Vec<String> { named(plain(path)) }

/// Everything `KNOWN` answers to.
#[cfg(test)]
pub(super) fn known_names() -> impl Iterator<Item = &'static str> { KNOWN.iter().flat_map(|(id, more)| std::iter::once(*id).chain(more.iter().copied())) }

/// The place in `KNOWN` of a program called `name`.
fn known(name: &str) -> Option<usize> {
    KNOWN.iter().position(|(id, more)| *id == name || more.iter().any(|m| if m.ends_with('_') { name.starts_with(m) } else { name == *m }))
}

fn named(name: String) -> Vec<String> {
    let mut out: Vec<String> = known(&name).map(|k| KNOWN[k].0.to_string()).into_iter().collect();
    if !name.is_empty() && !name.contains([':', '*', '?', '!', '|', '<', '>', '"']) && !out.contains(&name) { out.push(name); }
    out
}

const ARGB: i32 = 0x0026_200A; // PixelFormat32bppARGB

pub(super) struct Art { pub px: Vec<u32>, pub w: i32, pub h: i32 }

/// File name without its ending -> the picture; None: not read yet. Empty while there is no folder.
type Pack = HashMap<String, Option<Arc<Art>>>;
static PACK: LazyLock<Mutex<Option<Pack>>> = LazyLock::new(|| Mutex::new(None));

/// The pictures among the resources of the bar, by their number.
static BUILT_IN: Mutex<Option<HashMap<usize, Option<Arc<Art>>>>> = Mutex::new(None);

/// Looks into the folder anew the next time.
pub(crate) fn forget() {
    *PACK.lock().unwrap_or_else(|e| e.into_inner()) = None;
    super::bundle::forget();
}

fn listed() -> Pack {
    let Some(dir) = crate::style::data_dir() else { return Pack::new() };
    std::fs::read_dir(dir.join("app-icons")).into_iter().flatten().flatten()
        .filter_map(|f| f.file_name().to_string_lossy().to_lowercase().strip_suffix(".png").map(|n| (n.to_string(), None))).collect()
}

fn art(names: Vec<String>) -> Option<Arc<Art>> {
    let mut pack = PACK.lock().unwrap_or_else(|e| e.into_inner());
    let pack = pack.get_or_insert_with(listed);
    if pack.is_empty() { return None; }
    let name = names.into_iter().find(|n| pack.contains_key(n))?;
    if let Some(Some(a)) = pack.get(&name) { return Some(a.clone()); }
    match read(&crate::style::data_dir()?.join("app-icons").join(format!("{name}.png"))) {
        Some(a) => { let a = Arc::new(a); pack.insert(name, Some(a.clone())); Some(a) }
        None => { pack.remove(&name); None } // no picture: not asked again
    }
}

/// A picture file as straight pixels.
fn read(file: &Path) -> Option<Art> { decode(&std::fs::read(file).ok()?) }

/// The same for what such a file holds.
pub(super) fn decode(file: &[u8]) -> Option<Art> {
    let _plus = crate::shape::Plus::start();
    unsafe {
        let stream = SHCreateMemStream(file.as_ptr(), u32::try_from(file.len()).ok()?);
        if stream.is_null() { return None; }
        let mut b: *mut GpBitmap = null_mut();
        let out = if GdipCreateBitmapFromStream(stream, &mut b) == 0 && !b.is_null() { pixels(b) } else { None };
        if !b.is_null() { GdipDisposeImage(b.cast()); } // it reads from the stream until then
        let table = *stream.cast::<*const [unsafe extern "system" fn(*mut c_void) -> u32; 3]>();
        ((*table)[2])(stream); // IUnknown::Release
        out
    }
}

unsafe fn pixels(b: *mut GpBitmap) -> Option<Art> {
    unsafe {
        let (mut w, mut h) = (0u32, 0u32);
        GdipGetImageWidth(b.cast(), &mut w);
        GdipGetImageHeight(b.cast(), &mut h);
        if !(16..=2048).contains(&w) || !(16..=2048).contains(&h) { return None; }
        let mut px = vec![0u32; (w * h) as usize];
        let mut data = BitmapData { Width: w, Height: h, Stride: w as i32 * 4, PixelFormat: ARGB, Scan0: px.as_mut_ptr().cast(), Reserved: 0 };
        let all = RECT { left: 0, top: 0, right: w as i32, bottom: h as i32 };
        let mode = (ImageLockModeRead | ImageLockModeUserInputBuf) as u32;
        if GdipBitmapLockBits(b, (&raw const all).cast(), mode, ARGB, &mut data) != 0 { return None; }
        GdipBitmapUnlockBits(b, &mut data);
        Some(Art { px, w: w as i32, h: h as i32 })
    }
}

/// The picture `n` px wide: the shape fills it, the air and the shadow a Mac icon has around it are left out.
fn fitted(a: &Art, n: i32) -> Option<Vec<u32>> {
    let p = super::Picture { px: &a.px, w: a.w, h: a.h };
    let solid: Vec<(i32, i32)> = a.px.iter().enumerate().filter(|(_, p)| **p >> 24 > 216).map(|(i, _)| (i as i32 % a.w, i as i32 / a.w)).collect();
    let (l, r) = (solid.iter().map(|p| p.0).min()?, solid.iter().map(|p| p.0).max()? + 1);
    let (t, b) = (solid.first()?.1, solid.last()?.1 + 1);
    let step = (r - l).max(b - t) as f32 / n as f32;
    let (cx, cy, half) = ((l + r) as f32 / 2.0, (t + b) as f32 / 2.0, n as f32 / 2.0);
    Some((0..n * n).map(|i| {
        let (x, y) = ((i % n) as f32 + 0.5 - half, (i / n) as f32 + 0.5 - half);
        super::close(p.sample(cx + x * step, cy + y * step, step))
    }).collect())
}

fn built_in(number: usize) -> Option<Arc<Art>> {
    let mut all = BUILT_IN.lock().unwrap_or_else(|e| e.into_inner());
    all.get_or_insert_with(HashMap::new).entry(number)
        .or_insert_with(|| super::tools::picture(number).map(|(px, w, h)| Arc::new(Art { px, w, h }))).clone()
}

/// The macOS icon of the program, shortcut or Apps folder entry `path`, `n` px wide, straight pixels: from the user's folder,
/// else the one WinTahoe brings for it or for a tool of Windows. None: there is none.
pub fn drawn(path: &str, n: i32) -> Option<Vec<u32>> { drawn_named(path, "", n) }

/// The same for one that is called `name` where it is shown: the id of an app may say nothing ("44B3A85CBA2FA47E").
pub fn drawn_named(path: &str, name: &str, n: i32) -> Option<Vec<u32>> {
    let link = |p: &str| [".lnk", ".url"].iter().any(|e| p.ends_with(e));
    if n <= 0 || !(super::is_app(path) || link(&path.to_ascii_lowercase())) { return None; } // a folder may be called "Unity"
    let name = name.trim().to_lowercase();
    let short = name.split(" (").next().unwrap_or_default().to_string(); // "IDLE (Python 3.10 64-bit)"
    let a = art(names(path)).or_else(|| art(named(name.clone()))).or_else(|| art(named(short.clone())))
        .or_else(|| {
            let called = [plain(path), name, short];
            called.iter().find_map(|n| known(n)).and_then(|k| built_in(FIRST + k))
                .or_else(|| super::tools::tool_of(path).and_then(|t| built_in(super::tools::FIRST + t as usize)))
                .or_else(|| called.iter().find_map(|n| super::bundle::of(n)))
        })?;
    fitted(&a, n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_are_known_by_shortcut_file_and_id() {
        for (path, id) in [(r"C:\Program Files\Google\Chrome\Application\chrome.exe", "chrome"), (r"C:\Start\Google Chrome.lnk", "chrome"), (r"C:\VS\Code.exe", "vscode"),
            (r"C:\Start\Visual Studio Code.lnk", "vscode"), (r"shell:AppsFolder\SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify", "spotify"), (r"C:\Start\Discord.lnk", "discord"),
            (r"shell:AppsFolder\{6D809377-6AF0-444B-8957-A3773F02200E}\VideoLAN\VLC\vlc.exe", "vlc"), (r"shell:AppsFolder\com.squirrel.Discord.Discord", "discord")] {
            assert_eq!(names(path)[0], id, "{path}");
        }
        assert_eq!(names(r"C:\Games\Starvoid.exe"), ["starvoid"]);
        assert_eq!(names(r"C:\Start\Uninstall Discord.lnk"), ["uninstall discord"]);
        assert!(names(r"shell:AppsFolder\Some.App_1!App").is_empty() && names("").is_empty());
    }

    #[test]
    fn every_known_program_has_its_picture_in_the_bar() {
        let rc = include_str!("../../../plugins/topbar/app.rc");
        for (i, (id, _)) in KNOWN.iter().enumerate() {
            assert!(rc.contains(&format!("{} ICON \"icons/apps/{id}.ico\"", FIRST + i)), "{id}");
        }
        assert!(super::super::tools::FIRST + (super::super::tools::Tool::Player as usize) < FIRST);
        assert_eq!(known("hp smart").map(|k| KNOWN[k].0), Some("hp-smart"));
    }

    #[test]
    fn no_name_is_listed_twice() {
        let mut all: Vec<&str> = known_names().collect();
        let n = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), n);
    }

    #[test]
    fn the_air_and_the_shadow_around_an_icon_go() {
        let px = (0..64 * 64).map(|i| match ((i % 64 - 32i32).abs().max((i / 64 - 32i32).abs()), i) { (0..=20, _) => 0xFF20_80F0, (21..=26, _) => 0x4000_0000, _ => 0 }).collect();
        let t = fitted(&Art { px, w: 64, h: 64 }, 32).unwrap();
        assert!(t[5 * 32 + 1] == 0xFF20_80F0 && t[30 * 32 + 30] >> 24 > 240, "{:x} {:x}", t[5 * 32 + 1], t[30 * 32 + 30]);
        assert!(fitted(&Art { px: vec![0; 256], w: 16, h: 16 }, 8).is_none());
    }
}
