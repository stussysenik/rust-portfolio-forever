//! Application-level error types and their HTTP response conversions.
//!
//! [`AppError`] is the single error type returned by all route handlers.
//! Implementing [`IntoResponse`] lets Axum convert it to a proper HTTP
//! response automatically — handlers just return `Result<T, AppError>`.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

/// All error variants the API can produce.
#[derive(Debug, Error)]
pub enum AppError {
    /// The requested resource was not found.
    #[error("Not found: {0}")]
    NotFound(String),

    /// The request body or params failed validation.
    #[error("Bad request: {0}")]
    BadRequest(String),

    /// A database operation failed.
    #[error("Database error: {0}")]
    Database(#[from] sea_orm::DbErr),

    /// Any other internal error.
    #[error("Internal error: {0}")]
    Internal(#[from] anyhow::Error),

    /// The server has no database connection (started without DATABASE_URL).
    #[error("Database not configured")]
    NoDatabaseConnection,
}

/// Convert [`AppError`] to an HTTP response with a JSON body of the form
/// `{"ok": false, "error": "..."}`.
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.clone()),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            AppError::Database(e) => {
                tracing::error!("Database error: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Database error".to_string())
            }
            AppError::Internal(e) => {
                tracing::error!("Internal error: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
            }
            AppError::NoDatabaseConnection => (
                StatusCode::SERVICE_UNAVAILABLE,
                "Database not configured. Set DATABASE_URL to enable this endpoint.".to_string(),
            ),
        };

        (status, Json(json!({"ok": false, "error": message}))).into_response()
    }
}

/// Convenience alias so route handlers can write `Result<T>` instead of
/// `Result<T, AppError>`.
pub type Result<T> = std::result::Result<T, AppError>;
