//! Tauri IPC commands by bounded context.

mod error;

pub mod agents;
pub mod board;
pub mod git;
pub mod health;
pub mod projects;
pub mod terminal;

pub use error::CommandError;

use std::sync::Arc;

use orch_bootstrap::OrchRuntime;

/// Managed runtime state.
pub struct AppRuntime(pub Arc<OrchRuntime>);
