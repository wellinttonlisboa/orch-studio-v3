//! Board bounded context.

#[path = "board.rs"]
mod aggregate;
mod approved_human_gates;
mod card;
mod card_artifact_presence;
mod card_id;
mod card_phase;
mod card_reconciliation_input;
mod card_reconciliation_planner;
mod card_size;
mod card_status;
mod card_status_transition;
mod card_type;
mod create_card_params;
mod error;
mod flow_definition;
mod flow_track;
mod human_gate;
mod next_card_activity;
mod restore_card_params;
mod spec_dir;
mod track_definition;

#[path = "flow_track_tests.rs"]
#[cfg(test)]
mod flow_track_tests;

#[path = "card_reconciliation_planner_tests.rs"]
#[cfg(test)]
mod card_reconciliation_planner_tests;

pub use aggregate::Board;
pub use approved_human_gates::ApprovedHumanGates;
pub use card::Card;
pub use card_artifact_presence::CardArtifactPresence;
pub use card_id::CardId;
pub use card_phase::CardPhase;
pub use card_reconciliation_input::CardReconciliationInput;
pub use card_reconciliation_planner::CardReconciliationPlanner;
pub use card_size::CardSize;
pub use card_status::CardStatus;
pub use card_type::CardType;
pub use create_card_params::CreateCardParams;
pub use error::BoardError;
pub use flow_definition::FlowDefinition;
pub use flow_track::FlowTrack;
pub use human_gate::HumanGate;
pub use next_card_activity::NextCardActivity;
pub use restore_card_params::RestoreCardParams;
pub use spec_dir::canonical_spec_dir;
pub use track_definition::TrackDefinition;
