//! Vault entries that belong to one MCP server.

use super::mcp_server_config::McpServerConfig;
use super::mcp_server_scope::McpServerScope;
use crate::vault::{SecretKey, SecretRef, SecretScope, SecretVaultError};

/// Where the value of a credential typed for `server` is kept. `entry` is the environment
/// variable or header the server reads.
pub fn mcp_server_secret(
    server_id: &str,
    scope: &McpServerScope,
    entry: &str,
) -> Result<SecretRef, SecretVaultError> {
    let key = SecretKey::new(format!("{}{}", prefix(server_id), shout(entry)))?;
    let scope = match scope {
        McpServerScope::Global => SecretScope::Global,
        McpServerScope::Project(id) => SecretScope::Project(id.clone()),
    };
    Ok(SecretRef::new(scope, key))
}

/// Whether `reference` was typed for `server`. Such a value goes wherever the server goes, so no
/// profile has to be allowed by name.
#[must_use]
pub fn mcp_server_owns_secret(server: &McpServerConfig, reference: &SecretRef) -> bool {
    let same_scope = match (server.scope(), reference.scope()) {
        (McpServerScope::Global, SecretScope::Global) => true,
        (McpServerScope::Project(own), SecretScope::Project(other)) => own == other,
        _ => false,
    };
    same_scope && reference.key().as_str().starts_with(&prefix(server.id().as_str()))
}

fn prefix(server_id: &str) -> String {
    format!("MCP_{}__", shout(server_id))
}

fn shout(text: &str) -> String {
    text.chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch.to_ascii_uppercase() } else { '_' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{mcp_server_owns_secret, mcp_server_secret};
    use crate::{McpServerConfig, McpServerId, McpServerScope, McpTransport, ProjectId};

    fn server(id: &str, scope: McpServerScope) -> McpServerConfig {
        let transport = McpTransport::Http { url: "https://x.example".into(), headers: vec![] };
        McpServerConfig::new(McpServerId::new(id).expect("id"), id, scope, transport, true)
            .expect("server")
    }

    #[test]
    fn a_server_owns_what_was_typed_for_it_in_its_scope() {
        let project = McpServerScope::Project(ProjectId::new("demo").expect("id"));
        let secret = mcp_server_secret("docs-mcp", &project, "Authorization").expect("secret");
        assert_eq!(secret.canonical(), "vault:project:demo/MCP_DOCS_MCP__AUTHORIZATION");
        assert!(mcp_server_owns_secret(&server("docs-mcp", project.clone()), &secret));
        assert!(!mcp_server_owns_secret(&server("docs", project), &secret));
        assert!(!mcp_server_owns_secret(&server("docs-mcp", McpServerScope::Global), &secret));
    }
}
