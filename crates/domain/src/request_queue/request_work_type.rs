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
}

/// The work type was not one of the three.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
#[error("request.invalid_value: {0}")]
pub struct InvalidRequestWorkType(pub String);

impl RequestWorkType {
    /// Reads `card`, `chat` or `quick_task`.
    pub fn parse(raw: &str) -> Result<Self, InvalidRequestWorkType> {
        match raw {
            "card" => Ok(Self::Card),
            "chat" => Ok(Self::Chat),
            "quick_task" => Ok(Self::QuickTask),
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
        assert!(RequestWorkType::parse("sprint").is_err());
    }
}
