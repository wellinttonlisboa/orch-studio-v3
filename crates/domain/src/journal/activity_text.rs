//! [`ActivityText`].

use std::collections::BTreeMap;
use std::fmt;

/// What the history says about something that happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivityText {
    /// Words of a person or of a program, shown as they are.
    Written(String),
    /// A message of the app, which each screen says in the language of the person.
    Message {
        /// Which message.
        code: String,
        /// Names and numbers it mentions.
        values: BTreeMap<String, String>,
    },
}

impl ActivityText {
    /// A message without values.
    #[must_use]
    pub fn message(code: &str) -> Self {
        Self::Message { code: code.to_owned(), values: BTreeMap::new() }
    }

    /// Adds a value to a message. Written words have none.
    #[must_use]
    pub fn with(mut self, name: &str, value: impl fmt::Display) -> Self {
        if let Self::Message { values, .. } = &mut self {
            values.insert(name.to_owned(), value.to_string());
        }
        self
    }

    /// Changes every word that came from outside, such as to hide secrets.
    #[must_use]
    pub fn map(self, change: impl Fn(&str) -> String) -> Self {
        match self {
            Self::Written(words) => Self::Written(change(&words)),
            Self::Message { code, values } => {
                let values = values.into_iter().map(|(name, value)| (name, change(&value)));
                Self::Message { code, values: values.collect() }
            }
        }
    }
}

impl From<String> for ActivityText {
    fn from(words: String) -> Self {
        Self::Written(words)
    }
}

/// For support files, which have no language: the code and its values.
impl fmt::Display for ActivityText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Written(words) => f.write_str(words),
            Self::Message { code, values } => {
                f.write_str(code)?;
                values.iter().try_for_each(|(name, value)| write!(f, " {name}={value}"))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ActivityText;

    #[test]
    fn only_what_came_from_outside_changes() {
        let hide = |words: &str| words.replace("key", "***");
        let message = ActivityText::message("activity.key").with("name", "my key");
        assert_eq!(message.map(hide).to_string(), "activity.key name=my ***");
        assert_eq!(ActivityText::from("a key".to_owned()).map(hide).to_string(), "a ***");
    }
}
