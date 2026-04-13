//! Gifts config routes — singleton document.

use axum::{extract::State, routing::get, Json, Router};
use sea_orm::{ActiveModelTrait, EntityTrait};
use uuid::Uuid;

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::gifts_config::{
    ActiveModel as GiftsConfigActiveModel, Entity as GiftsConfig, Model as GiftsConfigModel,
};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/v1/gifts-config",
        get(get_config).put(replace_config).patch(patch_config),
    )
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn get_config(State(state): State<AppState>) -> Result<Json<GiftsConfigModel>> {
    let db = db_ref(&state)?;
    let row = GiftsConfig::find()
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound("gifts config".to_string()))?;
    Ok(Json(row))
}

async fn replace_config(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<GiftsConfigModel>> {
    patch_config(State(state), Json(payload)).await
}

async fn patch_config(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<GiftsConfigModel>> {
    let db = db_ref(&state)?;
    let existing = GiftsConfig::find().one(db).await.map_err(AppError::from)?;
    if let Some(row) = existing {
        let mut current =
            serde_json::to_value(&row).map_err(|e| AppError::Internal(e.into()))?;
        if let (Some(current_obj), Some(patch_obj)) =
            (current.as_object_mut(), payload.as_object())
        {
            for (k, v) in patch_obj {
                current_obj.insert(k.clone(), v.clone());
            }
        }
        let mut merged: GiftsConfigModel =
            serde_json::from_value(current).map_err(|e| AppError::BadRequest(e.to_string()))?;
        merged.id = row.id;
        let active: GiftsConfigActiveModel = merged.into();
        let updated = active.update(db).await.map_err(AppError::from)?;
        Ok(Json(updated))
    } else {
        let mut new = payload;
        if let Some(obj) = new.as_object_mut() {
            obj.insert("id".to_string(), serde_json::json!(Uuid::new_v4()));
        }
        let model: GiftsConfigModel =
            serde_json::from_value(new).map_err(|e| AppError::BadRequest(e.to_string()))?;
        let active: GiftsConfigActiveModel = model.into();
        let inserted = active.insert(db).await.map_err(AppError::from)?;
        Ok(Json(inserted))
    }
}
