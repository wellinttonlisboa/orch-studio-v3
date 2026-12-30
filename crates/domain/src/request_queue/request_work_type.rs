//! [`RequestWorkType`].

use thiserror::Error;

/// What the request asks the agent to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestWorkType {
    /// A board card in an isolated worktree.
    Card,
    /// A conversation.
    Chat,
    /// A short conversation in the folder of the project.
    QuickTask,
    /// Cross-project work with a shared contract.
    Initiative,
}

/// The work type was not one of the four.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("request.invalid_value: {0}")]
pub struct InvalidRequestWorkType(pub String);

impl RequestWorkType {
    /// Reads `card`, `chat`, `quick_task` or `initiative`.
    pub fn parse(raw: &str) -> Result<Self, InvalidRequestWorkType> {
        match raw {
            "card" => Ok(Self::Card),
            "chat" => Ok(Self::Chat),
            "quick_task" => Ok(Self::QuickTask),
            "initiative" => Ok(Self::Initiative),
            other => Err(InvalidRequestWorkType(other.to_owned())),
        }
    }

    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Card => "card",
            Self::Chat => "chat",
            Self::QuickTask => "quick_task",
            Self::Initiative => "initiative",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::RequestWorkType;

    #[test]
    fn the_three_kinds_of_work_are_read() {
        assert_eq!(RequestWorkType::parse("card"), Ok(RequestWorkType::Card));
        assert_eq!(RequestWorkType::parse("quick_task"), Ok(RequestWorkType::QuickTask));
        assert_eq!(RequestWorkType::parse("initiative"), Ok(RequestWorkType::Initiative));
        assert!(RequestWorkType::parse("sprint").is_err());
    }
}
