//! Language preference persistence: switching language updates the UI strings and is
//! stored in settings.json, then restored on the next launch.

use eframe::egui;
use fariseda_app::app::App;
use fariseda_app::i18n::Lang;

#[test]
fn set_language_persists_and_restores_on_launch() {
    let dir = std::env::temp_dir().join(format!("fariseda_i18n_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("settings.json");
    let _ = std::fs::remove_file(&path);
    std::env::set_var("FARISEDA_SETTINGS_PATH", &path);

    let ctx = egui::Context::default();
    let mut app = App::new(None);
    assert_eq!(app.lang, Lang::resolve(&app.lang_pref));

    app.set_language(&ctx, "zh");
    assert_eq!(app.lang, Lang::Zh);
    assert_eq!(app.lang_pref, "zh");
    assert!(app.hint_text().contains("选择"), "hint: {}", app.hint_text());
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(saved.contains("\"language\": \"zh\""), "settings: {saved}");

    let reopened = App::new(None);
    assert_eq!(reopened.lang, Lang::Zh);
    assert_eq!(reopened.lang_pref, "zh");

    for code in ["ja", "de", "ar", "fr", "es", "ru", "en"] {
        app.set_language(&ctx, code);
        assert_eq!(app.lang, Lang::from_code(code).unwrap());
    }
    app.set_language(&ctx, "system");
    assert_eq!(app.lang_pref, "system");
    assert_eq!(app.lang, Lang::resolve("system"));

    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(saved.contains("\"language\": \"system\""), "settings: {saved}");
    let _ = std::fs::remove_dir_all(&dir);
}
