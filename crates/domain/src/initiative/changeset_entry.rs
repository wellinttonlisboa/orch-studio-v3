//! [`ChangesetEntry`].

/// One Draft PR of the linked changeset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangesetEntry {
    order: u32,
    project_id: String,
    card_id: Option<String>,
    title: String,
    pull_request: Option<String>,
    checks: String,
    additions: u32,
    deletions: u32,
    merge_after: Option<String>,
}

impl ChangesetEntry {
    /// Creates an entry. `order` starts at 1.
    #[must_use]
    pub fn new(
        order: u32,
        project_id: impl Into<String>,
        title: impl Into<String>,
        merge_after: Option<String>,
    ) -> Self {
        Self {
            order,
            project_id: project_id.into(),
            card_id: None,
            title: title.into(),
            pull_request: None,
            checks: "not_created".to_owned(),
            additions: 0,
            deletions: 0,
            merge_after,
        }
    }

    /// Records the Draft PR.
    #[must_use]
    pub fn opened(
        mut self,
        card_id: impl Into<String>,
        pull_request: impl Into<String>,
        checks: impl Into<String>,
        additions: u32,
        deletions: u32,
    ) -> Self {
        self.card_id = Some(card_id.into());
        self.pull_request = Some(pull_request.into());
        self.checks = checks.into();
        self.additions = additions;
        self.deletions = deletions;
        self
    }

    /// Merge order.
    #[must_use]
    pub const fn order(&self) -> u32 {
        self.order
    }

    /// Project.
    #[must_use]
    pub fn project_id(&self) -> &str {
        &self.project_id
    }

    /// Card.
    #[must_use]
    pub fn card_id(&self) -> Option<&str> {
        self.card_id.as_deref()
    }

    /// Title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Draft PR label, when created.
    #[must_use]
    pub fn pull_request(&self) -> Option<&str> {
        self.pull_request.as_deref()
    }

    /// Checks token.
    #[must_use]
    pub fn checks(&self) -> &str {
        &self.checks
    }

    /// Lines added.
    #[must_use]
    pub const fn additions(&self) -> u32 {
        self.additions
    }

    /// Lines removed.
    #[must_use]
    pub const fn deletions(&self) -> u32 {
        self.deletions
    }

    /// Previous Draft PR that must merge first.
    #[must_use]
    pub fn merge_after(&self) -> Option<&str> {
        self.merge_after.as_deref()
    }

    /// Records the Draft PR that must merge first.
    #[must_use]
    pub fn with_merge_after(mut self, merge_after: Option<String>) -> Self {
        self.merge_after = merge_after;
        self
    }

    /// Rebuilds a stored entry.
    #[must_use]
    pub fn restore(fields: ChangesetEntryRestore) -> Self {
        Self {
            order: fields.order,
            project_id: fields.project_id,
            card_id: fields.card_id,
            title: fields.title,
            pull_request: fields.pull_request,
            checks: fields.checks,
            additions: fields.additions,
            deletions: fields.deletions,
            merge_after: fields.merge_after,
        }
    }
}

/// Stored fields of a changeset entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangesetEntryRestore {
    /// Order.
    pub order: u32,
    /// Project.
    pub project_id: String,
    /// Card.
    pub card_id: Option<String>,
    /// Title.
    pub title: String,
    /// Draft PR.
    pub pull_request: Option<String>,
    /// Checks token.
    pub checks: String,
    /// Additions.
    pub additions: u32,
    /// Deletions.
    pub deletions: u32,
    /// Merge after.
    pub merge_after: Option<String>,
}
