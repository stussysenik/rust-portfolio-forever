//! Process config routes — singleton document.

use axum::{extract::State, routing::get, Json, Router};
use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use uuid::Uuid;

use portfolio_shared::api::ProcessConfigUpdate;

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::process_config::{
    ActiveModel as ProcessConfigActiveModel, Entity as ProcessConfig,
    Model as ProcessConfigModel,
};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/v1/process",
        get(get_config).put(replace_config).patch(patch_config),
    )
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn get_config(State(state): State<AppState>) -> Result<Json<ProcessConfigModel>> {
    let db = db_ref(&state)?;
    let row = ProcessConfig::find()
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound("process config".to_string()))?;
    Ok(Json(row))
}

async fn replace_config(
    State(state): State<AppState>,
    Json(payload): Json<ProcessConfigUpdate>,
) -> Result<Json<ProcessConfigModel>> {
    patch_config(State(state), Json(payload)).await
}

async fn patch_config(
    State(state): State<AppState>,
    Json(payload): Json<ProcessConfigUpdate>,
) -> Result<Json<ProcessConfigModel>> {
    let db = db_ref(&state)?;
    let existing = ProcessConfig::find().one(db).await.map_err(AppError::from)?;
    if let Some(row) = existing {
        let mut active: ProcessConfigActiveModel = row.into();
        if let Some(phases) = payload.phases {
            active.phases = Set(serde_json::to_value(phases).unwrap_or(serde_json::json!([])));
        }
        if let Some(v) = payload.visible {
            active.visible = Set(v);
        }
        let model = active.update(db).await.map_err(AppError::from)?;
        Ok(Json(model))
    } else {
        let active = ProcessConfigActiveModel {
            id: Set(Uuid::new_v4()),
            phases: Set(payload
                .phases
                .map(|p| serde_json::to_value(p).unwrap_or(serde_json::json!([])))
                .unwrap_or(serde_json::json!([]))),
            visible: Set(payload.visible.unwrap_or(true)),
        };
        let model = active.insert(db).await.map_err(AppError::from)?;
        Ok(Json(model))
    }
}
