//! [`LanguagePreference`] locale selection.

use super::error::SettingsError;

/// Supported UI languages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LanguagePreference {
    /// English (default).
    #[default]
    En,
    /// Brazilian Portuguese.
    PtBr,
    /// Spanish.
    Es,
}

impl LanguagePreference {
    /// Stable API / i18n token.
    #[must_use]
    /// Returns `as_str`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::PtBr => "pt-BR",
            Self::Es => "es",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Result<Self, SettingsError> {
        match raw {
            "en" => Ok(Self::En),
            "pt-BR" => Ok(Self::PtBr),
            "es" => Ok(Self::Es),
            other => Err(SettingsError::InvalidLanguage(other.to_owned())),
        }
    }
}
