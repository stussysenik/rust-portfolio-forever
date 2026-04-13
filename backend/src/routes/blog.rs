//! Blog routes — CRUD for the `blog_post` table.
//!
//! Blog posts are identified by a URL-friendly `slug` column in addition to
//! the surrogate `id`. The frontend always hits `/api/v1/blog/:slug` to load
//! a post, while the admin UI uses the id-based routes.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set,
};
use uuid::Uuid;

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::blog_post::{
    ActiveModel as BlogPostActiveModel, Column as BlogPostColumn, Entity as BlogPost,
    Model as BlogPostModel,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/blog", get(list).post(create))
        .route(
            "/api/v1/blog/:id",
            get(get_one).patch(update).delete(remove),
        )
        .route("/api/v1/blog/slug/:slug", get(get_by_slug))
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn list(State(state): State<AppState>) -> Result<Json<Vec<BlogPostModel>>> {
    let db = db_ref(&state)?;
    let rows = BlogPost::find()
        .filter(BlogPostColumn::Visible.eq(true))
        .order_by_desc(BlogPostColumn::PublishedAt)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}

async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<BlogPostModel>> {
    let db = db_ref(&state)?;
    let row = BlogPost::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("blog post {id}")))?;
    Ok(Json(row))
}

async fn get_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<BlogPostModel>> {
    let db = db_ref(&state)?;
    let row = BlogPost::find()
        .filter(BlogPostColumn::Slug.eq(slug.clone()))
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("blog post slug={slug}")))?;
    Ok(Json(row))
}

async fn create(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<BlogPostModel>)> {
    let db = db_ref(&state)?;
    let mut model: BlogPostModel =
        serde_json::from_value(payload).map_err(|e| AppError::BadRequest(e.to_string()))?;
    model.id = Uuid::new_v4();
    let active: BlogPostActiveModel = model.into();
    let inserted = active.insert(db).await.map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(inserted)))
}

async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<BlogPostModel>> {
    let db = db_ref(&state)?;
    let existing = BlogPost::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("blog post {id}")))?;
    let mut current =
        serde_json::to_value(&existing).map_err(|e| AppError::Internal(e.into()))?;
    if let (Some(current_obj), Some(patch_obj)) = (current.as_object_mut(), payload.as_object())
    {
        for (k, v) in patch_obj {
            current_obj.insert(k.clone(), v.clone());
        }
    }
    let mut merged: BlogPostModel =
        serde_json::from_value(current).map_err(|e| AppError::BadRequest(e.to_string()))?;
    merged.id = existing.id;
    let active: BlogPostActiveModel = merged.into();
    let updated = active.update(db).await.map_err(AppError::from)?;
    Ok(Json(updated))
}

async fn remove(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let db = db_ref(&state)?;
    let result = BlogPost::delete_by_id(id)
        .exec(db)
        .await
        .map_err(AppError::from)?;
    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("blog post {id}")));
    }
    Ok(StatusCode::NO_CONTENT)
}

// Re-exported as a silent unused suppression so `Set` stays imported even if
// handlers later stop calling it directly through merged-json paths.
#[allow(dead_code)]
async fn _keep_set_imported(active: &mut BlogPostActiveModel) {
    active.visible = Set(true);
}
