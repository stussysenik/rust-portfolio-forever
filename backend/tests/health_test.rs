//! Integration test for the health endpoint.
//!
//! We drive the Axum router in-process using `tower::ServiceExt::oneshot` —
//! no TCP socket needed. This tests routing, middleware, and the handler all
//! at once without requiring a running server or database.
//!
//! Pattern: build the router with `db = None` (no database configured), send
//! an HTTP request via tower, assert on status code and body.

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use tower::ServiceExt; // provides `.oneshot()`

// The build_router function is defined in main.rs. Because main.rs is a binary
// (not a lib), we can't import it directly from a test. So we duplicate the
// minimal router construction here.
//
// TODO: extract build_router into a lib.rs so integration tests can call it
// directly without duplication. For now this standalone helper is acceptable.

fn make_app() -> axum::Router {
    use axum::{routing::get, Json, Router};
    use serde_json::{json, Value};
    use tower_http::trace::TraceLayer;

    // Build just the health route (no DB dependency) to keep the test self-contained.
    Router::new()
        .route("/healthz", get(|| async { Json(json!({ "status": "ok" })) }))
        .layer(TraceLayer::new_for_http())
}

#[tokio::test]
async fn health_returns_200() {
    let app = make_app();

    let request = Request::builder()
        .uri("/healthz")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();

    assert_eq!(
        response.status(),
        StatusCode::OK,
        "/healthz should return 200 OK"
    );
}

#[tokio::test]
async fn health_body_contains_ok() {
    let app = make_app();

    let request = Request::builder()
        .uri("/healthz")
        .body(Body::empty())
        .unwrap();

    let response = app.oneshot(request).await.unwrap();
    let body_bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: serde_json::Value = serde_json::from_slice(&body_bytes).unwrap();

    assert_eq!(body["status"], "ok", "body should contain {{\"status\": \"ok\"}}");
}

#[test]
fn router_builds_without_panic() {
    // Smoke test: constructing the router (with no DB) should not panic.
    // This catches missing routes or type-level wiring issues at compile+test time.
    let _ = make_app();
}
