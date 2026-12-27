//! Work of agent CLIs, for a card or for a conversation: starting it, following it, answering it,
//! and reading it again.

mod agent_run_summary;
mod held_agent_run_executor;
pub mod ports;
pub mod use_cases;

pub use agent_run_summary::AgentRunSummary;
pub use held_agent_run_executor::HeldAgentRunExecutor;
