//! [`CardGitStatus`] — git snapshot of one card worktree.

use super::card_git_area::CardGitArea;
use super::card_git_commit::CardGitCommit;
use super::card_git_file::CardGitFile;
use super::card_git_pull_request::CardGitPullRequest;

/// Point-in-time git status of a card worktree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardGitStatus {
    card_id: String,
    human_id: String,
    branch: String,
    base: String,
    path: String,
    ahead: u32,
    behind: u32,
    additions: u32,
    deletions: u32,
    files: Vec<CardGitFile>,
    commits: Vec<CardGitCommit>,
    pull_request: Option<CardGitPullRequest>,
}

/// Parts used to build [`CardGitStatus`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardGitStatusParts {
    /// Card id.
    pub card_id: String,
    /// Short human id.
    pub human_id: String,
    /// Card branch.
    pub branch: String,
    /// Base branch.
    pub base: String,
    /// Worktree path relative to the project.
    pub path: String,
    /// Commits ahead of the base.
    pub ahead: u32,
    /// Commits behind the base.
    pub behind: u32,
    /// Lines added against the base.
    pub additions: u32,
    /// Lines removed against the base.
    pub deletions: u32,
    /// Changed files.
    pub files: Vec<CardGitFile>,
    /// Commits on the branch that the base does not have.
    pub commits: Vec<CardGitCommit>,
    /// Open pull request, when the host has one.
    pub pull_request: Option<CardGitPullRequest>,
}

impl CardGitStatus {
    /// Builds a snapshot.
    #[must_use]
    pub fn new(parts: CardGitStatusParts) -> Self {
        Self {
            card_id: parts.card_id,
            human_id: parts.human_id,
            branch: parts.branch,
            base: parts.base,
            path: parts.path,
            ahead: parts.ahead,
            behind: parts.behind,
            additions: parts.additions,
            deletions: parts.deletions,
            files: parts.files,
            commits: parts.commits,
            pull_request: parts.pull_request,
        }
    }

    /// Card id.
    #[must_use]
    pub fn card_id(&self) -> &str {
        &self.card_id
    }

    /// Short human id.
    #[must_use]
    pub fn human_id(&self) -> &str {
        &self.human_id
    }

    /// Card branch.
    #[must_use]
    pub fn branch(&self) -> &str {
        &self.branch
    }

    /// Base branch.
    #[must_use]
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Worktree path relative to the project.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Commits ahead of the base.
    #[must_use]
    pub const fn ahead(&self) -> u32 {
        self.ahead
    }

    /// Commits behind the base.
    #[must_use]
    pub const fn behind(&self) -> u32 {
        self.behind
    }

    /// Lines added against the base.
    #[must_use]
    pub const fn additions(&self) -> u32 {
        self.additions
    }

    /// Lines removed against the base.
    #[must_use]
    pub const fn deletions(&self) -> u32 {
        self.deletions
    }

    /// Changed files.
    #[must_use]
    pub fn files(&self) -> &[CardGitFile] {
        &self.files
    }

    /// Commits on the branch.
    #[must_use]
    pub fn commits(&self) -> &[CardGitCommit] {
        &self.commits
    }

    /// Open pull request.
    #[must_use]
    pub fn pull_request(&self) -> Option<&CardGitPullRequest> {
        self.pull_request.as_ref()
    }

    /// Files in one area.
    #[must_use]
    pub fn files_in(&self, area: CardGitArea) -> Vec<&CardGitFile> {
        self.files.iter().filter(|file| file.area() == area).collect()
    }

    /// True when the worktree has no staged, unstaged, or untracked files.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.files.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::{CardGitStatus, CardGitStatusParts};
    use crate::git::{CardGitArea, CardGitFile};

    #[test]
    fn groups_files_by_area() {
        let status = CardGitStatus::new(CardGitStatusParts {
            card_id: "c1".to_owned(),
            human_id: "DE-1".to_owned(),
            branch: "card/de-1-filter".to_owned(),
            base: "main".to_owned(),
            path: ".code/worktrees/card-de-1".to_owned(),
            ahead: 2,
            behind: 0,
            additions: 4,
            deletions: 1,
            files: vec![
                CardGitFile::new("a.java", CardGitArea::Staged, 2, 0),
                CardGitFile::new("b.yaml", CardGitArea::Untracked, 2, 1),
            ],
            commits: vec![],
            pull_request: None,
        });
        assert_eq!(status.files_in(CardGitArea::Staged).len(), 1);
        assert_eq!(status.files_in(CardGitArea::Untracked).len(), 1);
        assert!(!status.is_clean());
        assert_eq!(status.ahead(), 2);
    }
}
