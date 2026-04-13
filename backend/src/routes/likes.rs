//! Likes routes — CRUD for the `likes_category` table.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder, Set,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::likes_category::{
    ActiveModel as LikesCategoryActiveModel, Column as LikesCategoryColumn,
    Entity as LikesCategory, Model as LikesCategoryModel,
};

#[derive(Debug, Clone, Deserialize)]
struct ReorderUpdate {
    pub id: Uuid,
    pub order: i32,
}

#[derive(Debug, Clone, Deserialize)]
struct ReorderPayload {
    pub updates: Vec<ReorderUpdate>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/likes", get(list).post(create))
        .route("/api/v1/likes/reorder", post(reorder))
        .route(
            "/api/v1/likes/:id",
            get(get_one).patch(update).delete(remove),
        )
        .route("/api/v1/likes/:id/toggle", post(toggle))
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn list(State(state): State<AppState>) -> Result<Json<Vec<LikesCategoryModel>>> {
    let db = db_ref(&state)?;
    let rows = LikesCategory::find()
        .filter(LikesCategoryColumn::Visible.eq(true))
        .order_by_asc(LikesCategoryColumn::Order)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}

async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<LikesCategoryModel>> {
    let db = db_ref(&state)?;
    let row = LikesCategory::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("likes category {id}")))?;
    Ok(Json(row))
}

async fn create(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<LikesCategoryModel>)> {
    let db = db_ref(&state)?;
    let mut model: LikesCategoryModel =
        serde_json::from_value(payload).map_err(|e| AppError::BadRequest(e.to_string()))?;
    model.id = Uuid::new_v4();
    let active: LikesCategoryActiveModel = model.into();
    let inserted = active.insert(db).await.map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(inserted)))
}

async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<LikesCategoryModel>> {
    let db = db_ref(&state)?;
    let existing = LikesCategory::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("likes category {id}")))?;
    let mut current =
        serde_json::to_value(&existing).map_err(|e| AppError::Internal(e.into()))?;
    if let (Some(current_obj), Some(patch_obj)) = (current.as_object_mut(), payload.as_object())
    {
        for (k, v) in patch_obj {
            current_obj.insert(k.clone(), v.clone());
        }
    }
    let mut merged: LikesCategoryModel =
        serde_json::from_value(current).map_err(|e| AppError::BadRequest(e.to_string()))?;
    merged.id = existing.id;
    let active: LikesCategoryActiveModel = merged.into();
    let updated = active.update(db).await.map_err(AppError::from)?;
    Ok(Json(updated))
}

async fn remove(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let db = db_ref(&state)?;
    let result = LikesCategory::delete_by_id(id)
        .exec(db)
        .await
        .map_err(AppError::from)?;
    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("likes category {id}")));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn toggle(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<LikesCategoryModel>> {
    let db = db_ref(&state)?;
    let existing = LikesCategory::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("likes category {id}")))?;
    let new_visible = !existing.visible;
    let mut active: LikesCategoryActiveModel = existing.into();
    active.visible = Set(new_visible);
    let model = active.update(db).await.map_err(AppError::from)?;
    Ok(Json(model))
}

async fn reorder(
    State(state): State<AppState>,
    Json(payload): Json<ReorderPayload>,
) -> Result<StatusCode> {
    let db = db_ref(&state)?;
    for update in payload.updates {
        if let Some(existing) = LikesCategory::find_by_id(update.id)
            .one(db)
            .await
            .map_err(AppError::from)?
        {
            let mut active: LikesCategoryActiveModel = existing.into();
            active.order = Set(update.order);
            active.update(db).await.map_err(AppError::from)?;
        }
    }
    Ok(StatusCode::NO_CONTENT)
}
