//! Section Registry routes — CRUD for the `section_registry` table.
//!
//! Also hosts the per-section `display_config` and `thumbnail_config`
//! singleton-by-section endpoints because they conceptually belong with the
//! section registry.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::get,
    Json, Router,
};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, QueryOrder};
use uuid::Uuid;

use crate::db::AppState;
use crate::error::{AppError, Result};
use crate::models::display_config::{
    ActiveModel as DisplayConfigActiveModel, Column as DisplayConfigColumn,
    Entity as DisplayConfig, Model as DisplayConfigModel,
};
use crate::models::section_registry::{
    ActiveModel as SectionRegistryActiveModel, Column as SectionRegistryColumn,
    Entity as SectionRegistry, Model as SectionRegistryModel,
};
use crate::models::thumbnail_config::{
    ActiveModel as ThumbnailConfigActiveModel, Column as ThumbnailConfigColumn,
    Entity as ThumbnailConfig, Model as ThumbnailConfigModel,
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/sections", get(list).post(create))
        .route(
            "/api/v1/sections/:id",
            get(get_one).patch(update).delete(remove),
        )
        .route(
            "/api/v1/display-config/:section",
            get(get_display_config).put(upsert_display_config),
        )
        .route(
            "/api/v1/thumbnail-config/:section",
            get(get_thumbnail_config).put(upsert_thumbnail_config),
        )
}

fn db_ref(state: &AppState) -> Result<&sea_orm::DatabaseConnection> {
    state
        .db
        .as_deref()
        .ok_or(AppError::NoDatabaseConnection)
}

async fn list(State(state): State<AppState>) -> Result<Json<Vec<SectionRegistryModel>>> {
    let db = db_ref(&state)?;
    let rows = SectionRegistry::find()
        .order_by_asc(SectionRegistryColumn::Order)
        .all(db)
        .await
        .map_err(AppError::from)?;
    Ok(Json(rows))
}

async fn get_one(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<SectionRegistryModel>> {
    let db = db_ref(&state)?;
    let row = SectionRegistry::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("section {id}")))?;
    Ok(Json(row))
}

async fn create(
    State(state): State<AppState>,
    Json(payload): Json<serde_json::Value>,
) -> Result<(StatusCode, Json<SectionRegistryModel>)> {
    let db = db_ref(&state)?;
    let mut model: SectionRegistryModel =
        serde_json::from_value(payload).map_err(|e| AppError::BadRequest(e.to_string()))?;
    model.id = Uuid::new_v4();
    let active: SectionRegistryActiveModel = model.into();
    let inserted = active.insert(db).await.map_err(AppError::from)?;
    Ok((StatusCode::CREATED, Json(inserted)))
}

async fn update(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<SectionRegistryModel>> {
    let db = db_ref(&state)?;
    let existing = SectionRegistry::find_by_id(id)
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("section {id}")))?;
    let mut current =
        serde_json::to_value(&existing).map_err(|e| AppError::Internal(e.into()))?;
    if let (Some(current_obj), Some(patch_obj)) = (current.as_object_mut(), payload.as_object())
    {
        for (k, v) in patch_obj {
            current_obj.insert(k.clone(), v.clone());
        }
    }
    let mut merged: SectionRegistryModel =
        serde_json::from_value(current).map_err(|e| AppError::BadRequest(e.to_string()))?;
    merged.id = existing.id;
    let active: SectionRegistryActiveModel = merged.into();
    let updated = active.update(db).await.map_err(AppError::from)?;
    Ok(Json(updated))
}

async fn remove(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode> {
    let db = db_ref(&state)?;
    let result = SectionRegistry::delete_by_id(id)
        .exec(db)
        .await
        .map_err(AppError::from)?;
    if result.rows_affected == 0 {
        return Err(AppError::NotFound(format!("section {id}")));
    }
    Ok(StatusCode::NO_CONTENT)
}

// ── DisplayConfig (per-section singleton) ─────────────────────────────────

async fn get_display_config(
    State(state): State<AppState>,
    Path(section): Path<String>,
) -> Result<Json<DisplayConfigModel>> {
    let db = db_ref(&state)?;
    let row = DisplayConfig::find()
        .filter(DisplayConfigColumn::Section.eq(section.clone()))
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("display config {section}")))?;
    Ok(Json(row))
}

async fn upsert_display_config(
    State(state): State<AppState>,
    Path(section): Path<String>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<DisplayConfigModel>> {
    let db = db_ref(&state)?;
    let existing = DisplayConfig::find()
        .filter(DisplayConfigColumn::Section.eq(section.clone()))
        .one(db)
        .await
        .map_err(AppError::from)?;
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
        let mut merged: DisplayConfigModel =
            serde_json::from_value(current).map_err(|e| AppError::BadRequest(e.to_string()))?;
        merged.id = row.id;
        merged.section = section;
        let active: DisplayConfigActiveModel = merged.into();
        let updated = active.update(db).await.map_err(AppError::from)?;
        Ok(Json(updated))
    } else {
        let mut payload = payload;
        if let Some(obj) = payload.as_object_mut() {
            obj.insert("id".to_string(), serde_json::json!(Uuid::new_v4()));
            obj.insert("section".to_string(), serde_json::json!(section));
        }
        let model: DisplayConfigModel =
            serde_json::from_value(payload).map_err(|e| AppError::BadRequest(e.to_string()))?;
        let active: DisplayConfigActiveModel = model.into();
        let inserted = active.insert(db).await.map_err(AppError::from)?;
        Ok(Json(inserted))
    }
}

// ── ThumbnailConfig (per-section singleton) ───────────────────────────────

async fn get_thumbnail_config(
    State(state): State<AppState>,
    Path(section): Path<String>,
) -> Result<Json<ThumbnailConfigModel>> {
    let db = db_ref(&state)?;
    let row = ThumbnailConfig::find()
        .filter(ThumbnailConfigColumn::Section.eq(section.clone()))
        .one(db)
        .await
        .map_err(AppError::from)?
        .ok_or_else(|| AppError::NotFound(format!("thumbnail config {section}")))?;
    Ok(Json(row))
}

async fn upsert_thumbnail_config(
    State(state): State<AppState>,
    Path(section): Path<String>,
    Json(payload): Json<serde_json::Value>,
) -> Result<Json<ThumbnailConfigModel>> {
    let db = db_ref(&state)?;
    let existing = ThumbnailConfig::find()
        .filter(ThumbnailConfigColumn::Section.eq(section.clone()))
        .one(db)
        .await
        .map_err(AppError::from)?;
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
        let mut merged: ThumbnailConfigModel =
            serde_json::from_value(current).map_err(|e| AppError::BadRequest(e.to_string()))?;
        merged.id = row.id;
        merged.section = section;
        let active: ThumbnailConfigActiveModel = merged.into();
        let updated = active.update(db).await.map_err(AppError::from)?;
        Ok(Json(updated))
    } else {
        let mut payload = payload;
        if let Some(obj) = payload.as_object_mut() {
            obj.insert("id".to_string(), serde_json::json!(Uuid::new_v4()));
            obj.insert("section".to_string(), serde_json::json!(section));
        }
        let model: ThumbnailConfigModel =
            serde_json::from_value(payload).map_err(|e| AppError::BadRequest(e.to_string()))?;
        let active: ThumbnailConfigActiveModel = model.into();
        let inserted = active.insert(db).await.map_err(AppError::from)?;
        Ok(Json(inserted))
    }
}
