//! [`CardGateContext`] inputs for pure guardrail evaluation.

use crate::board::Card;
use crate::git::GitStatus;

use super::agent_question::AgentQuestion;
use super::approval_request::ApprovalRequest;

/// Read-only snapshot for domain guardrail rules.
#[derive(Debug, Clone)]
pub struct CardGateContext<'a> {
    card: &'a Card,
    questions: &'a [AgentQuestion],
    approvals: &'a [ApprovalRequest],
    worktree_dirty: Option<bool>,
    rules_lint_ok: bool,
}

impl<'a> CardGateContext<'a> {
    /// Builds context for evaluation.
    #[must_use]
    pub fn new(
        card: &'a Card,
        questions: &'a [AgentQuestion],
        approvals: &'a [ApprovalRequest],
        worktree_dirty: Option<bool>,
        rules_lint_ok: bool,
    ) -> Self {
        Self { card, questions, approvals, worktree_dirty, rules_lint_ok }
    }

    /// Card under evaluation.
    #[must_use]
    pub fn card(&self) -> &Card {
        self.card
    }

    /// Project agent questions (may include other cards).
    #[must_use]
    pub fn questions(&self) -> &[AgentQuestion] {
        self.questions
    }

    /// Project approvals (may include other cards).
    #[must_use]
    pub fn approvals(&self) -> &[ApprovalRequest] {
        self.approvals
    }

    /// Dirty flag when a worktree is attached (`None` if none).
    #[must_use]
    pub const fn worktree_dirty(&self) -> Option<bool> {
        self.worktree_dirty
    }

    /// Whether canonical rules lint passed for the project.
    #[must_use]
    pub const fn rules_lint_ok(&self) -> bool {
        self.rules_lint_ok
    }
}

/// Optional worktree git status for guardrails.
#[derive(Debug, Clone, Copy)]
pub struct WorktreeGateStatus {
    /// Whether a worktree is linked to the card.
    pub attached: bool,
    /// Whether the linked worktree has a clean git status.
    pub is_clean: bool,
}

impl WorktreeGateStatus {
    /// Derives gate status from git porcelain output.
    #[must_use]
    pub fn from_git_status(attached: bool, status: &GitStatus) -> Self {
        Self { attached, is_clean: status.is_clean() }
    }
}
