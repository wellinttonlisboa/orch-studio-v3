//! Flow use-case handlers grouped by aggregate operation.

/// Answer or resolve agent questions.
pub mod answer_agent_question;
/// Open a new agent question on a card.
pub mod ask_agent_question;
/// Approve or deny a pending approval.
pub mod decide_approval;
/// Dismiss an open agent question without answering.
pub mod dismiss_agent_question;
/// Evaluate flow gates for a card.
pub mod evaluate_card_gates;
/// List agent questions for a project or card.
pub mod list_agent_questions;
/// List approvals for a project or card.
pub mod list_approvals;
/// Create a pending approval request.
pub mod request_approval;
