//! In-memory MCP ports for tests.

use std::sync::Mutex;

use orch_domain::{
    McpCheck, McpServerConfig, McpServerId, McpServerScope, McpSignInSession, McpToolAccess,
    McpToolSummary, ProjectId, SecretKey, SecretMetadata, SecretRef, SecretScope, VaultBackendKind,
};

use super::ports::{McpCheckRepository, McpServerChange, McpServerRepository, McpSessions};
use super::services::{McpCredentialVault, McpServerLocator, McpTransportResolver};
use super::use_cases::ConnectMcpServersHandler;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::{Clock, PortError};
use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};

/// Every MCP port over plain memory.
#[derive(Default)]
pub struct MemoryMcp {
    pub servers: Mutex<Vec<McpServerConfig>>,
    pub checks: Mutex<Vec<(McpServerConfig, McpCheck)>>,
    pub secrets: Mutex<Vec<(SecretMetadata, Vec<u8>)>>,
}

impl MemoryMcp {
    pub const fn locator(&self) -> McpServerLocator<'_> {
        McpServerLocator::new(self, self)
    }

    pub const fn vault(&self) -> McpCredentialVault<'_> {
        McpCredentialVault::new(self, self, self)
    }

    pub const fn resolver(&self) -> McpTransportResolver<'_> {
        McpTransportResolver::new(self, self, self)
    }

    pub const fn connect(&self) -> ConnectMcpServersHandler<'_> {
        ConnectMcpServersHandler::new(self, self, self.resolver())
    }

    pub fn secret(&self, place: &str) -> Option<String> {
        let secrets = self.secrets.lock().expect("secrets");
        secrets
            .iter()
            .find(|(meta, _)| {
                SecretRef::new(meta.scope().clone(), meta.key().clone()).canonical() == place
            })
            .map(|(_, value)| String::from_utf8(value.clone()).expect("utf8"))
    }
}

pub fn tool(name: &str, access: McpToolAccess) -> McpToolSummary {
    McpToolSummary::new(name, None, access).expect("tool")
}

#[async_trait::async_trait]
impl McpServerRepository for MemoryMcp {
    async fn list(&self, scope: &McpServerScope) -> Result<Vec<McpServerConfig>, PortError> {
        let servers = self.servers.lock().expect("servers");
        Ok(servers.iter().filter(|server| server.scope() == scope).cloned().collect())
    }

    async fn get(
        &self,
        scope: &McpServerScope,
        id: &McpServerId,
    ) -> Result<Option<McpServerConfig>, PortError> {
        Ok(McpServerRepository::list(self, scope)
            .await?
            .into_iter()
            .find(|server| server.id() == id))
    }

    async fn save(&self, config: &McpServerConfig) -> Result<(), PortError> {
        let mut servers = self.servers.lock().expect("servers");
        servers.retain(|row| row.id() != config.id() || row.scope() != config.scope());
        servers.push(config.clone());
        drop(servers);
        Ok(())
    }

    async fn change(
        &self,
        scope: &McpServerScope,
        id: &McpServerId,
        change: McpServerChange<'_>,
    ) -> Result<(), PortError> {
        let mut servers = self.servers.lock().expect("servers");
        if let Some(row) = servers.iter_mut().find(|row| row.id() == id && row.scope() == scope) {
            change(row);
        }
        drop(servers);
        Ok(())
    }

    async fn delete(&self, scope: &McpServerScope, id: &McpServerId) -> Result<(), PortError> {
        let mut servers = self.servers.lock().expect("servers");
        servers.retain(|row| row.id() != id || row.scope() != scope);
        drop(servers);
        Ok(())
    }
}

#[async_trait::async_trait]
impl McpCheckRepository for MemoryMcp {
    async fn find(&self, server: &McpServerConfig) -> Result<Option<McpCheck>, PortError> {
        let checks = self.checks.lock().expect("checks");
        let same = |row: &McpServerConfig| {
            row.id() == server.id()
                && row.scope() == server.scope()
                && row.transport() == server.transport()
        };
        Ok(checks.iter().rev().find(|(row, _)| same(row)).map(|(_, check)| check.clone()))
    }

    async fn save(&self, server: &McpServerConfig, check: &McpCheck) -> Result<(), PortError> {
        self.checks.lock().expect("checks").push((server.clone(), check.clone()));
        Ok(())
    }

    async fn forget(&self, server: &McpServerConfig) -> Result<(), PortError> {
        let mut checks = self.checks.lock().expect("checks");
        checks.retain(|(row, _)| row.id() != server.id() || row.scope() != server.scope());
        drop(checks);
        Ok(())
    }
}

#[async_trait::async_trait]
impl McpSessions for MemoryMcp {
    async fn session(&self, _: &str) -> Result<Option<McpSignInSession>, PortError> {
        Ok(None)
    }

    async fn access_token(&self, _: &str) -> Result<Option<String>, PortError> {
        Ok(None)
    }

    async fn sign_out(&self, _: &str) -> Result<(), PortError> {
        Ok(())
    }
}

#[async_trait::async_trait]
impl SecretStorePort for MemoryMcp {
    /// The value waits for its metadata, which arrives next.
    async fn put(&self, place: &SecretRef, value: &[u8]) -> Result<(), PortError> {
        let row =
            SecretMetadata::new(place.scope().clone(), place.key().clone(), "", None, vec![], 1);
        SecretMetadataRepository::delete(self, place.scope(), place.key()).await?;
        self.secrets.lock().expect("secrets").push((row, value.to_vec()));
        Ok(())
    }

    async fn get(&self, place: &SecretRef) -> Result<Option<Vec<u8>>, PortError> {
        Ok(self.secret(&place.canonical()).map(String::into_bytes))
    }

    async fn delete(&self, place: &SecretRef) -> Result<(), PortError> {
        SecretMetadataRepository::delete(self, place.scope(), place.key()).await
    }

    fn backend_kind(&self) -> VaultBackendKind {
        VaultBackendKind::EncryptedLocalFallback
    }
}

#[async_trait::async_trait]
impl SecretMetadataRepository for MemoryMcp {
    async fn list(&self, _: &SecretScope) -> Result<Vec<SecretMetadata>, PortError> {
        self.list_every().await
    }

    async fn find(
        &self,
        scope: &SecretScope,
        key: &SecretKey,
    ) -> Result<Option<SecretMetadata>, PortError> {
        let rows = self.list_every().await?;
        Ok(rows.into_iter().find(|row| row.scope() == scope && row.key() == key))
    }

    async fn save(&self, metadata: &SecretMetadata) -> Result<(), PortError> {
        let mut secrets = self.secrets.lock().expect("secrets");
        for (row, _) in secrets.iter_mut() {
            if row.scope() == metadata.scope() && row.key() == metadata.key() {
                *row = metadata.clone();
            }
        }
        drop(secrets);
        Ok(())
    }

    async fn delete(&self, scope: &SecretScope, key: &SecretKey) -> Result<(), PortError> {
        let mut secrets = self.secrets.lock().expect("secrets");
        secrets.retain(|(row, _)| row.scope() != scope || row.key() != key);
        drop(secrets);
        Ok(())
    }

    async fn count_for_project(&self, _: &ProjectId) -> Result<u32, PortError> {
        Ok(0)
    }

    async fn count_global(&self) -> Result<u32, PortError> {
        Ok(0)
    }

    async fn list_every(&self) -> Result<Vec<SecretMetadata>, PortError> {
        let secrets = self.secrets.lock().expect("secrets");
        Ok(secrets.iter().map(|(row, _)| row.clone()).collect())
    }
}

#[async_trait::async_trait]
impl ProjectRepository for MemoryMcp {
    async fn list(&self) -> Result<Vec<orch_domain::Project>, PortError> {
        Ok(vec![])
    }

    async fn find_by_id(&self, _: &ProjectId) -> Result<Option<orch_domain::Project>, PortError> {
        Ok(None)
    }

    async fn save(&self, _: &orch_domain::Project) -> Result<(), PortError> {
        Ok(())
    }

    async fn remove(&self, _: &ProjectId) -> Result<(), PortError> {
        Ok(())
    }
}

impl Clock for MemoryMcp {
    fn now_rfc3339(&self) -> String {
        "1970-01-01T00:00:00Z".to_owned()
    }

    fn unix_millis(&self) -> u64 {
        1
    }
}
