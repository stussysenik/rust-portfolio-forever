//! WASM-side HTTP client for the Axum backend.
//!
//! The backend's SeaORM `Model` structs serialise directly as JSON, but they
//! live in `backend/src/models/*` which the frontend can't depend on. Rather
//! than a large refactor to move them into `portfolio-shared`, we redeclare
//! the read-side response types here, one per endpoint, matching the JSON
//! shape field-for-field. Request DTOs (writes) will eventually come from
//! `portfolio_shared::api::*` — hence the dep is pulled in but currently unused.
//!
//! Transport: `gloo-net` — small, tokio-free, the standard Leptos CSR fetch
//! layer. Each fetch function is a thin wrapper that builds the URL, awaits
//! the response, and decodes JSON into the matching DTO.

use gloo_net::http::Request;
use serde::Deserialize;
use uuid::Uuid;

/// Base URL of the Rust backend during local development.
///
/// Hard-coded for now; swap for an env-injected value before deployment.
pub const API_BASE: &str = "http://127.0.0.1:3000";

/// Errors the API client can surface.
#[derive(Debug, thiserror::Error, Clone)]
pub enum ApiError {
    #[error("network: {0}")]
    Network(String),
    #[error("http {0}")]
    Status(u16),
    #[error("decode: {0}")]
    Decode(String),
}

impl From<gloo_net::Error> for ApiError {
    fn from(err: gloo_net::Error) -> Self {
        ApiError::Network(err.to_string())
    }
}

// ─── Site config (singleton) ──────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct SiteConfig {
    pub id: Uuid,
    pub mode: String,
    /// Backend stores this as JSONB; frontend keeps it opaque until a
    /// downstream component needs it.
    pub section_order: serde_json::Value,
    pub parallax_speed: f64,
    pub reader_mode_route: Option<String>,
    pub footer_edition: Option<String>,
    pub footer_year: Option<i32>,
    pub nav_mode: Option<String>,
    pub hero_visual: Option<String>,
}

pub async fn get_site_config() -> Result<SiteConfig, ApiError> {
    let url = format!("{}/api/v1/site-config", API_BASE);
    let resp = Request::get(&url).send().await?;
    if !resp.ok() {
        return Err(ApiError::Status(resp.status()));
    }
    resp.json::<SiteConfig>()
        .await
        .map_err(|e| ApiError::Decode(e.to_string()))
}

// ─── Nav pages ────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Deserialize)]
pub struct NavPage {
    pub id: Uuid,
    pub page_id: String,
    pub label: String,
    pub route: String,
    pub nav_label: Option<String>,
    pub nav_order: i32,
    pub nav_visible: bool,
    pub visible: bool,
    pub archived: Option<bool>,
    pub sections: serde_json::Value,
    pub theme_overrides: Option<serde_json::Value>,
    pub meta: Option<serde_json::Value>,
}

pub async fn get_nav_pages() -> Result<Vec<NavPage>, ApiError> {
    let url = format!("{}/api/v1/pages/nav", API_BASE);
    let resp = Request::get(&url).send().await?;
    if !resp.ok() {
        return Err(ApiError::Status(resp.status()));
    }
    resp.json::<Vec<NavPage>>()
        .await
        .map_err(|e| ApiError::Decode(e.to_string()))
}
