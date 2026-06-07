use std::sync::OnceLock;

static CURRENT_LOCALE: OnceLock<String> = OnceLock::new();

pub fn init() {
    let locale = detect_system_locale();
    CURRENT_LOCALE.set(locale).ok();
}

pub fn current_locale() -> &'static str {
    CURRENT_LOCALE.get().map(|s| s.as_str()).unwrap_or("en")
}

/// Detect system locale and return a rust-i18n compatible locale string.
///
/// Currently only maps Chinese (zh) to "zh-CN"; all other locales fall back to "en".
/// This is intentional scope-limiting for the initial Chinese localization effort.
/// To support additional languages, extend the mapping here and add corresponding
/// locale YAML files in the `locales/` directory.
fn detect_system_locale() -> String {
    #[cfg(target_os = "macos")]
    {
        return detect_macos_locale();
    }
    #[allow(unreachable_code)]
    "en".to_string()
}

#[cfg(target_os = "macos")]
fn detect_macos_locale() -> String {
    use objc2::runtime::NSObjectProtocol;
    use objc2::sel;
    use objc2_foundation::NSLocale;

    let locale = NSLocale::currentLocale();

    let is_language_code_supported = locale.respondsToSelector(sel!(languageCode));
    if is_language_code_supported {
        let lang = locale.languageCode().to_string();
        eprintln!("[i18n] Detected system language code: '{lang}'");
        if lang == "zh" || lang.starts_with("zh") {
            "zh-CN".to_string()
        } else {
            "en".to_string()
        }
    } else {
        "en".to_string()
    }
}
