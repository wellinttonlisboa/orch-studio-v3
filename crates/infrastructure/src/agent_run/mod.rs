//! Runs agent CLIs, for cards and for conversations.

mod agent_run_ends_channel;
mod cli_agent_run_executor;
mod in_memory_agent_run_registry;
mod live_agent_runs;
mod owner_outcome_applier;
mod run_keeper;
mod run_pieces;
mod run_voice;
mod sqlite_agent_run_history;
mod sqlite_plan_reminder_repository;
mod stored_agent_run;

pub use agent_run_ends_channel::AgentRunEndsChannel;
pub use cli_agent_run_executor::{AgentRunMounts, AgentRunResults, CliAgentRunExecutor};
pub use in_memory_agent_run_registry::InMemoryAgentRunRegistry;
pub use owner_outcome_applier::OwnerOutcomeApplier;
pub(crate) use run_voice::RunVoice;
pub use sqlite_agent_run_history::SqliteAgentRunHistory;
pub use sqlite_plan_reminder_repository::SqlitePlanReminderRepository;
