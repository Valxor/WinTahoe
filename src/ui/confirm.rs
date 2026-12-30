//! Confirmation dialogs before installing, removing, updating, or rolling back.
use super::*;

pub(crate) unsafe fn confirm_apply(hwnd: HWND) {
    let (rm, add) = diff();
    if rm.is_empty() && add.iter().all(|&i| replaces_nothing(PLUGINS[i].name)) {
        let h = hwnd as isize;
        return start(hwnd, STARTING, move || apply(h));
    }
    let mut text = String::new();
    if !add.is_empty() {
        text.push_str(&tf!("Будет установлено: {}.", "To be installed: {}.", ar: "ستُثبّت: {}.", ja: "インストールされるもの: {}。", pt: "Serão instalados: {}.", zh: "将安装：{}。", es: "Se instalará: {}.", de: "Wird installiert: {}.", fr: "À installer : {}.", tr: "Yüklenecek: {}.", tw: "將安裝：{}。", uk: "Буде встановлено: {}.", pl: "Do zainstalowania: {}.", cs: "Nainstaluje se: {}.", ko: "설치할 항목: {}.", names(&add)));
    }
    if !rm.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&tf!("Будет удалено: {} (вернутся стандартные части Windows).", "To be removed: {} (the stock Windows parts come back).", ar: "ستُزال: {} (وتعود أجزاء Windows الأصلية).", ja: "削除されるもの: {} (Windows 標準の部品が元に戻ります)。", pt: "Serão removidos: {} (as partes originais do Windows voltam).", zh: "将移除：{}（系统自带的 Windows 部件会恢复）。", es: "Se quitará: {} (vuelven las partes originales de Windows).", de: "Wird entfernt: {} (die Standardteile von Windows kommen zurück).", fr: "À supprimer : {} (les composants Windows d’origine seront restaurés).", tr: "Kaldırılacak: {} (Windows'un kendi bileşenleri geri gelir).", tw: "將移除：{}（Windows 原廠元件將會還原）。", uk: "Буде видалено: {} (повернуться стандартні компоненти Windows).", pl: "Do usunięcia: {} (wrócą oryginalne elementy Windows).", cs: "Odebere se: {} (vrátí se původní části Windows).", ko: "제거할 항목: {}(기본 Windows 부분이 돌아옵니다).", names(&rm)));
    }
    for &i in add.iter().filter(|&&i| !replaces_nothing(PLUGINS[i].name)) {
        let warn = kept_text(PLUGINS[i].name).unwrap_or(PLUGINS[i].warn.get());
        text.push_str(&format!("\n\n{}: {warn}", PLUGINS[i].title.get()));
        if let Some(note) = (PLUGINS[i].name == RUST_EXPLORER).then(rx_guests_note).flatten() {
            text.push_str(&format!("\n{note}"));
        }
    }
    if !add.is_empty() {
        text.push_str(t!("\n\nТочка восстановления создаётся, если включена защита системы.", "\n\nA restore point is made if System Protection is on.", ar: "\n\nتُنشأ نقطة استعادة إذا كانت حماية النظام مفعّلة.", ja: "\n\nシステムの保護が有効なら復元ポイントを作成します。", pt: "\n\nUm ponto de restauração é criado se a Proteção do Sistema estiver ativa.", zh: "\n\n如果已开启系统保护，安装前会创建还原点。", es: "\n\nSe crea un punto de restauración si la Protección del sistema está activada.", de: "\n\nEin Wiederherstellungspunkt wird erstellt, wenn der Systemschutz aktiviert ist.", fr: "\n\nUn point de restauration est créé si la protection du système est activée.", tr: "\n\nSistem Koruması açıksa geri yükleme noktası oluşturulur.", tw: "\n\n如果已開啟系統保護，將會建立還原點。", uk: "\n\nТочка відновлення створюється, якщо увімкнено захист системи.", pl: "\n\nPunkt przywracania zostanie utworzony, jeśli Ochrona systemu jest włączona.", cs: "\n\nPokud je zapnutá Ochrana systému, vytvoří se bod obnovení.", ko: "\n\n시스템 보호가 켜져 있으면 복원 지점을 만듭니다."));
    }
    let (title, ok, danger) = if add.is_empty() {
        (t!("Удалить выбранное?", "Remove the selected?", ar: "هل تريد إزالة المحددة؟", ja: "選択したものを削除しますか?", pt: "Remover os selecionados?", zh: "移除所选项目？", es: "¿Quitar lo seleccionado?", de: "Auswahl entfernen?", fr: "Supprimer les éléments sélectionnés ?", tr: "Seçilenler kaldırılsın mı?", tw: "要移除選取的項目嗎？", uk: "Видалити вибране?", pl: "Usunąć wybrane?", cs: "Odebrat vybrané?", ko: "선택한 항목을 제거할까요?"), t!("Удалить", "Remove", ar: "إزالة", ja: "削除", pt: "Remover", zh: "移除", es: "Quitar", de: "Entfernen", fr: "Supprimer", tr: "Kaldır", tw: "移除", uk: "Видалити", pl: "Usuń", cs: "Odebrat", ko: "제거"), true)
    } else if rm.is_empty() {
        (t!("Установить выбранное?", "Install the selected?", ar: "هل تريد تثبيت المحددة؟", ja: "選択したものをインストールしますか?", pt: "Instalar os selecionados?", zh: "安装所选项目？", es: "¿Instalar lo seleccionado?", de: "Auswahl installieren?", fr: "Installer les éléments sélectionnés ?", tr: "Seçilenler yüklensin mi?", tw: "要安裝選取的項目嗎？", uk: "Установити вибране?", pl: "Zainstalować wybrane?", cs: "Nainstalovat vybrané?", ko: "선택한 항목을 설치할까요?"), t!("Установить", "Install", ar: "تثبيت", ja: "インストール", pt: "Instalar", zh: "安装", es: "Instalar", de: "Installieren", fr: "Installer", tr: "Yükle", tw: "安裝", ko: "설치", uk: "Установити", pl: "Zainstaluj", cs: "Nainstalovat"), false)
    } else {
        (t!("Применить изменения?", "Apply the changes?", ar: "هل تريد تطبيق التغييرات؟", ja: "変更を適用しますか?", pt: "Aplicar as alterações?", zh: "应用更改？", es: "¿Aplicar los cambios?", de: "Änderungen anwenden?", fr: "Appliquer les modifications ?", tr: "Değişiklikler uygulansın mı?", tw: "要套用變更嗎？", uk: "Застосувати зміни?", pl: "Zastosować zmiany?", cs: "Použít změny?", ko: "변경 내용을 적용할까요?"), t!("Применить", "Apply", ar: "تطبيق", ja: "適用", pt: "Aplicar", zh: "应用", es: "Aplicar", de: "Anwenden", fr: "Appliquer", tr: "Uygula", tw: "套用", uk: "Застосувати", pl: "Zastosuj", cs: "Použít", ko: "적용"), false)
    };
    ask(hwnd, Dialog { title: title.into(), text, ok: ok.into(), danger, act: Act::InstallAll });
}

pub(crate) unsafe fn confirm_rollback(hwnd: HWND) {
    ask(hwnd, Dialog {
        title: t!("Удалить WinTahoe?", "Remove WinTahoe?", ar: "هل تريد إزالة WinTahoe؟", ja: "WinTahoe を削除しますか?", pt: "Remover a WinTahoe?", zh: "移除 WinTahoe？", es: "¿Quitar WinTahoe?", de: "WinTahoe entfernen?", fr: "Désinstaller WinTahoe ?", tr: "WinTahoe kaldırılsın mı?", tw: "要移除 WinTahoe 嗎？", uk: "Видалити WinTahoe?", pl: "Usunąć WinTahoe?", cs: "Odebrat WinTahoe?", ko: "WinTahoe를 제거할까요?").into(),
        text: t!("Все компоненты будут удалены. Вернутся поиск Windows, стандартный диспетчер задач, панель задач и обычный Проводник.", "All components will be removed. Windows Search, the stock Task Manager, the taskbar and regular Explorer come back.", ar: "ستُزال كل المكونات. وسيعود Windows Search وإدارة المهام الأصلية وشريط المهام ومستكشف الملفات العادي.", ja: "すべてのコンポーネントが削除されます。Windows 検索、標準のタスク マネージャー、タスクバー、通常のエクスプローラーが元に戻ります。", pt: "Todos os componentes serão removidos. A Pesquisa do Windows, o Gerenciador de Tarefas padrão, a barra de tarefas e o Explorer comum voltam.", zh: "所有组件都将被移除。Windows 搜索、系统自带的任务管理器、任务栏和常规资源管理器都会恢复。", es: "Se quitarán todos los componentes. Vuelven la Búsqueda de Windows, el Administrador de tareas original, la barra de tareas y el Explorador normal.", de: "Alle Komponenten werden entfernt. Die Windows-Suche, der Standard-Task-Manager, die Taskleiste und der normale Explorer kommen zurück.", fr: "Tous les composants seront supprimés. La recherche Windows, le Gestionnaire des tâches, la barre des tâches et l’Explorateur seront restaurés.", tr: "Tüm bileşenler kaldırılacak. Windows Arama, yerleşik Görev Yöneticisi, görev çubuğu ve normal Explorer geri gelecek.", tw: "所有元件都將被移除。Windows Search、系統內建的工作管理員、工作列與標準檔案總管將會還原。", uk: "Усі компоненти буде видалено. Повернуться пошук Windows, стандартний диспетчер завдань, панель завдань і звичайний Провідник.", pl: "Wszystkie składniki zostaną usunięte. Wrócą Wyszukiwanie Windows, oryginalny Menedżer zadań, pasek zadań i zwykły Eksplorator.", cs: "Všechny součásti budou odebrány. Vrátí se Windows Search, původní Správce úloh, hlavní panel a běžný Průzkumník.", ko: "모든 구성 요소를 제거합니다. Windows Search, 기본 작업 관리자, 작업 표시줄, 일반 탐색기가 돌아옵니다.").into(),
        ok: t!("Удалить всё", "Remove all", ar: "إزالة الكل", ja: "すべて削除", pt: "Remover tudo", zh: "全部移除", es: "Quitar todo", de: "Alles entfernen", fr: "Tout supprimer", tr: "Hepsini kaldır", tw: "全部移除", uk: "Видалити все", pl: "Usuń wszystko", cs: "Odebrat vše", ko: "모두 제거").into(),
        danger: true,
        act: Act::Rollback,
    });
}

pub(crate) unsafe fn confirm_update(hwnd: HWND) {
    ask(hwnd, Dialog {
        title: t!("Обновить выбранные?", "Update the selected?", fr: "Mettre à jour la sélection ?", ar: "هل تريد تحديث المحددة؟", ja: "選択したものを更新しますか?", pt: "Atualizar os selecionados?", zh: "更新所选项目？", es: "¿Actualizar lo seleccionado?", tw: "要更新所選項目嗎？", uk: "Оновити вибрані?", de: "Ausgewählte aktualisieren?", pl: "Zaktualizować wybrane?", cs: "Aktualizovat vybrané?", tr: "Seçilenler güncellensin mi?", ko: "선택한 항목을 업데이트할까요?").into(),
        text: tf!("Будут обновлены из этой версии установщика: {}. Остальные компоненты не трогаются, настройки сохраняются.", "Updated from this installer: {}. The other components are left alone, settings are kept.", fr: "Mis à jour depuis cet installeur : {}. Les autres composants ne changent pas, les réglages sont conservés.", ar: "حُدّثت من هذا المثبّت: {}. وتُترك المكونات الأخرى كما هي، وتبقى الإعدادات.", ja: "このインストーラーから更新: {}。他のコンポーネントは変更されず、設定は保持されます。", pt: "Atualizados a partir deste instalador: {}. Os outros componentes ficam como estão, as configurações são mantidas.", zh: "将用此安装程序更新：{}。其他组件保持不变，设置会保留。", es: "Actualizado desde este instalador: {}. Los demás componentes se dejan como están, la configuración se conserva.", tw: "將由此安裝程式更新：{}。其他元件保持不變，設定將會保留。", uk: "Буде оновлено з цієї версії інсталятора: {}. Інші компоненти залишаться без змін, налаштування збережуться.", de: "Werden aus diesem Installer aktualisiert: {}. Die anderen Komponenten bleiben unberührt, Einstellungen bleiben erhalten.", pl: "Z tego instalatora zostaną zaktualizowane: {}. Inne składniki pozostaną bez zmian, ustawienia zostaną zachowane.", cs: "Aktualizováno z tohoto instalátoru: {}. Ostatní součásti se nemění, nastavení zůstává.", tr: "Bu yükleyiciden güncellenecekler: {}. Diğer bileşenlere dokunulmaz, ayarlar korunur.", ko: "이 설치 프로그램에서 업데이트됩니다: {}. 다른 구성 요소는 그대로 두고 설정은 유지됩니다.", names(&picked())),
        ok: t!("Обновить", "Update", fr: "Mettre à jour", ar: "التحديث", ja: "更新", pt: "Atualizar", zh: "更新", es: "Actualizar", tw: "更新", uk: "Оновити", de: "Aktualisieren", pl: "Aktualizuj", cs: "Aktualizace", tr: "Güncelle", ko: "업데이트").into(),
        danger: false,
        act: Act::UpdatePicked,
    });
}
