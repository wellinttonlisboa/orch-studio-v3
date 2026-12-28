//! What is done with a folder that becomes a project.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use axum::body::Body;
use bootstrap::Runtime;
use http::Request;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

#[tokio::test]
async fn a_folder_is_prepared_as_the_settings_say() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Runtime::bootstrap_with_config_dir(dir.path().join("cfg")).await;
    let app = support::local_client_router(Arc::new(runtime.expect("runtime")));
    let call = async |method: &str, uri: &str, body: Value| {
        let request = Request::builder().method(method).uri(uri);
        let request = request.header("content-type", "application/json");
        let request = request.body(Body::from(body.to_string())).expect("request");
        let response = app.clone().oneshot(request).await.expect("response");
        let bytes = response.into_body().collect().await.expect("body").to_bytes();
        serde_json::from_slice::<Value>(&bytes).unwrap_or_default()
    };
    let place = "/api/workspaces/defaults";
    let usual = json!({ "prepare_after_clone": true, "create_repository": true });
    assert_eq!(call("GET", place, Value::Null).await, usual);
    for (name, creates) in [("with", true), ("without", false)] {
        let chosen = json!({ "prepare_after_clone": true, "create_repository": creates });
        assert_eq!(call("PUT", place, chosen.clone()).await, chosen);
        let folder = dir.path().join(name);
        std::fs::create_dir_all(&folder).expect("folder");
        let body = json!({ "path": folder.to_string_lossy(), "display_name": null });
        let told = call("POST", "/api/workspaces/init", body).await;
        assert_eq!(told["git_initialized"], creates, "{told}");
        assert_eq!(folder.join(".git").exists(), creates);
        assert!(folder.join(".code/project.toml").exists() && folder.join("AGENTS.md").exists());
    }
}
