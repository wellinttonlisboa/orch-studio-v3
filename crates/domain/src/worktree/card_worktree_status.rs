//! Live status of a card worktree for the board and the CLI.

/// Fields of a worktree that is on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardWorktreeStatusParts {
    /// Card id.
    pub card_id: String,
    /// Short display id.
    pub human_id: String,
    /// Feature branch.
    pub branch: String,
    /// Relative folder.
    pub path: String,
    /// Uncommitted changes.
    pub dirty: bool,
    /// Lines added against the base.
    pub additions: u32,
    /// Lines removed against the base.
    pub deletions: u32,
}

/// What the board shows for one card: branch, folder, and the diff against the base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardWorktreeStatus {
    card_id: String,
    human_id: String,
    branch: Option<String>,
    path: Option<String>,
    exists: bool,
    dirty: bool,
    additions: u32,
    deletions: u32,
}

impl CardWorktreeStatus {
    /// Status of a card that has no worktree yet.
    #[must_use]
    pub fn missing(card_id: impl Into<String>, human_id: impl Into<String>) -> Self {
        Self {
            card_id: card_id.into(),
            human_id: human_id.into(),
            branch: None,
            path: None,
            exists: false,
            dirty: false,
            additions: 0,
            deletions: 0,
        }
    }

    /// Status of a worktree that is on disk.
    #[must_use]
    pub fn present(parts: CardWorktreeStatusParts) -> Self {
        Self {
            card_id: parts.card_id,
            human_id: parts.human_id,
            branch: Some(parts.branch),
            path: Some(parts.path),
            exists: true,
            dirty: parts.dirty,
            additions: parts.additions,
            deletions: parts.deletions,
        }
    }

    /// Card id.
    #[must_use]
    pub fn card_id(&self) -> &str {
        &self.card_id
    }

    /// Short display id.
    #[must_use]
    pub fn human_id(&self) -> &str {
        &self.human_id
    }

    /// Feature branch, when the worktree exists.
    #[must_use]
    pub fn branch(&self) -> Option<&str> {
        self.branch.as_deref()
    }

    /// Relative folder, when planned or present.
    #[must_use]
    pub fn path(&self) -> Option<&str> {
        self.path.as_deref()
    }

    /// Whether the folder is a git worktree now.
    #[must_use]
    pub const fn exists(&self) -> bool {
        self.exists
    }

    /// Uncommitted changes.
    #[must_use]
    pub const fn dirty(&self) -> bool {
        self.dirty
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

    /// No added or removed lines.
    #[must_use]
    pub const fn is_clean_diff(&self) -> bool {
        self.additions == 0 && self.deletions == 0
    }
}
