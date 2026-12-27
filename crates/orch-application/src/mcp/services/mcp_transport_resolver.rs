//! [`McpTransportResolver`].

use orch_domain::{
    McpServerConfig, McpTransport, SecretRef, embedded_secret_ref, mcp_server_owns_secret,
};

use super::mcp_secret_reader::McpSecretReader;
use crate::mcp::ports::McpSessions;
use crate::shared::ports::PortError;
use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};

const AUTHORIZATION: &str = "Authorization";

/// Turns a stored connection into one that works: secrets in place, sign-in included.
#[derive(Clone, Copy)]
pub struct McpTransportResolver<'a> {
    store: &'a dyn SecretStorePort,
    metadata: &'a dyn SecretMetadataRepository,
    sessions: &'a dyn McpSessions,
}

impl<'a> McpTransportResolver<'a> {
    /// Creates the service.
    pub const fn new(
        store: &'a dyn SecretStorePort,
        metadata: &'a dyn SecretMetadataRepository,
        sessions: &'a dyn McpSessions,
    ) -> Self {
        Self { store, metadata, sessions }
    }

    /// Fails with `NotFound` or `Unauthorized` when a credential is missing or not meant for
    /// `reader`.
    pub async fn resolve(
        &self,
        server: &McpServerConfig,
        reader: McpSecretReader<'_>,
    ) -> Result<McpTransport, PortError> {
        let mut transport = server.transport().clone();
        for text in transport.credentials_mut() {
            let mut resolved = String::new();
            let mut rest = text.as_str();
            while let Some((range, place)) = embedded_secret_ref(rest) {
                let secret = self.secret(server, &place, reader).await?;
                resolved.push_str(&rest[..range.start]);
                resolved.push_str(&secret);
                rest = &rest[range.end..];
            }
            resolved.push_str(rest);
            *text = resolved;
        }
        self.sign_in(&mut transport).await?;
        Ok(transport)
    }

    async fn secret(
        &self,
        server: &McpServerConfig,
        place: &SecretRef,
        reader: McpSecretReader<'_>,
    ) -> Result<String, PortError> {
        let missing = || PortError::missing("vault.not_found", place.canonical());
        let metadata = self.metadata.find(place.scope(), place.key()).await?.ok_or_else(missing)?;
        let allowed = mcp_server_owns_secret(server, place)
            || match reader {
                McpSecretReader::Agent(profile) => {
                    profile.is_some_and(|slug| metadata.allows_profile(slug))
                }
                // A secret no profile may read is not meant to leave the vault at all.
                McpSecretReader::Person => !metadata.allowed_agent_profile_slugs().is_empty(),
            };
        if !allowed {
            return Err(PortError::Unauthorized(place.canonical()));
        }
        let value = self.store.get(place).await?.ok_or_else(missing)?;
        String::from_utf8(value).map_err(|_| missing())
    }

    async fn sign_in(&self, transport: &mut McpTransport) -> Result<(), PortError> {
        let McpTransport::Http { url, .. } = &*transport else { return Ok(()) };
        let has_own_key =
            transport.credentials().any(|(name, _)| name.eq_ignore_ascii_case(AUTHORIZATION));
        if has_own_key || self.sessions.session(url).await?.is_none() {
            return Ok(());
        }
        let token = self
            .sessions
            .access_token(url)
            .await?
            .ok_or_else(|| PortError::Unauthorized(url.clone()))?;
        transport.set_credential(AUTHORIZATION, &format!("Bearer {token}"));
        Ok(())
    }
}
