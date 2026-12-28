//! API access integration tests: who gets in, who does not, and what a refusal says.

#![allow(unused_crate_dependencies)]

mod support;

use std::sync::Arc;

use axum::body::Body;
use axum::response::Response;
use bootstrap::Runtime;
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use support::{HOST, SESSION_TOKEN, TRUSTED_ORIGIN, guarded_router, local_client_router};
use tempfile::TempDir;
use tower::ServiceExt;

async fn runtime() -> (TempDir, Arc<Runtime>) {
    let dir = TempDir::new().expect("tempdir");
    let runtime =
        Runtime::bootstrap_with_config_dir(dir.path().to_path_buf()).await.expect("bootstrap");
    (dir, Arc::new(runtime))
}

async fn json(response: Response) -> serde_json::Value {
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    serde_json::from_slice(&bytes).expect("json")
}

async fn send(
    runtime: &Arc<Runtime>,
    method: &str,
    uri: &str,
    headers: &[(&str, &str)],
    body: &str,
) -> Response {
    let mut request = Request::builder().method(method).uri(uri);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    guarded_router(Arc::clone(runtime))
        .oneshot(request.body(Body::from(body.to_owned())).expect("request"))
        .await
        .expect("response")
}

async fn assert_refused(response: Response, status: StatusCode, code: &str) {
    assert_eq!(response.status(), status);
    assert_eq!(json(response).await, serde_json::json!({ "code": code }));
}

fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}

async fn pair_device(runtime: &Arc<Runtime>) -> (String, String) {
    let start = local_client_router(Arc::clone(runtime))
        .oneshot(Request::post("/api/devices/pair/start").body(Body::empty()).expect("request"))
        .await
        .expect("start");
    assert_eq!(start.status(), StatusCode::OK);
    let code = json(start).await["code"].as_str().expect("code").to_owned();
    let body = serde_json::json!({ "code": code, "name": "Test", "platform": "ci" }).to_string();
    let complete = send(
        runtime,
        "POST",
        "/api/devices/pair/complete",
        &[("host", HOST), ("content-type", "application/json")],
        &body,
    )
    .await;
    assert_eq!(complete.status(), StatusCode::OK);
    let result = json(complete).await;
    let device_id = result["device"]["id"]
        .as_str()
        .or_else(|| result["device"]["device_id"].as_str())
        .expect("device id")
        .to_owned();
    (device_id, result["bearer_token"].as_str().expect("token").to_owned())
}

#[tokio::test]
async fn loopback_requires_the_session_token() {
    let (_dir, runtime) = runtime().await;
    let missing = send(&runtime, "GET", "/api/devices", &[("host", HOST)], "").await;
    assert_refused(missing, StatusCode::UNAUTHORIZED, "api_access.missing_credential").await;

    let wrong = bearer(&"x".repeat(40));
    let headers = [("host", HOST), ("authorization", wrong.as_str())];
    let wrong = send(&runtime, "GET", "/api/devices", &headers, "").await;
    assert_refused(wrong, StatusCode::UNAUTHORIZED, "api_access.invalid_credential").await;

    let right = bearer(SESSION_TOKEN);
    let headers = [("host", HOST), ("authorization", right.as_str())];
    let right = send(&runtime, "GET", "/api/devices", &headers, "").await;
    assert_eq!(right.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_web_page_cannot_start_a_terminal() {
    let (_dir, runtime) = runtime().await;
    let token = bearer(SESSION_TOKEN);
    for authorization in [None, Some(token.as_str())] {
        let mut headers = vec![
            ("host", HOST),
            ("origin", "https://evil.example"),
            ("content-type", "application/json"),
        ];
        headers.extend(authorization.map(|value| ("authorization", value)));
        let response = send(&runtime, "POST", "/api/terminals", &headers, "{}").await;
        assert!(response.headers().get("access-control-allow-origin").is_none());
        assert_refused(response, StatusCode::FORBIDDEN, "api_access.untrusted_origin").await;
    }
}

#[tokio::test]
async fn a_rebound_host_name_is_refused_on_every_route() {
    let (_dir, runtime) = runtime().await;
    let token = bearer(SESSION_TOKEN);
    let headers = [("host", "evil.example:9470"), ("authorization", token.as_str())];
    for uri in ["/api/health", "/api/devices"] {
        let response = send(&runtime, "GET", uri, &headers, "").await;
        assert_refused(response, StatusCode::FORBIDDEN, "api_access.untrusted_host").await;
    }
}

#[tokio::test]
async fn a_page_request_without_origin_is_refused() {
    let (_dir, runtime) = runtime().await;
    let headers = [("host", HOST), ("sec-fetch-site", "cross-site")];
    let response = send(&runtime, "GET", "/api/health", &headers, "").await;
    assert_refused(response, StatusCode::FORBIDDEN, "api_access.untrusted_origin").await;
}

#[tokio::test]
async fn preflight_is_answered_for_the_trusted_origin_only() {
    let (_dir, runtime) = runtime().await;
    for (origin, allowed) in
        [(TRUSTED_ORIGIN, Some(TRUSTED_ORIGIN)), ("https://evil.example", None)]
    {
        let headers = [
            ("host", HOST),
            ("origin", origin),
            ("access-control-request-method", "POST"),
            ("access-control-request-headers", "content-type"),
        ];
        let response = send(&runtime, "OPTIONS", "/api/terminals", &headers, "").await;
        let header = response
            .headers()
            .get("access-control-allow-origin")
            .map(|value| value.to_str().expect("header"));
        assert_eq!(header, allowed);
    }
}

#[tokio::test]
async fn the_trusted_page_can_read_a_refusal() {
    let (_dir, runtime) = runtime().await;
    let headers = [("host", HOST), ("origin", TRUSTED_ORIGIN)];
    let response = send(&runtime, "GET", "/api/devices", &headers, "").await;
    assert_eq!(
        response.headers().get("access-control-allow-origin").expect("cors"),
        TRUSTED_ORIGIN
    );
    assert_refused(response, StatusCode::UNAUTHORIZED, "api_access.missing_credential").await;
}

#[tokio::test]
async fn health_needs_no_token() {
    let (_dir, runtime) = runtime().await;
    let response = send(&runtime, "GET", "/api/health", &[("host", HOST)], "").await;
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_paired_device_gets_in_until_it_is_revoked() {
    let (_dir, runtime) = runtime().await;
    let (device_id, token) = pair_device(&runtime).await;
    let token = bearer(&token);
    let headers = [("host", HOST), ("authorization", token.as_str())];
    let paired = send(&runtime, "GET", "/api/devices", &headers, "").await;
    assert_eq!(paired.status(), StatusCode::OK);

    let uri = format!("/api/devices/{device_id}");
    let revoke = send(&runtime, "DELETE", &uri, &headers, "").await;
    assert_eq!(revoke.status(), StatusCode::OK);
    let revoked = send(&runtime, "GET", "/api/devices", &headers, "").await;
    assert_refused(revoked, StatusCode::UNAUTHORIZED, "api_access.invalid_credential").await;
}
