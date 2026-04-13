//! OS desktop config routes — singleton document.

use axum::{extract::State, routing::get, Json, Router};
use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use uuid::Uuid;

use portfolio_shared::api::OsConfigUpdate;

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::os_config::{
    ActiveModel as OsConfigActiveModel, Entity as OsConfig, Model as OsConfigModel,
};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/v1/os",
        get(get_config).put(replace_config).patch(patch_config),
    )
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn get_config(State(state): State<AppState>) -> Result<Json<OsConfigModel>> {
    let db = db_ref(&state)?;
    let row = OsConfig::find()
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound("os config".to_string()))?;
    Ok(Json(row))
}

async fn replace_config(
    State(state): State<AppState>,
    Json(payload): Json<OsConfigUpdate>,
) -> Result<Json<OsConfigModel>> {
    patch_config(State(state), Json(payload)).await
}

async fn patch_config(
    State(state): State<AppState>,
    Json(payload): Json<OsConfigUpdate>,
) -> Result<Json<OsConfigModel>> {
    let db = db_ref(&state)?;
    let existing = OsConfig::find().one(db).await.map_err(AppError::from)?;
    if let Some(row) = existing {
        let mut active: OsConfigActiveModel = row.into();
        if let Some(icons) = payload.icons {
            active.icons = Set(serde_json::to_value(icons).unwrap_or(serde_json::json!([])));
        }
        if let Some(windows) = payload.initial_windows {
            active.initial_windows =
                Set(serde_json::to_value(windows).unwrap_or(serde_json::json!([])));
        }
        if let Some(v) = payload.desktop_color {
            active.desktop_color = Set(Some(v));
        }
        if let Some(v) = payload.visible {
            active.visible = Set(v);
        }
        let model = active.update(db).await.map_err(AppError::from)?;
        Ok(Json(model))
    } else {
        let active = OsConfigActiveModel {
            id: Set(Uuid::new_v4()),
            icons: Set(payload
                .icons
                .map(|i| serde_json::to_value(i).unwrap_or(serde_json::json!([])))
                .unwrap_or(serde_json::json!([]))),
            initial_windows: Set(payload
                .initial_windows
                .map(|w| serde_json::to_value(w).unwrap_or(serde_json::json!([])))
                .unwrap_or(serde_json::json!([]))),
            desktop_color: Set(payload.desktop_color),
            visible: Set(payload.visible.unwrap_or(true)),
        };
        let model = active.insert(db).await.map_err(AppError::from)?;
        Ok(Json(model))
    }
}
