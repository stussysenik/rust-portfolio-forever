//! Works routes — CRUD for the `works_entry` table.
//!
//! Mirrors the legacy Convex `works.ts` module: list visible works, full
//! admin list, create/update/delete, toggle visibility, bulk reorder.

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
use crate::models::works_entry::{
    ActiveModel as WorksEntryActiveModel, Column as WorksEntryColumn, Entity as WorksEntry,
    Model as WorksEntryModel,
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
        .route("/api/v1/works", get(list).post(create))
        .route("/api/v1/works/reorder", post(reorder))
        .route(
            "/api/v1/works/:id",
            get(get_one).patch(update).delete(remove),
        )
        .route("/api/v1/works/:id/toggle", post(toggle))
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn list(State(state): State<AppState>) -> Result<Json<Vec<WorksEntryModel>>> {
    let db = db_ref(&state)?;
    let rows = WorksEntry::find()
        .filter(WorksEntryColumn::Visible.eq(true))
        .order_by_asc(WorksEntryColumn::Order)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}

async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<WorksEntryModel>> {
    let db = db_ref(&state)?;
    let row = WorksEntry::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("works entry {id}")))?;
    Ok(Json(row))
}

async fn create(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<WorksEntryModel>)> {
    let db = db_ref(&state)?;
    let mut model: WorksEntryModel =
        serde_json::from_value(payload).map_err(|e| AppError::BadRequest(e.to_string()))?;
    model.id = Uuid::new_v4();
    let active: WorksEntryActiveModel = model.into();
    let inserted = active.insert(db).await.map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(inserted)))
}

async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<WorksEntryModel>> {
    let db = db_ref(&state)?;
    let existing = WorksEntry::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("works entry {id}")))?;
    let mut current =
        serde_json::to_value(&existing).map_err(|e| AppError::Internal(e.into()))?;
    if let (Some(current_obj), Some(patch_obj)) = (current.as_object_mut(), payload.as_object())
    {
        for (k, v) in patch_obj {
            current_obj.insert(k.clone(), v.clone());
        }
    }
    let mut merged: WorksEntryModel =
        serde_json::from_value(current).map_err(|e| AppError::BadRequest(e.to_string()))?;
    merged.id = existing.id;
    let active: WorksEntryActiveModel = merged.into();
    let updated = active.update(db).await.map_err(AppError::from)?;
    Ok(Json(updated))
}

async fn remove(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let db = db_ref(&state)?;
    let result = WorksEntry::delete_by_id(id)
        .exec(db)
        .await
        .map_err(AppError::from)?;
    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("works entry {id}")));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn toggle(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<WorksEntryModel>> {
    let db = db_ref(&state)?;
    let existing = WorksEntry::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("works entry {id}")))?;
    let new_visible = !existing.visible;
    let mut active: WorksEntryActiveModel = existing.into();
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
        let existing = WorksEntry::find_by_id(update.id)
            .one(db)
            .await
            .map_err(AppError::from)?;
        if let Some(existing) = existing {
            let mut active: WorksEntryActiveModel = existing.into();
            active.order = Set(update.order);
            active.update(db).await.map_err(AppError::from)?;
        }
    }
    Ok(StatusCode::NO_CONTENT)
}
