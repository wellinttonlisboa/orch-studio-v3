//! [`AgentOutputChange`].

use super::{AgentAsk, AgentItemKind, AgentItemState, AgentUsage, PlanStep, UsageLimit};

/// What one line of a CLI means.
#[derive(Debug, Clone, PartialEq)]
pub enum AgentOutputChange {
    /// An item began, or tells more about itself.
    Started {
        /// Id of the item.
        id: String,
        /// Subagent that did it.
        parent_id: Option<String>,
        /// What it is.
        kind: AgentItemKind,
    },
    /// More text of a message or of a thought. It begins the item when it is new.
    Appended {
        /// Id of the item.
        id: String,
        /// `true` for a thought.
        reasoning: bool,
        /// Text to add.
        text: String,
    },
    /// A command wrote something while it runs.
    Printed {
        /// Id of the item.
        id: String,
        /// What it wrote.
        text: String,
        /// Whether `text` is everything until now, and not only what is new.
        whole: bool,
    },
    /// An item ended.
    Finished {
        /// Id of the item.
        id: String,
        /// How it ended.
        state: AgentItemState,
        /// What it is, when the end tells it better than the beginning, or alone.
        kind: Option<AgentItemKind>,
        /// What it answered.
        output: String,
    },
    /// The agent waits for a person before it goes on with an item.
    Asked {
        /// Id of the item. It begins when it is new.
        id: String,
        /// What it is.
        kind: AgentItemKind,
        /// What it asks.
        ask: AgentAsk,
    },
    /// The agent does not wait anymore, though nobody answered.
    Withdrawn {
        /// Id of the item.
        id: String,
    },
    /// The to-do list as it is now.
    Plan(Vec<PlanStep>),
    /// The usage as it is now, replacing what was known.
    Usage(AgentUsage),
    /// What the CLI says about the memory of the model. What it leaves out stays as it was.
    Context {
        /// Tokens in it.
        used: Option<u64>,
        /// Most tokens that fit.
        size: Option<u64>,
    },
    /// The CLI keeps this work under a name, and can go on with it later.
    Session {
        /// Name of the session in the CLI.
        id: String,
        /// Whether the CLI sums the session up when it is asked to.
        sums_up: bool,
    },
    /// The plan of the person ran out.
    Limit(UsageLimit),
    /// Model that answers.
    Model(String),
    /// The answer of the run, replacing an earlier one.
    Answer(String),
}
