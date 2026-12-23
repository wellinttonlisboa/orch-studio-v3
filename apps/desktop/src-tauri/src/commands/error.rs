//! Tauri IPC command.
use serde::Serialize;
use specta::Type;

/// Typed IPC command failures.
#[derive(Debug, Serialize, Type, thiserror::Error)]
pub enum CommandError {
    /// Outbound port failure.
    #[error("{message}")]
    Port {
        /// Human-readable message.
        message: String,
    },
}

impl CommandError {
    /// Maps a port error.
    #[must_use]
    pub fn port(err: orch_application::shared::ports::PortError) -> Self {
        Self::Port {
            message: err.to_string(),
        }
    }
}