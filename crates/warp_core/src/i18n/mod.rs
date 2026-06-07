mod locale;

// NOTE: rust-i18n embeds locale files at compile time via include_str!, so it works
// on WASM targets. If future rust-i18n versions introduce WASM-incompatible code paths,
// gate this module behind cfg(not(target_family = "wasm")) and add a no-op fallback.

// Initialize rust-i18n with translations from the locales directory.
// The path is relative to CARGO_MANIFEST_DIR (crates/warp_core/).
rust_i18n::i18n!("../../locales", fallback = "en");

pub use locale::{current_locale, set_locale, system_locale};

/// Initialize the i18n system. Call this once at app startup.
pub fn init() {
    locale::init();
    let locale = current_locale();
    // Set the rust-i18n locale to match the detected system locale
    rust_i18n::set_locale(locale);
    eprintln!("[i18n] Initialized with locale: {locale}");
}

/// Get a localized string by key.
///
/// - Returns the translation for the current system locale
/// - Falls back to English if the translation is missing
/// - In debug mode, returns `[MISS: key]` for completely missing keys
/// - In release mode, returns the key itself for missing keys
pub fn localize(key: &str) -> String {
    let locale = current_locale();
    let val = match _rust_i18n_try_translate(&locale, key) {
        Some(v) => v.into_owned(),
        None => key.to_string(),
    };

    if val == key {
        // No translation found for current locale, try English fallback
        let fallback = match _rust_i18n_try_translate("en", key) {
            Some(v) => v.into_owned(),
            None => key.to_string(),
        };
        if fallback == key {
            // Key doesn't exist in any locale
            #[cfg(debug_assertions)]
            {
                log::warn!("[i18n] Missing translation for key: {key}");
                format!("[MISS: {key}]")
            }
            #[cfg(not(debug_assertions))]
            {
                log::warn!("[i18n] Missing translation for key: {key} (locale: {locale})");
                key.to_string()
            }
        } else {
            fallback
        }
    } else {
        val
    }
}

#[cfg(test)]
#[path = "i18n_tests.rs"]
mod tests;
