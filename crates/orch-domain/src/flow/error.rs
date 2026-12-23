//! Flow bounded-context errors.

use thiserror::Error;

/// Stable error codes for flow operations.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum FlowError {
    #[error("flow.invalid_approval_id")]
    InvalidApprovalId(String),
    #[error("flow.invalid_approval_status")]
    InvalidApprovalStatus(String),
    #[error("flow.invalid_approval_scope")]
    InvalidApprovalScope(String),
    #[error("flow.invalid_approval_transition")]
    InvalidApprovalTransition { from: &'static str, to: &'static str },
    #[error("flow.invalid_agent_question_id")]
    InvalidAgentQuestionId(String),
    #[error("flow.invalid_agent_question_status")]
    InvalidAgentQuestionStatus(String),
    #[error("flow.invalid_agent_question_prompt")]
    InvalidAgentQuestionPrompt(String),
    #[error("flow.invalid_agent_question_choice")]
    InvalidAgentQuestionChoice(String),
    #[error("flow.invalid_agent_question_transition")]
    InvalidAgentQuestionTransition { from: &'static str, to: &'static str },
    #[error("flow.invalid_guardrail_check_id")]
    InvalidGuardrailCheckId(String),
    #[error("flow.unknown_flow_gate")]
    UnknownFlowGate(String),
    #[error("flow.gate_blocked")]
    GateBlocked,
    #[error("flow.approval_not_found")]
    ApprovalNotFound,
    #[error("flow.agent_question_not_found")]
    AgentQuestionNotFound,
}
