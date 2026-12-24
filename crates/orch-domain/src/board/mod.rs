//! Board bounded context.

#[path = "board.rs"]
mod aggregate;
mod approved_human_gates;
mod architectural_layer;
mod auto_fix_loop_state;
mod card;
mod card_artifact_presence;
mod card_id;
mod card_phase;
mod card_reconciliation_input;
mod card_reconciliation_planner;
mod card_review_planner_snapshot;
mod card_review_report;
mod card_rollout_planner_snapshot;
mod card_rollout_record;
mod card_size;
mod card_status;
mod card_status_transition;
mod card_type;
mod create_card_params;
mod deployment_status;
mod error;
mod file_layer_diff_summary;
mod flow_definition;
mod flow_track;
mod human_gate;
mod next_card_activity;
mod restore_card_params;
mod review_finding;
mod review_finding_severity;
mod review_verdict;
mod rollout_deployment;
mod rollout_deployment_patch;
mod rollout_environment;
mod rollout_percentage;
mod rollout_pipeline_url;
mod rollout_spec_criteria;
mod rollout_validation_item;
mod spec_dir;
mod test_level;
mod test_level_result;
mod traceability_row;
mod track_definition;
mod validation_check_kind;
mod validation_check_status;

#[path = "flow_track_tests.rs"]
#[cfg(test)]
mod flow_track_tests;

#[path = "card_reconciliation_planner_tests.rs"]
#[cfg(test)]
mod card_reconciliation_planner_tests;

pub use aggregate::Board;
pub use approved_human_gates::ApprovedHumanGates;
pub use architectural_layer::ArchitecturalLayer;
pub use auto_fix_loop_state::AutoFixLoopState;
pub use card::Card;
pub use card_artifact_presence::CardArtifactPresence;
pub use card_id::CardId;
pub use card_phase::CardPhase;
pub use card_reconciliation_input::CardReconciliationInput;
pub use card_reconciliation_planner::CardReconciliationPlanner;
pub use card_review_planner_snapshot::CardReviewPlannerSnapshot;
pub use card_review_report::CardReviewReport;
pub use card_rollout_planner_snapshot::CardRolloutPlannerSnapshot;
pub use card_rollout_record::CardRolloutRecord;
pub use card_size::CardSize;
pub use card_status::CardStatus;
pub use card_type::CardType;
pub use create_card_params::CreateCardParams;
pub use deployment_status::DeploymentStatus;
pub use error::BoardError;
pub use file_layer_diff_summary::FileLayerDiffSummary;
pub use flow_definition::FlowDefinition;
pub use flow_track::FlowTrack;
pub use human_gate::HumanGate;
pub use next_card_activity::NextCardActivity;
pub use restore_card_params::RestoreCardParams;
pub use review_finding::ReviewFinding;
pub use review_finding_severity::ReviewFindingSeverity;
pub use review_verdict::ReviewVerdict;
pub use rollout_deployment::RolloutDeployment;
pub use rollout_deployment_patch::RolloutDeploymentPatch;
pub use rollout_environment::RolloutEnvironment;
pub use rollout_percentage::RolloutPercentage;
pub use rollout_pipeline_url::RolloutPipelineUrl;
pub use rollout_spec_criteria::bootstrap_rollout_validation_items;
pub use rollout_validation_item::RolloutValidationItem;
pub use spec_dir::canonical_spec_dir;
pub use test_level::TestLevel;
pub use test_level_result::TestLevelResult;
pub use traceability_row::TraceabilityRow;
pub use track_definition::TrackDefinition;
pub use validation_check_kind::ValidationCheckKind;
pub use validation_check_status::ValidationCheckStatus;
