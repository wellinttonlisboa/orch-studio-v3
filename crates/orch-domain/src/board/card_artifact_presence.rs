//! [`CardArtifactPresence`] — which spec artifacts exist for reconciliation.

use super::card_stage::CardStage;

/// Presence flags under `.orch-v3/specs/<card>/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CardArtifactPresence {
    /// `spec.md` exists and is non-empty.
    pub spec_md: bool,
    /// `plan.md` exists and is non-empty.
    pub plan_md: bool,
    /// `tasks.md` exists and is non-empty.
    pub tasks_md: bool,
    /// `prompts/` exists with at least one entry.
    pub prompts_dir: bool,
    /// `review.md` exists and is non-empty.
    pub review_md: bool,
    /// `release.md` exists and is non-empty.
    pub release_md: bool,
}

impl CardArtifactPresence {
    /// Whether the document `stage` produces exists. Test design writes into the plan of the
    /// analysis, so it has none of its own to look for.
    #[must_use]
    pub const fn has_document_of(self, stage: CardStage) -> bool {
        match stage {
            CardStage::Specify => self.spec_md,
            CardStage::Analysis => self.plan_md,
            CardStage::Tasks => self.tasks_md,
            CardStage::Prompts => self.prompts_dir,
            CardStage::Review => self.review_md,
            CardStage::Release => self.release_md,
            CardStage::TestDesign | CardStage::Implement | CardStage::Verdict | CardStage::Done => {
                false
            }
        }
    }
}
