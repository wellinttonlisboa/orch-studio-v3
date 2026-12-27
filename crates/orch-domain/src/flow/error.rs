//! Flow bounded-context errors.

use thiserror::Error;

/// Stable error codes for flow operations.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FlowError {
    /// Approval id validation failed.
    #[error("request.invalid_id: {0}")]
    InvalidApprovalId(String),
    /// Unknown approval status token.
    #[error("request.invalid_value: {0}")]
    InvalidApprovalStatus(String),
    /// Approval scope token is empty.
    #[error("request.invalid_value: {0}")]
    InvalidApprovalScope(String),
    /// Illegal approval status transition.
    #[error("flow.approval_already_decided")]
    InvalidApprovalTransition {
        /// Current status label.
        from: &'static str,
        /// Requested status label.
        to: &'static str,
    },
    /// Agent question id validation failed.
    #[error("request.invalid_id: {0}")]
    InvalidAgentQuestionId(String),
    /// Unknown agent question status token.
    #[error("request.invalid_value: {0}")]
    InvalidAgentQuestionStatus(String),
    /// Agent question prompt is empty.
    #[error("flow.question_without_text")]
    InvalidAgentQuestionPrompt(String),
    /// Choice id or label is invalid.
    #[error("flow.invalid_answer")]
    InvalidAgentQuestionChoice(String),
    /// Illegal agent question status transition.
    #[error("flow.question_already_closed")]
    InvalidAgentQuestionTransition {
        /// Current status label.
        from: &'static str,
        /// Requested status label.
        to: &'static str,
    },
    /// Guardrail check id validation failed.
    #[error("request.invalid_id: {0}")]
    InvalidGuardrailCheckId(String),
    /// Unrecognized flow gate name.
    #[error("request.invalid_value: {0}")]
    UnknownFlowGate(String),
    /// Transition blocked by guardrail evaluation.
    #[error("flow.gate_blocked")]
    GateBlocked,
    /// Approval id not found in repository.
    #[error("flow.approval_not_found")]
    ApprovalNotFound,
    /// Agent question id not found in repository.
    #[error("flow.question_not_found")]
    AgentQuestionNotFound,
}
