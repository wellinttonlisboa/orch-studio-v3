//! Name, icon, and archive of a project.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use axum::body::Body;
use bootstrap::Runtime;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

async fn call(app: &axum::Router, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

#[tokio::test]
async fn a_project_gets_a_face_and_can_be_put_away() {
    let dir = TempDir::new().expect("dir");
    let folder = dir.path().join("portal");
    std::fs::create_dir(&folder).expect("folder");
    let runtime = Runtime::bootstrap_with_config_dir(dir.path().join("config")).await;
    let app = support::local_client_router(Arc::new(runtime.expect("runtime")));
    let own = json!({ "path": folder });
    let (_, project) = call(&app, "POST", "/api/projects", own.clone()).await;
    assert_eq!((&project["id"], &project["icon"]), (&json!("portal"), &Value::Null));

    let icon = json!({ "type": "emoji", "text": "🧾", "color": "amber" });
    let body = json!({ "display_name": " Customer portal ", "icon": icon });
    let (_, project) = call(&app, "PUT", "/api/projects/portal/identity", body).await;
    assert_eq!((&project["display_name"], &project["icon"]), (&json!("Customer portal"), &icon));
    let image = json!({ "type": "image", "data": "data:image/png;base64,iVBORw0KGgo=" });
    let body = json!({ "display_name": "Customer portal", "icon": image });
    call(&app, "PUT", "/api/projects/portal/identity", body).await;
    let (_, all) = call(&app, "GET", "/api/projects", Value::Null).await;
    assert_eq!(all[0]["icon"], image);
    let page = json!({ "type": "image", "data": "data:text/html;base64,PGI+" });
    let body = json!({ "display_name": "Customer portal", "icon": page });
    let (_, refused) = call(&app, "PUT", "/api/projects/portal/identity", body).await;
    assert_eq!(refused["code"], "project.invalid_icon");

    std::fs::write(folder.join("tsconfig.json"), "{}").expect("write");
    let cards = "/api/projects/portal/cards";
    for title in ["One", "Two"] {
        call(&app, "POST", cards, json!({ "title": title })).await;
    }
    let (_, hub) = call(&app, "GET", "/api/hub", Value::Null).await;
    assert_eq!(hub[0]["stacks"], json!(["TypeScript"]));
    assert_eq!(hub[0]["cards_by_stage"], json!([{ "stage": "specify", "count": 2 }]));

    let away = json!({ "archived": true });
    let (_, project) = call(&app, "PUT", "/api/projects/portal/archived", away).await;
    assert!(project["archived_at_unix_ms"].is_number());
    let (_, hub) = call(&app, "GET", "/api/hub", Value::Null).await;
    assert_eq!(hub, json!([]));
    // Adding the folder again brings back what there was.
    let (status, project) = call(&app, "POST", "/api/projects", own.clone()).await;
    assert_eq!((status, &project["icon"]), (StatusCode::OK, &image));
    assert_eq!(project["archived_at_unix_ms"], Value::Null);
    let (_, refused) = call(&app, "POST", "/api/projects", own).await;
    assert_eq!(refused["code"], "project.id_taken");
}
