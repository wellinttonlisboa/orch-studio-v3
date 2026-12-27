//! [`AppSettings`] machine-wide preferences.

use super::developer_profile::DeveloperProfile;
use super::language_preference::LanguagePreference;
use super::theme_preference::ThemePreference;

/// Persisted user / machine settings for Code Studio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSettings {
    theme: ThemePreference,
    language: LanguagePreference,
    developer_profile: DeveloperProfile,
}

impl AppSettings {
    /// Default settings for a fresh install.
    #[must_use]
    /// Returns `default_values`.
    pub fn default_values() -> Self {
        Self {
            theme: ThemePreference::default(),
            language: LanguagePreference::default(),
            developer_profile: DeveloperProfile::default(),
        }
    }

    /// Restores settings from validated parts.
    pub fn restore(
        theme: ThemePreference,
        language: LanguagePreference,
        developer_profile: DeveloperProfile,
    ) -> Self {
        Self { theme, language, developer_profile }
    }

    #[must_use]
    /// Returns `theme`.
    pub const fn theme(&self) -> ThemePreference {
        self.theme
    }

    #[must_use]
    /// Returns `language`.
    pub const fn language(&self) -> LanguagePreference {
        self.language
    }

    #[must_use]
    /// Returns `developer_profile`.
    pub fn developer_profile(&self) -> &DeveloperProfile {
        &self.developer_profile
    }
}
