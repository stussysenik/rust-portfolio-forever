//! API Controllers
//! 
//! RESTful API endpoints organized by resource

pub mod admin;
pub mod animation;
pub mod content;
pub mod github;
pub mod realtime;
pub mod sections;
pub mod websocket;

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use loco_rs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Standard API response wrapper
#[derive(Serialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<ApiError>,
    pub meta: Option<ResponseMeta>,
}

#[derive(Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
    pub details: Option<HashMap<String, String>>,
}

#[derive(Serialize)]
pub struct ResponseMeta {
    pub total: Option<i64>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

impl<T: Serialize> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            meta: None,
        }
    }
    
    pub fn with_meta(data: T, meta: ResponseMeta) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            meta: Some(meta),
        }
    }
    
    pub fn error(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(ApiError {
                code: code.into(),
                message: message.into(),
                details: None,
            }),
            meta: None,
        }
    }
}

/// Standard list query parameters
#[derive(Debug, Deserialize)]
pub struct ListParams {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub sort: Option<String>,
    pub order: Option<String>,
}

impl ListParams {
    pub fn page(&self) -> i64 {
        self.page.unwrap_or(1).max(1)
    }
    
    pub fn per_page(&self) -> i64 {
        self.per_page.unwrap_or(20).clamp(1, 100)
    }
    
    pub fn offset(&self) -> i64 {
        (self.page() - 1) * self.per_page()
    }
}

/// Formats a response as JSON
pub fn format_json<T: Serialize>(data: T) -> Result<Response> {
    Ok(Json(data).into_response())
}

pub fn bad_request(message: &str) -> Result<Response> {
    Ok((StatusCode::BAD_REQUEST, Json(ApiResponse::<()>::error("BAD_REQUEST", message))).into_response())
}

pub fn internal_error(message: &str) -> Result<Response> {
    Ok((StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::<()>::error("INTERNAL_ERROR", message))).into_response())
}
