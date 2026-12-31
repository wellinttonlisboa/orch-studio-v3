//! [`Card`] entity.

use super::approved_human_gates::ApprovedHumanGates;
use super::card_human_id::CardHumanId;
use super::card_id::CardId;
use super::card_size::CardSize;
use super::card_stage::CardStage;
use super::create_card_params::CreateCardParams;
use super::error::BoardError;
use super::human_gate::HumanGate;
use super::restore_card_params::RestoreCardParams;
use super::spec_dir::canonical_spec_dir;

/// Work item on a project board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    id: CardId,
    human_id: Option<CardHumanId>,
    title: String,
    description: String,
    scope: CardSize,
    stage: CardStage,
    sprint_id: Option<String>,
    spec_dir: String,
    approved_gates: ApprovedHumanGates,
    owner_handle: Option<String>,
    label_ids: Vec<String>,
}

impl Card {
    /// Creates a backlog card with the default size.
    pub fn new(id: CardId, title: impl Into<String>) -> Result<Self, BoardError> {
        let title = title.into();
        Self::create(CreateCardParams {
            id,
            human_id: None,
            title,
            description: None,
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
            human_id: params.human_id,
            title: params.title,
            description: params.description.unwrap_or_default(),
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
            human_id: params.human_id,
            title: params.title,
            description: params.description,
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

    /// Short display id, when the card has one.
    #[must_use]
    pub fn human_id(&self) -> Option<&CardHumanId> {
        self.human_id.as_ref()
    }

    /// Sets the short display id.
    pub fn set_human_id(&mut self, human_id: CardHumanId) {
        self.human_id = Some(human_id);
    }

    /// Display id, or the stable card id when the short one is missing.
    #[must_use]
    pub fn display_id(&self) -> &str {
        self.human_id.as_ref().map_or_else(|| self.id.as_str(), CardHumanId::as_str)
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

    /// How much care the card asks for.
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

    /// Canonical relative spec directory (`.code/specs/<id>`).
    #[must_use]
    pub fn spec_dir(&self) -> &str {
        &self.spec_dir
    }

    /// Decision a person takes before this card leaves `stage`.
    #[must_use]
    pub fn gate_of(&self, stage: CardStage) -> Option<HumanGate> {
        stage.human_gate().filter(|gate| self.scope.asks_for(*gate))
    }

    /// First decision the card passed by without anyone taking it.
    #[must_use]
    pub fn overdue_gate(&self) -> Option<HumanGate> {
        CardStage::WORK
            .into_iter()
            .take_while(|stage| *stage < self.stage)
            .filter_map(|stage| self.gate_of(stage))
            .find(|gate| !self.is_gate_approved(*gate))
    }

    /// Changes the size. Once the work began, the decisions that depend on it are in the past.
    pub fn resize(&mut self, size: CardSize) -> Result<(), BoardError> {
        if size != self.scope && self.stage >= CardStage::Implement {
            return Err(BoardError::CardSizeSettled(self.title.clone()));
        }
        self.scope = size;
        Ok(())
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

    /// Moves the card to a stage. Going back takes back the approvals from there on, since what they
    /// approved is about to change.
    pub fn go_to(&mut self, stage: CardStage) {
        if stage < self.stage {
            self.approved_gates.revoke_from(stage);
        }
        self.stage = stage;
    }

    /// Moves the card by hand: one stage ahead, or back to any earlier one.
    pub fn step_to(&mut self, stage: CardStage) -> Result<(), BoardError> {
        if stage > self.stage && self.stage.next() != Some(stage) {
            return Err(BoardError::InvalidCardStageTransition {
                from: self.stage.as_str(),
                to: stage.as_str(),
            });
        }
        self.go_to(stage);
        Ok(())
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
    /// of time takes it there, and one given late moves nothing. The plan of a card that does not
    /// ask for its spec alone answers for both.
    pub fn approve_gate(&mut self, gate: HumanGate) {
        if gate == HumanGate::Plan && !self.scope.asks_for(HumanGate::Spec) {
            self.approved_gates.approve(HumanGate::Spec);
        }
        self.approved_gates.approve(gate);
        if let Some(closed) = gate.stage()
            && self.stage <= closed
            && let Some(next) = closed.next()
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
    use crate::board::{CardId, CardSize, CreateCardParams, HumanGate};

    fn card(card_size: CardSize) -> Card {
        Card::create(CreateCardParams {
            id: CardId::new("c").expect("id"),
            human_id: None,
            title: "Slice".to_owned(),
            description: None,
            card_size,
            sprint_id: None,
            owner_handle: None,
        })
        .expect("create")
    }

    fn asked(size: CardSize) -> Vec<HumanGate> {
        let card = card(size);
        CardStage::WORK.into_iter().filter_map(|stage| card.gate_of(stage)).collect()
    }

    #[test]
    fn the_size_tells_which_decisions_are_asked_for() {
        use HumanGate::{Plan, Prompts, Spec, Verdict};
        assert_eq!(asked(CardSize::Small), [Plan, Verdict]);
        assert_eq!(asked(CardSize::Medium), [Spec, Plan, Verdict]);
        assert_eq!(asked(CardSize::Large), [Spec, Plan, Prompts, Verdict]);
    }

    #[test]
    fn each_approval_leads_to_the_next_stage() {
        let mut card = card(CardSize::Large);
        for (gate, stage) in [
            (HumanGate::Spec, CardStage::Plan),
            (HumanGate::Plan, CardStage::Tasks),
            (HumanGate::Prompts, CardStage::Implement),
            (HumanGate::Verdict, CardStage::Release),
        ] {
            card.approve_gate(gate);
            assert_eq!(card.stage(), stage, "{gate:?}");
        }
    }

    #[test]
    fn the_plan_of_a_small_card_is_approved_with_its_spec() {
        let mut small = card(CardSize::Small);
        small.step_to(CardStage::Plan).expect("plan");
        assert_eq!(small.overdue_gate(), None);
        small.approve_gate(HumanGate::Plan);
        assert!(small.is_gate_approved(HumanGate::Spec));
        let mut medium = card(CardSize::Medium);
        medium.approve_gate(HumanGate::Plan);
        assert_eq!(medium.overdue_gate(), Some(HumanGate::Spec));
    }

    #[test]
    fn the_size_stays_once_the_work_began() {
        let mut card = card(CardSize::Small);
        card.resize(CardSize::Large).expect("resize");
        card.go_to(CardStage::Implement);
        assert!(card.resize(CardSize::Small).is_err());
        assert!(card.resize(CardSize::Large).is_ok(), "nothing changes");
    }

    #[test]
    fn a_late_approval_does_not_move_the_card_back() {
        let mut card = card(CardSize::Medium);
        card.go_to(CardStage::Implement);
        card.approve_gate(HumanGate::Spec);
        assert_eq!(card.stage(), CardStage::Implement);
    }

    #[test]
    fn going_back_takes_back_the_approvals_from_there_on() {
        let mut card = card(CardSize::Large);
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
    fn by_hand_a_card_moves_one_stage_ahead() {
        let mut card = card(CardSize::Small);
        assert!(card.step_to(CardStage::Tasks).is_err());
        card.step_to(CardStage::Plan).expect("next");
        assert_eq!(card.stage(), CardStage::Plan);
    }

    #[test]
    fn gates_belong_to_a_stage_or_to_the_rollout() {
        let stages: Vec<_> = HumanGate::all_ordered().iter().map(|gate| gate.stage()).collect();
        let own = [CardStage::Specify, CardStage::Plan, CardStage::Tasks, CardStage::Review];
        assert_eq!(stages[..4], own.map(Some));
        assert_eq!(stages[4..], [None, None]);
    }
}
