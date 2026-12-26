//! Durable session routes integration tests.

use std::sync::Arc;

use axum::body::Body;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use orch_bootstrap::OrchRuntime;
use orch_domain::{DisplayName, Project, ProjectId, ProjectPath};
use orch_server::{AppState, router};
use serde_json::Value;
use tempfile::TempDir;
use tower::ServiceExt;

async fn seed_project(runtime: &OrchRuntime, project_id: &str, workspace: &std::path::Path) {
    let project = Project::with_default_catalog(
        ProjectId::new(project_id).expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(workspace.to_string_lossy().into_owned()).expect("path"),
    )
    .expect("project");
    runtime.projects().save(&project).await.expect("save project");
}

async fn json_body(response: axum::response::Response) -> Value {
    let bytes = response.into_body().collect().await.expect("collect").to_bytes();
    if bytes.is_empty() { Value::Null } else { serde_json::from_slice(&bytes).expect("json") }
}

#[tokio::test]
async fn checkpoint_side_chat_and_health() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(workspace.join(".orch-v3/sessions")).expect("sessions");

    let runtime =
        Arc::new(OrchRuntime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    runtime
        .agent_sessions()
        .save(
            &orch_domain::AgentSession::create(orch_domain::AgentSessionCreateParams {
                id: orch_domain::AgentSessionId::new("sess-1").expect("id"),
                project_id: ProjectId::new("demo").expect("pid"),
                title: "Test".into(),
                provider_slug: "cursor-cli".into(),
                created_at_unix_ms: 1,
            })
            .expect("session"),
        )
        .await
        .expect("save");

    let app = router(AppState::new(Arc::clone(&runtime), false));

    let checkpoint = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v3/sessions/sess-1/checkpoints")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"label":"save"}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(checkpoint.status(), StatusCode::OK);

    let side = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v3/sessions/sess-1/side-chats/messages")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"content":"quick question"}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(side.status(), StatusCode::OK);
    let messages: Vec<Value> =
        serde_json::from_slice(&side.into_body().collect().await.expect("collect").to_bytes())
            .expect("json");
    assert!(messages.len() >= 2);

    let health = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/sessions/sess-1/health")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(health.status(), StatusCode::OK);
}

#[tokio::test]
async fn preview_rewind_rewind_and_behavior() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("cfg");
    let workspace = dir.path().join("ws");
    std::fs::create_dir_all(workspace.join(".orch-v3/sessions")).expect("sessions");

    let runtime =
        Arc::new(OrchRuntime::bootstrap_with_config_dir(config).await.expect("bootstrap"));
    seed_project(runtime.as_ref(), "demo", &workspace).await;

    let mut session = orch_domain::AgentSession::create(orch_domain::AgentSessionCreateParams {
        id: orch_domain::AgentSessionId::new("sess-rewind").expect("id"),
        project_id: ProjectId::new("demo").expect("pid"),
        title: "Rewind".into(),
        provider_slug: "cursor-cli".into(),
        created_at_unix_ms: 1,
    })
    .expect("session");
    session.messages_mut().push(
        orch_domain::AgentSessionMessage::new(
            orch_domain::AgentSessionMessageRole::User,
            "hello",
            2,
        )
        .expect("user"),
    );
    session.messages_mut().push(
        orch_domain::AgentSessionMessage::new(
            orch_domain::AgentSessionMessageRole::Assistant,
            "world",
            3,
        )
        .expect("assistant"),
    );
    runtime.agent_sessions().save(&session).await.expect("save session");

    let app = router(AppState::new(Arc::clone(&runtime), false));

    let checkpoint_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v3/sessions/sess-rewind/checkpoints")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"label":"before"}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(checkpoint_resp.status(), StatusCode::OK);
    let checkpoint_json = json_body(checkpoint_resp).await;
    let checkpoint_id = checkpoint_json["id"].as_str().expect("checkpoint id");

    let later_checkpoint = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v3/sessions/sess-rewind/checkpoints")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"label":"after"}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(later_checkpoint.status(), StatusCode::OK);

    let preview = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!(
                    "/api/v3/sessions/sess-rewind/checkpoints/{checkpoint_id}/preview-rewind"
                ))
                .header("content-type", "application/json")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(preview.status(), StatusCode::OK);
    let preview_json = json_body(preview).await;
    assert!(preview_json["messages_to_remove"].as_array().is_some());

    let rewind = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v3/sessions/sess-rewind/checkpoints/{checkpoint_id}/rewind"))
                .header("content-type", "application/json")
                .body(Body::from(r#"{"mode":"conversation_only"}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(rewind.status(), StatusCode::OK);

    let get_behavior = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/sessions/sess-rewind/behavior")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(get_behavior.status(), StatusCode::OK);

    let put_behavior = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/v3/sessions/sess-rewind/behavior")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"quiet_after_secs":30,"stop_grace_secs":10,"input_mode":"queue"}"#,
                ))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(put_behavior.status(), StatusCode::OK);
    let behavior_json = json_body(put_behavior).await;
    assert_eq!(behavior_json["quiet_after_secs"], 30);

    let missing_session = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/v3/sessions/missing-session/behavior")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(missing_session.status(), StatusCode::BAD_REQUEST);
}
