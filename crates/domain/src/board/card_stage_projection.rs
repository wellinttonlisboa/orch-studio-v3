//! Progress of a card through its stages.

use super::card::Card;
use super::card_artifact_presence::CardArtifactPresence;
use super::card_stage::CardStage;
use super::card_stage_progress::CardStageProgress;

/// One stage and how far it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardStageView {
    /// Stage identity.
    pub stage: CardStage,
    /// How far it is.
    pub progress: CardStageProgress,
}

/// Every stage with work to do, those the card skips included. A later stage counts as completed
/// when its document is already written.
#[must_use]
pub fn project_card_stages(
    card: &Card,
    presence: CardArtifactPresence,
    waits_for_person: bool,
) -> Vec<CardStageView> {
    CardStage::WORK
        .into_iter()
        .map(|stage| {
            let progress = if stage == card.stage() {
                if waits_for_person {
                    CardStageProgress::Blocked
                } else {
                    CardStageProgress::Active
                }
            } else if stage < card.stage() || presence.has_document_of(stage) {
                CardStageProgress::Completed
            } else {
                CardStageProgress::Pending
            };
            CardStageView { stage, progress }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::project_card_stages;
    use crate::board::{Card, CardArtifactPresence, CardId, CardStage, CardStageProgress};

    #[test]
    fn stages_before_are_completed_and_later_ones_only_with_their_document() {
        let mut card = Card::new(CardId::new("c").expect("id"), "C").expect("card");
        card.go_to(CardStage::Tasks).expect("tasks");
        let presence =
            CardArtifactPresence { prompts_dir: true, ..CardArtifactPresence::default() };
        let of = |waits, stage| {
            let views = project_card_stages(&card, presence, waits);
            assert_eq!(views.len(), 9);
            views.into_iter().find(|view| view.stage == stage).expect("stage").progress
        };
        assert_eq!(of(false, CardStage::Specify), CardStageProgress::Completed);
        assert_eq!(of(false, CardStage::Tasks), CardStageProgress::Active);
        assert_eq!(of(true, CardStage::Tasks), CardStageProgress::Blocked);
        assert_eq!(of(false, CardStage::Prompts), CardStageProgress::Completed);
        assert_eq!(of(false, CardStage::Verdict), CardStageProgress::Pending);
    }
}
