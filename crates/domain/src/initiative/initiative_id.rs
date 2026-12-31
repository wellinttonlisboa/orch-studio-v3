//! [`InitiativeId`].

use super::initiative_error::InitiativeError;

/// Public id of an initiative, `INIT-n`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct InitiativeId(String);

impl InitiativeId {
    /// Validates `INIT-` followed by a positive integer.
    pub fn new(raw: impl Into<String>) -> Result<Self, InitiativeError> {
        let value = raw.into();
        let Some(number) = value.strip_prefix("INIT-") else {
            return Err(InitiativeError::InvalidId(value));
        };
        if number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) || number == "0" {
            return Err(InitiativeError::InvalidId(value));
        }
        Ok(Self(value))
    }

    /// Builds `INIT-n` from a sequence number.
    pub fn from_sequence(sequence: u64) -> Result<Self, InitiativeError> {
        if sequence == 0 {
            return Err(InitiativeError::InvalidId("INIT-0".to_owned()));
        }
        Self::new(format!("INIT-{sequence}"))
    }

    /// Sequence number.
    #[must_use]
    pub fn sequence(&self) -> u64 {
        self.0.strip_prefix("INIT-").and_then(|n| n.parse().ok()).unwrap_or(0)
    }

    /// Borrow the id text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::InitiativeId;

    #[test]
    fn ids_are_init_n() {
        assert_eq!(InitiativeId::from_sequence(12).expect("id").as_str(), "INIT-12");
        assert!(InitiativeId::new("INIT-0").is_err());
        assert!(InitiativeId::new("12").is_err());
    }
}
