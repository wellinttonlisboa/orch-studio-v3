//! Maps [`McpTransportInput`] to domain transport.

use orch_domain::{McpServerId, McpServerScope, McpTransport, plain_secret_entry};

use super::mcp_secret_input::McpSecretInput;
use super::mcp_transport_input::McpTransportInput;
use crate::mcp::services::McpCredentialVault;
use crate::shared::ports::PortError;

/// Converts wire transport input to a domain value.
pub fn transport_from_input(input: &McpTransportInput) -> Result<McpTransport, PortError> {
    let written = |text: &Option<String>| {
        text.as_deref().map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned).ok_or(
            PortError::Refused { code: "mcp.invalid_transport", subject: input.kind.clone() },
        )
    };
    match input.kind.as_str() {
        "stdio" => Ok(McpTransport::Stdio {
            command: written(&input.command)?,
            args: input.args.clone(),
            env: input.env.clone(),
        }),
        "http" => {
            let url = written(&input.url)?;
            if !url.starts_with("https://") && !url.starts_with("http://") {
                return Err(PortError::Refused { code: "mcp.invalid_address", subject: url });
            }
            Ok(McpTransport::Http { url, headers: input.headers.clone() })
        }
        other => {
            Err(PortError::Refused { code: "mcp.invalid_transport", subject: other.to_owned() })
        }
    }
}

/// Same, with a vault reference where each typed credential goes and none left in the open.
pub fn storable_transport(
    input: &McpTransportInput,
    secrets: &[McpSecretInput],
    id: &McpServerId,
    scope: &McpServerScope,
) -> Result<McpTransport, PortError> {
    let mut transport = transport_from_input(input)?;
    for secret in secrets {
        let place = McpCredentialVault::place(id, scope, &secret.entry)?;
        transport.set_credential(&secret.entry, &place.canonical());
    }
    if let Some(entry) = plain_secret_entry(&transport) {
        return Err(PortError::Refused { code: "mcp.plain_secret", subject: entry });
    }
    Ok(transport)
}

/// Puts typed credentials in the vault.
pub async fn keep_secrets(
    vault: &McpCredentialVault<'_>,
    secrets: &[McpSecretInput],
    id: &McpServerId,
    scope: &McpServerScope,
) -> Result<(), PortError> {
    for secret in secrets {
        vault.keep(id, scope, &secret.entry, &secret.value).await?;
    }
    Ok(())
}
