//! Tauri IPC commands by bounded context.

mod error;

mod agent_run_subscriptions;
pub mod agent_sessions;
pub mod agents;
pub mod app_updater;
pub mod board;
pub mod card_orchestration;
pub mod devices;
pub mod doctor;
pub mod flow;
pub mod git;
pub mod global_skills;
pub mod health;
pub mod index;
pub mod journal;
pub mod knowledge;
pub mod mcp;
pub mod notifications;
pub mod project_files;
pub mod project_init;
pub mod projects;
pub mod quality;
pub mod rag;
pub mod settings;
pub mod skills;
pub mod sprints;
pub mod terminal;
pub mod terminals;

pub use agent_run_subscriptions::AgentRunSubscriptions;
pub use error::CommandError;

use std::sync::Arc;

use orch_bootstrap::OrchRuntime;

/// Managed runtime state.
pub struct AppRuntime(pub Arc<OrchRuntime>);
