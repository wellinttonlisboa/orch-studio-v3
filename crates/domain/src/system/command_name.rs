//! [`CommandName`] value object.

use super::error::SystemError;

const LONGEST: usize = 32;

/// Name that a terminal calls Code Studio by.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CommandName(String);

impl CommandName {
    /// Accepts lowercase letters, digits, `-` and `_`, beginning with a letter.
    pub fn new(raw: &str) -> Result<Self, SystemError> {
        let name = raw.trim();
        let fits = |ch: char| ch.is_ascii_lowercase() || ch.is_ascii_digit() || "-_".contains(ch);
        let begins = name.starts_with(|ch: char| ch.is_ascii_lowercase());
        if begins && name.len() <= LONGEST && name.chars().all(fits) {
            Ok(Self(name.to_owned()))
        } else {
            Err(SystemError::InvalidCommandName(name.to_owned()))
        }
    }

    /// Text of the name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for CommandName {
    fn default() -> Self {
        Self("cs".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::CommandName;

    #[test]
    fn only_a_plain_word_is_a_name() {
        assert_eq!(CommandName::new(" code-studio ").expect("name").as_str(), "code-studio");
        for wrong in ["", "../cs", "-cs", "c s", "cs;ls", "Cs", "a/b"] {
            assert!(CommandName::new(wrong).is_err(), "{wrong}");
        }
        assert!(CommandName::new(&"a".repeat(33)).is_err());
    }
}
