use orch_domain::AgentQuestion;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentQuestionChoiceDto {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentQuestionDto {
    pub id: String,
    pub card_id: String,
    pub prompt: String,
    pub choices: Vec<AgentQuestionChoiceDto>,
    pub answer: Option<String>,
    pub blocking: bool,
    pub status: String,
    pub created_at_unix_ms: i64,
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
pub struct AskAgentQuestionBody {
    pub card_id: String,
    pub prompt: String,
    pub choices: Vec<AgentQuestionChoiceDto>,
    pub blocking: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct AnswerAgentQuestionBody {
    pub answer: String,
}
