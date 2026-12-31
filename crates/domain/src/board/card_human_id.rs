//! [`CardHumanId`] — short display identifier such as `SP-131`.

use super::error::BoardError;

/// Short identifier shown on the board, used in the branch and the worktree folder.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CardHumanId(String);

impl CardHumanId {
    /// Validates `PREFIX-N` with an uppercase prefix of 1–8 letters and a positive number.
    pub fn new(raw: impl Into<String>) -> Result<Self, BoardError> {
        let value = raw.into();
        let Some((prefix, number)) = value.split_once('-') else {
            return Err(BoardError::InvalidCardHumanId(value));
        };
        let prefix_ok = !prefix.is_empty()
            && prefix.len() <= 8
            && prefix.chars().all(|ch| ch.is_ascii_uppercase());
        let number_ok = !number.is_empty()
            && number.chars().all(|ch| ch.is_ascii_digit())
            && number.parse::<u32>().is_ok_and(|n| n > 0);
        if !prefix_ok || !number_ok {
            return Err(BoardError::InvalidCardHumanId(value));
        }
        Ok(Self(value))
    }

    /// Builds the next id for a project prefix and sequence.
    pub fn from_parts(prefix: &str, number: u32) -> Result<Self, BoardError> {
        Self::new(format!("{prefix}-{number}"))
    }

    /// Borrow the identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Lowercase token used in branch names and folder names.
    #[must_use]
    pub fn slug(&self) -> String {
        self.0.to_ascii_lowercase()
    }

    /// Sequence number of this id.
    #[must_use]
    pub fn number(&self) -> u32 {
        match self.0.split_once('-') {
            Some((_, n)) => n.parse().unwrap_or(0),
            None => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CardHumanId;

    #[test]
    fn accepts_prefix_and_number() {
        let id = CardHumanId::new("SP-131").expect("id");
        assert_eq!(id.as_str(), "SP-131");
        assert_eq!(id.slug(), "sp-131");
        assert_eq!(id.number(), 131);
    }

    #[test]
    fn refuses_blank_or_lowercase() {
        assert!(CardHumanId::new("sp-131").is_err());
        assert!(CardHumanId::new("SP-0").is_err());
        assert!(CardHumanId::new("SP").is_err());
    }
}
