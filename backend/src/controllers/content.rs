//! Content API Controller
//! 
//! CRUD operations for portfolio content with full accessibility support

use loco_rs::prelude::*;
use axum::extract::{Query, State, Path};
use chrono::Utc;
use uuid::Uuid;
use validator::Validate;

use crate::controllers::{ApiResponse, format_json, ListParams, ResponseMeta};
use crate::models::content::{Content, ContentItem, MediaType, MediaItem};

pub fn routes() -> Routes {
    Routes::new()
        .prefix("api/v1/content")
        .add("/", get(list))
        .add("/", post(create))
        .add("/:id", get(get_one))
        .add("/:id", patch(update))
        .add("/:id", delete(remove))
}

/// List content with filtering and pagination
pub async fn list(
    State(ctx): State<AppContext>,
    Query(params): Query<ListParams>,
    Query(filter): Query<ContentFilter>,
) -> Result<Response> {
    match Content::find_filtered(&ctx.db, &filter, params.offset(), params.per_page()).await {
        Ok((items, total)) => {
            let response = ApiResponse::with_meta(
                items.into_iter().map(ContentItem::from).collect::<Vec<_>>(),
                ResponseMeta {
                    total: Some(total as i64),
                    page: Some(params.page()),
                    per_page: Some(params.per_page()),
                },
            );
            format_json(response)
        }
        Err(e) => {
            tracing::error!("Failed to list content: {}", e);
            format_json(ApiResponse::<Vec<ContentItem>>::error(
                "LIST_ERROR",
                "Failed to retrieve content",
            ))
        }
    }
}

/// Get single content item by ID
pub async fn get_one(
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    match Content::find_by_id(&ctx.db, id).await {
        Ok(Some(content)) => {
            format_json(ApiResponse::success(ContentItem::from(content)))
        }
        Ok(None) => {
            format_json(ApiResponse::<ContentItem>::error(
                "NOT_FOUND",
                format!("Content with id {} not found", id),
            ))
        }
        Err(e) => {
            tracing::error!("Failed to get content: {}", e);
            format_json(ApiResponse::<ContentItem>::error(
                "GET_ERROR",
                "Failed to retrieve content",
            ))
        }
    }
}

/// Create new content
pub async fn create(
    State(ctx): State<AppContext>,
    Json(payload): Json<CreateContentRequest>,
) -> Result<Response> {
    // Validate request
    if let Err(errors) = payload.validate() {
        return format_json(ApiResponse::<ContentItem>::error(
            "VALIDATION_ERROR",
            format!("Validation failed: {:?}", errors),
        ));
    }
    
    // Check accessibility - require alt text for images
    if let Some(ref media) = payload.media {
        for item in media {
            if item.media_type == MediaType::Image && item.alt_text.is_none() {
                return format_json(ApiResponse::<ContentItem>::error(
                    "ACCESSIBILITY_ERROR",
                    "Images must have alt text for accessibility",
                ));
            }
        }
    }
    
    let content_item = ContentItem {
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
    
    match Content::create(&ctx.db, &content_item).await {
        Ok(model) => {
            format_json(ApiResponse::success(ContentItem::from(model)))
        }
        Err(e) => {
            tracing::error!("Failed to create content: {}", e);
            format_json(ApiResponse::<ContentItem>::error(
                "CREATE_ERROR",
                "Failed to create content",
            ))
        }
    }
}

/// Update content
pub async fn update(
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateContentRequest>,
) -> Result<Response> {
    match Content::find_by_id(&ctx.db, id).await {
        Ok(Some(model)) => {
            let mut content_item = ContentItem::from(model);
            // Apply updates
            if let Some(title) = payload.title {
                content_item.title = title;
            }
            if let Some(description) = payload.description {
                content_item.description = Some(description);
            }
            if let Some(body) = payload.content {
                content_item.content = Some(body);
            }
            if let Some(published) = payload.published {
                content_item.published = published;
            }
            if let Some(order) = payload.order {
                content_item.order = order;
            }
            content_item.updated_at = Utc::now();
            
            match Content::update(&ctx.db, &content_item).await {
                Ok(updated_model) => {
                    format_json(ApiResponse::success(ContentItem::from(updated_model)))
                }
                Err(e) => {
                    tracing::error!("Failed to update content: {}", e);
                    format_json(ApiResponse::<ContentItem>::error(
                        "UPDATE_ERROR",
                        "Failed to update content",
                    ))
                }
            }
        }
        Ok(None) => {
            format_json(ApiResponse::<ContentItem>::error(
                "NOT_FOUND",
                format!("Content with id {} not found", id),
            ))
        }
        Err(e) => {
            tracing::error!("Failed to find content: {}", e);
            format_json(ApiResponse::<ContentItem>::error(
                "GET_ERROR",
                "Failed to retrieve content",
            ))
        }
    }
}

/// Delete content
pub async fn remove(
    State(ctx): State<AppContext>,
    Path(id): Path<Uuid>,
) -> Result<Response> {
    match Content::delete(&ctx.db, id).await {
        Ok(_) => {
            format_json(ApiResponse::success(serde_json::json!({ "deleted": true })))
        }
        Err(e) => {
            tracing::error!("Failed to delete content: {}", e);
            format_json(ApiResponse::<serde_json::Value>::error(
                "DELETE_ERROR",
                "Failed to delete content",
            ))
        }
    }
}

/// Filter parameters for content listing
#[derive(Debug, serde::Deserialize, Default)]
pub struct ContentFilter {
    pub section: Option<String>,
    pub published: Option<bool>,
    pub year: Option<i32>,
    pub category: Option<String>,
    pub search: Option<String>,
}

/// Request to create content
#[derive(Debug, serde::Deserialize, Validate)]
pub struct CreateContentRequest {
    #[validate(length(min = 1, max = 200))]
    pub section: String,
    #[validate(length(min = 1, max = 200))]
    pub title: String,
    pub description: Option<String>,
    pub content: Option<String>,
    pub media: Option<Vec<MediaItem>>,
    pub metadata: Option<crate::models::content::ContentMetadata>,
    pub published: Option<bool>,
    pub order: Option<i32>,
}

/// Request to update content
#[derive(Debug, serde::Deserialize)]
pub struct UpdateContentRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub content: Option<String>,
    pub published: Option<bool>,
    pub order: Option<i32>,
}
