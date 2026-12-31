//! Board application use cases.

pub mod add_card_review_note;
pub mod approve_card_gate;
pub mod build_card_run_prompt;
pub mod complete_card_release;
/// The next tasks of a card, when an agent finished the ones before.
pub mod continue_card_tasks;
pub mod create_card;
pub mod delete_card;
pub mod delete_label_group;
pub mod dismiss_review_finding;
pub mod get_board;
pub mod get_board_projection;
/// What the checks of a card found.
pub mod get_card_checks;
pub mod get_card_journey;
pub mod get_card_live_run;
pub mod get_card_pipeline;
pub mod get_card_review_report;
pub mod get_card_rollout;
pub mod list_card_follow_ups;
pub mod list_card_review_notes;
pub mod list_card_task_prompts;
pub mod list_label_groups;
pub mod promote_card_to_production;
pub mod queue_card_follow_up;
pub mod read_card_artifact;
pub mod reconcile_card;
pub mod record_card_deployment;
pub mod record_card_deployment_params;
pub mod remove_card_follow_up;
pub mod resolve_card_review_note;
pub mod rewrite_card_follow_up;
pub mod run_card_review_checks;
pub mod save_card_artifact;
pub mod save_task_guidance;
pub mod send_card_follow_up;
pub mod start_card_run;
pub(crate) mod start_run_in_edit;
pub mod stop_card_live_run;
pub mod submit_card_verdict;
/// A person says that a requirement is fine.
pub mod tick_checklist_item;
pub mod transition_card_stage;
pub mod trigger_card_auto_fix;
pub mod update_card;
pub mod update_card_rollout_validation;
pub mod upsert_label_group;
