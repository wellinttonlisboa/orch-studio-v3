//! Board outbound adapters.

mod cli_agent_run_executor;
mod file_card_spec_scaffolder;
mod fs_card_artifact_store;
mod in_memory_agent_run_registry;
pub mod persistence;

pub use cli_agent_run_executor::CliAgentRunExecutor;
pub use file_card_spec_scaffolder::FileCardSpecScaffolder;
pub use fs_card_artifact_store::FsCardArtifactStore;
pub use in_memory_agent_run_registry::InMemoryAgentRunRegistry;
pub use persistence::FileBoardRepository;
