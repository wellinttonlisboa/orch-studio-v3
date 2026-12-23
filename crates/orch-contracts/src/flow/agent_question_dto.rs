//! Transport DTO.

use orch_domain::AgentQuestion;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// JSON-serializable DTO.
pub struct AgentQuestionChoiceDto {
    /// `id` field.
    pub id: String,
    /// `label` field.
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
/// JSON-serializable DTO.
pub struct AgentQuestionDto {
    /// `id` field.
    pub id: String,
    /// `card_id` field.
    pub card_id: String,
    /// `prompt` field.
    pub prompt: String,
    /// `choices` field.
    pub choices: Vec<AgentQuestionChoiceDto>,
    /// `answer` field.
    pub answer: Option<String>,
    /// `blocking` field.
    pub blocking: bool,
    /// `status` field.
    pub status: String,
    /// `created_at_unix_ms` field.
    #[specta(type = f64)]
    pub created_at_unix_ms: i64,
    /// `updated_at_unix_ms` field.
    #[specta(type = f64)]
    pub updated_at_unix_ms: i64,
}

impl From<AgentQuestion> for AgentQuestionDto {
    fn from(value: AgentQuestion) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            card_id: value.card_id().as_str().to_owned(),
            prompt: value.prompt().to_owned(),
            choices: value
                .choices()
                .iter()
                .map(|c| AgentQuestionChoiceDto {
                    id: c.id().to_owned(),
                    label: c.label().to_owned(),
                })
                .collect(),
            answer: value.answer().map(str::to_owned),
            blocking: value.blocking(),
            status: value.status().as_str().to_owned(),
            created_at_unix_ms: value.created_at_unix_ms(),
            updated_at_unix_ms: value.updated_at_unix_ms(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
/// JSON-serializable DTO.
pub struct AskAgentQuestionBody {
    /// `card_id` field.
    pub card_id: String,
    /// `prompt` field.
    pub prompt: String,
    /// `choices` field.
    pub choices: Vec<AgentQuestionChoiceDto>,
    /// `blocking` field.
    pub blocking: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
/// JSON-serializable DTO.
pub struct AnswerAgentQuestionBody {
    /// `answer` field.
    pub answer: String,
}
