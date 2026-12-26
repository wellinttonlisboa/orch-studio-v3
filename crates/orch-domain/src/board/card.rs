//! [`Card`] entity.

use super::approved_human_gates::ApprovedHumanGates;
use super::card_id::CardId;
use super::card_phase::CardPhase;
use super::card_size::CardSize;
use super::card_status::CardStatus;
use super::card_status_transition::allows_card_status_transition;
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
    status: CardStatus,
    kind: CardType,
    scope: CardSize,
    phase: CardPhase,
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
            status: CardStatus::Waiting,
            kind: params.card_type,
            scope: params.card_size,
            phase: CardPhase::Specify,
            sprint_id: params.sprint_id,
            spec_dir,
            approved_gates: ApprovedHumanGates::new(),
            owner_handle: params.owner_handle,
            label_ids: Vec::new(),
        })
    }

    /// Rehydrates a stored card without re-validating phase activity.
    pub fn restore(params: RestoreCardParams) -> Result<Self, BoardError> {
        if params.title.trim().is_empty() {
            return Err(BoardError::InvalidCardTitle(params.title));
        }
        Ok(Self {
            id: params.id,
            title: params.title,
            description: params.description,
            status: params.status,
            kind: params.card_type,
            scope: params.card_size,
            phase: params.phase,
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

    /// Status.
    #[must_use]
    pub const fn status(&self) -> CardStatus {
        self.status
    }

    /// Delivery category.
    #[must_use]
    pub const fn card_type(&self) -> CardType {
        self.kind
    }

    /// Scope controlling active phases.
    #[must_use]
    pub const fn card_size(&self) -> CardSize {
        self.scope
    }

    /// Current pipeline phase.
    #[must_use]
    pub const fn phase(&self) -> CardPhase {
        self.phase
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

    /// Active pipeline phases for this card.
    #[must_use]
    pub fn active_phases(&self) -> Vec<CardPhase> {
        self.flow_track().active_phases()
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

    /// Sets the pipeline phase when it is active for this card's track.
    pub fn set_phase(&mut self, phase: CardPhase) -> Result<(), BoardError> {
        if !self.flow_track().is_phase_active(phase) {
            return Err(BoardError::InactiveCardPhase {
                phase: phase.as_str(),
                card_type: self.card_type().as_str(),
                card_size: self.card_size().as_str(),
            });
        }
        self.phase = phase;
        Ok(())
    }

    /// Advances to the next active phase when possible.
    pub fn advance_phase(&mut self) -> Result<(), BoardError> {
        let next = self.flow_track().next_active_phase(self.phase).ok_or(
            BoardError::InactiveCardPhase {
                phase: self.phase.as_str(),
                card_type: self.card_type().as_str(),
                card_size: self.card_size().as_str(),
            },
        )?;
        self.phase = next;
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

    /// Records approval for `gate` when not already approved.
    pub fn approve_gate(&mut self, gate: HumanGate) {
        self.approved_gates.approve(gate);
        if self.status == CardStatus::WithYou
            && matches!(
                gate,
                HumanGate::Spec | HumanGate::Plan | HumanGate::Prompts | HumanGate::Verdict
            )
        {
            let _ = self.transition_to(CardStatus::Waiting);
        }
    }

    /// Whether `gate` was approved on this card.
    #[must_use]
    pub fn is_gate_approved(&self, gate: HumanGate) -> bool {
        self.approved_gates.is_approved(gate)
    }

    /// Applies an allowed transition.
    pub fn transition_to(&mut self, next: CardStatus) -> Result<(), BoardError> {
        if !allows_card_status_transition(self.status, next) {
            return Err(BoardError::InvalidCardStatusTransition {
                from: self.status.as_str(),
                to: next.as_str(),
            });
        }
        self.status = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::CardStatus::{Done, Staging, Waiting, WithAgent, WithYou};

    #[test]
    fn rehydrate_preserves_terminal_status_without_transition_rules() {
        let card = Card::restore(RestoreCardParams::with_orchestration_defaults(
            CardId::new("c1").expect("id"),
            "Ship".to_owned(),
            "detail".to_owned(),
            Done,
        ))
        .expect("restore");
        assert_eq!(card.status(), Done);
        assert_eq!(card.phase(), CardPhase::Specify);
    }

    #[test]
    fn live_moves_follow_workflow_edges() {
        let mut card = Card::new(CardId::new("c2").expect("id"), "Flow").expect("new");
        card.transition_to(WithAgent).expect("with agent");
        card.transition_to(Staging).expect("staging");
        card.transition_to(Done).expect("done");
        assert_eq!(card.status(), Done);
        card.transition_to(Staging).expect("reopen to staging");
        assert!(card.transition_to(Waiting).is_err());
        let mut fresh = Card::new(CardId::new("c3").expect("id"), "Human path").expect("new");
        assert!(fresh.transition_to(WithYou).is_ok());
        assert_eq!(fresh.status(), WithYou);
        fresh.transition_to(Waiting).expect("back to waiting");
        assert_eq!(fresh.status(), Waiting);
    }

    #[test]
    fn set_phase_rejects_inactive_track_phases() {
        let mut card = Card::create(CreateCardParams {
            id: CardId::new("small-f").expect("id"),
            title: "Slice".to_owned(),
            description: None,
            card_type: CardType::Feature,
            card_size: CardSize::Small,
            sprint_id: None,
            owner_handle: None,
        })
        .expect("create");
        assert!(card.set_phase(CardPhase::Analysis).is_err());
        card.set_phase(CardPhase::Tasks).expect("tasks active");
    }
}
