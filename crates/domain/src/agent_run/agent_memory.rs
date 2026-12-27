//! [`AgentMemory`].

/// What a CLI remembers from one run to the next.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum AgentMemory {
    /// Nothing: each run stands alone.
    #[default]
    None,
    /// It begins a session that a later run goes on with.
    Begin,
    /// It goes on with a session. When the CLI lost it, the prompt of the task begins another.
    GoOn(ResumedSession),
}

impl AgentMemory {
    /// Puts something before what a session hears now.
    #[must_use]
    pub fn with_news(self, text: &str) -> Self {
        match self {
            Self::GoOn(ResumedSession { id, ask: SessionAsk::Say(news), cost_micro_usd }) => {
                let ask = SessionAsk::Say(format!("{text}{news}"));
                Self::GoOn(ResumedSession { id, ask, cost_micro_usd })
            }
            other => other,
        }
    }
}

/// A session that a CLI already has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumedSession {
    /// Its name in the CLI.
    pub id: String,
    /// What it hears now.
    pub ask: SessionAsk,
    /// What it cost until now. Some CLIs tell the cost of the whole session.
    pub cost_micro_usd: u64,
}

/// What a session hears.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionAsk {
    /// What is new since its last answer.
    Say(String),
    /// To sum itself up, which gives room in the memory of the model.
    SumUp,
}
