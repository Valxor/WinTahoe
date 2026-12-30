//! The user's own colours on Personalization: a circle for each, and the way back to the theme's.
use super::*;

pub(crate) fn rows() -> Vec<Row> {
    let mut rows = vec![Row::Header(t!("Свои цвета", "Your colors", ar: "ألوانك", ja: "カスタム カラー", pt: "Suas cores", zh: "自定义颜色", cs: "Vlastní barvy", es: "Tus colores", de: "Eigene Farben", fr: "Vos couleurs", tr: "Renkleriniz", tw: "自訂色彩", ko: "사용자 색상", uk: "Власні кольори", pl: "Twoje kolory").into())];
    rows.extend([Row::Swatches(0), Row::Swatches(1), Row::Item(t!("Вернуть цвета темы", "Back to the theme's colors", ar: "العودة إلى ألوان السمة", ja: "テーマの色に戻す", pt: "Voltar às cores do tema", zh: "恢复主题颜色", cs: "Obnovit barvy motivu", es: "Volver a los colores del tema", de: "Zurück zu den Farben des Designs", fr: "Rétablir les couleurs du thème", tr: "Temanın renklerine dön", tw: "還原為佈景主題色彩", ko: "테마 색상으로 되돌리기", uk: "Повернути кольори теми", pl: "Wróć do kolorów motywu").into(), String::new(), Cmd::ResetColors)]);
    rows
}
