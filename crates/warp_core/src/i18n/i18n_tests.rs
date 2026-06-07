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
