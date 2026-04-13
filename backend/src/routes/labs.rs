//! Labs routes — CRUD for the `lab_entry` table.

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
use crate::models::lab_entry::{
    ActiveModel as LabEntryActiveModel, Column as LabEntryColumn, Entity as LabEntry,
    Model as LabEntryModel,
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
        .route("/api/v1/labs", get(list).post(create))
        .route("/api/v1/labs/reorder", post(reorder))
        .route(
            "/api/v1/labs/:id",
            get(get_one).patch(update).delete(remove),
        )
        .route("/api/v1/labs/:id/toggle", post(toggle))
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn list(State(state): State<AppState>) -> Result<Json<Vec<LabEntryModel>>> {
    let db = db_ref(&state)?;
    let rows = LabEntry::find()
        .filter(LabEntryColumn::Visible.eq(true))
        .order_by_asc(LabEntryColumn::Order)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}

async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<LabEntryModel>> {
    let db = db_ref(&state)?;
    let row = LabEntry::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("lab entry {id}")))?;
    Ok(Json(row))
}

async fn create(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<LabEntryModel>)> {
    let db = db_ref(&state)?;
    let mut model: LabEntryModel =
        serde_json::from_value(payload).map_err(|e| AppError::BadRequest(e.to_string()))?;
    model.id = Uuid::new_v4();
    let active: LabEntryActiveModel = model.into();
    let inserted = active.insert(db).await.map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(inserted)))
}

async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<LabEntryModel>> {
    let db = db_ref(&state)?;
    let existing = LabEntry::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("lab entry {id}")))?;
    let mut current =
        serde_json::to_value(&existing).map_err(|e| AppError::Internal(e.into()))?;
    if let (Some(current_obj), Some(patch_obj)) = (current.as_object_mut(), payload.as_object())
    {
        for (k, v) in patch_obj {
            current_obj.insert(k.clone(), v.clone());
        }
    }
    let mut merged: LabEntryModel =
        serde_json::from_value(current).map_err(|e| AppError::BadRequest(e.to_string()))?;
    merged.id = existing.id;
    let active: LabEntryActiveModel = merged.into();
    let updated = active.update(db).await.map_err(AppError::from)?;
    Ok(Json(updated))
}

async fn remove(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let db = db_ref(&state)?;
    let result = LabEntry::delete_by_id(id)
        .exec(db)
        .await
        .map_err(AppError::from)?;
    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("lab entry {id}")));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn toggle(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<LabEntryModel>> {
    let db = db_ref(&state)?;
    let existing = LabEntry::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("lab entry {id}")))?;
    let new_visible = !existing.visible;
    let mut active: LabEntryActiveModel = existing.into();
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
        if let Some(existing) = LabEntry::find_by_id(update.id)
            .one(db)
            .await
            .map_err(AppError::from)?
        {
            let mut active: LabEntryActiveModel = existing.into();
            active.order = Set(update.order);
            active.update(db).await.map_err(AppError::from)?;
        }
    }
    Ok(StatusCode::NO_CONTENT)
}
