//! [`McpSessions`] outbound port.

use async_trait::async_trait;
use orch_domain::McpSignInSession;

use crate::shared::ports::PortError;

/// Who is signed in to each remote server, by the server's address.
#[async_trait]
pub trait McpSessions: Send + Sync {
    /// The session, without its tokens.
    async fn session(&self, address: &str) -> Result<Option<McpSignInSession>, PortError>;

    /// A token that is still valid, renewed when needed; `None` when the person has to sign in.
    async fn access_token(&self, address: &str) -> Result<Option<String>, PortError>;

    /// Ends the session here and, when the service allows it, there.
    async fn sign_out(&self, address: &str) -> Result<(), PortError>;
}
