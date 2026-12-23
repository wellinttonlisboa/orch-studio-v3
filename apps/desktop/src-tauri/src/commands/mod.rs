//! Tauri IPC commands by bounded context.

mod error;

pub mod agents;
pub mod health;
pub mod projects;

pub use error::CommandError;

use std::sync::Arc;

use orch_bootstrap::OrchRuntime;

/// Managed runtime state.
pub struct AppRuntime(pub Arc<OrchRuntime>);
