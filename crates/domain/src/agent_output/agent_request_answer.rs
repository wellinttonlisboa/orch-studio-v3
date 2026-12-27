//! [`AgentRequestAnswer`].

/// What a person says to an agent that waits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentRequestAnswer {
    /// It may do this, this time.
    AllowOnce,
    /// It may do this until the run ends.
    AllowForRun,
    /// It may not.
    Deny,
    /// An answer for each question.
    Answer(Vec<QuestionAnswer>),
    /// The agent decides by itself.
    LeaveToAgent,
}

/// Answer of one question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionAnswer {
    /// Which question.
    pub question_id: String,
    /// Labels of the options picked, or what the person wrote.
    pub words: Vec<String>,
}
