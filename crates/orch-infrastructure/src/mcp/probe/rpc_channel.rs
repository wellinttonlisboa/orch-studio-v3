//! [`RpcChannel`].

use async_trait::async_trait;
use serde_json::Value;

use super::probe_error::ProbeError;

/// Carries JSON-RPC messages to one server.
#[async_trait]
pub trait RpcChannel: Send {
    /// Sends a request and waits for the reply with its id.
    async fn call(&mut self, request: &Value, id: i64) -> Result<Value, ProbeError>;

    /// Sends a message that has no reply.
    async fn notify(&mut self, message: &Value) -> Result<(), ProbeError>;
}
