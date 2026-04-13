//! Feature flag routes — CRUD for the `feature_flag` table.
//!
//! Lookups are by `key` string rather than UUID so application code can read
//! them without knowing internal identifiers.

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
use crate::models::feature_flag::{
    ActiveModel as FeatureFlagActiveModel, Column as FeatureFlagColumn, Entity as FeatureFlag,
    Model as FeatureFlagModel,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/feature-flags", get(list).post(create))
        .route(
            "/api/v1/feature-flags/:key",
            get(get_by_key).patch(update).delete(remove),
        )
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn list(State(state): State<AppState>) -> Result<Json<Vec<FeatureFlagModel>>> {
    let db = db_ref(&state)?;
    let rows = FeatureFlag::find()
        .order_by_asc(FeatureFlagColumn::Key)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}

async fn get_by_key(
    State(state): State<AppState>,
    Path(key): Path<String>,
) -> Result<Json<FeatureFlagModel>> {
    let db = db_ref(&state)?;
    let row = FeatureFlag::find()
        .filter(FeatureFlagColumn::Key.eq(key.clone()))
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("feature flag {key}")))?;
    Ok(Json(row))
}

async fn create(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<FeatureFlagModel>)> {
    let db = db_ref(&state)?;
    let mut model: FeatureFlagModel =
        serde_json::from_value(payload).map_err(|e| AppError::BadRequest(e.to_string()))?;
    model.id = Uuid::new_v4();
    let active: FeatureFlagActiveModel = model.into();
    let inserted = active.insert(db).await.map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(inserted)))
}

async fn update(
    State(state): State<AppState>,
    Path(key): Path<String>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<FeatureFlagModel>> {
    let db = db_ref(&state)?;
    let existing = FeatureFlag::find()
        .filter(FeatureFlagColumn::Key.eq(key.clone()))
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("feature flag {key}")))?;
    let mut active: FeatureFlagActiveModel = existing.clone().into();
    if let Some(obj) = payload.as_object() {
        if let Some(enabled) = obj.get("enabled").and_then(|v| v.as_bool()) {
            active.enabled = Set(enabled);
        }
        if let Some(category) = obj.get("category").and_then(|v| v.as_str()) {
            active.category = Set(category.to_string());
        }
    }
    let updated = active.update(db).await.map_err(AppError::from)?;
    Ok(Json(updated))
}

async fn remove(
    State(state): State<AppState>,
    Path(key): Path<String>,
) -> Result<StatusCode> {
    let db = db_ref(&state)?;
    let existing = FeatureFlag::find()
        .filter(FeatureFlagColumn::Key.eq(key.clone()))
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("feature flag {key}")))?;
    let _ = FeatureFlag::delete_by_id(existing.id)
        .exec(db)
        .await
        .map_err(AppError::from)?;
    Ok(StatusCode::NO_CONTENT)
}
