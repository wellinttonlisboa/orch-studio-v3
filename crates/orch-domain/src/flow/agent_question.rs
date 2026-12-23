//! [`AgentQuestion`] aggregate.

use super::agent_question_choice::AgentQuestionChoice;
use super::agent_question_id::AgentQuestionId;
use super::agent_question_status::AgentQuestionStatus;
use super::error::FlowError;
use crate::board::CardId;

/// Blocking or informational question from an agent run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentQuestion {
    id: AgentQuestionId,
    card_id: CardId,
    prompt: String,
    choices: Vec<AgentQuestionChoice>,
    answer: Option<String>,
    blocking: bool,
    status: AgentQuestionStatus,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

impl AgentQuestion {
    pub fn new_open(
        id: AgentQuestionId,
        card_id: CardId,
        prompt: impl Into<String>,
        choices: Vec<AgentQuestionChoice>,
        blocking: bool,
        now_unix_ms: i64,
    ) -> Result<Self, FlowError> {
        let prompt = prompt.into();
        if prompt.trim().is_empty() {
            return Err(FlowError::InvalidAgentQuestionPrompt(prompt));
        }
        Ok(Self {
            id,
            card_id,
            prompt,
            choices,
            answer: None,
            blocking,
            status: AgentQuestionStatus::Open,
            created_at_unix_ms: now_unix_ms,
            updated_at_unix_ms: now_unix_ms,
        })
    }

    pub fn restore(
        id: AgentQuestionId,
        card_id: CardId,
        prompt: String,
        choices: Vec<AgentQuestionChoice>,
        answer: Option<String>,
        blocking: bool,
        status: AgentQuestionStatus,
        created_at_unix_ms: i64,
        updated_at_unix_ms: i64,
    ) -> Result<Self, FlowError> {
        if prompt.trim().is_empty() {
            return Err(FlowError::InvalidAgentQuestionPrompt(prompt));
        }
        Ok(Self {
            id,
            card_id,
            prompt,
            choices,
            answer,
            blocking,
            status,
            created_at_unix_ms,
            updated_at_unix_ms,
        })
    }

    #[must_use]
    pub fn id(&self) -> &AgentQuestionId {
        &self.id
    }

    #[must_use]
    pub fn card_id(&self) -> &CardId {
        &self.card_id
    }

    #[must_use]
    pub fn prompt(&self) -> &str {
        &self.prompt
    }

    #[must_use]
    pub fn choices(&self) -> &[AgentQuestionChoice] {
        &self.choices
    }

    #[must_use]
    pub fn answer(&self) -> Option<&str> {
        self.answer.as_deref()
    }

    #[must_use]
    pub const fn blocking(&self) -> bool {
        self.blocking
    }

    #[must_use]
    pub const fn status(&self) -> AgentQuestionStatus {
        self.status
    }

    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    #[must_use]
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }

    pub fn answer_with(
        &mut self,
        answer: impl Into<String>,
        now_unix_ms: i64,
    ) -> Result<(), FlowError> {
        if self.status != AgentQuestionStatus::Open {
            return Err(FlowError::InvalidAgentQuestionTransition {
                from: self.status.as_str(),
                to: AgentQuestionStatus::Answered.as_str(),
            });
        }
        self.answer = Some(answer.into());
        self.status = AgentQuestionStatus::Answered;
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }

    pub fn dismiss(&mut self, now_unix_ms: i64) -> Result<(), FlowError> {
        if self.status != AgentQuestionStatus::Open {
            return Err(FlowError::InvalidAgentQuestionTransition {
                from: self.status.as_str(),
                to: AgentQuestionStatus::Dismissed.as_str(),
            });
        }
        self.status = AgentQuestionStatus::Dismissed;
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }

    #[must_use]
    pub fn blocks_gate(&self) -> bool {
        self.blocking && self.status == AgentQuestionStatus::Open
    }
}
