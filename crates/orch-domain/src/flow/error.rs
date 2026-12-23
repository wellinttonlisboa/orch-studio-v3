//! Flow bounded-context errors.

use thiserror::Error;

/// Stable error codes for flow operations.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FlowError {
    /// Approval id validation failed.
    #[error("flow.invalid_approval_id")]
    InvalidApprovalId(String),
    /// Unknown approval status token.
    #[error("flow.invalid_approval_status")]
    InvalidApprovalStatus(String),
    /// Approval scope token is empty.
    #[error("flow.invalid_approval_scope")]
    InvalidApprovalScope(String),
    /// Illegal approval status transition.
    #[error("flow.invalid_approval_transition")]
    InvalidApprovalTransition {
        /// Current status label.
        from: &'static str,
        /// Requested status label.
        to: &'static str,
    },
    /// Agent question id validation failed.
    #[error("flow.invalid_agent_question_id")]
    InvalidAgentQuestionId(String),
    /// Unknown agent question status token.
    #[error("flow.invalid_agent_question_status")]
    InvalidAgentQuestionStatus(String),
    /// Agent question prompt is empty.
    #[error("flow.invalid_agent_question_prompt")]
    InvalidAgentQuestionPrompt(String),
    /// Choice id or label is invalid.
    #[error("flow.invalid_agent_question_choice")]
    InvalidAgentQuestionChoice(String),
    /// Illegal agent question status transition.
    #[error("flow.invalid_agent_question_transition")]
    InvalidAgentQuestionTransition {
        /// Current status label.
        from: &'static str,
        /// Requested status label.
        to: &'static str,
    },
    /// Guardrail check id validation failed.
    #[error("flow.invalid_guardrail_check_id")]
    InvalidGuardrailCheckId(String),
    /// Unrecognized flow gate name.
    #[error("flow.unknown_flow_gate")]
    UnknownFlowGate(String),
    /// Transition blocked by guardrail evaluation.
    #[error("flow.gate_blocked")]
    GateBlocked,
    /// Approval id not found in repository.
    #[error("flow.approval_not_found")]
    ApprovalNotFound,
    /// Agent question id not found in repository.
    #[error("flow.agent_question_not_found")]
    AgentQuestionNotFound,
}
