//! What an agent asks a person in the middle of a run, and what the person answers.

use domain::{
    AgentAsk, AgentRequest, AgentRequestAnswer, AskedOption, AskedQuestion, QuestionAnswer,
    RunAllowance,
};
use serde::{Deserialize, Serialize};
use specta::Type;

/// What an agent waits for before it goes on with an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AgentRequestDto {
    pub ask: AgentAskDto,
    pub asked_at_unix_ms: u64,
    /// Empty while it waits.
    pub answer: Option<AgentRequestAnswerDto>,
    pub answered_at_unix_ms: Option<u64>,
}

/// What it wants to know.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AgentAskDto {
    Permission {
        /// Why, in the words of the agent, or empty.
        reason: String,
        for_run: RunAllowanceDto,
    },
    Questions {
        questions: Vec<AskedQuestionDto>,
    },
}

/// What a permission for the whole run would allow.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RunAllowanceDto {
    None,
    SameAction,
    EveryFileChange,
    Matching { patterns: Vec<String> },
}

/// One question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AskedQuestionDto {
    pub id: String,
    pub text: String,
    pub options: Vec<AskedOptionDto>,
    pub picks_many: bool,
}

/// One answer that the agent suggests.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AskedOptionDto {
    pub label: String,
    pub description: String,
}

/// What a person says to an agent that waits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AgentRequestAnswerDto {
    AllowOnce,
    AllowForRun,
    Deny,
    Answer { answers: Vec<QuestionAnswerDto> },
    LeaveToAgent,
}

/// Answer of one question.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct QuestionAnswerDto {
    pub question_id: String,
    /// Labels of the options picked, or what the person wrote.
    pub words: Vec<String>,
}

impl From<AgentRequest> for AgentRequestDto {
    fn from(request: AgentRequest) -> Self {
        let (answer, at) = request.answer.unzip();
        Self {
            ask: request.ask.into(),
            asked_at_unix_ms: request.asked_at_unix_ms,
            answer: answer.map(Into::into),
            answered_at_unix_ms: at,
        }
    }
}

impl From<AgentAsk> for AgentAskDto {
    fn from(ask: AgentAsk) -> Self {
        match ask {
            AgentAsk::Permission { reason, for_run } => {
                Self::Permission { reason, for_run: for_run.into() }
            }
            AgentAsk::Questions(questions) => {
                Self::Questions { questions: questions.into_iter().map(Into::into).collect() }
            }
        }
    }
}

impl From<RunAllowance> for RunAllowanceDto {
    fn from(allowance: RunAllowance) -> Self {
        match allowance {
            RunAllowance::None => Self::None,
            RunAllowance::SameAction => Self::SameAction,
            RunAllowance::EveryFileChange => Self::EveryFileChange,
            RunAllowance::Matching(patterns) => Self::Matching { patterns },
        }
    }
}

impl From<AskedQuestion> for AskedQuestionDto {
    fn from(question: AskedQuestion) -> Self {
        Self {
            id: question.id,
            text: question.text,
            options: question.options.into_iter().map(Into::into).collect(),
            picks_many: question.picks_many,
        }
    }
}

impl From<AskedOption> for AskedOptionDto {
    fn from(option: AskedOption) -> Self {
        Self { label: option.label, description: option.description }
    }
}

impl From<AgentRequestAnswer> for AgentRequestAnswerDto {
    fn from(answer: AgentRequestAnswer) -> Self {
        match answer {
            AgentRequestAnswer::AllowOnce => Self::AllowOnce,
            AgentRequestAnswer::AllowForRun => Self::AllowForRun,
            AgentRequestAnswer::Deny => Self::Deny,
            AgentRequestAnswer::LeaveToAgent => Self::LeaveToAgent,
            AgentRequestAnswer::Answer(answers) => Self::Answer {
                answers: answers
                    .into_iter()
                    .map(|own| QuestionAnswerDto { question_id: own.question_id, words: own.words })
                    .collect(),
            },
        }
    }
}

impl From<AgentRequestAnswerDto> for AgentRequestAnswer {
    fn from(answer: AgentRequestAnswerDto) -> Self {
        match answer {
            AgentRequestAnswerDto::AllowOnce => Self::AllowOnce,
            AgentRequestAnswerDto::AllowForRun => Self::AllowForRun,
            AgentRequestAnswerDto::Deny => Self::Deny,
            AgentRequestAnswerDto::LeaveToAgent => Self::LeaveToAgent,
            AgentRequestAnswerDto::Answer { answers } => Self::Answer(
                answers
                    .into_iter()
                    .map(|own| QuestionAnswer { question_id: own.question_id, words: own.words })
                    .collect(),
            ),
        }
    }
}
