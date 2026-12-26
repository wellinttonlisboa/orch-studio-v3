//! [`Card`] entity.

use super::approved_human_gates::ApprovedHumanGates;
use super::card_id::CardId;
use super::card_size::CardSize;
use super::card_stage::CardStage;
use super::card_type::CardType;
use super::create_card_params::CreateCardParams;
use super::error::BoardError;
use super::flow_definition::FlowDefinition;
use super::flow_track::FlowTrack;
use super::human_gate::HumanGate;
use super::restore_card_params::RestoreCardParams;
use super::spec_dir::canonical_spec_dir;

/// Work item on a project board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    id: CardId,
    title: String,
    description: String,
    kind: CardType,
    scope: CardSize,
    stage: CardStage,
    sprint_id: Option<String>,
    spec_dir: String,
    approved_gates: ApprovedHumanGates,
    owner_handle: Option<String>,
    label_ids: Vec<String>,
}

impl Card {
    /// Creates a backlog card with default type/size (`feature` / `medium`).
    pub fn new(id: CardId, title: impl Into<String>) -> Result<Self, BoardError> {
        let title = title.into();
        Self::create(CreateCardParams {
            id,
            title,
            description: None,
            card_type: CardType::default(),
            card_size: CardSize::default(),
            sprint_id: None,
            owner_handle: None,
        })
    }

    /// Creates a backlog card with orchestration metadata.
    pub fn create(params: CreateCardParams) -> Result<Self, BoardError> {
        if params.title.trim().is_empty() {
            return Err(BoardError::InvalidCardTitle(params.title));
        }
        let spec_dir = canonical_spec_dir(&params.id);
        Ok(Self {
            id: params.id,
            title: params.title,
            description: params.description.unwrap_or_default(),
            kind: params.card_type,
            scope: params.card_size,
            stage: CardStage::Specify,
            sprint_id: params.sprint_id,
            spec_dir,
            approved_gates: ApprovedHumanGates::new(),
            owner_handle: params.owner_handle,
            label_ids: Vec::new(),
        })
    }

    /// Rehydrates a stored card without re-validating stage activity.
    pub fn restore(params: RestoreCardParams) -> Result<Self, BoardError> {
        if params.title.trim().is_empty() {
            return Err(BoardError::InvalidCardTitle(params.title));
        }
        Ok(Self {
            id: params.id,
            title: params.title,
            description: params.description,
            kind: params.card_type,
            scope: params.card_size,
            stage: params.stage,
            sprint_id: params.sprint_id,
            spec_dir: params.spec_dir,
            approved_gates: params.approved_gates,
            owner_handle: params.owner_handle,
            label_ids: params.label_ids,
        })
    }

    /// Card identifier.
    #[must_use]
    pub fn id(&self) -> &CardId {
        &self.id
    }

    /// Title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Optional longer description for guardrails and detail UI.
    #[must_use]
    pub fn description(&self) -> &str {
        &self.description
    }

    /// Delivery category.
    #[must_use]
    pub const fn card_type(&self) -> CardType {
        self.kind
    }

    /// Scope controlling active stages.
    #[must_use]
    pub const fn card_size(&self) -> CardSize {
        self.scope
    }

    /// Where the card stands.
    #[must_use]
    pub const fn stage(&self) -> CardStage {
        self.stage
    }

    /// Linked sprint id when assigned.
    #[must_use]
    pub fn sprint_id(&self) -> Option<&str> {
        self.sprint_id.as_deref()
    }

    /// Canonical relative spec directory (`.orch-v3/specs/<id>`).
    #[must_use]
    pub fn spec_dir(&self) -> &str {
        &self.spec_dir
    }

    /// Flow track for this card's type and size.
    #[must_use]
    pub fn flow_track(&self) -> FlowTrack {
        FlowDefinition::track_for(self.kind, self.scope)
    }

    /// Stages for this card.
    #[must_use]
    pub fn active_stages(&self) -> Vec<CardStage> {
        self.flow_track().active_stages()
    }

    /// Renames the card title.
    pub fn rename(&mut self, title: impl Into<String>) -> Result<(), BoardError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(BoardError::InvalidCardTitle(title));
        }
        self.title = title;
        Ok(())
    }

    /// Updates card description (may be empty).
    pub fn set_description(&mut self, description: impl Into<String>) {
        self.description = description.into();
    }

    /// Moves the card to a stage of its track. Going back takes back the approvals from there on,
    /// since what they approved is about to change.
    pub fn go_to(&mut self, stage: CardStage) -> Result<(), BoardError> {
        if !self.flow_track().is_stage_active(stage) {
            return Err(BoardError::InactiveCardStage {
                stage: stage.as_str(),
                card_type: self.card_type().as_str(),
                card_size: self.card_size().as_str(),
            });
        }
        if stage < self.stage {
            self.approved_gates.revoke_from(stage);
        }
        self.stage = stage;
        Ok(())
    }

    /// Moves the card by hand: one stage ahead, or back to any earlier one.
    pub fn step_to(&mut self, stage: CardStage) -> Result<(), BoardError> {
        if stage > self.stage && self.flow_track().next_stage(self.stage) != Some(stage) {
            return Err(BoardError::InvalidCardStageTransition {
                from: self.stage.as_str(),
                to: stage.as_str(),
            });
        }
        self.go_to(stage)
    }

    /// Human gate approvals recorded on this card.
    #[must_use]
    pub fn approved_gates(&self) -> &ApprovedHumanGates {
        &self.approved_gates
    }

    /// Owner handle when set at creation.
    #[must_use]
    pub fn owner_handle(&self) -> Option<&str> {
        self.owner_handle.as_deref()
    }

    /// Attached delivery label ids.
    #[must_use]
    pub fn label_ids(&self) -> &[String] {
        &self.label_ids
    }

    /// Replaces label attachments.
    pub fn set_label_ids(&mut self, label_ids: Vec<String>) {
        self.label_ids = label_ids;
    }

    /// Records a decision. The card leaves the stage the decision closes; an approval given ahead
    /// of time takes it there, and one given late moves nothing.
    pub fn approve_gate(&mut self, gate: HumanGate) {
        self.approved_gates.approve(gate);
        if let Some(closed) = gate.stage()
            && self.stage <= closed
            && let Some(next) = self.flow_track().next_stage(closed)
        {
            self.stage = next;
        }
    }

    /// Whether `gate` was approved on this card.
    #[must_use]
    pub fn is_gate_approved(&self, gate: HumanGate) -> bool {
        self.approved_gates.is_approved(gate)
    }

    /// Whether the card left homologation for production.
    #[must_use]
    pub fn is_in_production(&self) -> bool {
        self.is_gate_approved(HumanGate::HomologDeployValidate)
    }

    /// Takes a card in release from homologation to production.
    pub fn promote_to_production(&mut self) -> Result<(), BoardError> {
        if self.stage != CardStage::Release {
            return Err(BoardError::NotInRelease);
        }
        self.approved_gates.approve(HumanGate::HomologDeployValidate);
        Ok(())
    }

    /// Closes the release of a card in production.
    pub fn deliver(&mut self) -> Result<(), BoardError> {
        if self.stage != CardStage::Release {
            return Err(BoardError::NotInRelease);
        }
        if !self.is_in_production() {
            return Err(BoardError::NotInProduction);
        }
        self.approved_gates.approve(HumanGate::ProductionDeploy);
        self.stage = CardStage::Done;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Card, CardStage};
    use crate::board::{CardId, CardSize, CardType, CreateCardParams, HumanGate};

    fn card(card_type: CardType, card_size: CardSize) -> Card {
        Card::create(CreateCardParams {
            id: CardId::new("c").expect("id"),
            title: "Slice".to_owned(),
            description: None,
            card_type,
            card_size,
            sprint_id: None,
            owner_handle: None,
        })
        .expect("create")
    }

    #[test]
    fn each_approval_leads_to_the_next_stage_of_the_track() {
        for (size, stages) in [
            (CardSize::Small, vec![CardStage::Tasks, CardStage::Tasks, CardStage::Implement]),
            (
                CardSize::Large,
                vec![CardStage::Analysis, CardStage::TestDesign, CardStage::Implement],
            ),
        ] {
            let mut card = card(CardType::Feature, size);
            for (gate, stage) in
                [HumanGate::Spec, HumanGate::Plan, HumanGate::Prompts].into_iter().zip(stages)
            {
                card.approve_gate(gate);
                assert_eq!(card.stage(), stage, "{size:?} {gate:?}");
            }
            card.approve_gate(HumanGate::Verdict);
            assert_eq!(card.stage(), CardStage::Release);
        }
    }

    #[test]
    fn a_late_approval_does_not_move_the_card_back() {
        let mut card = card(CardType::Feature, CardSize::Medium);
        card.go_to(CardStage::Implement).expect("implement");
        card.approve_gate(HumanGate::Spec);
        assert_eq!(card.stage(), CardStage::Implement);
    }

    #[test]
    fn going_back_takes_back_the_approvals_from_there_on() {
        let mut card = card(CardType::Feature, CardSize::Large);
        for gate in [HumanGate::Spec, HumanGate::Plan, HumanGate::Prompts, HumanGate::Verdict] {
            card.approve_gate(gate);
        }
        assert!(card.deliver().is_err(), "still in homologation");
        card.promote_to_production().expect("promote");
        card.deliver().expect("deliver");
        card.step_to(CardStage::Tasks).expect("reopen");
        assert_eq!(card.approved_gates().ordered(), [HumanGate::Spec, HumanGate::Plan]);
        assert!(!card.is_in_production());
    }

    #[test]
    fn by_hand_a_card_moves_one_stage_ahead_and_skips_what_its_track_skips() {
        let mut card = card(CardType::Feature, CardSize::Small);
        assert!(card.step_to(CardStage::Analysis).is_err());
        assert!(card.step_to(CardStage::Prompts).is_err());
        card.step_to(CardStage::Tasks).expect("next");
        assert_eq!(card.stage(), CardStage::Tasks);
    }
}
