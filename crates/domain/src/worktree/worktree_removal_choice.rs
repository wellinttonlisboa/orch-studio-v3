//! Answer of a person to a worktree removal ask.

/// Keep the folder, or remove it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorktreeRemovalChoice {
    /// Leave the worktree in place.
    Keep,
    /// Remove the worktree. Dirty files need `force`.
    Remove,
}

impl WorktreeRemovalChoice {
    /// Parses `keep` or `remove`.
    #[must_use]
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "keep" => Some(Self::Keep),
            "remove" => Some(Self::Remove),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::WorktreeRemovalChoice;

    #[test]
    fn parses_keep_and_remove() {
        assert_eq!(
            WorktreeRemovalChoice::from_str_token("keep"),
            Some(WorktreeRemovalChoice::Keep)
        );
        assert_eq!(
            WorktreeRemovalChoice::from_str_token("remove"),
            Some(WorktreeRemovalChoice::Remove)
        );
        assert_eq!(WorktreeRemovalChoice::from_str_token("later"), None);
    }
}
