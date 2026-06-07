use enum_iterator::Sequence;
use serde::{Deserialize, Serialize};
use warp_core::settings::macros::define_settings_group;
use warp_core::settings::{SupportedPlatforms, SyncToCloud};

/// UI language preference.
#[derive(
    Default,
    Debug,
    Clone,
    Copy,
    PartialEq,
    Serialize,
    Deserialize,
    Sequence,
    schemars::JsonSchema,
    settings_value::SettingsValue,
)]
#[schemars(description = "The UI language.", rename_all = "snake_case")]
pub enum UiLanguage {
    /// Follow macOS system language (default)
    #[default]
    #[schemars(description = "System")]
    System,
    #[schemars(description = "English")]
    English,
    #[schemars(description = "简体中文")]
    Chinese,
}

impl std::fmt::Display for UiLanguage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::System => write!(f, "System"),
            Self::English => write!(f, "English"),
            Self::Chinese => write!(f, "简体中文"),
        }
    }
}

impl UiLanguage {
    /// Resolve the language preference to a rust-i18n locale string.
    /// Returns None if "System" is selected (caller should use system locale).
    pub fn resolve_locale(self) -> Option<&'static str> {
        match self {
            Self::System => None,
            Self::English => Some("en"),
            Self::Chinese => Some("zh-CN"),
        }
    }
}

define_settings_group!(LocaleSettings, settings: [
    ui_language: UiLanguageState {
        type: UiLanguage,
        default: UiLanguage::System,
        supported_platforms: SupportedPlatforms::ALL,
        sync_to_cloud: SyncToCloud::Never,
        private: false,
        toml_path: "appearance.locale.ui_language",
        description: "The UI language.",
    },
]);
