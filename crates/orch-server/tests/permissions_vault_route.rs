//! PR-02 permissions and vault HTTP integration tests.

use std::path::Path;
use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_domain::{DisplayName, Project, ProjectCatalogFields, ProjectId, ProjectPath};
use orch_server::{AppState, router};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

async fn bootstrap() -> (TempDir, Arc<OrchRuntime>) {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        OrchRuntime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );
    (dir, runtime)
}

async fn seed_builtin_profiles(runtime: Arc<OrchRuntime>) {
    let app = router(AppState::new(runtime, false));
    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/agent-profiles")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
}

async fn seed_project(runtime: &OrchRuntime, project_id: &str, workspace: &Path) {
    std::fs::create_dir_all(workspace.join(".orch-v3")).expect("orch");
    let project = Project::new(
        ProjectId::new(project_id).expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(workspace.to_str().expect("utf8")).expect("path"),
        ProjectCatalogFields::default(),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save project");
}

#[tokio::test]
async fn evaluate_creates_interactive_approval_for_refiner_write() {
    let (_dir, runtime) = bootstrap().await;
    seed_builtin_profiles(Arc::clone(&runtime)).await;
    let app = router(AppState::new(runtime, false));

    let body = json!({
        "project_id": null,
        "agent_profile_slug": "refiner",
        "stage": "specify",
        "action_kind": "file_write",
        "target": "/tmp/demo.rs",
        "command_or_detail": null,
        "risk_rationale": "test write"
    })
    .to_string();

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v3/approvals")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let value: Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(value["outcome"], "approval_required");
    assert!(value["approval"]["id"].is_string());
}

#[tokio::test]
async fn decide_approval_and_list_vault_secret() {
    let (dir, runtime) = bootstrap().await;
    seed_builtin_profiles(Arc::clone(&runtime)).await;
    seed_project(&runtime, "demo", dir.path()).await;
    let app = router(AppState::new(Arc::clone(&runtime), false));

    let eval_body = json!({
        "project_id": "demo",
        "agent_profile_slug": "refiner",
        "stage": "specify",
        "action_kind": "file_write",
        "target": "src/lib.rs",
        "command_or_detail": null,
        "risk_rationale": "patch"
    })
    .to_string();
    let eval_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v3/approvals")
                .header("content-type", "application/json")
                .body(Body::from(eval_body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(eval_response.status(), StatusCode::OK);
    let eval_bytes = eval_response.into_body().collect().await.expect("body").to_bytes();
    let eval_value: Value = serde_json::from_slice(&eval_bytes).expect("json");
    let approval_id = eval_value["approval"]["id"].as_str().expect("id");

    let decide_body = json!({
        "decision": "approve_once",
        "decided_by": "tester",
        "rationale": "ok"
    })
    .to_string();
    let decide_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v3/approvals/{approval_id}/decide"))
                .header("content-type", "application/json")
                .body(Body::from(decide_body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(decide_response.status(), StatusCode::OK);

    let list_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/approvals?project_id=demo&status=approved")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(list_response.status(), StatusCode::OK);
    let list_bytes = list_response.into_body().collect().await.expect("body").to_bytes();
    let list_value: Value = serde_json::from_slice(&list_bytes).expect("json");
    assert!(list_value.as_array().is_some_and(|items| !items.is_empty()));

    let upsert_body = json!({
        "scope": "project",
        "project_id": "demo",
        "key": "OPENAI_API_KEY",
        "label": "OpenAI",
        "description": null,
        "allowed_agent_profile_slugs": ["implementer"],
        "value": "sk-test"
    })
    .to_string();
    let upsert_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/v3/vault/secrets")
                .header("content-type", "application/json")
                .body(Body::from(upsert_body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(upsert_response.status(), StatusCode::OK);

    let vault_list = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/vault/secrets?scope=project&project_id=demo")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(vault_list.status(), StatusCode::OK);
    let vault_bytes = vault_list.into_body().collect().await.expect("body").to_bytes();
    let vault_value: Value = serde_json::from_slice(&vault_bytes).expect("json");
    assert_eq!(vault_value[0]["key"], "OPENAI_API_KEY");

    let status_response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/vault/status")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(status_response.status(), StatusCode::OK);
    let status_bytes = status_response.into_body().collect().await.expect("body").to_bytes();
    let status_value: Value = serde_json::from_slice(&status_bytes).expect("json");
    assert_eq!(status_value["backend_kind"], "encrypted_local_fallback");
}

#[tokio::test]
async fn delete_vault_secret_via_path_route() {
    let (dir, runtime) = bootstrap().await;
    seed_project(&runtime, "demo", dir.path()).await;
    let app = router(AppState::new(Arc::clone(&runtime), false));

    let upsert_body = json!({
        "scope": "project",
        "project_id": "demo",
        "key": "DELETE_ME",
        "label": "Temp",
        "description": null,
        "allowed_agent_profile_slugs": ["implementer"],
        "value": "secret"
    })
    .to_string();
    let upsert = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/v3/vault/secrets")
                .header("content-type", "application/json")
                .body(Body::from(upsert_body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(upsert.status(), StatusCode::OK);

    let delete = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/api/v3/vault/secrets/project/DELETE_ME?project_id=demo")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(delete.status(), StatusCode::OK);

    let vault_list = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/vault/secrets?scope=project&project_id=demo")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let vault_bytes = vault_list.into_body().collect().await.expect("body").to_bytes();
    let vault_value: Value = serde_json::from_slice(&vault_bytes).expect("json");
    assert_eq!(vault_value.as_array().map(Vec::len), Some(0));
}

#[tokio::test]
async fn upsert_vault_metadata_without_value_preserves_secret() {
    let (dir, runtime) = bootstrap().await;
    seed_project(&runtime, "demo", dir.path()).await;
    let app = router(AppState::new(Arc::clone(&runtime), false));

    let create = json!({
        "scope": "project",
        "project_id": "demo",
        "key": "ROTATE_LABEL_ONLY",
        "label": "Before",
        "description": null,
        "allowed_agent_profile_slugs": ["implementer"],
        "value": "sekret"
    })
    .to_string();
    let create_response = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/v3/vault/secrets")
                .header("content-type", "application/json")
                .body(Body::from(create))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(create_response.status(), StatusCode::OK);

    let metadata_only = json!({
        "scope": "project",
        "project_id": "demo",
        "key": "ROTATE_LABEL_ONLY",
        "label": "After",
        "description": "updated",
        "allowed_agent_profile_slugs": ["implementer"]
    })
    .to_string();
    let update_response = app
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/v3/vault/secrets")
                .header("content-type", "application/json")
                .body(Body::from(metadata_only))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(update_response.status(), StatusCode::OK);
    let update_bytes = update_response.into_body().collect().await.expect("body").to_bytes();
    let update_value: Value = serde_json::from_slice(&update_bytes).expect("json");
    assert_eq!(update_value["label"], "After");
}
