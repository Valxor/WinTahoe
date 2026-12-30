//! What the widget says, by its English text: French, German, Spanish, Turkish, Chinese (simplified, traditional), Japanese, Korean,
//! Czech, Polish, Ukrainian, Arabic, Russian. English and Portuguese stand where the text is used (`t`). A table, not code.
use winrust_common::Lang;

/// The text of `en` in the language of WinTahoe.
pub fn text<'a>(lang: Lang, en: &'a str, pt: &'a str) -> &'a str {
    let i = match lang {
        Lang::En => return en,
        Lang::Pt => return pt,
        Lang::Fr => 0, Lang::De => 1, Lang::Es => 2, Lang::Tr => 3, Lang::Zh => 4, Lang::ZhTw => 5, Lang::Ja => 6,
        Lang::Ko => 7, Lang::Cs => 8, Lang::Pl => 9, Lang::Uk => 10, Lang::Ar => 11, Lang::Ru => 12,
    };
    TEXTS.iter().find(|(k, _)| *k == en).map_or(en, |(_, v)| v[i])
}

const TEXTS: &[(&str, [&str; 13])] = &[
    ("No audio", ["Pas de son", "Kein Ton", "Sin audio", "Ses yok", "无音频", "沒有音訊", "音声なし", "소리 없음", "Bez zvuku", "Brak dźwięku", "Немає звуку", "لا يوجد صوت", "Нет звука"]),
    ("Choose a picture", ["Choisir une image", "Bild auswählen", "Elegir una imagen", "Resim seç", "选择图片", "選擇圖片", "画像を選択", "사진 선택", "Vybrat obrázek", "Wybierz obraz", "Вибрати зображення", "اختيار صورة", "Выбрать изображение"]),
    ("Pictures", ["Images", "Bilder", "Imágenes", "Resimler", "图片", "圖片", "画像", "사진", "Obrázky", "Obrazy", "Зображення", "الصور", "Изображения"]),
    ("View Bar Spotify · Customize", ["View Bar Spotify · Personnaliser", "View Bar Spotify · Anpassen", "View Bar Spotify · Personalizar", "View Bar Spotify · Özelleştir", "View Bar Spotify · 自定义", "View Bar Spotify · 自訂", "View Bar Spotify · カスタマイズ", "View Bar Spotify · 사용자 지정", "View Bar Spotify · Přizpůsobit", "View Bar Spotify · Dostosuj", "View Bar Spotify · Налаштування", "View Bar Spotify · تخصيص", "View Bar Spotify · Настройка"]),
    ("From the album art", ["D’après la pochette", "Aus dem Albumcover", "De la portada", "Albüm kapağından", "取自专辑封面", "取自專輯封面", "アルバム アートから", "앨범 아트에서", "Z obalu alba", "Z okładki albumu", "З обкладинки альбому", "من غلاف الألبوم", "С обложки альбома"]),
    ("Now playing", ["En cours de lecture", "Aktuelle Wiedergabe", "Reproduciendo", "Şimdi çalıyor", "正在播放", "正在播放", "再生中", "재생 중", "Právě hraje", "Teraz odtwarzane", "Зараз грає", "قيد التشغيل الآن", "Сейчас играет"]),
    ("Paused", ["En pause", "Pausiert", "En pausa", "Duraklatıldı", "已暂停", "已暫停", "一時停止中", "일시 중지됨", "Pozastaveno", "Wstrzymano", "Призупинено", "متوقف مؤقتًا", "Пауза"]),
    ("With the 3D backdrop on, changes show on the desktop right away. Minimize other windows to watch them.", ["Avec le décor 3D activé, les changements se voient tout de suite sur le Bureau. Réduisez les autres fenêtres pour les suivre.", "Bei eingeschaltetem 3D-Hintergrund sind Änderungen sofort auf dem Desktop zu sehen. Minimieren Sie dazu andere Fenster.", "Con el fondo 3D activado, los cambios se ven al momento en el escritorio. Minimice las demás ventanas para verlos.", "3B arka plan açıkken değişiklikler masaüstünde hemen görünür. İzlemek için diğer pencereleri küçültün.", "开启 3D 背景后，更改会立即显示在桌面上。请最小化其他窗口以便查看。", "開啟 3D 背景後，變更會立即顯示在桌面上。請將其他視窗最小化以便查看。", "3D 背景がオンのとき、変更はすぐにデスクトップに反映されます。ほかのウィンドウを最小化して確認してください。", "3D 배경이 켜져 있으면 변경 내용이 바탕 화면에 바로 보입니다. 다른 창을 최소화하고 확인하세요.", "Se zapnutým 3D pozadím se změny hned projeví na ploše. Chcete-li je sledovat, minimalizujte ostatní okna.", "Gdy tło 3D jest włączone, zmiany od razu widać na pulpicie. Zminimalizuj inne okna, aby je obserwować.", "Коли 3D-тло ввімкнено, зміни одразу видно на робочому столі. Згорніть інші вікна, щоб стежити за ними.", "عند تشغيل الخلفية ثلاثية الأبعاد تظهر التغييرات فورًا على سطح المكتب. صغّر النوافذ الأخرى لمشاهدتها.", "Когда 3D-фон включён, изменения сразу видны на рабочем столе. Сверните другие окна, чтобы их видеть."]),
    ("General", ["Général", "Allgemein", "General", "Genel", "常规", "一般", "全般", "일반", "Obecné", "Ogólne", "Загальні", "عام", "Общие"]),
    ("Off", ["Désactivé", "Aus", "Desactivado", "Kapalı", "关闭", "關閉", "オフ", "끔", "Vypnuto", "Wyłączone", "Вимкнено", "إيقاف", "Выключено"]),
    ("Calm", ["Calme", "Ruhig", "Calmado", "Sakin", "平静", "平靜", "穏やか", "잔잔하게", "Klidné", "Spokojne", "Спокійний", "هادئ", "Спокойный"]),
    ("Strong", ["Intense", "Stark", "Intenso", "Güçlü", "强烈", "強烈", "強め", "강하게", "Silné", "Mocne", "Сильний", "قوي", "Сильный"]),
    ("Still", ["Immobile", "Unbewegt", "Quieto", "Hareketsiz", "静止", "靜止", "静止", "정지", "Nehybné", "Nieruchome", "Нерухомий", "ثابت", "Неподвижный"]),
    ("3D backdrop", ["Décor 3D", "3D-Hintergrund", "Fondo 3D", "3B arka plan", "3D 背景", "3D 背景", "3D 背景", "3D 배경", "3D pozadí", "Tło 3D", "3D-тло", "خلفية ثلاثية الأبعاد", "3D-фон"]),
    ("Color", ["Couleur", "Farbe", "Color", "Renk", "颜色", "色彩", "色", "색", "Barva", "Kolor", "Колір", "اللون", "Цвет"]),
    ("Color code", ["Code couleur", "Farbcode", "Código de color", "Renk kodu", "颜色代码", "色彩代碼", "カラー コード", "색 코드", "Kód barvy", "Kod koloru", "Код кольору", "رمز اللون", "Код цвета"]),
    ("Reset positions", ["Réinitialiser les positions", "Positionen zurücksetzen", "Restablecer posiciones", "Konumları sıfırla", "重置位置", "重設位置", "位置をリセット", "위치 초기화", "Obnovit umístění", "Resetuj położenie", "Скинути розташування", "إعادة تعيين المواضع", "Сбросить расположение"]),
    ("Background", ["Arrière-plan", "Hintergrund", "Fondo", "Arka plan", "背景", "背景", "背景", "배경", "Pozadí", "Tło", "Тло", "الخلفية", "Фон"]),
    ("Scenery", ["Paysage", "Landschaft", "Paisaje", "Manzara", "风景", "風景", "風景", "풍경", "Krajina", "Krajobraz", "Пейзаж", "منظر طبيعي", "Пейзаж"]),
    ("Picture…", ["Image…", "Bild…", "Imagen…", "Resim…", "图片…", "圖片…", "画像…", "사진…", "Obrázek…", "Obraz…", "Зображення…", "صورة…", "Изображение…"]),
    ("Album art", ["Pochette de l’album", "Albumcover", "Portada del álbum", "Albüm kapağı", "专辑封面", "專輯封面", "アルバム アート", "앨범 아트", "Obal alba", "Okładka albumu", "Обкладинка альбому", "غلاف الألبوم", "Обложка альбома"]),
    ("Original", ["Original", "Original", "Original", "Özgün", "原始", "原始", "元の背景", "원래 배경", "Původní", "Oryginalne", "Початкове", "الأصلي", "Исходный"]),
    ("Type", ["Type", "Art", "Tipo", "Tür", "类型", "類型", "種類", "종류", "Typ", "Typ", "Тип", "النوع", "Тип"]),
    ("Choose picture…", ["Choisir une image…", "Bild auswählen…", "Elegir imagen…", "Resim seç…", "选择图片…", "選擇圖片…", "画像を選択…", "사진 선택…", "Vybrat obrázek…", "Wybierz obraz…", "Вибрати зображення…", "اختيار صورة…", "Выбрать изображение…"]),
    ("Fill the screen", ["Remplir l’écran", "Bildschirm füllen", "Llenar la pantalla", "Ekranı doldur", "填满屏幕", "填滿螢幕", "画面いっぱい", "화면 채우기", "Vyplnit obrazovku", "Wypełnij ekran", "Заповнити екран", "ملء الشاشة", "Заполнить экран"]),
    ("Show it whole", ["Afficher en entier", "Ganz anzeigen", "Mostrar entera", "Tamamını göster", "完整显示", "完整顯示", "全体を表示", "전체 표시", "Zobrazit celý", "Pokaż w całości", "Показати повністю", "عرضها كاملة", "Показать целиком"]),
    ("Actual size", ["Taille réelle", "Originalgröße", "Tamaño real", "Gerçek boyut", "实际大小", "實際大小", "実際のサイズ", "실제 크기", "Skutečná velikost", "Rzeczywisty rozmiar", "Фактичний розмір", "الحجم الفعلي", "Фактический размер"]),
    ("Picture size", ["Taille de l’image", "Bildgröße", "Tamaño de la imagen", "Resim boyutu", "图片大小", "圖片大小", "画像のサイズ", "사진 크기", "Velikost obrázku", "Rozmiar obrazu", "Розмір зображення", "حجم الصورة", "Размер изображения"]),
    ("Darken", ["Assombrir", "Abdunkeln", "Oscurecer", "Karart", "变暗", "變暗", "暗くする", "어둡게", "Ztmavit", "Przyciemnij", "Затемнення", "تعتيم", "Затемнение"]),
    ("Blur", ["Flou", "Weichzeichnen", "Desenfoque", "Bulanıklık", "模糊", "模糊", "ぼかし", "흐리게", "Rozostření", "Rozmycie", "Розмиття", "ضبابية", "Размытие"]),
    ("Track title", ["Titre du morceau", "Songtitel", "Título de la canción", "Parça adı", "曲目名称", "曲目名稱", "曲名", "곡 제목", "Název skladby", "Tytuł utworu", "Назва пісні", "عنوان المقطع", "Название песни"]),
    ("With the effect off, the title, ring and spheres are hidden.", ["Sans effet, le titre, l’anneau et les sphères sont masqués.", "Ohne Effekt sind Titel, Ring und Kugeln ausgeblendet.", "Sin efecto, el título, el anillo y las esferas se ocultan.", "Efekt kapalıyken başlık, halka ve küreler gizlenir.", "关闭效果后，标题、圆环和球体会隐藏。", "關閉效果後，標題、圓環和球體會隱藏。", "効果をオフにすると、曲名、リング、球体は表示されません。", "효과를 끄면 제목, 고리, 구가 숨겨집니다.", "S vypnutým efektem jsou název, prstenec i koule skryté.", "Bez efektu tytuł, pierścień i kule są ukryte.", "Без ефекту назва, кільце та сфери приховані.", "عند إيقاف التأثير يُخفى العنوان والحلقة والكرات.", "Без эффекта название, кольцо и сферы скрыты."]),
    ("Neon", ["Néon", "Neon", "Neón", "Neon", "霓虹", "霓虹", "ネオン", "네온", "Neon", "Neon", "Неон", "نيون", "Неон"]),
    ("Flame", ["Flamme", "Flamme", "Llama", "Alev", "火焰", "火焰", "炎", "불꽃", "Plamen", "Płomień", "Полум’я", "لهب", "Пламя"]),
    ("Glossy", ["Brillant", "Glänzend", "Brillante", "Parlak", "光泽", "光澤", "光沢", "광택", "Lesklý", "Błyszczący", "Глянець", "لامع", "Глянец"]),
    ("Change every track", ["Change à chaque morceau", "Bei jedem Titel wechseln", "Cambiar en cada canción", "Her parçada değiştir", "每首曲目更换", "每首曲目更換", "曲ごとに変える", "곡마다 바꾸기", "Měnit s každou skladbou", "Zmieniaj co utwór", "Змінювати щопісні", "تغيير مع كل مقطع", "Менять с каждой песней"]),
    ("Effect", ["Effet", "Effekt", "Efecto", "Efekt", "效果", "效果", "効果", "효과", "Efekt", "Efekt", "Ефект", "التأثير", "Эффект"]),
    ("Size", ["Taille", "Größe", "Tamaño", "Boyut", "大小", "大小", "サイズ", "크기", "Velikost", "Rozmiar", "Розмір", "الحجم", "Размер"]),
    ("Left / right", ["Gauche / droite", "Links / rechts", "Izquierda / derecha", "Sol / sağ", "左 / 右", "左 / 右", "左 / 右", "왼쪽 / 오른쪽", "Vlevo / vpravo", "Lewo / prawo", "Ліворуч / праворуч", "يسار / يمين", "Влево / вправо"]),
    ("Up / down", ["Haut / bas", "Oben / unten", "Arriba / abajo", "Yukarı / aşağı", "上 / 下", "上 / 下", "上 / 下", "위 / 아래", "Nahoru / dolů", "Góra / dół", "Вгору / вниз", "أعلى / أسفل", "Вверх / вниз"]),
    ("Glow with the music", ["Lueur au rythme de la musique", "Im Takt leuchten", "Brillo al ritmo de la música", "Müzikle parıldama", "随音乐发光", "隨音樂發光", "音楽に合わせて光る", "음악에 맞춰 빛남", "Záře podle hudby", "Blask w rytm muzyki", "Світіння в ритм музики", "توهج مع الموسيقى", "Свечение в ритм музыки"]),
    ("Metal spheres", ["Sphères métalliques", "Metallkugeln", "Esferas de metal", "Metal küreler", "金属球", "金屬球", "金属の球体", "금속 구", "Kovové koule", "Metalowe kule", "Металеві сфери", "كرات معدنية", "Металлические сферы"]),
    ("Spinning ring", ["Anneau tournant", "Rotierender Ring", "Anillo giratorio", "Dönen halka", "旋转圆环", "旋轉圓環", "回転リング", "회전 고리", "Otáčející se prstenec", "Obracający się pierścień", "Обертове кільце", "حلقة دوارة", "Вращающееся кольцо"]),
    ("Ring speed", ["Vitesse de l’anneau", "Ringgeschwindigkeit", "Velocidad del anillo", "Halka hızı", "圆环速度", "圓環速度", "リングの速度", "고리 속도", "Rychlost prstence", "Szybkość pierścienia", "Швидкість кільця", "سرعة الحلقة", "Скорость кольца"]),
    ("Ring text", ["Texte de l’anneau", "Ringtext", "Texto del anillo", "Halka metni", "圆环文字", "圓環文字", "リングの文字", "고리 글자", "Text prstence", "Tekst pierścienia", "Текст кільця", "نص الحلقة", "Текст кольца"]),
    ("Empty: artist and album", ["Vide : artiste et album", "Leer: Interpret und Album", "Vacío: artista y álbum", "Boş: sanatçı ve albüm", "留空：艺人和专辑", "留空：演出者和專輯", "空欄: アーティストとアルバム", "비우면: 아티스트 및 앨범", "Prázdné: interpret a album", "Puste: wykonawca i album", "Порожньо: виконавець і альбом", "فارغ: الفنان والألبوم", "Пусто: исполнитель и альбом"]),
    ("Music video", ["Clip vidéo", "Musikvideo", "Videoclip", "Müzik videosu", "音乐视频", "音樂影片", "ミュージック ビデオ", "뮤직비디오", "Videoklip", "Teledysk", "Музичне відео", "فيديو موسيقي", "Видеоклип"]),
    ("The full video shows here while Spotify plays it: choose Switch to video in Spotify and keep its window open, not minimized. For a sharp picture, Spotify's miniplayer opens by itself and stays out of sight. Otherwise a preview of about 30 seconds plays, from Apple Music, when there is one. With the backdrop on Still, no video plays.", ["Le clip entier s’affiche ici pendant que Spotify le joue : choisissez « Passer à la vidéo » dans Spotify et gardez sa fenêtre ouverte, sans la réduire. Pour une image nette, le mini-lecteur de Spotify s’ouvre tout seul et reste hors de vue. Sinon, un extrait d’environ 30 secondes d’Apple Music est joué, s’il existe. Avec le décor sur Immobile, aucune vidéo n’est jouée.", "Das ganze Video erscheint hier, während Spotify es abspielt: Wählen Sie in Spotify „Zu Video wechseln“ und lassen Sie das Fenster offen, nicht minimiert. Für ein scharfes Bild öffnet sich der Miniplayer von Spotify von selbst und bleibt außer Sicht. Sonst läuft, falls vorhanden, eine Vorschau von etwa 30 Sekunden aus Apple Music. Bei „Unbewegt“ läuft kein Video.", "El vídeo completo se ve aquí mientras Spotify lo reproduce: elija «Cambiar a vídeo» en Spotify y deje su ventana abierta, sin minimizar. Para una imagen nítida, el minirreproductor de Spotify se abre solo y queda oculto. Si no, se reproduce un avance de unos 30 segundos de Apple Music, si existe. Con el fondo en Quieto no se reproduce ningún vídeo.", "Spotify çalarken videonun tamamı burada görünür: Spotify'da videoya geçin ve penceresini küçültmeden açık tutun. Net görüntü için Spotify'ın mini oynatıcısı kendiliğinden açılır ve gözden uzak kalır. Aksi halde varsa Apple Music'ten yaklaşık 30 saniyelik bir önizleme oynatılır. Arka plan Hareketsiz ise video oynatılmaz.", "Spotify 播放时，完整视频会显示在这里：请在 Spotify 中选择“切换到视频”，并保持其窗口打开，不要最小化。为了画面清晰，Spotify 的迷你播放器会自动打开并保持在视线之外。否则会播放 Apple Music 提供的约 30 秒预览（如果有）。背景设为“静止”时不播放视频。", "Spotify 播放時，完整影片會顯示在這裡：請在 Spotify 中選擇「切換至影片」，並保持其視窗開啟，不要最小化。為了畫面清晰，Spotify 的迷你播放器會自動開啟並保持在視線之外。否則會播放 Apple Music 提供的約 30 秒預覽（如果有）。背景設為「靜止」時不播放影片。", "Spotify の再生中は動画全体がここに表示されます。Spotify で「動画に切り替える」を選び、ウィンドウを最小化せずに開いたままにしてください。鮮明に表示するため、Spotify のミニプレーヤーが自動で開き、見えない場所に置かれます。それ以外の場合は、あれば Apple Music の約 30 秒のプレビューを再生します。背景が「静止」のときは動画を再生しません。", "Spotify가 재생하는 동안 전체 영상이 여기에 표시됩니다. Spotify에서 영상으로 전환을 선택하고 창을 최소화하지 말고 열어 두세요. 선명한 화면을 위해 Spotify 미니플레이어가 저절로 열려 보이지 않는 곳에 있습니다. 그 외에는 Apple Music의 약 30초 미리 보기가 있으면 재생됩니다. 배경이 정지 상태이면 영상이 재생되지 않습니다.", "Celé video se tu zobrazuje, když ho Spotify přehrává: ve Spotify zvolte přepnutí na video a nechte jeho okno otevřené, ne minimalizované. Kvůli ostrému obrazu se minipřehrávač Spotify otevře sám a zůstane mimo dohled. Jinak se přehraje asi 30sekundová ukázka z Apple Music, pokud existuje. S nehybným pozadím se video nepřehrává.", "Pełny teledysk jest tu widoczny, gdy odtwarza go Spotify: wybierz w Spotify przełączenie na wideo i zostaw jego okno otwarte, niezminimalizowane. Dla ostrego obrazu miniodtwarzacz Spotify otwiera się sam i pozostaje poza widokiem. W przeciwnym razie odtwarzany jest około 30-sekundowy fragment z Apple Music, jeśli istnieje. Przy nieruchomym tle wideo nie jest odtwarzane.", "Повне відео видно тут, поки його відтворює Spotify: перейдіть у Spotify на відео й не згортайте його вікно. Для чіткої картинки мініпрогравач Spotify відкривається сам і лишається поза екраном. Інакше відтворюється приблизно 30-секундний уривок з Apple Music, якщо він є. Коли тло нерухоме, відео не відтворюється.", "يظهر الفيديو كاملًا هنا أثناء تشغيله في Spotify: اختر التبديل إلى الفيديو في Spotify وأبقِ نافذته مفتوحة دون تصغير. للحصول على صورة واضحة يُفتح المشغل المصغر في Spotify تلقائيًا ويبقى بعيدًا عن الأنظار. وإلا تُشغَّل معاينة مدتها نحو 30 ثانية من Apple Music إن وُجدت. عندما تكون الخلفية ثابتة لا يُشغَّل أي فيديو.", "Клип целиком виден здесь, пока его играет Spotify: переключитесь в Spotify на видео и не сворачивайте его окно. Для чёткой картинки мини-плеер Spotify открывается сам и остаётся вне экрана. Иначе играет отрывок около 30 секунд из Apple Music, если он есть. Когда фон неподвижный, видео не играет."]),
    ("Show videos", ["Afficher les clips", "Videos anzeigen", "Mostrar vídeos", "Videoları göster", "显示视频", "顯示影片", "動画を表示", "영상 표시", "Zobrazovat videa", "Pokazuj teledyski", "Показувати відео", "عرض مقاطع الفيديو", "Показывать клипы"]),
    ("Album color", ["Couleur de l’album", "Albumfarbe", "Color del álbum", "Albüm rengi", "专辑颜色", "專輯色彩", "アルバムの色", "앨범 색", "Barva alba", "Kolor albumu", "Колір альбому", "لون الألبوم", "Цвет альбома"]),
    ("Edge smoke", ["Fumée sur les bords", "Rauch am Rand", "Humo en los bordes", "Kenar dumanı", "边缘烟雾", "邊緣煙霧", "端の煙", "가장자리 연기", "Kouř na okrajích", "Dym na krawędziach", "Дим по краях", "دخان الحواف", "Дым по краям"]),
    ("Player panel", ["Panneau du lecteur", "Player-Bereich", "Panel del reproductor", "Oynatıcı paneli", "播放器面板", "播放器面板", "プレーヤー パネル", "플레이어 패널", "Panel přehrávače", "Panel odtwarzacza", "Панель програвача", "لوحة المشغل", "Панель плеера"]),
    ("Show", ["Afficher", "Anzeigen", "Mostrar", "Göster", "显示", "顯示", "表示", "표시", "Zobrazit", "Pokaż", "Показувати", "إظهار", "Показывать"]),
    ("Opacity", ["Opacité", "Deckkraft", "Opacidad", "Opaklık", "不透明度", "不透明度", "不透明度", "불투명도", "Krytí", "Krycie", "Непрозорість", "العتامة", "Непрозрачность"]),
    ("Drag the panel on the desktop to move it.", ["Faites glisser le panneau sur le Bureau pour le déplacer.", "Ziehen Sie den Bereich auf dem Desktop, um ihn zu verschieben.", "Arrastre el panel en el escritorio para moverlo.", "Taşımak için paneli masaüstünde sürükleyin.", "在桌面上拖动面板即可移动。", "在桌面上拖曳面板即可移動。", "デスクトップ上のパネルをドラッグすると移動できます。", "바탕 화면에서 패널을 끌어 옮기세요.", "Panel přesunete tažením po ploše.", "Przeciągnij panel na pulpicie, aby go przenieść.", "Перетягніть панель на робочому столі, щоб перемістити її.", "اسحب اللوحة على سطح المكتب لتحريكها.", "Перетащите панель на рабочем столе, чтобы переместить её."]),
    ("Clock", ["Horloge", "Uhr", "Reloj", "Saat", "时钟", "時鐘", "時計", "시계", "Hodiny", "Zegar", "Годинник", "الساعة", "Часы"]),
    ("Bottom right", ["En bas à droite", "Unten rechts", "Abajo a la derecha", "Sağ alt", "右下角", "右下角", "右下", "오른쪽 아래", "Vpravo dole", "Prawy dolny", "Унизу праворуч", "أسفل اليمين", "Снизу справа"]),
    ("Bottom left", ["En bas à gauche", "Unten links", "Abajo a la izquierda", "Sol alt", "左下角", "左下角", "左下", "왼쪽 아래", "Vlevo dole", "Lewy dolny", "Унизу ліворуч", "أسفل اليسار", "Снизу слева"]),
    ("Top right", ["En haut à droite", "Oben rechts", "Arriba a la derecha", "Sağ üst", "右上角", "右上角", "右上", "오른쪽 위", "Vpravo nahoře", "Prawy górny", "Угорі праворуч", "أعلى اليمين", "Сверху справа"]),
    ("Top left", ["En haut à gauche", "Oben links", "Arriba a la izquierda", "Sol üst", "左上角", "左上角", "左上", "왼쪽 위", "Vlevo nahoře", "Lewy górny", "Угорі ліворуч", "أعلى اليسار", "Сверху слева"]),
    ("Hidden", ["Masquée", "Ausgeblendet", "Oculto", "Gizli", "隐藏", "隱藏", "非表示", "숨김", "Skryté", "Ukryty", "Прихований", "مخفية", "Скрыты"]),
    ("Corner", ["Coin", "Ecke", "Esquina", "Köşe", "角落", "角落", "隅", "모서리", "Roh", "Róg", "Кут", "الزاوية", "Угол"]),
    ("Restore defaults", ["Rétablir les valeurs par défaut", "Standard wiederherstellen", "Restaurar valores predeterminados", "Varsayılanları geri yükle", "恢复默认", "還原預設值", "既定値に戻す", "기본값 복원", "Obnovit výchozí", "Przywróć domyślne", "Відновити типові", "استعادة الافتراضيات", "Вернуть по умолчанию"]),
    ("Keeps your background, your picture and whether videos show.", ["Garde votre arrière-plan, votre image et l’affichage des clips.", "Hintergrund, Bild und die Anzeige von Videos bleiben erhalten.", "Conserva su fondo, su imagen y si se muestran los vídeos.", "Arka planınızı, resminizi ve videoların gösterilip gösterilmeyeceğini korur.", "保留您的背景、图片以及是否显示视频。", "保留您的背景、圖片以及是否顯示影片。", "背景、画像、動画を表示するかどうかの設定は残ります。", "배경, 사진, 영상 표시 여부는 유지됩니다.", "Zachová pozadí, obrázek i to, zda se zobrazují videa.", "Zachowuje tło, obraz i ustawienie pokazywania teledysków.", "Зберігає тло, зображення й показ відео.", "يحتفظ بخلفيتك وصورتك وبخيار عرض الفيديو.", "Фон, изображение и показ клипов сохраняются."]),
    ("Style: match the bar", ["Style : comme la barre", "Stil: wie die Leiste", "Estilo: como la barra", "Stil: çubuğa uy", "样式：与栏一致", "樣式：與列一致", "スタイル: バーに合わせる", "스타일: 막대에 맞춤", "Styl: podle panelu", "Styl: jak pasek", "Стиль: як у панелі", "النمط: مطابق للشريط", "Стиль: как у панели"]),
    ("Style: Glass", ["Style : verre", "Stil: Glas", "Estilo: cristal", "Stil: Cam", "样式：玻璃", "樣式：玻璃", "スタイル: ガラス", "스타일: 유리", "Styl: sklo", "Styl: szkło", "Стиль: скло", "النمط: زجاج", "Стиль: стекло"]),
    ("Use album color", ["Utiliser la couleur de l’album", "Albumfarbe verwenden", "Usar el color del álbum", "Albüm rengini kullan", "使用专辑颜色", "使用專輯色彩", "アルバムの色を使う", "앨범 색 사용", "Použít barvu alba", "Użyj koloru albumu", "Колір з обкладинки", "استخدام لون الألبوم", "Цвет с обложки"]),
    ("Preview on hover", ["Aperçu au survol", "Vorschau beim Darüberfahren", "Vista previa al pasar el ratón", "Üzerine gelince önizleme", "悬停时预览", "暫留時預覽", "ポインターを合わせてプレビュー", "가리키면 미리 보기", "Náhled při najetí myší", "Podgląd po najechaniu", "Перегляд при наведенні", "معاينة عند التمرير", "Предпросмотр при наведении"]),
    ("Compact mode", ["Mode compact", "Kompakter Modus", "Modo compacto", "Kompakt mod", "紧凑模式", "精簡模式", "コンパクト モード", "간단히 모드", "Kompaktní režim", "Tryb kompaktowy", "Компактний режим", "الوضع المضغوط", "Компактный режим"]),
    ("Other players", ["Autres lecteurs", "Andere Player", "Otros reproductores", "Diğer oynatıcılar", "其他播放器", "其他播放器", "ほかのプレーヤー", "다른 플레이어", "Ostatní přehrávače", "Inne odtwarzacze", "Інші програвачі", "مشغلات أخرى", "Другие плееры"]),
    ("Keyboard shortcuts", ["Raccourcis clavier", "Tastenkombinationen", "Atajos de teclado", "Klavye kısayolları", "键盘快捷键", "鍵盤快速鍵", "キーボード ショートカット", "키보드 단축키", "Klávesové zkratky", "Skróty klawiszowe", "Клавіатурні скорочення", "اختصارات لوحة المفاتيح", "Горячие клавиши"]),
    ("Hide when idle for", ["Masquer sans musique après", "Ausblenden bei Stille nach", "Ocultar sin música tras", "Çalmıyorken gizle", "空闲多久后隐藏", "閒置多久後隱藏", "再生がないとき隠すまで", "재생이 없으면 숨기기", "Skrýt po nečinnosti", "Ukryj po bezczynności", "Ховати без музики через", "الإخفاء عند الخمول بعد", "Скрывать без музыки через"]),
    ("10 seconds", ["10 secondes", "10 Sekunden", "10 segundos", "10 saniye", "10 秒", "10 秒", "10 秒", "10초", "10 sekund", "10 sekund", "10 секунд", "10 ثوانٍ", "10 секунд"]),
    ("30 seconds", ["30 secondes", "30 Sekunden", "30 segundos", "30 saniye", "30 秒", "30 秒", "30 秒", "30초", "30 sekund", "30 sekund", "30 секунд", "30 ثانية", "30 секунд"]),
    ("1 minute", ["1 minute", "1 Minute", "1 minuto", "1 dakika", "1 分钟", "1 分鐘", "1 分", "1분", "1 minuta", "1 minuta", "1 хвилина", "دقيقة واحدة", "1 минута"]),
    ("Never", ["Jamais", "Nie", "Nunca", "Hiçbir zaman", "从不", "永不", "しない", "안 함", "Nikdy", "Nigdy", "Ніколи", "أبدًا", "Никогда"]),
    ("Show on", ["Afficher sur", "Anzeigen auf", "Mostrar en", "Göster", "显示在", "顯示於", "表示先", "표시 위치", "Zobrazit na", "Pokaż na", "Показувати на", "العرض على", "Показывать на"]),
    ("All monitors", ["Tous les écrans", "Alle Monitore", "Todos los monitores", "Tüm monitörler", "所有显示器", "所有螢幕", "すべてのモニター", "모든 모니터", "Všechny monitory", "Wszystkie monitory", "Усі монітори", "كل الشاشات", "Все мониторы"]),
    ("Primary only", ["Principal seulement", "Nur Hauptmonitor", "Solo el principal", "Yalnızca birincil", "仅主显示器", "僅主螢幕", "メインのみ", "주 모니터만", "Jen hlavní", "Tylko główny", "Лише основний", "الرئيسية فقط", "Только основной"]),
    ("Others only", ["Autres seulement", "Nur andere", "Solo los demás", "Yalnızca diğerleri", "仅其他显示器", "僅其他螢幕", "メイン以外のみ", "다른 모니터만", "Jen ostatní", "Tylko pozostałe", "Лише інші", "الأخرى فقط", "Только остальные"]),
    ("Title effect", ["Effet du titre", "Titeleffekt", "Efecto del título", "Başlık efekti", "标题效果", "標題效果", "曲名の効果", "제목 효과", "Efekt názvu", "Efekt tytułu", "Ефект назви", "تأثير العنوان", "Эффект названия"]),
    ("Customize…", ["Personnaliser…", "Anpassen…", "Personalizar…", "Özelleştir…", "自定义…", "自訂…", "カスタマイズ…", "사용자 지정…", "Přizpůsobit…", "Dostosuj…", "Налаштувати…", "تخصيص…", "Настроить…"]),
    ("Reset position", ["Réinitialiser la position", "Position zurücksetzen", "Restablecer posición", "Konumu sıfırla", "重置位置", "重設位置", "位置をリセット", "위치 초기화", "Obnovit umístění", "Resetuj położenie", "Скинути розташування", "إعادة تعيين الموضع", "Сбросить расположение"]),
    ("Close widget", ["Fermer le lecteur", "Widget schließen", "Cerrar el widget", "Pencere öğesini kapat", "关闭小组件", "關閉小工具", "ウィジェットを閉じる", "위젯 닫기", "Zavřít widget", "Zamknij widżet", "Закрити віджет", "إغلاق الأداة", "Закрыть виджет"]),
    ("View Bar Spotify · by jefimdev", ["View Bar Spotify · par jefimdev", "View Bar Spotify · von jefimdev", "View Bar Spotify · de jefimdev", "View Bar Spotify · jefimdev", "View Bar Spotify · 作者 jefimdev", "View Bar Spotify · 作者 jefimdev", "View Bar Spotify · 作者 jefimdev", "View Bar Spotify · 제작 jefimdev", "View Bar Spotify · autor jefimdev", "View Bar Spotify · autor jefimdev", "View Bar Spotify · автор jefimdev", "View Bar Spotify · بواسطة jefimdev", "View Bar Spotify · автор jefimdev"]),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_once_and_in_every_language() {
        for (i, (en, v)) in TEXTS.iter().enumerate() {
            assert!(v.iter().all(|s| !s.is_empty()), "{en}");
            assert!(TEXTS[..i].iter().all(|(k, _)| k != en), "{en} is there twice");
        }
        assert_eq!((text(Lang::Fr, "Off", "Desligado"), text(Lang::Pt, "Off", "Desligado"), text(Lang::En, "Off", "Desligado")), ("Désactivé", "Desligado", "Off"));
        assert_eq!(text(Lang::Fr, "a text without a line", "x"), "a text without a line");
    }

    /// What the code passes to `t` has its line here.
    #[test]
    fn nothing_the_widget_says_is_missing() {
        let code = [include_str!("customize.rs"), include_str!("widget.rs"), include_str!("scene.rs"), include_str!("backdrop.rs")].concat();
        for call in ["t(\"", "row(\"", "group(\"", "Act::"] {
            assert!(code.contains(call));
        }
        for start in [" t(\"", "(t(\"", " row(\"", "..group(\"", " group(\""] {
            for piece in code.split(start).skip(1) {
                let en = piece.split('"').next().unwrap_or_default();
                assert!(en.is_empty() || TEXTS.iter().any(|(k, _)| *k == en), "{en}");
            }
        }
    }
}
