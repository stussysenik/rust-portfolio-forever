//! Health-check endpoint.
//!
//! `GET /healthz` is the standard Kubernetes liveness probe path. It returns
//! 200 immediately without hitting the database, which lets the orchestrator
//! distinguish "process is alive" from "database is reachable" — useful for
//! graduated readiness checks.

use axum::{routing::get, Json, Router};
use serde_json::{json, Value};

use crate::db::AppState;

pub fn router() -> Router<AppState> {
    Router::new().route("/healthz", get(healthz))
}

/// Returns `{"status": "ok"}` with HTTP 200.
async fn healthz() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}
