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

    #[must_use]
    pub fn card(&self) -> &Card {
        self.card
    }

    #[must_use]
    pub fn questions(&self) -> &[AgentQuestion] {
        self.questions
    }

    #[must_use]
    pub fn approvals(&self) -> &[ApprovalRequest] {
        self.approvals
    }

    #[must_use]
    pub const fn worktree_dirty(&self) -> Option<bool> {
        self.worktree_dirty
    }

    #[must_use]
    pub const fn rules_lint_ok(&self) -> bool {
        self.rules_lint_ok
    }
}

/// Optional worktree git status for guardrails.
#[derive(Debug, Clone, Copy)]
pub struct WorktreeGateStatus {
    pub attached: bool,
    pub is_clean: bool,
}

impl WorktreeGateStatus {
    #[must_use]
    pub fn from_git_status(attached: bool, status: &GitStatus) -> Self {
        Self { attached, is_clean: status.is_clean() }
    }
}
