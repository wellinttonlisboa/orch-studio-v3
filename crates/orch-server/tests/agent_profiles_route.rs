//! Agent profiles HTTP integration tests.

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

fn custom_profile_body(slug: &str, name: &str) -> String {
    json!({
        "slug": slug,
        "name": name,
        "role": "Custom automation",
        "provider_id": "claude_code",
        "model_id": "claude-sonnet-4-5",
        "reasoning_effort": "medium",
        "permission_ceiling": "read_only",
        "stage_bindings": ["review"],
        "skill_ids": [],
        "allowed_mcp_servers": [],
        "system_instructions": null,
    })
    .to_string()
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
    std::fs::create_dir_all(workspace).expect("workspace");
    std::fs::create_dir_all(workspace.join(".orch-v3")).expect("orch");
    let path_str = workspace.to_str().expect("utf8 path");
    let project = Project::new(
        ProjectId::new(project_id).expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(path_str).expect("path"),
        ProjectCatalogFields::default(),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save project");
}

#[tokio::test]
async fn list_agent_profiles_seeds_six_builtins() {
    let (_dir, runtime) = bootstrap().await;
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
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let items: Vec<Value> = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(items.len(), 6);
    assert!(items.iter().all(|row| row.get("is_builtin").and_then(Value::as_bool) == Some(true)));
}

#[tokio::test]
async fn custom_profile_crud_round_trip() {
    let (_dir, runtime) = bootstrap().await;
    seed_builtin_profiles(Arc::clone(&runtime)).await;
    let app = router(AppState::new(runtime, false));

    let create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v3/agent-profiles")
                .header("content-type", "application/json")
                .body(Body::from(custom_profile_body("custom-qa", "Custom QA")))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(create.status(), StatusCode::OK);

    let list = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/agent-profiles")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let bytes = list.into_body().collect().await.expect("body").to_bytes();
    let items: Vec<Value> = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(items.len(), 7);
    assert!(items.iter().any(|row| row["slug"] == "custom-qa"));

    let delete = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/api/v3/agent-profiles/custom-qa")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(delete.status(), StatusCode::OK);

    let list_after = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/agent-profiles")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let bytes = list_after.into_body().collect().await.expect("body").to_bytes();
    let items: Vec<Value> = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(items.len(), 6);
}

#[tokio::test]
async fn update_builtin_profile_preserves_flag() {
    let (_dir, runtime) = bootstrap().await;
    seed_builtin_profiles(Arc::clone(&runtime)).await;
    let app = router(AppState::new(runtime, false));
    let body = custom_profile_body("refiner", "Refiner Updated");
    let response = app
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/v3/agent-profiles/refiner")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let updated: Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(updated["name"], "Refiner Updated");
    assert_eq!(updated.get("is_builtin").and_then(Value::as_bool), Some(true));
}

#[tokio::test]
async fn project_override_save_clear_and_list() {
    let (dir, runtime) = bootstrap().await;
    let workspace = dir.path().join("workspace");
    seed_project(runtime.as_ref(), "demo", &workspace).await;
    seed_builtin_profiles(Arc::clone(&runtime)).await;

    let app = router(AppState::new(runtime, false));

    let override_body = json!({
        "provider_id": null,
        "model_id": "project-override-model",
        "reasoning_effort": "low",
        "permission_ceiling": null,
        "stage_bindings": null,
        "skill_ids": null,
        "allowed_mcp_servers": null,
        "system_instructions": null,
    })
    .to_string();

    let save = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/v3/projects/demo/agent-profiles/refiner/override")
                .header("content-type", "application/json")
                .body(Body::from(override_body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(save.status(), StatusCode::OK);
    let bytes = save.into_body().collect().await.expect("body").to_bytes();
    let saved: Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(saved["source"], "project_override");
    assert_eq!(saved["profile"]["model_id"], "project-override-model");

    let agents_dir = workspace.join(".orch-v3/agents");
    assert!(agents_dir.join("refiner.toml").is_file());

    let list = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/projects/demo/agent-profiles")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(list.status(), StatusCode::OK);
    let bytes = list.into_body().collect().await.expect("body").to_bytes();
    let rows: Vec<Value> = serde_json::from_slice(&bytes).expect("json");
    let refiner = rows.iter().find(|row| row["profile"]["slug"] == "refiner").expect("refiner row");
    assert_eq!(refiner["source"], "project_override");

    let clear = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/api/v3/projects/demo/agent-profiles/refiner/override")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(clear.status(), StatusCode::OK);
    let bytes = clear.into_body().collect().await.expect("body").to_bytes();
    let cleared: Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(cleared["source"], "inherited");
    assert!(!agents_dir.join("refiner.toml").exists());
}

#[tokio::test]
async fn list_project_agent_profiles_without_orch_v3_directory() {
    let (dir, runtime) = bootstrap().await;
    let workspace = dir.path().join("fresh-workspace");
    std::fs::create_dir_all(&workspace).expect("workspace");
    assert!(!workspace.join(".orch-v3").exists());
    let path_str = workspace.to_str().expect("utf8 path");
    let project = Project::new(
        ProjectId::new("fresh").expect("id"),
        DisplayName::new("Fresh").expect("name"),
        ProjectPath::new(path_str).expect("path"),
        ProjectCatalogFields::default(),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save project");
    seed_builtin_profiles(Arc::clone(&runtime)).await;

    let app = router(AppState::new(runtime, false));

    let list = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/projects/fresh/agent-profiles")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(list.status(), StatusCode::OK);
    let bytes = list.into_body().collect().await.expect("body").to_bytes();
    let rows: Vec<Value> = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(rows.len(), 6);
    assert!(rows.iter().all(|row| row["source"] == "inherited"));

    let override_body = json!({
        "provider_id": null,
        "model_id": "fresh-override-model",
        "reasoning_effort": null,
        "permission_ceiling": null,
        "stage_bindings": null,
        "skill_ids": null,
        "allowed_mcp_servers": null,
        "system_instructions": null,
    })
    .to_string();

    let save = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/v3/projects/fresh/agent-profiles/refiner/override")
                .header("content-type", "application/json")
                .body(Body::from(override_body))
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(save.status(), StatusCode::OK);
    assert!(workspace.join(".orch-v3/agents/refiner.toml").is_file());

    let clear = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/api/v3/projects/fresh/agent-profiles/refiner/override")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(clear.status(), StatusCode::OK);
    assert!(!workspace.join(".orch-v3/agents/refiner.toml").exists());
}

#[tokio::test]
async fn list_provider_models_includes_generic_fallback() {
    let (_dir, runtime) = bootstrap().await;
    let app = router(AppState::new(runtime, false));
    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/providers/models")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let catalogs: Vec<Value> = serde_json::from_slice(&bytes).expect("json");
    assert!(catalogs.iter().any(|row| row["provider_id"] == "generic"));
}
