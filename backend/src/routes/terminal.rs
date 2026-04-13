//! Terminal config routes — singleton document.
//!
//! The terminal widget on the portfolio front page is fully configurable:
//! fortunes, ASCII logo, neofetch fields, skill bars, package listings.

use axum::{extract::State, routing::get, Json, Router};
use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use uuid::Uuid;

use portfolio_shared::api::TerminalConfigUpdate;

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::terminal_config::{
    ActiveModel as TerminalConfigActiveModel, Entity as TerminalConfig,
    Model as TerminalConfigModel,
};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/v1/terminal",
        get(get_config).put(replace_config).patch(patch_config),
    )
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn get_config(State(state): State<AppState>) -> Result<Json<TerminalConfigModel>> {
    let db = db_ref(&state)?;
    let row = TerminalConfig::find()
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound("terminal config".to_string()))?;
    Ok(Json(row))
}

async fn replace_config(
    State(state): State<AppState>,
    Json(payload): Json<TerminalConfigUpdate>,
) -> Result<Json<TerminalConfigModel>> {
    patch_config(State(state), Json(payload)).await
}

async fn patch_config(
    State(state): State<AppState>,
    Json(payload): Json<TerminalConfigUpdate>,
) -> Result<Json<TerminalConfigModel>> {
    let db = db_ref(&state)?;
    let existing = TerminalConfig::find().one(db).await.map_err(AppError::from)?;
    if let Some(row) = existing {
        let mut active: TerminalConfigActiveModel = row.into();
        if let Some(v) = payload.fortunes {
            active.fortunes = Set(Some(serde_json::to_value(v).unwrap_or(serde_json::json!([]))));
        }
        if let Some(v) = payload.ascii_logo {
            active.ascii_logo = Set(Some(v));
        }
        if let Some(v) = payload.whoami_output {
            active.whoami_output = Set(Some(v));
        }
        if let Some(v) = payload.visible {
            active.visible = Set(v);
        }
        let model = active.update(db).await.map_err(AppError::from)?;
        Ok(Json(model))
    } else {
        let active = TerminalConfigActiveModel {
            id: Set(Uuid::new_v4()),
            fortunes: Set(payload
                .fortunes
                .map(|v| serde_json::to_value(v).unwrap_or(serde_json::json!([])))),
            ascii_logo: Set(payload.ascii_logo),
            neofetch_fields: Set(None),
            whoami_output: Set(payload.whoami_output),
            project_urls: Set(None),
            skills: Set(None),
            packages: Set(None),
            visible: Set(payload.visible.unwrap_or(true)),
        };
        let model = active.insert(db).await.map_err(AppError::from)?;
        Ok(Json(model))
    }
}
