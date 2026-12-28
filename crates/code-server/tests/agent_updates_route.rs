//! Newer versions of the agent CLIs.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use axum::body::Body;
use bootstrap::Runtime;
use domain::{AgentUpdate, AgentUpdateFailure};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::Value;
use tempfile::TempDir;
use tower::ServiceExt;

#[tokio::test]
async fn an_update_is_only_for_a_cli_that_is_here_and_one_that_failed_is_put_away() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await;
    let runtime = Arc::new(runtime.expect("runtime"));
    let app = support::local_client_router(Arc::clone(&runtime));
    let call = async |method: &str, uri: &str| {
        let request = Request::builder().method(method).uri(uri).body(Body::empty());
        let response = app.clone().oneshot(request.expect("request")).await.expect("response");
        let status = response.status();
        let bytes = response.into_body().collect().await.expect("body").to_bytes();
        (status, serde_json::from_slice::<Value>(&bytes).unwrap_or_default())
    };

    let (status, told) = call("POST", "/api/agents/updates/no-such-cli").await;
    assert_eq!((status, &told["code"]), (StatusCode::NOT_FOUND, &"agent.not_installed".into()));

    let mut failed = AgentUpdate::asked();
    failed.fail(AgentUpdateFailure::TimedOut);
    runtime.agent_updates().desk.put("no-such-cli", failed);
    let (status, told) = call("DELETE", "/api/agents/updates/no-such-cli").await;
    assert_eq!(status, StatusCode::OK);
    assert!(told["agents"].is_array());
    assert!(runtime.agent_updates().desk.all().is_empty());
}
