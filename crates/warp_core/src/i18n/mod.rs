mod locale;

// NOTE: rust-i18n embeds locale files at compile time via include_str!, so it works
// on WASM targets. If future rust-i18n versions introduce WASM-incompatible code paths,
// gate this module behind cfg(not(target_family = "wasm")) and add a no-op fallback.
use rust_i18n::t;

rust_i18n::setup! {
    default_locale: "en",
    locales: "../../locales",
}

pub use locale::current_locale;

pub fn init() {
    locale::init();
}

pub fn localize(key: &str) -> String {
    let locale = current_locale();
    let val = t!(key, locale = locale);

    if val == key {
        let fallback = t!(key, locale = "en");
        if fallback == key {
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
