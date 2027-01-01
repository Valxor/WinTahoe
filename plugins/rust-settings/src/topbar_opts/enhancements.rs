//! Shared with the built-in bar settings and rust-explorer. Keep the existing DWORDs and defaults.
use super::sections::{ch, ch_h, sw};
use crate::*;
use winrust_common::reg;

const KEY: &str = r"HKCU\Software\WinRust\Enhancements";
const SWITCHES: [(&str, bool); 8] = [
    ("BlockF1", false),
    ("DragPreviews", false),
    ("SkipExtensionWarning", false),
    ("MixedBySize", false),
    ("PasteText", false),
    ("PasteImage", false),
    ("DetectFormat", true),
    ("RenamePasted", true),
];

struct Choice {
    key: &'static str,
    values: &'static [u32],
    default: usize,
}

const CHOICES: [Choice; 5] = [
    Choice { key: "IndexSizes", values: &[0, 1], default: 0 },
    Choice { key: "FolderDateMode", values: &[0, 1, 2], default: 0 },
    Choice { key: "IndexDates", values: &[0, 1], default: 0 },
    Choice { key: "FolderLimit", values: &[25, 50, 100, 200], default: 2 },
    Choice { key: "FolderCooldown", values: &[10, 30, 60, 120], default: 1 },
];

pub(crate) fn title() -> &'static str {
    t!("Модификации", "Enhancements", es: "Mejoras", ar: "التحسينات", zh: "增强功能", tw: "增強功能", fr: "Améliorations", de: "Erweiterungen", tr: "İyileştirmeler", pl: "Ulepszenia", ja: "拡張機能", pt: "Melhorias", cs: "Vylepšení", ko: "개선 기능", uk: "Покращення")
}

fn save(key: &str, value: u32) {
    if !reg::set_dword(KEY, key, value) {
        let msg = t!("Не удалось сохранить параметр", "Could not save setting", es: "No se pudo guardar el ajuste", ar: "تعذّر حفظ الإعداد", zh: "无法保存设置", tw: "無法儲存設定", fr: "Impossible d’enregistrer le réglage", de: "Einstellung konnte nicht gespeichert werden", tr: "Ayar kaydedilemedi", pl: "Nie udało się zapisać ustawienia", ja: "設定を保存できませんでした", pt: "Não foi possível salvar a configuração", cs: "Nastavení se nepodařilo uložit", ko: "설정을 저장할 수 없습니다", uk: "Не вдалося зберегти параметр");
        unsafe { winrust_common::alert::message_box(std::ptr::null_mut(), wide(msg).as_ptr(), wide(title()).as_ptr(), MB_ICONERROR); }
    } else {
        crate::winder::changed();
    }
}

pub(super) fn flag(id: u8) -> Option<bool> {
    let &(key, default) = SWITCHES.get(id.checked_sub(70)? as usize)?;
    Some(reg::get_dword(KEY, key).map_or(default, |v| v != 0))
}

pub(super) fn toggle(id: u8) {
    if let Some(on) = flag(id) { save(SWITCHES[(id - 70) as usize].0, u32::from(!on)); }
}

fn selected(c: &Choice, value: Option<u32>) -> usize {
    c.values.iter().position(|&n| Some(n) == value).unwrap_or(c.default)
}

fn names(id: u8, c: &Choice) -> Vec<String> {
    match id {
        80 | 82 => vec![t!("Без Everything", "Without Everything", es: "Sin Everything", ar: "دون Everything", zh: "不使用 Everything", tw: "不使用 Everything", fr: "Sans Everything", de: "Ohne Everything", tr: "Everything olmadan", pl: "Bez Everything", ja: "Everything を使用しない", pt: "Sem o Everything", cs: "Bez Everything", ko: "Everything 사용 안 함", uk: "Без Everything").into(),
                        t!("С Everything", "With Everything", es: "Con Everything", ar: "باستخدام Everything", zh: "使用 Everything", tw: "使用 Everything", fr: "Avec Everything", de: "Mit Everything", tr: "Everything ile", pl: "Z Everything", ja: "Everything を使用", pt: "Com o Everything", cs: "S Everything", ko: "Everything 사용", uk: "З Everything").into()],
        81 => vec![t!("Выключено", "Off", es: "Desactivado", ar: "إيقاف", zh: "关", tw: "關閉", fr: "Désactivé", de: "Aus", tr: "Kapalı", pl: "Wył.", ja: "オフ", pt: "Desligado", cs: "Vypnuto", ko: "끄기", uk: "Вимкнено").into(),
                   t!("Только отображение", "Display only", es: "Solo mostrar", ar: "العرض فقط", zh: "仅显示", tw: "僅顯示", fr: "Affichage seul", de: "Nur anzeigen", tr: "Yalnızca göster", pl: "Tylko wyświetlanie", ja: "表示のみ", pt: "Somente exibição", cs: "Jen zobrazit", ko: "표시만", uk: "Лише показувати").into(),
                   t!("Изменение даты", "Write to disk", es: "Escribir en el disco", ar: "الكتابة على القرص", zh: "写入磁盘", tw: "寫入磁碟", fr: "Écrire sur le disque", de: "Auf den Datenträger schreiben", tr: "Diske yaz", pl: "Zapis na dysku", ja: "ディスクに書き込む", pt: "Gravar no disco", cs: "Zapsat na disk", ko: "디스크에 쓰기", uk: "Записувати на диск").into()],
        _ => c.values.iter().map(u32::to_string).collect(),
    }
}

pub(super) fn choices(id: u8) -> (Vec<String>, Option<usize>) {
    let c = &CHOICES[(id - 80) as usize];
    (names(id, c), Some(selected(c, reg::get_dword(KEY, c.key))))
}

pub(super) fn choose(id: u8, i: usize) {
    let c = &CHOICES[(id - 80) as usize];
    if let Some(&v) = c.values.get(i) { save(c.key, v); }
}

fn keys() -> impl Iterator<Item = &'static str> {
    SWITCHES.iter().map(|s| s.0).chain(CHOICES.iter().map(|c| c.key))
}

pub(super) fn reset() -> bool {
    let mut ok = true;
    for key in keys() { ok &= reg::delete_value(KEY, key); }
    ok
}

pub(crate) fn rows() -> Vec<Row> {
    vec![
        Row::Header(t!("Клавиатура и окна", "Keyboard and windows", es: "Teclado y ventanas", ar: "لوحة المفاتيح والنوافذ", zh: "键盘与窗口", tw: "鍵盤與視窗", fr: "Clavier et fenêtres", de: "Tastatur und Fenster", tr: "Klavye ve pencereler", pl: "Klawiatura i okna", ja: "キーボードとウィンドウ", pt: "Teclado e janelas", cs: "Klávesnice a okna", ko: "키보드 및 창", uk: "Клавіатура та вікна").into()),
        sw::<70>(t!("Блокировать одиночную F1", "Block F1 pressed alone", es: "Bloquear F1 pulsada sola", ar: "حظر الضغط على F1 وحده", zh: "屏蔽单独按下的 F1", tw: "封鎖單獨按下的 F1", fr: "Bloquer F1 seule", de: "F1 allein blockieren", tr: "Tek başına F1'i engelle", pl: "Blokuj samo naciśnięcie F1", ja: "F1 単独の押下を無効にする", pt: "Bloquear F1 pressionada sozinha", cs: "Blokovat samotnou klávesu F1", ko: "F1만 누르는 것 차단", uk: "Блокувати натискання самої F1")),
        sw::<71>(t!("Перетаскивать миниатюры окон в группе", "Drag to reorder window previews", es: "Arrastrar para reordenar las vistas previas de ventanas", ar: "اسحب لإعادة ترتيب معاينات النوافذ", zh: "拖动以重新排列窗口预览", tw: "拖曳以重新排列視窗預覽", fr: "Réorganiser les aperçus de fenêtres en les faisant glisser", de: "Fenstervorschauen durch Ziehen anordnen", tr: "Pencere önizlemelerini sürükleyerek sırala", pl: "Zmieniaj kolejność podglądów okien przeciąganiem", ja: "ウィンドウのプレビューをドラッグして並べ替え", pt: "Arrastar para reordenar as visualizações de janelas", cs: "Přetažením měnit pořadí náhledů oken", ko: "끌어서 창 미리 보기 순서 바꾸기", uk: "Перетягувати, щоб змінити порядок ескізів вікон")),
    ]
}

/// The ones only the file manager reads: they stand on the Winder page.
pub(crate) fn winder_rows() -> Vec<Row> {
    vec![
        Row::Header(t!("Переименование", "Rename", es: "Cambiar nombre", ar: "إعادة تسمية", zh: "重命名", tw: "重新命名", fr: "Renommer", de: "Umbenennen", tr: "Yeniden adlandır", pl: "Zmiana nazwy", pt: "Renomear", cs: "Přejmenovat", ko: "이름 바꾸기", uk: "Перейменувати", ja: "名前の変更").into()),
        sw::<72>(t!("Менять расширение без предупреждения", "Skip the file extension warning", es: "Omitir el aviso al cambiar la extensión", ar: "تخطّي تحذير ملحق الملف", zh: "跳过更改扩展名的警告", tw: "略過變更副檔名的警告", fr: "Ne pas avertir au changement d’extension", de: "Warnung zur Dateierweiterung überspringen", tr: "Dosya uzantısı uyarısını atla", pl: "Pomijaj ostrzeżenie o rozszerzeniu pliku", ja: "拡張子変更の警告を表示しない", pt: "Não avisar ao mudar a extensão", cs: "Neupozorňovat na změnu přípony", ko: "파일 확장명 변경 경고 건너뛰기", uk: "Не попереджати про зміну розширення")),
        Row::Header(t!("Размеры папок", "Folder sizes", es: "Tamaño de las carpetas", ar: "أحجام المجلدات", zh: "文件夹大小", tw: "資料夾大小", fr: "Taille des dossiers", de: "Ordnergrößen", tr: "Klasör boyutları", pl: "Rozmiary folderów", ja: "フォルダーのサイズ", pt: "Tamanhos das pastas", cs: "Velikosti složek", ko: "폴더 크기", uk: "Розміри тек").into()),
        ch_h::<80>(t!("Расчёт размеров папок", "Folder size calculation", es: "Cálculo del tamaño de las carpetas", ar: "حساب حجم المجلد", zh: "文件夹大小计算方式", tw: "資料夾大小計算方式", fr: "Calcul de la taille des dossiers", de: "Berechnung der Ordnergrößen", tr: "Klasör boyutu hesaplama", pl: "Obliczanie rozmiaru folderów", ja: "フォルダー サイズの計算", pt: "Cálculo do tamanho das pastas", cs: "Výpočet velikosti složek", ko: "폴더 크기 계산", uk: "Підрахунок розміру тек"),
            t!("Если индекс Everything недоступен, используется обычный расчёт.", "Falls back to normal calculation if Everything is unavailable.", es: "Si Everything no está disponible, se usa el cálculo normal.", ar: "يرجع إلى الحساب العادي إذا كان Everything غير متوفر.", zh: "Everything 不可用时，将使用普通计算方式。", tw: "Everything 無法使用時，會採用一般計算方式。", fr: "Le calcul normal est utilisé si Everything n’est pas disponible.", de: "Ohne Everything wird normal berechnet.", tr: "Everything yoksa normal hesaplama kullanılır.", pl: "Gdy Everything jest niedostępne, używa zwykłego obliczania.", ja: "Everything が使えない場合は通常の計算を行います。", pt: "Usa o cálculo normal se o Everything não estiver disponível.", cs: "Pokud Everything není dostupné, použije se běžný výpočet.", ko: "Everything을 사용할 수 없으면 일반 방식으로 계산합니다.", uk: "Якщо Everything недоступна, використовується звичайний підрахунок.")),
        sw::<73>(t!("Сортировать файлы и папки вместе по размеру", "Sort files and folders together by size", es: "Ordenar archivos y carpetas juntos por tamaño", ar: "فرز الملفات والمجلدات معًا حسب الحجم", zh: "按大小混合排序文件和文件夹", tw: "依大小混合排序檔案與資料夾", fr: "Trier fichiers et dossiers ensemble par taille", de: "Dateien und Ordner gemeinsam nach Größe sortieren", tr: "Dosya ve klasörleri birlikte boyuta göre sırala", pl: "Sortuj pliki i foldery razem według rozmiaru", ja: "ファイルとフォルダーをまとめてサイズ順に並べ替え", pt: "Classificar arquivos e pastas juntos por tamanho", cs: "Řadit soubory a složky společně podle velikosti", ko: "파일과 폴더를 함께 크기순으로 정렬", uk: "Сортувати файли й теки разом за розміром")),
        Row::Header(t!("Даты папок", "Folder dates", es: "Fechas de las carpetas", ar: "تواريخ المجلدات", zh: "文件夹日期", tw: "資料夾日期", fr: "Dates des dossiers", de: "Ordnerdaten", tr: "Klasör tarihleri", pl: "Daty folderów", ja: "フォルダーの日付", pt: "Datas das pastas", cs: "Data složek", ko: "폴더 날짜", uk: "Дати тек").into()),
        ch_h::<81>(t!("Дата папки по последнему файлу", "Newest file date in subtree", es: "Fecha del archivo más reciente de la carpeta", ar: "تاريخ أحدث ملف في الشجرة الفرعية", zh: "子目录中最新文件的日期", tw: "子目錄中最新檔案的日期", fr: "Date du fichier le plus récent du dossier", de: "Datum der neuesten Datei im Ordner", tr: "Klasördeki en yeni dosyanın tarihi", pl: "Data najnowszego pliku w poddrzewie", ja: "サブフォルダー内の最新ファイルの日付", pt: "Data do arquivo mais recente na subárvore", cs: "Datum nejnovějšího souboru v podstromu", ko: "하위 폴더의 최신 파일 날짜", uk: "Дата найновішого файлу в піддереві"),
            t!("Только «Изменение даты» пишет на диск. Отключение не отменяет запись.", "Only Write to disk changes timestamps. Turning it off cannot undo writes.", es: "Solo «Escribir en el disco» cambia las fechas. Desactivarlo no deshace lo ya escrito.", ar: "خيار «الكتابة على القرص» وحده يغيّر الطوابع الزمنية. وإيقافه لا يمكنه التراجع عن الكتابات.", zh: "只有“写入磁盘”会更改时间戳。关闭后无法撤销已写入的日期。", tw: "停用不會還原已寫入的日期。", fr: "Seul « Écrire sur le disque » change les dates. Le désactiver n’annule pas ce qui a été écrit.", de: "Nur „Auf den Datenträger schreiben“ ändert Zeitstempel. Ausschalten macht das nicht rückgängig.", tr: "Zaman damgalarını yalnızca \"Diske yaz\" değiştirir. Kapatmak yazılanları geri almaz.", pl: "Tylko „Zapis na dysku” zmienia znaczniki czasu. Wyłączenie nie cofa zapisów.", ja: "日時を変更するのは「ディスクに書き込む」だけです。オフにしても書き込みは元に戻りません。", pt: "Só \"Gravar no disco\" altera as datas. Desativar não desfaz o que foi gravado.", cs: "Data mění jen „Zapsat na disk“. Vypnutí zápis nevrátí.", ko: "‘디스크에 쓰기’만 시간을 바꿉니다. 끄더라도 이미 쓴 내용은 되돌려지지 않습니다.", uk: "Дати змінює лише «Записувати на диск». Вимкнення не скасовує записаного.")),
        ch_h::<82>(t!("Источник дат папок", "Folder date source", es: "Origen de la fecha de las carpetas", ar: "مصدر تاريخ المجلد", zh: "文件夹日期来源", tw: "資料夾日期來源", fr: "Source de la date des dossiers", de: "Quelle des Ordnerdatums", tr: "Klasör tarihinin kaynağı", pl: "Źródło dat folderów", ja: "フォルダーの日付の取得元", pt: "Origem da data das pastas", cs: "Zdroj data složek", ko: "폴더 날짜 원본", uk: "Джерело дати тек"),
            t!("Для режима «С Everything» нужен доступный индекс.", "With Everything selected, dates require its index.", es: "Con Everything, las fechas necesitan su índice.", ar: "عند تحديد Everything، تتطلب التواريخ فهرسه.", zh: "选择使用 Everything 时，日期需要其索引。", tw: "選用 Everything 時，日期需要其索引。", fr: "Avec Everything, les dates demandent son index.", de: "Mit Everything ist für die Daten dessen Index nötig.", tr: "Everything seçiliyken tarihler için dizini gerekir.", pl: "Po wybraniu Everything daty wymagają jego indeksu.", ja: "Everything を選んだ場合、日付にはそのインデックスが必要です。", pt: "Com Everything selecionado, as datas exigem o índice dele.", cs: "Při volbě Everything vyžadují data jeho index.", ko: "Everything을 선택하면 날짜에 해당 인덱스가 필요합니다.", uk: "Якщо вибрано Everything, для дат потрібен його індекс.")),
        ch::<83>(t!("Обрабатывать, если подпапок меньше", "Process fewer than this many folders", es: "Procesar si hay menos carpetas que este número", ar: "معالجة عدد من المجلدات أقل من هذا", zh: "仅在文件夹数量少于此值时处理", tw: "子資料夾數量少於此值時才處理", fr: "Traiter moins de dossiers que ce nombre", de: "Nur verarbeiten bei weniger Ordnern als", tr: "Bundan az sayıda klasör işle", pl: "Przetwarzaj mniej folderów niż", ja: "処理するフォルダー数の上限 (未満)", pt: "Processar menos pastas do que este número", cs: "Zpracovat méně složek než tento počet", ko: "이 수보다 적은 폴더만 처리", uk: "Обробляти менше тек, ніж це число")),
        ch::<84>(t!("Повторная проверка, с", "Recheck interval, s", es: "Intervalo de comprobación, s", ar: "فترة إعادة التحقق، ث", zh: "重新检查间隔（秒）", tw: "重新檢查間隔（秒）", fr: "Intervalle de vérification, s", de: "Prüfintervall, s", tr: "Yeniden denetleme aralığı, sn", pl: "Odstęp ponownego sprawdzania, s", ja: "再確認の間隔 (秒)", pt: "Intervalo de verificação, s", cs: "Interval kontroly, s", ko: "다시 확인 간격(초)", uk: "Інтервал перевірки, с")),
        Row::Header(t!("Вставка из буфера", "Paste from clipboard", es: "Pegar desde el portapapeles", ar: "اللصق من الحافظة", zh: "从剪贴板粘贴", tw: "從剪貼簿貼上", fr: "Coller depuis le presse-papiers", de: "Aus der Zwischenablage einfügen", tr: "Panodan yapıştır", pl: "Wklejanie ze schowka", ja: "クリップボードから貼り付け", pt: "Colar da área de transferência", cs: "Vložit ze schránky", ko: "클립보드에서 붙여넣기", uk: "Вставити з буфера обміну").into()),
        sw::<74>(t!("Вставлять текст как файл UTF-8", "Paste text as a UTF-8 file", es: "Pegar texto como archivo UTF-8", ar: "لصق النص كملف UTF-8", zh: "将文本粘贴为 UTF-8 文件", tw: "將文字貼上為 UTF-8 檔案", fr: "Coller le texte dans un fichier UTF-8", de: "Text als UTF-8-Datei einfügen", tr: "Metni UTF-8 dosyası olarak yapıştır", pl: "Wklejaj tekst jako plik UTF-8", ja: "テキストを UTF-8 ファイルとして貼り付け", pt: "Colar texto como arquivo UTF-8", cs: "Vkládat text jako soubor UTF-8", ko: "텍스트를 UTF-8 파일로 붙여넣기", uk: "Вставляти текст як файл UTF-8")),
        sw::<75>(t!("Вставлять изображения как PNG", "Paste images as PNG", es: "Pegar imágenes como PNG", ar: "لصق الصور بصيغة PNG", zh: "将图片粘贴为 PNG", tw: "將圖片貼上為 PNG", fr: "Coller les images en PNG", de: "Bilder als PNG einfügen", tr: "Resimleri PNG olarak yapıştır", pl: "Wklejaj obrazy jako PNG", ja: "画像を PNG として貼り付け", pt: "Colar imagens como PNG", cs: "Vkládat obrázky jako PNG", ko: "이미지를 PNG로 붙여넣기", uk: "Вставляти зображення як PNG")),
        sw::<76>(t!("Определять формат вставленного текста", "Detect pasted text format", es: "Detectar el formato del texto pegado", ar: "اكتشاف تنسيق النص الملصق", zh: "检测粘贴文本的格式", tw: "偵測貼上文字的格式", fr: "Détecter le format du texte collé", de: "Format des eingefügten Texts erkennen", tr: "Yapıştırılan metnin biçimini algıla", pl: "Wykrywaj format wklejanego tekstu", ja: "貼り付けたテキストの形式を検出", pt: "Detectar o formato do texto colado", cs: "Rozpoznat formát vloženého textu", ko: "붙여넣은 텍스트 형식 감지", uk: "Визначати формат вставленого тексту")),
        sw::<77>(t!("Переименовывать файл сразу после вставки", "Rename after pasting", es: "Cambiar el nombre después de pegar", ar: "إعادة التسمية بعد اللصق", zh: "粘贴后重命名", tw: "貼上後重新命名", fr: "Renommer après le collage", de: "Nach dem Einfügen umbenennen", tr: "Yapıştırdıktan sonra yeniden adlandır", pl: "Zmieniaj nazwę po wklejeniu", ja: "貼り付け後に名前を変更", pt: "Renomear após colar", cs: "Po vložení přejmenovat", ko: "붙여넣은 후 이름 바꾸기", uk: "Перейменувати після вставлення")),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_round_trip_and_unknown_dates_stay_off() {
        for (i, c) in CHOICES.iter().enumerate() {
            assert_eq!(names(80 + i as u8, c).len(), c.values.len());
            assert_eq!(selected(c, None), c.default);
            assert_eq!(selected(c, Some(u32::MAX)), c.default);
            for (j, &v) in c.values.iter().enumerate() { assert_eq!(selected(c, Some(v)), j); }
        }
        assert_eq!(CHOICES.each_ref().map(|c| c.values[c.default]), [0, 0, 0, 100, 30]);
    }

    #[test]
    fn card_covers_each_setting_once() {
        let mut ids = Vec::new();
        for row in rows().into_iter().chain(winder_rows()) {
            let item = if let Row::Hint(inner, _) = row { *inner } else { row };
            match item {
                Row::Switch(_, _, Op::BarFlag(id)) | Row::Cycle(_, _, Op::BarOpt(id)) => ids.push(id),
                Row::Header(_) => {}
                _ => panic!("unexpected row"),
            }
        }
        ids.sort_unstable();
        assert_eq!(ids, (70..=77).chain(80..=84).collect::<Vec<_>>());
        assert_eq!(keys().collect::<std::collections::HashSet<_>>().len(), ids.len());
    }
}
