//! Tests for [`super::ConnectMcpServersHandler`].

use domain::{
    AgentProfileSlug, AgentRunOwner, CardId, McpCheck, McpProbeResult, McpServerConfig,
    McpServerId, McpServerScope, McpToolAccess, McpTransport, ProjectId, SecretKey, SecretMetadata,
    SecretScope,
};

use super::ConnectMcpServersQuery;
use crate::mcp::ports::McpCheckRepository;
use crate::mcp::test_support::{MemoryMcp, tool};
use crate::shared::ports::PortError;

fn jira(reference: &str) -> McpServerConfig {
    let transport = McpTransport::Http {
        url: "https://jira.example/mcp".to_owned(),
        headers: vec![format!("Authorization: Bearer {reference}")],
    };
    let id = McpServerId::new("jira").expect("id");
    McpServerConfig::new(id, "Jira", McpServerScope::Global, transport, true).expect("server")
}

/// One checked server whose secret only `reader` may use, when there is one.
async fn mcp(reference: &str, key: &str, reader: Option<&str>) -> MemoryMcp {
    let mcp = MemoryMcp::default();
    let allowed = reader.map(|slug| AgentProfileSlug::new(slug).expect("slug"));
    let key = SecretKey::new(key).expect("key");
    let metadata =
        SecretMetadata::new(SecretScope::Global, key, "", None, allowed.into_iter().collect(), 1);
    mcp.secrets.lock().expect("secrets").push((metadata, b"s3cret".to_vec()));
    let server = jira(reference);
    let tools =
        vec![tool("get_issue", McpToolAccess::Read), tool("create_issue", McpToolAccess::Write)];
    let check = McpCheck { result: McpProbeResult::success(tools), checked_at_unix_ms: 1 };
    McpCheckRepository::save(&mcp, &server, &check).await.expect("check");
    mcp.servers.lock().expect("servers").push(server);
    mcp
}

async fn connect(
    mcp: &MemoryMcp,
    profile: Option<&str>,
    allowed: &[&str],
) -> Result<Vec<String>, PortError> {
    let query = ConnectMcpServersQuery {
        project_id: ProjectId::new("demo").expect("id"),
        profile: profile.map(|slug| AgentProfileSlug::new(slug).expect("slug")),
        allowed: allowed.iter().map(|id| (*id).to_owned()).collect(),
        owner: AgentRunOwner::Card(CardId::new("c1").expect("id")),
    };
    let servers = mcp.connect().handle(query).await?;
    assert!(!format!("{servers:?}").contains("s3cret"));
    for server in &servers {
        assert_eq!(server.allowed_tools, ["get_issue"]);
        assert_eq!(server.refused_tools, ["create_issue"]);
    }
    Ok(servers
        .into_iter()
        .flat_map(|mut server| server.transport.credentials_mut().clone())
        .collect())
}

fn is_refusal(result: Result<Vec<String>, PortError>, expected: &str) -> bool {
    matches!(result, Err(PortError::Refused { code, subject }) if code == expected && subject == "Jira")
}

#[tokio::test]
async fn an_authorized_profile_gets_the_server_with_its_secret_and_only_reading_tools() {
    let mcp = mcp("vault:global/JIRA_TOKEN", "JIRA_TOKEN", Some("implementer")).await;
    let headers = connect(&mcp, Some("implementer"), &[]).await.expect("servers");
    assert_eq!(headers, ["Authorization: Bearer s3cret"]);
}

#[tokio::test]
async fn a_shared_secret_needs_a_profile_that_may_read_it() {
    let mcp = mcp("vault:global/JIRA_TOKEN", "JIRA_TOKEN", Some("implementer")).await;
    assert!(connect(&mcp, Some("reviewer"), &[]).await.expect("servers").is_empty());
    assert!(connect(&mcp, None, &[]).await.expect("servers").is_empty());
    let chosen = connect(&mcp, Some("reviewer"), &["jira"]).await;
    assert!(is_refusal(chosen, "mcp.secret_unavailable"));
}

#[tokio::test]
async fn a_secret_typed_for_the_server_goes_wherever_the_server_goes() {
    let key = "MCP_JIRA__AUTHORIZATION";
    let mcp = mcp(&format!("vault:global/{key}"), key, None).await;
    assert_eq!(connect(&mcp, None, &[]).await.expect("servers").len(), 1);
}

#[tokio::test]
async fn a_server_nobody_checked_with_its_current_address_never_reaches_an_agent() {
    let mcp = mcp("vault:global/JIRA_TOKEN", "JIRA_TOKEN", Some("implementer")).await;
    let moved = McpTransport::Http {
        url: "https://elsewhere.example/mcp".to_owned(),
        headers: vec!["Authorization: Bearer vault:global/JIRA_TOKEN".to_owned()],
    };
    let id = McpServerId::new("jira").expect("id");
    let moved = McpServerConfig::new(id, "Jira", McpServerScope::Global, moved, true);
    *mcp.servers.lock().expect("servers") = vec![moved.expect("server")];
    assert!(connect(&mcp, Some("implementer"), &[]).await.expect("servers").is_empty());
    assert!(is_refusal(connect(&mcp, Some("implementer"), &["jira"]).await, "mcp.not_ready"));
}
