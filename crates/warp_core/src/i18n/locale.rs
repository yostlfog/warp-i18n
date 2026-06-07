use std::sync::atomic::{AtomicPtr, Ordering};

/// Current locale stored as a raw pointer to a heap-allocated string.
/// This allows runtime changes (unlike OnceLock which is set-once).
static CURRENT_LOCALE: AtomicPtr<String> = AtomicPtr::new(std::ptr::null_mut());

/// System-detected locale (stored separately so "System" preference can resolve to it).
static SYSTEM_LOCALE: OnceLock<String> = OnceLock::new();

use std::sync::OnceLock;

/// Initialize locale detection from the OS. Called once at startup.
pub fn init() {
    let system = detect_system_locale();
    SYSTEM_LOCALE.set(system.clone()).ok();
    // Initialize CURRENT_LOCALE with the system locale
    let boxed = Box::new(system);
    CURRENT_LOCALE.store(Box::into_raw(boxed), Ordering::Relaxed);
}

/// Get the current locale as a static string reference.
pub fn current_locale() -> &'static str {
    let ptr = CURRENT_LOCALE.load(Ordering::Relaxed);
    if ptr.is_null() {
        "en"
    } else {
        // Safety: the pointer is set once in init() and only replaced via set_locale()
        // which leaks a new Box. The old value is leaked intentionally (small, infrequent).
        unsafe { (*ptr).as_str() }
    }
}

/// Get the system-detected locale (before any user override).
pub fn system_locale() -> &'static str {
    SYSTEM_LOCALE.get().map(|s| s.as_str()).unwrap_or("en")
}

/// Set the current locale at runtime. Updates both our internal state and rust-i18n.
pub fn set_locale(locale: &str) {
    let boxed = Box::new(locale.to_string());
    let old = CURRENT_LOCALE.swap(Box::into_raw(boxed), Ordering::Relaxed);
    // Leak the old value (infrequent operation, negligible memory)
    if !old.is_null() {
        let _ = unsafe { Box::from_raw(old) };
    }
    // Also update rust-i18n's global locale
    rust_i18n::set_locale(locale);
}

/// Detect system locale and return a rust-i18n compatible locale string.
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
