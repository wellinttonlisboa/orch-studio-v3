//! Use cases of the updates.

mod ask_agent_update;
mod get_agent_updates;
mod give_up_agent_update;
mod run_agent_updates;

pub use ask_agent_update::AskAgentUpdateHandler;
pub use get_agent_updates::{AgentStanding, AgentStandings, GetAgentUpdatesHandler};
pub use give_up_agent_update::GiveUpAgentUpdateHandler;
pub use run_agent_updates::RunAgentUpdatesHandler;

#[cfg(test)]
#[path = "agent_updates_test.rs"]
mod agent_updates_test;
