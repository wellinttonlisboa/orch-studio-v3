//! [`McpCredentialVault`].

use orch_domain::{
    McpServerConfig, McpServerId, McpServerScope, SecretRef, embedded_secret_ref,
    mcp_server_owns_secret, mcp_server_secret,
};

use super::mcp_server_key::McpServerKey;
use crate::shared::ports::{Clock, PortError};
use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};
use crate::vault::use_cases::{
    DeleteSecretHandler, DeleteSecretQuery, UpsertSecretHandler, UpsertSecretQuery,
};

/// Keeps the credentials typed for MCP servers in the vault.
#[derive(Clone, Copy)]
pub struct McpCredentialVault<'a> {
    store: &'a dyn SecretStorePort,
    metadata: &'a dyn SecretMetadataRepository,
    clock: &'a dyn Clock,
}

impl<'a> McpCredentialVault<'a> {
    /// Creates the service.
    pub const fn new(
        store: &'a dyn SecretStorePort,
        metadata: &'a dyn SecretMetadataRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { store, metadata, clock }
    }

    /// Where the value of `entry` is kept.
    pub fn place(
        id: &McpServerId,
        scope: &McpServerScope,
        entry: &str,
    ) -> Result<SecretRef, PortError> {
        mcp_server_secret(id.as_str(), scope, entry).map_err(|_| PortError::Refused {
            code: "mcp.invalid_entry",
            subject: entry.to_owned(),
        })
    }

    /// Keeps a value and returns where.
    pub async fn keep(
        &self,
        id: &McpServerId,
        scope: &McpServerScope,
        entry: &str,
        value: &str,
    ) -> Result<SecretRef, PortError> {
        let place = Self::place(id, scope, entry)?;
        UpsertSecretHandler::new(self.store, self.metadata, self.clock)
            .handle(UpsertSecretQuery {
                scope: place.scope().clone(),
                key: place.key().clone(),
                label: format!("{} · {entry}", id.as_str()),
                description: None,
                allowed_agent_profile_slugs: vec![],
                value: Some(value.trim().as_bytes().to_vec()),
            })
            .await?;
        Ok(place)
    }

    /// Credentials the server reads from the vault, and whether each one is there.
    pub async fn keys(&self, server: &McpServerConfig) -> Result<Vec<McpServerKey>, PortError> {
        let mut keys = Vec::new();
        for (entry, value) in server.transport().credentials() {
            if let Some((_, place)) = embedded_secret_ref(value) {
                let kept = self.metadata.find(place.scope(), place.key()).await?.is_some();
                keys.push(McpServerKey { entry: entry.to_owned(), kept });
            }
        }
        Ok(keys)
    }

    /// Deletes the values typed for `server` that `still_used` no longer reads.
    pub async fn forget_unused(
        &self,
        server: &McpServerConfig,
        still_used: Option<&McpServerConfig>,
    ) -> Result<(), PortError> {
        let used: Vec<_> = still_used.into_iter().flat_map(places).collect();
        for place in places(server) {
            let own = mcp_server_owns_secret(server, &place);
            let kept = self.metadata.find(place.scope(), place.key()).await?.is_some();
            if own && kept && !used.contains(&place) {
                DeleteSecretHandler::new(self.store, self.metadata)
                    .handle(DeleteSecretQuery {
                        scope: place.scope().clone(),
                        key: place.key().clone(),
                    })
                    .await?;
            }
        }
        Ok(())
    }
}

fn places(server: &McpServerConfig) -> Vec<SecretRef> {
    server
        .transport()
        .credentials()
        .filter_map(|(_, value)| embedded_secret_ref(value).map(|(_, place)| place))
        .collect()
}
