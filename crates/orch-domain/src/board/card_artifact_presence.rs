//! [`CardArtifactPresence`] — which spec artifacts exist for reconciliation.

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
    /// Rollout / homolog release record is ready on disk.
    pub homolog_release_ready: bool,
}

impl CardArtifactPresence {
    /// Whether the relative artifact for a phase is satisfied.
    #[must_use]
    pub fn satisfies_phase(
        self,
        phase: super::card_phase::CardPhase,
        track: super::FlowTrack,
    ) -> bool {
        if !track.is_phase_active(phase) {
            return true;
        }
        match phase {
            super::card_phase::CardPhase::Specify => self.spec_md,
            super::card_phase::CardPhase::Analysis | super::card_phase::CardPhase::TestDesign => {
                self.plan_md
            }
            super::card_phase::CardPhase::Tasks => self.tasks_md,
            super::card_phase::CardPhase::Prompts => self.prompts_dir,
            super::card_phase::CardPhase::Review => self.review_md,
            super::card_phase::CardPhase::Implement
            | super::card_phase::CardPhase::Verdict
            | super::card_phase::CardPhase::Homolog
            | super::card_phase::CardPhase::Production => true,
        }
    }
}
