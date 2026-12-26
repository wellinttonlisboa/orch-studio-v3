//! [`ShortcutOverrides`] validated keyboard binding map.

use std::collections::BTreeMap;

use super::error::SettingsError;

/// Allowed action ids for shortcut overrides.
pub const SHORTCUT_ACTION_IDS: &[&str] =
    &["command_palette", "project_switcher", "new_card", "new_terminal"];

/// Map of action id → key chord label (e.g. `mod+k`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ShortcutOverrides {
    bindings: BTreeMap<String, String>,
}

impl ShortcutOverrides {
    /// Empty overrides (app defaults apply).
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Restores overrides after validation.
    pub fn restore(raw: BTreeMap<String, String>) -> Result<Self, SettingsError> {
        let mut bindings = BTreeMap::new();
        for (action, chord) in raw {
            validate_action_id(&action)?;
            validate_chord(&chord)?;
            bindings.insert(action, chord);
        }
        Ok(Self { bindings })
    }

    /// Validated action → chord map.
    #[must_use]
    pub fn bindings(&self) -> &BTreeMap<String, String> {
        &self.bindings
    }
}

fn validate_action_id(action: &str) -> Result<(), SettingsError> {
    if SHORTCUT_ACTION_IDS.contains(&action) {
        Ok(())
    } else {
        Err(SettingsError::InvalidPreference(format!("shortcut_action:{action}")))
    }
}

fn validate_chord(chord: &str) -> Result<(), SettingsError> {
    let trimmed = chord.trim();
    if trimmed.is_empty() || trimmed.len() > 32 {
        return Err(SettingsError::InvalidPreference("shortcut_chord".into()));
    }
    if !trimmed.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '_')) {
        return Err(SettingsError::InvalidPreference("shortcut_chord_chars".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unknown_action() {
        let mut map = BTreeMap::new();
        map.insert("unknown".into(), "mod+k".into());
        assert!(ShortcutOverrides::restore(map).is_err());
    }
}
