//! [`CardGitPullRequest`] — the pull request of a card branch.

/// Pull request that brings the branch of a card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardGitPullRequest {
    number: u64,
    title: String,
    body: String,
    url: String,
    draft: bool,
    checks: String,
    base: String,
}

impl CardGitPullRequest {
    /// Builds a pull request snapshot.
    #[must_use]
    pub fn new(
        number: u64,
        title: impl Into<String>,
        body: impl Into<String>,
        url: impl Into<String>,
        draft: bool,
        checks: impl Into<String>,
        base: impl Into<String>,
    ) -> Self {
        Self {
            number,
            title: title.into(),
            body: body.into(),
            url: url.into(),
            draft,
            checks: checks.into(),
            base: base.into(),
        }
    }

    /// Number on the host.
    #[must_use]
    pub const fn number(&self) -> u64 {
        self.number
    }

    /// Title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Description.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }

    /// Page on the host.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// Whether it is still a draft.
    #[must_use]
    pub const fn draft(&self) -> bool {
        self.draft
    }

    /// Checks chip token: `passing`, `failing`, `pending`, or `none`.
    #[must_use]
    pub fn checks(&self) -> &str {
        &self.checks
    }

    /// Base branch.
    #[must_use]
    pub fn base(&self) -> &str {
        &self.base
    }
}
