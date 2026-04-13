//! SiteConfig routes — singleton document controlling global site behaviour.
//!
//! There is always exactly one `site_config` row. We expose a GET to read it
//! and a PATCH to merge-update individual fields. A PUT replaces the whole doc.

use axum::{
    extract::State,
    routing::get,
    Json, Router,
};
use sea_orm::{ActiveModelTrait, EntityTrait, Set};
use uuid::Uuid;

use portfolio_shared::api::SiteConfigUpdate;

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::site_config::{
    ActiveModel as SiteConfigActiveModel, Entity as SiteConfig, Model as SiteConfigModel,
};

pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/v1/site-config",
        get(get_config).put(replace_config).patch(patch_config),
    )
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn get_config(State(state): State<AppState>) -> Result<Json<SiteConfigModel>> {
    let db = db_ref(&state)?;
    let row = SiteConfig::find()
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound("site config".to_string()))?;
    Ok(Json(row))
}

async fn replace_config(
    State(state): State<AppState>,
    Json(payload): Json<SiteConfigUpdate>,
) -> Result<Json<SiteConfigModel>> {
    patch_config(State(state), Json(payload)).await
}

async fn patch_config(
    State(state): State<AppState>,
    Json(payload): Json<SiteConfigUpdate>,
) -> Result<Json<SiteConfigModel>> {
    let db = db_ref(&state)?;
    let existing = SiteConfig::find().one(db).await.map_err(AppError::from)?;
    if let Some(row) = existing {
        let mut active: SiteConfigActiveModel = row.into();
        if let Some(mode) = payload.mode {
            let mode_str = serde_json::to_value(&mode)
                .ok()
                .and_then(|v| v.as_str().map(|s| s.to_string()))
                .unwrap_or_else(|| "one-page".to_string());
            active.mode = Set(mode_str);
        }
        if let Some(section_order) = payload.section_order {
            active.section_order =
                Set(serde_json::to_value(section_order).unwrap_or(serde_json::json!([])));
        }
        if let Some(v) = payload.parallax_speed {
            active.parallax_speed = Set(v);
        }
        if let Some(v) = payload.reader_mode_route {
            active.reader_mode_route = Set(Some(v));
        }
        if let Some(v) = payload.footer_edition {
            active.footer_edition = Set(Some(v));
        }
        if let Some(v) = payload.footer_year {
            active.footer_year = Set(Some(v));
        }
        if let Some(nav_mode) = payload.nav_mode {
            let nav_mode_str = serde_json::to_value(&nav_mode)
                .ok()
                .and_then(|v| v.as_str().map(|s| s.to_string()))
                .unwrap_or_else(|| "auto".to_string());
            active.nav_mode = Set(Some(nav_mode_str));
        }
        if let Some(v) = payload.hero_visual {
            active.hero_visual = Set(Some(v));
        }
        let model = active.update(db).await.map_err(AppError::from)?;
        Ok(Json(model))
    } else {
        let mode_str = payload
            .mode
            .as_ref()
            .and_then(|m| serde_json::to_value(m).ok())
            .and_then(|v| v.as_str().map(|s| s.to_string()))
            .unwrap_or_else(|| "one-page".to_string());
        let nav_mode_str = payload
            .nav_mode
            .as_ref()
            .and_then(|m| serde_json::to_value(m).ok())
            .and_then(|v| v.as_str().map(|s| s.to_string()));
        let active = SiteConfigActiveModel {
            id: Set(Uuid::new_v4()),
            mode: Set(mode_str),
            section_order: Set(payload
                .section_order
                .map(|s| serde_json::to_value(s).unwrap_or(serde_json::json!([])))
                .unwrap_or(serde_json::json!([]))),
            parallax_speed: Set(payload.parallax_speed.unwrap_or(1.0)),
            reader_mode_route: Set(payload.reader_mode_route),
            footer_edition: Set(payload.footer_edition),
            footer_year: Set(payload.footer_year),
            nav_mode: Set(nav_mode_str),
            hero_visual: Set(payload.hero_visual),
        };
        let model = active.insert(db).await.map_err(AppError::from)?;
        Ok(Json(model))
    }
}
