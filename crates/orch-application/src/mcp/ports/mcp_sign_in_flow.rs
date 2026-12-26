//! [`McpSignInFlow`] outbound port.

use async_trait::async_trait;
use orch_domain::McpSignInProgress;

use super::mcp_sign_in_request::McpSignInRequest;
use crate::shared::ports::PortError;

/// Signs a person in to a remote server through the browser.
#[async_trait]
pub trait McpSignInFlow: Send + Sync {
    /// Starts a sign-in, replacing one that still waits for the same address.
    async fn begin(&self, request: McpSignInRequest) -> Result<McpSignInProgress, PortError>;

    /// The sign-in of an address, if one was started.
    async fn progress(&self, address: &str) -> Option<McpSignInProgress>;

    /// Finishes with the address a browser on another computer ended on.
    async fn finish(&self, address: &str, landed_on: &str) -> Result<(), PortError>;

    /// Stops waiting.
    async fn cancel(&self, address: &str);
}
