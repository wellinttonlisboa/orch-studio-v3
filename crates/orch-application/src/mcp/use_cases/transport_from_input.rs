//! Maps [`McpTransportInput`] to domain transport.

use super::mcp_transport_input::McpTransportInput;
use crate::shared::ports::PortError;
use orch_domain::McpTransport;

/// Converts wire transport input to a domain value.
pub fn transport_from_input(input: &McpTransportInput) -> Result<McpTransport, PortError> {
    match input.kind.as_str() {
        "stdio" => {
            let command = input
                .command
                .clone()
                .filter(|c| !c.trim().is_empty())
                .ok_or_else(|| PortError::Validation("stdio command is required".into()))?;
            Ok(McpTransport::Stdio {
                command,
                args: input.args.clone(),
                env: input.env.clone(),
            })
        }
        "http" => {
            let url = input
                .url
                .clone()
                .filter(|u| !u.trim().is_empty())
                .ok_or_else(|| PortError::Validation("http url is required".into()))?;
            Ok(McpTransport::Http { url, headers: input.headers.clone() })
        }
        other => Err(PortError::Validation(format!("unknown transport kind: {other}"))),
    }
}