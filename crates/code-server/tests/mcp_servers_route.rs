//! MCP servers over HTTP: from the catalog to the tools an agent may call.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use application::mcp::ports::{McpRegistry, McpRegistryPage};
use application::shared::ports::PortError;
use axum::body::Body;
use bootstrap::{Runtime, TestDoubles};
use domain::{
    DisplayName, McpPublisher, McpRegistryOption, McpRegistryServer, McpRegistrySource,
    McpTransport, Project, ProjectCatalogFields, ProjectId, ProjectPath,
};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

const SERVERS: &str = "/api/projects/demo/mcp/servers";

struct Api {
    dir: TempDir,
    runtime: Arc<Runtime>,
}

impl Api {
    async fn start() -> Self {
        Self::start_with(TestDoubles::default()).await
    }

    async fn start_with(doubles: TestDoubles) -> Self {
        let dir = TempDir::new().expect("tempdir");
        let config = dir.path().join("config");
        let runtime = Runtime::bootstrap_with_test_doubles(config, doubles).await;
        let runtime = Arc::new(runtime.expect("bootstrap"));
        let root = dir.path().join("demo");
        std::fs::create_dir_all(&root).expect("project");
        let project = Project::new(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(root.to_str().expect("utf8")).expect("path"),
            ProjectCatalogFields::default(),
        )
        .expect("project");
        runtime.projects().save(&project).await.expect("save project");
        Self { dir, runtime }
    }

    async fn call(&self, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("request");
        let app = support::local_client_router(Arc::clone(&self.runtime));
        let response = app.oneshot(request).await.expect("response");
        let status = response.status();
        let bytes = response.into_body().collect().await.expect("body").to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or_default())
    }

    async fn only_server(&self) -> Value {
        let (status, body) = self.call("GET", SERVERS, Value::Null).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body.as_array().map(Vec::len), Some(1), "{body}");
        body[0].clone()
    }
}

#[tokio::test]
async fn a_recommended_server_is_added_with_its_key_in_the_vault() {
    let api = Api::start().await;
    let (_, catalog) = api.call("GET", "/api/mcp/catalog", Value::Null).await;
    let github =
        catalog.as_array().and_then(|all| all.iter().find(|entry| entry["id"] == "github"));
    assert_eq!(github.expect("github")["inputs"][0]["id"], "token");

    let add = format!("{SERVERS}/from-catalog");
    let empty = api.call("POST", &add, json!({ "entry_id": "github", "values": {} })).await;
    assert_eq!((empty.0, &empty.1["code"]), (StatusCode::CONFLICT, &json!("mcp.value_required")));
    let body = json!({ "entry_id": "github", "values": { "token": "s3cret" } });
    assert_eq!(api.call("POST", &add, body).await.0, StatusCode::OK);

    let server = api.only_server().await;
    assert_eq!(server["status"], "unchecked");
    assert_eq!(server["keys"], json!([{ "entry": "Authorization", "kept": true }]));
    let file = api.dir.path().join("demo/.code/mcp/servers.json");
    let file = std::fs::read_to_string(file).expect("file");
    assert!(file.contains("vault:project:demo/MCP_GITHUB__AUTHORIZATION"), "{file}");
    assert!(!file.contains("s3cret") && !server.to_string().contains("s3cret"));

    assert_eq!(
        api.call("DELETE", &format!("{SERVERS}/github"), Value::Null).await.0,
        StatusCode::OK
    );
    assert_eq!(api.call("GET", SERVERS, Value::Null).await.1, json!([]));
}

#[cfg(unix)]
#[tokio::test]
async fn a_checked_program_offers_its_reading_tools_until_a_person_changes_them() {
    let api = Api::start().await;
    let script = r#"read a; echo '{"jsonrpc":"2.0","id":1,"result":{}}'; read b; read c
        [ "$KEY" = s3cret ] && echo '{"jsonrpc":"2.0","id":2,"result":{"tools":[{"name":"get_doc"},{"name":"create_doc"}]}}'"#;
    let input = |env: Value| {
        json!({
            "id": "docs",
            "display_name": "Docs",
            "enabled": true,
            "transport": {
                "kind": "stdio", "command": "sh", "args": ["-c", script], "env": env,
                "url": null, "headers": [],
            },
            "secrets": [{ "entry": "KEY", "value": "s3cret" }],
        })
    };
    let open = api.call("POST", SERVERS, input(json!(["API_TOKEN=abc"]))).await;
    assert_eq!(open.1, json!({ "code": "mcp.plain_secret", "subject": "API_TOKEN" }));
    assert_eq!(api.call("POST", SERVERS, input(json!([]))).await.0, StatusCode::OK);

    let run = || async {
        let query = application::mcp::use_cases::ConnectMcpServersQuery {
            project_id: ProjectId::new("demo").expect("id"),
            profile: None,
            allowed: vec!["docs".to_owned()],
            owner: domain::AgentRunOwner::Card(domain::CardId::new("c1").expect("id")),
        };
        api.runtime.connect_mcp_servers().handle(query).await
    };
    assert!(run().await.is_err(), "nobody checked it yet");

    let (status, check) = api.call("POST", &format!("{SERVERS}/docs/check"), Value::Null).await;
    assert_eq!((status, &check["failure"]), (StatusCode::OK, &Value::Null), "{check}");
    assert_eq!(api.only_server().await["status"], "ready");
    assert_eq!(run().await.expect("servers")[0].allowed_tools, ["get_doc"]);

    let tools = format!("{SERVERS}/docs/tools");
    let write = json!({ "tool": "create_doc", "allowed": true });
    let read = json!({ "tool": "get_doc", "allowed": false });
    assert_eq!(api.call("POST", &tools, write).await.0, StatusCode::OK);
    assert_eq!(api.call("POST", &tools, read).await.0, StatusCode::OK);
    assert_eq!(run().await.expect("servers")[0].allowed_tools, ["create_doc"]);

    let off = json!({ "enabled": false });
    assert_eq!(api.call("POST", &format!("{SERVERS}/docs/enabled"), off).await.0, StatusCode::OK);
    assert_eq!(api.only_server().await["status"], "off");
    assert!(run().await.expect("servers").is_empty());
}

#[tokio::test]
async fn unknown_servers_and_projects_are_not_found_in_both_scopes() {
    let api = Api::start().await;
    for uri in ["/api/mcp/servers/none-such/check", "/api/projects/demo/mcp/servers/none/check"] {
        assert_eq!(api.call("POST", uri, Value::Null).await.0, StatusCode::NOT_FOUND, "{uri}");
    }
    let nowhere = "/api/projects/nowhere/mcp/servers";
    assert_eq!(api.call("GET", nowhere, Value::Null).await.0, StatusCode::NOT_FOUND);
}

struct FakeRegistry;

#[async_trait::async_trait]
impl McpRegistry for FakeRegistry {
    async fn search(&self, text: &str, from: Option<&str>) -> Result<McpRegistryPage, PortError> {
        let server = |name: &str, command: &str, package: &str| McpRegistryServer {
            name: name.to_owned(),
            title: name.to_owned(),
            description: format!("{text} {from:?}"),
            version: "1.0".to_owned(),
            publisher: McpPublisher::of(name),
            repository: None,
            published_at: None,
            options: vec![McpRegistryOption {
                source: McpRegistrySource::Npm,
                transport: McpTransport::Stdio {
                    command: command.to_owned(),
                    args: vec!["-y".to_owned(), package.to_owned()],
                    env: Vec::new(),
                },
                inputs: Vec::new(),
            }],
        };
        Ok(McpRegistryPage {
            servers: vec![
                server("com.who/any", "a-program-nobody-has", "any@1.0"),
                server("io.github.microsoft/playwright-mcp", "npx", "@playwright/mcp@1.0"),
            ],
            next: Some("more".to_owned()),
        })
    }
}

#[tokio::test]
async fn a_search_in_the_registry_tells_what_this_computer_knows() {
    let doubles =
        TestDoubles { mcp_registry: Some(Arc::new(FakeRegistry)), ..TestDoubles::default() };
    let api = Api::start_with(doubles).await;
    let search = |query: &'static str| {
        let uri = format!("/api/mcp/registry?{query}");
        let api = &api;
        async move { api.call("GET", &uri, Value::Null).await }
    };
    let (status, page) = search("text=%20play%20&from=here").await;
    assert_eq!((status, &page["next"]), (StatusCode::OK, &json!("more")), "{page}");
    let (first, second) = (&page["servers"][0], &page["servers"][1]);
    // The recommended one comes first.
    assert_eq!(
        (&first["recommended"], &first["publisher"]),
        (&json!("playwright"), &json!("microsoft"))
    );
    assert_eq!(first["description"], "play Some(\"here\")");
    assert_eq!(
        (&second["publisher_kind"], &second["publisher"]),
        (&json!("domain"), &json!("who.com"))
    );
    assert_eq!(second["options"][0]["program_missing"], true);

    let (status, error) = search("text=p").await;
    assert_eq!((status, &error["code"]), (StatusCode::BAD_REQUEST, &json!("mcp.registry_text")));
}
