//! The two kinds of installation, bottom left on the little desktop: "Full" stops offering the apps of Windows that WinTahoe
//! has one of its own for, "Minimal" leaves them beside ours. Nothing is taken off the PC either way.
use super::*;
use i18n::apps::replaced;

pub(crate) const ID_FULL: usize = 16;
pub(crate) const ID_MINIMAL: usize = 17;

const WHOLE: Box4 = [22.0, 578.0, 190.0, 608.0];

fn half(full: bool) -> Box4 {
    let middle = (WHOLE[0] + WHOLE[2]) / 2.0;
    if full { [WHOLE[0], WHOLE[1], middle, WHOLE[3]] } else { [middle, WHOLE[1], WHOLE[2], WHOLE[3]] }
}

pub(crate) fn at(inside: impl Fn(Box4) -> bool) -> Option<usize> {
    if inside(half(true)) { Some(ID_FULL) } else if inside(half(false)) { Some(ID_MINIMAL) } else { None }
}

pub(crate) fn choose(id: usize) {
    if let Err(e) = replaced::set_enabled(id == ID_FULL) {
        *MSG.lock().unwrap() = (tf!("Ошибка: {e}", "Error: {e}", ar: "خطأ: {e}", ja: "エラー: {e}", pt: "Erro: {e}", zh: "错误：{e}", es: "Error: {e}", de: "Fehler: {e}", fr: "Erreur : {e}", tr: "Hata: {e}", tw: "錯誤：{e}", uk: "Помилка: {e}", pl: "Błąd: {e}", cs: "Chyba: {e}", ko: "오류: {e}"), false);
    }
}

/// What the one under the pointer means, in place of the summary.
pub(crate) fn about(id: usize) -> Option<&'static str> {
    match id {
        ID_FULL => Some(t!("Калькулятор, Фотографии, Блокнот и проигрыватель Windows больше не предлагаются: есть наши. Они остаются на компьютере и вернутся, если выбрать «Минимальную» или удалить WinTahoe.", "Windows’ Calculator, Photos, Notepad and Media Player are no longer offered: WinTahoe has its own. They stay on the PC and come back with “Minimal” or when WinTahoe is removed.", fr: "La Calculatrice, Photos, le Bloc-notes et le Lecteur multimédia de Windows ne sont plus proposés : WinTahoe a les siens. Ils restent sur le PC et reviennent avec « Minimale » ou si WinTahoe est retiré.", de: "Rechner, Fotos, Editor und Medienwiedergabe von Windows werden nicht mehr angeboten: WinTahoe hat eigene. Sie bleiben auf dem PC und kommen mit „Minimal“ oder beim Entfernen von WinTahoe zurück.", es: "La Calculadora, Fotos, el Bloc de notas y el Reproductor de Windows dejan de ofrecerse: WinTahoe tiene los suyos. Siguen en el PC y vuelven con «Mínima» o al quitar WinTahoe.", pt: "A Calculadora, o Fotos, o Bloco de Notas e o Reprodutor do Windows deixam de ser oferecidos: a WinTahoe tem os seus. Eles continuam no PC e voltam com “Mínima” ou ao remover a WinTahoe.", ja: "Windows の電卓、フォト、メモ帳、メディア プレーヤーは表示されなくなります。WinTahoe に独自のものがあるためです。PC には残り、「最小」にするか WinTahoe を削除すると元に戻ります。", zh: "不再提供 Windows 的计算器、照片、记事本和媒体播放器：WinTahoe 有自己的版本。它们仍保留在电脑上，选择“精简”或移除 WinTahoe 后会恢复。", cs: "Kalkulačka, Fotky, Poznámkový blok a Přehrávač médií z Windows se už nenabízejí: WinTahoe má vlastní. V počítači zůstávají a vrátí se s volbou „Minimální“ nebo po odebrání WinTahoe.", tr: "Windows'un Hesap Makinesi, Fotoğraflar, Not Defteri ve Medya Oynatıcısı artık önerilmez: WinTahoe'nun kendi uygulamaları var. Bilgisayarda kalırlar ve “Minimum” seçilince ya da WinTahoe kaldırılınca geri gelirler.", tw: "不再提供 Windows 的小算盤、相片、記事本和媒體播放器：WinTahoe 有自己的版本。它們仍保留在電腦上，選擇「精簡」或移除 WinTahoe 後會恢復。", ko: "Windows의 계산기, 사진, 메모장, 미디어 플레이어는 더 이상 표시되지 않습니다. WinTahoe에 자체 앱이 있기 때문입니다. PC에는 그대로 남으며 ‘최소’를 선택하거나 WinTahoe를 제거하면 돌아옵니다.", uk: "Калькулятор, Фотографії, Блокнот і Медіапрогравач Windows більше не пропонуються: WinTahoe має власні. Вони лишаються на ПК і повертаються з «Мінімальне» або після вилучення WinTahoe.", ar: "لم تعد الآلة الحاسبة والصور والمفكرة ومشغل الوسائط من Windows معروضة: لدى WinTahoe تطبيقاته الخاصة. تبقى على الكمبيوتر وتعود مع «مصغّر» أو عند إزالة WinTahoe.", pl: "Kalkulator, Zdjęcia, Notatnik i Odtwarzacz multimedialny z Windows nie są już proponowane: WinTahoe ma własne. Zostają na komputerze i wracają po wybraniu „Minimalna” lub usunięciu WinTahoe.")),
        ID_MINIMAL => Some(t!("Приложения Windows по-прежнему предлагаются рядом с приложениями WinTahoe.", "The apps of Windows are still offered beside those of WinTahoe.", fr: "Les applications de Windows restent proposées à côté de celles de WinTahoe.", de: "Die Apps von Windows werden weiterhin neben denen von WinTahoe angeboten.", es: "Las aplicaciones de Windows se siguen ofreciendo junto a las de WinTahoe.", pt: "Os aplicativos do Windows continuam a ser oferecidos ao lado dos da WinTahoe.", ja: "Windows のアプリは WinTahoe のアプリと並んで引き続き表示されます。", zh: "Windows 自带的应用仍与 WinTahoe 的应用一起提供。", cs: "Aplikace Windows se dál nabízejí vedle aplikací WinTahoe.", tr: "Windows'un uygulamaları, WinTahoe uygulamalarının yanında sunulmaya devam eder.", tw: "Windows 的應用程式仍會與 WinTahoe 的應用程式一起提供。", ko: "Windows 앱이 WinTahoe 앱과 함께 계속 표시됩니다.", uk: "Програми Windows і далі пропонуються поруч із програмами WinTahoe.", ar: "تبقى تطبيقات Windows معروضة إلى جانب تطبيقات WinTahoe.", pl: "Aplikacje Windows są nadal proponowane obok aplikacji WinTahoe.")),
        _ => None,
    }
}

pub(crate) unsafe fn paint(ui: &Ui, hover: Option<usize>) {
    let on = replaced::enabled();
    let r = (WHOLE[3] - WHOLE[1]) / 2.0;
    ui.text(t!("Установка", "Installation", fr: "Installation", de: "Installation", es: "Instalación", pt: "Instalação", ja: "インストール", zh: "安装", cs: "Instalace", tr: "Yükleme", tw: "安裝", ko: "설치", uk: "Встановлення", ar: "التثبيت", pl: "Instalacja"), [WHOLE[0], WHOLE[1] - 24.0, WHOLE[2], WHOLE[1] - 4.0], 12.5, 600, ON_ACCENT, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    ui.shape(WHOLE, r, argb(rgb(255, 255, 255), 70));
    for (full, id, word) in [
        (true, ID_FULL, t!("Полная", "Full", fr: "Complète", de: "Vollständig", es: "Completa", pt: "Completa", zh: "全屏", tr: "Tam ekran", tw: "全螢幕", uk: "Повний", ar: "كامل", pl: "Całość", ja: "完全", cs: "Úplná", ko: "전체")),
        (false, ID_MINIMAL, t!("Минимальная", "Minimal", fr: "Minimale", de: "Minimal", es: "Mínima", pt: "Mínima", ja: "最小", zh: "精简", cs: "Minimální", tr: "Minimum", tw: "精簡", ko: "최소", uk: "Мінімальне", ar: "مصغّر", pl: "Minimalna")),
    ] {
        let b = half(full);
        let b = [b[0] + 3.0, b[1] + 3.0, b[2] - 3.0, b[3] - 3.0];
        if on == full {
            ui.shape(b, r - 3.0, argb(ON_ACCENT, 255));
        } else if hover == Some(id) {
            ui.shape(b, r - 3.0, argb(ON_ACCENT, 60));
        }
        ui.text(word, b, 12.0, 600, if on == full { rgb(29, 29, 31) } else { ON_ACCENT }, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
    }
}
