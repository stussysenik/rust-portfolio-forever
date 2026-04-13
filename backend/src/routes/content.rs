//! Content routes — generic CRUD for the `content` table.
//!
//! The `content` table stores all heterogeneous portfolio items (works, academic
//! papers, talks, …) discriminated by a `section` column. This endpoint exposes
//! them behind `/api/v1/content`.

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set,
};
use serde::Deserialize;
use uuid::Uuid;

use portfolio_shared::api::{ContentCreate, ContentUpdate};

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::content::{
    ActiveModel as ContentActiveModel, Column as ContentColumn, Entity as Content,
    Model as ContentModel,
};

/// Query params accepted by the list endpoint — shared pagination plus
/// a `section` discriminator filter.
#[derive(Debug, Clone, Deserialize, Default)]
#[allow(dead_code)]
struct ContentListQuery {
    pub section: Option<String>,
    pub page: Option<u32>,
    pub per_page: Option<u32>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/content", get(list).post(create))
        .route(
            "/api/v1/content/:id",
            get(get_one).patch(update).delete(remove),
        )
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn list(
    State(state): State<AppState>,
    Query(query): Query<ContentListQuery>,
) -> Result<Json<Vec<ContentModel>>> {
    let db = db_ref(&state)?;
    let mut q = Content::find().order_by_asc(ContentColumn::Order);
    if let Some(section) = query.section {
        q = q.filter(ContentColumn::Section.eq(section));
    }
    let rows = q.all(db).await.map_err(AppError::from)?;
    Ok(Json(rows))
}

async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ContentModel>> {
    let db = db_ref(&state)?;
    let row = Content::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("content {id}")))?;
    Ok(Json(row))
}

async fn create(
    State(state): State<AppState>,
    Json(payload): Json<ContentCreate>,
) -> Result<(StatusCode, Json<ContentModel>)> {
    let db = db_ref(&state)?;
    let now = Utc::now();
    let active = ContentActiveModel {
        id: Set(Uuid::new_v4()),
        section: Set(payload.section),
        title: Set(payload.title),
        description: Set(payload.description),
        content: Set(payload.content),
        media: Set(serde_json::json!([])),
        metadata: Set(payload.metadata.unwrap_or_else(|| serde_json::json!({}))),
        created_at: Set(now),
        updated_at: Set(now),
        published: Set(payload.visible),
        order: Set(payload.order),
    };
    let model = active.insert(db).await.map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(model)))
}

async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<ContentUpdate>,
) -> Result<Json<ContentModel>> {
    let db = db_ref(&state)?;
    let existing = Content::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("content {id}")))?;
    let mut active: ContentActiveModel = existing.into();
    if let Some(title) = payload.title {
        active.title = Set(title);
    }
    if let Some(description) = payload.description {
        active.description = Set(Some(description));
    }
    if let Some(content) = payload.content {
        active.content = Set(Some(content));
    }
    if let Some(order) = payload.order {
        active.order = Set(order);
    }
    if let Some(visible) = payload.visible {
        active.published = Set(visible);
    }
    if let Some(metadata) = payload.metadata {
        active.metadata = Set(metadata);
    }
    active.updated_at = Set(Utc::now());
    let model = active.update(db).await.map_err(AppError::from)?;
    Ok(Json(model))
}

async fn remove(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let db = db_ref(&state)?;
    let result = Content::delete_by_id(id)
        .exec(db)
        .await
        .map_err(AppError::from)?;
    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("content {id}")));
    }
    Ok(StatusCode::NO_CONTENT)
}
