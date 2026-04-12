//! Content API Controller
//! 
//! CRUD operations for portfolio content with full accessibility support

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

use crate::{controllers::*, models::content::*, AppState};

/// List content with filtering and pagination
pub async fn list(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
    Query(filter): Query<ContentFilter>,
) -> impl IntoResponse {
    let db = &state.db;
    
    match Content::find_filtered(db, &filter, params.offset(), params.per_page()).await {
        Ok((items, total)) => {
            let response = ApiResponse::with_meta(
                items,
                ResponseMeta {
                    total: Some(total),
                    page: Some(params.page()),
                    per_page: Some(params.per_page()),
                },
            );
            (StatusCode::OK, Json(response))
        }
        Err(e) => {
            tracing::error!("Failed to list content: {}", e);
            let response = ApiResponse::<Vec<ContentItem>>::error(
                "LIST_ERROR",
                "Failed to retrieve content",
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(response))
        }
    }
}

/// Get single content item by ID
pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    match Content::find_by_id(&state.db, id).await {
        Ok(Some(content)) => {
            let response = ApiResponse::success(content);
            (StatusCode::OK, Json(response))
        }
        Ok(None) => {
            let response = ApiResponse::<ContentItem>::error(
                "NOT_FOUND",
                format!("Content with id {} not found", id),
            );
            (StatusCode::NOT_FOUND, Json(response))
        }
        Err(e) => {
            tracing::error!("Failed to get content: {}", e);
            let response = ApiResponse::<ContentItem>::error(
                "GET_ERROR",
                "Failed to retrieve content",
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(response))
        }
    }
}

/// Create new content
pub async fn create(
    State(state): State<AppState>,
    Json(payload): Json<CreateContentRequest>,
) -> impl IntoResponse {
    // Validate request
    if let Err(errors) = payload.validate() {
        let response = ApiResponse::<ContentItem>::error(
            "VALIDATION_ERROR",
            format!("Validation failed: {:?}", errors),
        );
        return (StatusCode::BAD_REQUEST, Json(response));
    }
    
    // Check accessibility - require alt text for images
    if let Some(ref media) = payload.media {
        for item in media {
            if item.media_type == MediaType::Image && item.alt_text.is_none() {
                let response = ApiResponse::<ContentItem>::error(
                    "ACCESSIBILITY_ERROR",
                    "Images must have alt text for accessibility",
                );
                return (StatusCode::BAD_REQUEST, Json(response));
            }
        }
    }
    
    let content = ContentItem {
        id: Uuid::new_v4(),
        section: payload.section,
        title: payload.title,
        description: payload.description,
        content: payload.content,
        media: payload.media.unwrap_or_default(),
        metadata: payload.metadata.unwrap_or_default(),
        created_at: Utc::now(),
        updated_at: Utc::now(),
        published: payload.published.unwrap_or(false),
        order: payload.order.unwrap_or(0),
    };
    
    match Content::create(&state.db, &content).await {
        Ok(_) => {
            let response = ApiResponse::success(content);
            (StatusCode::CREATED, Json(response))
        }
        Err(e) => {
            tracing::error!("Failed to create content: {}", e);
            let response = ApiResponse::<ContentItem>::error(
                "CREATE_ERROR",
                "Failed to create content",
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(response))
        }
    }
}

/// Update content
pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateContentRequest>,
) -> impl IntoResponse {
    match Content::find_by_id(&state.db, id).await {
        Ok(Some(mut content)) => {
            // Apply updates
            if let Some(title) = payload.title {
                content.title = title;
            }
            if let Some(description) = payload.description {
                content.description = Some(description);
            }
            if let Some(content_body) = payload.content {
                content.content = Some(content_body);
            }
            if let Some(published) = payload.published {
                content.published = published;
            }
            if let Some(order) = payload.order {
                content.order = order;
            }
            content.updated_at = Utc::now();
            
            match Content::update(&state.db, &content).await {
                Ok(_) => {
                    let response = ApiResponse::success(content);
                    (StatusCode::OK, Json(response))
                }
                Err(e) => {
                    tracing::error!("Failed to update content: {}", e);
                    let response = ApiResponse::<ContentItem>::error(
                        "UPDATE_ERROR",
                        "Failed to update content",
                    );
                    (StatusCode::INTERNAL_SERVER_ERROR, Json(response))
                }
            }
        }
        Ok(None) => {
            let response = ApiResponse::<ContentItem>::error(
                "NOT_FOUND",
                format!("Content with id {} not found", id),
            );
            (StatusCode::NOT_FOUND, Json(response))
        }
        Err(e) => {
            tracing::error!("Failed to find content: {}", e);
            let response = ApiResponse::<ContentItem>::error(
                "GET_ERROR",
                "Failed to retrieve content",
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(response))
        }
    }
}

/// Delete content
pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    match Content::delete(&state.db, id).await {
        Ok(_) => {
            let response = ApiResponse::success(serde_json::json!({ "deleted": true }));
            (StatusCode::OK, Json(response))
        }
        Err(e) => {
            tracing::error!("Failed to delete content: {}", e);
            let response = ApiResponse::<serde_json::Value>::error(
                "DELETE_ERROR",
                "Failed to delete content",
            );
            (StatusCode::INTERNAL_SERVER_ERROR, Json(response))
        }
    }
}

/// Filter parameters for content listing
#[derive(Debug, Deserialize, Default)]
pub struct ContentFilter {
    pub section: Option<String>,
    pub published: Option<bool>,
    pub year: Option<i32>,
    pub category: Option<String>,
    pub search: Option<String>,
}

/// Request to create content
#[derive(Debug, Deserialize, Validate)]
pub struct CreateContentRequest {
    #[validate(length(min = 1, max = 200))]
    pub section: String,
    #[validate(length(min = 1, max = 200))]
    pub title: String,
    pub description: Option<String>,
    pub content: Option<String>,
    pub media: Option<Vec<MediaItem>>,
    pub metadata: Option<ContentMetadata>,
    pub published: Option<bool>,
    pub order: Option<i32>,
}

/// Request to update content
#[derive(Debug, Deserialize)]
pub struct UpdateContentRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub content: Option<String>,
    pub published: Option<bool>,
    pub order: Option<i32>,
}
