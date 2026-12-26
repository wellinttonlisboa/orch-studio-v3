//! Tests for the life of a server with a credential, from the catalog to its removal.

use std::collections::BTreeMap;

use orch_domain::{McpCatalogEntry, McpCatalogInput, McpCatalogSignIn, McpTransport};

use super::{AddCatalogMcpServerHandler, AddCatalogMcpServerQuery};
use crate::mcp::ports::McpCatalog;
use crate::mcp::test_support::MemoryMcp;
use crate::mcp::use_cases::{
    DeleteMcpServerHandler, DeleteMcpServerQuery, McpScopeInput, McpSecretInput, McpTransportInput,
    UpdateMcpServerHandler, UpdateMcpServerQuery,
};
use crate::shared::ports::PortError;

const PLACE: &str = "vault:global/MCP_HUB__AUTHORIZATION";

struct Catalog([McpCatalogEntry; 1]);

impl McpCatalog for Catalog {
    fn entries(&self) -> &[McpCatalogEntry] {
        &self.0
    }
}

fn catalog() -> Catalog {
    Catalog([McpCatalogEntry {
        id: "hub".into(),
        name: "Hub".into(),
        publisher: "Hub".into(),
        official: true,
        category: "code".into(),
        icon: None,
        transport: McpTransport::Http {
            url: "https://hub.example/mcp".into(),
            headers: vec!["Authorization: Bearer {{token}}".into()],
        },
        inputs: vec![McpCatalogInput { id: "token".into(), secret: true, required: true }],
        sign_in: McpCatalogSignIn::None,
    }])
}

fn global() -> McpScopeInput {
    McpScopeInput { project_id: None }
}

async fn add(mcp: &MemoryMcp, token: &str) -> Result<(), PortError> {
    AddCatalogMcpServerHandler::new(&catalog(), mcp.locator(), mcp.vault())
        .handle(AddCatalogMcpServerQuery {
            scope: global(),
            entry_id: "hub".into(),
            values: BTreeMap::from([("token".to_owned(), token.to_owned())]),
        })
        .await
        .map(drop)
}

async fn update(
    mcp: &MemoryMcp,
    headers: Vec<String>,
    secrets: Vec<McpSecretInput>,
) -> Result<(), PortError> {
    UpdateMcpServerHandler::new(mcp.locator(), mcp.vault(), mcp)
        .handle(UpdateMcpServerQuery {
            scope: global(),
            server_id: "hub".into(),
            display_name: "Hub".into(),
            transport: McpTransportInput {
                kind: "http".into(),
                command: None,
                args: vec![],
                env: vec![],
                url: Some("https://hub.example/mcp".into()),
                headers,
            },
            secrets,
            enabled: true,
        })
        .await
        .map(drop)
}

fn refusal(result: Result<(), PortError>) -> Option<&'static str> {
    match result {
        Err(PortError::Refused { code, .. }) => Some(code),
        _ => None,
    }
}

#[tokio::test]
async fn the_typed_key_goes_to_the_vault_and_the_file_only_points_at_it() {
    let mcp = MemoryMcp::default();
    assert_eq!(refusal(add(&mcp, " ").await), Some("mcp.value_required"));
    add(&mcp, " s3cret ").await.expect("add");
    assert_eq!(mcp.secret(PLACE).as_deref(), Some("s3cret"));
    let stored = format!("{:?}", mcp.servers.lock().expect("servers"));
    assert!(stored.contains(&format!("Bearer {PLACE}")) && !stored.contains("s3cret"), "{stored}");
    assert_eq!(refusal(add(&mcp, "other").await), Some("mcp.id_taken"));
}

#[tokio::test]
async fn editing_keeps_what_is_still_read_and_drops_the_rest() {
    let mcp = MemoryMcp::default();
    add(&mcp, "s3cret").await.expect("add");
    let own = vec![format!("Authorization: Bearer {PLACE}")];
    update(&mcp, own, vec![]).await.expect("same key");
    assert!(mcp.secret(PLACE).is_some());
    let open = update(&mcp, vec!["Authorization: Bearer abc".into()], vec![]).await;
    assert_eq!(refusal(open), Some("mcp.plain_secret"));
    let typed = McpSecretInput { entry: "X-Key".into(), value: "k2".into() };
    update(&mcp, vec![], vec![typed]).await.expect("other key");
    assert!(mcp.secret(PLACE).is_none());
    assert_eq!(mcp.secret("vault:global/MCP_HUB__X_KEY").as_deref(), Some("k2"));
}

#[tokio::test]
async fn removing_the_server_removes_its_key() {
    let mcp = MemoryMcp::default();
    add(&mcp, "s3cret").await.expect("add");
    DeleteMcpServerHandler::new(mcp.locator(), mcp.vault(), &mcp)
        .handle(DeleteMcpServerQuery { scope: global(), server_id: "hub".into() })
        .await
        .expect("delete");
    assert!(mcp.servers.lock().expect("servers").is_empty());
    assert!(mcp.secret(PLACE).is_none());
}
