//! [`ThemePreference`] UI theme selection.

use super::error::SettingsError;

/// User-selected theme mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemePreference {
    /// Follow OS appearance.
    #[default]
    System,
    /// Force dark theme.
    Dark,
    /// Force light theme.
    Light,
}

impl ThemePreference {
    /// Stable API token.
    #[must_use]
    /// Returns `as_str`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Dark => "dark",
            Self::Light => "light",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Result<Self, SettingsError> {
        match raw {
            "system" => Ok(Self::System),
            "dark" => Ok(Self::Dark),
            "light" => Ok(Self::Light),
            other => Err(SettingsError::InvalidTheme(other.to_owned())),
        }
    }
}
