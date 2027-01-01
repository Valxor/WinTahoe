//! The folders at the left: the person's own, then the drives.
use crate::t;
use std::{path::{Path, PathBuf}, ptr::null_mut};
use windows_sys::Win32::{Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW}, System::Com::CoTaskMemFree, UI::Shell::*};

pub(super) struct Place { pub path: PathBuf, pub label: String, pub glyph: &'static str }

fn known(id: &windows_sys::core::GUID) -> Option<PathBuf> {
    unsafe {
        let mut p = null_mut();
        if SHGetKnownFolderPath(id, KF_FLAG_DONT_VERIFY as u32, null_mut(), &mut p) < 0 || p.is_null() { return None; }
        let len = (0..).take_while(|&i| *p.add(i) != 0).count();
        let path = PathBuf::from(String::from_utf16_lossy(std::slice::from_raw_parts(p, len)));
        CoTaskMemFree(p.cast());
        Some(path)
    }
}

pub(super) fn documents() -> PathBuf {
    known(&FOLDERID_Documents).filter(|p| p.is_dir()).or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from)).unwrap_or_else(|| r"C:\".into())
}

/// (the person's folders, the drives).
pub(super) fn all() -> (Vec<Place>, Vec<Place>) {
    let own = [
        (&FOLDERID_Desktop, t!("Рабочий стол", "Desktop", ar: "سطح المكتب", ja: "デスクトップ", pt: "Área de Trabalho", zh: "桌面", es: "Escritorio", fr: "Bureau", tr: "Masaüstü", tw: "桌面", ko: "바탕 화면", uk: "Робочий стіл", de: "Desktop", pl: "Pulpit", cs: "Plocha"), "\u{E7F4}"),
        (&FOLDERID_Downloads, t!("Загрузки", "Downloads", ar: "التنزيلات", ja: "ダウンロード", pt: "Downloads", zh: "下载", es: "Descargas", fr: "Téléchargements", tr: "İndirilenler", tw: "下載", ko: "다운로드", uk: "Завантаження", de: "Downloads", pl: "Pobrane", cs: "Stažené soubory"), "\u{E896}"),
        (&FOLDERID_Documents, t!("Документы", "Documents", ar: "المستندات", ja: "ドキュメント", pt: "Documentos", zh: "文档", es: "Documentos", de: "Dokumente", tr: "Belgeler", tw: "文件", ko: "문서", uk: "Документи", pl: "Dokumenty", cs: "Dokumenty", fr: "Documents"), "\u{E8A5}"),
        (&FOLDERID_Pictures, t!("Изображения", "Pictures", ar: "الصور", ja: "ピクチャ", pt: "Imagens", zh: "图片", es: "Imágenes", de: "Bilder", fr: "Images", tr: "Resimler", tw: "圖片", ko: "사진", uk: "Зображення", pl: "Obrazy", cs: "Obrázky"), "\u{E91B}"),
        (&FOLDERID_Music, t!("Музыка", "Music", ar: "الموسيقى", ja: "ミュージック", pt: "Música", zh: "音乐", es: "Música", de: "Musik", fr: "Musique", tr: "Müzik", tw: "音樂", ko: "음악", uk: "Музика", pl: "Muzyka", cs: "Hudba"), "\u{E8D6}"),
        (&FOLDERID_Videos, t!("Видео", "Videos", ar: "مقاطع الفيديو", ja: "ビデオ", pt: "Vídeos", zh: "视频", es: "Vídeos", fr: "Vidéos", tr: "Videolar", tw: "影片", ko: "동영상", uk: "Відео", de: "Videos", pl: "Wideo", cs: "Videa"), "\u{E714}"),
    ].into_iter().filter_map(|(id, label, glyph)| known(id).filter(|p| p.is_dir()).map(|path| Place { path, label: label.into(), glyph })).collect();
    let mask = unsafe { GetLogicalDrives() };
    let drives = (0..26u8).filter(|i| mask >> i & 1 == 1).map(|i| {
        let root = format!("{}:\\", (b'A' + i) as char);
        let w: Vec<u16> = root.encode_utf16().chain([0]).collect();
        let mut name = [0u16; 64];
        // only a disk in the machine is asked for its name: a network drive or an empty reader would keep us waiting
        if unsafe { GetDriveTypeW(w.as_ptr()) } == 3 { unsafe { GetVolumeInformationW(w.as_ptr(), name.as_mut_ptr(), 64, null_mut(), null_mut(), null_mut(), null_mut(), 0) }; }
        let name = String::from_utf16_lossy(&name[..name.iter().position(|&c| c == 0).unwrap_or(0)]);
        Place { label: if name.is_empty() { root[..2].to_string() } else { format!("{name} ({})", &root[..2]) }, path: root.into(), glyph: "\u{EDA2}" }
    }).collect();
    (own, drives)
}

/// What a folder is called at the top of the window.
pub(super) fn title(p: &Path, places: &[Place]) -> String {
    places.iter().find(|x| x.path == p).map_or_else(|| p.file_name().unwrap_or(p.as_os_str()).to_string_lossy().into_owned(), |x| x.label.clone())
}
