//! UI translations: English, Chinese, Japanese, German, Arabic, French, Spanish, Russian.
//!
//! egui has no text shaping or bidi support, so Arabic strings are shaped to the
//! Arabic Presentation Forms-B block and reordered into visual order at lookup time.

use eframe::egui::{self, Context};
use fariseda_core::drc::{DrcItem, Issue, IssueDetail};

use crate::app::App;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Zh,
    Ja,
    De,
    Ar,
    Fr,
    Es,
    Ru,
}

impl Lang {
    pub const ALL: [Lang; 8] = [
        Lang::En,
        Lang::Zh,
        Lang::Ja,
        Lang::De,
        Lang::Ar,
        Lang::Fr,
        Lang::Es,
        Lang::Ru,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Zh => "zh",
            Lang::Ja => "ja",
            Lang::De => "de",
            Lang::Ar => "ar",
            Lang::Fr => "fr",
            Lang::Es => "es",
            Lang::Ru => "ru",
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == code)
    }

    /// Name of the language written in the language itself.
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::En => "English",
            Lang::Zh => "中文",
            Lang::Ja => "日本語",
            Lang::De => "Deutsch",
            Lang::Ar => "العربية",
            Lang::Fr => "Français",
            Lang::Es => "Español",
            Lang::Ru => "Русский",
        }
    }

    /// Native name ready for display in egui (Arabic shaped and reordered).
    pub fn native_name_display(self) -> String {
        match self {
            Lang::Ar => ar_display(self.native_name()),
            _ => self.native_name().to_string(),
        }
    }

    pub fn is_rtl(self) -> bool {
        matches!(self, Lang::Ar)
    }

    /// Resolve a stored preference ("system" or a language code) to a language.
    pub fn resolve(pref: &str) -> Lang {
        if pref == "system" {
            detect_system_lang()
        } else {
            Lang::from_code(pref).unwrap_or(Lang::En)
        }
    }
}

/// First supported language in a macOS `AppleLanguages` list.
fn parse_apple_languages(text: &str) -> Option<Lang> {
    for line in text.lines() {
        let entry = line.trim().trim_matches(|c: char| {
            matches!(c, '(' | ')' | '"' | ',' | ' ' | ';')
        });
        if entry.is_empty() {
            continue;
        }
        let code = entry
            .split(|c| c == '-' || c == '_')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        if let Some(lang) = Lang::from_code(&code) {
            return Some(lang);
        }
    }
    None
}

/// Language from the macOS preferred-languages list, then the POSIX locale env.
pub fn detect_system_lang() -> Lang {
    if let Ok(out) = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLanguages"])
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Some(lang) = parse_apple_languages(&text) {
                return lang;
            }
        }
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = std::env::var(var) {
            let code = v
                .split(|c| c == '.' || c == '_' || c == '-')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            if let Some(lang) = Lang::from_code(&code) {
                return lang;
            }
        }
    }
    Lang::En
}

// ---------------------------------------------------------------- translation table
//
// Row layout: English key, then [zh, ja, de, ar, fr, es, ru]. The English column is
// the key itself. Placeholder count ("{}") must match the English key in every language.

macro_rules! row {
    ($key:expr, $zh:expr, $ja:expr, $de:expr, $ar:expr, $fr:expr, $es:expr, $ru:expr) => {
        ($key, [$key, $zh, $ja, $de, $ar, $fr, $es, $ru])
    };
}

static TABLE: &[(&str, [&str; 8])] = &[
    // ---- menus & toolbar
    row!("File", "文件", "ファイル", "Datei", "ملف", "Fichier", "Archivo", "Файл"),
    row!("Edit", "编辑", "編集", "Bearbeiten", "تحرير", "Édition", "Edición", "Правка"),
    row!("Board", "板子", "基板", "Platine", "اللوحة", "Carte", "Placa", "Плата"),
    row!("View", "视图", "表示", "Ansicht", "عرض", "Affichage", "Ver", "Вид"),
    row!("Help", "帮助", "ヘルプ", "Hilfe", "مساعدة", "Aide", "Ayuda", "Справка"),
    row!("New Board…", "新建板子…", "新規基板…", "Neue Platine…", "لوحة جديدة…", "Nouvelle carte…", "Nueva placa…", "Новая плата…"),
    row!("Open…", "打开…", "開く…", "Öffnen…", "فتح…", "Ouvrir…", "Abrir…", "Открыть…"),
    row!("Save", "保存", "保存", "Speichern", "حفظ", "Enregistrer", "Guardar", "Сохранить"),
    row!("Save As…", "另存为…", "名前を付けて保存…", "Speichern unter…", "حفظ باسم…", "Enregistrer sous…", "Guardar como…", "Сохранить как…"),
    row!("Export Gerber ZIP…", "导出 Gerber ZIP…", "Gerber ZIP を書き出す…", "Gerber-ZIP exportieren…", "تصدير Gerber ZIP…", "Exporter Gerber ZIP…", "Exportar Gerber ZIP…", "Экспорт Gerber ZIP…"),
    row!("Load Example: LED Blinker", "加载示例：LED 闪烁灯", "サンプルを読み込む: LED ブリンカー", "Beispiel laden: LED-Blinker", "تحميل المثال: وامض LED", "Charger l'exemple : LED clignotante", "Cargar ejemplo: LED intermitente", "Загрузить пример: Мигающий светодиод"),
    row!("Quit FarisEDA", "退出 FarisEDA", "FarisEDA を終了", "FarisEDA beenden", "إنهاء FarisEDA", "Quitter FarisEDA", "Salir de FarisEDA", "Выйти из FarisEDA"),
    row!("Undo", "撤销", "元に戻す", "Rückgängig", "تراجع", "Annuler", "Deshacer", "Отменить"),
    row!("Redo", "重做", "やり直す", "Wiederholen", "إعادة", "Rétablir", "Rehacer", "Повторить"),
    row!("Select All", "全选", "すべて選択", "Alles auswählen", "تحديد الكل", "Tout sélectionner", "Seleccionar todo", "Выделить все"),
    row!("Delete Selected", "删除所选", "選択項目を削除", "Auswahl löschen", "حذف المحدد", "Supprimer la sélection", "Eliminar selección", "Удалить выбранное"),
    row!("Rotate 90°", "旋转 90°", "90° 回転", "Um 90° drehen", "تدوير 90°", "Rotation 90°", "Girar 90°", "Повернуть на 90°"),
    row!("Flip to Other Side", "翻到另一面", "裏面へ反転", "Auf andere Seite spiegeln", "قلب إلى الوجه الآخر", "Retourner", "Voltear al otro lado", "Перевернуть на другую сторону"),
    row!("Switch Layer / Add Via", "切换层 / 添加过孔", "レイヤー切替 / ビア追加", "Ebene wechseln / Via setzen", "تبديل الطبقة / إضافة فيا", "Changer de couche / Ajouter un via", "Cambiar capa / Añadir vía", "Сменить слой / Добавить переход"),
    row!("Board Setup…", "板子设置…", "基板設定…", "Platineneinstellungen…", "إعدادات اللوحة…", "Configuration de la carte…", "Configuración de placa…", "Настройки платы…"),
    row!("Run DRC", "运行 DRC", "DRC を実行", "DRC ausführen", "تشغيل DRC", "Lancer DRC", "Ejecutar DRC", "Запустить DRC"),
    row!("Zoom In", "放大", "ズームイン", "Vergrößern", "تكبير", "Zoom avant", "Acercar", "Приблизить"),
    row!("Zoom Out", "缩小", "ズームアウト", "Verkleinern", "تصغير", "Zoom arrière", "Alejar", "Отдалить"),
    row!("Fit Board", "适应板框", "基板全体を表示", "Platine einpassen", "ملاءمة اللوحة", "Ajuster la carte", "Ajustar placa", "Вписать плату"),
    row!("Theme", "主题", "テーマ", "Design", "المظهر", "Thème", "Tema", "Тема"),
    row!("Follow System", "跟随系统", "システム設定に従う", "System folgen", "اتباع النظام", "Suivre le système", "Seguir al sistema", "Как в системе"),
    row!("Light", "浅色", "ライト", "Hell", "فاتح", "Clair", "Claro", "Светлая"),
    row!("Dark", "深色", "ダーク", "Dunkel", "داكن", "Sombre", "Oscuro", "Тёмная"),
    row!("Language", "语言", "言語", "Sprache", "اللغة", "Langue", "Idioma", "Язык"),
    row!("Units", "单位", "単位", "Einheiten", "الوحدات", "Unités", "Unidades", "Единицы"),
    row!("Millimetres (mm)", "毫米 (mm)", "ミリメートル (mm)", "Millimeter (mm)", "مليمتر (mm)", "Millimètres (mm)", "Milímetros (mm)", "Миллиметры (мм)"),
    row!("Mils (0.001 in)", "密耳 (0.001 in)", "ミル (0.001 in)", "Mil (0.001 in)", "مل (0.001 in)", "Mils (0,001 in)", "Mils (0,001 in)", "Милы (0,001 дюйма)"),
    row!("Snap to Grid", "吸附到网格", "グリッドにスナップ", "Am Raster fangen", "الالتصاق بالشبكة", "Aligner sur la grille", "Ajustar a la cuadrícula", "Привязка к сетке"),
    row!("Show Ratsnest", "显示飞线", "ラッツネストを表示", "Fluglinien anzeigen", "إظهار خطوط التوصيل", "Afficher les ratsnest", "Mostrar ratsnest", "Показать линии связей"),
    row!("Visible Layers", "可见图层", "表示レイヤー", "Sichtbare Ebenen", "الطبقات المرئية", "Couches visibles", "Capas visibles", "Видимые слои"),
    row!("Keyboard Shortcuts", "快捷键", "キーボードショートカット", "Tastenkürzel", "اختصارات لوحة المفاتيح", "Raccourcis clavier", "Atajos de teclado", "Горячие клавиши"),
    row!("About FarisEDA", "关于 FarisEDA", "FarisEDA について", "Über FarisEDA", "حول FarisEDA", "À propos de FarisEDA", "Acerca de FarisEDA", "О программе FarisEDA"),
    row!("Width", "线宽", "幅", "Breite", "العرض", "Largeur", "Ancho", "Ширина"),
    row!("Grid", "网格", "グリッド", "Raster", "الشبكة", "Grille", "Cuadrícula", "Сетка"),
    row!("Snap", "吸附", "スナップ", "Fangen", "التصاق", "Aligner", "Ajustar", "Привязка"),
    row!("Fit", "适应", "全体表示", "Einpassen", "ملاءمة", "Ajuster", "Ajustar", "Вписать"),
    row!("Export Gerbers…", "导出 Gerber…", "Gerber を書き出す…", "Gerber exportieren…", "تصدير Gerber…", "Exporter Gerber…", "Exportar Gerber…", "Экспорт Gerber…"),
    row!("Fit board to view (Home)", "整板适应窗口 (Home)", "基板全体を表示 (Home)", "Platine einpassen (Home)", "ملاءمة اللوحة للنافذة (Home)", "Ajuster la carte à la vue (Home)", "Ajustar la placa a la vista (Home)", "Вписать плату в окно (Home)"),
    row!("Undo (Cmd+Z)", "撤销 (Cmd+Z)", "元に戻す (Cmd+Z)", "Rückgängig (Cmd+Z)", "تراجع (Cmd+Z)", "Annuler (Cmd+Z)", "Deshacer (Cmd+Z)", "Отменить (Cmd+Z)"),
    row!("Redo (Cmd+Shift+Z)", "重做 (Cmd+Shift+Z)", "やり直す (Cmd+Shift+Z)", "Wiederholen (Cmd+Shift+Z)", "إعادة (Cmd+Shift+Z)", "Rétablir (Cmd+Shift+Z)", "Rehacer (Cmd+Shift+Z)", "Повторить (Cmd+Shift+Z)"),
    row!("Run design rule check (F9)", "运行设计规则检查 (F9)", "設計ルールチェックを実行 (F9)", "Designregelprüfung ausführen (F9)", "تشغيل فحص قواعد التصميم (F9)", "Vérifier les règles de conception (F9)", "Comprobar reglas de diseño (F9)", "Проверить правила проектирования (F9)"),
    // ---- tools
    row!("Select", "选择", "選択", "Auswahl", "تحديد", "Sélection", "Seleccionar", "Выбор"),
    row!("Route", "布线", "配線", "Leiterbahn", "توجيه", "Routage", "Ruteo", "Трассировка"),
    row!("Via", "过孔", "ビア", "Via", "فيا", "Via", "Vía", "Переход"),
    row!("Net", "网络", "ネット", "Netz", "شبكة", "Filet", "Red", "Цепь"),
    row!("Measure", "测量", "測定", "Messen", "قياس", "Mesure", "Medir", "Измерение"),
    row!("Rect", "矩形", "矩形", "Rechteck", "مستطيل", "Rect", "Rect", "Прямоуг."),
    row!("Poly", "多边形", "多角形", "Polygon", "مضلع", "Poly", "Políg.", "Многоуг."),
    row!("Place", "放置", "配置", "Platzieren", "وضع", "Placer", "Colocar", "Разместить"),
    row!("Select: click or drag a box · drag to move · R rotate · F flip · Del delete · X switch layer · G snap",
        "选择：单击或框选 · 拖动移动 · R 旋转 · F 翻面 · Del 删除 · X 切换层 · G 吸附",
        "選択: クリックまたはドラッグで範囲選択 · ドラッグで移動 · R 回転 · F 反転 · Del 削除 · X レイヤー切替 · G スナップ",
        "Auswahl: klicken oder Rahmen ziehen · ziehen zum Verschieben · R drehen · F spiegeln · Entf löschen · X Ebene wechseln · G fangen",
        "تحديد: انقر أو اسحب لتحديد إطار · اسحب للتحريك · R تدوير · F قلب · Del حذف · X تبديل الطبقة · G التصاق",
        "Sélection : cliquer ou tracer un cadre · glisser pour déplacer · R pivoter · F retourner · Suppr supprimer · X changer de couche · G aligner",
        "Selección: clic o arrastrar para un cuadro · arrastrar para mover · R girar · F voltear · Supr borrar · X cambiar capa · G ajustar",
        "Выбор: клик или рамка · перетаскивание — переместить · R — поворот · F — переворот · Del — удалить · X — слой · G — привязка"),
    row!("Route: click a net pad or start point · click to place · X switch layer + via · Enter/right-click finish · Esc cancel",
        "布线：单击带网络的焊盘或起点 · 单击放置走线 · X 切换层并打过孔 · Enter/右键 结束 · Esc 取消",
        "配線: ネット付きパッドまたは起点をクリック · クリックで配置 · X でレイヤー切替＋ビア · Enter/右クリックで完了 · Esc キャンセル",
        "Leiterbahn: Netz-Pad oder Startpunkt klicken · klicken zum Setzen · X Ebene wechseln + Via · Eingabe/Rechtsklick fertig · Esc abbrechen",
        "توجيه: انقر وسادة شبكة أو نقطة بداية · انقر للوضع · X تبديل الطبقة + فيا · Enter/زر أيمن للإنهاء · Esc إلغاء",
        "Routage : cliquer un pad du filet ou un point de départ · cliquer pour placer · X changer de couche + via · Entrée/clic droit terminer · Échap annuler",
        "Ruteo: clic en un pad de red o punto de inicio · clic para colocar · X cambiar capa + vía · Intro/clic derecho terminar · Esc cancelar",
        "Трассировка: клик по площадке цепи или точке старта · клик — поставить · X сменить слой + переход · Enter/правый клик — завершить · Esc — отмена"),
    row!("Via: click to place a via on the active net · Esc cancel",
        "过孔：单击在当前网络上放置过孔 · Esc 取消",
        "ビア: クリックで現在のネットにビアを配置 · Esc キャンセル",
        "Via: klicken setzt ein Via auf dem aktiven Netz · Esc abbrechen",
        "فيا: انقر لوضع فيا على الشبكة النشطة · Esc إلغاء",
        "Via : cliquer pour placer un via sur le filet actif · Échap annuler",
        "Vía: clic para colocar una vía en la red activa · Esc cancelar",
        "Переход: клик — поставить переход на активной цепи · Esc — отмена"),
    row!("Assign net: click pads to add / remove them from the active net",
        "分配网络：单击焊盘将其加入/移出当前网络",
        "ネット割り当て: パッドをクリックして現在のネットに追加／解除",
        "Netz zuweisen: Pads anklicken, um sie dem aktiven Netz hinzuzufügen/zu entfernen",
        "تعيين الشبكة: انقر الوسادات لإضافتها إلى الشبكة النشطة أو إزالتها",
        "Assigner un filet : cliquer des pads pour les ajouter / retirer du filet actif",
        "Asignar red: clic en pads para añadirlos / quitarlos de la red activa",
        "Назначение цепи: кликайте по площадкам, чтобы добавить/убрать их из активной цепи"),
    row!("Measure: click two points · Esc to clear",
        "测量：单击两个点 · Esc 清除",
        "測定: 2 点をクリック · Esc でクリア",
        "Messen: zwei Punkte klicken · Esc zum Löschen",
        "قياس: انقر نقطتين · Esc للمسح",
        "Mesure : cliquer deux points · Échap pour effacer",
        "Medir: clic en dos puntos · Esc para limpiar",
        "Измерение: кликните две точки · Esc — сбросить"),
    row!("Board outline: drag to draw a rectangular outline",
        "板框：拖动绘制矩形板框",
        "基板外形: ドラッグで矩形の外形を描画",
        "Platinenumriss: ziehen, um ein Rechteck zu zeichnen",
        "حدود اللوحة: اسحب لرسم إطار مستطيل",
        "Contour de carte : glisser pour dessiner un rectangle",
        "Contorno de placa: arrastrar para dibujar un rectángulo",
        "Контур платы: протяните, чтобы нарисовать прямоугольник"),
    row!("Board outline: click to add vertices · double-click / Enter to close · Esc cancel",
        "板框：单击添加顶点 · 双击/Enter 闭合 · Esc 取消",
        "基板外形: クリックで頂点を追加 · ダブルクリック/Enter で閉じる · Esc キャンセル",
        "Platinenumriss: klicken für Eckpunkte · Doppelklick/Enter zum Schließen · Esc abbrechen",
        "حدود اللوحة: انقر لإضافة رؤوس · نقر مزدوج/Enter للإغلاق · Esc إلغاء",
        "Contour de carte : cliquer pour ajouter des sommets · double-clic / Entrée pour fermer · Échap annuler",
        "Contorno de placa: clic para añadir vértices · doble clic / Intro para cerrar · Esc cancelar",
        "Контур платы: клики добавляют вершины · двойной клик / Enter — замкнуть · Esc — отмена"),
    row!("Place: click to place · R rotate · F flip side · Esc cancel",
        "放置：单击放置 · R 旋转 · F 翻面 · Esc 取消",
        "配置: クリックで配置 · R 回転 · F 反転 · Esc キャンセル",
        "Platzieren: klicken zum Setzen · R drehen · F spiegeln · Esc abbrechen",
        "وضع: انقر للوضع · R تدوير · F قلب · Esc إلغاء",
        "Placer : cliquer pour placer · R pivoter · F retourner · Esc annuler",
        "Colocar: clic para colocar · R girar · F voltear · Esc cancelar",
        "Размещение: клик — поставить · R — поворот · F — перевернуть · Esc — отмена"),
    // ---- left panel
    row!("FOOTPRINT LIBRARY", "封装库", "フットプリントライブラリ", "FOOTPRINT-BIBLIOTHEK", "مكتبة البصمات", "BIBLIOTHÈQUE D'EMPREINTES", "BIBLIOTECA DE HUELLAS", "БИБЛИОТЕКА КОРПУСОВ"),
    row!("Resistors", "电阻", "抵抗", "Widerstände", "مقاومات", "Résistances", "Resistencias", "Резисторы"),
    row!("Capacitors", "电容", "コンデンサ", "Kondensatoren", "مكثفات", "Condensateurs", "Condensadores", "Конденсаторы"),
    row!("LEDs", "LED", "LED", "LEDs", "مؤشرات LED", "LED", "LED", "Светодиоды"),
    row!("ICs", "芯片", "IC", "ICs", "دوائر متكاملة", "Circuits intégrés", "Circuitos integrados", "Микросхемы"),
    row!("Connectors", "连接器", "コネクタ", "Steckverbinder", "موصلات", "Connecteurs", "Conectores", "Разъёмы"),
    row!("0402 chip resistor", "0402 贴片电阻", "0402 チップ抵抗", "0402 SMD-Widerstand", "مقاوم 0402 سطحي", "Résistance CMS 0402", "Resistencia SMD 0402", "SMD-резистор 0402"),
    row!("0603 chip resistor", "0603 贴片电阻", "0603 チップ抵抗", "0603 SMD-Widerstand", "مقاوم 0603 سطحي", "Résistance CMS 0603", "Resistencia SMD 0603", "SMD-резистор 0603"),
    row!("0805 chip resistor", "0805 贴片电阻", "0805 チップ抵抗", "0805 SMD-Widerstand", "مقاوم 0805 سطحي", "Résistance CMS 0805", "Resistencia SMD 0805", "SMD-резистор 0805"),
    row!("0603 chip capacitor", "0603 贴片电容", "0603 チップコンデンサ", "0603 SMD-Kondensator", "مكثف 0603 سطحي", "Condensateur CMS 0603", "Condensador SMD 0603", "SMD-конденсатор 0603"),
    row!("0805 chip capacitor", "0805 贴片电容", "0805 チップコンデンサ", "0805 SMD-Kondensator", "مكثف 0805 سطحي", "Condensateur CMS 0805", "Condensador SMD 0805", "SMD-конденсатор 0805"),
    row!("0603 LED, pin 1 = anode, pin 2 = cathode (bar marked)",
        "0603 LED，1 脚 = 阳极，2 脚 = 阴极（带横线标记）",
        "0603 LED、1 番ピン = アノード、2 番ピン = カソード（バー印）",
        "0603 LED, Pin 1 = Anode, Pin 2 = Kathode (mit Balken markiert)",
        "LED 0603، الطرف 1 = الأنود، الطرف 2 = الكاثود (معلّم بشريط)",
        "LED 0603, broche 1 = anode, broche 2 = cathode (repère par un trait)",
        "LED 0603, pin 1 = ánodo, pin 2 = cátodo (marcado con una barra)",
        "Светодиод 0603, вывод 1 = анод, вывод 2 = катод (отмечен полосой)"),
    row!("SOT-23 transistor / small IC, 3 pins",
        "SOT-23 三极管/小芯片，3 脚",
        "SOT-23 トランジスタ／小型 IC、3 ピン",
        "SOT-23 Transistor / kleines IC, 3 Pins",
        "ترانزستور SOT-23 / دائرة صغيرة، 3 أطراف",
        "Transistor SOT-23 / petit CI, 3 broches",
        "Transistor SOT-23 / CI pequeño, 3 pines",
        "Транзистор SOT-23 / малая ИС, 3 вывода"),
    row!("SOIC-8 package, 1.27 mm pitch, 3.9 mm body",
        "SOIC-8 封装，1.27 mm 引脚间距，3.9 mm 体宽",
        "SOIC-8 パッケージ、1.27 mm ピッチ、本体幅 3.9 mm",
        "SOIC-8-Gehäuse, 1,27 mm Raster, 3,9 mm Körper",
        "حزمة SOIC-8، تباعد 1.27 mm، جسم 3.9 mm",
        "Boîtier SOIC-8, pas 1,27 mm, corps 3,9 mm",
        "Encapsulado SOIC-8, paso 1,27 mm, cuerpo 3,9 mm",
        "Корпус SOIC-8, шаг 1,27 мм, ширина корпуса 3,9 мм"),
    row!("DIP-8 through-hole package, 2.54 mm pitch, 7.62 mm row spacing",
        "DIP-8 直插封装，2.54 mm 引脚间距，7.62 mm 行距",
        "DIP-8 スルーホールパッケージ、2.54 mm ピッチ、7.62 mm 列間隔",
        "DIP-8-Durchsteckgehäuse, 2,54 mm Raster, 7,62 mm Reihenabstand",
        "حزمة DIP-8 ثقبية، تباعد 2.54 mm، مسافة الصفوف 7.62 mm",
        "Boîtier DIP-8 traversant, pas 2,54 mm, entraxe des rangées 7,62 mm",
        "Encapsulado DIP-8 pasante, paso 2,54 mm, separación entre filas 7,62 mm",
        "Корпус DIP-8 под сквозной монтаж, шаг 2,54 мм, расстояние между рядами 7,62 мм"),
    row!("1x{} pin header, 2.54 mm pitch, 1.0 mm drill",
        "1x{} 排针，2.54 mm 间距，1.0 mm 钻孔",
        "1x{} ピンヘッダ、2.54 mm ピッチ、1.0 mm 穴径",
        "1x{}-Stiftleiste, 2,54 mm Raster, 1,0 mm Bohrung",
        "رأس دبابيس 1x{}، تباعد 2.54 mm، ثقب 1.0 mm",
        "Barrette 1x{}, pas 2,54 mm, perçage 1,0 mm",
        "Tira de pines 1x{}, paso 2,54 mm, taladro 1,0 mm",
        "Штыревой разъём 1x{}, шаг 2,54 мм, отверстие 1,0 мм"),
    row!("Place Footprint", "放置封装", "フットプリントを配置", "Footprint platzieren", "وضع البصمة", "Placer l'empreinte", "Colocar huella", "Разместить корпус"),
    row!("Select a footprint from the list, then double-click or press Place and click on the board. R rotates, F flips side.",
        "从列表中选择封装，然后双击或点“放置封装”并在板子上单击。R 旋转，F 翻面。",
        "リストからフットプリントを選び、ダブルクリックするか「フットプリントを配置」を押して基板上でクリックします。R で回転、F で面を反転。",
        "Footprint aus der Liste wählen, dann doppelklicken oder „Platzieren“ drücken und auf die Platine klicken. R dreht, F spiegelt die Seite.",
        "اختر بصمة من القائمة ثم انقر نقرًا مزدوجًا أو اضغط «وضع البصمة» وانقر على اللوحة. R للتدوير، F لقلب الوجه.",
        "Choisissez une empreinte dans la liste, puis double-cliquez ou cliquez sur « Placer l'empreinte » et cliquez sur la carte. R pivote, F change de face.",
        "Elige una huella de la lista, luego haz doble clic o pulsa «Colocar huella» y haz clic en la placa. R gira, F voltea la cara.",
        "Выберите корпус из списка, затем дважды щёлкните или нажмите «Разместить корпус» и щёлкните по плате. R — поворот, F — переворот."),
    row!("LAYERS", "图层", "レイヤー", "EBENEN", "الطبقات", "COUCHES", "CAPAS", "СЛОИ"),
    row!("Show / hide layer", "显示/隐藏图层", "レイヤーの表示／非表示", "Ebene ein-/ausblenden", "إظهار/إخفاء الطبقة", "Afficher / masquer la couche", "Mostrar / ocultar capa", "Показать / скрыть слой"),
    row!("Click F.Cu / B.Cu to choose the active routing layer.",
        "单击 F.Cu / B.Cu 选择当前布线层。",
        "F.Cu / B.Cu をクリックして配線レイヤーを選択します。",
        "F.Cu / B.Cu anklicken, um die aktive Leiterbahn-Ebene zu wählen.",
        "انقر F.Cu / B.Cu لاختيار طبقة التوجيه النشطة.",
        "Cliquez sur F.Cu / B.Cu pour choisir la couche de routage active.",
        "Haz clic en F.Cu / B.Cu para elegir la capa de ruteo activa.",
        "Нажмите F.Cu / B.Cu, чтобы выбрать активный слой трассировки."),
    row!("Select a footprint", "选择一个封装", "フットプリントを選択", "Footprint auswählen", "اختر بصمة", "Choisir une empreinte", "Elige una huella", "Выберите корпус"),
    // ---- right panel: tabs & properties
    row!("Properties", "属性", "プロパティ", "Eigenschaften", "الخصائص", "Propriétés", "Propiedades", "Свойства"),
    row!("Nets", "网络", "ネット", "Netze", "الشبكات", "Filets", "Redes", "Цепи"),
    row!("BOARD", "板子", "基板", "PLATINE", "اللوحة", "CARTE", "PLACA", "ПЛАТА"),
    row!("Name", "名称", "名前", "Name", "الاسم", "Nom", "Nombre", "Имя"),
    row!("Size", "尺寸", "サイズ", "Größe", "الحجم", "Taille", "Tamaño", "Размер"),
    row!("not defined", "未定义", "未定義", "nicht definiert", "غير محدد", "non défini", "no definido", "не задан"),
    row!("Outline", "板框", "外形", "Umriss", "الإطار", "Contour", "Contorno", "Контур"),
    row!("{} vertices", "{} 个顶点", "{} 頂点", "{} Eckpunkte", "{} رؤوس", "{} sommets", "{} vértices", "вершин: {}"),
    row!("Contents", "内容", "内容", "Inhalt", "المحتويات", "Contenu", "Contenido", "Содержимое"),
    row!("{} footprints · {} tracks · {} vias", "{} 个封装 · {} 条走线 · {} 个过孔", "フットプリント {} · 配線 {} · ビア {}", "{} Footprints · {} Leiterbahnen · {} Vias", "{} بصمات · {} مسارات · {} فيا", "{} empreintes · {} pistes · {} vias", "{} huellas · {} pistas · {} vías", "Корпусов: {} · дорожек: {} · переходов: {}"),
    row!("Rules", "规则", "ルール", "Regeln", "القواعد", "Règles", "Reglas", "Правила"),
    row!("Width ≥ {} mm · Clearance ≥ {} mm", "线宽 ≥ {} mm · 间距 ≥ {} mm", "幅 ≥ {} mm · クリアランス ≥ {} mm", "Breite ≥ {} mm · Abstand ≥ {} mm", "العرض ≥ {} mm · التباعد ≥ {} mm", "Largeur ≥ {} mm · Isolation ≥ {} mm", "Ancho ≥ {} mm · Holgura ≥ {} mm", "Ширина ≥ {} мм · Зазор ≥ {} мм"),
    row!("Hole ≥ {} mm · Edge ≥ {} mm", "孔径 ≥ {} mm · 板边 ≥ {} mm", "穴径 ≥ {} mm · エッジ ≥ {} mm", "Bohrung ≥ {} mm · Rand ≥ {} mm", "الثقب ≥ {} mm · الحافة ≥ {} mm", "Perçage ≥ {} mm · Bord ≥ {} mm", "Taladro ≥ {} mm · Borde ≥ {} mm", "Отверстие ≥ {} мм · Край ≥ {} мм"),
    row!("Select an item on the board to edit its properties.\nSelect a footprint in the Library to place it.",
        "在板子上选中一个对象即可编辑其属性。\n在封装库中选中封装即可放置。",
        "基板上の項目を選択するとプロパティを編集できます。\nライブラリでフットプリントを選ぶと配置できます。",
        "Element auf der Platine auswählen, um seine Eigenschaften zu bearbeiten.\nFootprint in der Bibliothek auswählen, um ihn zu platzieren.",
        "اختر عنصرًا على اللوحة لتحرير خصائصه.\nاختر بصمة من المكتبة لوضعها.",
        "Sélectionnez un élément sur la carte pour modifier ses propriétés.\nSélectionnez une empreinte dans la bibliothèque pour la placer.",
        "Selecciona un elemento en la placa para editar sus propiedades.\nSelecciona una huella en la biblioteca para colocarla.",
        "Выберите элемент на плате, чтобы изменить его свойства.\nВыберите корпус в библиотеке, чтобы разместить его."),
    row!("SELECTION", "所选对象", "選択", "AUSWAHL", "التحديد", "SÉLECTION", "SELECCIÓN", "ВЫДЕЛЕНИЕ"),
    row!("{} item selected", "已选中 {} 项", "{} 個選択中", "{} Element ausgewählt", "حُدد {} عنصر", "{} élément sélectionné", "{} elemento seleccionado", "Выбран {} элемент"),
    row!("{} items selected", "已选中 {} 项", "{} 個選択中", "{} Elemente ausgewählt", "حُددت {} عناصر", "{} éléments sélectionnés", "{} elementos seleccionados", "Выбрано элементов: {}"),
    row!("Drag to move · R rotate · F flip footprints · Del delete · Arrow keys nudge",
        "拖动移动 · R 旋转 · F 翻面（封装）· Del 删除 · 方向键微调",
        "ドラッグで移動 · R 回転 · F でフットプリント反転 · Del 削除 · 矢印キーで微調整",
        "Ziehen verschiebt · R dreht · F spiegelt Footprints · Entf löscht · Pfeiltasten verschieben schrittweise",
        "اسحب للتحريك · R تدوير · F قلب البصمات · Del حذف · الأسهم للتحريك الدقيق",
        "Glisser pour déplacer · R pivoter · F retourner les empreintes · Suppr supprimer · Flèches pour ajuster",
        "Arrastrar para mover · R girar · F voltear huellas · Supr borrar · Flechas para ajustar",
        "Перетаскивание — переместить · R — поворот · F — перевернуть корпуса · Del — удалить · стрелки — сдвиг"),
    row!("Flip", "翻面", "反転", "Spiegeln", "قلب", "Retourner", "Voltear", "Перевернуть"),
    row!("Delete", "删除", "削除", "Löschen", "حذف", "Supprimer", "Eliminar", "Удалить"),
    row!("FOOTPRINT", "封装", "フットプリント", "FOOTPRINT", "البصمة", "EMPREINTE", "HUELLA", "КОРПУС"),
    row!("Reference", "位号", "リファレンス", "Referenz", "المرجع", "Référence", "Referencia", "Поз. обозначение"),
    row!("Value", "值", "値", "Wert", "القيمة", "Valeur", "Valor", "Номинал"),
    row!("Footprint", "封装", "フットプリント", "Footprint", "البصمة", "Empreinte", "Huella", "Корпус"),
    row!("Rotation", "旋转", "回転", "Drehung", "الدوران", "Rotation", "Rotación", "Поворот"),
    row!("Side", "面", "面", "Seite", "الوجه", "Face", "Cara", "Сторона"),
    row!("Top", "顶层", "表面", "Oben", "علوي", "Dessus", "Superior", "Верх"),
    row!("Bottom", "底层", "裏面", "Unten", "سفلي", "Dessous", "Inferior", "Низ"),
    row!("Pads", "焊盘", "パッド", "Pads", "الوسادات", "Pads", "Pads", "Площадки"),
    row!("R rotate · F flip side · drag to move · Del delete",
        "R 旋转 · F 翻面 · 拖动移动 · Del 删除",
        "R 回転 · F 反転 · ドラッグで移動 · Del 削除",
        "R drehen · F spiegeln · ziehen zum Verschieben · Entf löschen",
        "R تدوير · F قلب · اسحب للتحريك · Del حذف",
        "R pivoter · F retourner · glisser pour déplacer · Suppr supprimer",
        "R girar · F voltear · arrastrar para mover · Supr borrar",
        "R — поворот · F — перевернуть · перетаскивание — переместить · Del — удалить"),
    row!(" THT {} mm", " THT {} mm", " THT {} mm", " THT {} mm", " THT {} mm", " THT {} mm", " THT {} mm", " THT {} мм"),
    row!("TRACK", "走线", "配線", "LEITERBAHN", "المسار", "PISTE", "PISTA", "ДОРОЖКА"),
    row!("Layer", "图层", "レイヤー", "Ebene", "الطبقة", "Couche", "Capa", "Слой"),
    row!("Length", "长度", "長さ", "Länge", "الطول", "Longueur", "Longitud", "Длина"),
    row!("Start", "起点", "始点", "Start", "البداية", "Début", "Inicio", "Начало"),
    row!("End", "终点", "終点", "Ende", "النهاية", "Fin", "Fin", "Конец"),
    row!("Drag to move · R rotates around the selection centre · Del delete",
        "拖动移动 · R 绕选区中心旋转 · Del 删除",
        "ドラッグで移動 · R は選択範囲の中心で回転 · Del 削除",
        "Ziehen verschiebt · R dreht um den Auswahlmittelpunkt · Entf löscht",
        "اسحب للتحريك · R يدور حول مركز التحديد · Del حذف",
        "Glisser pour déplacer · R pivote autour du centre de la sélection · Suppr supprimer",
        "Arrastrar para mover · R gira alrededor del centro de la selección · Supr borrar",
        "Перетаскивание — переместить · R — поворот вокруг центра выделения · Del — удалить"),
    row!("VIA", "过孔", "ビア", "VIA", "الفيا", "VIA", "VÍA", "ПЕРЕХОД"),
    row!("Diameter", "外径", "直径", "Durchmesser", "القطر", "Diamètre", "Diámetro", "Диаметр"),
    row!("Drill", "钻孔", "穴径", "Bohrdurchmesser", "الثقب", "Perçage", "Taladro", "Отверстие"),
    row!("Vias connect the top and bottom copper layers.\nDel delete",
        "过孔用于连接顶层和底层铜皮。\nDel 删除",
        "ビアは表と裏の銅層を接続します。\nDel 削除",
        "Vias verbinden die obere und untere Kupferschicht.\nEntf löschen",
        "تربط الفيا طبقات النحاس العلوية والسفلية.\nDel حذف",
        "Les vias relient les couches de cuivre supérieure et inférieure.\nSuppr supprimer",
        "Las vías conectan las capas de cobre superior e inferior.\nSupr borrar",
        "Переходы соединяют верхний и нижний слои меди.\nDel — удалить"),
    row!("OUTLINE VERTEX {}", "板框顶点 {}", "外形の頂点 {}", "UMRISS-Eckpunkt {}", "رأس الإطار {}", "SOMMET DU CONTOUR {}", "VÉRTICE DEL CONTORNO {}", "ВЕРШИНА КОНТУРА {}"),
    row!("Drag the vertex on the canvas to reshape the board outline.\nDel removes it.",
        "在画布上拖动顶点可调整板框形状。\nDel 删除该顶点。",
        "キャンバス上で頂点をドラッグすると基板外形を変形できます。\nDel で削除します。",
        "Eckpunkt auf der Zeichenfläche ziehen, um den Umriss zu ändern.\nEntf entfernt ihn.",
        "اسحب الرأس على اللوحة لإعادة تشكيل حدود اللوحة.\nDel يحذفه.",
        "Faites glisser le sommet sur le canevas pour modifier le contour.\nSuppr le supprime.",
        "Arrastra el vértice en el lienzo para dar forma al contorno.\nSupr lo elimina.",
        "Перетащите вершину на холсте, чтобы изменить контур платы.\nDel удаляет её."),
    // ---- nets panel
    row!("+ New Net…", "+ 新建网络…", "+ 新しいネット…", "+ Neues Netz…", "+ شبكة جديدة…", "+ Nouveau filet…", "+ Nueva red…", "+ Новая цепь…"),
    row!("Rename…", "重命名…", "名前を変更…", "Umbenennen…", "إعادة تسمية…", "Renommer…", "Renombrar…", "Переименовать…"),
    row!("No nets yet. Create one with “+ New Net…”, then use the Net tool to assign pads.",
        "还没有网络。点“+ 新建网络…”创建一个，再用网络工具给焊盘分配网络。",
        "ネットはまだありません。「+ 新しいネット…」で作成し、ネットツールでパッドに割り当てます。",
        "Noch keine Netze. Mit „+ Neues Netz…“ eines anlegen und dann mit dem Netz-Werkzeug Pads zuweisen.",
        "لا توجد شبكات بعد. أنشئ واحدة عبر «+ شبكة جديدة…» ثم استخدم أداة الشبكة لتعيين الوسادات.",
        "Aucun filet. Créez-en un avec « + Nouveau filet… », puis utilisez l'outil Filet pour assigner les pads.",
        "Aún no hay redes. Crea una con «+ Nueva red…» y luego usa la herramienta Red para asignar pads.",
        "Цепей пока нет. Создайте цепь кнопкой «+ Новая цепь…», затем инструментом «Цепь» назначьте площадки."),
    row!("{} pads", "{} 个焊盘", "{} パッド", "{} Pads", "{} وسادات", "{} pads", "{} pads", "площадок: {}"),
    row!("Click a net to make it active. Double-click to rename. The active net is highlighted on the board and used for new tracks, vias and pad assignment.",
        "单击网络设为当前网络，双击可重命名。当前网络会在板子上高亮，并用于新建走线、过孔和分配焊盘。",
        "クリックでネットを現在のネットにします。ダブルクリックで名前を変更。現在のネットは基板上で強調表示され、新しい配線・ビア・パッド割り当てに使われます。",
        "Netz anklicken, um es zu aktivieren. Doppelklick zum Umbenennen. Das aktive Netz wird auf der Platine hervorgehoben und für neue Leiterbahnen, Vias und Pad-Zuweisungen verwendet.",
        "انقر على شبكة لجعلها نشطة. انقر نقرًا مزدوجًا لإعادة التسمية. تُبرز الشبكة النشطة على اللوحة وتُستخدم للمسارات والفيا الجديدة وتعيين الوسادات.",
        "Cliquez sur un filet pour l'activer. Double-cliquez pour renommer. Le filet actif est mis en évidence sur la carte et utilisé pour les nouvelles pistes, vias et l'assignation des pads.",
        "Haz clic en una red para activarla. Doble clic para renombrar. La red activa se resalta en la placa y se usa para nuevas pistas, vías y asignación de pads.",
        "Нажмите на цепь, чтобы сделать её активной. Двойной клик — переименовать. Активная цепь подсвечивается на плате и используется для новых дорожек, переходов и назначения площадок."),
    // ---- DRC panel
    row!("Not run yet", "尚未运行", "未実行", "Noch nicht ausgeführt", "لم يُشغَّل بعد", "Pas encore lancé", "Aún no ejecutado", "Ещё не запускалось"),
    row!("DRC checks track width, clearance, hole size, edge clearance, open nets and shorts.",
        "DRC 会检查线宽、间距、孔径、铜皮到板边距离、未连接的网络和短路。",
        "DRC は配線幅、クリアランス、穴径、端部クリアランス、未接続ネット、ショートを検査します。",
        "DRC prüft Leiterbahnbreite, Abstand, Bohrungsgröße, Randabstand, offene Netze und Kurzschlüsse.",
        "يفحص DRC عرض المسار، والتباعد، وحجم الثقب، والمسافة عن الحافة، والشبكات المفتوحة، والقصر.",
        "DRC vérifie la largeur des pistes, l'isolation, le diamètre des perçages, la distance au bord, les filets ouverts et les courts-circuits.",
        "DRC comprueba ancho de pista, holgura, tamaño de taladro, distancia al borde, redes abiertas y cortocircuitos.",
        "DRC проверяет ширину дорожек, зазоры, диаметр отверстий, отступ от края, неподключённые цепи и короткие замыкания."),
    row!("{} error · {} warning", "{} 个错误 · {} 个警告", "エラー {} · 警告 {}", "{} Fehler · {} Warnung", "{} خطأ · {} تحذير", "{} erreur · {} avertissement", "{} error · {} aviso", "Ошибок: {} · предупреждений: {}"),
    row!("{} errors · {} warnings", "{} 个错误 · {} 个警告", "エラー {} · 警告 {}", "{} Fehler · {} Warnungen", "{} أخطاء · {} تحذيرات", "{} erreurs · {} avertissements", "{} errores · {} avisos", "Ошибок: {} · предупреждений: {}"),
    row!("out of date", "已过期", "最新ではありません", "veraltet", "قديم", "obsolète", "desactualizado", "устарело"),
    row!("No problems found. The board passes all design rules.",
        "未发现问题，板子符合所有设计规则。",
        "問題は見つかりませんでした。基板はすべての設計ルールを満たしています。",
        "Keine Probleme gefunden. Die Platine erfüllt alle Designregeln.",
        "لم تُعثر على مشاكل. اللوحة تستوفي جميع قواعد التصميم.",
        "Aucun problème détecté. La carte respecte toutes les règles de conception.",
        "No se encontraron problemas. La placa cumple todas las reglas de diseño.",
        "Проблем не найдено. Плата соответствует всем правилам проектирования."),
    // ---- status bar
    row!("Grid: {} mm{}", "网格：{} mm{}", "グリッド: {} mm{}", "Raster: {} mm{}", "الشبكة: {} mm{}", "Grille : {} mm{}", "Cuadrícula: {} mm{}", "Сетка: {} мм{}"),
    row!("Grid: {} mil{}", "网格：{} mil{}", "グリッド: {} mil{}", "Raster: {} mil{}", "الشبكة: {} mil{}", "Grille : {} mil{}", "Cuadrícula: {} mil{}", "Сетка: {} мил{}"),
    row!(" (off)", " (已关)", " (オフ)", " (aus)", " (متوقف)", " (désactivé)", " (desactivado)", " (выкл.)"),
    row!("Layer: {}", "图层：{}", "レイヤー: {}", "Ebene: {}", "الطبقة: {}", "Couche : {}", "Capa: {}", "Слой: {}"),
    row!("Net: {}", "网络：{}", "ネット: {}", "Netz: {}", "الشبكة: {}", "Filet : {}", "Red: {}", "Цепь: {}"),
    row!("DRC: clean", "DRC：通过", "DRC: クリーン", "DRC: sauber", "DRC: سليم", "DRC : OK", "DRC: limpio", "DRC: чисто"),
    // ---- canvas status messages
    row!("That pad has no net — assign one first (Net tool or Nets panel).",
        "这个焊盘还没有网络——请先给它分配网络（网络工具或网络面板）。",
        "このパッドにはネットがありません。先にネットを割り当ててください（ネットツールまたはネットパネル）。",
        "Dieses Pad hat kein Netz – weisen Sie zuerst eines zu (Netz-Werkzeug oder Netz-Panel).",
        "هذه الوسادة بلا شبكة — عيّن شبكة أولًا (أداة الشبكة أو لوحة الشبكات).",
        "Ce pad n'a pas de filet — assignez-en un d'abord (outil Filet ou panneau Filets).",
        "Este pad no tiene red: asígnale una primero (herramienta Red o panel Redes).",
        "У этой площадки нет цепи — сначала назначьте цепь (инструмент «Цепь» или панель «Цепи»)."),
    row!("Select a net in the Nets panel, or click a pad that has a net.",
        "请先在网络面板中选择一个网络，或单击一个已有网络的焊盘。",
        "ネットパネルでネットを選択するか、ネットのあるパッドをクリックしてください。",
        "Wählen Sie ein Netz im Netz-Panel oder klicken Sie ein Pad mit Netz an.",
        "اختر شبكة من لوحة الشبكات، أو انقر وسادة لها شبكة.",
        "Sélectionnez un filet dans le panneau Filets ou cliquez un pad ayant un filet.",
        "Selecciona una red en el panel Redes o haz clic en un pad que tenga red.",
        "Выберите цепь на панели «Цепи» или нажмите на площадку с цепью."),
    row!("Via placed without a net — select a net first to route through vias.",
        "过孔未分配网络——请先选择网络，以便通过过孔布线。",
        "ネットなしでビアを配置しました。ビアで配線するには先にネットを選択してください。",
        "Via ohne Netz gesetzt – wählen Sie zuerst ein Netz, um über Vias zu routen.",
        "وُضعت الفيا دون شبكة — اختر شبكة أولًا للتوجيه عبر الفيا.",
        "Via placé sans filet — sélectionnez d'abord un filet pour router via les vias.",
        "Vía colocada sin red: selecciona una red primero para rutear con vías.",
        "Переход создан без цепи — сначала выберите цепь для трассировки через переходы."),
    row!("Create or select a net in the Nets panel first.",
        "请先在网络面板中创建或选择一个网络。",
        "先にネットパネルでネットを作成または選択してください。",
        "Erstellen oder wählen Sie zuerst ein Netz im Netz-Panel.",
        "أنشئ شبكة أو اخترها في لوحة الشبكات أولًا.",
        "Créez ou sélectionnez d'abord un filet dans le panneau Filets.",
        "Crea o selecciona primero una red en el panel Redes.",
        "Сначала создайте или выберите цепь на панели «Цепи»."),
    row!("Removed {}.{} from {}", "已将 {}.{} 移出 {}", "{}.{} を {} から削除しました", "{}.{} aus {} entfernt", "أُزيل {}.{} من {}", "{}.{} retiré de {}", "{}.{} quitado de {}", "{}.{} удалён из {}"),
    row!("Assigned {}.{} to {}", "已将 {}.{} 分配到 {}", "{}.{} を {} に割り当てました", "{}.{} {} zugewiesen", "أُسند {}.{} إلى {}", "{}.{} assigné à {}", "{}.{} asignado a {}", "{}.{} назначен цепи {}"),
    row!("Placed {} at {}, {} mm", "已放置 {} 于 {}, {} mm", "{} を {}, {} mm に配置", "{} bei {}, {} mm platziert", "وُضع {} عند {}, {} mm", "{} placé à {}, {} mm", "{} colocado en {}, {} mm", "{} размещён в {}, {} мм"),
    row!("Distance: {} mm", "距离：{} mm", "距離: {} mm", "Abstand: {} mm", "المسافة: {} mm", "Distance : {} mm", "Distancia: {} mm", "Расстояние: {} мм"),
    // ---- dialogs: new board / board setup
    row!("New Board", "新建板子", "新規基板", "Neue Platine", "لوحة جديدة", "Nouvelle carte", "Nueva placa", "Новая плата"),
    row!("Board name", "板子名称", "基板名", "Platinenname", "اسم اللوحة", "Nom de la carte", "Nombre de la placa", "Название платы"),
    row!("Height", "高度", "高さ", "Höhe", "الارتفاع", "Hauteur", "Alto", "Высота"),
    row!("Create Board", "创建板子", "基板を作成", "Platine erstellen", "إنشاء اللوحة", "Créer la carte", "Crear placa", "Создать плату"),
    row!("Cancel", "取消", "キャンセル", "Abbrechen", "إلغاء", "Annuler", "Cancelar", "Отмена"),
    row!("Untitled", "未命名", "無題", "Unbenannt", "بلا عنوان", "Sans titre", "Sin título", "Без названия"),
    row!("Board Setup", "板子设置", "基板設定", "Platineneinstellungen", "إعدادات اللوحة", "Configuration de la carte", "Configuración de placa", "Настройки платы"),
    row!("Outline has {} vertices (not a rectangle). Reshape it on the canvas with the Rect / Poly outline tools.",
        "板框有 {} 个顶点（不是矩形）。请用画布上的矩形/多边形板框工具重新绘制。",
        "外形は {} 頂点で矩形ではありません。キャンバス上の矩形／多角形外形ツールで描き直してください。",
        "Der Umriss hat {} Eckpunkte (kein Rechteck). Formen Sie ihn mit den Rechteck-/Polygon-Werkzeugen auf der Zeichenfläche neu.",
        "للإطار {} رؤوس (وليس مستطيلًا). أعد تشكيله على اللوحة بأداتي الإطار المستطيل/المضلع.",
        "Le contour a {} sommets (pas un rectangle). Redessinez-le sur le canevas avec les outils Rect / Poly.",
        "El contorno tiene {} vértices (no es un rectángulo). Redibújalo en el lienzo con las herramientas Rect / Políg.",
        "У контура {} вершин (это не прямоугольник). Перечертите его на холсте инструментами «Прямоуг.» / «Многоуг.»."),
    row!("DESIGN RULES", "设计规则", "設計ルール", "DESIGNREGELN", "قواعد التصميم", "RÈGLES DE CONCEPTION", "REGLAS DE DISEÑO", "ПРАВИЛА ПРОЕКТИРОВАНИЯ"),
    row!("Minimum track width", "最小线宽", "最小配線幅", "Minimale Leiterbahnbreite", "الحد الأدنى لعرض المسار", "Largeur de piste min.", "Ancho mínimo de pista", "Мин. ширина дорожки"),
    row!("Minimum clearance", "最小间距", "最小クリアランス", "Minimaler Abstand", "الحد الأدنى للتباعد", "Isolation min.", "Holgura mínima", "Мин. зазор"),
    row!("Minimum drill hole", "最小钻孔", "最小穴径", "Minimaler Bohrdurchmesser", "الحد الأدنى لثقب الحفر", "Perçage min.", "Taladro mínimo", "Мин. диаметр отверстия"),
    row!("Edge clearance", "板边间距", "端部クリアランス", "Randabstand", "التباعد عن الحافة", "Distance au bord", "Holgura al borde", "Отступ от края"),
    row!("Rules are checked by DRC (F9).", "规则由 DRC 检查 (F9)。", "ルールは DRC (F9) で検査されます。", "Regeln werden per DRC (F9) geprüft.", "تفحص القواعد عبر DRC (F9).", "Les règles sont vérifiées par DRC (F9).", "Las reglas se comprueban con DRC (F9).", "Правила проверяются DRC (F9)."),
    row!("Apply", "应用", "適用", "Übernehmen", "تطبيق", "Appliquer", "Aplicar", "Применить"),
    // ---- dialogs: export
    row!("Export Gerber Package", "导出 Gerber 包", "Gerber パッケージを書き出す", "Gerber-Paket exportieren", "تصدير حزمة Gerber", "Exporter le paquet Gerber", "Exportar paquete Gerber", "Экспорт пакета Gerber"),
    row!("Selected layers are written as Gerber RS-274X / Excellon files into a single ZIP archive.",
        "所选图层将写成 Gerber RS-274X / Excellon 文件，并打包进一个 ZIP 压缩包。",
        "選択したレイヤーを Gerber RS-274X / Excellon ファイルとして 1 つの ZIP にまとめます。",
        "Die gewählten Ebenen werden als Gerber-RS-274X-/Excellon-Dateien in ein einzelnes ZIP-Archiv geschrieben.",
        "تُكتب الطبقات المحددة كملفات Gerber RS-274X / Excellon في أرشيف ZIP واحد.",
        "Les couches sélectionnées sont écrites en fichiers Gerber RS-274X / Excellon dans une seule archive ZIP.",
        "Las capas seleccionadas se escriben como archivos Gerber RS-274X / Excellon en un único ZIP.",
        "Выбранные слои записываются как файлы Gerber RS-274X / Excellon в один ZIP-архив."),
    row!("copper top", "顶层铜皮", "表面銅箔", "Kupfer oben", "نحاس علوي", "cuivre dessus", "cobre superior", "медь сверху"),
    row!("copper bottom", "底层铜皮", "裏面銅箔", "Kupfer unten", "نحاس سفلي", "cuivre dessous", "cobre inferior", "медь снизу"),
    row!("top silkscreen", "顶层丝印", "表面シルク", "Siebdruck oben", "طباعة حريرية علوية", "sérigraphie dessus", "serigrafía superior", "шелкография сверху"),
    row!("bottom silkscreen", "底层丝印", "裏面シルク", "Siebdruck unten", "طباعة حريرية سفلية", "sérigraphie dessous", "serigrafía inferior", "шелкография снизу"),
    row!("top solder mask openings", "顶层阻焊开窗", "表面ソルダーマスク開口", "Lötstoppmasken-Öffnungen oben", "فتحات قناع اللحام العلوية", "ouvertures de masque de soudure dessus", "aberturas de máscara de soldadura superior", "окна паяльной маски сверху"),
    row!("bottom solder mask openings", "底层阻焊开窗", "裏面ソルダーマスク開口", "Lötstoppmasken-Öffnungen unten", "فتحات قناع اللحام السفلية", "ouvertures de masque de soudure dessous", "aberturas de máscara de soldadura inferior", "окна паяльной маски снизу"),
    row!("board outline", "板框", "基板外形", "Platinenumriss", "حدود اللوحة", "contour de carte", "contorno de placa", "контур платы"),
    row!("drill file (Excellon)", "钻孔文件 (Excellon)", "ドリルファイル (Excellon)", "Bohrdaten (Excellon)", "ملف الحفر (Excellon)", "fichier de perçage (Excellon)", "archivo de taladro (Excellon)", "файл сверловки (Excellon)"),
    row!("Output file", "输出文件", "出力ファイル", "Ausgabedatei", "ملف الإخراج", "Fichier de sortie", "Archivo de salida", "Выходной файл"),
    row!("Browse…", "浏览…", "参照…", "Durchsuchen…", "استعراض…", "Parcourir…", "Examinar…", "Обзор…"),
    row!("Export", "导出", "書き出す", "Exportieren", "تصدير", "Exporter", "Exportar", "Экспорт"),
    row!("Export Gerber ZIP", "导出 Gerber ZIP", "Gerber ZIP を書き出す", "Gerber-ZIP exportieren", "تصدير Gerber ZIP", "Exporter le ZIP Gerber", "Exportar ZIP Gerber", "Экспорт Gerber ZIP"),
    row!("ZIP archive", "ZIP 压缩包", "ZIP アーカイブ", "ZIP-Archiv", "أرشيف ZIP", "archive ZIP", "archivo ZIP", "ZIP-архив"),
    row!("Export Complete", "导出完成", "書き出し完了", "Export abgeschlossen", "اكتمل التصدير", "Export terminé", "Exportación completada", "Экспорт завершён"),
    row!("Exported {} files to:\n{}", "已导出 {} 个文件到：\n{}", "{} 個のファイルを書き出しました:\n{}", "{} Dateien exportiert nach:\n{}", "تم تصدير {} ملفات إلى:\n{}", "{} fichiers exportés vers :\n{}", "{} archivos exportados a:\n{}", "Экспортировано файлов: {} в:\n{}"),
    row!("{} bytes", "{} 字节", "{} バイト", "{} Bytes", "{} بايت", "{} octets", "{} bytes", "байт: {}"),
    row!("OK", "确定", "OK", "OK", "موافق", "OK", "Aceptar", "ОК"),
    row!("Show in Finder", "在访达中显示", "Finder で表示", "Im Finder zeigen", "إظهار في Finder", "Afficher dans le Finder", "Mostrar en Finder", "Показать в Finder"),
    // ---- dialogs: nets
    row!("New Net", "新建网络", "新しいネット", "Neues Netz", "شبكة جديدة", "Nouveau filet", "Nueva red", "Новая цепь"),
    row!("Rename Net", "重命名网络", "ネットの名前を変更", "Netz umbenennen", "إعادة تسمية الشبكة", "Renommer le filet", "Renombrar red", "Переименовать цепь"),
    row!("Net name", "网络名称", "ネット名", "Netzname", "اسم الشبكة", "Nom du filet", "Nombre de la red", "Название цепи"),
    row!("Create", "创建", "作成", "Erstellen", "إنشاء", "Créer", "Crear", "Создать"),
    row!("Rename", "重命名", "名前を変更", "Umbenennen", "إعادة تسمية", "Renommer", "Renombrar", "Переименовать"),
    row!("Net name cannot be empty.", "网络名称不能为空。", "ネット名は空にできません。", "Der Netzname darf nicht leer sein.", "لا يمكن أن يكون اسم الشبكة فارغًا.", "Le nom du filet ne peut pas être vide.", "El nombre de la red no puede estar vacío.", "Имя цепи не может быть пустым."),
    row!("A net named “{}” already exists.", "名为“{}”的网络已存在。", "「{}」というネットは既に存在します。", "Ein Netz namens „{}“ existiert bereits.", "توجد شبكة باسم «{}» بالفعل.", "Un filet nommé « {} » existe déjà.", "Ya existe una red llamada «{}».", "Цепь с именем «{}» уже существует."),
    row!("Delete Net", "删除网络", "ネットを削除", "Netz löschen", "حذف الشبكة", "Supprimer le filet", "Eliminar red", "Удалить цепь"),
    row!("Delete net “{}”? Its pads will be unassigned and tracks/vias stay but lose their net.",
        "删除网络“{}”？它的焊盘将变为未分配，走线/过孔会保留但失去所属网络。",
        "ネット「{}」を削除しますか？パッドの割り当ては解除され、配線・ビアは残りますがネットから外れます。",
        "Netz „{}“ löschen? Seine Pads werden freigegeben; Leiterbahnen/Vias bleiben, verlieren aber ihr Netz.",
        "حذف الشبكة «{}»؟ ستُلغى وساداتها وتبقى المسارات والفيا لكن دون شبكة.",
        "Supprimer le filet « {} » ? Ses pads seront désassignés et les pistes/vias resteront mais perdront leur filet.",
        "¿Eliminar la red «{}»? Sus pads quedarán sin asignar y las pistas/vías se conservarán pero perderán su red.",
        "Удалить цепь «{}»? Её площадки останутся без цепи, а дорожки и переходы сохранятся, но потеряют цепь."),
    // ---- dialogs: unsaved changes / shortcuts / about
    row!("Unsaved Changes", "未保存的更改", "未保存の変更", "Ungespeicherte Änderungen", "تغييرات غير محفوظة", "Modifications non enregistrées", "Cambios sin guardar", "Несохранённые изменения"),
    row!("“{}” has unsaved changes.\nSave them before quitting?",
        "“{}”有未保存的更改。\n退出前要保存吗？",
        "「{}」に未保存の変更があります。\n終了する前に保存しますか？",
        "„{}“ hat ungespeicherte Änderungen.\nVor dem Beenden speichern?",
        "«{}» يحتوي تغييرات غير محفوظة.\nهل تحفظها قبل الإنهاء؟",
        "« {} » contient des modifications non enregistrées.\nLes enregistrer avant de quitter ?",
        "«{}» tiene cambios sin guardar.\n¿Guardarlos antes de salir?",
        "В «{}» есть несохранённые изменения.\nСохранить их перед выходом?"),
    row!("“{}” has unsaved changes.\nSave them before {}?",
        "“{}”有未保存的更改。\n{}之前要保存吗？",
        "「{}」に未保存の変更があります。\n{}前に保存しますか？",
        "„{}“ hat ungespeicherte Änderungen.\nVor dem {} speichern?",
        "«{}» يحتوي تغييرات غير محفوظة.\nهل تحفظها قبل {}؟",
        "« {} » contient des modifications non enregistrées.\nLes enregistrer avant de {} ?",
        "«{}» tiene cambios sin guardar.\n¿Guardarlos antes de {}?",
        "В «{}» есть несохранённые изменения.\nСохранить их перед {}?"),
    row!("opening another board", "打开其他板子", "別の基板を開く", "Öffnen einer anderen Platine", "فتح لوحة أخرى", "ouvrir une autre carte", "abrir otra placa", "открытием другой платы"),
    row!("starting a new board", "新建板子", "新しい基板の作成", "Erstellen einer neuen Platine", "بدء لوحة جديدة", "créer une nouvelle carte", "crear una placa nueva", "созданием новой платы"),
    row!("Discard", "不保存", "破棄", "Verwerfen", "تجاهل", "Abandonner", "Descartar", "Не сохранять"),
    row!("Select / Route / Via / Net / Measure / Rect / Poly tools",
        "选择 / 布线 / 过孔 / 网络 / 测量 / 矩形 / 多边形工具",
        "選択 / 配線 / ビア / ネット / 測定 / 矩形 / 多角形ツール",
        "Werkzeuge Auswahl / Leiterbahn / Via / Netz / Messen / Rechteck / Polygon",
        "أدوات التحديد / التوجيه / الفيا / الشبكة / القياس / المستطيل / المضلع",
        "Outils Sélection / Routage / Via / Filet / Mesure / Rect / Poly",
        "Herramientas Seleccionar / Ruteo / Vía / Red / Medir / Rect / Políg.",
        "Инструменты: Выбор / Трассировка / Переход / Цепь / Измерение / Прямоуг. / Многоуг."),
    row!("Switch copper layer (drops a via while routing)",
        "切换铜层（布线中会同时打过孔）",
        "銅層を切り替え（配線中はビアも配置）",
        "Kupfer-Ebene wechseln (setzt beim Routen ein Via)",
        "تبديل طبقة النحاس (يضع فيا أثناء التوجيه)",
        "Changer de couche cuivre (place un via pendant le routage)",
        "Cambiar capa de cobre (coloca una vía al rutear)",
        "Переключить медный слой (при трассировке ставит переход)"),
    row!("Rotate selection, or rotate the footprint being placed",
        "旋转所选对象，或旋转正在放置的封装",
        "選択項目を回転、または配置中のフットプリントを回転",
        "Auswahl drehen oder den gerade platzierten Footprint drehen",
        "تدوير التحديد أو البصمة الجاري وضعها",
        "Pivoter la sélection ou l'empreinte en cours de placement",
        "Girar la selección o la huella que se está colocando",
        "Повернуть выделенное или размещаемый корпус"),
    row!("Flip footprints to the other side, or flip the one being placed",
        "将封装翻到另一面，或翻转正在放置的封装",
        "フットプリントを裏面へ反転、または配置中のものを反転",
        "Footprints auf die andere Seite spiegeln oder den gerade platzierten spiegeln",
        "قلب البصمات إلى الوجه الآخر أو قلب البصمة الجاري وضعها",
        "Retourner les empreintes ou celle en cours de placement",
        "Voltear huellas al otro lado o la que se está colocando",
        "Перевернуть корпуса на другую сторону или размещаемый корпус"),
    row!("Delete selection", "删除所选对象", "選択項目を削除", "Auswahl löschen", "حذف التحديد", "Supprimer la sélection", "Eliminar la selección", "Удалить выделенное"),
    row!("Cancel the current tool or clear selection",
        "取消当前工具或清除选择",
        "現在のツールをキャンセル、または選択を解除",
        "Aktuelles Werkzeug abbrechen oder Auswahl aufheben",
        "إلغاء الأداة الحالية أو مسح التحديد",
        "Annuler l'outil en cours ou effacer la sélection",
        "Cancelar la herramienta actual o limpiar la selección",
        "Отменить текущий инструмент или снять выделение"),
    row!("Finish the route, or close a polygon outline",
        "结束布线，或闭合多边形板框",
        "配線を完了、または多角形の外形を閉じる",
        "Leiterbahn abschließen oder Polygon-Umriss schließen",
        "إنهاء المسار أو إغلاق إطار المضلع",
        "Terminer la piste ou fermer un contour polygonal",
        "Terminar la pista o cerrar un contorno poligonal",
        "Завершить дорожку или замкнуть многоугольный контур"),
    row!("Toggle grid snapping", "开关网格吸附", "グリッドスナップの切り替え", "Rasterfang umschalten", "تبديل الالتصاق بالشبكة", "Activer/désactiver l'alignement sur la grille", "Activar/desactivar el ajuste a la cuadrícula", "Переключить привязку к сетке"),
    row!("Fit the board in view", "整板适应窗口", "基板全体を表示", "Platine in die Ansicht einpassen", "ملاءمة اللوحة في العرض", "Ajuster la carte à la vue", "Ajustar la placa a la vista", "Вписать плату в окно"),
    row!("Zoom in / out", "放大 / 缩小", "ズームイン／アウト", "Vergrößern / Verkleinern", "تكبير / تصغير", "Zoom avant / arrière", "Acercar / alejar", "Приблизить / отдалить"),
    row!("Wheel / pinch", "滚轮 / 双指", "ホイール／ピンチ", "Mausrad / Pinch", "عجلة / قرص", "Molette / pincement", "Rueda / pellizco", "Колесо / щипок"),
    row!("Middle drag", "中键拖动", "中ドラッグ", "Mittlere Maustaste", "سحب الزر الأوسط", "Glisser molette", "Arrastrar botón central", "Перетаскивание средней кнопкой"),
    row!("Arrow keys", "方向键", "矢印キー", "Pfeiltasten", "مفاتيح الأسهم", "Flèches", "Teclas de flecha", "Стрелки"),
    row!("{}  —  {}  ({})", "{}  —  {}  ({})", "{}  —  {}  ({})", "{}  —  {}  ({})", "{}  —  {}  ({})", "{}  —  {}  ({})", "{}  —  {}  ({})", "{}  —  {}  ({})"),
    row!("Zoom at the cursor", "以光标为中心缩放", "カーソル位置でズーム", "Am Mauszeiger zoomen", "التكبير عند المؤشر", "Zoom au curseur", "Zoom en el cursor", "Масштабирование у курсора"),
    row!("Pan the view", "平移视图", "表示をパン", "Ansicht verschieben", "تحريك العرض", "Déplacer la vue", "Desplazar la vista", "Панорамирование вида"),
    row!("Nudge selection by one grid step (Shift = 5×)",
        "按一个网格步长微调所选对象（Shift = 5 倍）",
        "選択項目をグリッド 1 目盛り移動（Shift で 5 倍）",
        "Auswahl um ein Rastermaß verschieben (Umschalt = 5×)",
        "تحريك التحديد بخطوة شبكة واحدة (Shift = 5×)",
        "Déplacer la sélection d'un pas de grille (Maj = 5×)",
        "Mover la selección un paso de cuadrícula (Mayús = 5×)",
        "Сдвинуть выделенное на один шаг сетки (Shift = 5×)"),
    row!("Undo / Redo", "撤销 / 重做", "元に戻す／やり直す", "Rückgängig / Wiederholen", "تراجع / إعادة", "Annuler / Rétablir", "Deshacer / Rehacer", "Отменить / Повторить"),
    row!("Select all", "全选", "すべて選択", "Alles auswählen", "تحديد الكل", "Tout sélectionner", "Seleccionar todo", "Выделить все"),
    row!("Save / Save As", "保存 / 另存为", "保存／名前を付けて保存", "Speichern / Speichern unter", "حفظ / حفظ باسم", "Enregistrer / Enregistrer sous", "Guardar / Guardar como", "Сохранить / Сохранить как"),
    row!("New Board / Open Board", "新建板子 / 打开板子", "新規基板／基板を開く", "Neue Platine / Platine öffnen", "لوحة جديدة / فتح لوحة", "Nouvelle carte / Ouvrir une carte", "Nueva placa / Abrir placa", "Новая плата / Открыть плату"),
    row!("Run design rule check", "运行设计规则检查", "設計ルールチェックを実行", "Designregelprüfung ausführen", "تشغيل فحص قواعد التصميم", "Lancer la vérification des règles de conception", "Ejecutar la comprobación de reglas de diseño", "Запустить проверку правил проектирования"),
    row!("Routing: click a net pad or empty start point, click to place corners, press X to drop a via and switch layer, then click a pad on the same net (or press Enter / double-click) to finish. Assign nets to pads with the Net tool (4) and the Nets panel.",
        "布线：单击带网络的焊盘或空白起点，逐次单击放置拐角，按 X 打过孔并切换层，然后点击同一网络上的焊盘（或按 Enter / 双击）结束。用网络工具 (4) 和网络面板给焊盘分配网络。",
        "配線: ネット付きパッドまたは空白の起点をクリックし、クリックで角を配置、X でビアを打ってレイヤーを切り替え、同じネットのパッドをクリック（または Enter／ダブルクリック）で完了します。パッドへのネット割り当てはネットツール (4) とネットパネルで行います。",
        "Leiterbahn: Netz-Pad oder leeren Startpunkt klicken, durch Klicken Ecken setzen, X drückt ein Via und wechselt die Ebene, dann ein Pad desselben Netzes klicken (oder Eingabe / Doppelklick) zum Abschließen. Netze weisen Sie Pads mit dem Netz-Werkzeug (4) und dem Netz-Panel zu.",
        "التوجيه: انقر وسادة شبكة أو نقطة بداية فارغة، وانقر لوضع الزوايا، واضغط X لوضع فيا وتبديل الطبقة، ثم انقر وسادة على الشبكة نفسها (أو اضغط Enter / نقرًا مزدوجًا) للإنهاء. عيّن الشبكات للوسادات بأداة الشبكة (4) ولوحة الشبكات.",
        "Routage : cliquez un pad de filet ou un point de départ vide, cliquez pour placer les angles, appuyez sur X pour poser un via et changer de couche, puis cliquez un pad du même filet (ou Entrée / double-clic) pour terminer. Assignez les filets aux pads avec l'outil Filet (4) et le panneau Filets.",
        "Ruteo: haz clic en un pad de red o en un punto de inicio vacío, clic para colocar esquinas, pulsa X para poner una vía y cambiar de capa, luego haz clic en un pad de la misma red (o pulsa Intro / doble clic) para terminar. Asigna redes a los pads con la herramienta Red (4) y el panel Redes.",
        "Трассировка: нажмите на площадку цепи или пустую точку старта, кликами расставляйте углы, X ставит переход и меняет слой, затем нажмите на площадку той же цепи (или Enter / двойной клик) для завершения. Назначайте цепи площадкам инструментом «Цепь» (4) и панелью «Цепи»."),
    row!("Close", "关闭", "閉じる", "Schließen", "إغلاق", "Fermer", "Cerrar", "Закрыть"),
    row!("A desktop EDA app for PCB design: footprint library, 2-layer layout, interactive routing, DRC and Gerber export.",
        "一款用于 PCB 设计的桌面 EDA 应用：封装库、双层布局、交互式布线、DRC 和 Gerber 导出。",
        "PCB 設計向けのデスクトップ EDA アプリ: フットプリントライブラリ、2 層レイアウト、対話的配線、DRC、Gerber 出力。",
        "Eine Desktop-EDA-App für das PCB-Design: Footprint-Bibliothek, 2-Lagen-Layout, interaktives Routing, DRC und Gerber-Export.",
        "تطبيق EDA سطح مكتب لتصميم ثنائي الطباعة: مكتبة بصمات، تخطيط ثنائي الطبقات، توجيه تفاعلي، DRC وتصدير Gerber.",
        "Une application EDA de bureau pour la conception de PCB : bibliothèque d'empreintes, routage 2 couches, routage interactif, DRC et export Gerber.",
        "Una app de escritorio EDA para diseño de PCB: biblioteca de huellas, diseño de 2 capas, ruteo interactivo, DRC y exportación Gerber.",
        "Настольное EDA-приложение для проектирования печатных плат: библиотека корпусов, двухслойная компоновка, интерактивная трассировка, DRC и экспорт Gerber."),
    row!("Built with Rust and egui.", "使用 Rust 和 egui 构建。", "Rust と egui で構築。", "Erstellt mit Rust und egui.", "بُني باستخدام Rust و egui.", "Construit avec Rust et egui.", "Creado con Rust y egui.", "Создано на Rust и egui."),
    row!("Board format: .fedproj (JSON) · Export: Gerber RS-274X + Excellon drill",
        "工程格式：.fedproj (JSON) · 导出：Gerber RS-274X + Excellon 钻孔",
        "基板形式: .fedproj (JSON) · 出力: Gerber RS-274X + Excellon ドリル",
        "Platinenformat: .fedproj (JSON) · Export: Gerber RS-274X + Excellon-Bohrdaten",
        "صيغة اللوحة: .fedproj (JSON) · التصدير: Gerber RS-274X + حفر Excellon",
        "Format de carte : .fedproj (JSON) · Export : Gerber RS-274X + perçage Excellon",
        "Formato de placa: .fedproj (JSON) · Exportación: Gerber RS-274X + taladro Excellon",
        "Формат платы: .fedproj (JSON) · Экспорт: Gerber RS-274X + сверловка Excellon"),
    // ---- file operations in app.rs
    row!("Open Board", "打开板子", "基板を開く", "Platine öffnen", "فتح اللوحة", "Ouvrir une carte", "Abrir placa", "Открыть плату"),
    row!("FarisEDA project", "FarisEDA 工程", "FarisEDA プロジェクト", "FarisEDA-Projekt", "مشروع FarisEDA", "projet FarisEDA", "proyecto FarisEDA", "проект FarisEDA"),
    row!("All files", "所有文件", "すべてのファイル", "Alle Dateien", "كل الملفات", "Tous les fichiers", "Todos los archivos", "Все файлы"),
    row!("Could not open {}:\n{}", "无法打开 {}：\n{}", "{} を開けませんでした:\n{}", "{} konnte nicht geöffnet werden:\n{}", "تعذّر فتح {}:\n{}", "Impossible d'ouvrir {} :\n{}", "No se pudo abrir {}:\n{}", "Не удалось открыть {}:\n{}"),
    row!("Saved {}", "已保存 {}", "{} を保存しました", "{} gespeichert", "حُفظ {}", "{} enregistré", "{} guardado", "Сохранено: {}"),
    row!("Could not save:\n{}", "保存失败：\n{}", "保存できませんでした:\n{}", "Speichern fehlgeschlagen:\n{}", "تعذّر الحفظ:\n{}", "Échec de l'enregistrement :\n{}", "No se pudo guardar:\n{}", "Не удалось сохранить:\n{}"),
    row!("Save Board As", "另存板子", "基板を別名で保存", "Platine speichern unter", "حفظ اللوحة باسم", "Enregistrer la carte sous", "Guardar placa como", "Сохранить плату как"),
    row!("Select at least one layer to export.", "请至少选择一个要导出的图层。", "書き出すレイヤーを 1 つ以上選択してください。", "Wählen Sie mindestens eine Ebene zum Exportieren.", "اختر طبقة واحدة على الأقل للتصدير.", "Sélectionnez au moins une couche à exporter.", "Selecciona al menos una capa para exportar.", "Выберите хотя бы один слой для экспорта."),
    row!("Choose an output file.", "请选择输出文件。", "出力ファイルを指定してください。", "Wählen Sie eine Ausgabedatei.", "اختر ملف إخراج.", "Choisissez un fichier de sortie.", "Elige un archivo de salida.", "Выберите выходной файл."),
    row!("Exported Gerber package: {}", "已导出 Gerber 包：{}", "Gerber パッケージを書き出しました: {}", "Gerber-Paket exportiert: {}", "صُدّرت حزمة Gerber: {}", "Paquet Gerber exporté : {}", "Paquete Gerber exportado: {}", "Пакет Gerber экспортирован: {}"),
    row!("Export failed: {}", "导出失败：{}", "書き出しに失敗しました: {}", "Export fehlgeschlagen: {}", "فشل التصدير: {}", "Échec de l'export : {}", "Error al exportar: {}", "Ошибка экспорта: {}"),
    row!("A board outline needs at least 3 vertices.", "板框至少需要 3 个顶点。", "基板外形には 3 つ以上の頂点が必要です。", "Ein Platinenumriss braucht mindestens 3 Eckpunkte.", "يحتاج إطار اللوحة إلى 3 رؤوس على الأقل.", "Un contour de carte nécessite au moins 3 sommets.", "Un contorno de placa necesita al menos 3 vértices.", "Контуру платы нужно не менее 3 вершин."),
    row!("Deleted {} item", "已删除 {} 项", "{} 個の項目を削除しました", "{} Element gelöscht", "حُذف {} عنصر", "{} élément supprimé", "{} elemento eliminado", "Удалён {} элемент"),
    row!("Deleted {} items", "已删除 {} 项", "{} 個の項目を削除しました", "{} Elemente gelöscht", "حُذفت {} عناصر", "{} éléments supprimés", "{} elementos eliminados", "Удалено элементов: {}"),
    row!("DRC finished — {} errors, {} warnings", "DRC 完成 — {} 个错误，{} 个警告", "DRC 完了 — エラー {}、警告 {}", "DRC abgeschlossen — {} Fehler, {} Warnungen", "انتهى DRC — {} أخطاء، {} تحذيرات", "DRC terminé — {} erreurs, {} avertissements", "DRC finalizado — {} errores, {} avisos", "DRC завершён — ошибок: {}, предупреждений: {}"),
    // ---- DRC issue messages
    row!("Track width {} mm is below minimum {} mm", "走线宽度 {} mm 小于最小值 {} mm", "配線幅 {} mm が最小値 {} mm を下回っています", "Leiterbahnbreite {} mm liegt unter dem Minimum von {} mm", "عرض المسار {} mm أقل من الحد الأدنى {} mm", "Largeur de piste {} mm inférieure au minimum {} mm", "Ancho de pista {} mm inferior al mínimo {} mm", "Ширина дорожки {} мм меньше минимума {} мм"),
    row!("Via drill {} mm is below minimum {} mm", "过孔钻孔 {} mm 小于最小值 {} mm", "ビア穴径 {} mm が最小値 {} mm を下回っています", "Via-Bohrung {} mm liegt unter dem Minimum von {} mm", "ثقب الفيا {} mm أقل من الحد الأدنى {} mm", "Perçage du via {} mm inférieur au minimum {} mm", "Taladro de vía {} mm inferior al mínimo {} mm", "Отверстие перехода {} мм меньше минимума {} мм"),
    row!("Pad {}.{} drill {} mm is below minimum {} mm", "焊盘 {}.{} 钻孔 {} mm 小于最小值 {} mm", "パッド {}.{} の穴径 {} mm が最小値 {} mm を下回っています", "Pad {}.{} Bohrung {} mm liegt unter dem Minimum von {} mm", "ثقب الوسادة {}.{} هو {} mm أقل من الحد الأدنى {} mm", "Perçage du pad {}.{} {} mm inférieur au minimum {} mm", "Taladro del pad {}.{} {} mm inferior al mínimo {} mm", "Отверстие площадки {}.{} ({} мм) меньше минимума {} мм"),
    row!("Board outline is not defined", "未定义板框", "基板外形が定義されていません", "Platinenumriss ist nicht definiert", "حدود اللوحة غير محددة", "Le contour de carte n'est pas défini", "El contorno de placa no está definido", "Контур платы не задан"),
    row!("Copper extends outside the board outline", "铜皮超出板框", "銅箔が基板外形の外にはみ出しています", "Kupfer ragt über den Platinenumriss hinaus", "النحاس يمتد خارج حدود اللوحة", "Le cuivre dépasse du contour de la carte", "El cobre sobresale del contorno de la placa", "Медь выходит за контур платы"),
    row!("Copper is {} mm from the board edge (minimum {} mm)", "铜皮距板边 {} mm（最小 {} mm）", "銅箔が基板端から {} mm です（最小 {} mm）", "Kupfer ist {} mm vom Platinenrand entfernt (Minimum {} mm)", "النحاس على بعد {} mm من حافة اللوحة (الحد الأدنى {} mm)", "Le cuivre est à {} mm du bord de la carte (minimum {} mm)", "El cobre está a {} mm del borde de la placa (mínimo {} mm)", "Медь на расстоянии {} мм от края платы (минимум {} мм)"),
    row!("Clearance {} mm < {} mm between {} and {}", "间距 {} mm < {} mm：{} 与 {} 之间", "クリアランス {} mm < {} mm（{} と {} の間）", "Abstand {} mm < {} mm zwischen {} und {}", "التباعد {} mm < {} mm بين {} و {}", "Isolation {} mm < {} mm entre {} et {}", "Holgura {} mm < {} mm entre {} y {}", "Зазор {} мм < {} мм между {} и {}"),
    row!("Short circuit: nets {} are connected together", "短路：网络 {} 被连在了一起", "ショート: ネット {} が接続されています", "Kurzschluss: Netze {} sind miteinander verbunden", "قصر: الشبكات {} متصلة معًا", "Court-circuit : les filets {} sont reliés", "Cortocircuito: las redes {} están conectadas", "Короткое замыкание: цепи {} соединены"),
    row!("Open net '{}': {} unconnected pad groups", "网络未连通“{}”：{} 组未连接的焊盘", "未接続ネット「{}」: 未接続のパッドグループ {} 個", "Offenes Netz „{}“: {} nicht verbundene Pad-Gruppen", "شبكة مفتوحة «{}»: {} مجموعات وسادات غير متصلة", "Filet ouvert « {} » : {} groupes de pads non connectés", "Red abierta «{}»: {} grupos de pads sin conectar", "Незамкнутая цепь «{}»: неподключённых групп площадок — {}"),
    row!("Track is not assigned to a net", "走线未分配网络", "配線にネットが割り当てられていません", "Leiterbahn ist keinem Netz zugewiesen", "المسار غير معيّن لأي شبكة", "La piste n'est assignée à aucun filet", "La pista no está asignada a ninguna red", "Дорожка не назначена цепи"),
    row!("Via is not assigned to a net", "过孔未分配网络", "ビアにネットが割り当てられていません", "Via ist keinem Netz zugewiesen", "الفيا غير معيّنة لأي شبكة", "Le via n'est assigné à aucun filet", "La vía no está asignada a ninguna red", "Переход не назначен цепи"),
    row!("Pad {}.{}", "焊盘 {}.{}", "パッド {}.{}", "Pad {}.{}", "الوسادة {}.{}", "Pad {}.{}", "Pad {}.{}", "Площадка {}.{}"),
    row!("Track", "走线", "配線", "Leiterbahn", "المسار", "Piste", "Pista", "Дорожка"),
];

fn table() -> &'static [(&'static str, [&'static str; 8])] {
    static SORTED: std::sync::OnceLock<Vec<(&'static str, [&'static str; 8])>> =
        std::sync::OnceLock::new();
    SORTED.get_or_init(|| {
        let mut v: Vec<_> = TABLE.iter().copied().collect();
        v.sort_by(|a, b| a.0.cmp(b.0));
        v
    })
}

fn raw(lang: Lang, key: &str) -> Option<&'static str> {
    match table().binary_search_by(|(k, _)| k.cmp(&key)) {
        Ok(i) => Some(table()[i].1[lang as usize]),
        Err(_) => {
            debug_assert!(false, "missing translation key: {key:?}");
            None
        }
    }
}

/// Raw translation before Arabic shaping/reordering (English fallback = key).
pub fn plain(lang: Lang, key: &str) -> &'static str {
    raw(lang, key).filter(|s| !s.is_empty()).unwrap_or("")
}

/// Translate a key. Unknown keys fall back to the key itself.
pub fn t(lang: Lang, key: &str) -> String {
    match raw(lang, key) {
        Some(s) if !s.is_empty() => finalize(lang, s),
        _ => key.to_string(),
    }
}

/// Translation in logical order (Arabic is not reordered/shaped yet).
pub fn logical(lang: Lang, key: &str) -> String {
    match raw(lang, key) {
        Some(s) if !s.is_empty() => s.to_string(),
        _ => key.to_string(),
    }
}

/// Translate a template containing `{}` placeholders and fill them in order.
/// For Arabic the values are isolated before shaping so numbers and Latin names
/// become left-to-right runs inside the right-to-left sentence.
pub fn tf(lang: Lang, key: &str, args: &[&str]) -> String {
    if lang == Lang::Ar {
        ar_display(&tf_logical(lang, key, args))
    } else {
        tf_logical(lang, key, args)
    }
}

/// `tf` in logical order: Arabic values are isolated but not shaped/reordered yet.
pub fn tf_logical(lang: Lang, key: &str, args: &[&str]) -> String {
    let template = match raw(lang, key) {
        Some(t) if !t.is_empty() => t,
        _ => key,
    };
    if lang == Lang::Ar {
        fill_isolated(template, args)
    } else {
        fill(template, args)
    }
}

const ISO_START: char = '\u{E000}';
const ISO_END: char = '\u{E001}';

/// Fill `{}` placeholders, wrapping each value in sentinel chars so the Arabic
/// bidi pass keeps it as one left-to-right run (parentheses inside stay intact).
fn fill_isolated(template: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    let mut i = 0;
    while let Some(pos) = rest.find("{}") {
        out.push_str(&rest[..pos]);
        if let Some(a) = args.get(i) {
            // Values that already contain Arabic belong to the sentence: let the
            // shaping and bidi passes treat them as right-to-left text.
            if a.chars().any(is_arabic) {
                out.push_str(a);
            } else {
                out.push(ISO_START);
                out.push_str(a);
                out.push(ISO_END);
            }
        }
        i += 1;
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}

/// Fill `{}` placeholders in a template that is already in display form.
pub fn fill(template: &str, args: &[&str]) -> String {
    let mut out = String::with_capacity(template.len() + 16);
    let mut rest = template;
    let mut i = 0;
    while let Some(pos) = rest.find("{}") {
        out.push_str(&rest[..pos]);
        if let Some(a) = args.get(i) {
            out.push_str(a);
        }
        i += 1;
        rest = &rest[pos + 2..];
    }
    out.push_str(rest);
    out
}

fn finalize(lang: Lang, logical: &str) -> String {
    if lang == Lang::Ar {
        ar_display(logical)
    } else {
        logical.to_string()
    }
}

/// Translate a footprint description from the core library.
pub fn lib_desc(lang: Lang, desc: &str) -> String {
    finalize(lang, &lib_desc_logical(lang, desc))
}

pub fn lib_desc_logical(lang: Lang, desc: &str) -> String {
    if let Some(rest) = desc.strip_prefix("1x") {
        if let Some(n) = rest.split(' ').next() {
            if rest[n.len()..].starts_with(" pin header") {
                return tf_logical(lang, "1x{} pin header, 2.54 mm pitch, 1.0 mm drill", &[n]);
            }
        }
    }
    logical(lang, desc)
}

/// Localized DRC issue message built from the structured issue detail.
pub fn issue_message(lang: Lang, issue: &Issue) -> String {
    finalize(lang, &issue_message_logical(lang, issue))
}

/// DRC issue message in logical order (before Arabic shaping/reordering).
pub fn issue_message_logical(lang: Lang, issue: &Issue) -> String {
    let f3 = |v: f64| format!("{:.3}", v);
    match &issue.detail {
        IssueDetail::TrackWidth { width, min } => {
            tf_logical(lang, "Track width {} mm is below minimum {} mm", &[&f3(*width), &f3(*min)])
        }
        IssueDetail::ViaDrill { drill, min } => {
            tf_logical(lang, "Via drill {} mm is below minimum {} mm", &[&f3(*drill), &f3(*min)])
        }
        IssueDetail::PadDrill { reference, pad, drill, min } => tf_logical(
            lang,
            "Pad {}.{} drill {} mm is below minimum {} mm",
            &[reference, pad, &f3(*drill), &f3(*min)],
        ),
        IssueDetail::NoOutline => logical(lang, "Board outline is not defined"),
        IssueDetail::OutsideOutline => logical(lang, "Copper extends outside the board outline"),
        IssueDetail::EdgeClearance { dist, min } => tf_logical(
            lang,
            "Copper is {} mm from the board edge (minimum {} mm)",
            &[&f3(*dist), &f3(*min)],
        ),
        IssueDetail::Clearance { dist, min, a, b } => tf_logical(
            lang,
            "Clearance {} mm < {} mm between {} and {}",
            &[
                &f3(*dist),
                &f3(*min),
                &drc_item_label_logical(lang, a),
                &drc_item_label_logical(lang, b),
            ],
        ),
        IssueDetail::Short { nets } => {
            tf_logical(lang, "Short circuit: nets {} are connected together", &[&nets.join(", ")])
        }
        IssueDetail::OpenNet { name, groups } => tf_logical(
            lang,
            "Open net '{}': {} unconnected pad groups",
            &[name, &groups.to_string()],
        ),
        IssueDetail::TrackNoNet => logical(lang, "Track is not assigned to a net"),
        IssueDetail::ViaNoNet => logical(lang, "Via is not assigned to a net"),
    }
}

fn drc_item_label_logical(lang: Lang, item: &DrcItem) -> String {
    match item {
        DrcItem::Pad { reference, pad } => tf_logical(lang, "Pad {}.{}", &[reference, pad]),
        DrcItem::Track => logical(lang, "Track"),
        DrcItem::Via => logical(lang, "Via"),
    }
}

pub fn tool_label(lang: Lang, tool: crate::app::Tool) -> String {
    t(lang, tool.label())
}

pub fn tool_hint(lang: Lang, tool: crate::app::Tool) -> String {
    t(lang, tool.hint())
}

impl App {
    pub fn t(&self, key: &str) -> String {
        t(self.lang, key)
    }

    pub fn tf(&self, key: &str, args: &[&str]) -> String {
        tf(self.lang, key, args)
    }

    /// Translation in logical order (no Arabic reordering yet).
    pub fn logical(&self, key: &str) -> String {
        logical(self.lang, key)
    }

    pub fn tf_logical(&self, key: &str, args: &[&str]) -> String {
        tf_logical(self.lang, key, args)
    }

    /// Lay out a paragraph for the available width in `ui`, wrapping Arabic in
    /// logical order so lines stay in reading order.
    pub fn wrap(&self, ui: &egui::Ui, logical: &str, size: f32) -> String {
        wrap_for(ui, self.lang, logical, ui.available_width(), size)
    }

    /// Switch the UI language and re-install fonts for proper CJK/Arabic order.
    pub fn set_language(&mut self, ctx: &Context, pref: &str) {
        self.apply_language(pref);
        self.save_settings();
        crate::theme::install_fonts(ctx, self.lang);
    }

    /// Change the language in memory without saving settings.
    pub fn apply_language(&mut self, pref: &str) {
        self.lang_pref = pref.to_string();
        self.lang = Lang::resolve(pref);
    }
}

// ---------------------------------------------------------------- Arabic shaping + bidi

/// Forms for base letters U+0621..U+064A: [isolated, final, initial, medial]; '\0' = none.
static AR_FORMS: &[(char, [char; 4])] = &[
    ('ء', ['\u{FE80}', '\0', '\0', '\0']),
    ('آ', ['\u{FE81}', '\u{FE82}', '\0', '\0']),
    ('أ', ['\u{FE83}', '\u{FE84}', '\0', '\0']),
    ('ؤ', ['\u{FE85}', '\u{FE86}', '\0', '\0']),
    ('إ', ['\u{FE87}', '\u{FE88}', '\0', '\0']),
    ('ئ', ['\u{FE89}', '\u{FE8A}', '\u{FE8B}', '\u{FE8C}']),
    ('ا', ['\u{FE8D}', '\u{FE8E}', '\0', '\0']),
    ('ب', ['\u{FE8F}', '\u{FE90}', '\u{FE91}', '\u{FE92}']),
    ('ة', ['\u{FE93}', '\u{FE94}', '\0', '\0']),
    ('ت', ['\u{FE95}', '\u{FE96}', '\u{FE97}', '\u{FE98}']),
    ('ث', ['\u{FE99}', '\u{FE9A}', '\u{FE9B}', '\u{FE9C}']),
    ('ج', ['\u{FE9D}', '\u{FE9E}', '\u{FE9F}', '\u{FEA0}']),
    ('ح', ['\u{FEA1}', '\u{FEA2}', '\u{FEA3}', '\u{FEA4}']),
    ('خ', ['\u{FEA5}', '\u{FEA6}', '\u{FEA7}', '\u{FEA8}']),
    ('د', ['\u{FEA9}', '\u{FEAA}', '\0', '\0']),
    ('ذ', ['\u{FEAB}', '\u{FEAC}', '\0', '\0']),
    ('ر', ['\u{FEAD}', '\u{FEAE}', '\0', '\0']),
    ('ز', ['\u{FEAF}', '\u{FEB0}', '\0', '\0']),
    ('س', ['\u{FEB1}', '\u{FEB2}', '\u{FEB3}', '\u{FEB4}']),
    ('ش', ['\u{FEB5}', '\u{FEB6}', '\u{FEB7}', '\u{FEB8}']),
    ('ص', ['\u{FEB9}', '\u{FEBA}', '\u{FEBB}', '\u{FEBC}']),
    ('ض', ['\u{FEBD}', '\u{FEBE}', '\u{FEBF}', '\u{FEC0}']),
    ('ط', ['\u{FEC1}', '\u{FEC2}', '\u{FEC3}', '\u{FEC4}']),
    ('ظ', ['\u{FEC5}', '\u{FEC6}', '\u{FEC7}', '\u{FEC8}']),
    ('ع', ['\u{FEC9}', '\u{FECA}', '\u{FECB}', '\u{FECC}']),
    ('غ', ['\u{FECD}', '\u{FECE}', '\u{FECF}', '\u{FED0}']),
    ('ف', ['\u{FED1}', '\u{FED2}', '\u{FED3}', '\u{FED4}']),
    ('ق', ['\u{FED5}', '\u{FED6}', '\u{FED7}', '\u{FED8}']),
    ('ك', ['\u{FED9}', '\u{FEDA}', '\u{FEDB}', '\u{FEDC}']),
    ('ل', ['\u{FEDD}', '\u{FEDE}', '\u{FEDF}', '\u{FEE0}']),
    ('م', ['\u{FEE1}', '\u{FEE2}', '\u{FEE3}', '\u{FEE4}']),
    ('ن', ['\u{FEE5}', '\u{FEE6}', '\u{FEE7}', '\u{FEE8}']),
    ('ه', ['\u{FEE9}', '\u{FEEA}', '\u{FEEB}', '\u{FEEC}']),
    ('و', ['\u{FEED}', '\u{FEEE}', '\0', '\0']),
    ('ى', ['\u{FEEF}', '\u{FEF0}', '\0', '\0']),
    ('ي', ['\u{FEF1}', '\u{FEF2}', '\u{FEF3}', '\u{FEF4}']),
];

fn ar_forms(c: char) -> Option<[char; 4]> {
    AR_FORMS
        .binary_search_by_key(&c, |&(k, _)| k)
        .ok()
        .map(|i| AR_FORMS[i].1)
}

/// (isolated, final) ligature forms for lam + alef variant.
fn lam_alef_ligature(next: char) -> Option<(char, char)> {
    match next {
        '\u{0622}' => Some(('\u{FEF5}', '\u{FEF6}')),
        '\u{0623}' => Some(('\u{FEF7}', '\u{FEF8}')),
        '\u{0625}' => Some(('\u{FEF9}', '\u{FEFA}')),
        '\u{0627}' => Some(('\u{FEFB}', '\u{FEFC}')),
        _ => None,
    }
}

fn is_diacritic(c: char) -> bool {
    ('\u{064B}'..='\u{0652}').contains(&c) || c == '\u{0670}'
}

/// Contextual shaping into Arabic Presentation Forms-B (logical order preserved).
fn shape_ar(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let n = chars.len();
    let mut out = String::with_capacity(s.len() + 8);
    let mut i = 0;
    // Whether the previous letter can connect to the following letter.
    let mut prev_joins = false;
    while i < n {
        let c = chars[i];
        if is_diacritic(c) {
            out.push(c);
            i += 1;
            continue;
        }
        if c == '\u{0644}' && i + 1 < n && !is_diacritic(chars[i + 1]) {
            if let Some((iso, fin)) = lam_alef_ligature(chars[i + 1]) {
                out.push(if prev_joins { fin } else { iso });
                prev_joins = false;
                i += 2;
                continue;
            }
        }
        let Some([iso, fin, ini, med]) = ar_forms(c) else {
            out.push(c);
            prev_joins = false;
            i += 1;
            continue;
        };
        let next_char = chars[i + 1..].iter().copied().find(|c| !is_diacritic(*c));
        let next_accepts = next_char
            .and_then(ar_forms)
            .map(|f| f[1] != '\0')
            .unwrap_or(false);
        let join_prev = prev_joins && fin != '\0';
        let join_next = ini != '\0' && next_accepts;
        let shaped = match (join_prev, join_next) {
            (true, true) => {
                if med != '\0' {
                    med
                } else {
                    fin
                }
            }
            (true, false) => fin,
            (false, true) => {
                if ini != '\0' {
                    ini
                } else {
                    iso
                }
            }
            (false, false) => iso,
        };
        out.push(shaped);
        prev_joins = ini != '\0';
        i += 1;
    }
    out
}

fn is_arabic(c: char) -> bool {
    ('\u{0600}'..='\u{06FF}').contains(&c) || ('\u{FE70}'..='\u{FEFF}').contains(&c)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Cls {
    R,
    L,
    N,
}

fn bidi_class(c: char) -> Cls {
    if is_arabic(c) {
        Cls::R
    } else if c.is_ascii_alphanumeric() || (c.is_alphabetic() && !is_arabic(c)) {
        Cls::L
    } else {
        Cls::N
    }
}

fn mirror(c: char) -> char {
    match c {
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '<' => '>',
        '>' => '<',
        '«' => '»',
        '»' => '«',
        _ => c,
    }
}

/// Brackets that enclose an LTR island inside an RTL sentence follow the
/// island's direction (UAX#9 N0 in simplified form), so `DRC (F9).` keeps its
/// parentheses around `F9` instead of splitting them.
fn ltr_brackets(chars: &[char]) -> Vec<bool> {
    let mut flags = vec![false; chars.len()];
    let mut stack: Vec<(usize, char)> = Vec::new();
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for (i, &c) in chars.iter().enumerate() {
        match c {
            '(' | '[' | '{' | '<' => stack.push((i, c)),
            ')' | ']' | '}' | '>' => {
                let want = match c {
                    ')' => '(',
                    ']' => '[',
                    '}' => '{',
                    _ => '<',
                };
                if let Some(pos) = stack.iter().rposition(|&(_, open)| open == want) {
                    pairs.push((stack[pos].0, i));
                    stack.truncate(pos);
                }
            }
            _ => {}
        }
    }
    for (open, close) in pairs {
        let mut has_r = false;
        let mut has_l = false;
        for &c in &chars[open + 1..close] {
            match bidi_class(c) {
                Cls::R => has_r = true,
                Cls::L => has_l = true,
                Cls::N => {}
            }
        }
        if has_r || !has_l {
            continue;
        }
        // Context before the opening bracket decides; start of line = RTL base.
        let mut ctx = Cls::R;
        for &c in chars[..open].iter().rev() {
            match bidi_class(c) {
                Cls::N => continue,
                k => {
                    ctx = k;
                    break;
                }
            }
        }
        if ctx == Cls::L {
            flags[open] = true;
            flags[close] = true;
        }
    }
    flags
}

/// Reorder a shaped, logically ordered right-to-left string into visual order for
/// left-to-right rendering. Latin letters and numbers stay left-to-right.
fn visual_ar(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let brackets = ltr_brackets(&chars);
    let mut runs: Vec<(Cls, String)> = Vec::new();
    let mut pending = String::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == ISO_START {
            // Isolated left-to-right value (placeholder argument): keep it whole.
            let mut j = i + 1;
            let mut text = String::new();
            while j < chars.len() && chars[j] != ISO_END {
                text.push(chars[j]);
                j += 1;
            }
            // Neutrals next to an L value attach to L; otherwise to the base R run.
            match runs.last_mut() {
                Some(last) if last.0 == Cls::L => {
                    last.1.push_str(&pending);
                    last.1.push_str(&text);
                }
                Some(last) if last.0 == Cls::R => {
                    last.1.push_str(&pending);
                    runs.push((Cls::L, text));
                }
                _ => {
                    if !pending.is_empty() {
                        runs.push((Cls::R, std::mem::take(&mut pending)));
                    }
                    runs.push((Cls::L, text));
                }
            }
            pending.clear();
            i = j + 1;
            continue;
        }
        let class = if brackets[i] { Cls::L } else { bidi_class(c) };
        match class {
            Cls::N => pending.push(c),
            kind => match runs.last_mut() {
                None => {
                    if !pending.is_empty() {
                        runs.push((Cls::R, std::mem::take(&mut pending)));
                    }
                    runs.push((kind, c.to_string()));
                }
                Some(last) if last.0 == kind => {
                    last.1.push_str(&pending);
                    pending.clear();
                    last.1.push(c);
                }
                Some(last) if last.0 == Cls::R => {
                    last.1.push_str(&pending);
                    pending.clear();
                    runs.push((kind, c.to_string()));
                }
                Some(_) => {
                    // L run followed by R strong: neutrals resolve to the base R direction.
                    runs.push((Cls::R, format!("{}{}", std::mem::take(&mut pending), c)));
                }
            },
        }
        i += 1;
    }
    if !pending.is_empty() {
        match runs.last_mut() {
            Some(last) if last.0 == Cls::R => last.1.push_str(&pending),
            _ => runs.push((Cls::R, pending)),
        }
    }
    let mut out = String::with_capacity(s.len() + 4);
    for (kind, text) in runs.iter().rev() {
        if *kind == Cls::R {
            for ch in text.chars().rev() {
                out.push(mirror(ch));
            }
        } else {
            out.push_str(text);
        }
    }
    out
}

/// Shape and visually reorder logical Arabic text for egui's left-to-right renderer.
pub fn ar_display(s: &str) -> String {
    // Newlines split paragraphs; each line is reordered independently.
    let mut out = String::with_capacity(s.len() + 8);
    for (i, line) in s.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(&visual_ar(&shape_ar(line)));
    }
    out
}

/// Lay out a translated paragraph for a renderer that wraps left to right.
/// Arabic is wrapped in logical order first (so lines read top to bottom) and
/// each resulting line is shaped and reordered; other languages pass through.
pub fn wrap_for(ui: &egui::Ui, lang: Lang, logical: &str, width: f32, size: f32) -> String {
    if lang != Lang::Ar {
        return logical.to_string();
    }
    let font = egui::FontId::proportional(size);
    let measure = |s: &str| -> f32 {
        ui.fonts(|f| {
            f.layout_no_wrap(s.to_string(), font.clone(), egui::Color32::BLACK)
                .size()
                .x
        })
    };
    let mut lines: Vec<String> = Vec::new();
    for para in logical.split('\n') {
        let mut cur = String::new();
        for word in para.split(' ') {
            let cand = if cur.is_empty() {
                word.to_string()
            } else {
                format!("{cur} {word}")
            };
            let visual = visual_ar(&shape_ar(&cand));
            if !cur.is_empty() && measure(&visual) > width {
                lines.push(cur);
                cur = word.to_string();
            } else {
                cur = cand;
            }
        }
        lines.push(cur);
    }
    lines
        .iter()
        .map(|l| visual_ar(&shape_ar(l)))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_has_no_duplicate_keys() {
        for w in table().windows(2) {
            assert_ne!(w[0].0, w[1].0, "duplicate translation key: {:?}", w[0].0);
        }
        for (key, cols) in TABLE {
            for (i, text) in cols.iter().enumerate() {
                assert!(!text.is_empty(), "empty translation for {key:?} in {:?}", Lang::ALL[i]);
            }
            for lang in Lang::ALL {
                let translated = t(lang, key);
                assert!(!translated.is_empty(), "{key:?} empty in {lang:?}");
            }
        }
    }

    #[test]
    fn placeholders_match_english() {
        for (key, cols) in TABLE {
            let en = key.matches("{}").count();
            for (i, text) in cols.iter().enumerate() {
                assert_eq!(
                    text.matches("{}").count(),
                    en,
                    "placeholder count mismatch for {key:?} in {:?}",
                    Lang::ALL[i]
                );
            }
        }
    }

    #[test]
    fn template_fill_and_fallback() {
        assert_eq!(tf(Lang::Zh, "{} pads", &["3"]), "3 个焊盘");
        assert_eq!(tf(Lang::De, "Distance: {} mm", &["1.250"]), "Abstand: 1.250 mm");
        assert_eq!(fill("a {} b {}", &["1"]), "a 1 b ");
    }

    #[test]
    fn system_language_parsing() {
        assert_eq!(parse_apple_languages("(\n    \"zh-Hans-CN\",\n    \"en-US\"\n)"), Some(Lang::Zh));
        assert_eq!(parse_apple_languages("(\n    \"ko-KR\",\n    \"ja-JP\"\n)"), Some(Lang::Ja));
        assert_eq!(parse_apple_languages("(\n    \"en-US\"\n)"), Some(Lang::En));
        assert_eq!(parse_apple_languages("(\n    \"pt-BR\"\n)"), None);
        assert_eq!(Lang::from_code("ru"), Some(Lang::Ru));
        assert_eq!(Lang::from_code("xx"), None);
    }

    #[test]
    fn arabic_shaping_produces_presentation_forms() {
        let out = ar_display("ملف");
        // meem initial, lam medial, feh final (reversed into visual order)
        assert!(out.contains('\u{FEE3}'), "meem initial missing: {out:?}");
        assert!(out.contains('\u{FEE0}'), "lam medial missing: {out:?}");
        assert!(out.contains('\u{FED2}'), "feh final missing: {out:?}");
        assert!(!out.chars().any(|c| ('\u{0621}'..='\u{064A}').contains(&c)));
    }

    #[test]
    fn arabic_lam_alef_ligature() {
        // "بلا": beh initial + lam-alef final ligature
        let out = ar_display("بلا");
        assert!(out.contains('\u{FEFC}'), "lam-alef final ligature missing: {out:?}");
        assert!(out.contains('\u{FE91}'), "beh initial missing: {out:?}");
    }

    #[test]
    fn arabic_keeps_latin_parenthetical_intact() {
        let out = ar_display("تُفحص القواعد عبر DRC (F9).");
        assert!(out.contains("DRC (F9)"), "parenthetical split: {out}");
        assert!(out.starts_with('.'), "trailing period should sit leftmost: {out}");
        let out2 = ar_display("افتح File (Open) ثم اختر الملف");
        assert!(out2.contains("File (Open)"), "parenthetical split: {out2}");
    }

    #[test]
    fn arabic_keeps_latin_and_numbers_left_to_right() {
        let out = ar_display("DRC: سليم");
        assert!(out.ends_with("DRC"), "latin run should be at the left end: {out:?}");
        assert!(out.starts_with('\u{FEE4}') || out.starts_with('\u{FEE2}'), "arabic run should start at the right: {out:?}");

        let out = tf(Lang::Ar, "Placed {} at {}, {} mm", &["R1 (R_0805)", "12.50", "9.00"]);
        assert!(out.contains("R1 (R_0805)"), "latin label must stay intact: {out:?}");
        assert!(out.contains("12.50"), "number must stay intact: {out:?}");
        assert!(out.contains("9.00 mm"), "number with unit must stay intact: {out:?}");
    }

    #[test]
    fn arabic_placeholder_arg_is_shaped_and_ordered() {
        let row = tf(
            Lang::Ar,
            "{}  —  {}  ({})",
            &["TOP", "الطبقة العلوية للنحاس", "SUFFIX"],
        );
        assert!(
            !row.chars().any(|c| ('\u{0621}'..='\u{064A}').contains(&c)),
            "unshaped Arabic arg: {row}"
        );
        // Right-to-left sentence: the suffix sits leftmost and "TOP" rightmost.
        let suffix = row.find("SUFFIX").unwrap();
        let top = row.find("TOP").unwrap();
        assert!(suffix < top, "visual order: {row}");
    }

    #[test]
    fn arabic_wraps_in_logical_line_order() {
        let text = "الأول الثاني الثالث الرابع الخامس السادس السابع الثامن";
        let ctx = egui::Context::default();
        let mut wrapped = String::new();
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                wrapped = wrap_for(ui, Lang::Ar, text, 90.0, 12.0);
            });
        });
        let lines: Vec<&str> = wrapped.lines().collect();
        assert!(lines.len() >= 2, "did not wrap: {wrapped:?}");
        let first = visual_ar(&shape_ar("الأول"));
        let last = visual_ar(&shape_ar("الثامن"));
        assert!(lines[0].ends_with(&first), "first line: {wrapped:?}");
        assert!(lines[lines.len() - 1].starts_with(&last), "last line: {wrapped:?}");
        assert!(
            !wrapped.chars().any(|c| ('\u{0621}'..='\u{064A}').contains(&c)),
            "unshaped Arabic in wrapped: {wrapped}"
        );
    }

    #[test]
    fn arabic_every_entry_is_shaped() {
        for (key, cols) in TABLE {
            let out = t(Lang::Ar, key);
            assert!(
                !out
                    .chars()
                    .any(|c| ('\u{0621}'..='\u{064A}').contains(&c) && c != '\u{0640}'),
                "unshaped Arabic letter left in {key:?}: {out:?}"
            );
            let _ = cols;
        }
    }

    #[test]
    fn library_descriptions_translate() {
        assert_eq!(lib_desc(Lang::Zh, "0402 chip resistor"), "0402 贴片电阻");
        assert_eq!(
            lib_desc(Lang::Zh, "1x3 pin header, 2.54 mm pitch, 1.0 mm drill"),
            "1x3 排针，2.54 mm 间距，1.0 mm 钻孔"
        );
        assert_eq!(
            lib_desc(Lang::De, "1x2 pin header, 2.54 mm pitch, 1.0 mm drill"),
            "1x2-Stiftleiste, 2,54 mm Raster, 1,0 mm Bohrung"
        );
    }
}
