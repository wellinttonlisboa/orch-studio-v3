//! [`AgentRequest`].

use super::{AgentRequestAnswer, AgentRequestError};

/// What an agent waits a person for before it goes on with an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentRequest {
    /// What it wants to know.
    pub ask: AgentAsk,
    /// When it began to wait.
    pub asked_at_unix_ms: u64,
    /// What the person said, and when.
    pub answer: Option<(AgentRequestAnswer, u64)>,
}

/// What an agent may ask in the middle of its work.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentAsk {
    /// Whether it may do what the item says.
    Permission {
        /// Why, in the words of the agent, or empty.
        reason: String,
        /// What a permission for the whole run would allow.
        for_run: RunAllowance,
    },
    /// Decisions that belong to the person.
    Questions(Vec<AskedQuestion>),
}

/// What is allowed until the run ends, when the person allows more than one action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RunAllowance {
    /// The CLI only takes a permission for this action.
    None,
    /// The same action again.
    SameAction,
    /// Every change of a file in the project.
    EveryFileChange,
    /// Whatever fits one of these patterns, as the CLI writes them.
    Matching(Vec<String>),
}

/// One question of an agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskedQuestion {
    /// Unique inside its request.
    pub id: String,
    /// The question.
    pub text: String,
    /// Answers that the agent suggests.
    pub options: Vec<AskedOption>,
    /// Whether many of them may be picked.
    pub picks_many: bool,
}

/// One answer that an agent suggests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskedOption {
    /// The answer.
    pub label: String,
    /// What it means, or empty.
    pub description: String,
}

impl AgentRequest {
    /// A request that nobody answered yet.
    #[must_use]
    pub const fn new(ask: AgentAsk, now: u64) -> Self {
        Self { ask, asked_at_unix_ms: now, answer: None }
    }

    /// Takes the answer of a person, once.
    pub fn take(&mut self, answer: AgentRequestAnswer, now: u64) -> Result<(), AgentRequestError> {
        if self.answer.is_some() {
            return Err(AgentRequestError::AlreadyAnswered);
        }
        if !self.ask.fits(&answer) {
            return Err(AgentRequestError::AnswerDoesNotFit);
        }
        self.answer = Some((answer, now));
        Ok(())
    }
}

impl AgentAsk {
    fn fits(&self, answer: &AgentRequestAnswer) -> bool {
        match (self, answer) {
            (Self::Permission { .. }, AgentRequestAnswer::AllowOnce | AgentRequestAnswer::Deny)
            | (Self::Questions(_), AgentRequestAnswer::LeaveToAgent) => true,
            (Self::Permission { for_run, .. }, AgentRequestAnswer::AllowForRun) => {
                *for_run != RunAllowance::None
            }
            (Self::Questions(questions), AgentRequestAnswer::Answer(answers)) => {
                questions.len() == answers.len()
                    && questions.iter().all(|question| {
                        answers
                            .iter()
                            .find(|own| own.question_id == question.id)
                            .is_some_and(|own| question.fits(&own.words))
                    })
            }
            _ => false,
        }
    }
}

impl AskedQuestion {
    fn fits(&self, words: &[String]) -> bool {
        let said = words.iter().all(|own| !own.trim().is_empty());
        said && !words.is_empty() && (self.picks_many || words.len() == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent_output::QuestionAnswer;

    fn permission(for_run: RunAllowance) -> AgentRequest {
        AgentRequest::new(AgentAsk::Permission { reason: String::new(), for_run }, 1)
    }

    fn answer(question: &str, words: &[&str]) -> AgentRequestAnswer {
        AgentRequestAnswer::Answer(vec![QuestionAnswer {
            question_id: question.to_owned(),
            words: words.iter().map(|own| (*own).to_owned()).collect(),
        }])
    }

    #[test]
    fn a_permission_is_given_once_and_only_as_far_as_the_cli_takes_it() {
        let mut request = permission(RunAllowance::None);
        assert_eq!(
            request.take(AgentRequestAnswer::AllowForRun, 2),
            Err(AgentRequestError::AnswerDoesNotFit)
        );
        request.take(AgentRequestAnswer::Deny, 3).expect("fits");
        assert_eq!(request.answer, Some((AgentRequestAnswer::Deny, 3)));
        assert_eq!(
            request.take(AgentRequestAnswer::AllowOnce, 4),
            Err(AgentRequestError::AlreadyAnswered)
        );
        let mut request = permission(RunAllowance::SameAction);
        assert!(request.take(AgentRequestAnswer::AllowForRun, 2).is_ok());
    }

    #[test]
    fn every_question_needs_words_of_the_person() {
        let question = |picks_many| AskedQuestion {
            id: "color".to_owned(),
            text: "Which color?".to_owned(),
            options: Vec::new(),
            picks_many,
        };
        let one = AgentRequest::new(AgentAsk::Questions(vec![question(false)]), 1);
        for wrong in [
            answer("color", &[]),
            answer("color", &[" "]),
            answer("size", &["Red"]),
            answer("color", &["Red", "Blue"]),
            AgentRequestAnswer::AllowOnce,
        ] {
            assert!(one.clone().take(wrong.clone(), 2).is_err(), "{wrong:?}");
        }
        assert!(one.clone().take(answer("color", &["Green"]), 2).is_ok());
        let mut one = one;
        assert!(one.take(AgentRequestAnswer::LeaveToAgent, 2).is_ok());
        let mut many = AgentRequest::new(AgentAsk::Questions(vec![question(true)]), 1);
        assert!(many.take(answer("color", &["Red", "Blue"]), 2).is_ok());
    }
}
