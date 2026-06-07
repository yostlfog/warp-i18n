use super::*;

#[test]
fn test_localize_missing_key() {
    let result = localize("nonexistent_test_key");
    assert!(result.contains("nonexistent_test_key") || result.starts_with("[MISS:"));
}

#[test]
fn test_current_locale_returns_value() {
    let locale = current_locale();
    assert!(locale == "en" || locale == "zh-CN");
}

#[test]
fn test_localize_with_init() {
    // Initialize i18n (detects system locale)
    init();
    let locale = current_locale();
    eprintln!("[test] Detected locale: {locale}");

    // Test localization with a known key
    let title = localize("settings.title");
    eprintln!("[test] localize('settings.title') = '{title}' (locale: {locale})");

    if locale == "zh-CN" {
        assert_eq!(title, "设置", "Expected Chinese translation for 'settings.title'");
    } else {
        assert_eq!(title, "Settings", "Expected English translation for 'settings.title'");
    }
}
