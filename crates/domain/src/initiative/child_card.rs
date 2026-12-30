//! [`ChildCard`].

use super::ChildCardStatus;

/// A real card on a member project's board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildCard {
    project_id: String,
    card_id: Option<String>,
    title: String,
    wave: u32,
    producer: bool,
    depends_on: Vec<String>,
    status: ChildCardStatus,
    worktree_path: Option<String>,
    branch: Option<String>,
    run_id: Option<String>,
}

impl ChildCard {
    /// A planned child that has not started.
    #[must_use]
    pub fn planned(
        project_id: impl Into<String>,
        title: impl Into<String>,
        wave: u32,
        producer: bool,
        depends_on: Vec<String>,
    ) -> Self {
        Self {
            project_id: project_id.into(),
            card_id: None,
            title: title.into(),
            wave,
            producer,
            depends_on,
            status: ChildCardStatus::Waiting,
            worktree_path: None,
            branch: None,
            run_id: None,
        }
    }

    /// Records the board card and its worktree. The card stays waiting until a run starts.
    #[must_use]
    pub fn attached(
        mut self,
        card_id: impl Into<String>,
        worktree_path: impl Into<String>,
        branch: impl Into<String>,
    ) -> Self {
        self.card_id = Some(card_id.into());
        self.worktree_path = Some(worktree_path.into());
        self.branch = Some(branch.into());
        self
    }

    /// Records the board card and its worktree.
    #[must_use]
    pub fn started(
        mut self,
        card_id: impl Into<String>,
        worktree_path: impl Into<String>,
        branch: impl Into<String>,
        run_id: Option<String>,
    ) -> Self {
        self.card_id = Some(card_id.into());
        self.worktree_path = Some(worktree_path.into());
        self.branch = Some(branch.into());
        self.run_id = run_id;
        self.status = ChildCardStatus::Implementing;
        self
    }

    /// Updates progress.
    #[must_use]
    pub fn with_status(mut self, status: ChildCardStatus) -> Self {
        self.status = status;
        self
    }

    /// Project.
    #[must_use]
    pub fn project_id(&self) -> &str {
        &self.project_id
    }

    /// Board card id, once created.
    #[must_use]
    pub fn card_id(&self) -> Option<&str> {
        self.card_id.as_deref()
    }

    /// Title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Wave, starting at 1.
    #[must_use]
    pub const fn wave(&self) -> u32 {
        self.wave
    }

    /// Whether this card publishes the contract.
    #[must_use]
    pub const fn producer(&self) -> bool {
        self.producer
    }

    /// Projects this card mounts read-only.
    #[must_use]
    pub fn depends_on(&self) -> &[String] {
        &self.depends_on
    }

    /// Status.
    #[must_use]
    pub const fn status(&self) -> ChildCardStatus {
        self.status
    }

    /// Worktree path.
    #[must_use]
    pub fn worktree_path(&self) -> Option<&str> {
        self.worktree_path.as_deref()
    }

    /// Branch.
    #[must_use]
    pub fn branch(&self) -> Option<&str> {
        self.branch.as_deref()
    }

    /// Live run.
    #[must_use]
    pub fn run_id(&self) -> Option<&str> {
        self.run_id.as_deref()
    }

    /// Rebuilds a stored child card.
    #[must_use]
    pub fn restore(fields: ChildCardRestore) -> Self {
        Self {
            project_id: fields.project_id,
            card_id: fields.card_id,
            title: fields.title,
            wave: fields.wave,
            producer: fields.producer,
            depends_on: fields.depends_on,
            status: fields.status,
            worktree_path: fields.worktree_path,
            branch: fields.branch,
            run_id: fields.run_id,
        }
    }
}

/// Stored fields of a child card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildCardRestore {
    /// Project.
    pub project_id: String,
    /// Board card.
    pub card_id: Option<String>,
    /// Title.
    pub title: String,
    /// Wave.
    pub wave: u32,
    /// Producer.
    pub producer: bool,
    /// Dependencies.
    pub depends_on: Vec<String>,
    /// Status.
    pub status: ChildCardStatus,
    /// Worktree.
    pub worktree_path: Option<String>,
    /// Branch.
    pub branch: Option<String>,
    /// Run.
    pub run_id: Option<String>,
}
