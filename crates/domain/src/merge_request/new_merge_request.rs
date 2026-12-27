//! [`NewMergeRequest`].

use super::error::MergeRequestError;
use crate::git::GitBranchName;

/// A merge request that a person is about to open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewMergeRequest {
    title: String,
    description: String,
    source: GitBranchName,
    target: GitBranchName,
}

/// How GitLab knows that one is not ready yet.
const DRAFT: &str = "Draft: ";

impl NewMergeRequest {
    /// Puts one together.
    pub fn new(
        title: &str,
        description: &str,
        source: GitBranchName,
        target: GitBranchName,
        draft: bool,
    ) -> Result<Self, MergeRequestError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(MergeRequestError::MissingTitle);
        }
        if source == target {
            return Err(MergeRequestError::SameBranch(source.as_str().to_owned()));
        }
        let mark = if draft && !title.starts_with(DRAFT.trim_end()) { DRAFT } else { "" };
        let description = description.trim().to_owned();
        Ok(Self { title: format!("{mark}{title}"), description, source, target })
    }

    /// Title, with the mark of a draft.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Description.
    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }

    /// Branch that it brings.
    #[must_use]
    pub const fn source(&self) -> &GitBranchName {
        &self.source
    }

    /// Branch that it goes to.
    #[must_use]
    pub const fn target(&self) -> &GitBranchName {
        &self.target
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_needs_a_title_and_two_branches() {
        let branch = |own: &str| GitBranchName::new(own).expect("branch");
        let new = |title, draft| {
            NewMergeRequest::new(title, " a ", branch("feat/a"), branch("main"), draft)
        };
        assert_eq!(new(" Filter ", true).expect("one").title(), "Draft: Filter");
        assert_eq!(new("Draft: Filter", true).expect("one").title(), "Draft: Filter");
        assert_eq!(new("Filter", false).expect("one").title(), "Filter");
        assert_eq!(new(" ", false), Err(MergeRequestError::MissingTitle));
        let same = NewMergeRequest::new("a", "", branch("main"), branch("main"), false);
        assert_eq!(same, Err(MergeRequestError::SameBranch("main".to_owned())));
    }
}
