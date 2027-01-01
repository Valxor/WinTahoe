//! What the window says.
use super::Mode;
use crate::{t, tf};

pub(super) fn title(m: Mode) -> &'static str {
    match m { Mode::Folder => t!("Выбор папки", "Choose a folder", ar: "اختيار مجلد", ja: "フォルダーを選択", pt: "Escolher uma pasta", zh: "选择文件夹", es: "Elegir una carpeta", de: "Ordner auswählen", fr: "Choisir un dossier", tr: "Klasör seç", tw: "選擇資料夾", ko: "폴더 선택", uk: "Вибір теки", pl: "Wybierz folder", cs: "Vybrat složku"), m => action(m) }
}

pub(super) fn action(m: Mode) -> &'static str {
    match m {
        Mode::Open => t!("Открыть", "Open", ar: "فتح", ja: "開く", pt: "Abrir", zh: "打开", es: "Abrir", tw: "開啟", uk: "Відкрити", de: "Öffnen", pl: "Otwórz", cs: "Otevřít", fr: "Ouvrir", tr: "Aç", ko: "열기"),
        Mode::Save => t!("Сохранить", "Save", ar: "حفظ", ja: "保存", pt: "Salvar", zh: "保存", es: "Guardar", tw: "儲存", uk: "Зберегти", fr: "Enregistrer", de: "Speichern", tr: "Kaydet", pl: "Zapisz", cs: "Uložit", ko: "저장"),
        Mode::Folder => t!("Выбрать", "Choose", ar: "اختيار", ja: "選択", pt: "Escolher", zh: "选择", es: "Elegir", tw: "選擇", uk: "Вибрати", fr: "Choisir", de: "Auswählen", tr: "Seç", pl: "Wybierz", cs: "Vybrat", ko: "선택"),
    }
}

pub(super) fn name() -> &'static str { t!("Имя", "Name", ar: "الاسم", ja: "名前", pt: "Nome", zh: "名称", es: "Nombre", fr: "Nom", tr: "Ad", tw: "名稱", ko: "이름", uk: "Ім'я", de: "Name", pl: "Nazwa", cs: "Název") }
pub(super) fn date() -> &'static str { t!("Дата изменения", "Date modified", ar: "تاريخ التعديل", ja: "更新日時", pt: "Data de modificação", zh: "修改日期", es: "Fecha de modificación", de: "Änderungsdatum", fr: "Date de modification", tr: "Değiştirilme tarihi", tw: "修改日期", uk: "Дата змінення", pl: "Data modyfikacji", ko: "수정한 날짜", cs: "Datum změny") }
pub(super) fn size() -> &'static str { t!("Размер", "Size", ar: "الحجم", ja: "サイズ", pt: "Tamanho", zh: "大小", es: "Tamaño", de: "Größe", fr: "Taille", tr: "Boyut", tw: "大小", ko: "크기", uk: "Розмір", pl: "Rozmiar", cs: "Velikost") }
pub(super) fn new_folder() -> &'static str { t!("Новая папка", "New folder", ar: "مجلد جديد", ja: "新しいフォルダー", pt: "Nova pasta", zh: "新建文件夹", es: "Nueva carpeta", de: "Neuer Ordner", fr: "Nouveau dossier", tr: "Yeni klasör", tw: "新增資料夾", ko: "새 폴더", uk: "Нова тека", pl: "Nowy folder", cs: "Nová složka") }
pub(super) fn empty() -> &'static str { t!("Эта папка пуста", "This folder is empty", ar: "هذا المجلد فارغ", ja: "このフォルダーは空です", pt: "Esta pasta está vazia", zh: "此文件夹为空", es: "Esta carpeta está vacía", de: "Dieser Ordner ist leer", fr: "Ce dossier est vide", tr: "Bu klasör boş", tw: "此資料夾是空的", ko: "이 폴더는 비어 있습니다", uk: "Ця тека порожня", pl: "Ten folder jest pusty", cs: "Tato složka je prázdná") }
pub(super) fn nothing() -> &'static str { t!("Ничего не найдено", "Nothing found", ar: "لم يُعثر على شيء", ja: "見つかりませんでした", pt: "Nada encontrado", zh: "未找到任何内容", es: "No se encontró nada", de: "Nichts gefunden", fr: "Aucun résultat", tr: "Hiçbir şey bulunamadı", tw: "找不到任何項目", ko: "찾은 항목 없음", uk: "Нічого не знайдено", pl: "Nic nie znaleziono", cs: "Nic nenalezeno") }
pub(super) fn bad_name() -> &'static str { t!("Такое имя нельзя использовать.", "That name cannot be used.", ar: "لا يمكن استخدام هذا الاسم.", ja: "この名前は使用できません。", pt: "Este nome não pode ser usado.", zh: "无法使用该名称。", es: "No se puede usar ese nombre.", de: "Dieser Name kann nicht verwendet werden.", fr: "Ce nom ne peut pas être utilisé.", tr: "Bu ad kullanılamaz.", tw: "無法使用該名稱。", ko: "이 이름은 사용할 수 없습니다.", uk: "Цю назву не можна використати.", pl: "Nie można użyć tej nazwy.", cs: "Tento název nelze použít.") }

pub(super) fn exists(name: &str) -> String {
    tf!("«{}» уже существует. Заменить?", "“{}” already exists. Do you want to replace it?", ar: "«{}» موجود بالفعل. هل تريد استبداله؟", ja: "「{}」は既に存在します。置き換えますか?", pt: "“{}” já existe. Deseja substituí-lo?", zh: "“{}”已存在。要替换它吗？", es: "«{}» ya existe. ¿Quieres reemplazarlo?", de: "„{}“ ist bereits vorhanden. Möchten Sie es ersetzen?", fr: "« {} » existe déjà. Voulez-vous le remplacer ?", tr: "“{}” zaten var. Değiştirmek ister misiniz?", tw: "「{}」已存在。要取代它嗎？", ko: "‘{}’이(가) 이미 있습니다. 바꾸시겠습니까?", uk: "«{}» уже існує. Замінити?", pl: "„{}” już istnieje. Czy chcesz go zastąpić?", cs: "„{}“ již existuje. Chcete jej nahradit?", name)
}

pub(super) fn lost() -> &'static str { t!("Прежнее содержимое файла будет потеряно.", "What the file holds now will be lost.", ar: "سيُفقد المحتوى الحالي للملف.", ja: "現在のファイルの内容は失われます。", pt: "O conteúdo atual do arquivo será perdido.", zh: "文件当前的内容将丢失。", es: "Se perderá el contenido actual del archivo.", de: "Der bisherige Inhalt der Datei geht verloren.", fr: "Le contenu actuel du fichier sera perdu.", tr: "Dosyanın şu anki içeriği kaybolacak.", tw: "檔案目前的內容將會遺失。", ko: "파일의 현재 내용이 사라집니다.", uk: "Поточний вміст файлу буде втрачено.", pl: "Obecna zawartość pliku zostanie utracona.", cs: "Současný obsah souboru bude ztracen.") }
pub(super) fn replace() -> &'static str { t!("Заменить", "Replace", ar: "استبدال", ja: "置き換える", pt: "Substituir", zh: "替换", cs: "Nahradit", es: "Reemplazar", de: "Ersetzen", fr: "Remplacer", tr: "Değiştir", tw: "取代", ko: "바꾸기", uk: "Замінити", pl: "Zastąp") }

pub(super) fn missing(name: &str) -> String {
    tf!("«{}» не найден.", "“{}” could not be found.", ar: "تعذر العثور على «{}».", ja: "「{}」が見つかりません。", pt: "“{}” não foi encontrado.", zh: "找不到“{}”。", es: "No se encontró «{}».", de: "„{}“ wurde nicht gefunden.", fr: "« {} » est introuvable.", tr: "“{}” bulunamadı.", tw: "找不到「{}」。", ko: "‘{}’을(를) 찾을 수 없습니다.", uk: "«{}» не знайдено.", pl: "Nie znaleziono „{}”.", cs: "„{}“ nelze najít.", name)
}
