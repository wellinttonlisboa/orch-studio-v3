//! Tests for [`super::handler::ConnectMcpServersHandler`].

use orch_domain::{
    AgentProfileSlug, McpServerConfig, McpServerId, McpServerScope, McpTransport, ProjectId,
    SecretKey, SecretMetadata, SecretRef, SecretScope, VaultBackendKind,
};

use super::handler::ConnectMcpServersHandler;
use super::query::ConnectMcpServersQuery;
use crate::mcp::ports::McpServerRepository;
use crate::shared::ports::PortError;
use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};
use crate::vault::use_cases::ResolveAuthorizedSecretHandler;

/// One global server whose header points at the vault.
struct Servers;

#[async_trait::async_trait]
impl McpServerRepository for Servers {
    async fn list(&self, scope: &McpServerScope) -> Result<Vec<McpServerConfig>, PortError> {
        if *scope != McpServerScope::Global {
            return Ok(vec![]);
        }
        let transport = McpTransport::Http {
            url: "https://jira.example/mcp".to_owned(),
            headers: vec!["Authorization: Bearer vault:global/JIRA_TOKEN".to_owned()],
        };
        let id = McpServerId::new("jira").expect("id");
        Ok(vec![
            McpServerConfig::new(id, "Jira", McpServerScope::Global, transport, true)
                .expect("server"),
        ])
    }

    async fn get(
        &self,
        _: &McpServerScope,
        _: &McpServerId,
    ) -> Result<Option<McpServerConfig>, PortError> {
        Ok(None)
    }

    async fn save(&self, _: &McpServerConfig) -> Result<(), PortError> {
        Ok(())
    }

    async fn delete(&self, _: &McpServerScope, _: &McpServerId) -> Result<(), PortError> {
        Ok(())
    }
}

/// Holds `JIRA_TOKEN`, which only the implementer may read.
struct Vault;

#[async_trait::async_trait]
impl SecretStorePort for Vault {
    async fn put(&self, _: &SecretRef, _: &[u8]) -> Result<(), PortError> {
        Ok(())
    }

    async fn get(&self, _: &SecretRef) -> Result<Option<Vec<u8>>, PortError> {
        Ok(Some(b"s3cret".to_vec()))
    }

    async fn delete(&self, _: &SecretRef) -> Result<(), PortError> {
        Ok(())
    }

    fn backend_kind(&self) -> VaultBackendKind {
        VaultBackendKind::EncryptedLocalFallback
    }
}

#[async_trait::async_trait]
impl SecretMetadataRepository for Vault {
    async fn list(&self, _: &SecretScope) -> Result<Vec<SecretMetadata>, PortError> {
        Ok(vec![])
    }

    async fn find(
        &self,
        scope: &SecretScope,
        key: &SecretKey,
    ) -> Result<Option<SecretMetadata>, PortError> {
        let allowed = vec![AgentProfileSlug::new("implementer").expect("slug")];
        Ok(Some(SecretMetadata::new(scope.clone(), key.clone(), "Jira", None, allowed, 1)))
    }

    async fn save(&self, _: &SecretMetadata) -> Result<(), PortError> {
        Ok(())
    }

    async fn delete(&self, _: &SecretScope, _: &SecretKey) -> Result<(), PortError> {
        Ok(())
    }

    async fn count_for_project(&self, _: &ProjectId) -> Result<u32, PortError> {
        Ok(0)
    }

    async fn count_global(&self) -> Result<u32, PortError> {
        Ok(0)
    }

    async fn list_every(&self) -> Result<Vec<SecretMetadata>, PortError> {
        Ok(vec![])
    }
}

async fn connect(profile: Option<&str>, allowed: &[&str]) -> Result<Vec<String>, PortError> {
    let servers = ConnectMcpServersHandler::new(
        &Servers,
        ResolveAuthorizedSecretHandler::new(&Vault, &Vault),
    )
    .handle(ConnectMcpServersQuery {
        project_id: ProjectId::new("demo").expect("id"),
        profile: profile.map(|slug| AgentProfileSlug::new(slug).expect("slug")),
        allowed: allowed.iter().map(|id| (*id).to_owned()).collect(),
    })
    .await?;
    assert!(!format!("{servers:?}").contains("s3cret"));
    Ok(servers
        .into_iter()
        .flat_map(|mut server| server.transport.credentials_mut().clone())
        .collect())
}

#[tokio::test]
async fn an_authorized_profile_gets_the_server_with_its_secret() {
    let headers = connect(Some("implementer"), &[]).await.expect("servers");
    assert_eq!(headers, ["Authorization: Bearer s3cret"]);
}

#[tokio::test]
async fn a_server_nobody_chose_is_left_out_without_its_secret() {
    assert!(connect(Some("reviewer"), &[]).await.expect("servers").is_empty());
    assert!(connect(None, &[]).await.expect("servers").is_empty());
}

#[tokio::test]
async fn a_chosen_server_without_its_secret_stops_the_run() {
    let error = connect(Some("reviewer"), &["jira"]).await.expect_err("refused");
    assert!(matches!(
        error,
        PortError::Refused { code: "mcp.secret_unavailable", subject } if subject == "Jira"
    ));
}
