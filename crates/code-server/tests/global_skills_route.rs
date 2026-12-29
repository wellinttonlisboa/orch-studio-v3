//! Global skills HTTP integration tests.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use axum::body::Body;
use bootstrap::Runtime;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::json;
use tempfile::TempDir;
use tower::ServiceExt;

#[tokio::test]
async fn list_global_skills_returns_empty_array() {
    let dir = TempDir::new().expect("tempdir");
    let runtime = Arc::new(
        Runtime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap"),
    );

    let app = support::local_client_router(runtime);
    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/global/skills")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(body, json!({ "skills": [], "unreadable": [] }));
}

#[tokio::test]
async fn a_project_gets_its_own_copy_of_a_skill_of_the_computer() {
    let dir = TempDir::new().expect("tempdir");
    let config = dir.path().join("config");
    let (theirs, project) = (config.join("skills/notes"), dir.path().join("ws"));
    std::fs::create_dir_all(theirs.join("references")).expect("dir");
    std::fs::create_dir_all(&project).expect("dir");
    std::fs::write(theirs.join("SKILL.md"), "Read references/a.md").expect("file");
    std::fs::write(theirs.join("references/a.md"), "More").expect("file");
    let runtime = Runtime::bootstrap_with_config_dir(config).await.expect("bootstrap");
    let app = support::local_client_router(Arc::new(runtime));
    let skill = json!({ "slug": "notes", "name": "Notes", "description": "", "tags": [],
        "body_markdown": "Mine" });
    for (method, uri, body) in [
        ("POST", "/api/projects", json!({ "path": project, "display_name": "P", "id": "p" })),
        ("PUT", "/api/projects/p/skills", skill),
    ] {
        let request = Request::builder().method(method).uri(uri);
        let request = request.header("content-type", "application/json");
        let request = request.body(Body::from(body.to_string())).expect("request");
        let response = app.clone().oneshot(request).await.expect("response");
        assert_eq!(response.status(), StatusCode::OK, "{uri}");
    }
    let copy = project.join(".code/skills/notes");
    assert_eq!(std::fs::read(copy.join("references/a.md")).expect("copy"), b"More");
    assert_eq!(std::fs::read(theirs.join("SKILL.md")).expect("kept"), b"Read references/a.md");
}
