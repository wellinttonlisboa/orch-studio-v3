//! [`PtyRunner`] outbound port.

use async_trait::async_trait;
use orch_domain::{TerminalSession, TerminalSessionId};

use super::spawn_pty_request::SpawnPtyRequest;
use super::terminal_output_receiver::TerminalOutputReceiver;
use crate::shared::ports::PortError;

/// Host PTY process control.
#[async_trait]
pub trait PtyRunner: Send + Sync {
    /// Spawns a session and returns its domain snapshot.
    async fn spawn(&self, request: SpawnPtyRequest) -> Result<TerminalSession, PortError>;

    /// Writes raw bytes to the session stdin.
    async fn write_input(
        &self,
        session_id: &TerminalSessionId,
        data: &[u8],
    ) -> Result<(), PortError>;

    /// Resizes the terminal grid.
    async fn resize(
        &self,
        session_id: &TerminalSessionId,
        rows: u16,
        cols: u16,
    ) -> Result<(), PortError>;

    /// Terminates the session.
    async fn stop(&self, session_id: &TerminalSessionId) -> Result<(), PortError>;

    /// Subscribes to streamed output for an active session.
    async fn subscribe_output(
        &self,
        session_id: &TerminalSessionId,
    ) -> Option<TerminalOutputReceiver>;
}
