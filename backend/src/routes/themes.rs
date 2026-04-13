//! Theme routes — CRUD for the `themes` table.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use sea_orm::{ActiveModelTrait, EntityTrait, QueryOrder, Set};
use uuid::Uuid;

use portfolio_shared::api::{ThemeCreate, ThemeUpdate};

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::theme::{
    ActiveModel as ThemeActiveModel, Column as ThemeColumn, Entity as Theme, Model as ThemeModel,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/themes", get(list).post(create))
        .route(
            "/api/v1/themes/:id",
            get(get_one).patch(update).delete(remove),
        )
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn list(State(state): State<AppState>) -> Result<Json<Vec<ThemeModel>>> {
    let db = db_ref(&state)?;
    let rows = Theme::find()
        .order_by_asc(ThemeColumn::Label)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}

async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ThemeModel>> {
    let db = db_ref(&state)?;
    let row = Theme::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("theme {id}")))?;
    Ok(Json(row))
}

async fn create(
    State(state): State<AppState>,
    Json(payload): Json<ThemeCreate>,
) -> Result<(StatusCode, Json<ThemeModel>)> {
    let db = db_ref(&state)?;
    let theme_type = serde_json::to_value(&payload.theme_type)
        .ok()
        .and_then(|v| v.as_str().map(|s| s.to_string()))
        .unwrap_or_else(|| "light".to_string());
    let active = ThemeActiveModel {
        id: Set(Uuid::new_v4()),
        theme_id: Set(payload.theme_id),
        label: Set(payload.label),
        theme_type: Set(theme_type),
        colors: Set(payload.colors),
        fonts: Set(payload.fonts),
        spacing: Set(payload.spacing),
        borders: Set(payload.borders),
        is_built_in: Set(payload.is_built_in),
        is_default: Set(payload.is_default),
    };
    let model = active.insert(db).await.map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(model)))
}

async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<ThemeUpdate>,
) -> Result<Json<ThemeModel>> {
    let db = db_ref(&state)?;
    let existing = Theme::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("theme {id}")))?;
    let mut active: ThemeActiveModel = existing.into();
    if let Some(v) = payload.label {
        active.label = Set(v);
    }
    if let Some(v) = payload.colors {
        active.colors = Set(v);
    }
    if let Some(v) = payload.fonts {
        active.fonts = Set(Some(v));
    }
    if let Some(v) = payload.spacing {
        active.spacing = Set(Some(v));
    }
    if let Some(v) = payload.borders {
        active.borders = Set(Some(v));
    }
    if let Some(v) = payload.is_default {
        active.is_default = Set(v);
    }
    let model = active.update(db).await.map_err(AppError::from)?;
    Ok(Json(model))
}

async fn remove(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let db = db_ref(&state)?;
    let result = Theme::delete_by_id(id)
        .exec(db)
        .await
        .map_err(AppError::from)?;
    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("theme {id}")));
    }
    Ok(StatusCode::NO_CONTENT)
}
