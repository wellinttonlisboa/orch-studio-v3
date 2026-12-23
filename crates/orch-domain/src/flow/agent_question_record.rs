//! Persistence snapshot for [`super::AgentQuestion`].

use super::agent_question_choice::AgentQuestionChoice;
use super::agent_question_id::AgentQuestionId;
use super::agent_question_status::AgentQuestionStatus;
use crate::board::CardId;

/// Field bundle for rehydrating an agent question from storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentQuestionRecord {
    /// Stable question id.
    pub id: AgentQuestionId,
    /// Owning board card id.
    pub card_id: CardId,
    /// Question prompt text.
    pub prompt: String,
    /// Optional multiple-choice options.
    pub choices: Vec<AgentQuestionChoice>,
    /// User answer when answered.
    pub answer: Option<String>,
    /// Whether the question blocks gates while open.
    pub blocking: bool,
    /// Lifecycle status.
    pub status: AgentQuestionStatus,
    /// Creation timestamp (Unix ms).
    pub created_at_unix_ms: i64,
    /// Last update timestamp (Unix ms).
    pub updated_at_unix_ms: i64,
}
