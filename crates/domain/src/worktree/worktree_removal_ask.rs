//! A person is asked before a card worktree is removed.

/// Why the app asks to remove the worktree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorktreeRemovalReason {
    /// The pull request of the card was merged.
    Merged,
    /// The card reached Done.
    Done,
}

impl WorktreeRemovalReason {
    /// Stable token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Merged => "merged",
            Self::Done => "done",
        }
    }

    /// Parses a stored token.
    #[must_use]
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "merged" => Some(Self::Merged),
            "done" => Some(Self::Done),
            _ => None,
        }
    }
}

/// One pending ask: keep the worktree, or remove it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeRemovalAsk {
    project_id: String,
    card_id: String,
    human_id: String,
    branch: String,
    path: String,
    dirty: bool,
    reason: WorktreeRemovalReason,
}

impl WorktreeRemovalAsk {
    /// Builds an ask.
    #[must_use]
    pub fn new(
        project_id: impl Into<String>,
        card_id: impl Into<String>,
        human_id: impl Into<String>,
        branch: impl Into<String>,
        path: impl Into<String>,
        dirty: bool,
        reason: WorktreeRemovalReason,
    ) -> Self {
        Self {
            project_id: project_id.into(),
            card_id: card_id.into(),
            human_id: human_id.into(),
            branch: branch.into(),
            path: path.into(),
            dirty,
            reason,
        }
    }

    /// Project.
    #[must_use]
    pub fn project_id(&self) -> &str {
        &self.project_id
    }

    /// Card.
    #[must_use]
    pub fn card_id(&self) -> &str {
        &self.card_id
    }

    /// Short display id.
    #[must_use]
    pub fn human_id(&self) -> &str {
        &self.human_id
    }

    /// Branch of the worktree.
    #[must_use]
    pub fn branch(&self) -> &str {
        &self.branch
    }

    /// Relative folder.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Uncommitted files are present.
    #[must_use]
    pub const fn dirty(&self) -> bool {
        self.dirty
    }

    /// Why the ask exists.
    #[must_use]
    pub const fn reason(&self) -> WorktreeRemovalReason {
        self.reason
    }
}
